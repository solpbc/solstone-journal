// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Serialize with the source. The only transition visible in chronicle is
//! exclusive directory publication. A pending receipt precedes that rename.
use super::{
    Failure::*,
    Result, admit,
    opus::{self, Decoded},
    wire::{Contents, Finish, OPUS_SLACK_MS, Part, Payload},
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
pub(super) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub(super) fn incoming(root: &Path, cid: &str) -> PathBuf {
    root.join(STAGING).join(digest(cid.as_bytes()))
}
pub(super) fn private(path: &Path) -> Result<()> {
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
        fs::metadata(marker)
    } else {
        fs::metadata(stage)
    };
    match metadata {
        // A clip's own directory goes as soon as it is decoded, without the lock.
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        metadata => Ok(metadata?.modified()?.elapsed().unwrap_or_default() >= IDLE),
    }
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
                match fs::remove_dir_all(stage.path()) {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                    _ => {}
                }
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
    let mut decoded = Decoded::default();
    if !finish {
        if let Ok(part) = Part::parse(bytes) {
            decoded.keep(digest(bytes), opus::decode_part(root, cid, &part)?);
        }
        return accept_once(state, cid, bytes, false, None, &decoded);
    }
    let named = Finish::parse(bytes).ok();
    for _ in 0..2 {
        if let Some(end) = &named
            && !settled(root, &end.id).unwrap_or(false)
        {
            opus::prepare(root, cid, &end.id, end.parts, &mut decoded);
        }
        #[cfg(test)]
        pause::at(root, "prepared");
        match accept_once(state, cid, bytes, true, session.clone(), &decoded) {
            Err(Undecoded) => {}
            answer => return answer,
        }
    }
    Err(Unavailable)
}

/// Holds the glow lock throughout, so it never decodes.
fn accept_once(
    state: &IngestState,
    cid: &str,
    bytes: &[u8],
    finish: bool,
    session: Option<String>,
    decoded: &Decoded,
) -> Result<Response> {
    let root = &state.journal_root;
    let _lock = hold_source_mutation(root, "glow").map_err(|_| Unavailable)?;
    admit(root, cid)?;
    let who = incoming(root, cid);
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
            Contents::validate_part(part, decoded.clips(&hash)?)?;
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
            publish(root, cid, &stage, &mut end, hash, &path, decoded)?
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
    end: &mut Finish,
    hash: String,
    path: &Path,
    decoded: &Decoded,
) -> Result<Receipt> {
    if !decoded.is_empty() {
        // The folder is named for the duration, so settle that first.
        let mut measured = Contents::default();
        for index in 0..end.parts {
            let file = stage.join(index.to_string());
            if !exists(&file)? {
                return Err(Incomplete);
            }
            let bytes = fs::read(file)?;
            measured.append(
                Part::parse(&bytes)?,
                false,
                decoded.clips(&digest(&bytes))?,
                |_, _| Ok(()),
            )?;
        }
        end.duration_ms = measured.duration(end.duration_ms);
        if measured.moved_ms > OPUS_SLACK_MS {
            log::warn!(
                "a glow clip was joined {} ms from its sent time",
                measured.moved_ms
            );
        }
    }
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
        let sum = format!("{sum:x}");
        contents.append(part, false, decoded.clips(&sum)?, &mut save)?;
        r.parts.push(sum);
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
        meta: end.zone_meta(),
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

/// Lets a test act on one journal at a point no request can reach.
#[cfg(test)]
pub(crate) mod pause {
    use std::{
        path::{Path, PathBuf},
        sync::Mutex,
    };
    type Act = Box<dyn FnMut(&str) + Send>;
    static ACTS: Mutex<Vec<(PathBuf, Act)>> = Mutex::new(Vec::new());
    pub fn on(root: &Path, act: impl FnMut(&str) + Send + 'static) {
        ACTS.lock().unwrap().push((root.to_owned(), Box::new(act)));
    }
    pub fn at(root: &Path, point: &str) {
        let found = {
            let mut acts = ACTS.lock().unwrap();
            let index = acts.iter().position(|(path, _)| path == root);
            index.map(|i| acts.remove(i))
        };
        if let Some((path, mut act)) = found {
            act(point);
            ACTS.lock().unwrap().push((path, act));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_directory_that_goes_while_the_reaper_looks_is_not_a_failure() {
        let root = tempfile::tempdir().unwrap();
        assert!(!expired(&root.path().join("gone")).unwrap());
    }
}
