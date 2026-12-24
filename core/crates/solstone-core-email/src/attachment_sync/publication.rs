// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Fetch one selected email attachment occurrence and land it as a raw segment
//! input (`att_<64hex>.<ext>`) beside `items/<id>/input.json`.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde_json::{Value, json};
use solstone_core_format::content::segment_items::{
    self, AttachmentInput, AttachmentRef, AttachmentStateRecord, INPUT_FILE, ITEMS_DIR, REF_FILE,
    STATE_FILE, published_item,
};
use solstone_core_journal_io::{AtomicWriteOptions, LockOptions, atomic_replace, hold_lock};

use super::{Worker, live, segment_dir, storage, sync_directory};
use crate::attachment_parts::{
    AUTO_ENCODED_LIMIT, AttachmentCandidate, CandidateDisposition, HARD_LIMIT,
};
use crate::error::{EmailError, Result};
use crate::model::Header;
use crate::store::LandedRecord;

pub(super) enum ItemOutcome {
    Done,
    TransientRetry,
}

fn ensure_item_dir(dir: &Path, id: &str) -> Result<PathBuf> {
    let items = dir.join(ITEMS_DIR);
    match fs::symlink_metadata(&items) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(storage("items path is not a regular directory")),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&items).map_err(storage)?;
        }
        Err(err) => return Err(storage(err)),
    }
    let target = items.join(id);
    match fs::symlink_metadata(&target) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(storage("item path is not a regular directory")),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            fs::create_dir(&target).map_err(storage)?;
        }
        Err(err) => return Err(storage(err)),
    }
    Ok(target)
}

pub(super) fn write_state_file(dir: &Path, id: &str, record: &AttachmentStateRecord) -> Result<()> {
    let item_dir = ensure_item_dir(dir, id)?;
    let bytes = serde_json::to_vec(record).map_err(storage)?;
    atomic_replace(
        item_dir.join(STATE_FILE),
        &bytes,
        AtomicWriteOptions::default(),
    )
    .map_err(storage)?;
    sync_directory(&item_dir)
}

pub(super) fn write_ref_file(dir: &Path, id: &str, host_day: &str, host_seg: &str) -> Result<()> {
    let item_dir = ensure_item_dir(dir, id)?;
    let pointer = AttachmentRef {
        day: host_day.to_owned(),
        segment: host_seg.to_owned(),
    };
    let bytes = serde_json::to_vec(&pointer).map_err(storage)?;
    atomic_replace(
        item_dir.join(REF_FILE),
        &bytes,
        AtomicWriteOptions::default(),
    )
    .map_err(storage)?;
    sync_directory(&item_dir)
}

fn ensure_secondary_ref(
    root: &Path,
    rec: &LandedRecord,
    id: &str,
    host_day: &str,
    host_seg: &str,
) -> Result<()> {
    if rec.day == host_day && rec.segment == host_seg {
        return Ok(());
    }
    let Some(sec_dir) = segment_dir(root, &rec.day, &rec.segment).filter(|d| live(d)) else {
        return Ok(());
    };
    if segment_items::read_ref(&sec_dir, id)
        .is_some_and(|r| r.day == host_day && r.segment == host_seg)
    {
        return Ok(());
    }
    let _lock = hold_lock(&sec_dir, LockOptions::default()).map_err(storage)?;
    if live(&sec_dir) {
        write_ref_file(&sec_dir, id, host_day, host_seg)?;
    }
    Ok(())
}

fn find_staged_raw_temp(dir: &Path, id: &str) -> Option<(PathBuf, String)> {
    let prefix = format!(".{}{id}.", segment_items::RAW_PREFIX);
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.starts_with(&prefix)
            && let Some(stripped) = name_str
                .strip_prefix('.')
                .and_then(|s| s.strip_suffix(".tmp"))
            && segment_items::parse_raw_attachment_name(stripped).is_some_and(|(pid, _)| pid == id)
        {
            let path = entry.path();
            if fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
                return Some((path, stripped.to_owned()));
            }
        }
    }
    None
}

fn push_added(
    added_by_host: &mut BTreeMap<(String, String), Vec<PathBuf>>,
    day: &str,
    seg: &str,
    path: PathBuf,
) {
    let list = added_by_host
        .entry((day.to_owned(), seg.to_owned()))
        .or_default();
    if !list.contains(&path) {
        list.push(path);
    }
}

fn classify_invalid_input(msg: &str, manual: bool) -> (&'static str, bool, Option<&'static str>) {
    let lower = msg.to_ascii_lowercase();
    if lower.contains("larger than the allowed size")
        || lower.contains("exceeds decoded budget")
        || lower.contains("exceeds encoded budget")
    {
        if manual {
            ("over_limit", true, None)
        } else {
            ("too_large", false, None)
        }
    } else if lower.contains("unsupported attachment transfer encoding") {
        ("unsupported", true, None)
    } else {
        ("failed", true, Some("malformed"))
    }
}

impl Worker<'_> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn land_item(
        &mut self,
        rec: &LandedRecord,
        header: &Header,
        candidate: &AttachmentCandidate<'_>,
        id: &str,
        allowed: bool,
        previous: Option<&Value>,
        added_by_host: &mut BTreeMap<(String, String), Vec<PathBuf>>,
        completed_requested: &mut Vec<String>,
    ) -> Result<ItemOutcome> {
        let p = candidate.part;
        let manual = self.requested.contains(id);

        let mut prior: Option<(String, String, bool)> = self
            .db
            .query_row(
                "SELECT day, segment, installing FROM items WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? != 0)),
            )
            .optional()?;

        // Crash recovery for an interrupted `installing = 1` landing.
        if let Some((ref host_day, ref host_seg, true)) = prior
            && let Some(hd) = segment_dir(self.root, host_day, host_seg).filter(|d| live(d))
        {
            let _lock = hold_lock(&hd, LockOptions::default()).map_err(storage)?;
            if live(&hd) {
                // Legacy directory-stage compatibility from earlier journal versions.
                let legacy_stage = hd.join(ITEMS_DIR).join(format!(".{id}.tmp"));
                let legacy_target = hd.join(ITEMS_DIR).join(id);
                if fs::symlink_metadata(&legacy_stage).is_ok_and(|m| m.is_dir())
                    && fs::symlink_metadata(&legacy_target).is_err()
                {
                    fs::rename(&legacy_stage, &legacy_target).map_err(storage)?;
                    sync_directory(&hd.join(ITEMS_DIR))?;
                }

                if let Some(raw_path) = segment_items::find_raw_attachment(&hd, id) {
                    self.db
                        .execute("UPDATE items SET installing=0 WHERE id=?1", [id])?;
                    if !segment_items::is_settled(&hd, id) {
                        push_added(added_by_host, host_day, host_seg, raw_path);
                    }
                    prior = Some((host_day.clone(), host_seg.clone(), false));
                } else if segment_items::is_settled(&hd, id) {
                    // Sense already processed and unlinked the raw file before sync
                    // wrote `installing = 0`: commit the ledger, never re-fetch.
                    self.db
                        .execute("UPDATE items SET installing=0 WHERE id=?1", [id])?;
                    prior = Some((host_day.clone(), host_seg.clone(), false));
                } else if let Some((tmp_path, final_name)) = find_staged_raw_temp(&hd, id) {
                    let final_path = hd.join(final_name);
                    let state_path = hd.join(ITEMS_DIR).join(id).join(STATE_FILE);
                    let _ = fs::remove_file(&state_path);
                    fs::rename(&tmp_path, &final_path).map_err(storage)?;
                    sync_directory(&hd)?;
                    self.db
                        .execute("UPDATE items SET installing=0 WHERE id=?1", [id])?;
                    push_added(added_by_host, host_day, host_seg, final_path);
                    prior = Some((host_day.clone(), host_seg.clone(), false));
                } else {
                    // Crash occurred before the temp file was persisted: remove the
                    // incomplete row so this pass fetches cleanly.
                    self.db.execute("DELETE FROM items WHERE id=?1", [id])?;
                    prior = None;
                }
            }
        }

        // Already recorded in the per-occurrence ledger.
        let mut target_host: Option<(String, String, bool)> = None;
        if let Some((host_day, host_seg, _)) = prior {
            let Some(hd) = segment_dir(self.root, &host_day, &host_seg).filter(|d| live(d)) else {
                // Host segment was deleted/tombstoned by the owner: never resurrect.
                if manual {
                    completed_requested.push(id.to_owned());
                }
                return Ok(ItemOutcome::Done);
            };
            ensure_secondary_ref(self.root, rec, id, &host_day, &host_seg)?;
            if published_item(&hd, id).is_some() {
                if manual {
                    completed_requested.push(id.to_owned());
                }
                return Ok(ItemOutcome::Done);
            }
            if let Some(raw_path) = segment_items::find_raw_attachment(&hd, id) {
                if manual {
                    if !segment_items::is_settled(&hd, id) {
                        push_added(added_by_host, &host_day, &host_seg, raw_path);
                    }
                    completed_requested.push(id.to_owned());
                }
                return Ok(ItemOutcome::Done);
            }
            if manual {
                // Retry into the authoritative live host segment so secondary `ref.json`
                // pointers remain consistent with zero shadowing.
                let st = segment_items::read_state(&hd, id);
                let retryable_settled = st.as_ref().is_some_and(|s| {
                    matches!(
                        s.state.as_str(),
                        "failed" | "unavailable" | "too_large" | "ambiguous" | "names_only"
                    )
                });
                if !retryable_settled {
                    // Ready/encrypted/unsupported/over_limit or manually removed item dir.
                    completed_requested.push(id.to_owned());
                    return Ok(ItemOutcome::Done);
                }
                target_host = Some((host_day, host_seg, true));
            } else {
                // Already landed/settled earlier (raw deleted when `!keep_original`):
                // never re-fetch on subsequent syncs.
                return Ok(ItemOutcome::Done);
            }
        }

        // Legacy transcript rows without an `items` row (e.g. journal restored from backup
        // or upgrading from earlier synchronous attachment landing under `v3-`).
        if target_host.is_none()
            && let Some(old) = previous
        {
            let old_state = old.get("state").and_then(Value::as_str);
            if old_state == Some("removed")
                || old.get("item_ref").and_then(Value::as_str) == Some(id)
            {
                let h_day = old
                    .get("item_day")
                    .and_then(Value::as_str)
                    .unwrap_or(&rec.day);
                let h_seg = old
                    .get("item_segment")
                    .and_then(Value::as_str)
                    .unwrap_or(&rec.segment);
                if let Some(hd) = segment_dir(self.root, h_day, h_seg).filter(|d| live(d))
                    && published_item(&hd, id).is_some()
                {
                    let info = json!({"legacy": true}).to_string();
                    self.db.execute(
                        "INSERT OR IGNORE INTO items(id, day, segment, info, installing) VALUES (?1, ?2, ?3, ?4, 0)",
                        params![id, h_day, h_seg, info],
                    )?;
                    ensure_secondary_ref(self.root, rec, id, h_day, h_seg)?;
                }
                if manual {
                    completed_requested.push(id.to_owned());
                }
                return Ok(ItemOutcome::Done);
            }
            // On `v3-`, skip settled legacy states; re-land `failed`, `pending`, and
            // `reader_unavailable` once when inside the owner's current choice.
            // Pre-v2 `"unsupported"` rows without `"attempted": true` can upgrade
            // when a newly supported format (e.g. Office documents) is now eligible.
            let legacy_unsupported_settled = old_state == Some("unsupported")
                && (old.get("attempted").and_then(Value::as_bool) == Some(true)
                    || candidate.disposition == CandidateDisposition::Unsupported);
            if !manual
                && (legacy_unsupported_settled
                    || matches!(
                        old_state,
                        Some("ready" | "encrypted" | "over_limit" | "removed" | "decorative")
                    ))
            {
                return Ok(ItemOutcome::Done);
            }
        }

        // If local disk already settled this occurrence or measured it as too_large/ambiguous
        // (outside `items`), skip auto fetch; manual `queue_item` still retries retryable states.
        if !manual
            && let Some(dir) = segment_dir(self.root, &rec.day, &rec.segment).filter(|d| live(d))
            && (segment_items::is_settled(&dir, id)
                || segment_items::read_state(&dir, id)
                    .is_some_and(|s| matches!(s.state.as_str(), "too_large" | "ambiguous"))
                || segment_items::find_raw_attachment(&dir, id).is_some())
        {
            return Ok(ItemOutcome::Done);
        }

        let auto = allowed && candidate.disposition == CandidateDisposition::Eligible;
        let blocked = match candidate.disposition {
            CandidateDisposition::Unsupported => Some(("unsupported", true)),
            CandidateDisposition::InlineDecorative => Some(("decorative", true)),
            _ if p.size > HARD_LIMIT as u64 => Some(("over_limit", true)),
            CandidateDisposition::TooLarge if !manual => Some(("too_large", false)),
            CandidateDisposition::InlineUncertain if !manual => Some(("ambiguous", false)),
            _ if !auto && !manual => Some(("names_only", false)),
            _ => None,
        };
        if let Some((state_name, settled)) = blocked {
            // On `NamesOnly` -> `Sent`/`Both`, `Sent` -> `Both`, or Phase 1 upgrades,
            // persist actionable/disposition states in `state.json` without rewriting
            // `conversation_transcript.jsonl` (so "Bring in" renders on `ambiguous`/`too_large`).
            let stored_state = previous
                .and_then(|v| v.get("state"))
                .and_then(Value::as_str);
            let should_write_state = state_name != "names_only"
                && stored_state != Some(state_name)
                && (allowed || settled);
            if should_write_state
                && let Some(dir) =
                    segment_dir(self.root, &rec.day, &rec.segment).filter(|d| live(d))
            {
                let _lock = hold_lock(&dir, LockOptions::default()).map_err(storage)?;
                if live(&dir) && !segment_items::is_settled(&dir, id) {
                    write_state_file(
                        &dir,
                        id,
                        &AttachmentStateRecord {
                            state: state_name.to_owned(),
                            settled,
                            ..Default::default()
                        },
                    )?;
                }
            }
            if manual {
                completed_requested.push(id.to_owned());
            }
            return Ok(ItemOutcome::Done);
        }

        let (host_day, host_seg, is_retry_on_host) =
            target_host.unwrap_or_else(|| (rec.day.clone(), rec.segment.clone(), false));
        let ceiling = if manual {
            HARD_LIMIT
        } else {
            AUTO_ENCODED_LIMIT
        };

        let bytes = match self.source.fetch_attachment(header, p, ceiling, ceiling) {
            Ok(Some(bytes)) => {
                if bytes.len() > ceiling {
                    let (state_name, settled) = if manual || bytes.len() > HARD_LIMIT {
                        ("over_limit", true)
                    } else {
                        ("too_large", false)
                    };
                    self.record_fetch_settlement(
                        &host_day, &host_seg, rec, id, state_name, settled, None,
                    )?;
                    if manual {
                        completed_requested.push(id.to_owned());
                    }
                    return Ok(ItemOutcome::Done);
                }
                bytes
            }
            Ok(None) => {
                self.record_fetch_settlement(
                    &host_day,
                    &host_seg,
                    rec,
                    id,
                    "unavailable",
                    true,
                    None,
                )?;
                if manual {
                    completed_requested.push(id.to_owned());
                }
                return Ok(ItemOutcome::Done);
            }
            Err(err) => {
                if let Some(reason) = err.attention_reason() {
                    let _ = crate::sync::record_attention(self.root, reason);
                    return Err(err);
                }
                if let EmailError::InvalidInput(msg) = &err {
                    let (state_name, settled, reason) = classify_invalid_input(msg, manual);
                    self.record_fetch_settlement(
                        &host_day, &host_seg, rec, id, state_name, settled, reason,
                    )?;
                    if manual {
                        completed_requested.push(id.to_owned());
                    }
                    return Ok(ItemOutcome::Done);
                }
                if matches!(err, EmailError::MessageTooLarge) {
                    self.record_fetch_settlement(
                        &host_day,
                        &host_seg,
                        rec,
                        id,
                        "too_large",
                        false,
                        None,
                    )?;
                    if manual {
                        completed_requested.push(id.to_owned());
                    }
                    return Ok(ItemOutcome::Done);
                }
                if err.is_transient() || matches!(err, EmailError::Storage(_)) {
                    log::warn!("email attachment fetch deferred for {id}: {err}");
                    return Ok(ItemOutcome::TransientRetry);
                }
                return Err(err);
            }
        };

        let Some(host_dir) = segment_dir(self.root, &host_day, &host_seg) else {
            return Err(storage("invalid email segment"));
        };
        let raw_name = segment_items::raw_attachment_filename(id, &candidate.name, &p.mime)
            .ok_or_else(|| storage("invalid attachment occurrence id"))?;
        let final_path = {
            let _lock = hold_lock(&host_dir, LockOptions::default()).map_err(storage)?;
            if !live(&host_dir) {
                if manual {
                    completed_requested.push(id.to_owned());
                }
                return Ok(ItemOutcome::Done);
            }
            let item_dir = ensure_item_dir(&host_dir, id)?;
            // 1. Write transient input.json metadata atomically before exposing raw file.
            let input = AttachmentInput {
                name: candidate.name.clone(),
                mime: p.mime.clone(),
                keep_original: self.choice.keep_originals,
            };
            let input_bytes = serde_json::to_vec(&input).map_err(storage)?;
            atomic_replace(
                item_dir.join(INPUT_FILE),
                &input_bytes,
                AtomicWriteOptions::default(),
            )
            .map_err(storage)?;
            sync_directory(&item_dir)?;

            // 2. Stage raw bytes to a dot-prefixed temporary file inside `host_dir`.
            let tmp_path = host_dir.join(format!(".{raw_name}.tmp"));
            atomic_replace(&tmp_path, &bytes, AtomicWriteOptions::default()).map_err(storage)?;

            // 3. Record `installing = 1` BEFORE unlinking any prior `state.json` or renaming
            //    the raw file into place so crashes recover without losing the retry.
            let info = json!({
                "keep_original": self.choice.keep_originals,
                "raw_name": raw_name,
            })
            .to_string();
            let tx = self
                .db
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "INSERT INTO items(id, day, segment, info, installing) VALUES (?1, ?2, ?3, ?4, 1)
                 ON CONFLICT(id) DO UPDATE SET day=excluded.day, segment=excluded.segment, info=excluded.info, installing=1",
                params![id, host_day, host_seg, info],
            )?;
            tx.execute("INSERT OR IGNORE INTO raw_notices(id) VALUES (?1)", [id])?;
            tx.commit()?;

            // 4. Clear stale `state.json` (on manual retry or upgraded `ambiguous`/`too_large`).
            let state_path = item_dir.join(STATE_FILE);
            if is_retry_on_host || state_path.exists() {
                match fs::remove_file(&state_path) {
                    Ok(()) => sync_directory(&item_dir)?,
                    Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                    Err(err) => return Err(storage(err)),
                }
            }

            // 5. Rename dot-temp -> `att_<64hex>.<ext>` and sync segment dir.
            let final_path = host_dir.join(&raw_name);
            fs::rename(&tmp_path, &final_path).map_err(storage)?;
            sync_directory(&host_dir)?;

            // 6. Mark installation complete in the ledger.
            self.db
                .execute("UPDATE items SET installing=0 WHERE id=?1", [id])?;
            final_path
        };

        ensure_secondary_ref(self.root, rec, id, &host_day, &host_seg)?;
        push_added(added_by_host, &host_day, &host_seg, final_path);
        if manual {
            completed_requested.push(id.to_owned());
        }
        Ok(ItemOutcome::Done)
    }

    #[allow(clippy::too_many_arguments)]
    fn record_fetch_settlement(
        &mut self,
        host_day: &str,
        host_seg: &str,
        rec: &LandedRecord,
        id: &str,
        state_name: &str,
        settled: bool,
        reason: Option<&str>,
    ) -> Result<()> {
        let Some(host_dir) = segment_dir(self.root, host_day, host_seg) else {
            return Ok(());
        };
        {
            let _lock = hold_lock(&host_dir, LockOptions::default()).map_err(storage)?;
            if !live(&host_dir) {
                return Ok(());
            }
            write_state_file(
                &host_dir,
                id,
                &AttachmentStateRecord {
                    state: state_name.to_owned(),
                    settled,
                    reason: reason.map(str::to_owned),
                    keep_original: Some(self.choice.keep_originals),
                    ..Default::default()
                },
            )?;
        }
        if settled || state_name == "too_large" {
            let info = json!({"state": state_name}).to_string();
            let tx = self
                .db
                .transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "INSERT INTO items(id, day, segment, info, installing) VALUES (?1, ?2, ?3, ?4, 0)
                 ON CONFLICT(id) DO UPDATE SET day=excluded.day, segment=excluded.segment, info=excluded.info, installing=0",
                params![id, host_day, host_seg, info],
            )?;
            tx.commit()?;
            ensure_secondary_ref(self.root, rec, id, host_day, host_seg)?;
        }
        Ok(())
    }
}
