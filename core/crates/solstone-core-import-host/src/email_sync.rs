// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! CLI and scheduled runner for the read-only email source (`--sync email`).

use std::path::Path;

use solstone_core_email::store::journal_timezone;
use solstone_core_email::sync::{CreatedEmailSegment, status_snapshot, sync_live_email_with_hooks};
use solstone_core_import::cli_render::CliRun;
use solstone_core_ingest::email::{apply_mailbox_deletions, publish_email_batch};

use crate::cli_argv::{failure, success};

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
        if let Err(err) = sync_live_email_with_hooks(
            journal_path,
            scheduled,
            Some(&publisher),
            Some(&apply_mailbox_deletions),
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
