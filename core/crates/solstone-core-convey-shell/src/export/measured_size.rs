// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a finished count found, and the saved copy of the last one.
//!
//! The saved copy is for showing, with its date, while a new count runs after
//! a restart. It never decides whether an export may start. It lives in the
//! journal's `cache/`, which backups and portable copies leave out, and a
//! missing or damaged one is the same as none.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use solstone_core_journal_archive::ExportBreakdown;
use solstone_core_journal_io::{
    AtomicWriteOptions, MalformedPolicy, atomic_replace, day_dirs, read_json,
};

pub(super) const SAVED_SIZE_PATH: &str = "cache/export-size.json";
const SCHEMA: u32 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(super) struct MeasuredSize {
    schema: u32,
    pub(super) measured_at_epoch_secs: i64,
    /// Days in the journal when it was counted, not now.
    pub(super) days_counted: u64,
    pub(super) breakdown: ExportBreakdown,
}

impl MeasuredSize {
    pub(super) fn new(journal: &Path, now_epoch_secs: i64, breakdown: ExportBreakdown) -> Self {
        Self {
            schema: SCHEMA,
            measured_at_epoch_secs: now_epoch_secs,
            days_counted: day_dirs(journal).map_or(0, |days| days.len() as u64),
            breakdown,
        }
    }

    /// The last saved size, or `None` when there is none this version can use.
    /// One dated after now can't say how old it is, so it isn't used.
    pub(super) fn load(journal: &Path, now_epoch_secs: i64) -> Option<Self> {
        read_json::<Option<Self>>(saved_path(journal), None, MalformedPolicy::WarnAndSkip)
            .unwrap_or_else(|error| {
                log::warn!("saved export size unreadable: {error}");
                None
            })
            .filter(|size| size.schema == SCHEMA && size.measured_at_epoch_secs <= now_epoch_secs)
    }

    /// Save this size over the last one. A failure costs only the size shown
    /// after the next start, so it is logged and nothing else changes.
    pub(super) fn save(&self, journal: &Path) {
        // The write makes its own directories, and must not remake a journal
        // that went away while it was being counted.
        if !journal.is_dir() {
            return;
        }
        let saved = serde_json::to_vec(self)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                atomic_replace(
                    saved_path(journal),
                    &bytes,
                    AtomicWriteOptions { mode: Some(0o600) },
                )
                .map_err(|error| error.to_string())
            });
        if let Err(error) = saved {
            log::warn!("export size not saved: {error}");
        }
    }
}

fn saved_path(journal: &Path) -> PathBuf {
    journal.join(SAVED_SIZE_PATH)
}
