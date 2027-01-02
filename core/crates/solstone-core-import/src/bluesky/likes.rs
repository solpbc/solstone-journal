// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A review is a frozen, owner-local list. Only confirmed entries cross a
//! restart. Each has its Trash id before the first move, including on retry.

use super::{
    landing::PREFIX,
    reader,
    store::{self, Error, Result},
};
use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_journal_io::{FileLock, LockError, LockOptions, hold_lock};
use solstone_core_removals::{Action, OperationId, Page, Surface, Unit};
use solstone_core_trash::{self as trash, Chosen, Item, State, TrashError};
use std::{collections::BTreeSet, path::Path, time::Duration};

const SURFACE: Surface = Surface::Web {
    page: Page::Settings,
};
const PAGE: usize = 32;
// Bound how long a single operation keeps the activity lease. On large
// journals the admission census costs much more than the moves themselves.
const BATCH: usize = 256;
const LIKE: &str = "app.bsky.feed.like";

struct Entry {
    id: String,
    cid: String,
    day: String,
    segment: String,
    revision: i64,
}

impl Entry {
    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            cid: row.get(1)?,
            day: row.get(2)?,
            segment: row.get(3)?,
            revision: row.get(4)?,
        })
    }

    fn chosen(&self) -> Result<Chosen> {
        if !solstone_core_format::content::segment_items::valid_id(&self.id)
            || !solstone_core_journal_io::paths::is_day_key(&self.day)
            || !solstone_core_journal_io::paths::is_segment_key(&self.segment)
        {
            return Err(Error::Invalid);
        }
        let stream = format!("{PREFIX}{}", self.id);
        let path = solstone_core_retention::layout::segment_rel(&self.day, &stream, &self.segment);
        Ok(Chosen {
            unit: Unit::Segment {
                day: self.day.clone(),
                stream,
                segment: self.segment.clone(),
            },
            paths: vec![path],
            label: None,
        })
    }

    fn target(&self, root: &Path, db: &Connection, did: &str) -> Result<String> {
        let record = reader::like_record(root, db, &self.id, &self.day, &self.segment)
            .ok_or(Error::Changed)?;
        if record.did != did
            || record.cid != self.cid
            || record.collection() != LIKE
            || !record.uri.starts_with(&format!("at://{did}/{LIKE}/"))
        {
            return Err(Error::Changed);
        }
        record
            .value
            .pointer("/subject/uri")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(Error::Changed)
    }
}

pub struct Review {
    operation: OperationId,
    did: String,
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub start: usize,
    pub end: usize,
    pub all: bool,
    pub exceptions: Vec<usize>,
}

impl Review {
    pub fn open(root: &Path, did: String) -> Result<Self> {
        let db = store::reader(root)?.ok_or(Error::Changed)?;
        let revision = if store::has_table(&db, "like_changes")? {
            "coalesce((SELECT revision FROM like_changes WHERE id=items.id),0)"
        } else {
            "0"
        };
        let entries = db
            .prepare(&format!(
                "SELECT id,cid,day,segment,{revision} FROM items
            WHERE did=? AND kind=? AND held=0 ORDER BY day DESC, segment DESC, id"
            ))?
            .query_map(params![did, LIKE], Entry::read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if entries.is_empty() {
            return Err(Error::Changed);
        }
        Ok(Self {
            did,
            entries,
            operation: OperationId::fresh(Timestamp::now()),
        })
    }

    pub fn page(
        &self,
        root: &Path,
        from: Option<&str>,
        through: Option<&str>,
        offset: usize,
    ) -> Result<Value> {
        for day in [from, through].into_iter().flatten() {
            if !solstone_core_journal_io::paths::is_day_key(day) {
                return Err(Error::Invalid);
            }
        }
        let start = through.map_or(0, |day| {
            self.entries.partition_point(|v| v.day.as_str() > day)
        });
        let end = from.map_or(self.entries.len(), |day| {
            self.entries.partition_point(|v| v.day.as_str() >= day)
        });
        if start > end || offset > end - start {
            return Err(Error::Invalid);
        }
        let db = store::reader(root)?.ok_or(Error::Changed)?;
        let rows=self.entries.get(start+offset..end).ok_or(Error::Invalid)?.iter().take(PAGE).enumerate().map(|(i,e)|{
            json!({"index":i+start+offset,"day":e.day,"time":e.segment,"target":e.target(root,&db,&self.did).ok()})
        }).collect::<Vec<_>>();
        Ok(
            json!({"operation":self.operation.as_str(),"did":self.did,"start":start,"end":end,"first":self.entries.last().map(|e|&e.day),
            "last":self.entries.first().map(|e|&e.day),"rows":rows,"days":trash::erase_after_days(root)}),
        )
    }

    pub fn confirm(&self, root: &Path, choice: Choice) -> Result<()> {
        let range = choice.start..choice.end;
        let entries = self.entries.get(range.clone()).ok_or(Error::Invalid)?;
        let exceptions: BTreeSet<_> = choice.exceptions.iter().copied().collect();
        if exceptions.len() != choice.exceptions.len()
            || exceptions.iter().any(|i| !range.contains(i))
        {
            return Err(Error::Invalid);
        }
        let count = if choice.all {
            entries.len() - exceptions.len()
        } else {
            exceptions.len()
        };
        if count == 0 {
            return Err(Error::Invalid);
        }
        let mut db = store::open(root)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if waiting(&tx, &self.did)? {
            return Err(Error::Busy);
        }
        tx.execute("DELETE FROM like_moves WHERE did=?", [&self.did])?;
        tx.execute(
            "INSERT OR REPLACE INTO like_jobs(did,operation,total) VALUES(?,?,?)",
            params![
                self.did,
                self.operation.as_str(),
                i64::try_from(count).map_err(|_| Error::Invalid)?
            ],
        )?;
        {
            let mut insert = tx.prepare(
                "INSERT INTO like_moves(trash_id,did,id,cid,day,segment,revision)
                SELECT 'likes-'||lower(hex(randomblob(16))),did,id,cid,day,segment,? FROM items
                WHERE id=? AND did=? AND kind=? AND cid=? AND day=? AND segment=? AND held=0
                AND coalesce((SELECT revision FROM like_changes WHERE id=items.id),0)=?",
            )?;
            for (i, e) in range.zip(entries) {
                if exceptions.contains(&i) != choice.all {
                    insert.execute(params![
                        e.revision, e.id, self.did, LIKE, e.cid, e.day, e.segment, e.revision
                    ])?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
}

fn waiting(db: &Connection, did: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM like_moves WHERE did=? AND state IN ('waiting','stalled'))",
        [did],
        |r| r.get(0),
    )?)
}

pub fn retry(root: &Path, operation: &str) -> Result<()> {
    let db = store::open(root)?;
    if db.execute(
        "UPDATE like_moves SET state='waiting' WHERE state='stalled' AND did IN
        (SELECT did FROM like_jobs WHERE operation=?)",
        [operation],
    )? == 0
    {
        return Err(Error::Changed);
    }
    Ok(())
}

pub fn recover(root: &Path, did: &str, operation: &str) -> Result<()> {
    let mut db = store::open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let recovery = OperationId::fresh(Timestamp::now());
    if waiting(&tx, did)?
        || tx.execute(
            "UPDATE like_jobs SET recovery=?,
        total=(SELECT count(*) FROM like_moves WHERE did=? AND state='moved')
        WHERE did=? AND operation=? AND recovery IS NULL",
            params![recovery.as_str(), did, did, operation],
        )? != 1
        || tx.execute(
            "UPDATE like_moves SET state='waiting' WHERE did=? AND state='moved'",
            [did],
        )? == 0
    {
        return Err(Error::Changed);
    }
    tx.commit()?;
    Ok(())
}

pub(super) fn status(db: &Connection, did: &str) -> Result<Option<Value>> {
    if !store::has_table(db, "like_jobs")? {
        return Ok(None);
    }
    Ok(db.query_row("SELECT operation,recovery,total,
        (SELECT count(*) FROM like_moves WHERE did=?1 AND state IN ('waiting','stalled')),
        (SELECT count(*) FROM like_moves WHERE did=?1 AND state IN ('moved','back')),
        EXISTS(SELECT 1 FROM like_moves WHERE did=?1 AND state='stalled')
        FROM like_jobs WHERE did=?1",[did],|r|{
        let total:i64=r.get(2)?;
        let left:i64=r.get(3)?;
        let done:i64=r.get(4)?;
        Ok(json!({"stalled":r.get::<_,bool>(5)?,"operation":r.get::<_,String>(0)?,"recovering":r.get::<_,Option<String>>(1)?.is_some(),
            "total":total,"left":left,"done":done,"skipped":total.saturating_sub(left+done)}))
    }).optional()?)
}

// Acquired before the segment hold, including when the ordinary Trash sweep
// resumes a publication. Restoring from Settings still works after the next job.
pub(crate) fn hold(root: &Path, item: &Item) -> Result<Option<FileLock>> {
    if !item.id.starts_with("likes-") {
        return Ok(None);
    }
    let db = store::reader(root)?.ok_or(Error::Changed)?;
    let Unit::Segment { stream, .. } = &item.unit else {
        return Err(Error::Changed);
    };
    let id = stream.strip_prefix(PREFIX).ok_or(Error::Changed)?;
    let did: String = db.query_row("SELECT did FROM items WHERE id=?", [id], |r| r.get(0))?;
    hold_account(root, &did).map(Some)
}

fn hold_account(root: &Path, did: &str) -> Result<FileLock> {
    let lock = root
        .join("imports/bluesky-source")
        .join(store::identity_key(did));
    hold_lock(
        lock,
        LockOptions {
            timeout: Duration::from_secs(5),
            ..Default::default()
        },
    )
    .map_err(|error| match error {
        LockError::Timeout(_) => Error::Busy,
        _ => Error::Storage,
    })
}

// Called immediately before rename with both holds and the Trash lock.
pub(crate) fn check_move(root: &Path, item: &Item) -> Result<()> {
    if item.state != State::Detaching || !item.id.starts_with("likes-") {
        return Ok(());
    }
    let db = store::reader(root)?.ok_or(Error::Changed)?;
    let (entry,did)=db.query_row("SELECT m.id,m.cid,m.day,m.segment,m.revision,m.did FROM like_moves m
        JOIN like_jobs j ON j.did=m.did JOIN items i ON i.id=m.id
        LEFT JOIN like_changes c ON c.id=m.id WHERE m.trash_id=? AND j.operation=? AND j.recovery IS NULL
        AND m.state='waiting' AND i.kind=? AND i.did=m.did AND i.held=0 AND i.cid=m.cid
        AND i.day=m.day AND i.segment=m.segment AND coalesce(c.revision,0)=m.revision",
        params![item.id,item.operation,LIKE],|r|Ok((Entry::read(r)?,r.get::<_,String>(5)?)))
        .optional()?.ok_or(Error::Changed)?;
    let chosen = entry.chosen()?;
    if chosen.unit != item.unit || chosen.paths != item.paths {
        return Err(Error::Changed);
    }
    entry.target(root, &db, &did)?;
    Ok(())
}

type Row = (Entry, String, String, Option<String>);

fn group(
    root: &Path,
    db: &Connection,
    did: &str,
    rows: &[Row],
    segments: &crate::segment_trash::ImportSegments<'_>,
    made: &crate::made_from::MadeFromIt,
) -> Result<bool> {
    use solstone_core_retention::{Target, made_from::MadeFrom, recording_trash};
    let Some((_, _, operation, recovery)) = rows.first() else {
        return Ok(false);
    };
    if rows.len() < 2 {
        return Ok(false);
    }
    let _source = hold_account(root, did)?;
    let mut choices = Vec::new();
    let mut targets = Vec::new();
    for (entry, id, op, back) in rows {
        if op != operation || back != recovery || !id.starts_with("likes-") {
            return Ok(false);
        }
        let chosen = entry.chosen()?;
        let Unit::Segment {
            day,
            stream,
            segment,
        } = &chosen.unit
        else {
            return Ok(false);
        };
        let owner: Option<String> = db
            .query_row("SELECT did FROM items WHERE id=?", [&entry.id], |r| {
                r.get(0)
            })
            .optional()?;
        if owner.as_deref() != Some(did) {
            return Ok(false);
        }
        targets.push(Target {
            day: day.clone(),
            stream: stream.clone(),
            dir: segment.clone(),
        });
        choices.push((id.clone(), chosen));
    }
    if recovery.is_none() {
        made.before_delete(root)
    }
    let hold = segments
        .recordings
        .hold_batch(root, &targets)
        .map_err(unheld)?;
    // A watched folder needs an additional source lock before any segment
    // lock. Let the single-item path handle it in the usual order.
    for ((id, chosen), target) in choices.iter().zip(&targets) {
        let Some(path) = chosen.paths.first() else {
            return Ok(false);
        };
        let marker = Path::new("talents").join(solstone_core_format::folder::FOLDER_ACTIVITY_FILE);
        if solstone_core_segment::is_folder_stream(root, &target.stream)
            || root.join(path).join(&marker).try_exists()?
            || (recovery.is_some()
                && trash::held_file(root, id, path)
                    .map_err(|_| Error::Storage)?
                    .join(&marker)
                    .try_exists()?)
        {
            return Ok(false);
        }
    }
    let _entity =
        solstone_core_entity::faceprints::hold_source_removal(root).map_err(|_| Error::Storage)?;
    let request = trash::ReservedGroup {
        choices,
        operation,
        recovery: recovery.as_deref(),
        surface: SURFACE,
    };
    let detached = recovery.is_none();
    let mut remaining = targets.iter();
    let files = std::cell::RefCell::new(Vec::new());
    made.start_group();
    let result = request.try_move(
        root,
        segments,
        &hold,
        |item, paths| {
            let target = remaining.next().ok_or("missing recording")?;
            let change = if detached {
                recording_trash::recording_left(root, target, paths.to_vec(), item)?;
                trash::Change::Detached
            } else {
                recording_trash::put_back_in_stream(root, item, target)?;
                trash::Change::Attached
            };
            files.borrow_mut().extend_from_slice(paths);
            made.recordings_changed(root, item, change, std::slice::from_ref(target))
        },
        |items| {
            made.finish_group(root);
            recording_trash::queue_days(root, &targets)?;
            enqueue_files(root, &files.borrow())?;
            let commit = || -> Result<()> {
                let tx = db.unchecked_transaction()?;
                for ((entry, _, _, _), item) in rows.iter().zip(items) {
                    super::landing::change_held(&tx, &entry.id, detached, Some(item))?;
                }
                tx.commit()?;
                Ok(())
            };
            commit().map_err(|e| e.code().to_owned())
        },
    );
    // A failed group still owes its earlier items their day notifications.
    made.finish_group(root);
    match result {
        Ok(true) if detached => {
            let tx = db.unchecked_transaction()?;
            for (_, id, _, _) in rows {
                tx.execute(
                    "UPDATE like_moves SET state='moved' WHERE trash_id=? AND state='waiting'",
                    [id],
                )?;
            }
            tx.commit()?;
            Ok(true)
        }
        Ok(moved) => Ok(moved),
        Err(error) if error.busy() => Err(Error::Busy),
        Err(_) => Err(Error::Storage),
    }
}

fn enqueue_files(root: &Path, files: &[String]) -> std::result::Result<(), String> {
    std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for chunk in files.chunks(files.len().div_ceil(8).max(1)) {
            workers.push(
                std::thread::Builder::new()
                    .spawn_scoped(scope, move || {
                        chunk.iter().try_for_each(|path| {
                            solstone_core_indexer_store::todo::enqueue_path(root, Path::new(path))
                        })
                    })
                    .map_err(|e| e.to_string())?,
            );
        }
        for worker in workers {
            worker
                .join()
                .map_err(|_| "search queue worker stopped")?
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}

fn unheld(reason: solstone_core_retention::door::Unheld) -> Error {
    match reason {
        solstone_core_retention::door::Unheld::Busy(_) => Error::Busy,
        solstone_core_retention::door::Unheld::Failed(_) => Error::Storage,
    }
}

fn batch(root: &Path, db: &Connection, did: &str) -> Result<bool> {
    let mut query = db.prepare(
        "SELECT m.id,cid,day,segment,revision,trash_id,operation,recovery
        FROM like_moves m JOIN like_jobs j USING(did) WHERE did=? AND state='waiting' LIMIT ?",
    )?;
    let rows = query
        .query_map(
            params![did, i64::try_from(BATCH).map_err(|_| Error::Invalid)?],
            |r| {
                Ok((
                    Entry::read(r)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<String>>(7)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if rows.is_empty() {
        return Ok(false);
    }
    crate::trash_kinds::with_segment_batch(root, |segments, made| {
        let kinds: &[&dyn trash::Kind] = &[segments];
        for rows in rows.chunks(32) {
            if group(root, db, did, rows, segments, made)? {
                continue;
            }
            for (entry, id, operation, recovery) in rows {
                let chosen = entry.chosen()?;
                let outcome = if let Some(recovery) = recovery.as_deref() {
                    match trash::item(root, id).map_err(|_| Error::Storage)? {
                        Some(item)
                            if item.unit == chosen.unit
                                && item.operation.as_deref() == Some(operation.as_str()) =>
                        {
                            trash::attach_in(
                                root,
                                kinds,
                                id,
                                Action::Recover,
                                SURFACE,
                                &OperationId::recorded(recovery),
                            )
                        }
                        _ => Err(TrashError::NotInTrash),
                    }
                } else {
                    trash::detach_reserved(
                        root,
                        kinds,
                        id,
                        chosen,
                        Action::SegmentDelete,
                        SURFACE,
                        &OperationId::recorded(operation.as_str()),
                    )
                };
                let state = match outcome {
                    Ok(_) if recovery.is_some() => "back",
                    Ok(_) => "moved",
                    Err(error) if error.busy() => return Err(Error::Busy),
                    Err(TrashError::Held(reason)) if reason == "busy" => return Err(Error::Busy),
                    Err(TrashError::Held(reason)) if reason == "changed" || reason == "invalid" => {
                        "skipped"
                    }
                    // An unavailable hold (including entity trust) needn't mean
                    // the like changed. Keep the remaining choices for Retry.
                    Err(TrashError::Held(_) | TrashError::Unfinished(_) | TrashError::Io(_)) => {
                        return Err(Error::Storage);
                    }
                    Err(_) => "skipped",
                };
                db.execute(
                    "UPDATE like_moves SET state=? WHERE trash_id=? AND state='waiting'",
                    params![state, id],
                )?;
            }
        }
        Ok(true)
    })
    .map_err(unheld)?
}

/// Works even with only disconnected accounts. A second runner never repeats
/// an in-flight row. A stopped batch is retried on the next wake.
pub fn resume(root: &Path) -> Result<()> {
    let Some(db) = store::reader(root)? else {
        return Ok(());
    };
    if !store::has_table(&db, "like_jobs")? {
        return Ok(());
    }
    let accounts = db
        .prepare("SELECT did FROM like_jobs")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut pending = accounts;
    let mut failed = false;
    while !pending.is_empty() {
        let mut again = Vec::new();
        for did in pending {
            if !waiting(&db, &did)? {
                continue;
            }
            let path = root
                .join("imports/bluesky-source")
                .join(format!("likes-{}", store::identity_key(&did)));
            let runner = hold_lock(
                path,
                LockOptions {
                    timeout: Duration::ZERO,
                    ..Default::default()
                },
            );
            let writer = store::open(root)?;
            let result = match &runner {
                Ok(_) => batch(root, &writer, &did),
                Err(LockError::Timeout(_)) => continue,
                Err(_) => Err(Error::Storage),
            };
            match result {
                Ok(true) => again.push(did),
                Err(Error::Busy) => {
                    std::thread::sleep(Duration::from_millis(250));
                    again.push(did);
                }
                Ok(false) => (),
                Err(_) => {
                    failed = true;
                    writer.execute(
                        "UPDATE like_moves SET state='stalled' WHERE did=? AND state='waiting'",
                        [did],
                    )?;
                }
            }
        }
        pending = again;
    }
    if failed { Err(Error::Storage) } else { Ok(()) }
}
