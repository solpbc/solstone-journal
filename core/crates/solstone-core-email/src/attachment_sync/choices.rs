// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Owner choice, metadata-only file counts, and explicit per-file requests.
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_format::content::segment_items::{self, valid_id};

use super::{SQLITE_BUSY_TIMEOUT, live, open_db, parse_rows, segment_dir, storage};
use crate::attachment_parts::{
    AUTO_ENCODED_LIMIT, AttachmentKind, CandidateDisposition, HARD_LIMIT, candidates,
};
use crate::cache::HeaderCache;
use crate::choice::Choice;
use crate::error::{EmailError, Result};
use crate::select::Decision;
use crate::store;

#[derive(Default, Serialize)]
pub struct CandidateCounts {
    pub files: usize,
    pub encoded_bytes: u64,
    pub unsupported: usize,
    pub too_large: usize,
    pub uncertain: usize,
    pub images: usize,
    pub pdfs: usize,
    pub already_synced: usize,
    pub remaining_files: usize,
    pub remaining_images: usize,
}

#[derive(Default, Serialize)]
pub struct FilePreview {
    pub sent: CandidateCounts,
    pub answered: CandidateCounts,
    pub automatic_limit: usize,
    pub hard_limit: usize,
}

/// A repeated reference to the same answered message counts once on its side.
pub fn preview(root: &Path, choice: &Choice, decisions: &[Decision]) -> Result<FilePreview> {
    let mut out = FilePreview {
        automatic_limit: AUTO_ENCODED_LIMIT,
        hard_limit: HARD_LIMIT,
        ..Default::default()
    };
    let prior: HashSet<_> = store::read_landed(root)?
        .into_iter()
        .map(|r| r.key)
        .collect();
    let mut old = HashSet::new();
    let mut sent = HashSet::new();
    let mut answered = HashSet::new();
    for d in decisions.iter().filter(|d| choice.includes_decision(d)) {
        if prior.contains(&d.key) {
            old.insert(d.key.as_str());
            if let Some(k) = d.parent.parent_key.as_deref() {
                old.insert(k);
            }
        }
        sent.insert(d.key.as_str());
        if let Some(k) = d.parent.parent_key.as_deref() {
            answered.insert(k);
        }
    }
    // No index (a disconnected mailbox): nothing to preview, and opening it
    // would create an empty one.
    if sent.is_empty() || !store::header_cache_path(root).is_file() {
        return Ok(out);
    }
    let cache = HeaderCache::open(&store::header_cache_path(root))?;
    let storage_key = store::read_account(root)?
        .map(|a| store::AccountIdentity::from_meta(&a).storage_key())
        .unwrap_or_default();
    let db = read_db(root, "items")?;
    let mut exists = db
        .as_ref()
        .map(|db| db.prepare("SELECT EXISTS(SELECT 1 FROM items WHERE id=?1)"))
        .transpose()?;
    for (keys, counts) in [(sent, &mut out.sent), (answered, &mut out.answered)] {
        for key in keys {
            let Some(h) = cache.get(key)? else {
                continue;
            };
            for c in candidates(&h, None) {
                counts.files += 1;
                counts.already_synced += usize::from(old.contains(key));
                counts.encoded_bytes = counts.encoded_bytes.saturating_add(c.part.size);
                match c.disposition {
                    CandidateDisposition::Unsupported | CandidateDisposition::InlineDecorative => {
                        counts.unsupported += 1
                    }
                    CandidateDisposition::TooLarge => counts.too_large += 1,
                    CandidateDisposition::InlineUncertain => counts.uncertain += 1,
                    CandidateDisposition::Eligible => {}
                }
                if matches!(
                    c.disposition,
                    CandidateDisposition::Eligible | CandidateDisposition::InlineUncertain
                ) {
                    let image = c.kind == Some(AttachmentKind::Image);
                    let pdf = c.kind == Some(AttachmentKind::Pdf);
                    counts.images += usize::from(image);
                    counts.pdfs += usize::from(pdf);
                    let id = super::occurrence_id(&storage_key, &h, &c);
                    let processed: bool = match &mut exists {
                        Some(statement) => statement.query_row([&id], |r| r.get(0))?,
                        None => false,
                    };
                    if !processed && c.part.size <= AUTO_ENCODED_LIMIT as u64 {
                        if image {
                            counts.remaining_images += 1;
                        }
                        counts.remaining_files += 1;
                    }
                }
            }
        }
    }
    Ok(out)
}

#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileProgress {
    pub exchanges_done: i64,
    pub exchanges_total: i64,
}

fn read_db(root: &Path, required_table: &str) -> Result<Option<Connection>> {
    let path = store::config_dir(root).join("attachment-state.sqlite");
    if !path.is_file() {
        return Ok(None);
    }
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(SQLITE_BUSY_TIMEOUT)?;
    let ready: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
        [required_table],
        |r| r.get(0),
    )?;
    if !ready {
        return Ok(None);
    }
    Ok(Some(db))
}

pub(crate) fn progress(root: &Path, account: &str) -> Result<Option<FileProgress>> {
    let Some(db) = read_db(root, "reports")? else {
        return Ok(None);
    };
    Ok(db
        .query_row(
            "SELECT done, total FROM reports WHERE account=?1",
            [account],
            |r| {
                Ok(FileProgress {
                    exchanges_done: r.get(0)?,
                    exchanges_total: r.get(1)?,
                })
            },
        )
        .optional()?)
}

/// Queue an explicit manual pick or retry for `id` without acquiring `sync.lock`.
/// Serializes against concurrent sync bookkeeping through SQLite `busy_timeout` +
/// `BEGIN IMMEDIATE`.
pub fn queue_item(root: &Path, day: &str, seg: &str, id: &str) -> Result<()> {
    if !valid_id(id) {
        return Err(EmailError::InvalidInput("invalid file".into()));
    }
    let creds = store::read_credentials(root)?.ok_or(EmailError::NotConnected)?;
    let identity = match store::read_account(root)? {
        Some(meta) => store::AccountIdentity::from_meta(&meta),
        None => store::AccountIdentity {
            account: creds.account.clone(),
            account_subject: creds.account_subject.clone(),
            owner_aliases: Vec::new(),
        },
    };
    let storage_key = identity.storage_key();
    let choice = store::read_choice(root)?
        .ok_or_else(|| EmailError::InvalidInput("choose email first".into()))?;
    let dir = segment_dir(root, day, seg)
        .filter(|dir| live(dir))
        .ok_or_else(|| EmailError::InvalidInput("exchange unavailable".into()))?;
    let rows = parse_rows(
        &fs::read_to_string(dir.join("conversation_transcript.jsonl")).map_err(storage)?,
    )?;
    if !rows
        .first()
        .is_some_and(|r| identity.owns_transcript_header(r))
    {
        return Err(EmailError::NotConnected);
    }
    let phase1_index = segment_items::read_phase1_index(&dir);
    let (owner_key, answered) = rows
        .iter()
        .skip(1)
        .find_map(|row| {
            let key = row.pointer("/email/key")?.as_str()?;
            for (is_parent, attachments) in [
                (false, row.get("attachments")),
                (true, row.pointer("/reply_to/attachments")),
            ] {
                let Some(files) = attachments.and_then(Value::as_array) else {
                    continue;
                };
                for (raw_idx, a) in files.iter().enumerate() {
                    let fallback = phase1_index
                        .get(&segment_items::phase1_index_key(key, is_parent, raw_idx))
                        .map(String::as_str);
                    if segment_items::attachment_id_from_row(a, fallback) != Some(id) {
                        continue;
                    }
                    let derived =
                        segment_items::derive_attachment_state(root, day, seg, a, fallback);
                    if matches!(
                        derived.get("state").and_then(Value::as_str),
                        Some(
                            "ambiguous"
                                | "names_only"
                                | "too_large"
                                | "failed"
                                | "unavailable"
                                | "reader_unavailable"
                        )
                    ) {
                        return Some((key, is_parent));
                    }
                }
            }
            None
        })
        .ok_or_else(|| EmailError::InvalidInput("file cannot be selected".into()))?;
    let decisions = store::read_decisions(root)?;
    let selected = decisions
        .iter()
        .find(|d| {
            d.key == owner_key
                && identity.matches_decision_account(&d.reference.account)
                && choice.includes_decision(d)
        })
        .ok_or_else(|| {
            EmailError::InvalidInput("exchange is outside the current email choice".into())
        })?;
    let source_key = if answered {
        selected
            .parent
            .parent_key
            .as_deref()
            .ok_or_else(|| EmailError::InvalidInput("answered message is unavailable".into()))?
    } else {
        owner_key
    };
    let mut db = open_db(root)?;
    // Retained bytes need another local read. Waiting for a fresh mailbox
    // scan can lose that request if the message no longer has a locator.
    let host: Option<(String, String)> = db
        .query_row(
            "SELECT day, segment FROM items WHERE id=?1 AND installing=0",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if let Some((host_day, host_seg)) = host
        && let Some(hd) = segment_dir(root, &host_day, &host_seg).filter(|d| live(d))
        && segment_items::find_raw_attachment(&hd, id).is_some()
    {
        let _lock = super::hold_lock(&hd, super::LockOptions::default()).map_err(storage)?;
        if live(&hd)
            && live(&dir)
            && segment_items::find_raw_attachment(&hd, id).is_some()
            && segment_items::published_item(&hd, id).is_none()
            && segment_items::read_state(&hd, id).is_some_and(|s| s.state == "failed" && s.settled)
            && segment_items::keep_original(&hd, id)
        {
            db.execute("INSERT OR IGNORE INTO raw_notices(id) VALUES (?1)", [id])?;
            super::publication::write_state_file(
                &hd,
                id,
                &segment_items::AttachmentStateRecord {
                    state: "pending".into(),
                    keep_original: Some(true),
                    ..Default::default()
                },
            )?;
            return Ok(());
        }
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute(
        "INSERT OR REPLACE INTO requests VALUES (?1,?2)",
        params![id, source_key],
    )?;
    for d in decisions
        .iter()
        .filter(|d| d.key == source_key || d.parent.parent_key.as_deref() == Some(source_key))
    {
        tx.execute(
            "DELETE FROM checked WHERE account=?1 AND key=?2",
            params![storage_key, d.key],
        )?;
    }
    tx.commit()?;
    Ok(())
}
