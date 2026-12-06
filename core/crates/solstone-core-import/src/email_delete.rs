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

const EMAIL_STREAM: &str = "import.email";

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
}

/// Complete batch of immediate local email deletions for one sync pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmailDeletionBatch {
    pub whole_segments: Vec<WholeSegmentDelete>,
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

/// Apply one batch of authoritative mailbox deletions immediately to `journal`.
///
/// Any segment whose [`SegmentHold`] cannot be acquired is skipped without
/// failing the batch and omitted from [`AppliedEmailDeletions`] so the next
/// sync retries cleanly.
pub fn apply_email_deletions(
    journal: &Path,
    batch: &EmailDeletionBatch,
) -> Result<AppliedEmailDeletions, String> {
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

    for path in &batch.reindex_paths {
        if let Some(rel) = rel_posix(journal, path) {
            returned_index_paths.push(rel.clone());
            extra_reindex_rel.push(rel);
        }
    }

    // 1. Whole-segment immediate deletions (no tombstone.json so mailbox undo re-syncs).
    for whole in &batch.whole_segments {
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
        applied.deleted_segments.push(whole.segment_rel.clone());
        applied.deleted_item_ids.extend(whole.item_ids.clone());
        removed_whole.push(target);
        touched_days.insert(whole.day.clone());
    }

    // 2. Shared-segment turn removals, reply_to strippings, and hosted attachment item removals.
    for edit in &batch.edited_segments {
        let target = Target {
            day: edit.day.clone(),
            stream: EMAIL_STREAM.to_owned(),
            dir: edit.segment.clone(),
        };
        let Ok(_hold) = SegmentHold::acquire(journal, &target) else {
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
        let mut removed_rows = 0_usize;
        let mut stripped_parents: BTreeSet<String> = BTreeSet::new();

        for line in lines {
            let Ok(mut row) = serde_json::from_str::<Map<String, Value>>(line) else {
                continue;
            };
            let sent_key = row
                .get("email")
                .and_then(|e| e.get("key"))
                .and_then(Value::as_str)
                .map(str::to_owned);

            if let Some(key) = sent_key.as_deref()
                && remove_set.contains(key)
            {
                transcript_changed = true;
                removed_rows += 1;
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
                removed_rows,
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
            if let Err(err) = atomic_replace(
                &transcript_abs,
                out.as_bytes(),
                AtomicWriteOptions::default(),
            ) {
                log::warn!("email delete: could not rewrite {transcript_rel}: {err}");
                continue;
            }
            returned_index_paths.push(transcript_rel.clone());
            extra_reindex_rel.push(transcript_rel);
        }

        let mut removed_any_item = false;
        let vacated: HashSet<&str> = edit.vacated_item_ids.iter().map(String::as_str).collect();
        for item_id in edit.remove_item_ids.iter().chain(&edit.vacated_item_ids) {
            if item_id.is_empty()
                || item_id == "."
                || item_id == ".."
                || item_id.contains(['/', '\\'])
            {
                log::warn!("email delete: skipping invalid attachment item id {item_id:?}");
                continue;
            }
            let item_rel = format!("{seg_rel}/items/{item_id}");
            let item_abs = journal.join(&item_rel);
            let seg_abs = journal.join(&seg_rel);
            let raw_files: Vec<String> =
                solstone_core_format::content::segment_items::find_all_raw_attachments(
                    &seg_abs, item_id,
                )
                .into_iter()
                .filter_map(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|name| format!("{seg_rel}/{name}"))
                })
                .collect();
            let item_exists = std::fs::symlink_metadata(&item_abs).is_ok();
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
                        log::warn!("email delete: could not remove {item_rel}: {err}");
                    }
                }
            } else {
                applied.deleted_item_ids.push(item_id.clone());
            }
        }

        // The segment stays: record the messages whose text left it. Its
        // attachments were recorded as each one went.
        if transcript_changed {
            for unit in left_units(
                &edit.day,
                &edit.segment,
                removed_rows + stripped_parents.len(),
                0,
            ) {
                removal.record(unit);
            }
        }

        if transcript_changed || removed_any_item {
            let sense_rel = format!("{seg_rel}/talents/sense.json");
            #[expect(
                clippy::disallowed_methods,
                reason = "system internal: invalidating stale segment sense after mailbox deletion"
            )]
            let _ = solstone_core_journal_io::entry::remove_file(journal, &sense_rel);
            edited_live.push(target);
            touched_days.insert(edit.day.clone());
        }

        applied
            .deleted_sent_keys
            .extend(edit.remove_sent_keys.clone());
        applied.stripped_parent_links.extend(confirmed_strips);
    }

    // 3. All SegmentHolds have dropped: notify search, bump stream markers,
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
