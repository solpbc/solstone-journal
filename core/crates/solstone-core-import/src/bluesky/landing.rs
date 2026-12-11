// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{
    repository::Record,
    store::{Error, Result, Selection, identity_key},
};
use rusqlite::{Connection, OptionalExtension, params};
use solstone_core_journal_io::{
    AtomicWriteOptions, JsonWriteOptions, LockOptions, create_directory_with_mode, write_json,
    write_text,
};
use solstone_core_segment::{ImportSource, Kind, SegmentDir, StreamHints, output_attempt};
use std::path::Path;

pub const PREFIX: &str = "import.bluesky.";
pub const SNAPSHOT: &str = "social.json";
pub const PASSAGE: &str = "social_transcript.md";

fn end(
    root: &Path,
    day: &str,
    segment: &str,
    stream: &str,
) -> Result<solstone_core_segment::RelocationEnd> {
    let path = SegmentDir::resolve(root, day, segment, stream)
        .map_err(|_| Error::Storage)?
        .path()
        .to_owned();
    let disk_rel = solstone_core_retention::layout::segment_rel(day, stream, segment);
    let parent_rel = disk_rel
        .rsplit_once('/')
        .ok_or(Error::Storage)?
        .0
        .to_owned();
    Ok(solstone_core_segment::RelocationEnd {
        day: day.into(),
        segment: segment.into(),
        path,
        disk_rel,
        parent_rel,
    })
}

/// The enclosing write transaction fences this mutation against disconnect.
/// A stream names just this record, including when it moves to a corrected date.
pub(super) fn land(
    root: &Path,
    db: &Connection,
    record: &Record,
    selection: &Selection,
    epoch: i64,
) -> Result<()> {
    let id = identity_key(&record.uri);
    let stream = format!("{PREFIX}{id}");
    let suppressed: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM suppressed WHERE id=?)",
        [&id],
        |r| r.get(0),
    )?;
    if suppressed {
        return Ok(());
    }
    let existing: Option<(String, String, String)> = db
        .query_row("SELECT day,segment,cid FROM items WHERE id=?", [&id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .optional()?;
    let when = solstone_core_time::parse_rfc3339(&record.time)
        .map_err(|_| Error::Response)?
        .timestamp();
    if existing.is_none()
        && let Some(since) = &selection.since
        && when
            < solstone_core_time::parse_rfc3339(since)
                .map_err(|_| Error::Invalid)?
                .timestamp()
    {
        return Ok(());
    }
    let local = when.to_zoned_datetime(solstone_core_journal_config::owner_zone(root));
    let day = solstone_core_time::day_key(local.date());
    let segment = format!("{}_1", local.strftime("%H%M%S"));
    let dest = end(root, &day, &segment, &stream)?;
    if let Some((old_day, old_segment, cid)) = &existing {
        let old = end(root, old_day, old_segment, &stream)?;
        // Detached items remain absent even if a scan observes them during Trash retention.
        if solstone_core_segment::owner_deleted(&old.path).map_err(|_| Error::Storage)? {
            return Ok(());
        }
        if old.path == dest.path && !old.path.join(SNAPSHOT).exists() {
            return Ok(());
        }
        if old.path != dest.path {
            if old.path.exists() {
                if !old.path.join(SNAPSHOT).is_file() {
                    return Ok(());
                }
                let marker =
                    std::fs::read(old.path.join("stream.json")).map_err(|_| Error::Storage)?;
                let seq = serde_json::from_slice::<serde_json::Value>(&marker)
                    .map_err(|_| Error::Storage)?["seq"]
                    .as_u64()
                    .ok_or(Error::Storage)?;
                solstone_core_segment::relocate_segment(&solstone_core_segment::Relocation {
                    journal: root,
                    source: &old,
                    destination: &dest,
                    successor: None,
                    stream: &stream,
                    sequence: seq,
                    locks: LockOptions::default(),
                })
                .map_err(|_| Error::Storage)?;
            } else if !dest.path.join(SNAPSHOT).is_file() {
                return Ok(());
            }
            // The physical move may already have completed before a previous
            // attempt stopped. Requeue both locations on either recovery path.
            for location in [&old, &dest] {
                solstone_core_indexer_store::todo::enqueue_path(root, &location.path)?;
            }
            solstone_core_segment::touch_stream_health_marker(root, old_day)
                .map_err(|_| Error::Storage)?;
        } else if cid == &record.cid {
            db.execute(
                "UPDATE items SET epoch=?,removed=0 WHERE id=?",
                params![epoch, id],
            )?;
            return Ok(());
        }
    }
    if solstone_core_segment::owner_deleted(&dest.path).map_err(|_| Error::Storage)? {
        return Ok(());
    }
    create_directory_with_mode(&dest.path, 0o700).map_err(|_| Error::Storage)?;
    output_attempt::prepare_segment(&dest.path).map_err(|_| Error::Storage)?;
    let raw = dest.path.join(SNAPSHOT);
    let passage = dest.path.join(PASSAGE);
    {
        let claims = output_attempt::OutputClaims::acquire(
            [raw.clone(), passage.clone()],
            LockOptions::default(),
        )
        .map_err(|_| Error::Storage)?;
        let _commit = claims.commit(&dest.path).map_err(|_| Error::Storage)?;
        write_json(
            &raw,
            record,
            JsonWriteOptions {
                mode: Some(0o600),
                ..Default::default()
            },
        )
        .map_err(|_| Error::Storage)?;
        let mut original = record.passage();
        if record.kind == super::repository::Kind::Article
            && let Some(url) = super::reader::article_url(db, &record.value)
        {
            original.push_str("\n\n");
            original.push_str(&url);
        }
        write_text(
            &passage,
            &original,
            AtomicWriteOptions { mode: Some(0o600) },
        )
        .map_err(|_| Error::Storage)?;
        super::media::register(root, &dest.path, db, &id, record)?;
    }
    publish(root, &id, &day, &segment, &stream, &[passage])?;
    db.execute("INSERT INTO items(id,did,kind,cid,day,segment,epoch,thread) VALUES(?,?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET cid=excluded.cid,day=excluded.day,segment=excluded.segment,epoch=excluded.epoch,thread=excluded.thread,removed=0",
        params![id,record.did,record.kind.collection(),record.cid,day,segment,epoch,record.value.pointer("/reply/root/uri").and_then(serde_json::Value::as_str)])?;
    Ok(())
}

pub fn trash_changed(root: &Path, stream: &str, held: bool) -> Result<()> {
    let Some(id) = stream
        .strip_prefix(PREFIX)
        .filter(|id| solstone_core_format::content::segment_items::valid_id(id))
    else {
        return Ok(());
    };
    let mut db = super::store::open(root)?;
    let tx = db.transaction()?;
    tx.execute("UPDATE items SET held=? WHERE id=?", params![held, id])?;
    if !held {
        // The record may have changed while it was detached. Rescan its
        // collection even if the repository has been quiet since restoration.
        tx.execute(
            "UPDATE pages SET cursor=NULL, head=NULL, finished=0, epoch=epoch+1
                    WHERE (did,kind)=(SELECT did,kind FROM items WHERE id=?)",
            [id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Called while the shared Trash engine still holds the detached item.
/// Keep only the digest of its stable identity once recovery expires.
pub fn expire(root: &Path, stream: &str) -> Result<()> {
    let Some(id) = stream
        .strip_prefix(PREFIX)
        .filter(|id| solstone_core_format::content::segment_items::valid_id(id))
    else {
        return Ok(());
    };
    let mut db = super::store::open(root)?;
    let tx = db.transaction()?;
    tx.execute("INSERT OR IGNORE INTO suppressed VALUES (?)", [id])?;
    tx.execute(
        "UPDATE accounts SET erased=erased+1 WHERE did=(SELECT did FROM items WHERE id=?)",
        [id],
    )?;
    tx.execute("DELETE FROM media WHERE item=?", [id])?;
    tx.execute("DELETE FROM items WHERE id=?", [id])?;
    tx.commit()?;
    Ok(())
}

pub(super) fn publish(
    root: &Path,
    id: &str,
    day: &str,
    segment: &str,
    stream: &str,
    files: &[std::path::PathBuf],
) -> Result<()> {
    let segments = [crate::CreatedSegment {
        day: day.to_owned(),
        segment: segment.to_owned(),
        stream: stream.to_owned(),
        hints: StreamHints {
            kind: Some(Kind::Imported(ImportSource::Named("bluesky".into()))),
            host: None,
            platform: None,
        },
    }];
    let publication = crate::publish::publish(crate::publish::PublicationInput {
        journal: root,
        import_dir: None,
        import_id: id,
        importer: "bluesky",
        revision: None,
        segments: &segments,
        files_created: files,
        index_only: &[],
        may_write_record: None,
    })
    .map_err(|_| Error::Storage)?;
    if publication.status != crate::publish::PublicationStatus::Success {
        return Err(Error::Storage);
    }
    Ok(())
}
