// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Fetch and land selected email attachments as raw segment inputs (`att_<id>.<ext>`)
//! for Sense to read asynchronously.
//!
//! Landed `conversation_transcript.jsonl` files are never rewritten here; live
//! per-item state is derived from `items/<id>/` and `att_<id>.<ext>`.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::segment_items::{
    self, INDEX_FILE, ITEMS_DIR, REF_FILE, live_parent as live,
};
use solstone_core_journal_io::{AtomicWriteOptions, LockOptions, atomic_replace, hold_lock};

use crate::attachment_parts::{
    AUTO_ENCODED_LIMIT, AttachmentCandidate, CandidateDisposition, HARD_LIMIT, candidates,
};
use crate::cache::HeaderCache;
use crate::choice::{AttachmentScope, Choice};
use crate::error::{EmailError, Result};
use crate::imap::ImapSource;
use crate::model::{Header, choose_body};
use crate::select::Decision;
use crate::store::{self, AccountIdentity, LandedRecord};
use crate::sync::{BatchPublishHook, CreatedEmailSegment};

mod choices;
mod publication;
pub(crate) use choices::progress;
pub use choices::{CandidateCounts, FilePreview, FileProgress, preview, queue_item};

pub(crate) const SQLITE_BUSY_TIMEOUT: Duration = Duration::from_secs(5);

fn storage(e: impl std::fmt::Display) -> EmailError {
    EmailError::Storage(e.to_string())
}

pub(super) fn sync_directory(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        solstone_core_journal_io::entry::sync_root(dir).map_err(storage)
    }
    #[cfg(not(unix))]
    {
        if fs::symlink_metadata(dir).map_err(storage)?.is_dir() {
            Ok(())
        } else {
            Err(storage("expected email attachment directory"))
        }
    }
}

fn open_db(root: &Path) -> Result<Connection> {
    store::ensure_private_dir(&store::config_dir(root))?;
    let mut db = Connection::open(db_path(root))?;
    // Set busy_timeout BEFORE any DDL so concurrent queue_item / sync opens wait cleanly.
    // Standard rollback journal (DELETE) avoids -wal/-shm hazards on read-only opens.
    db.busy_timeout(SQLITE_BUSY_TIMEOUT)?;
    let ready: i64 = db.query_row(
        "SELECT COUNT(*) FROM sqlite_master
         WHERE type='table' AND name IN ('items','checked','requests','forecast_images','reports','raw_notices','vacated')",
        [],
        |r| r.get(0),
    )?;
    if ready < 7 {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS items (
            id TEXT PRIMARY KEY, day TEXT NOT NULL, segment TEXT NOT NULL, info TEXT NOT NULL, installing INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS vacated (
               id TEXT PRIMARY KEY, day TEXT NOT NULL, segment TEXT NOT NULL, run TEXT NOT NULL,
               dest_day TEXT NOT NULL, dest_segment TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS raw_notices (id TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS checked (
            account TEXT NOT NULL, key TEXT NOT NULL, policy TEXT NOT NULL,
            PRIMARY KEY(account,key));
            CREATE TABLE IF NOT EXISTS requests (id TEXT PRIMARY KEY, source_key TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS forecast_images (account TEXT NOT NULL, id TEXT NOT NULL, PRIMARY KEY(account,id));
            CREATE TABLE IF NOT EXISTS reports (
            account TEXT PRIMARY KEY, estimated INTEGER NOT NULL DEFAULT 0, actual INTEGER NOT NULL DEFAULT 0,
            done INTEGER NOT NULL DEFAULT 0, total INTEGER NOT NULL DEFAULT 0);",
        )?;
        tx.commit()?;
    }
    // Old picks without mailbox provenance stay on disk. A new
    // explicit pick can replace one after the transcript proves ownership.
    let has_account = |conn: &Connection| {
        conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('requests') WHERE name='account')",
            [],
            |row| row.get::<_, bool>(0),
        )
    };
    if !has_account(&db)? {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if !has_account(&tx)? {
            tx.execute("ALTER TABLE requests ADD COLUMN account TEXT", [])?;
        }
        tx.commit()?;
    }
    Ok(db)
}

/// Pending notices are independent of the fetch policy and its checked
/// keys. A crash after installing a file must not require another download.
pub(crate) fn acknowledge(root: &Path, segments: &[CreatedEmailSegment]) -> Result<()> {
    if segments.iter().all(|s| s.attachment_files.is_empty()) {
        return Ok(());
    }
    let mut db = open_db(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for path in segments.iter().flat_map(|s| &s.attachment_files) {
        if let Some((id, _)) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(segment_items::parse_raw_attachment_name)
        {
            tx.execute("DELETE FROM raw_notices WHERE id=?1", [id])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub(crate) fn replay_notices(root: &Path, hook: Option<BatchPublishHook<'_>>) -> Result<()> {
    let Some(publish) = hook else { return Ok(()) };
    if !db_path(root).is_file() {
        return Ok(());
    }
    let db = open_db(root)?;
    let mut notices = BTreeMap::new();
    let mut pending = Vec::new();
    {
        let mut stmt=db.prepare("SELECT n.id,i.day,i.segment FROM raw_notices n LEFT JOIN items i ON n.id=i.id WHERE i.installing IS NULL OR i.installing=0")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let day: Option<String> = row.get(1)?;
            let segment: Option<String> = row.get(2)?;
            pending.push((id, day, segment));
        }
    }
    // Release the SQLite reader before taking the segment lock. A local
    // retry records its notice under this lock before resetting the verdict.
    for (id, day, segment) in pending {
        if let (Some(day), Some(segment)) = (day, segment)
            && let Some(dir) = segment_dir(root, &day, &segment).filter(|d| live(d))
        {
            let _lock = hold_lock(&dir, LockOptions::default()).map_err(storage)?;
            if live(&dir)
                && let Some(raw) = segment_items::find_raw_attachment(&dir, &id)
                && !segment_items::is_settled(&dir, &id)
            {
                notices
                    .entry((day.clone(), segment.clone()))
                    .or_insert_with(|| CreatedEmailSegment {
                        day,
                        segment,
                        file: dir.join("conversation_transcript.jsonl"),
                        attachment_files: Vec::new(),
                        transcript_created: false,
                    })
                    .attachment_files
                    .push(raw);
            } else {
                db.execute("DELETE FROM raw_notices WHERE id=?1", [id])?;
            }
        } else {
            db.execute("DELETE FROM raw_notices WHERE id=?1", [id])?;
        }
    }
    let batch: Vec<_> = notices.into_values().collect();
    if !batch.is_empty() && publish("", &batch)? {
        acknowledge(root, &batch)?;
    }
    Ok(())
}

fn segment_dir(root: &Path, day: &str, segment: &str) -> Option<PathBuf> {
    if !solstone_core_format::segment::is_date_key(day)
        || solstone_core_format::segment::segment_key(segment).as_deref() != Some(segment)
    {
        return None;
    }
    solstone_core_journal_io::resolve_segment_exact(root, day, store::EMAIL_STREAM, segment)
        .ok()
        .flatten()
}

pub(crate) fn occurrence_id(account: &str, h: &Header, c: &AttachmentCandidate<'_>) -> String {
    let mut hash = Sha256::new();
    for input in [account, h.key.as_str()] {
        hash.update((input.len() as u64).to_be_bytes());
        hash.update(input.as_bytes());
    }
    for n in &c.part.path {
        hash.update(n.to_be_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn context(role: CandidateDisposition) -> &'static str {
    match role {
        CandidateDisposition::InlineDecorative => "decoration",
        CandidateDisposition::InlineUncertain => "uncertain",
        CandidateDisposition::Unsupported => "unsupported",
        CandidateDisposition::Eligible | CandidateDisposition::TooLarge => "authored",
    }
}

fn occurrence_metadata(
    account: &str,
    header: &Header,
    candidate: &AttachmentCandidate<'_>,
    id: &str,
) -> Value {
    let part = candidate.part;
    let mut row = json!({
        "name": candidate.name,
        "attachment_id": id,
        "encoded_bytes": part.size,
        "sender": header.from.first().map(crate::model::Addr::label),
        "mime": part.mime,
        "part_path": part.path,
        "mailbox_reference": crate::model::Reference::of(account, header),
    });
    if candidate.inline {
        row["inline_context"] = context(candidate.disposition).into();
        row["inline"] = true.into();
    }
    row
}

fn initial_state(candidate: &AttachmentCandidate<'_>, allowed: bool) -> &'static str {
    match candidate.disposition {
        CandidateDisposition::Unsupported => "unsupported",
        CandidateDisposition::InlineDecorative => "decorative",
        _ if candidate.part.size > HARD_LIMIT as u64 => "over_limit",
        _ if !allowed => "names_only",
        CandidateDisposition::TooLarge => "too_large",
        CandidateDisposition::InlineUncertain => "ambiguous",
        CandidateDisposition::Eligible => "pending",
    }
}

/// Populate full immutable attachment occurrence metadata + initial `state` on a
/// freshly built exchange turn (or its `reply_to` parent) at landing time.
pub(crate) fn populate_initial_attachments(
    side: &mut Value,
    identity: &AccountIdentity,
    header: &Header,
    html: Option<&str>,
    parent: Option<&str>,
    allowed: bool,
) {
    let list = crate::attachment_parts::candidates_with_parent(header, html, parent);
    if list.is_empty() {
        return;
    }
    let storage_key = identity.storage_key();
    let rows: Vec<Value> = list
        .into_iter()
        .map(|c| {
            let id = occurrence_id(&storage_key, header, &c);
            let mut row = occurrence_metadata(&identity.account, header, &c, &id);
            row["state"] = initial_state(&c, allowed).into();
            row
        })
        .collect();
    side["attachments"] = Value::Array(rows);
}

pub(super) struct Worker<'a> {
    pub(super) root: &'a Path,
    pub(super) account: &'a str,
    pub(super) requested: HashSet<String>,
    pub(super) source: &'a mut dyn ImapSource,
    pub(super) choice: &'a Choice,
    pub(super) db: Connection,
    pub(super) headers: HeaderCache,
}

impl Worker<'_> {
    #[allow(clippy::too_many_arguments)]
    fn side(
        &mut self,
        side: &Value,
        sent_key: &str,
        is_reply_to: bool,
        header_key: &str,
        allowed: bool,
        rec: &LandedRecord,
        prefetched_html: Option<&str>,
        phase1_index: &mut BTreeMap<String, String>,
        phase1_dirty: &mut bool,
        added_by_host: &mut BTreeMap<(String, String), Vec<PathBuf>>,
        completed_requested: &mut Vec<String>,
    ) -> Result<bool> {
        let Some(mut h) = self.headers.get(header_key)? else {
            return Ok(false);
        };
        let stored_arr = side.get("attachments").and_then(Value::as_array);
        let mut list = candidates(&h, prefetched_html);
        if list.is_empty() {
            let has_stored_inline = stored_arr.is_some_and(|arr| {
                arr.iter()
                    .any(|r| r.get("inline").and_then(Value::as_bool) == Some(true))
            });
            if !has_stored_inline {
                return Ok(false);
            }
            match self
                .source
                .refresh_inline_attachments(&mut h, prefetched_html.unwrap_or("cid:"))
            {
                Ok(true) => {
                    self.headers.update_header(&h)?;
                    list = candidates(&h, prefetched_html);
                    if list.is_empty() {
                        return Ok(false);
                    }
                }
                Ok(false) => return Ok(false),
                Err(err) => {
                    if let Some(reason) = err.attention_reason() {
                        let _ = crate::sync::record_attention(self.root, reason);
                        return Err(err);
                    }
                    if err.is_transient() {
                        return Ok(true);
                    }
                    if matches!(err, EmailError::Cancelled) {
                        return Err(err);
                    }
                    return Ok(false);
                }
            }
        }
        let mut known_by_id: HashMap<String, &Value> = HashMap::new();
        if let Some(arr) = stored_arr {
            for (raw_idx, r) in arr.iter().enumerate() {
                let fallback = phase1_index
                    .get(&segment_items::phase1_index_key(
                        sent_key,
                        is_reply_to,
                        raw_idx,
                    ))
                    .map(String::as_str);
                if let Some(id) = segment_items::attachment_id_from_row(r, fallback) {
                    known_by_id.insert(id.to_owned(), r);
                }
            }
        }

        // Legacy Phase 1 rows only stored `{name, inline}` without `attachment_id`.
        // Record `(sent_key, side, raw_array_index) -> occurrence_id` in `items/index.json`
        // so readers can link upgraded items without rewriting `conversation_transcript.jsonl`.
        let mut matched_by_pos: HashMap<String, &Value> = HashMap::new();
        if let Some(arr) = stored_arr {
            let has_missing_id = arr.iter().any(|r| {
                r.get("attachment_id").and_then(Value::as_str).is_none()
                    && r.get("item_ref").and_then(Value::as_str).is_none()
            });
            if has_missing_id {
                let mut used_indices = HashSet::new();
                for (cand_idx, c) in list.iter().enumerate() {
                    let id = occurrence_id(self.account, &h, c);
                    if known_by_id.contains_key(id.as_str()) {
                        continue;
                    }
                    let pos = arr
                        .get(cand_idx)
                        .filter(|r| {
                            !used_indices.contains(&cand_idx)
                                && r.get("attachment_id").is_none()
                                && r.get("name").and_then(Value::as_str) == Some(c.name.as_str())
                        })
                        .map(|_| cand_idx)
                        .or_else(|| {
                            arr.iter().enumerate().find_map(|(raw_idx, r)| {
                                (!used_indices.contains(&raw_idx)
                                    && r.get("attachment_id").is_none()
                                    && r.get("item_ref").is_none()
                                    && r.get("name").and_then(Value::as_str)
                                        == Some(c.name.as_str())
                                    && r.get("inline").and_then(Value::as_bool).unwrap_or(false)
                                        == c.inline)
                                    .then_some(raw_idx)
                            })
                        });
                    if let Some(raw_idx) = pos {
                        used_indices.insert(raw_idx);
                        let key = segment_items::phase1_index_key(sent_key, is_reply_to, raw_idx);
                        if phase1_index.get(&key).map(String::as_str) != Some(id.as_str()) {
                            phase1_index.insert(key, id.clone());
                            *phase1_dirty = true;
                        }
                        matched_by_pos.insert(id, &arr[raw_idx]);
                    }
                }
            }
        }

        let needs_context = prefetched_html.is_none()
            && list.iter().any(|c| {
                let id = occurrence_id(self.account, &h, c);
                let prev = known_by_id
                    .get(id.as_str())
                    .copied()
                    .or_else(|| matched_by_pos.get(&id).copied());
                c.inline
                    && (allowed || self.requested.contains(&id))
                    && prev.and_then(|v| v.get("inline_context")).is_none()
            });
        let mut left_out = false;
        let fetched_html = if needs_context {
            match choose_body(&h.tree).html {
                Some(part) => match self.source.fetch_texts(&[(&h, &part)]) {
                    Ok(mut v) => {
                        left_out = self.source.left_out(&h);
                        v.pop().flatten()
                    }
                    Err(err) => {
                        if let Some(reason) = err.attention_reason() {
                            let _ = crate::sync::record_attention(self.root, reason);
                            return Err(err);
                        }
                        if err.is_transient() {
                            return Ok(true);
                        }
                        if matches!(err, EmailError::Cancelled) {
                            return Err(err);
                        }
                        None
                    }
                },
                None => None,
            }
        } else {
            None
        };
        let html = prefetched_html.or(fetched_html.as_deref());
        let final_list = if fetched_html.is_some() {
            candidates(&h, html)
        } else {
            list
        };

        let mut had_transient = false;
        for mut c in final_list {
            let id = occurrence_id(self.account, &h, &c);
            // Its message can't be read now. That settles only a file the owner asked for.
            if left_out && !self.requested.contains(&id) {
                had_transient = true;
                continue;
            }
            let previous = known_by_id
                .get(id.as_str())
                .copied()
                .or_else(|| matched_by_pos.get(&id).copied());
            let prior_ctx = previous
                .and_then(|v| v.get("inline_context"))
                .and_then(Value::as_str);
            // The immutable occurrence was classified with the full parent
            // during landing. This pass has only the child HTML.
            if c.inline
                && (c.disposition == CandidateDisposition::InlineUncertain
                    || (c.disposition == CandidateDisposition::InlineDecorative
                        && prior_ctx == Some("authored")
                        && known_by_id.contains_key(id.as_str())))
            {
                c.disposition = match prior_ctx {
                    Some("decoration") => CandidateDisposition::InlineDecorative,
                    Some("authored") if c.part.size > AUTO_ENCODED_LIMIT as u64 => {
                        CandidateDisposition::TooLarge
                    }
                    Some("authored") => CandidateDisposition::Eligible,
                    _ => c.disposition,
                };
            }
            match self.land_item(
                rec,
                &h,
                &c,
                &id,
                allowed,
                previous,
                added_by_host,
                completed_requested,
            )? {
                publication::ItemOutcome::Done => {}
                publication::ItemOutcome::TransientRetry => {
                    had_transient = true;
                }
            }
        }
        Ok(had_transient)
    }
}

fn policy_key(choice: &Choice) -> String {
    format!("v3-{:?}-{}", choice.attachments, choice.keep_originals)
}

fn upsert_reports(db: &Connection, account: &str, done: usize, total: usize) -> Result<()> {
    db.execute(
        "INSERT INTO reports(account, estimated, actual, done, total) VALUES (?3, 0, 0, ?1, ?2)
         ON CONFLICT(account) DO UPDATE SET done=excluded.done, total=excluded.total",
        params![done as i64, total as i64, account],
    )?;
    Ok(())
}

fn write_phase1_index(dir: &Path, index: &BTreeMap<String, String>) -> Result<()> {
    let _lock = hold_lock(dir, LockOptions::default()).map_err(storage)?;
    if !live(dir) {
        return Ok(());
    }
    let items = dir.join(ITEMS_DIR);
    match fs::symlink_metadata(&items) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(storage("items path is not a regular directory")),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&items).map_err(storage)?;
        }
        Err(err) => return Err(storage(err)),
    }
    let bytes = serde_json::to_vec(index).map_err(storage)?;
    atomic_replace(
        items.join(INDEX_FILE),
        &bytes,
        AtomicWriteOptions::default(),
    )
    .map_err(storage)?;
    sync_directory(&items)?;
    Ok(())
}

fn parse_rows(source: &str) -> Result<Vec<Value>> {
    source
        .lines()
        .map(|l| serde_json::from_str(l).map_err(storage))
        .collect()
}

type SegmentRecordGroups<'a> =
    BTreeMap<(&'a str, &'a str), HashMap<&'a str, (&'a LandedRecord, &'a Decision)>>;

/// Fetch and land selected attachments for freshly created segments right BEFORE
/// `on_batch` publishes them, so normal exchanges arrive with `conversation_transcript.jsonl`
/// and `att_<id>.<ext>` together and are thought once. Adds to `deferred` the exchanges
/// whose files a reader with its own retries could not get.
#[allow(clippy::too_many_arguments)]
pub(crate) fn land_new_segments(
    root: &Path,
    source: &mut dyn ImapSource,
    identity: &AccountIdentity,
    choice: &Choice,
    decisions: &[Decision],
    batch_landed: &[LandedRecord],
    prefetched_html: &HashMap<String, String>,
    created_segments: &mut Vec<CreatedEmailSegment>,
    deferred: &mut HashSet<String>,
) -> Result<()> {
    if choice.attachments == AttachmentScope::Names || batch_landed.is_empty() {
        return Ok(());
    }
    let storage_key = identity.storage_key();
    let db = open_db(root)?;
    let policy = policy_key(choice);
    let selected: HashMap<&str, &Decision> = decisions
        .iter()
        .filter(|d| {
            choice.includes_decision(d) && identity.matches_decision_account(&d.reference.account)
        })
        .map(|d| (d.key.as_str(), d))
        .collect();
    let mut by_seg: SegmentRecordGroups<'_> = BTreeMap::new();
    for rec in batch_landed {
        if let Some(&d) = selected.get(rec.key.as_str()) {
            by_seg
                .entry((rec.day.as_str(), rec.segment.as_str()))
                .or_default()
                .insert(rec.key.as_str(), (rec, d));
        }
    }
    if by_seg.is_empty() {
        return Ok(());
    }
    let mut worker = Worker {
        root,
        account: &storage_key,
        requested: HashSet::new(),
        source,
        choice,
        db,
        headers: HeaderCache::open(&store::header_cache_path(root))?,
    };
    let mut seg_index: HashMap<(String, String), usize> = created_segments
        .iter()
        .enumerate()
        .map(|(idx, seg)| ((seg.day.clone(), seg.segment.clone()), idx))
        .collect();

    for ((day, segment), group) in by_seg {
        if store::is_cancel_requested(root) {
            return Err(EmailError::Cancelled);
        }
        let Some(dir) = segment_dir(root, day, segment).filter(|d| live(d)) else {
            continue;
        };
        let raw = fs::read_to_string(dir.join("conversation_transcript.jsonl")).map_err(storage)?;
        let rows = parse_rows(&raw)?;
        let mut phase1_index = segment_items::read_phase1_index(&dir);
        let mut phase1_dirty = false;
        let mut added_by_host: BTreeMap<(String, String), Vec<PathBuf>> = BTreeMap::new();
        let mut completed_requested = Vec::new();
        let mut checked_keys: Vec<(&str, Option<&str>)> = Vec::new();

        for row in rows.iter().skip(1) {
            let Some((rec, d)) = row
                .pointer("/email/key")
                .and_then(Value::as_str)
                .and_then(|k| group.get(k))
            else {
                continue;
            };
            let mut had_transient = worker.side(
                row,
                &d.key,
                false,
                &d.key,
                choice.attachments != AttachmentScope::Names,
                rec,
                prefetched_html.get(&d.key).map(String::as_str),
                &mut phase1_index,
                &mut phase1_dirty,
                &mut added_by_host,
                &mut completed_requested,
            )?;
            if let (Some(parent), Some(reply)) = (&d.parent.parent_key, row.get("reply_to")) {
                had_transient |= worker.side(
                    reply,
                    &d.key,
                    true,
                    parent,
                    choice.attachments == AttachmentScope::Both,
                    rec,
                    prefetched_html.get(parent).map(String::as_str),
                    &mut phase1_index,
                    &mut phase1_dirty,
                    &mut added_by_host,
                    &mut completed_requested,
                )?;
            }
            if !had_transient {
                checked_keys.push((d.key.as_str(), d.parent.parent_key.as_deref()));
            } else if worker.source.retries_requests() {
                deferred.insert(d.key.clone());
            }
        }
        if phase1_dirty {
            write_phase1_index(&dir, &phase1_index)?;
        }
        for ((h_day, h_seg), paths) in added_by_host {
            if let Some(&idx) = seg_index.get(&(h_day.clone(), h_seg.clone())) {
                for p in paths {
                    if !created_segments[idx].attachment_files.contains(&p) {
                        created_segments[idx].attachment_files.push(p);
                    }
                }
            } else {
                // Only possible if a shared parent retry targeted a prior segment.
                if let Some(dir) = segment_dir(root, &h_day, &h_seg).filter(|d| live(d)) {
                    seg_index.insert((h_day.clone(), h_seg.clone()), created_segments.len());
                    created_segments.push(CreatedEmailSegment {
                        day: h_day,
                        segment: h_seg,
                        file: dir.join("conversation_transcript.jsonl"),
                        attachment_files: paths,
                        transcript_created: false,
                    });
                }
            }
        }
        if !checked_keys.is_empty() {
            let tx = worker
                .db
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            for (key, parent_key) in checked_keys {
                let pkey = parent_key.unwrap_or("");
                tx.execute(
                    "INSERT OR REPLACE INTO checked(account, key, policy)
                     SELECT ?1, ?2, ?3
                     WHERE NOT EXISTS (
                         SELECT 1 FROM requests WHERE account = ?1 AND (source_key = ?2 OR (?4 != '' AND source_key = ?4))
                     )",
                    params![storage_key, key, policy, pkey],
                )?;
            }
            tx.commit()?;
        }
    }
    Ok(())
}

/// True when `attachment-state.sqlite` contains a pending manual request ID not yet
/// attempted in the current sync loop.
pub(crate) fn has_unattempted_requests(
    root: &Path,
    account: &str,
    attempted: &HashSet<String>,
) -> Result<bool> {
    if !db_path(root).is_file() {
        return Ok(false);
    }
    let db = open_db(root)?;
    let mut stmt = db.prepare("SELECT id FROM requests WHERE account=?1")?;
    let rows = stmt.query_map([account], |r| r.get::<_, String>(0))?;
    for row in rows {
        if !attempted.contains(&row?) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Fetch and land attachments for already-landed exchanges whose policy has not yet been
/// checked under `v3-` (upgrades, transient fetch retries, manual `queue_item` requests,
/// and one-time migration of legacy `failed`/`pending`/`reader_unavailable` rows).
/// Never calls any reader/OCR/model, never yields to Sense's backlog or pause, and never
/// rewrites `conversation_transcript.jsonl`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn enrich(
    root: &Path,
    source: &mut dyn ImapSource,
    identity: &AccountIdentity,
    choice: &Choice,
    decisions: &[Decision],
    landed: &[LandedRecord],
    on_batch: Option<BatchPublishHook<'_>>,
    attempted_requests: &mut HashSet<String>,
    deferred: &HashSet<String>,
) -> Result<()> {
    let storage_key = identity.storage_key();
    let db = open_db(root)?;
    let policy = policy_key(choice);
    // Count even a request whose last eligible reply disappeared. Snapshot
    // before checked so a concurrent queue invalidation gets another pass.
    let requested: HashSet<String> = db
        .prepare("SELECT id FROM requests WHERE account=?1")?
        .query_map([&storage_key], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<_>>()?;
    attempted_requests.extend(requested.iter().cloned());

    let checked: HashSet<String> = db
        .prepare("SELECT key FROM checked WHERE account=?1 AND policy=?2")?
        .query_map(params![storage_key, policy], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let selected: HashMap<_, _> = decisions
        .iter()
        .filter(|d| {
            choice.includes_decision(d) && identity.matches_decision_account(&d.reference.account)
        })
        .map(|d| (d.key.as_str(), d))
        .collect();
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
        .strftime("%Y%m%d")
        .to_string();
    let mut groups: SegmentRecordGroups<'_> = BTreeMap::new();
    let mut eligible = 0usize;
    let mut done = 0usize;
    let mut history_total = 0usize;
    let mut history_done = 0usize;
    for rec in landed {
        if rec.mailbox_id.as_ref().is_some_and(|id| id != &storage_key)
            || (identity.imap_id.is_some() && rec.mailbox_id.is_none())
        {
            continue;
        }
        if let Some(&d) = selected.get(rec.key.as_str()) {
            eligible += 1;
            let historical = rec.day < today;
            history_total += usize::from(historical);
            if checked.contains(&rec.key) {
                done += 1;
                history_done += usize::from(historical);
                continue;
            }
            // Its retries ran out earlier in this sync, so the next one asks again,
            // unless the owner has asked for a file since.
            if deferred.contains(&rec.key) && requested.is_empty() {
                continue;
            }
            groups
                .entry((rec.day.as_str(), rec.segment.as_str()))
                .or_default()
                .insert(rec.key.as_str(), (rec, d));
        }
    }
    upsert_reports(&db, &storage_key, done, eligible)?;
    let save_progress = |history_done: usize| -> Result<()> {
        let mut state = store::read_state(root)?;
        if (state.file_history_done, state.file_history_total) != (history_done, history_total) {
            state.file_history_done = history_done;
            state.file_history_total = history_total;
            store::write_state(root, &state)?;
        }
        Ok(())
    };
    save_progress(history_done)?;
    if groups.is_empty() {
        return Ok(());
    }
    let mut worker = Worker {
        root,
        account: &storage_key,
        requested,
        source,
        choice,
        db,
        headers: HeaderCache::open(&store::header_cache_path(root))?,
    };
    for ((day, segment), group) in groups.into_iter().rev() {
        if store::is_cancel_requested(root) {
            return Err(EmailError::Cancelled);
        }
        let is_history = day < today.as_str();
        let Some(dir) = segment_dir(root, day, segment).filter(|dir| live(dir)) else {
            // A segment can come back through the owner's Restore action.
            // Leave the check open without bringing any content back ourselves.
            done += group.len();
            upsert_reports(&worker.db, &storage_key, done, eligible)?;
            if is_history {
                history_done += group.len();
                save_progress(history_done)?;
            }
            continue;
        };
        let file = dir.join("conversation_transcript.jsonl");
        let before = fs::read_to_string(&file).map_err(storage)?;
        let rows = parse_rows(&before)?;
        if !rows
            .first()
            .is_some_and(|r| identity.owns_transcript_header(r))
        {
            continue;
        }
        let mut phase1_index = segment_items::read_phase1_index(&dir);
        let mut phase1_dirty = false;
        let mut checked_keys: Vec<(&str, Option<&str>)> = Vec::new();
        let mut added_by_host: BTreeMap<(String, String), Vec<PathBuf>> = BTreeMap::new();
        let mut completed_requested: Vec<String> = Vec::new();
        let mut run_id = "";

        for row in rows.iter().skip(1) {
            let Some((rec, d)) = row
                .pointer("/email/key")
                .and_then(Value::as_str)
                .and_then(|key| group.get(key))
            else {
                continue;
            };
            let mut had_transient = worker.side(
                row,
                &d.key,
                false,
                &d.key,
                choice.attachments != AttachmentScope::Names,
                rec,
                None,
                &mut phase1_index,
                &mut phase1_dirty,
                &mut added_by_host,
                &mut completed_requested,
            )?;
            if let (Some(parent), Some(reply)) = (&d.parent.parent_key, row.get("reply_to")) {
                had_transient |= worker.side(
                    reply,
                    &d.key,
                    true,
                    parent,
                    choice.attachments == AttachmentScope::Both,
                    rec,
                    None,
                    &mut phase1_index,
                    &mut phase1_dirty,
                    &mut added_by_host,
                    &mut completed_requested,
                )?;
            }
            if !had_transient {
                checked_keys.push((d.key.as_str(), d.parent.parent_key.as_deref()));
            }
            run_id = &rec.run_id;
        }

        if phase1_dirty {
            write_phase1_index(&dir, &phase1_index)?;
        }

        if !added_by_host.is_empty()
            && let Some(publish) = on_batch
        {
            let notices: Vec<CreatedEmailSegment> = added_by_host
                .into_iter()
                .filter_map(|((h_day, h_seg), paths)| {
                    let h_dir = segment_dir(root, &h_day, &h_seg)?;
                    Some(CreatedEmailSegment {
                        day: h_day,
                        segment: h_seg,
                        file: h_dir.join("conversation_transcript.jsonl"),
                        attachment_files: paths,
                        transcript_created: false,
                    })
                })
                .collect();
            if !notices.is_empty() && publish(run_id, &notices)? {
                acknowledge(root, &notices)?;
            }
        }

        let tx = worker
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        // 1. Delete ONLY IDs from our pass-start snapshot `worker.requested` that were
        //    actually landed, re-settled, or dropped (deleted host) — never sweep a
        //    concurrently queued sibling request.
        for id in completed_requested {
            worker.requested.remove(&id);
            tx.execute(
                "DELETE FROM requests WHERE id=?1 AND account=?2",
                params![id, storage_key],
            )?;
        }
        // 2. THEN conditionally insert `checked` guarded against any still-pending
        //    request (including a concurrent `queue_item` arriving during this pass).
        let mut newly_checked = 0usize;
        for (key, parent_key) in checked_keys {
            let pkey = parent_key.unwrap_or("");
            let inserted = tx.execute(
                "INSERT OR REPLACE INTO checked(account, key, policy)
                 SELECT ?1, ?2, ?3
                 WHERE NOT EXISTS (
                     SELECT 1 FROM requests WHERE account = ?1 AND (source_key = ?2 OR (?4 != '' AND source_key = ?4))
                 )",
                params![storage_key, key, policy, pkey],
            )?;
            if inserted > 0 {
                newly_checked += 1;
            }
        }
        done += newly_checked;
        upsert_reports(&tx, &storage_key, done, eligible)?;
        tx.commit()?;
        if is_history && newly_checked > 0 {
            history_done += newly_checked;
            save_progress(history_done)?;
        }
    }
    Ok(())
}

fn db_path(root: &Path) -> PathBuf {
    store::config_dir(root).join("attachment-state.sqlite")
}

/// Return every attachment `occurrence_id` currently hosted inside `(day, segment)`.
pub(crate) fn hosted_item_ids_in_segment(
    root: &Path,
    day: &str,
    segment: &str,
) -> Result<Vec<String>> {
    if !db_path(root).is_file() {
        return Ok(Vec::new());
    }
    let db = open_db(root)?;
    let mut stmt = db.prepare("SELECT id FROM items WHERE day=?1 AND segment=?2")?;
    let ids = stmt
        .query_map(params![day, segment], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids)
}

/// Map every hosted attachment `occurrence_id` in `attachment-state.sqlite` to its `(day, segment)`.
pub(crate) fn hosted_item_locations(root: &Path) -> Result<HashMap<String, (String, String)>> {
    if !db_path(root).is_file() {
        return Ok(HashMap::new());
    }
    let db = open_db(root)?;
    let mut stmt = db.prepare("SELECT id, day, segment FROM items")?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                (r.get::<_, String>(1)?, r.get::<_, String>(2)?),
            ))
        })?
        .collect::<rusqlite::Result<HashMap<_, _>>>()?;
    Ok(rows)
}

/// Called after the files are gone, while the transcript can still name
/// them on retry. Never forget an item already moved to another host.
pub fn forget_removed_files(root: &Path, day: &str, segment: &str, ids: &[String]) -> Result<()> {
    if !db_path(root).is_file() {
        return Ok(());
    }
    let mut db = open_db(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for id in ids {
        if tx.execute(
            "DELETE FROM items WHERE id=?1 AND day=?2 AND segment=?3",
            params![id, day, segment],
        )? > 0
        {
            tx.execute("DELETE FROM requests WHERE id=?1", [id])?;
            tx.execute("DELETE FROM raw_notices WHERE id=?1", [id])?;
        }
    }
    tx.commit()?;
    Ok(())
}

/// Remove `attachment-state.sqlite` bookkeeping for mailbox-deleted messages
/// and deleted attachment items so un-trashing on the provider re-extracts them cleanly.
pub(crate) fn forget_deleted_state(
    root: &Path,
    account: &str,
    deleted_sent_keys: &[String],
    deleted_parent_keys: &[String],
    deleted_item_ids: &[String],
) -> Result<()> {
    if !db_path(root).is_file() {
        return Ok(());
    }
    if deleted_sent_keys.is_empty() && deleted_parent_keys.is_empty() && deleted_item_ids.is_empty()
    {
        return Ok(());
    }
    let mut db = open_db(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for key in deleted_sent_keys {
        tx.execute(
            "DELETE FROM checked WHERE account=?1 AND key=?2",
            params![account, key],
        )?;
        tx.execute(
            "DELETE FROM requests WHERE source_key=?1 AND account=?2",
            params![key, account],
        )?;
    }
    for key in deleted_parent_keys {
        tx.execute(
            "DELETE FROM requests WHERE source_key=?1 AND account=?2",
            params![key, account],
        )?;
    }
    for id in deleted_item_ids {
        tx.execute("DELETE FROM items WHERE id=?1", params![id])?;
        tx.execute(
            "DELETE FROM requests WHERE id=?1 AND account=?2",
            params![id, account],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Acquire two distinct segment locks in deterministic `(day, segment)` sorted order
/// to prevent lock-order inversions during relocation.
fn lock_two_segments(
    a_coord: (&str, &str),
    a_dir: &Path,
    b_coord: (&str, &str),
    b_dir: &Path,
) -> Result<(
    solstone_core_journal_io::FileLock,
    solstone_core_journal_io::FileLock,
)> {
    if a_coord <= b_coord {
        let first = hold_lock(a_dir, LockOptions::default()).map_err(storage)?;
        let second = hold_lock(b_dir, LockOptions::default()).map_err(storage)?;
        Ok((first, second))
    } else {
        let first = hold_lock(b_dir, LockOptions::default()).map_err(storage)?;
        let second = hold_lock(a_dir, LockOptions::default()).map_err(storage)?;
        Ok((first, second))
    }
}

/// Copy a hosted item (`att_<id>.*` and non-`ref.json` files inside `items/<id>/`)
/// atomically into a surviving segment — including when `dst/items/<id>` already
/// exists holding `ref.json`. Copies `att_<id>.*` and all item files (writing
/// `*_transcript.md` LAST) BEFORE removing `dst/items/<id>/ref.json`.
fn copy_hosted_item_into_destination(
    src_seg: &Path,
    dst_seg: &Path,
    id: &str,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    // 1. Copy any regular non-symlink raw `att_<id>.<ext>` files first.
    let mut copied_raw = Vec::new();
    for raw_src in segment_items::find_all_raw_attachments(src_seg, id) {
        let Some(name) = raw_src.file_name() else {
            continue;
        };
        let raw_dst = dst_seg.join(name);
        if !fs::symlink_metadata(&raw_dst).is_ok_and(|m| m.is_file()) {
            let bytes = fs::read(&raw_src).map_err(storage)?;
            atomic_replace(&raw_dst, &bytes, AtomicWriteOptions::default()).map_err(storage)?;
        }
        copied_raw.push(raw_dst);
    }
    if !copied_raw.is_empty() {
        sync_directory(dst_seg)?;
    }

    // 2. Copy regular non-`ref.json`, non-dot files inside `items/<id>/`, writing
    //    `*_transcript.md` commit files last.
    let src_item = src_seg.join(ITEMS_DIR).join(id);
    let dst_items = dst_seg.join(ITEMS_DIR);
    match fs::symlink_metadata(&dst_items) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(storage("destination items path is not a regular directory")),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&dst_items).map_err(storage)?;
        }
        Err(err) => return Err(storage(err)),
    }
    let dst_final = dst_items.join(id);
    if segment_items::published_item(dst_seg, id).is_none()
        && fs::symlink_metadata(&src_item).is_ok_and(|m| m.is_dir())
    {
        match fs::symlink_metadata(&dst_final) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Err(storage("destination item path is not a regular directory")),
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&dst_final).map_err(storage)?;
            }
            Err(err) => return Err(storage(err)),
        }
        let mut regular_files = Vec::new();
        let mut transcript_files = Vec::new();
        for entry in fs::read_dir(&src_item).map_err(storage)? {
            let entry = entry.map_err(storage)?;
            let name = entry.file_name();
            let Some(name_str) = name.to_str() else {
                continue;
            };
            if name_str.starts_with('.') || name_str == REF_FILE {
                continue;
            }
            let path = entry.path();
            if !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
                continue;
            }
            if name_str.ends_with("_transcript.md") {
                transcript_files.push((name, path));
            } else {
                regular_files.push((name, path));
            }
        }
        regular_files.sort_by(|a, b| a.0.cmp(&b.0));
        transcript_files.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, path) in regular_files.into_iter().chain(transcript_files) {
            let bytes = fs::read(&path).map_err(storage)?;
            atomic_replace(dst_final.join(&name), &bytes, AtomicWriteOptions::default())
                .map_err(storage)?;
        }
        sync_directory(&dst_final)?;
    }

    // 3. Remove any pre-existing `ref.json` on the newly promoted host AFTER all
    //    files and raw `att_<id>.*` are durably installed.
    let dst_ref = dst_final.join(REF_FILE);
    match fs::remove_file(&dst_ref) {
        Ok(()) => sync_directory(&dst_final)?,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(storage(err)),
    }

    let transcripts = published_transcript_files(&dst_final);
    let pending = segment_items::pending_raw_attachments(dst_seg);
    let pending_raw: Vec<PathBuf> = pending
        .unread
        .into_iter()
        .chain(pending.waiting)
        .chain(pending.needs_cleanup)
        .filter(|item| item.id == id)
        .map(|item| item.path)
        .collect();
    Ok((transcripts, pending_raw))
}

fn published_transcript_files(item_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(item_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if fs::symlink_metadata(&path).is_ok_and(|m| m.is_file())
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with("_transcript.md"))
        {
            out.push(path);
        }
    }
    out.sort();
    out
}

/// Outcome of relocating shared parent attachments out of segments losing turns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelocationOutcome {
    /// Newly copied published attachment transcript files to index.
    pub reindex_paths: Vec<PathBuf>,
    /// Relocated unread raw `att_<id>.<ext>` files `(dst_day, dst_segment, path)`
    /// that callers should announce via `observe.observing`.
    pub pending_raw_files: Vec<(String, String, PathBuf)>,
    /// Old host locations `(src_day, src_seg, item_id)` whose copy was relocated
    /// elsewhere and should be removed from a surviving partially-edited source segment.
    pub vacated_host_items: Vec<(String, String, String)>,
}

/// Relocate any shared parent attachment hosted inside `removing_segments` that is
/// still referenced by surviving live exchanges in other segments (excluding exchanges in
/// `stripping_replies`, identified by segment path and sent key).
///
/// Supports immutable `attachment_id`-only rows, upgraded Phase 1 `items/index.json`
/// rows, and legacy `item_ref` rows without rewriting `conversation_transcript.jsonl`.
/// Writes `items/<id>/ref.json` on secondary surviving segments and copies both
/// `items/<id>/` and `att_<id>.*` under sorted dual-segment locks.
pub fn relocate_shared_items_before_removal(
    root: &Path,
    removing_segments: &[(String, String)],
    removing_sent_keys: &HashSet<String>,
    stripping_replies: &HashSet<(String, String)>,
) -> Result<RelocationOutcome> {
    if removing_segments.is_empty() || !db_path(root).is_file() {
        return Ok(RelocationOutcome::default());
    }
    let mut pending = RelocationOutcome::default();
    {
        let db = open_db(root)?;
        let mut stmt=db.prepare("SELECT v.id,v.day,v.segment,v.run,v.dest_day,v.dest_segment FROM vacated v
            JOIN items i ON v.id=i.id AND v.dest_day=i.day AND v.dest_segment=i.segment AND i.installing=0")?;
        let mut rows = stmt.query([])?;
        let mut landed = None;
        while let Some(row) = rows.next()? {
            let src = (row.get::<_, String>(1)?, row.get::<_, String>(2)?);
            if !removing_segments.contains(&src) {
                continue;
            }
            if landed.is_none() {
                landed = Some(store::read_landed(root)?);
            }
            let run: String = row.get(3)?;
            if !landed.as_ref().is_some_and(|records| {
                records.iter().any(|r| {
                    r.day == src.0
                        && r.segment == src.1
                        && r.run_id == run
                        && removing_sent_keys.contains(&r.key)
                })
            }) {
                continue;
            }
            let id: String = row.get(0)?;
            let dst_day: String = row.get(4)?;
            let dst_seg: String = row.get(5)?;
            let Some(dir) = segment_dir(root, &dst_day, &dst_seg).filter(|d| live(d)) else {
                return Err(EmailError::Storage(
                    "relocated attachment unavailable".into(),
                ));
            };
            let item = dir.join(ITEMS_DIR).join(&id);
            let raws = segment_items::find_all_raw_attachments(&dir, &id);
            let source = segment_dir(root, &src.0, &src.1)
                .ok_or_else(|| storage("invalid attachment source"))?;
            if (!item.is_dir() && raws.is_empty())
                || (segment_items::published_item(&source, &id).is_some()
                    && segment_items::published_item(&dir, &id).is_none())
            {
                return Err(EmailError::Storage("relocated attachment missing".into()));
            }
            pending
                .reindex_paths
                .extend(published_transcript_files(&item));
            pending.pending_raw_files.extend(
                raws.into_iter()
                    .map(|path| (dst_day.clone(), dst_seg.clone(), path)),
            );
            pending.vacated_host_items.push((src.0, src.1, id));
        }
    }
    let moved = move_shared_items(
        root,
        removing_segments,
        removing_sent_keys,
        stripping_replies,
    )?;
    pending.reindex_paths.extend(moved.reindex_paths);
    pending.pending_raw_files.extend(moved.pending_raw_files);
    pending.vacated_host_items.extend(moved.vacated_host_items);
    Ok(pending)
}

pub(crate) fn acknowledge_relocation(
    root: &Path,
    removed: &[String],
    segments: &[String],
) -> Result<()> {
    if !db_path(root).is_file() || (removed.is_empty() && segments.is_empty()) {
        return Ok(());
    }
    let mut db = open_db(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for id in removed {
        tx.execute("DELETE FROM vacated WHERE id=?1", [id])?;
    }
    for rel in segments {
        tx.execute(
            "DELETE FROM vacated WHERE day || '/import.email/' || segment = ?1",
            [rel],
        )?;
    }
    tx.commit()?;
    Ok(())
}

fn move_shared_items(
    root: &Path,
    removing_segments: &[(String, String)],
    removing_sent_keys: &HashSet<String>,
    stripping_replies: &HashSet<(String, String)>,
) -> Result<RelocationOutcome> {
    if removing_segments.is_empty() || !db_path(root).is_file() {
        return Ok(RelocationOutcome::default());
    }
    let removing_set: HashSet<(&str, &str)> = removing_segments
        .iter()
        .map(|(d, s)| (d.as_str(), s.as_str()))
        .collect();
    let mut db = open_db(root)?;
    let mut hosted: HashMap<String, (String, String)> = HashMap::new();
    {
        let mut stmt = db.prepare("SELECT id, day, segment FROM items")?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (id, day, seg) in rows {
            if removing_set.contains(&(day.as_str(), seg.as_str())) {
                hosted.insert(id, (day, seg));
            }
        }
    }
    if hosted.is_empty() {
        return Ok(RelocationOutcome::default());
    }

    let landed = store::read_landed(root)?;
    let mut surviving_segs: BTreeMap<(String, String), &str> = BTreeMap::new();
    let mut kept_in_own_host: HashSet<String> = HashSet::new();
    for rec in &landed {
        if segment_dir(root, &rec.day, &rec.segment).is_some_and(|d| live(&d)) {
            surviving_segs.insert((rec.day.clone(), rec.segment.clone()), &rec.segment_rel);
        }
    }
    if surviving_segs.is_empty() {
        return Ok(RelocationOutcome::default());
    }

    let mut refs_by_item: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for ((day, seg), &segment_rel) in &surviving_segs {
        let Some(dir) = segment_dir(root, day, seg) else {
            continue;
        };
        let file = dir.join("conversation_transcript.jsonl");
        let Ok(raw) = fs::read_to_string(&file) else {
            continue;
        };
        let Ok(rows) = parse_rows(&raw) else {
            continue;
        };
        let phase1_index = segment_items::read_phase1_index(&dir);
        for row in rows.iter().skip(1) {
            let Some(sent_key) = row.pointer("/email/key").and_then(Value::as_str) else {
                continue;
            };
            let losing = removing_set.contains(&(day.as_str(), seg.as_str()));
            if losing && removing_sent_keys.contains(sent_key) {
                continue;
            }
            if !stripping_replies.is_empty()
                && stripping_replies.contains(&(segment_rel.to_owned(), sent_key.to_owned()))
            {
                continue;
            }
            if let Some(atts) = row
                .pointer("/reply_to/attachments")
                .and_then(Value::as_array)
            {
                for (raw_idx, att) in atts.iter().enumerate() {
                    let fallback = phase1_index
                        .get(&segment_items::phase1_index_key(sent_key, true, raw_idx))
                        .map(String::as_str);
                    if let Some(item_id) = segment_items::attachment_id_from_row(att, fallback)
                        && let Some((h_day, h_seg)) = hosted.get(item_id)
                    {
                        if h_day == day && h_seg == seg {
                            kept_in_own_host.insert(item_id.to_owned());
                        } else {
                            let list = refs_by_item.entry(item_id.to_owned()).or_default();
                            let coord = (day.clone(), seg.clone());
                            if !list.contains(&coord) {
                                list.push(coord);
                            }
                        }
                    }
                }
            }
        }
    }
    refs_by_item.retain(|id, _| !kept_in_own_host.contains(id));

    if refs_by_item.is_empty() {
        return Ok(RelocationOutcome::default());
    }

    let mut reindex_paths = Vec::new();
    let mut pending_raw_files = Vec::new();
    let mut vacated_host_items = Vec::new();

    for (id, targets) in &refs_by_item {
        let Some((src_day, src_seg)) = hosted.get(id) else {
            continue;
        };
        let Some(src_dir) = segment_dir(root, src_day, src_seg) else {
            continue;
        };
        let Some((dst_day, dst_seg)) = targets.first() else {
            continue;
        };
        let Some(dst_dir) = segment_dir(root, dst_day, dst_seg).filter(|d| live(d)) else {
            continue;
        };
        let (installed_files, dst_pending_raw) = {
            let _locks = lock_two_segments(
                (src_day.as_str(), src_seg.as_str()),
                &src_dir,
                (dst_day.as_str(), dst_seg.as_str()),
                &dst_dir,
            )?;
            let src_item = src_dir.join(ITEMS_DIR).join(id);
            let has_src_dir = fs::symlink_metadata(&src_item).is_ok_and(|m| m.is_dir());
            let has_src_raw = !segment_items::find_all_raw_attachments(&src_dir, id).is_empty();
            if (!has_src_dir && !has_src_raw) || !live(&dst_dir) {
                continue;
            }
            copy_hosted_item_into_destination(&src_dir, &dst_dir, id)?
        };

        // Update 3rd+ surviving secondary segments' `ref.json` without touching transcripts.
        for (other_day, other_seg) in targets.iter().skip(1) {
            let Some(other_dir) = segment_dir(root, other_day, other_seg).filter(|d| live(d))
            else {
                continue;
            };
            let _lock = hold_lock(&other_dir, LockOptions::default()).map_err(storage)?;
            if live(&other_dir) {
                publication::write_ref_file(&other_dir, id, dst_day, dst_seg)?;
            }
        }

        let run = landed
            .iter()
            .find(|r| r.day == *src_day && r.segment == *src_seg)
            .ok_or_else(|| EmailError::Storage("missing attachment source".into()))?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("INSERT OR REPLACE INTO vacated(id,day,segment,run,dest_day,dest_segment) VALUES (?1,?2,?3,?4,?5,?6)",
            params![id,src_day,src_seg,run.run_id,dst_day,dst_seg])?;
        if !dst_pending_raw.is_empty() {
            tx.execute("INSERT OR IGNORE INTO raw_notices(id) VALUES (?1)", [id])?;
        }
        tx.execute(
            "UPDATE items SET day=?1, segment=?2, installing=0 WHERE id=?3",
            params![dst_day, dst_seg, id],
        )?;
        tx.commit()?;

        vacated_host_items.push((src_day.clone(), src_seg.clone(), id.clone()));
        reindex_paths.extend(installed_files);
        for raw_path in dst_pending_raw {
            pending_raw_files.push((dst_day.clone(), dst_seg.clone(), raw_path));
        }
    }

    Ok(RelocationOutcome {
        reindex_paths,
        pending_raw_files,
        vacated_host_items,
    })
}

#[cfg(test)]
mod init_race_tests {
    use super::*;
    use crate::model::{Location, MessageType, Part, RangePreset, Reference};
    use crate::select::{ParentOutcome, RULES_VERSION};
    use crate::store::{AccountMeta, AuthMode, PROVIDER_GMAIL};

    #[test]
    fn unscoped_file_picks_survive_upgrade_without_becoming_current() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        store::ensure_private_dir(&store::config_dir(root)).unwrap();
        Connection::open(db_path(root))
            .unwrap()
            .execute_batch(
                "CREATE TABLE requests (id TEXT PRIMARY KEY, source_key TEXT NOT NULL);
             INSERT INTO requests VALUES ('old', 'oid:shared');",
            )
            .unwrap();
        let db = open_db(root).unwrap();
        assert!(!has_unattempted_requests(root, "current", &HashSet::new()).unwrap());
        db.execute(
            "INSERT INTO requests(id, source_key, account) VALUES ('new', 'oid:shared', 'current')",
            [],
        )
        .unwrap();
        assert!(has_unattempted_requests(root, "current", &HashSet::new()).unwrap());
        forget_deleted_state(root, "current", &["oid:shared".to_owned()], &[], &[]).unwrap();
        assert!(!has_unattempted_requests(root, "current", &HashSet::new()).unwrap());
        assert!(
            db.query_row(
                "SELECT account IS NULL FROM requests WHERE id='old'",
                [],
                |r| r.get::<_, bool>(0)
            )
            .unwrap()
        );
    }

    fn seed_preview_fixture(root: &Path) -> (Choice, Vec<Decision>, String) {
        let account = "owner@example.test";
        let meta = AccountMeta {
            provider: PROVIDER_GMAIL.to_owned(),
            account: account.to_owned(),
            account_subject: None,
            username: None,
            auth_mode: AuthMode::Password,
            oauth_provider_id: None,
            oauth_issuer: None,
            host: None,
            port: None,
            tls_mode: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
            owner_aliases: Vec::new(),
            scanned_mailboxes: Vec::new(),
            cert_sha256: None,
            connected_at: "2026-12-20T00:00:00Z".to_owned(),
            disconnected_at: None,
            mailbox: "[Gmail]/All Mail".to_owned(),
        };
        store::write_account(root, &meta).unwrap();

        let att_part = Part {
            path: vec![2],
            mime: "application/pdf".to_owned(),
            disposition: Some("attachment".to_owned()),
            filename: Some("notes.pdf".to_owned()),
            size: 1024,
            ..Part::default()
        };
        let header = Header {
            key: "gm:101".to_owned(),
            location: Location {
                mailbox: "[Gmail]/All Mail".to_owned(),
                uid_validity: 1,
                uid: 101,
            },
            message_id: Some("<101@example.test>".to_owned()),
            date_ms: Some(1_700_000_000_000),
            tree: Part {
                path: vec![],
                mime: "multipart/mixed".to_owned(),
                children: vec![
                    Part {
                        path: vec![1],
                        mime: "text/plain".to_owned(),
                        size: 32,
                        ..Part::default()
                    },
                    att_part,
                ],
                ..Part::default()
            },
            ..Header::default()
        };
        let mut cache = HeaderCache::open(&store::header_cache_path(root)).unwrap();
        cache
            .put_page(
                "[Gmail]/All Mail",
                1,
                101,
                1,
                true,
                std::slice::from_ref(&header),
            )
            .unwrap();
        drop(cache);

        let choice = Choice {
            attachments: AttachmentScope::Both,
            keep_originals: false,
            range: RangePreset::All,
            types: MessageType::ALL.to_vec(),
            since_ms: None,
            confirmed_at_ms: 1_700_000_000_000,
            updated_at: "2026-12-20T00:00:00Z".to_owned(),
        };
        let decisions = vec![Decision {
            key: header.key.clone(),
            reference: Reference::of(account, &header),
            outcome: "selected".to_owned(),
            message_type: Some(MessageType::NewMessages),
            reason: None,
            left_out_bucket: None,
            parent: ParentOutcome {
                outcome: "none".to_owned(),
                ..ParentOutcome::default()
            },
            sent_ms: header.date_ms,
            rules_version: RULES_VERSION,
        }];
        let cands = candidates(&header, None);
        assert_eq!(cands.len(), 1);
        let occ_id = occurrence_id(account, &header, &cands[0]);
        (choice, decisions, occ_id)
    }

    #[test]
    fn attachment_state_db_handles_zero_byte_partial_positive_and_corrupt_states() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (choice, decisions, occ_id) = seed_preview_fixture(root);
        let path = db_path(root);

        // 1. Zero-byte DB (between Connection::open and first DDL commit).
        fs::write(&path, b"").unwrap();
        assert_eq!(progress(root, "owner@example.test").unwrap(), None);
        let prev = preview(root, &choice, &decisions).unwrap();
        assert_eq!(prev.sent.files, 1);
        assert_eq!(prev.sent.remaining_files, 1);

        // 2. Partial DB with items only (no reports): progress returns Ok(None).
        fs::remove_file(&path).unwrap();
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(
                "CREATE TABLE items (
                    id TEXT PRIMARY KEY, day TEXT NOT NULL, segment TEXT NOT NULL,
                    info TEXT NOT NULL, installing INTEGER NOT NULL);",
            )
            .unwrap();
            db.execute(
                "INSERT INTO items VALUES (?1,'20261220','seg1','{}',0)",
                [&occ_id],
            )
            .unwrap();
        }
        assert_eq!(progress(root, "owner@example.test").unwrap(), None);

        // 3. open_db repairs partial schema into all 5 tables without losing existing items rows,
        //    and preview's positive twin sees the already-processed attachment (remaining_files == 0).
        {
            let db = open_db(root).unwrap();
            let count: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table'
                     AND name IN ('items','checked','requests','forecast_images','reports')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(count, 5);
        }
        let prev_done = preview(root, &choice, &decisions).unwrap();
        assert_eq!(prev_done.sent.files, 1);
        assert_eq!(prev_done.sent.remaining_files, 0);

        // 4. Symmetric partial DB with reports only (no items): preview succeeds cleanly.
        fs::remove_file(&path).unwrap();
        {
            let db = Connection::open(&path).unwrap();
            db.execute_batch(
                "CREATE TABLE reports (
                    account TEXT PRIMARY KEY, estimated INTEGER NOT NULL DEFAULT 0,
                    actual INTEGER NOT NULL DEFAULT 0, done INTEGER NOT NULL DEFAULT 0,
                    total INTEGER NOT NULL DEFAULT 0);",
            )
            .unwrap();
        }
        let prev_partial = preview(root, &choice, &decisions).unwrap();
        assert_eq!(prev_partial.sent.files, 1);
        assert_eq!(prev_partial.sent.remaining_files, 1);

        // 5. Corrupt bytes fail closed (never masked as Ok(None)).
        fs::write(&path, b"not a sqlite database").unwrap();
        assert!(matches!(
            progress(root, "owner@example.test"),
            Err(EmailError::Sqlite(_))
        ));
        assert!(matches!(
            preview(root, &choice, &decisions),
            Err(EmailError::Sqlite(_))
        ));
    }

    #[test]
    fn attachment_state_open_db_rolls_back_on_last_table_conflict_and_skips_write_lock_when_ready()
    {
        // Rollback witness: conflicting index named `reports` causes final DDL to fail;
        // atomic BEGIN IMMEDIATE must leave `items` uncommitted.
        let conflict_dir = tempfile::tempdir().unwrap();
        let conflict_root = conflict_dir.path();
        store::ensure_private_dir(&store::config_dir(conflict_root)).unwrap();
        {
            let db = Connection::open(db_path(conflict_root)).unwrap();
            db.execute_batch("CREATE TABLE dummy(x INT); CREATE INDEX reports ON dummy(x);")
                .unwrap();
        }
        assert!(matches!(open_db(conflict_root), Err(EmailError::Sqlite(_))));
        {
            let db = Connection::open(db_path(conflict_root)).unwrap();
            let has_items: bool = db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='items')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(!has_items, "partial schema leaked earlier table `items`");
        }

        // Steady-state no-write-lock: an already-initialized DB opens without taking a write lock.
        let ready_dir = tempfile::tempdir().unwrap();
        let ready_root = ready_dir.path();
        drop(open_db(ready_root).unwrap());
        let mut holder = Connection::open(db_path(ready_root)).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let _reopened = open_db(ready_root).unwrap();
        drop(tx);
    }
}
