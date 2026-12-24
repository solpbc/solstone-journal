// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI and scheduled runner for the read-only email source (`--sync email`).

use std::path::{Path, PathBuf};

use solstone_core_email::error::EmailError;
use solstone_core_email::reconcile::{AppliedMailboxDeletions, MailboxDeletionPlan};
use solstone_core_email::store::{EMAIL_STREAM, journal_timezone};
use solstone_core_email::sync::{CreatedEmailSegment, status_snapshot, sync_live_email_with_hooks};
use solstone_core_import::cli_render::CliRun;
use solstone_core_import::email_delete::{
    EditedSegmentUpdate, EmailDeletionBatch, StripReplyToEdit, WholeSegmentDelete,
    apply_email_deletions,
};
use solstone_core_import::publish::{CreatedSegment, PublicationInput, PublicationStatus, publish};
use solstone_core_segment::{ImportSource, Kind, StreamHints};

use crate::cli_argv::{failure, success};

/// Emit `observe.observing` notices for landed or relocated raw `att_<64hex>.<ext>` files.
fn notify_raw_attachments(root: &Path, day: &str, segment: &str, paths: &[PathBuf]) -> bool {
    let mut files: Vec<String> = paths
        .iter()
        .filter_map(|p| p.file_name().and_then(|n| n.to_str()))
        .filter(|n| {
            solstone_core_format::content::segment_items::parse_raw_attachment_name(n).is_some()
        })
        .map(str::to_owned)
        .collect();
    files.sort();
    files.dedup();
    if files.is_empty() {
        return true;
    }
    if let Err(err) = solstone_core_ingest::notify_ingested_files(
        root,
        "",
        "email",
        day,
        EMAIL_STREAM,
        segment,
        &files,
    ) {
        log::warn!("email raw attachment notice failed for {day}/{segment}: {err}");
        return false;
    }
    true
}

/// Publish one newly landed batch of email segments into the stream record,
/// search indexer queue, day health markers, and supervisor event bus, and
/// announce any landed raw `att_<64hex>.<ext>` files via `observe.observing`.
pub fn publish_email_batch(
    root: &Path,
    run_id: &str,
    created: &[CreatedEmailSegment],
) -> solstone_core_email::error::Result<bool> {
    if created.is_empty() {
        return Ok(true);
    }
    let newly_created: Vec<&CreatedEmailSegment> = created
        .iter()
        .filter(|seg| seg.transcript_created)
        .collect();
    if !newly_created.is_empty() {
        let segments: Vec<CreatedSegment> = newly_created
            .iter()
            .map(|seg| CreatedSegment {
                day: seg.day.clone(),
                segment: seg.segment.clone(),
                stream: EMAIL_STREAM.to_owned(),
                hints: StreamHints {
                    kind: Some(Kind::Imported(ImportSource::Named("email".into()))),
                    host: None,
                    platform: None,
                },
            })
            .collect();
        // Pass only transcript files to `publish()` so `NotContent` raw `att_*` files
        // are not counted in `thinking_file_count`.
        let files: Vec<PathBuf> = newly_created.iter().map(|seg| seg.file.clone()).collect();
        match publish(PublicationInput {
            journal: root,
            import_dir: None,
            import_id: run_id,
            importer: "email",
            revision: None,
            segments: &segments,
            files_created: &files,
            index_only: &[],
            may_write_record: None,
        }) {
            Ok(record) if record.status == PublicationStatus::Success => {}
            Ok(_) => {
                return Err(solstone_core_email::error::EmailError::Storage(
                    "email batch publication incomplete".into(),
                ));
            }
            Err(err) => {
                return Err(solstone_core_email::error::EmailError::Storage(
                    err.to_string(),
                ));
            }
        }
    }
    let mut notified = true;
    for seg in created {
        if !seg.attachment_files.is_empty() {
            notified &= notify_raw_attachments(root, &seg.day, &seg.segment, &seg.attachment_files);
        }
    }
    Ok(notified)
}

/// Apply authoritative mailbox deletions immediately through the journal's
/// deletion route (`Action::MailboxDelete`, `Policy::EmailSync`), search index,
/// and derived-output cleanup.
pub fn apply_mailbox_deletions(
    root: &Path,
    plan: &MailboxDeletionPlan,
) -> solstone_core_email::error::Result<AppliedMailboxDeletions> {
    let batch = EmailDeletionBatch {
        whole_segments: plan
            .whole_segments
            .iter()
            .map(|w| WholeSegmentDelete {
                day: w.day.clone(),
                segment: w.segment.clone(),
                segment_rel: w.segment_rel.clone(),
                sent_keys: w.sent_keys.clone(),
                item_ids: w.item_ids.clone(),
            })
            .collect(),
        edited_segments: plan
            .edited_segments
            .iter()
            .map(|e| EditedSegmentUpdate {
                day: e.day.clone(),
                segment: e.segment.clone(),
                segment_rel: e.segment_rel.clone(),
                remove_sent_keys: e.remove_sent_keys.clone(),
                strip_reply_to: e
                    .strip_reply_to
                    .iter()
                    .map(|s| StripReplyToEdit {
                        sent_key: s.sent_key.clone(),
                        parent_key: s.parent_key.clone(),
                    })
                    .collect(),
                remove_item_ids: e.remove_item_ids.clone(),
                vacated_item_ids: e.vacated_item_ids.clone(),
                refresh_digest: e.refresh_digest.clone(),
            })
            .collect(),
        removed_before_restart: plan.removed_before_restart.clone(),
        reindex_paths: plan.reindex_paths.clone(),
    };
    let applied = apply_email_deletions(
        root,
        &batch,
        |root, day, segment, ids| {
            solstone_core_email::attachment_sync::forget_removed_files(root, day, segment, ids)
                .map_err(|e| e.to_string())
        },
        solstone_core_email::reconcile::confirm_whole,
        solstone_core_email::reconcile::prepare_rewrite,
    )
    .map_err(EmailError::Storage)?;
    let mut by_seg: std::collections::BTreeMap<(&str, &str), Vec<PathBuf>> =
        std::collections::BTreeMap::new();
    for (day, seg, path) in &plan.pending_raw_files {
        by_seg
            .entry((day.as_str(), seg.as_str()))
            .or_default()
            .push(path.clone());
    }
    for ((day, seg), paths) in by_seg {
        notify_raw_attachments(root, day, seg, &paths);
    }
    Ok(AppliedMailboxDeletions {
        deleted_sent_keys: applied.deleted_sent_keys,
        deleted_segments: applied.deleted_segments,
        stripped_parent_links: applied.stripped_parent_links,
        deleted_item_ids: applied.deleted_item_ids,
    })
}

/// Run `--sync email` from the importer CLI or the hourly scheduler.
pub(crate) fn run_cli_sync(
    journal_path: &Path,
    save: bool,
    dry_run: bool,
    scheduled: bool,
) -> CliRun {
    let zone = journal_timezone(journal_path);
    if save && !dry_run {
        let publisher = |run_id: &str, batch: &[CreatedEmailSegment]| {
            publish_email_batch(journal_path, run_id, batch)
        };
        let reconciler =
            |root: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(root, plan);
        if let Err(err) = sync_live_email_with_hooks(
            journal_path,
            scheduled,
            false,
            Some(&publisher),
            Some(&reconciler),
        ) {
            return failure("", &format!("{err}\n"), 1);
        }
    }
    match status_snapshot(journal_path, &zone) {
        Ok(snapshot) => match serde_json::to_string(&snapshot) {
            Ok(json) => success(format!("{json}\n")),
            Err(err) => failure("", &format!("{err}\n"), 1),
        },
        Err(err) => failure("", &format!("{err}\n"), 1),
    }
}
