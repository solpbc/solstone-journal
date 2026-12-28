// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Quiet structural repairs that run with daily housekeeping.
//!
//! Each pass repairs derived or structural state deterministically and never
//! needs an owner decision, so nothing here prints to the routine's output.
//! What a pass did, and anything it left alone, goes to the log.

use std::path::Path;

use solstone_core_segment::LockOptions;
use solstone_core_system::work_retry::{RetireError, retire_inert_at_checked};

/// Run every quiet repair once, honoring `checkpoint` before each pass and
/// threading `now_ms` into time-bounded housekeeping. A failing pass is logged
/// and the next still runs; cancellation stops remaining passes immediately.
/// `day` (`YYYYMMDD`, the owner's today) dates any new duplicate suggestion.
pub(crate) fn run_self_heal_checked(
    journal: &Path,
    day: &str,
    now_ms: i64,
    checkpoint: &dyn Fn() -> Result<(), String>,
) {
    if checkpoint().is_err() {
        return;
    }
    if !retire_work_retry(journal, now_ms, checkpoint) {
        return;
    }
    if checkpoint().is_err() {
        return;
    }
    heal_stream_tails(journal);
    if checkpoint().is_err() {
        return;
    }
    heal_facet_links(journal);
    if checkpoint().is_err() {
        return;
    }
    refresh_folder_text(journal, checkpoint);
    if checkpoint().is_err() {
        return;
    }
    suggest_duplicates(journal, day);
}

fn retire_work_retry(
    journal: &Path,
    now_ms: i64,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> bool {
    match retire_inert_at_checked(journal, now_ms, checkpoint) {
        Ok(report) if report.has_issues() => {
            log::warn!(
                "work-retry cleanup completed with issues: records_removed={}, legacy_locks_removed={}, stale_claims_removed={}, skipped_locked={}, unreadable={}, remove_errors={}",
                report.records_removed,
                report.legacy_locks_removed,
                report.stale_claims_removed,
                report.skipped_locked,
                report.unreadable,
                report.remove_errors,
            );
            true
        }
        Ok(report) if !report.is_empty() => {
            log::info!(
                "work-retry cleanup: records_removed={}, legacy_locks_removed={}, stale_claims_removed={}, skipped_locked={}",
                report.records_removed,
                report.legacy_locks_removed,
                report.stale_claims_removed,
                report.skipped_locked,
            );
            true
        }
        Ok(_) => true,
        Err(RetireError::Cancelled { message, report }) => {
            log::info!(
                "work-retry cleanup halted ({message}): records_removed={}, legacy_locks_removed={}, stale_claims_removed={}",
                report.records_removed,
                report.legacy_locks_removed,
                report.stale_claims_removed,
            );
            false
        }
        Err(RetireError::Failed { message, report }) => {
            log::warn!(
                "work-retry cleanup skipped ({message}): records_removed={}, legacy_locks_removed={}, stale_claims_removed={}",
                report.records_removed,
                report.legacy_locks_removed,
                report.stale_claims_removed,
            );
            true
        }
    }
}

/// Possible duplicate entities found by shared email, shared alias or a similar
/// name across facets become open suggestions for the owner to review. This
/// never merges anything.
fn suggest_duplicates(journal: &Path, day: &str) {
    if !journal.join("entities").is_dir() {
        return;
    }
    match solstone_core_talent_runtime::entities::duplicates::record_duplicate_candidates(
        journal, day,
    ) {
        Ok(discovery) if discovery.recorded > 0 => {
            log::info!(
                "possible duplicates: {} new suggestions",
                discovery.recorded
            );
        }
        Ok(_) => {}
        Err(error) => log::warn!("possible duplicate discovery skipped: {error}"),
    }
}

fn heal_stream_tails(journal: &Path) {
    match solstone_core_segment::self_heal_stream_tails(journal, LockOptions::default()) {
        Ok(report) => {
            if !report.unchanged() {
                log::info!(
                    "stream tails: rewound {}, rebuilt {}",
                    report.rewound.len(),
                    report.backfilled.len()
                );
            }
            for (name, hold) in &report.held {
                log::info!("stream tail left as is: {name} ({hold:?})");
            }
        }
        Err(error) => log::warn!("stream tail repair skipped: {error}"),
    }
}

fn heal_facet_links(journal: &Path) {
    match solstone_core_facets::self_heal_facet_links(journal) {
        Ok(report) => {
            for failure in &report.failures {
                log::warn!("facet link repair step failed: {failure}");
            }
        }
        Err(error) => log::warn!("facet link repair skipped: {error}"),
    }
}

fn refresh_folder_text(journal: &Path, checkpoint: &dyn Fn() -> Result<(), String>) {
    match crate::bodies::folder_text::refresh_folder_text(journal, checkpoint) {
        Ok(report) => {
            if report.rewritten + report.busy > 0 {
                log::info!(
                    "folder text: rewrote {}, busy {}",
                    report.rewritten,
                    report.busy
                );
            }
            if let Some(error) = &report.first_failure {
                log::warn!("folder text: {} left as is, first: {error}", report.failed);
            }
        }
        Err(error) => log::warn!("folder text refresh skipped: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_repairs_create_no_stream_records_in_an_empty_journal() {
        let root = tempfile::tempdir().expect("journal root");
        // An empty journal: nothing to repair, nothing created.
        run_self_heal_checked(root.path(), "20260301", 0, &|| Ok(()));
        assert!(!root.path().join("streams").exists());
        assert!(!root.path().join("health").exists());
    }
}
