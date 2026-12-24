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
//!
//! The weekly check and clean-up also take turns with each other, each from
//! before it reads the check's record until its own result is saved. Clean-up
//! stops while damage is on record, and must not start on an older record while
//! a check is finding some. A turn comes before the shared lock, so a check that
//! waits for one doesn't hold up a turn-off.

use std::path::Path;
use std::time::Duration;

use solstone_core_journal_io::{LockError, LockOptions, locking::FileLock};

const LOCK: &str = "health/backup-storage";
const TURN: &str = "health/backup-check";
/// As long as the check would wait for the repository's own lock.
const CHECK_WAITS: Duration = Duration::from_secs(30 * 60);

/// What a skipped job reports when a turn-off is running.
pub const TURNING_OFF: &str = "turning_off";
/// What a skipped clean-up reports when the check, or another clean-up, runs.
pub const CHECKING: &str = "checking";
/// What a skipped clean-up reports while the backup is known to be damaged.
pub const DAMAGED: &str = "damaged";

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

/// For clean-up, which leaves it for its next run when the turn is taken.
pub fn clean_up_turn(journal: &Path) -> Result<StorageUse, StorageUseRefusal> {
    solstone_core_journal_io::locking::hold_lock(journal.join(TURN), options())
        .map(StorageUse)
        .map_err(refusal)
}

/// For the check, which waits for its turn until `stopped`.
pub fn check_turn(
    journal: &Path,
    stopped: &dyn Fn() -> bool,
) -> Result<StorageUse, StorageUseRefusal> {
    let options = LockOptions {
        timeout: CHECK_WAITS,
        poll_interval: Duration::from_secs(1),
        ..LockOptions::default()
    };
    solstone_core_journal_io::locking::hold_lock_checked(journal.join(TURN), options, &|| {
        if stopped() {
            Err("the check was stopped".to_owned())
        } else {
            Ok(())
        }
    })
    .map(StorageUse)
    .map_err(|error| {
        if stopped() {
            StorageUseRefusal::Held
        } else {
            refusal(error)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_waits_for_its_turn_and_a_clean_up_does_not() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path();
        let turn = clean_up_turn(path).ok().unwrap();
        assert_eq!(clean_up_turn(path).err(), Some(StorageUseRefusal::Held));
        // Neither stops a backup or a turn-off.
        assert!(exclude_jobs(path).is_ok());
        let asked = std::sync::atomic::AtomicBool::new(false);
        std::thread::scope(|scope| {
            let check = scope.spawn(|| {
                check_turn(path, &|| {
                    asked.store(true, std::sync::atomic::Ordering::SeqCst);
                    false
                })
                .is_ok()
            });
            while !asked.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::yield_now();
            }
            drop(turn);
            assert!(check.join().unwrap());
        });
    }

    #[test]
    fn a_check_that_is_stopped_gives_up_its_wait() {
        let journal = tempfile::tempdir().unwrap();
        let _turn = clean_up_turn(journal.path()).ok().unwrap();
        let stopped = check_turn(journal.path(), &|| true);
        assert_eq!(stopped.err(), Some(StorageUseRefusal::Held));
    }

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
        for refused in [
            share(journal.path()),
            exclude_jobs(journal.path()),
            clean_up_turn(journal.path()),
            check_turn(journal.path(), &|| false),
        ] {
            assert_eq!(refused.err(), Some(StorageUseRefusal::Unavailable));
        }
    }
}
