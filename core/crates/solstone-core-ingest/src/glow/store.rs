// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Serialize with the source. The only transition visible in chronicle is
//! exclusive directory publication. A pending receipt precedes that rename.
use super::{
    Failure::*,
    Result, admit,
    wire::{Contents, Finish, Part, Payload},
};
use crate::{
    router::{IngestState, activity_timestamp, today},
    stream_identity::bind_ingest_stream,
};
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use solstone_core_callosum::{
    DeviceIngestEvent, DurableEvent, FileDescriptor, append_durable_event,
};
use solstone_core_ingest_resolve::{IngestNotice, bump_stream_marker};
use solstone_core_journal_io::{
    AtomicWriteOptions, ExclusiveStagedDir, StagedDirOptions, atomic_replace,
    create_directory_with_mode, whole_journal_restore::begin_target_use,
};
use solstone_core_segment::{
    Kind, SegmentDir, StreamHints, advance_bound_stream, hold_source_mutation, owner_deleted,
};
use solstone_core_sol_link::ledger::{
    AcceptedSegment, AuthorizationLedger, AuthorizedClientsRead, read_authorized_clients,
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

const STAGING: &str = "config/glow/incoming";
const RECEIVED: &str = "config/glow/received";
const IDLE: Duration = Duration::from_secs(86400);
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn private(path: &Path) -> Result<()> {
    create_directory_with_mode(path, 0o700).map_err(|_| Unavailable)
}
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    atomic_replace(path, bytes, AtomicWriteOptions { mode: Some(0o600) }).map_err(|_| Unavailable)
}
fn exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_symlink() => Err(io::Error::other("unexpected link")),
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
fn expired(stage: &Path) -> io::Result<bool> {
    let marker = stage.join("active");
    let metadata = if exists(&marker)? {
        fs::metadata(marker)?
    } else {
        fs::metadata(stage)?
    };
    Ok(metadata.modified()?.elapsed().unwrap_or_default() >= IDLE)
}
/// Run off the async worker even when no device reconnects.
pub fn reap_staging(root: &Path) -> io::Result<()> {
    let _target = begin_target_use(root).map_err(|_| io::Error::other("journal unavailable"))?;
    let dir = root.join(STAGING);
    if !exists(&dir)? {
        return Ok(());
    }
    let _lock = hold_source_mutation(root, "glow").map_err(io::Error::other)?;
    let ledger = AuthorizationLedger::new(root);
    let clients = read_authorized_clients(ledger.authorized_clients_path());
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let revoked = matches!(&clients,AuthorizedClientsRead::Present(list) if !list.iter().any(|c|digest(c.fingerprint.as_bytes())==entry.file_name().to_string_lossy()));
        for stage in fs::read_dir(entry.path())? {
            let stage = stage?;
            if stage.file_type()?.is_dir()
                && (revoked
                    || expired(&stage.path())?
                    || settled(root, &stage.file_name().to_string_lossy())?)
            {
                fs::remove_dir_all(stage.path())?;
            }
        }
    }
    Ok(())
}
fn settled(root: &Path, id: &str) -> io::Result<bool> {
    Ok(load(&root.join(RECEIVED).join(id))?.is_some_and(|r| r.done))
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    cid: String,
    day: String,
    stream: String,
    key: String,
    parts: Vec<String>,
    finish: String,
    files: Vec<String>,
    #[serde(default)]
    ready: bool,
    done: bool,
}
fn load(path: &Path) -> io::Result<Option<Receipt>> {
    if !exists(path)? {
        return Ok(None);
    }
    serde_json::from_slice(&fs::read(path)?)
        .map(Some)
        .map_err(io::Error::other)
}
impl Receipt {
    fn save(&self, path: &Path) -> Result<()> {
        write(path, &serde_json::to_vec(self).map_err(|_| Unavailable)?)
    }
    fn target(&self, root: &Path) -> Result<SegmentDir> {
        SegmentDir::resolve(root, &self.day, &self.key, &self.stream).map_err(|_| Unavailable)
    }
    fn published(&self, root: &Path) -> Result<bool> {
        let target = self.target(root)?;
        let path = target.path();
        if exists(&path.with_file_name(format!(".removing_{}", self.key)))? {
            return Err(Unavailable);
        }
        if !exists(path)? {
            return Ok(false);
        }
        if owner_deleted(path).map_err(|_| Unavailable)? {
            return Err(Conflict);
        }
        Ok(true)
    }
}

fn answer(created: bool, body: serde_json::Value) -> Response {
    (
        if created {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        },
        Json(body),
    )
        .into_response()
}
pub(super) fn accept(
    state: &IngestState,
    cid: &str,
    bytes: &[u8],
    finish: bool,
    session: Option<String>,
) -> Result<Response> {
    let root = &state.journal_root;
    let _lock = hold_source_mutation(root, "glow").map_err(|_| Unavailable)?;
    admit(root, cid)?;
    let who = root.join(STAGING).join(digest(cid.as_bytes()));
    let hash = digest(bytes);
    if !finish {
        let part = Part::parse(bytes)?;
        let id = part.id.clone();
        let index = part.index;
        let reply = json!({"id":id,"index":index,"sha256":hash});
        if let Some(receipt) = load(&root.join(RECEIVED).join(&id))? {
            if receipt.parts.get(index) != Some(&hash) {
                return Err(Conflict);
            }
            if receipt.done || receipt.published(root)? {
                return Ok(answer(false, reply));
            }
        }
        let stage = who.join(&id);
        if exists(&stage)? && expired(&stage)? {
            fs::remove_dir_all(&stage)?
        }
        let file = stage.join(index.to_string());
        if index > 0 && !exists(&stage.join((index - 1).to_string()))? {
            return Err(Incomplete);
        }
        let replay = exists(&file)?;
        if replay {
            if digest(&fs::read(&file)?) != hash {
                return Err(Conflict);
            }
        } else {
            Contents::validate_part(part)?;
            private(&stage)?;
            write(&file, bytes)?;
        }
        write(&stage.join("active"), b"1")?;
        return Ok(answer(!replay, reply));
    }
    let mut end = Finish::parse(bytes)?;
    end.session_id = session;
    let stream_source = end.stream_source();
    // Hold the watch-glow source-mutation lock inside the glow lock ("glow" < "watch-glow"
    // matches continuity::takeover_sources' sorted BTreeSet order, preventing AB-BA deadlock)
    // so Watch Glow /finish serializes against device takeover on watch-glow-only devices.
    let _watch_lock = if stream_source == "watch-glow" {
        let lock = hold_source_mutation(root, "watch-glow").map_err(|_| Unavailable)?;
        admit(root, cid)?;
        Some(lock)
    } else {
        None
    };
    let path = root.join(RECEIVED).join(&end.id);
    let reply = json!({"id":end.id,"sha256":hash});
    let prior = load(&path)?;
    let first = prior.is_none();
    if let Some(r) = &prior {
        if r.finish != hash {
            return Err(Conflict);
        }
        if r.done {
            return Ok(answer(false, reply));
        }
    }
    let stage = who.join(&end.id);
    let meta = end.zone_meta();
    let mut receipt = match prior {
        Some(r) if r.published(root)? => r,
        _ => {
            if end.day() > today(root, (state.now_ms)()) {
                return Err(Ahead);
            }
            if !exists(&stage)?
                || expired(&stage)?
                || !exists(&stage.join((end.parts - 1).to_string()))?
            {
                return Err(Incomplete);
            }
            if exists(&stage.join(end.parts.to_string()))? {
                return Err(Conflict);
            }
            publish(root, cid, &stage, &end, hash, &path, &meta)?
        }
    };
    let target = receipt.target(root)?;
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(target.path().join("glow.json"))?)
            .map_err(|_| Unavailable)?;
    if manifest["id"] != end.id {
        return Err(Conflict);
    }
    admit(root, cid)?;
    advance_bound_stream(
        &receipt.stream,
        &receipt.day,
        &receipt.key,
        &target,
        hints(),
        &receipt.cid,
        stream_source,
    )
    .map_err(|_| Unavailable)?;
    AuthorizationLedger::new(root)
        .record_accepted_ingest(
            cid,
            &activity_timestamp((state.now_ms)()),
            AcceptedSegment {
                day: receipt.day.clone(),
                name: receipt.key.clone(),
            },
            Some(stream_source),
        )
        .map_err(|_| Unavailable)?;
    // A listener may open the segment before notify returns. Publication is
    // complete. Notification and the final device ACK can still be owed.
    receipt.ready = true;
    receipt.save(&path)?;
    if let Err(error) = solstone_core_indexer_todo::enqueue_path(
        root,
        &receipt.target(root)?.path().join("glow.json"),
    ) {
        log::warn!("glow index update not queued: {error}");
    }
    bump_stream_marker(root, &receipt.day).map_err(|_| Unavailable)?;
    state
        .notifier
        .notify(&IngestNotice {
            cid: &receipt.cid,
            source: stream_source,
            day: &receipt.day,
            stream: &receipt.stream,
            segment: &receipt.key,
            files: &receipt.files,
            meta: &meta,
        })
        .map_err(|_| Unavailable)?;
    receipt.done = true;
    receipt.save(&path)?;
    // Failure here is retried by the reaper. The receipt is already durable.
    let _ = fs::remove_dir_all(stage);
    Ok(answer(first, reply))
}

fn hints() -> StreamHints {
    StreamHints {
        kind: Some(Kind::Observed),
        host: None,
        platform: None,
    }
}
fn reserve(root: &Path, cid: &str, end: &Finish) -> Result<(String, String, PathBuf)> {
    let day = end.day();
    let reservations = root.join("config/glow/keys");
    private(&reservations)?;
    for n in 0..100000 {
        let key = end.key(n);
        let bound = bind_ingest_stream(root, &day, &key, cid, end.stream_source(), &hints())
            .map_err(|_| Unavailable)?;
        let path = bound.segment.path();
        let token = reservations.join(digest(format!("{day}/{}/{key}", bound.stream).as_bytes()));
        if exists(&token)?
            || exists(path)?
            || exists(&path.with_file_name(format!(".removing_{key}")))?
        {
            continue;
        }
        let parent = path.parent().ok_or(Unavailable)?;
        if exists(parent)? {
            let prefix = format!("{key}_");
            let mut occupied = false;
            for entry in fs::read_dir(parent)? {
                if entry?.file_name().to_string_lossy().starts_with(&prefix) {
                    occupied = true;
                    break;
                }
            }
            if occupied {
                continue;
            }
        }
        return Ok((bound.stream, key, token));
    }
    Err(Unavailable)
}

fn descriptor(name: &str, size: u64, sha256: String) -> FileDescriptor {
    FileDescriptor {
        submitted: name.to_owned(),
        written: name.to_owned(),
        size,
        sha256,
        extra: Default::default(),
    }
}

fn publish(
    root: &Path,
    cid: &str,
    stage: &Path,
    end: &Finish,
    hash: String,
    path: &Path,
    meta: &serde_json::Map<String, serde_json::Value>,
) -> Result<Receipt> {
    let (stream, key, token) = reserve(root, cid, end)?;
    let mut r = Receipt {
        stream,
        key,
        day: end.day(),
        cid: cid.to_owned(),
        finish: hash,
        parts: vec![],
        files: vec![],
        ready: false,
        done: false,
    };
    let target = r.target(root)?;
    let dest = target.path();
    let mut temp = ExclusiveStagedDir::create_in(
        dest.parent().ok_or(Unavailable)?,
        "glow".as_ref(),
        StagedDirOptions {
            directory_mode: Some(0o700),
        },
    )
    .map_err(|_| Unavailable)?;
    let mut descriptors = Vec::new();
    let mut recordings = std::collections::BTreeMap::new();
    let mut save = |name: &str, payload: Payload<'_>| -> Result<()> {
        use io::Write;
        let path = temp.path().join(name);
        match payload {
            Payload::Original(bytes) => {
                write(&path, bytes)?;
                descriptors.push(descriptor(name, bytes.len() as u64, digest(bytes)));
            }
            Payload::Recording { offset, pcm } => {
                if offset == 0 {
                    write(&path, &[0; 44])?;
                }
                fs::OpenOptions::new()
                    .append(true)
                    .open(path)?
                    .write_all(pcm)?;
                recordings.insert(name.to_owned(), offset * 2 + pcm.len() as u64);
                if offset != 0 {
                    return Ok(());
                }
            }
        }
        r.files.push(name.to_owned());
        Ok(())
    };
    let mut contents = Contents::default();
    let mut aggregate = Sha256::new();
    for index in 0..end.parts {
        let file = stage.join(index.to_string());
        if !exists(&file)? {
            return Err(Incomplete);
        }
        let bytes = fs::read(file)?;
        let part = Part::parse(&bytes)?;
        if part.id != end.id || part.index != index {
            return Err(Conflict);
        }
        let sum = Sha256::digest(&bytes);
        aggregate.update(sum);
        r.parts.push(format!("{sum:x}"));
        contents.append(part, false, &mut save)?;
    }
    if format!("{:x}", aggregate.finalize()) != end.parts_sha256 {
        return Err(Conflict);
    }
    save("glow.json", Payload::Original(&contents.manifest(end)?))?;
    for (name, length) in recordings {
        use io::{Seek, Write};
        let mut file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(temp.path().join(&name))?;
        file.write_all(&solstone_core_segment::glow::runs::wav_header(
            length as u32,
        ))?;
        file.sync_all()?;
        file.rewind()?;
        let mut sha = Sha256::new();
        let size = io::copy(&mut file, &mut sha)?;
        if size != 44 + length {
            return Err(Unavailable);
        }
        descriptors.push(descriptor(&name, size, format!("{:x}", sha.finalize())));
    }
    let event = DeviceIngestEvent {
        record_type: "device_ingest".to_owned(),
        record_version: 1,
        outcome: "accepted".to_owned(),
        protocol_version: 3,
        cid: cid.to_owned(),
        source: end.stream_source().to_owned(),
        stream: r.stream.clone(),
        day: r.day.clone(),
        segment: r.key.clone(),
        files: descriptors,
        meta: meta.clone(),
        extra: Default::default(),
    };
    append_durable_event(temp.path(), &DurableEvent::DeviceIngest(event))
        .map_err(|_| Unavailable)?;
    admit(root, cid)?;
    private(&root.join(RECEIVED))?;
    // A crash on either side of the pending write may burn a key, never
    // alias two glows or give a deleted glow's coordinates to a later upload.
    write(&token, end.id.as_bytes())?;
    r.save(path)?;
    temp.publish_exclusive(dest).map_err(|_| Unavailable)?;
    Ok(r)
}
