// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::{Path, PathBuf};

use solstone_core_email::error::EmailError;
use solstone_core_email::reconcile::{AppliedMailboxDeletions, MailboxDeletionPlan};
use solstone_core_email::store::EMAIL_STREAM;
use solstone_core_email::sync::CreatedEmailSegment;
use solstone_core_import::email_delete::{
    EditedSegmentUpdate, EmailDeleteError, EmailDeletionBatch, StripReplyToEdit,
    WholeSegmentDelete, apply_email_deletions,
};
use solstone_core_import::publish::{CreatedSegment, PublicationInput, PublicationStatus, publish};
use solstone_core_segment::{ImportSource, Kind, StreamHints};

type NoticeResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

fn raw_notifier(root: &Path) -> impl Fn(&str, &str, &[String]) -> NoticeResult {
    move |day, segment, files| {
        crate::notify_ingested_files(root, "", "email", day, EMAIL_STREAM, segment, files)
    }
}

fn notify_raw_attachments(
    day: &str,
    segment: &str,
    paths: &[PathBuf],
    send: impl FnOnce(&str, &str, &[String]) -> NoticeResult,
) -> bool {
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
    if let Err(err) = send(day, segment, &files) {
        log::warn!("email raw attachment notice failed for {day}/{segment}: {err}");
        return false;
    }
    true
}

pub fn notify_relocated_raw_attachments(
    root: &Path,
    pending_raw_files: &[(String, String, PathBuf)],
) {
    if pending_raw_files.is_empty() {
        return;
    }
    let mut by_seg: std::collections::BTreeMap<(&str, &str), Vec<PathBuf>> =
        std::collections::BTreeMap::new();
    for (day, seg, path) in pending_raw_files {
        by_seg
            .entry((day.as_str(), seg.as_str()))
            .or_default()
            .push(path.clone());
    }
    for ((day, seg), paths) in by_seg {
        notify_raw_attachments(day, seg, &paths, raw_notifier(root));
    }
}

pub fn publish_email_batch(
    root: &Path,
    run_id: &str,
    created: &[CreatedEmailSegment],
) -> solstone_core_email::error::Result<bool> {
    publish_with_notices(root, run_id, created, raw_notifier(root))
}

fn publish_with_notices(
    root: &Path,
    run_id: &str,
    created: &[CreatedEmailSegment],
    mut send: impl FnMut(&str, &str, &[String]) -> NoticeResult,
) -> solstone_core_email::error::Result<bool> {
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
                return Err(EmailError::Storage(
                    "email batch publication incomplete".into(),
                ));
            }
            Err(err) => return Err(EmailError::Storage(err.to_string())),
        }
    }
    let mut notified = true;
    for seg in created {
        if !seg.attachment_files.is_empty() {
            notified &=
                notify_raw_attachments(&seg.day, &seg.segment, &seg.attachment_files, &mut send);
        }
    }
    Ok(notified)
}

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
    .map_err(|error| match error {
        EmailDeleteError::Busy(why) => EmailError::JournalBusy(why),
        EmailDeleteError::Failed(why) => EmailError::Storage(why),
    })?;
    notify_relocated_raw_attachments(root, &plan.pending_raw_files);
    Ok(AppliedMailboxDeletions {
        deleted_sent_keys: applied.deleted_sent_keys,
        deleted_segments: applied.deleted_segments,
        stripped_parent_links: applied.stripped_parent_links,
        deleted_item_ids: applied.deleted_item_ids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_only_batches_try_every_notice_and_report_incomplete_delivery() {
        let tmp = tempfile::tempdir().unwrap();
        let first = format!("att_{}.pdf", "ab".repeat(32));
        let last = format!("att_{}.jpg", "cd".repeat(32));
        let batch = ["101600_0", "102100_0"].map(|segment| CreatedEmailSegment {
            day: "20261206".into(),
            segment: segment.into(),
            file: tmp.path().join("conversation_transcript.jsonl"),
            attachment_files: vec![
                last.clone().into(),
                "other.txt".into(),
                first.clone().into(),
                last.clone().into(),
            ],
            transcript_created: false,
        });
        let mut seen = Vec::new();
        let delivered = publish_with_notices(tmp.path(), "run", &batch, |day, segment, files| {
            assert_eq!(day, "20261206");
            assert_eq!(files, [first.as_str(), last.as_str()]);
            seen.push(segment.to_owned());
            if seen.len() == 1 {
                return Err("offline".into());
            }
            Ok(())
        })
        .unwrap();
        assert!(!delivered);
        assert_eq!(seen, ["101600_0", "102100_0"]);
    }

    #[test]
    fn incomplete_publication_stops_before_raw_notices() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("chronicle"), b"blocked").unwrap();
        let batch = [CreatedEmailSegment {
            day: "20261206".into(),
            segment: "101600_0".into(),
            file: tmp
                .path()
                .join("chronicle/20261206/import.email/101600_0/conversation_transcript.jsonl"),
            attachment_files: vec![format!("att_{}.pdf", "ab".repeat(32)).into()],
            transcript_created: true,
        }];
        let result = publish_with_notices(tmp.path(), "run", &batch, |_, _, _| {
            panic!("premature notice")
        });
        assert!(matches!(result, Err(EmailError::Storage(_))));
    }
}
