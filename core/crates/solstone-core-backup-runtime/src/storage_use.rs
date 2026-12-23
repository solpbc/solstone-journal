// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Keeps "turn off & delete backup" apart from this computer's own backup jobs.
//!
//! A backup that is uploading, or that waits for its turn, would otherwise leave
//! a copy behind after turn-off said the backup was deleted. Every job that uses
//! the owner's repository shares this lock from before it reads the settings
//! until its result is recorded; turn-off holds it alone for its whole run. It
//! isn't the activity lease: a first upload can take a day, and an owner must be
//! able to delete recordings meanwhile. The kernel frees it when a process ends.

use std::path::Path;
use std::time::Duration;

use solstone_core_journal_io::{LockError, LockOptions, locking::FileLock};

const LOCK: &str = "health/backup-storage";

/// What a skipped job reports when a turn-off is running.
pub const TURNING_OFF: &str = "turning_off";

/// Held, never read.
#[must_use]
pub struct StorageUse(#[allow(dead_code)] FileLock);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageUseRefusal {
    /// The other side has it.
    Held,
    /// It couldn't be taken at all, so neither side may assume anything.
    Unavailable,
}

fn options() -> LockOptions {
    LockOptions {
        timeout: Duration::ZERO,
        ..LockOptions::default()
    }
}

fn refusal(error: LockError) -> StorageUseRefusal {
    match error {
        LockError::Timeout(_) => StorageUseRefusal::Held,
        LockError::Io { .. } => {
            log::error!("backup: the storage lock couldn't be taken: {error}");
            StorageUseRefusal::Unavailable
        }
    }
}

/// For a job. `Held` means a turn-off is running, so the job is skipped.
pub fn share(journal: &Path) -> Result<StorageUse, StorageUseRefusal> {
    solstone_core_journal_io::locking::hold_shared_lock(journal.join(LOCK), options())
        .map(StorageUse)
        .map_err(refusal)
        .inspect_err(|refused| {
            if *refused == StorageUseRefusal::Held {
                log::info!("backup: a task was skipped, because backup is being turned off");
            }
        })
}

/// For a turn-off. `Held` means a job is running or waiting.
pub fn exclude_jobs(journal: &Path) -> Result<StorageUse, StorageUseRefusal> {
    solstone_core_journal_io::locking::hold_lock(journal.join(LOCK), options())
        .map(StorageUse)
        .map_err(refusal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jobs_share_and_a_turn_off_excludes_them() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path();
        let first = share(path).ok().unwrap();
        let second = share(path).ok().unwrap();
        assert_eq!(exclude_jobs(path).err(), Some(StorageUseRefusal::Held));
        drop(first);
        assert_eq!(exclude_jobs(path).err(), Some(StorageUseRefusal::Held));
        drop(second);
        let alone = exclude_jobs(path).ok().unwrap();
        assert_eq!(share(path).err(), Some(StorageUseRefusal::Held));
        drop(alone);
        assert!(share(path).is_ok());
    }

    #[test]
    fn a_lock_that_cannot_be_taken_is_not_the_other_side() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::write(journal.path().join("health"), b"not a folder").unwrap();
        for refused in [share(journal.path()), exclude_jobs(journal.path())] {
            assert_eq!(refused.err(), Some(StorageUseRefusal::Unavailable));
        }
    }
}
