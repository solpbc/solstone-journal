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
use std::collections::BTreeSet;
use std::path::Path;

pub const PREFIX: &str = "import.bluesky.";
pub const SNAPSHOT: &str = "social.json";
pub const PASSAGE: &str = "social_transcript.md";

pub(super) fn relative_to_root(root: &Path, path: &Path) -> Option<std::path::PathBuf> {
    path.strip_prefix(root)
        .ok()
        .map(Path::to_path_buf)
        .or_else(|| {
            let canonical = solstone_core_journal_io::realpath_non_strict(root).ok()?;
            path.strip_prefix(&canonical).ok().map(Path::to_path_buf)
        })
}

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

fn marker_seq(dir: &Path, stream: &str) -> Result<u64> {
    let marker = std::fs::read(dir.join("stream.json")).map_err(|_| Error::Storage)?;
    let value: serde_json::Value = serde_json::from_slice(&marker).map_err(|_| Error::Storage)?;
    if value["stream"].as_str() != Some(stream) {
        return Err(Error::Storage);
    }
    value["seq"]
        .as_u64()
        .filter(|&seq| seq > 0)
        .ok_or(Error::Storage)
}

fn check_tail_repair(outcome: solstone_core_segment::RepairOutcome) -> Result<()> {
    match outcome {
        solstone_core_segment::RepairOutcome::Repaired
        | solstone_core_segment::RepairOutcome::Unchanged(
            solstone_core_segment::UnchangedReason::AlreadyCurrent,
        )
        | solstone_core_segment::RepairOutcome::NoRecord => Ok(()),
        _ => Err(Error::Storage),
    }
}

fn finish_post_move_bookkeeping<'a>(
    root: &Path,
    old: &solstone_core_segment::RelocationEnd,
    dest: &solstone_core_segment::RelocationEnd,
    days: impl IntoIterator<Item = &'a str>,
) -> Result<()> {
    let mut status = Ok(());
    for location in [old, dest] {
        if solstone_core_indexer_store::todo::enqueue_path(root, &location.path).is_err() {
            status = Err(Error::Storage);
        }
    }
    for day in days {
        if solstone_core_segment::touch_stream_health_marker(root, day).is_err() {
            status = Err(Error::Storage);
        }
    }
    status
}

/// The enclosing write transaction fences this mutation against disconnect.
/// A stream names just this record, including when it moves to a corrected date.
pub(super) fn land(
    root: &Path,
    db: &Connection,
    record: &Record,
    selection: &Selection,
    epoch: i64,
    ops: &dyn crate::publish::PublicationOperations,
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
            if solstone_core_segment::owner_deleted(&dest.path).map_err(|_| Error::Storage)? {
                if old.path.join(SNAPSHOT).is_file() {
                    db.execute(
                        "UPDATE items SET epoch=?,removed=0 WHERE id=?",
                        params![epoch, id],
                    )?;
                }
                return Ok(());
            }
            if old.path.exists() {
                if !old.path.join(SNAPSHOT).is_file() {
                    return Ok(());
                }
                let seq = marker_seq(&old.path, &stream)?;
                let place = |end: &solstone_core_segment::RelocationEnd| {
                    solstone_core_retention::archive_catalog::place_hold(
                        root,
                        &end.day,
                        &end.disk_rel,
                    )
                };
                use solstone_core_retention::archive_catalog::PlaceHold;
                let admit = || {
                    let why = match place(&old).or_else(|| place(&dest)) {
                        None => return Ok(()),
                        Some(PlaceHold::Originals) => "backup refers to one of its places",
                        Some(PlaceHold::Unknown) => "that day's backup record can't be read",
                    };
                    Err(solstone_core_segment::RelocationError::new(why))
                };
                // A post that came with a video can have it offloaded to backup
                // under the post's old date. Keep the post where it is, and the
                // rest of the page moving, while that is so or can't be told.
                let wait = |hold: &dyn std::fmt::Display| {
                    log::warn!("Bluesky post {id} keeps its old date: {hold}");
                    db.execute(
                        "UPDATE items SET epoch=?,removed=0 WHERE id=?",
                        params![epoch, id],
                    )
                };
                // Asked here first, so a post that waits leaves no empty day.
                if let Err(hold) = admit() {
                    wait(&hold)?;
                    return Ok(());
                }
                let outcome = match solstone_core_segment::relocate_segment(
                    &solstone_core_segment::Relocation {
                        journal: root,
                        source: &old,
                        destination: &dest,
                        successor: None,
                        stream: &stream,
                        sequence: seq,
                        locks: LockOptions::default(),
                        admit: &admit,
                    },
                ) {
                    Ok(outcome) => outcome,
                    Err(solstone_core_segment::RelocationRefusal::Held(hold)) => {
                        wait(&hold)?;
                        return Ok(());
                    }
                    Err(_) => return Err(Error::Storage),
                };
                // Once the directory move succeeded, requeue search and mark
                // mutated days before surfacing any post-move step failure.
                let post_move = finish_post_move_bookkeeping(
                    root,
                    &old,
                    &dest,
                    outcome.mutated_days.iter().map(String::as_str),
                );
                outcome.events.map_err(|_| Error::Storage)?;
                check_tail_repair(outcome.tail)?;
                post_move?;
            } else if !dest.path.join(SNAPSHOT).is_file() {
                return Ok(());
            } else {
                // The physical move already completed before an earlier attempt
                // stopped. Validate the marker first, then finish event
                // re-stamping, stream-tail repair, and post-move bookkeeping.
                let seq = marker_seq(&dest.path, &stream)?;
                let events = solstone_core_segment::restamp_relocated_events(root, &dest)
                    .map_err(|_| Error::Storage);
                let tail =
                    check_tail_repair(solstone_core_segment::repair_stream_tail_from_markers(
                        root,
                        &stream,
                        &solstone_core_segment::MarkerTail {
                            last_day: &day,
                            last_segment: &segment,
                            max_seq: seq,
                        },
                        LockOptions::default(),
                    ));
                let post_move = finish_post_move_bookkeeping(
                    root,
                    &old,
                    &dest,
                    BTreeSet::from([old_day.as_str(), day.as_str()]),
                );
                events?;
                tail?;
                post_move?;
            }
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
        if record.collection() == super::repository::STANDARD_DOCUMENT_COLLECTION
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
    publish_with_operations(root, &id, &day, &segment, &stream, &[passage], ops)?;
    db.execute("INSERT INTO items(id,did,kind,cid,day,segment,epoch,thread) VALUES(?,?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET cid=excluded.cid,day=excluded.day,segment=excluded.segment,epoch=excluded.epoch,thread=excluded.thread,removed=0",
        params![id,record.did,record.collection(),record.cid,day,segment,epoch,record.value.pointer("/reply/root/uri").and_then(serde_json::Value::as_str)])?;
    Ok(())
}

pub fn trash_changed(root: &Path, stream: &str, held: bool) -> Result<()> {
    trash_item_changed(root, stream, held, None)
}

pub(crate) fn trash_item_changed(
    root: &Path,
    stream: &str,
    held: bool,
    item: Option<&solstone_core_trash::Item>,
) -> Result<()> {
    let Some(id) = stream
        .strip_prefix(PREFIX)
        .filter(|id| solstone_core_format::content::segment_items::valid_id(id))
    else {
        return Ok(());
    };
    let mut db = super::store::open(root)?;
    let tx = db.transaction()?;
    change_held(&tx, id, held, item)?;
    tx.commit()?;
    Ok(())
}

pub(super) fn change_held(
    tx: &Connection,
    id: &str,
    held: bool,
    item: Option<&solstone_core_trash::Item>,
) -> Result<()> {
    // An unchanged sync does not invalidate a review. A round trip through Trash does.
    tx.execute(
        "INSERT INTO like_changes SELECT id,1 FROM items
                WHERE id=? AND kind='app.bsky.feed.like' AND held<>?
                ON CONFLICT(id) DO UPDATE SET revision=revision+1",
        params![id, held],
    )?;
    tx.execute("UPDATE items SET held=? WHERE id=?", params![held, id])?;
    if !held {
        if let Some(item) = item {
            // Record group recovery before Trash can remove the receipt.
            // An independent restore retires its row instead.
            let operation = item.pending.as_ref().and_then(|p| p.operation.as_deref());
            if tx.execute(
                "UPDATE like_moves SET state='back' WHERE id=? AND trash_id=?
                AND EXISTS(SELECT 1 FROM like_jobs WHERE did=like_moves.did AND recovery=?)",
                params![id, item.id, operation],
            )? == 0
            {
                retire_move(tx, id, Some(&item.id))?;
            }
        }
        // The record may have changed while it was detached. Rescan its
        // collection even if the repository has been quiet since restoration.
        tx.execute(
            "UPDATE pages SET cursor=NULL, head=NULL, finished=0, epoch=epoch+1
                    WHERE (did,kind)=(SELECT did,kind FROM items WHERE id=?)",
            [id],
        )?;
    }

    Ok(())
}

// A receipt should offer only likes still recoverable under its own ids.
fn retire_move(db: &Connection, id: &str, trash_id: Option<&str>) -> Result<()> {
    db.execute(
        "UPDATE like_jobs SET total=total-1 WHERE did=(
        SELECT did FROM like_moves WHERE id=?1 AND (?2 IS NULL OR trash_id=?2)
        AND (state!='skipped' OR like_jobs.recovery IS NULL))",
        params![id, trash_id],
    )?;
    db.execute(
        "DELETE FROM like_moves WHERE id=?1 AND (?2 IS NULL OR trash_id=?2)",
        params![id, trash_id],
    )?;
    db.execute("DELETE FROM like_jobs WHERE total<=0", [])?;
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
    tx.execute("DELETE FROM like_changes WHERE id=?", [id])?;
    retire_move(&tx, id, None)?;
    tx.execute("DELETE FROM items WHERE id=?", [id])?;
    tx.commit()?;
    Ok(())
}

pub(super) fn publish_with_operations(
    root: &Path,
    id: &str,
    day: &str,
    segment: &str,
    stream: &str,
    files: &[std::path::PathBuf],
    ops: &dyn crate::publish::PublicationOperations,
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
    let publication = crate::publish::publish_with_operations(
        crate::publish::PublicationInput {
            journal: root,
            import_dir: None,
            import_id: id,
            importer: "bluesky",
            revision: None,
            segments: &segments,
            files_created: files,
            index_only: &[],
            may_write_record: None,
        },
        ops,
    )
    .map_err(|_| Error::Storage)?;
    if publication.status != crate::publish::PublicationStatus::Success {
        return Err(Error::Storage);
    }
    Ok(())
}
