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

/// Publish one newly landed batch of email segments into the stream record,
/// search indexer queue, day health markers, and supervisor event bus.
pub fn publish_email_batch(root: &Path, run_id: &str, created: &[CreatedEmailSegment]) {
    if created.is_empty() {
        return;
    }
    let segments: Vec<CreatedSegment> = created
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
    let files: Vec<PathBuf> = created
        .iter()
        .flat_map(|seg| std::iter::once(&seg.file).chain(&seg.attachment_files))
        .cloned()
        .collect();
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
            log::warn!("email batch publication reported partial or failed status for {run_id}");
        }
        Err(err) => {
            log::warn!("email batch publication failed for {run_id}: {err}");
        }
    }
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
            })
            .collect(),
        reindex_paths: plan.reindex_paths.clone(),
    };
    let applied = apply_email_deletions(root, &batch).map_err(EmailError::Storage)?;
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
    reader: Option<&solstone_core_format::attachment::SharedAttachmentReader>,
) -> CliRun {
    let zone = journal_timezone(journal_path);
    if save && !dry_run {
        let publisher = |run_id: &str, batch: &[CreatedEmailSegment]| {
            publish_email_batch(journal_path, run_id, batch);
        };
        let reconciler =
            |root: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(root, plan);
        let reader = reader.cloned().unwrap_or_else(|| {
            solstone_core_import_sources::attachment::installed_reader(journal_path.to_path_buf())
        });
        if let Err(err) = sync_live_email_with_hooks(
            journal_path,
            scheduled,
            false,
            Some(&publisher),
            Some(reader.read.as_ref()),
            reader.pdf_unavailable,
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
