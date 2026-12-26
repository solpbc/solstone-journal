// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The media totals the last finished count found.
//!
//! Counting walks every day, which takes a while on a large journal. The page
//! shows these, with their date, while a new count runs. They never decide what
//! can be moved, restored or erased. They live in the journal's `cache/`, which
//! backups and portable copies leave out, and a missing or damaged file is the
//! same as none.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::{AtomicWriteOptions, MalformedPolicy, atomic_replace, read_json};

const SCHEMA: u32 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct LastCounted {
    schema: u32,
    counted_at: i64,
    raw_bytes: u64,
    backup_only_bytes: u64,
}

impl LastCounted {
    /// The totals in a finished count, or `None` when it couldn't see everything.
    pub(crate) fn from_offload(value: &Value, now_epoch_secs: i64) -> Option<Self> {
        let total = |name: &str| {
            let population = &value[name];
            (population["complete"] == true)
                .then(|| population["total_bytes"].as_u64())
                .flatten()
        };
        Some(Self {
            schema: SCHEMA,
            counted_at: now_epoch_secs,
            raw_bytes: total("raw_media")?,
            backup_only_bytes: total("backup_only")?,
        })
    }

    /// One dated after now can't say how old it is, so it isn't used.
    pub(crate) fn load(journal: &Path, now_epoch_secs: i64) -> Option<Self> {
        read_json::<Option<Self>>(path(journal), None, MalformedPolicy::WarnAndSkip)
            .unwrap_or_else(|error| {
                log::warn!("last media count unreadable: {error}");
                None
            })
            .filter(|last| last.schema == SCHEMA && last.counted_at <= now_epoch_secs)
    }

    /// A failure costs only what the next visit shows first, so it is logged.
    pub(crate) fn save(self, journal: &Path) {
        // The write makes its own directories, and must not remake a journal
        // that went away while it was being counted.
        if !journal.is_dir() {
            return;
        }
        let saved = serde_json::to_vec(&self)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                atomic_replace(
                    path(journal),
                    &bytes,
                    AtomicWriteOptions { mode: Some(0o600) },
                )
                .map_err(|error| error.to_string())
            });
        if let Err(error) = saved {
            log::warn!("media count not saved: {error}");
        }
    }
}

fn path(journal: &Path) -> PathBuf {
    journal.join("cache/media-count.json")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_finished_count_is_kept_with_its_date_and_an_unfinished_one_is_not() {
        let journal = tempfile::tempdir().unwrap();
        assert_eq!(LastCounted::load(journal.path(), 100), None);
        let mut value = json!({
            "raw_media": {"complete": true, "total_bytes": 23},
            "backup_only": {"complete": true, "total_bytes": 7},
        });
        let counted = LastCounted::from_offload(&value, 100).unwrap();
        counted.save(journal.path());
        assert_eq!(LastCounted::load(journal.path(), 100), Some(counted));
        assert_eq!((counted.raw_bytes, counted.backup_only_bytes), (23, 7));
        assert_eq!(LastCounted::load(journal.path(), 99), None, "dated later");

        value["raw_media"]["complete"] = json!(false);
        assert_eq!(LastCounted::from_offload(&value, 100), None);

        std::fs::write(path(journal.path()), b"{").unwrap();
        assert_eq!(LastCounted::load(journal.path(), 100), None);

        let gone = journal.path().join("gone");
        counted.save(&gone);
        assert!(!gone.exists(), "a journal that went away is not remade");
    }
}
