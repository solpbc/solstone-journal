// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Publish independently readable files inside their selected email exchange.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::segment_items::live_parent as live;
use solstone_core_journal_io::{AtomicWriteOptions, LockOptions, atomic_replace, hold_lock};

use crate::attachment_parts::{
    AUTO_ENCODED_LIMIT, AttachmentCandidate, CandidateDisposition, candidates,
};
use crate::attachment_prepare::{AttachmentPreparer, PreparedAttachment};
use crate::cache::HeaderCache;
use crate::choice::{AttachmentScope, Choice};
use crate::error::{EmailError, Result};
use crate::imap::ImapSource;
use crate::model::{Header, choose_body};
use crate::select::Decision;
use crate::store::{self, LandedRecord};
use crate::sync::{BatchPublishHook, CreatedEmailSegment};

mod choices;
mod publication;
pub use choices::{CandidateCounts, FilePreview, FileProgress, preview, queue_item};
pub(crate) use choices::{progress, record_estimate};

fn storage(e: impl std::fmt::Display) -> EmailError {
    EmailError::Storage(e.to_string())
}

fn open_db(root: &Path) -> Result<Connection> {
    let db = Connection::open(store::config_dir(root).join("attachment-state.sqlite"))?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS items (
        id TEXT PRIMARY KEY, day TEXT NOT NULL, segment TEXT NOT NULL, info TEXT NOT NULL, installing INTEGER NOT NULL);
        CREATE TABLE IF NOT EXISTS checked (
        account TEXT NOT NULL, key TEXT NOT NULL, policy TEXT NOT NULL,
        PRIMARY KEY(account,key));
        CREATE TABLE IF NOT EXISTS requests (id TEXT PRIMARY KEY, source_key TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS forecast_images (account TEXT NOT NULL, id TEXT NOT NULL, PRIMARY KEY(account,id));
        CREATE TABLE IF NOT EXISTS reports (
        account TEXT PRIMARY KEY, estimated INTEGER NOT NULL, actual INTEGER NOT NULL DEFAULT 0,
        done INTEGER NOT NULL DEFAULT 0, total INTEGER NOT NULL DEFAULT 0);",
    )?;
    Ok(db)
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

fn occurrence_id(account: &str, h: &Header, c: &AttachmentCandidate<'_>) -> String {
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

/// Preserve just the local CID role while the selected body is in memory.
pub(crate) fn remember_inline(side: &mut Value, account: &str, h: &Header, html: Option<&str>) {
    let Some(html) = html else {
        return;
    };
    let Some(rows) = side.get_mut("attachments").and_then(Value::as_array_mut) else {
        return;
    };
    for (row, c) in rows.iter_mut().zip(candidates(h, Some(html))) {
        if c.inline {
            row["attachment_id"] = occurrence_id(account, h, &c).into();
            row["inline_context"] = context(c.disposition).into();
        }
    }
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
        "name":candidate.name, "attachment_id":id, "encoded_bytes":part.size,
        "sender":header.from.first().map(crate::model::Addr::label),
        "mime":part.mime, "part_path":part.path, "mailbox_reference":crate::model::Reference::of(account,header)
    });
    if candidate.inline {
        row["inline_context"] = context(candidate.disposition).into();
        row["inline"] = true.into();
    }
    row
}

struct Worker<'a> {
    root: &'a Path,
    account: &'a str,
    requested: HashSet<String>,
    failed_this_pass: HashMap<String, Value>,
    source: &'a mut dyn ImapSource,
    prepared: HashMap<[u8; 32], PreparedAttachment>,
    cached_bytes: usize,
    pdf_unavailable: bool,
    history: bool,
    started: Instant,
    gate_checked: Option<Instant>,
    yield_history: bool,
    choice: &'a Choice,
    db: Connection,
    headers: HeaderCache,
    prepare: &'a AttachmentPreparer<'a>,
}

impl Worker<'_> {
    fn history_waits(&mut self) -> bool {
        if !self.history {
            return false;
        }
        if self.started.elapsed() >= Duration::from_secs(60) {
            return true;
        }
        if self
            .gate_checked
            .is_none_or(|seen| seen.elapsed() >= Duration::from_secs(1))
        {
            self.gate_checked = Some(Instant::now());
            self.yield_history = solstone_core_system::work_policy::WorkPolicy::read(self.root)
                .map_or(true, |p| p.backfill_paused)
                || solstone_core_system::work_inventory::newer_work_pending(self.root)
                    .unwrap_or(true);
        }
        self.yield_history
    }

    fn side(
        &mut self,
        side: &mut Value,
        key: &str,
        allowed: bool,
        rec: &LandedRecord,
        added: &mut Vec<PathBuf>,
    ) -> Result<()> {
        let Some(h) = self.headers.get(key)? else {
            return Ok(());
        };
        let list = candidates(&h, None);
        if list.is_empty() {
            return Ok(());
        }
        let known: HashMap<_, _> = side
            .get("attachments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|r| Some((r.get("attachment_id")?.as_str()?, r)))
            .collect();
        let auto_allowed = allowed && !self.history_waits();
        let needs_context = list.iter().any(|c| {
            let id = occurrence_id(self.account, &h, c);
            c.inline
                && (auto_allowed || self.requested.contains(&id))
                && known
                    .get(id.as_str())
                    .and_then(|v| v.get("inline_context"))
                    .is_none()
        });
        let html = if needs_context {
            choose_body(&h.tree).html.and_then(|part| {
                self.source
                    .fetch_texts(&[(&h, &part)])
                    .ok()?
                    .pop()
                    .flatten()
            })
        } else {
            None
        };
        let mut rows = Vec::new();
        for mut c in candidates(&h, html.as_deref()) {
            let id = occurrence_id(self.account, &h, &c);
            let previous = known.get(id.as_str()).copied();
            let prior = previous.and_then(|v| v["inline_context"].as_str());
            if c.inline && c.disposition == CandidateDisposition::InlineUncertain {
                c.disposition = match prior {
                    Some("decoration") => CandidateDisposition::InlineDecorative,
                    Some("authored") if c.part.size > AUTO_ENCODED_LIMIT as u64 => {
                        CandidateDisposition::TooLarge
                    }
                    Some("authored") => CandidateDisposition::Eligible,
                    _ => c.disposition,
                };
            }
            let mut row = match self.item(rec, &h, &c, allowed, previous, added) {
                Ok(row) => row,
                Err(EmailError::Storage(err)) => {
                    log::warn!("email attachment publication failed: {err}");
                    let mut row = occurrence_metadata(self.account, &h, &c, &id);
                    row["state"] = "failed".into();
                    row["attempted"] = true.into();
                    row
                }
                Err(err) => return Err(err),
            };
            if c.inline
                && html.is_none()
                && prior.is_none()
                && let Some(fields) = row.as_object_mut()
            {
                fields.remove("inline_context");
            }
            if row["attempted"] == true
                && matches!(
                    row["state"].as_str(),
                    Some("unavailable" | "failed" | "encrypted" | "over_limit" | "unsupported")
                )
            {
                self.failed_this_pass.insert(id, row.clone());
            }
            rows.push(row);
        }
        side["attachments"] = Value::Array(rows);
        Ok(())
    }
}

fn parse_rows(source: &str) -> Result<Vec<Value>> {
    source
        .lines()
        .map(|l| serde_json::from_str(l).map_err(storage))
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn enrich(
    root: &Path,
    source: &mut dyn ImapSource,
    account: &str,
    choice: &Choice,
    decisions: &[Decision],
    landed: &[LandedRecord],
    prepare: &AttachmentPreparer<'_>,
    pdf_unavailable: bool,
    on_batch: Option<BatchPublishHook<'_>>,
) -> Result<()> {
    if landed.is_empty() {
        return Ok(());
    }
    let db = open_db(root)?;
    let policy = format!(
        "v2-{:?}-{}-{pdf_unavailable}",
        choice.attachments, choice.keep_originals
    );
    let checked: HashSet<String> = db
        .prepare("SELECT key FROM checked WHERE account=?1 AND policy=?2")?
        .query_map(params![account, policy], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let selected: HashMap<_, _> = decisions
        .iter()
        .filter(|d| {
            choice.includes_decision(d) && d.reference.account.eq_ignore_ascii_case(account)
        })
        .map(|d| (d.key.as_str(), d))
        .collect();
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(store::journal_timezone(root))
        .strftime("%Y%m%d")
        .to_string();
    let mut groups = BTreeMap::new();
    let mut eligible = 0;
    let mut done = 0;
    let mut history_total = 0;
    let mut history_done = 0;
    for rec in landed {
        if let Some(&d) = selected.get(rec.key.as_str()) {
            eligible += 1;
            let historical = rec.day < today;
            history_total += usize::from(historical);
            if checked.contains(&rec.key) {
                done += 1;
                history_done += usize::from(historical);
                continue;
            }
            groups
                .entry((&rec.day, &rec.segment))
                .or_insert_with(HashMap::new)
                .insert(rec.key.as_str(), (rec, d));
        }
    }
    db.execute(
        "UPDATE reports SET done=?1,total=?2 WHERE account=?3",
        params![done, eligible, account],
    )?;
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
    let picks = db
        .prepare("SELECT id,source_key FROM requests")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let (requested, requested_sources): (HashSet<_>, HashSet<_>) = picks.into_iter().unzip();
    let mut worker = Worker {
        requested,
        failed_this_pass: HashMap::new(),
        root,
        source,
        account,
        choice,
        db,
        prepared: HashMap::new(),
        cached_bytes: 0,
        pdf_unavailable,
        history: false,
        started: Instant::now(),
        gate_checked: None,
        yield_history: false,
        headers: HeaderCache::open(&store::header_cache_path(root))?,
        prepare,
    };
    for ((day, segment), group) in groups.into_iter().rev() {
        if store::is_cancel_requested(root) {
            return Err(EmailError::Cancelled);
        }
        worker.history = day < &today;
        if worker.history_waits() {
            if worker.requested.is_empty() {
                break;
            }
            if !group.values().any(|(_, d)| {
                requested_sources.contains(&d.key)
                    || d.parent
                        .parent_key
                        .as_ref()
                        .is_some_and(|key| requested_sources.contains(key))
            }) {
                continue;
            }
        }
        let Some(dir) = segment_dir(root, day, segment).filter(|dir| live(dir)) else {
            // A segment can come back through the owner's Restore action.
            // Leave the check open without bringing any content back ourselves.
            worker.db.execute(
                "UPDATE reports SET done=done+?1 WHERE account=?2",
                params![group.len() as i64, account],
            )?;
            if worker.history {
                history_done += group.len();
                save_progress(history_done)?;
            }
            continue;
        };
        let file = dir.join("conversation_transcript.jsonl");
        let before = fs::read_to_string(&file).map_err(storage)?;
        let rows = parse_rows(&before)?;
        if rows
            .first()
            .and_then(|r| r.pointer("/email/account"))
            .and_then(Value::as_str)
            != Some(account)
        {
            continue;
        }
        let mut output = String::new();
        let mut changed = false;
        let mut keys = Vec::new();
        let mut added = Vec::new();
        let mut requests = Vec::new();
        let mut run_id = "";
        for mut row in rows {
            if let Some((rec, d)) = row
                .pointer("/email/key")
                .and_then(Value::as_str)
                .and_then(|key| group.get(key))
            {
                let original = row.clone();
                worker.side(
                    &mut row,
                    &d.key,
                    choice.attachments != AttachmentScope::Names,
                    rec,
                    &mut added,
                )?;
                if let (Some(parent), Some(reply)) = (&d.parent.parent_key, row.get_mut("reply_to"))
                {
                    worker.side(
                        reply,
                        parent,
                        choice.attachments == AttachmentScope::Both,
                        rec,
                        &mut added,
                    )?;
                }
                let mut pending = false;
                for arr in [row.get("attachments"), row.pointer("/reply_to/attachments")]
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_array)
                {
                    pending |= arr.iter().any(|a| a["state"] == "pending");
                    requests.extend(
                        arr.iter()
                            .filter(|a| {
                                a["state"] != "pending" && a["state"] != "reader_unavailable"
                            })
                            .filter_map(|a| a["attachment_id"].as_str().map(str::to_owned)),
                    );
                }
                changed |= original != row;
                if !pending {
                    keys.push(&d.key);
                }
                run_id = &rec.run_id;
            }
            output.push_str(&row.to_string());
            output.push('\n');
        }
        if changed || !added.is_empty() {
            {
                let _lock = hold_lock(&dir, LockOptions::default()).map_err(storage)?;
                if !live(&dir) || fs::read_to_string(&file).map_err(storage)? != before {
                    continue;
                }
                atomic_replace(&file, output.as_bytes(), AtomicWriteOptions::default())
                    .map_err(storage)?;
            }
            if let Some(publish) = on_batch {
                publish(
                    run_id,
                    &[CreatedEmailSegment {
                        day: day.clone(),
                        segment: segment.clone(),
                        file,
                        attachment_files: added,
                    }],
                );
            }
        }
        let tx = worker.db.transaction()?;
        tx.execute(
            "UPDATE reports SET done=done+?1 WHERE account=?2",
            params![keys.len() as i64, account],
        )?;
        if worker.history {
            history_done += keys.len();
            save_progress(history_done)?;
        }
        for key in keys {
            tx.execute(
                "INSERT OR REPLACE INTO checked VALUES (?1,?2,?3)",
                params![account, key, policy],
            )?;
        }
        for id in requests {
            worker.requested.remove(&id);
            tx.execute("DELETE FROM requests WHERE id=?1", [id])?;
        }
        tx.commit()?;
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
    let tx = db.transaction()?;
    for key in deleted_sent_keys {
        tx.execute(
            "DELETE FROM checked WHERE account=?1 AND key=?2",
            params![account, key],
        )?;
        tx.execute("DELETE FROM requests WHERE source_key=?1", params![key])?;
    }
    for key in deleted_parent_keys {
        tx.execute("DELETE FROM requests WHERE source_key=?1", params![key])?;
    }
    for id in deleted_item_ids {
        tx.execute("DELETE FROM items WHERE id=?1", params![id])?;
        tx.execute("DELETE FROM requests WHERE id=?1", params![id])?;
    }
    tx.commit()?;
    Ok(())
}

/// Copy a hosted `items/<id>/` directory atomically into a surviving segment.
fn copy_item_dir_atomic(src_item: &Path, dst_seg: &Path, id: &str) -> Result<Vec<PathBuf>> {
    let dst_items = dst_seg.join("items");
    fs::create_dir_all(&dst_items).map_err(storage)?;
    let dst_final = dst_items.join(id);
    if dst_final.is_dir() {
        return Ok(published_transcript_files(&dst_final));
    }
    let stage = dst_items.join(format!(".{id}.reloc.tmp"));
    if stage.exists() {
        let _ = fs::remove_dir_all(&stage);
    }
    fs::create_dir_all(&stage).map_err(storage)?;
    copy_tree_files(src_item, &stage)?;
    fs::rename(&stage, &dst_final).map_err(storage)?;
    Ok(published_transcript_files(&dst_final))
}

fn copy_tree_files(src: &Path, dst: &Path) -> Result<()> {
    for entry in fs::read_dir(src).map_err(storage)? {
        let entry = entry.map_err(storage)?;
        let ft = entry.file_type().map_err(storage)?;
        let name = entry.file_name();
        let target = dst.join(&name);
        if ft.is_dir() {
            fs::create_dir_all(&target).map_err(storage)?;
            copy_tree_files(&entry.path(), &target)?;
        } else if ft.is_file() {
            fs::copy(entry.path(), &target).map_err(storage)?;
        }
    }
    Ok(())
}

fn published_transcript_files(item_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(item_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with("_transcript.md"))
        {
            out.push(path);
        }
    }
    out
}

/// Outcome of relocating shared parent attachments out of segments losing turns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelocationOutcome {
    /// Newly copied attachment files and rewritten surviving transcripts to index.
    pub reindex_paths: Vec<PathBuf>,
    /// Old host locations `(src_day, src_seg, item_id)` whose copy was relocated
    /// elsewhere and should be removed from a surviving partially-edited source segment.
    pub vacated_host_items: Vec<(String, String, String)>,
}

/// Relocate any shared parent `items/<id>/` hosted inside `removing_segments`
/// that are still referenced by surviving live exchanges in other segments
/// (for parents not in `deleting_parent_keys`).
///
/// Updates `attachment-state.sqlite` (`items`) and rewrites surviving segments'
/// `conversation_transcript.jsonl` pointers (`item_day`, `item_segment`),
/// returning all newly installed attachment transcript paths, updated segment
/// transcript paths, and vacated old host locations.
pub fn relocate_shared_items_before_removal(
    root: &Path,
    removing_segments: &[(String, String)],
    removing_sent_keys: &HashSet<String>,
    deleting_parent_keys: &HashSet<String>,
) -> Result<RelocationOutcome> {
    if removing_segments.is_empty() || !db_path(root).is_file() {
        return Ok(RelocationOutcome::default());
    }
    let removing_set: HashSet<(&str, &str)> = removing_segments
        .iter()
        .map(|(d, s)| (d.as_str(), s.as_str()))
        .collect();
    let db = open_db(root)?;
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

    // Build parent-key lookup by sent_key from both parent_links and decisions.
    let mut parent_by_sent: HashMap<String, String> = HashMap::new();
    if let Ok(decisions) = store::read_decisions(root) {
        for d in decisions {
            if let Some(pk) = d.parent.parent_key {
                parent_by_sent.insert(d.key, pk);
            }
        }
    }
    if let Ok(links) = store::read_parent_links(root) {
        for link in links {
            parent_by_sent.insert(link.sent_key, link.parent_key);
        }
    }

    // Scan surviving live segments to discover which hosted items are still referenced.
    // Also check surviving rows inside partially edited host segments (when a shared
    // 5-minute segment keeps some turns, any item still referenced by a surviving turn
    // inside its own host segment stays right where it is).
    let landed = store::read_landed(root)?;
    let mut surviving_segs: BTreeMap<(String, String), ()> = BTreeMap::new();
    let mut kept_in_own_host: HashSet<String> = HashSet::new();
    for rec in &landed {
        if segment_dir(root, &rec.day, &rec.segment).is_some_and(|d| live(&d)) {
            surviving_segs.insert((rec.day.clone(), rec.segment.clone()), ());
        }
    }
    if surviving_segs.is_empty() {
        return Ok(RelocationOutcome::default());
    }

    // Map hosted item_id -> ordered list of surviving (day, segment) referencing it.
    let mut refs_by_item: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (day, seg) in surviving_segs.keys() {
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
        for row in rows.iter().skip(1) {
            let Some(sent_key) = row.pointer("/email/key").and_then(Value::as_str) else {
                continue;
            };
            if removing_sent_keys.contains(sent_key) {
                continue;
            }
            let parent_key = row
                .pointer("/reply_to/key")
                .and_then(Value::as_str)
                .or_else(|| parent_by_sent.get(sent_key).map(String::as_str));
            let parent_deleted = parent_key.is_some_and(|pk| deleting_parent_keys.contains(pk));
            if parent_deleted {
                continue;
            }
            if let Some(atts) = row
                .pointer("/reply_to/attachments")
                .and_then(Value::as_array)
            {
                for att in atts {
                    if let Some(item_ref) = att.get("item_ref").and_then(Value::as_str)
                        && let Some((h_day, h_seg)) = hosted.get(item_ref)
                    {
                        if h_day == day && h_seg == seg {
                            kept_in_own_host.insert(item_ref.to_owned());
                        } else {
                            let list = refs_by_item.entry(item_ref.to_owned()).or_default();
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

    // Relocate each shared item to its first surviving referencing segment and
    // update all referencing segments' pointers.
    let mut reindex_paths = Vec::new();
    let mut vacated_host_items = Vec::new();
    let mut relocated_dest: HashMap<String, (String, String)> = HashMap::new();
    let mut segments_to_rewrite: BTreeMap<(String, String), ()> = BTreeMap::new();

    for (id, targets) in &refs_by_item {
        let Some((src_day, src_seg)) = hosted.get(id) else {
            continue;
        };
        let Some(src_dir) = segment_dir(root, src_day, src_seg) else {
            continue;
        };
        let src_item = src_dir.join("items").join(id);
        if !src_item.is_dir() {
            continue;
        }
        let Some((dst_day, dst_seg)) = targets.first() else {
            continue;
        };
        let Some(dst_dir) = segment_dir(root, dst_day, dst_seg).filter(|d| live(d)) else {
            continue;
        };
        let installed_files = {
            let _lock = hold_lock(&dst_dir, LockOptions::default()).map_err(storage)?;
            if !live(&dst_dir) {
                continue;
            }
            copy_item_dir_atomic(&src_item, &dst_dir, id)?
        };
        db.execute(
            "UPDATE items SET day=?1, segment=?2, installing=0 WHERE id=?3",
            params![dst_day, dst_seg, id],
        )?;
        relocated_dest.insert(id.clone(), (dst_day.clone(), dst_seg.clone()));
        vacated_host_items.push((src_day.clone(), src_seg.clone(), id.clone()));
        reindex_paths.extend(installed_files);
        for target in targets {
            segments_to_rewrite.insert(target.clone(), ());
        }
    }

    if relocated_dest.is_empty() {
        return Ok(RelocationOutcome::default());
    }

    for (day, seg) in segments_to_rewrite.keys() {
        let Some(dir) = segment_dir(root, day, seg).filter(|d| live(d)) else {
            continue;
        };
        let file = dir.join("conversation_transcript.jsonl");
        let _lock = hold_lock(&dir, LockOptions::default()).map_err(storage)?;
        if !live(&dir) {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&file) else {
            continue;
        };
        let Ok(mut rows) = parse_rows(&raw) else {
            continue;
        };
        let mut changed = false;
        for row in rows.iter_mut().skip(1) {
            if let Some(atts) = row
                .pointer_mut("/reply_to/attachments")
                .and_then(Value::as_array_mut)
            {
                for att in atts {
                    if let Some(item_ref) = att.get("item_ref").and_then(Value::as_str)
                        && let Some((new_day, new_seg)) = relocated_dest.get(item_ref)
                    {
                        att["item_day"] = Value::String(new_day.clone());
                        att["item_segment"] = Value::String(new_seg.clone());
                        changed = true;
                    }
                }
            }
        }
        if changed {
            let mut out = String::new();
            for row in rows {
                out.push_str(&row.to_string());
                out.push('\n');
            }
            atomic_replace(&file, out.as_bytes(), AtomicWriteOptions::default())
                .map_err(storage)?;
            reindex_paths.push(file);
        }
    }

    Ok(RelocationOutcome {
        reindex_paths,
        vacated_host_items,
    })
}
