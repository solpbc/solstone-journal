// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Immediate local deletion of email content confirmed deleted or moved to
//! provider Trash in a connected mailbox.
//!
//! Email is a mirrored source whose provider owns its own Trash. Rather than
//! staging copies in Solstone's owner Trash (leaving tombstones), authoritative
//! mailbox deletions remove local email segments, shared-segment turns,
//! stripped `reply_to` parents, and attachment items immediately through
//! [`solstone_core_removals::Removal`] (`Action::MailboxDelete`,
//! `Surface::Policy { policy: Policy::EmailSync }`), invalidate stale
//! `talents/sense.json`, refresh search, and clean derived outputs.
//!
//! The deletion record names what left in the owner's terms: one
//! [`Unit::Email`] per message whose text left and one
//! [`Unit::EmailAttachment`] per attached file that left, never the segment
//! when it stays, and nothing for an attachment copy that only moved.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use solstone_core_indexer_store::RetentionIndex;
use solstone_core_journal_io::atomic::{AtomicWriteOptions, atomic_replace};
use solstone_core_removals::{Action, Policy, Removal, Surface, Unit};
use solstone_core_retention::door::SegmentHold;
use solstone_core_retention::notify::IndexNotify;
use solstone_core_retention::receipt::{RemovedPath, Target};

use crate::made_from::MadeFromIt;

pub(crate) const EMAIL_STREAM: &str = "import.email";

/// One whole `import.email` segment to remove immediately.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WholeSegmentDelete {
    pub day: String,
    pub segment: String,
    pub segment_rel: String,
    pub sent_keys: Vec<String>,
    pub item_ids: Vec<String>,
}

/// One surviving owner-sent exchange whose `reply_to` parent must be stripped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripReplyToEdit {
    pub sent_key: String,
    pub parent_key: String,
}

/// One surviving `import.email` segment to update in place (dropping deleted
/// turns, stripping deleted `reply_to` parents, and/or deleting attachment items).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditedSegmentUpdate {
    pub day: String,
    pub segment: String,
    pub segment_rel: String,
    pub remove_sent_keys: Vec<String>,
    pub strip_reply_to: Vec<StripReplyToEdit>,
    pub remove_item_ids: Vec<String>,
    /// Old host copies of attachments already relocated to a surviving
    /// segment: removed here, but nothing leaves the journal with them.
    pub vacated_item_ids: Vec<String>,
    /// Replay invalidation only if the committed transcript still matches.
    pub refresh_digest: Option<String>,
}

/// Complete batch of immediate local email deletions for one sync pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmailDeletionBatch {
    pub whole_segments: Vec<WholeSegmentDelete>,
    pub removed_before_restart: Vec<(String, String)>,
    pub edited_segments: Vec<EditedSegmentUpdate>,
    /// Absolute paths of relocated shared attachments and rewritten surviving
    /// transcripts that should be re-indexed immediately.
    pub reindex_paths: Vec<PathBuf>,
}

/// Confirmed local mutations executed on disk.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppliedEmailDeletions {
    pub deleted_sent_keys: Vec<String>,
    pub deleted_segments: Vec<String>,
    /// `(parent_key, sent_key)` pairs whose `reply_to` was stripped.
    pub stripped_parent_links: Vec<(String, String)>,
    pub deleted_item_ids: Vec<String>,
}

/// Why a mailbox delete isn't finished. What it still has to do is kept, so the next sync
/// does it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmailDeleteError {
    /// Something else in the journal holds a lock it needs. Waiting is all it takes.
    Busy(String),
    Failed(String),
}

impl std::fmt::Display for EmailDeleteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (Self::Busy(why) | Self::Failed(why)) = self;
        f.write_str(why)
    }
}

impl std::error::Error for EmailDeleteError {}

impl From<String> for EmailDeleteError {
    fn from(why: String) -> Self {
        Self::Failed(why)
    }
}

impl From<&str> for EmailDeleteError {
    fn from(why: &str) -> Self {
        Self::Failed(why.to_owned())
    }
}

/// Apply one batch of authoritative mailbox deletions immediately to `journal`.
///
/// Any segment whose [`SegmentHold`] cannot be acquired is skipped without
/// failing the batch and omitted from [`AppliedEmailDeletions`] so the next
/// sync retries cleanly.
pub fn apply_email_deletions(
    journal: &Path,
    batch: &EmailDeletionBatch,
    forget_files: impl Fn(&Path, &str, &str, &[String]) -> Result<(), String>,
    confirm_whole: impl Fn(&Path, &str, &[String], &[String]) -> Result<(), String>,
    prepare_rewrite: impl Fn(&Path, &str, &[String], &[(String, String)], &[u8]) -> Result<(), String>,
) -> Result<AppliedEmailDeletions, EmailDeleteError> {
    let removal = Removal::begin(
        journal,
        Action::MailboxDelete,
        Surface::Policy {
            policy: Policy::EmailSync,
        },
    );
    let index = RetentionIndex::new(journal);

    let mut applied = AppliedEmailDeletions::default();
    let mut removed_whole: Vec<Target> = Vec::new();
    let mut edited_live: Vec<Target> = Vec::new();
    let mut touched_days: BTreeSet<String> = BTreeSet::new();
    let mut removed_index_paths: Vec<RemovedPath> = Vec::new();
    let mut returned_index_paths: Vec<String> = Vec::new();
    let mut extra_reindex_rel: Vec<String> = Vec::new();

    // The original removal wrote its receipt. Replay derived cleanup,
    // without deleting anything or recording the same removal twice.
    for (day, segment) in &batch.removed_before_restart {
        let target = Target {
            day: day.clone(),
            stream: EMAIL_STREAM.to_owned(),
            dir: segment.clone(),
        };
        let _hold = SegmentHold::acquire(journal, &target)
            .map_err(|_| EmailDeleteError::Busy("email segment busy during recovery".to_owned()))?;
        let rel = format!("chronicle/{day}/{EMAIL_STREAM}/{segment}");
        if journal.join(&rel).try_exists().map_err(|e| e.to_string())? {
            return Err("email segment changed during recovery".into());
        }
        removed_index_paths.push(RemovedPath::confirmed(format!(
            "{rel}/conversation_transcript.jsonl"
        )));
        removed_whole.push(target);
        touched_days.insert(day.clone());
    }
    for path in &batch.reindex_paths {
        if let Some(rel) = rel_posix(journal, path) {
            returned_index_paths.push(rel.clone());
            extra_reindex_rel.push(rel);
        }
    }

    // Keep the transcript as the retry record until every affected host
    // has released its files. A parent can be hosted in a different segment
    // from the last reply. Take only one segment hold at a time.
    let mut cleanup_pending = false;
    let mut cleaned = std::collections::BTreeMap::new();
    for edit in &batch.edited_segments {
        if edit.remove_item_ids.is_empty() && edit.vacated_item_ids.is_empty() {
            continue;
        }
        let target = Target {
            day: edit.day.clone(),
            stream: EMAIL_STREAM.to_owned(),
            dir: edit.segment.clone(),
        };
        let Ok(_hold) = SegmentHold::acquire(journal, &target) else {
            if edit.refresh_digest.is_some() {
                return Err(EmailDeleteError::Busy(
                    "email cleanup waiting for segment".into(),
                ));
            }
            log::warn!(
                "email delete: segment {} busy, deferring edit to next sync",
                edit.segment_rel
            );
            cleanup_pending = true;
            continue;
        };

        let seg_rel = format!("chronicle/{}/{EMAIL_STREAM}/{}", edit.day, edit.segment);
        let seg_abs = journal.join(&seg_rel);
        let mut removed_any_item = false;
        let vacated: HashSet<&str> = edit.vacated_item_ids.iter().map(String::as_str).collect();
        for item_id in edit.remove_item_ids.iter().chain(&edit.vacated_item_ids) {
            if item_id.is_empty()
                || item_id == "."
                || item_id == ".."
                || item_id.contains(['/', '\\'])
            {
                log::warn!("email delete: skipping invalid attachment item id {item_id:?}");
                cleanup_pending = true;
                continue;
            }
            let item_rel = format!("{seg_rel}/items/{item_id}");
            let item_abs = journal.join(&item_rel);
            let raw_files = raw_files_to_remove(&seg_abs, &seg_rel, item_id)?;
            let item_exists = match fs::symlink_metadata(&item_abs) {
                Ok(meta) if meta.is_dir() => true,
                Ok(_) => return Err("invalid attachment directory".into()),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
                Err(err) => return Err(err.to_string().into()),
            };
            let files = if item_exists {
                collect_rel_files(journal, &item_abs)
            } else {
                Vec::new()
            };
            if item_exists || !raw_files.is_empty() {
                // A relocated copy lives on in another segment: nothing to record.
                let units = if vacated.contains(item_id.as_str()) {
                    Vec::new()
                } else {
                    left_units(&edit.day, &edit.segment, 0, 1)
                };
                match removal.commit_units(
                    units,
                    |io| -> Result<(), solstone_core_journal_io::PathError> {
                        for raw_rel in &raw_files {
                            io.remove_file(raw_rel)?;
                        }
                        if item_exists {
                            io.remove_tree(&item_rel)?;
                        }
                        Ok(())
                    },
                ) {
                    Ok(()) => {
                        removed_any_item = true;
                        for file in files {
                            removed_index_paths.push(RemovedPath::confirmed(file));
                        }
                        if item_exists {
                            extra_reindex_rel.push(item_rel);
                        }
                        applied.deleted_item_ids.push(item_id.clone());
                    }
                    Err(err) => {
                        cleanup_pending = true;
                        log::warn!("email delete: could not remove {item_rel}: {err}");
                    }
                }
            } else {
                applied.deleted_item_ids.push(item_id.clone());
            }
        }

        if removed_any_item {
            touched_days.insert(edit.day.clone());
            cleaned.insert(edit.segment_rel.clone(), target);
        }
    }
    // The attachment ledger must also be clear before a transcript rewrite
    // removes the last reference to its item IDs. A relocated item now has
    // a different host and keeps its ledger entry.
    if !cleanup_pending {
        for edit in &batch.edited_segments {
            if !edit.remove_item_ids.is_empty() {
                forget_files(journal, &edit.day, &edit.segment, &edit.remove_item_ids)?;
            }
        }
    }
    // Rewrite the affected conversations only after their files are gone.
    for edit in &batch.edited_segments {
        if cleanup_pending {
            break;
        }
        let target = Target {
            day: edit.day.clone(),
            stream: EMAIL_STREAM.to_owned(),
            dir: edit.segment.clone(),
        };
        let Ok(_hold) = SegmentHold::acquire(journal, &target) else {
            if edit.refresh_digest.is_some() {
                return Err(EmailDeleteError::Busy(
                    "email cleanup waiting for segment".into(),
                ));
            }
            log::warn!(
                "email delete: segment {} busy, deferring edit to next sync",
                edit.segment_rel
            );
            continue;
        };

        let seg_rel = format!("chronicle/{}/{EMAIL_STREAM}/{}", edit.day, edit.segment);
        let seg_abs = journal.join(&seg_rel);
        let transcript_rel = format!("{seg_rel}/conversation_transcript.jsonl");
        let transcript_abs = journal.join(&transcript_rel);

        if let Some(digest) = &edit.refresh_digest {
            use sha2::{Digest, Sha256};
            let raw = fs::read(&transcript_abs).map_err(|e| e.to_string())?;
            if seg_abs
                .join("tombstone.json")
                .try_exists()
                .map_err(|e| e.to_string())?
                || *digest != format!("{:x}", Sha256::digest(&raw))
            {
                return Err("changed email transcript during cleanup".into());
            }
            invalidate_sense(journal, &seg_rel)?;
            edited_live.push(target);
            touched_days.insert(edit.day.clone());
            continue;
        }
        let Ok(raw) = fs::read_to_string(&transcript_abs) else {
            log::warn!(
                "email delete: transcript missing for {}, skipping edit",
                edit.segment_rel
            );
            continue;
        };

        let mut lines = raw.lines().filter(|l| !l.trim().is_empty());
        let Some(header_str) = lines.next() else {
            continue;
        };
        let Ok(mut header_obj) = serde_json::from_str::<Map<String, Value>>(header_str) else {
            continue;
        };

        let remove_set: HashSet<&str> = edit.remove_sent_keys.iter().map(String::as_str).collect();
        let strip_map: HashMap<&str, &str> = edit
            .strip_reply_to
            .iter()
            .map(|s| (s.sent_key.as_str(), s.parent_key.as_str()))
            .collect();

        let mut surviving_rows: Vec<Map<String, Value>> = Vec::new();
        let mut transcript_changed = false;
        let mut confirmed_strips: Vec<(String, String)> = Vec::new();
        // Messages whose text leaves: removed exchanges, and answered parents
        // taken off a surviving reply (once each, however many replies held one).
        let mut removed_rows = Vec::new();
        let mut stripped_parents: BTreeSet<String> = BTreeSet::new();

        for line in lines {
            let mut row =
                serde_json::from_str::<Map<String, Value>>(line).map_err(|err| err.to_string())?;
            let sent_key = row
                .get("email")
                .and_then(|e| e.get("key"))
                .and_then(Value::as_str)
                .map(str::to_owned);

            if let Some(key) = sent_key.as_deref()
                && remove_set.contains(key)
            {
                transcript_changed = true;
                removed_rows.push(key.to_owned());
                continue;
            }

            if let Some(key) = sent_key.as_deref()
                && let Some(&parent_key) = strip_map.get(key)
            {
                if row.remove("reply_to").is_some() {
                    transcript_changed = true;
                    stripped_parents.insert(parent_key.to_owned());
                }
                if let Some(email_meta) = row.get_mut("email").and_then(Value::as_object_mut) {
                    if email_meta.get("parent_match_rule").and_then(Value::as_str) != Some("none") {
                        email_meta.insert("parent_match_rule".into(), Value::String("none".into()));
                        transcript_changed = true;
                    }
                    if email_meta.get("parent_outcome").and_then(Value::as_str) != Some("none") {
                        email_meta.insert("parent_outcome".into(), Value::String("none".into()));
                        transcript_changed = true;
                    }
                    if email_meta.remove("parent_reason").is_some() {
                        transcript_changed = true;
                    }
                }
                confirmed_strips.push((parent_key.to_owned(), key.to_owned()));
            }

            surviving_rows.push(row);
        }

        if removed_rows.len() != remove_set.len() || confirmed_strips.len() != strip_map.len() {
            continue;
        }
        // If every turn row was removed, promote cleanly to whole-segment deletion.
        if surviving_rows.is_empty() {
            let Ok(_entity_hold) = solstone_core_entity::faceprints::hold_source_removal(journal)
            else {
                log::warn!(
                    "email delete: entity store busy for promoted {}, deferring",
                    edit.segment_rel
                );
                continue;
            };
            let files = collect_rel_files(journal, &seg_abs);
            if let Err(err) =
                solstone_core_entity::faceprints::remove_segment_rows(journal, &seg_rel)
            {
                log::warn!("email delete: faceprint cleanup skipped for {seg_rel}: {err}");
            }
            let units = left_units(
                &edit.day,
                &edit.segment,
                removed_rows.len(),
                edit.remove_item_ids
                    .iter()
                    .filter(|id| {
                        fs::symlink_metadata(seg_abs.join("items").join(id)).is_ok()
                            || !solstone_core_format::content::segment_items::find_all_raw_attachments(
                                &seg_abs, id,
                            )
                            .is_empty()
                    })
                    .count(),
            );
            if let Err(err) = removal.commit_units(units, |io| io.remove_tree(&seg_rel)) {
                log::warn!("email delete: could not remove promoted {seg_rel}: {err}");
                continue;
            }
            for file in files {
                removed_index_paths.push(RemovedPath::confirmed(file));
            }
            applied
                .deleted_sent_keys
                .extend(edit.remove_sent_keys.clone());
            confirm_whole(
                journal,
                &edit.segment_rel,
                &edit.remove_sent_keys,
                &edit.remove_item_ids,
            )?;
            applied.deleted_segments.push(edit.segment_rel.clone());
            applied
                .deleted_item_ids
                .extend(edit.remove_item_ids.clone());
            applied
                .deleted_item_ids
                .extend(edit.vacated_item_ids.clone());
            removed_whole.push(target);
            touched_days.insert(edit.day.clone());
            continue;
        }

        if transcript_changed {
            recompute_header_bounds(&mut header_obj, &surviving_rows);
            let mut out = String::new();
            out.push_str(&Value::Object(header_obj).to_string());
            out.push('\n');
            for row in &surviving_rows {
                out.push_str(&Value::Object(row.clone()).to_string());
                out.push('\n');
            }
            prepare_rewrite(
                journal,
                &edit.segment_rel,
                &removed_rows,
                &confirmed_strips,
                out.as_bytes(),
            )?;
            if let Err(err) = atomic_replace(
                &transcript_abs,
                out.as_bytes(),
                AtomicWriteOptions::default(),
            ) {
                log::warn!("email delete: could not rewrite {transcript_rel}: {err}");
                continue;
            }
        }
        // A prior pass can have replaced the transcript and stopped before
        // reindexing. Invalidation is idempotent even if no text changed.
        if !edit.remove_sent_keys.is_empty() || !edit.strip_reply_to.is_empty() {
            returned_index_paths.push(transcript_rel.clone());
            extra_reindex_rel.push(transcript_rel);
        }

        // The segment stays: record the messages whose text left it. Its
        // attachments were recorded as each one went.
        if transcript_changed {
            for unit in left_units(
                &edit.day,
                &edit.segment,
                removed_rows.len() + stripped_parents.len(),
                0,
            ) {
                removal.record(unit);
            }
        }

        if !edit.remove_sent_keys.is_empty()
            || !edit.strip_reply_to.is_empty()
            || cleaned.contains_key(&edit.segment_rel)
        {
            cleaned.remove(&edit.segment_rel);
            invalidate_sense(journal, &seg_rel)?;
            edited_live.push(target);
            touched_days.insert(edit.day.clone());
        }

        applied
            .deleted_sent_keys
            .extend(edit.remove_sent_keys.clone());
        applied.stripped_parent_links.extend(confirmed_strips);
    }
    edited_live.extend(cleaned.into_values());

    // Finish fallible partial edits before committing whole-segment immediate deletions (no tombstone.json so mailbox undo re-syncs).
    for whole in &batch.whole_segments {
        if cleanup_pending {
            break;
        }
        let target = Target {
            day: whole.day.clone(),
            stream: EMAIL_STREAM.to_owned(),
            dir: whole.segment.clone(),
        };
        let Ok(_hold) = SegmentHold::acquire(journal, &target) else {
            log::warn!(
                "email delete: segment {} busy, deferring to next sync",
                whole.segment_rel
            );
            continue;
        };
        let Ok(_entity_hold) = solstone_core_entity::faceprints::hold_source_removal(journal)
        else {
            log::warn!(
                "email delete: entity store busy for {}, deferring to next sync",
                whole.segment_rel
            );
            continue;
        };

        let seg_rel = format!("chronicle/{}/{EMAIL_STREAM}/{}", whole.day, whole.segment);
        let seg_abs = journal.join(&seg_rel);
        let files = collect_rel_files(journal, &seg_abs);

        if let Err(err) = solstone_core_entity::faceprints::remove_segment_rows(journal, &seg_rel) {
            log::warn!("email delete: faceprint cleanup skipped for {seg_rel}: {err}");
        }

        let units = left_units(
            &whole.day,
            &whole.segment,
            whole.sent_keys.len(),
            whole.item_ids.len(),
        );
        if let Err(err) = removal.commit_units(units, |io| io.remove_tree(&seg_rel)) {
            log::warn!("email delete: could not remove {seg_rel}: {err}");
            continue;
        }

        for file in files {
            removed_index_paths.push(RemovedPath::confirmed(file));
        }
        applied.deleted_sent_keys.extend(whole.sent_keys.clone());
        confirm_whole(
            journal,
            &whole.segment_rel,
            &whole.sent_keys,
            &whole.item_ids,
        )?;
        applied.deleted_segments.push(whole.segment_rel.clone());
        applied.deleted_item_ids.extend(whole.item_ids.clone());
        removed_whole.push(target);
        touched_days.insert(whole.day.clone());
    }

    // All SegmentHolds have dropped: notify search, bump stream markers,
    //    and clean derived outputs synchronously.
    if !removed_index_paths.is_empty()
        && let Err(err) = index.paths_removed(&removed_index_paths)
    {
        log::warn!(
            "email delete: search removal notification deferred: {}",
            err.reason
        );
    }
    if !returned_index_paths.is_empty()
        && let Err(err) = index.paths_returned(&returned_index_paths)
    {
        log::warn!(
            "email delete: search re-index notification deferred: {}",
            err.reason
        );
    }
    for day in &touched_days {
        if let Err(err) = solstone_core_journal_io::bump_stream_marker(journal, day) {
            log::warn!("email delete: stream marker bump failed for {day}: {err}");
        }
    }

    MadeFromIt::new().purge_email_segments(
        journal,
        removal.id().as_str(),
        &removed_whole,
        &edited_live,
        &extra_reindex_rel,
    )?;

    Ok(applied)
}

#[expect(
    clippy::disallowed_methods,
    reason = "system internal: invalidate stale segment sense after mailbox deletion"
)]
fn invalidate_sense(journal: &Path, seg_rel: &str) -> Result<(), String> {
    solstone_core_journal_io::entry::remove_file(journal, &format!("{seg_rel}/talents/sense.json"))
        .map(|_| ())
        .map_err(|err| err.to_string())
}

/// What left the journal from one segment, in the deletion record's terms:
/// `emails` messages whose text left and `attachments` attached files.
fn left_units(day: &str, segment: &str, emails: usize, attachments: usize) -> Vec<Unit> {
    let email = || Unit::Email {
        day: day.to_owned(),
        segment: segment.to_owned(),
    };
    let attachment = || Unit::EmailAttachment {
        day: day.to_owned(),
        segment: segment.to_owned(),
    };
    std::iter::repeat_with(email)
        .take(emails)
        .chain(std::iter::repeat_with(attachment).take(attachments))
        .collect()
}

fn recompute_header_bounds(header: &mut Map<String, Value>, rows: &[Map<String, Value>]) {
    let mut bounds: Vec<(i64, String)> = rows
        .iter()
        .filter_map(|row| {
            let ts = row.get("sent_at").and_then(Value::as_str)?;
            let ms = row.get("source_ms").and_then(Value::as_i64).unwrap_or(0);
            Some((ms, ts.to_owned()))
        })
        .collect();
    bounds.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    if let Some((_, first)) = bounds.first() {
        header.insert("first_sent_at".into(), Value::String(first.clone()));
    } else {
        header.remove("first_sent_at");
    }
    if let Some((_, last)) = bounds.last() {
        header.insert("last_sent_at".into(), Value::String(last.clone()));
    } else {
        header.remove("last_sent_at");
    }
}

fn rel_posix(journal: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(journal).ok()?;
    let parts: Vec<&str> = rel
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

fn raw_files_to_remove(dir: &Path, rel: &str, id: &str) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if solstone_core_format::content::segment_items::parse_raw_attachment_name(name)
            .is_some_and(|(candidate, _)| candidate == id)
        {
            if !entry.file_type().map_err(|e| e.to_string())?.is_file() {
                return Err("invalid raw attachment file".into());
            }
            files.push(format!("{rel}/{name}"));
        }
    }
    Ok(files)
}

fn collect_rel_files(journal: &Path, dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        let Ok(entries) = fs::read_dir(&cur) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file()
                && let Some(rel) = rel_posix(journal, &path)
            {
                out.push(rel);
            }
        }
    }
    out.sort();
    out
}
