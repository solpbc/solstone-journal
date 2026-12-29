// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{
    landing::PREFIX,
    repository::{Record, Repository},
    store::{self, Error, Result},
};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::segment_items::{self, AttachmentInput};
use solstone_core_journal_io::{AtomicWriteOptions, JsonWriteOptions, LockOptions};
use solstone_core_oauth::{
    atproto_client::xrpc_url,
    ssrf::{DEFAULT_REQUEST_TIMEOUT, HttpRequest},
};
use std::{
    path::Path,
    time::{Duration, Instant},
};

fn blobs(r: &Record) -> Vec<(&'static str, &Value, &Value)> {
    let v = &r.value;
    let embed = &v["embed"];
    let m = embed.get("media").unwrap_or(embed);
    let mut blobs = Vec::new();
    for img in m["images"].as_array().into_iter().flatten() {
        blobs.push(("image", &img["image"], img));
    }
    if let Some(video) = m.get("video") {
        blobs.push(("video", video, m));
    }
    for track in m["captions"].as_array().into_iter().flatten() {
        blobs.push(("caption", &track["file"], track));
    }
    if let Some(cover) = v.get("coverImage") {
        blobs.push(("image", cover, cover));
    }
    if r.collection() == super::repository::WHITEWIND_ENTRY_COLLECTION {
        for entry in v["blobs"].as_array().into_iter().flatten() {
            if let Some(blobref) = entry.get("blobref") {
                blobs.push(("image", blobref, entry));
            }
        }
    }
    if let Some(card) = m.get("external") {
        blobs.push(("link_card", &card["thumb"], card));
    }
    blobs
}
pub fn estimated_attachment_work(record: &Record) -> usize {
    blobs(record)
        .iter()
        .filter(|(_, blob, _)| blob.pointer("/ref/$link").is_some())
        .count()
}
pub fn descriptors(db: &Connection, segment: &Path, record: &Record) -> Vec<Value> {
    let mut entries=blobs(record).into_iter().map(|(kind,blob,context)|json!({
        "kind":kind,"cid":blob.pointer("/ref/$link"),"alt":context["alt"],"caption":context["lang"],
        "url":context["uri"],"title":context["title"],"description":context["description"],
        "state":if blob.pointer("/ref/$link").is_some(){"pending"}else if kind=="link_card"{"ready"}else{"unsupported"}
    })).collect::<Vec<_>>();
    for entry in &mut entries {
        let Some(cid) = entry["cid"].as_str() else {
            continue;
        };
        let id = store::identity_key(&format!("{}#{cid}", record.uri));
        let state = db
            .query_row("SELECT state FROM media WHERE id=?", [&id], |r| {
                r.get::<_, String>(0)
            })
            .unwrap_or_else(|_| "unsupported".into());
        let public_state = if state == "received" {
            if segment_items::published_item(segment, &id).is_some() {
                "ready"
            } else if let Some(result) = segment_items::read_state(segment, &id) {
                if result.state == "unsupported" {
                    "unsupported"
                } else if result.settled {
                    "failed"
                } else {
                    "pending"
                }
            } else if entry["kind"] == "video" {
                let processed = std::fs::read_dir(segment)
                    .ok()
                    .into_iter()
                    .flatten()
                    .flatten()
                    .any(|e| {
                        e.file_name().to_str().is_some_and(|name| {
                            name.starts_with(&format!("social_{id}")) && name.ends_with(".jsonl")
                        })
                    });
                if processed { "ready" } else { "pending" }
            } else {
                "pending"
            }
        } else if store::attachment_is_failing(db, &id) {
            "missing"
        } else if state == "failed" {
            // It came back wrong, and is asked for again.
            "pending"
        } else {
            &state
        };
        entry["state"] = json!(public_state);
        if let Some(path) = segment_items::published_item(segment, &id)
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
        {
            if segment
                .join("items")
                .join(&id)
                .join("preview.jpg")
                .is_file()
            {
                entry["serve_url"] = json!(format!("/app/settings/api/bluesky/media/{id}"));
            }
            if entry["kind"] == "caption"
                && let Some(text) =
                    segment_items::read_file(segment, &format!("items/{id}/{name}"), 1024 * 1024)
                && let Ok(text) = std::str::from_utf8(&text)
            {
                entry["lang"] = entry["caption"].clone();
                entry["caption"] = json!(text);
            }
            entry["item_ref"] = json!(id);
            entry["transcript"] = json!(name);
        }
    }
    let e = &record.value["embed"];
    let m = e.get("media").unwrap_or(e);
    if m.is_object() && entries.is_empty() && m["$type"] != "app.bsky.embed.record" {
        entries.push(json!({"kind":"unsupported","state":"unsupported"}));
    }
    entries
}
/// Read only a settled, locally published thumbnail of a live item.
pub fn owner_preview(root: &Path, id: &str) -> Option<Vec<u8>> {
    if !segment_items::valid_id(id) {
        return None;
    }
    let db = store::reader(root).ok()??;
    let (item, day, key): (String, String, String) = db
        .query_row(
            "SELECT items.id,day,segment FROM media JOIN items ON media.item=items.id
         WHERE media.id=? AND media.state='received' AND items.held=0",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .ok()?;
    let dir =
        solstone_core_segment::SegmentDir::resolve(root, &day, &key, &format!("{PREFIX}{item}"))
            .ok()?;
    if solstone_core_segment::owner_deleted(dir.path()).ok()? {
        return None;
    }
    let transcript = segment_items::published_item(dir.path(), id)?;
    let rel = transcript.with_file_name("preview.jpg");
    let journal = solstone_core_journal_io::JournalRoot::open(root).ok()?;
    let preview_rel = super::landing::relative_to_root(root, &rel)?;
    let file = solstone_core_journal_io::read_relative_file_bounded(
        &journal,
        &preview_rel,
        4 * 1024 * 1024,
    )
    .ok()??;
    file.bytes
        .starts_with(&[0xff, 0xd8, 0xff])
        .then_some(file.bytes)
}

pub(super) fn register(
    root: &Path,
    segment: &Path,
    db: &Connection,
    id: &str,
    record: &Record,
) -> Result<()> {
    let mut keep = std::collections::BTreeSet::new();
    for (kind, blob, context) in blobs(record) {
        let (Some(cid), Some(mime), Some(size)) = (
            blob.pointer("/ref/$link").and_then(Value::as_str),
            blob["mimeType"]
                .as_str()
                .or_else(|| context["encoding"].as_str()),
            blob["size"].as_u64(),
        ) else {
            continue;
        };
        if cid.parse::<cid::Cid>().is_err() {
            continue;
        }
        let key = store::identity_key(&format!("{}#{cid}", record.uri));
        keep.insert(key.clone());
        let supported = match kind {
            "image" | "link_card" => matches!(
                mime,
                "image/jpeg" | "image/png" | "image/webp" | "image/gif"
            ),
            "video" => mime == "video/mp4",
            "caption" => mime == "text/vtt" && size <= 1024 * 1024,
            _ => false,
        };
        let state = if supported && size <= 100 * 1024 * 1024 {
            "pending"
        } else {
            "unsupported"
        };
        db.execute(
            "INSERT INTO media(id,item,cid,mime,bytes,state) VALUES(?,?,?,?,?,?) ON CONFLICT(id) DO NOTHING",
            params![key, id, cid, mime, size as i64, state],
        )?;
    }
    let old = db
        .prepare("SELECT id FROM media WHERE item=?")?
        .query_map([id], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for key in old.into_iter().filter(|key| !keep.contains(key)) {
        forget(root, segment, &key)?;
        db.execute("DELETE FROM media WHERE id=?", [key])?;
    }
    Ok(())
}
/// Called under the enclosing segment's commit lock. Clear only files named
/// for this occurrence, including its search entries after an interrupted edit.
fn forget(root: &Path, segment: &Path, id: &str) -> Result<()> {
    use solstone_core_indexer_store::RetentionIndex;
    use solstone_core_retention::{notify::IndexNotify, receipt::RemovedPath};
    if !segment_items::valid_id(id) {
        return Err(Error::Storage);
    }
    let item = segment.join("items").join(id);
    let mut paths = Vec::new();
    for name in [
        "image_transcript.md",
        "screenshot_transcript.md",
        "document_transcript.md",
        "note_transcript.md",
        "preview.jpg",
        segment_items::INPUT_FILE,
        segment_items::STATE_FILE,
    ] {
        paths.push(item.join(name));
    }
    let prefix = format!("social_{id}_screen.");
    for entry in std::fs::read_dir(segment)? {
        let entry = entry?;
        let name = entry.file_name();
        if name.to_str().is_some_and(|n| {
            n.starts_with(&prefix)
                || segment_items::parse_raw_attachment_name(n).is_some_and(|(key, _)| key == id)
        }) {
            paths.push(entry.path());
        }
    }
    let mut removed = Vec::new();
    for path in paths {
        let rel = super::landing::relative_to_root(root, &path)
            .ok_or(Error::Storage)?
            .to_str()
            .ok_or(Error::Storage)?
            .replace('\\', "/");
        #[expect(
            clippy::disallowed_methods,
            reason = "Replace representations of a superseded public record under its segment lock"
        )]
        solstone_core_journal_io::entry::remove_file(root, &rel).map_err(|_| Error::Storage)?;
        removed.push(RemovedPath::confirmed(rel));
    }
    RetentionIndex::new(root)
        .paths_removed(&removed)
        .map_err(|_| Error::Storage)?;
    Ok(())
}

/// An account host answers a request for a file with the file, or with the
/// address of the storage that holds it.
const STORAGE_HOPS: usize = 3;
/// One check brings in what it can in this time. The rest wait for the next.
const FETCH_TIME: Duration = Duration::from_secs(10 * 60);

/// Fifteen seconds to be answered, and then a second for each megabyte.
fn time_for(bytes: usize) -> Duration {
    DEFAULT_REQUEST_TIMEOUT + Duration::from_secs((bytes / 1_000_000) as u64)
}

pub(super) fn fetch(
    root: &Path,
    db: &mut Connection,
    repo: &Repository<'_>,
    generation: i64,
    ops: &dyn crate::publish::PublicationOperations,
) -> Result<()> {
    let did = &repo.identity.did;
    // Whatever has failed for a day is asked for once a day, not every hour.
    // An earlier version kept the last try but not when the failing began (0).
    let daily = jiff::Timestamp::now().as_second() - 23 * 60 * 60;
    let mut stmt = db.prepare(
        "SELECT media.id, item, media.cid, mime, bytes, day, segment
         FROM media JOIN items ON items.id=media.item
         WHERE did=?1 AND held=0 AND state IN ('pending','missing','failed')
           AND (failing_since=0 OR last_try-failing_since<86400 OR last_try<=?2)
         ORDER BY last_try,media.id",
    )?;
    let rows = stmt
        .query_map(params![did, daily], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, u32>(4)? as usize,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(stmt);
    let started = Instant::now();
    for (id, item, cid, mime, size, day, segment) in rows {
        if !crate::work_continues() || started.elapsed() >= FETCH_TIME {
            break;
        }
        store::fence(db, did, generation)?;
        let stream = format!("{PREFIX}{item}");
        let dir = solstone_core_segment::SegmentDir::resolve(root, &day, &segment, &stream)
            .map_err(|_| Error::Storage)?;
        if !dir.path().join(super::landing::SNAPSHOT).is_file()
            || solstone_core_segment::owner_deleted(dir.path()).map_err(|_| Error::Storage)?
        {
            continue;
        }
        let url = xrpc_url(
            &repo.identity.pds,
            "com.atproto.sync.getBlob",
            &[("did", did), ("cid", &cid)],
        );
        let req = HttpRequest::get(url)
            .with_timeout(time_for(size))
            .with_max_body_bytes(size.max(16384));
        let response = repo.http.send_following_redirects(&req, STORAGE_HOPS);
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        store::fence(&tx, did, generation)?;
        let timestamp = jiff::Timestamp::now().as_second();
        tx.execute(
            "UPDATE media SET last_try=?1,failing_since=CASE failing_since WHEN 0 THEN ?1 ELSE failing_since END WHERE id=?2",
            params![timestamp, id],
        )?;
        let Ok(response) = response else {
            tx.commit()?;
            continue;
        };
        if response.status != 200 {
            if matches!(response.status, 404 | 410) {
                tx.execute("UPDATE media SET state='missing' WHERE id=?", [id])?;
            }
            tx.commit()?;
            if response.status == 429 {
                return Err(Error::Limited);
            }
            continue;
        }
        let hash = cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(&response.body))
            .map_err(|_| Error::Response)?;
        if size != response.body.len() || cid::Cid::new_v1(0x55, hash).to_string() != cid {
            tx.execute("UPDATE media SET state='failed' WHERE id=?", [id])?;
            tx.commit()?;
            continue;
        }
        let nested = dir.path().join("items").join(&id);
        let (output, content) = match mime.as_str() {
            "text/vtt" => {
                let Some(text) = crate::text::caption_passage(&response.body) else {
                    tx.execute("UPDATE media SET state='unsupported' WHERE id=?", [&id])?;
                    tx.commit()?;
                    continue;
                };
                (nested.join("note_transcript.md"), text.into_bytes())
            }
            "video/mp4" => (
                dir.path().join(format!("social_{id}_screen.mp4")),
                response.body,
            ),
            _ => {
                let name = segment_items::raw_attachment_filename(&id, "image", &mime)
                    .ok_or(Error::Response)?;
                (dir.path().join(name), response.body)
            }
        };
        {
            // A nested caption is part of the social snapshot. Claim its parent
            // source before creating the item directory so Trash wins a concurrent move.
            let claim = if mime == "text/vtt" {
                dir.path().join(super::landing::SNAPSHOT)
            } else {
                output.clone()
            };
            let claims = solstone_core_segment::output_attempt::OutputClaims::acquire(
                [claim],
                LockOptions::default(),
            )
            .map_err(|_| Error::Storage)?;
            let _guard = claims.commit(dir.path()).map_err(|_| Error::Changed)?;
            if mime != "video/mp4" {
                solstone_core_journal_io::create_directory_with_mode(&nested, 0o700)
                    .map_err(|_| Error::Storage)?;
            }
            if mime.starts_with("image/") {
                let input = AttachmentInput {
                    name: output
                        .file_name()
                        .and_then(|n| n.to_str())
                        .ok_or(Error::Storage)?
                        .to_string(),
                    mime,
                    keep_original: false,
                };
                solstone_core_journal_io::write_json(
                    nested.join(segment_items::INPUT_FILE),
                    &input,
                    JsonWriteOptions {
                        mode: Some(0o600),
                        ..Default::default()
                    },
                )
                .map_err(|_| Error::Storage)?;
            }
            solstone_core_journal_io::atomic_replace(
                &output,
                &content,
                AtomicWriteOptions { mode: Some(0o600) },
            )
            .map_err(|_| Error::Storage)?;
        }
        super::landing::publish_with_operations(
            root,
            &item,
            &day,
            &segment,
            &stream,
            &[output],
            ops,
        )?;
        tx.execute(
            "UPDATE media SET state='received',failing_since=0 WHERE id=?",
            [id],
        )?;
        tx.commit()?;
    }
    Ok(())
}
