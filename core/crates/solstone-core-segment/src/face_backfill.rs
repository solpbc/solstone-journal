// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
//! Private describe-helper protocol shared by maintenance and the producer.
//!
//! Model coordination. Each concurrent live user (a describe pass, a photo
//! face query) loads its own YuNet+SFace pair and holds `face-live` and
//! `face-inference` shared, so live users never wait on one another. Backfill
//! holds `face-inference` exclusively and only while no live user or speaker
//! routine holds priority, so it yields to every live user. A counted model
//! slot would bound concurrent pairs; none is needed until memory says so.
//! During an update an older live process may still take `face-live`
//! exclusively; newer shared acquirers wait on it as busy for that run only.
pub const OPTION: &str = "--backfill-faces";
pub const PHOTO_QUERY_OPTION: &str = "--photo-faces-query";
pub const PHOTO_QUERY_BATCH_OPTION: &str = "--photo-faces-query-batch";
pub const PHOTO_WITH_CROPS_FLAG: &str = "--with-crops";
pub const PHOTO_JOURNAL_FLAG: &str = "--journal";
pub const UNSUPPORTED: i32 = 65;
pub const YIELDED: i32 = 75;
pub const MAX_SECONDS: u64 = 30 * 60;

use solstone_core_journal_io::{
    FileLock, LockError, LockOptions, hold_lock, hold_shared_lock, lock_is_held_by_any,
};
use std::{path::Path, time::Duration};

/// One model pair. Live intent prevents history reacquiring between segments.
pub struct ModelLease {
    _model: FileLock,
    _live: Option<FileLock>,
}
fn options(timeout: Duration) -> LockOptions {
    LockOptions {
        timeout,
        poll_interval: Duration::from_millis(20),
        ..Default::default()
    }
}
/// Probes a coordination lock only; it contains no journal content. Live users
/// hold it shared, so the probe must see shared holders on every platform.
pub fn live_requested(journal: &Path) -> Result<bool, LockError> {
    lock_is_held_by_any(journal.join("health").join("face-live"))
}
/// Speaker maintenance announces priority without taking the live model lease.
/// Scheduled partitions already serialize each routine; distinct routines keep
/// distinct locks so one finishing cannot hide another still running.
const SPEAKER_ROUTINES: [&str; 6] = [
    "discover-voices",
    "candidate-pair-suggestions",
    "name-variants",
    "consolidate-pool",
    "backfill-pool",
    "backfill-labels",
];
fn speaker_path(journal: &Path, name: &str) -> std::path::PathBuf {
    journal
        .join("health")
        .join(format!("face-priority-speakers-{name}"))
}
pub fn speaker_priority_lease(journal: &Path, id: &str) -> Result<Option<FileLock>, LockError> {
    let Some(name) = id
        .strip_prefix("speakers:")
        .filter(|n| SPEAKER_ROUTINES.contains(n))
    else {
        return Ok(None);
    };
    match hold_lock(speaker_path(journal, name), options(Duration::ZERO)) {
        Ok(lock) => Ok(Some(lock)),
        Err(LockError::Timeout(_)) => Ok(None), // the same routine already announced priority
        Err(error) => Err(error),
    }
}
pub fn priority_requested(journal: &Path) -> Result<bool, LockError> {
    if live_requested(journal)? {
        return Ok(true);
    }
    for name in SPEAKER_ROUTINES {
        if lock_is_held_by_any(speaker_path(journal, name))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The native child and its parent both stop when live intent appears. The
/// managed launch's bounded termination releases a wedged backfill's model too.
pub fn backfill_lease(journal: &Path) -> Result<ModelLease, LockError> {
    if priority_requested(journal)? {
        return Err(LockError::Timeout(solstone_core_journal_io::LockTimeout {
            path: journal.join("health").join("face-live"),
            timeout: Duration::ZERO,
        }));
    }
    let model = hold_lock(
        journal.join("health").join("face-inference"),
        options(Duration::ZERO),
    )?;
    Ok(ModelLease {
        _model: model,
        _live: None,
    })
}
/// Live work holds intent until its pass ends. Both locks are shared, so live
/// users run side by side; the wait is for backfill to yield. Fifteen seconds
/// covers the backfill parent's 200ms observation and two-second native
/// termination budget.
pub fn live_lease(journal: &Path) -> Result<ModelLease, LockError> {
    let live = hold_shared_lock(
        journal.join("health").join("face-live"),
        options(Duration::from_secs(15)),
    )?;
    let model = hold_shared_lock(
        journal.join("health").join("face-inference"),
        options(Duration::from_secs(15)),
    )?;
    Ok(ModelLease {
        _model: model,
        _live: Some(live),
    })
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;
    #[test]
    fn speaker_priority_yields_history_without_blocking_live() {
        let root = crate::test_support::TempDir::new();
        let one = speaker_priority_lease(root.path(), "speakers:discover-voices").unwrap();
        let two = speaker_priority_lease(root.path(), "speakers:backfill-labels").unwrap();
        assert!(backfill_lease(root.path()).is_err());
        drop(one);
        assert!(priority_requested(root.path()).unwrap());
        let live = live_lease(root.path()).unwrap();
        drop(live);
        drop(two);
        assert!(!priority_requested(root.path()).unwrap());
        assert!(backfill_lease(root.path()).is_ok());
    }
    #[test]
    fn live_users_share_the_model_and_backfill_yields_to_each_of_them() {
        let root = crate::test_support::TempDir::new();
        let journal = root.path();
        let health = journal.join("health");
        let now = options(Duration::ZERO);
        // Two live users hold the model at once; neither waits for the other.
        let one = live_lease(journal).unwrap();
        let two = live_lease(journal).unwrap();
        assert!(live_requested(journal).unwrap());
        assert!(priority_requested(journal).unwrap());
        assert!(backfill_lease(journal).is_err());
        drop(one);
        assert!(live_requested(journal).unwrap());
        assert!(backfill_lease(journal).is_err());
        drop(two);
        assert!(!priority_requested(journal).unwrap());

        // Live users announcing intent while backfill holds the model.
        let history = backfill_lease(journal).unwrap();
        let first = hold_shared_lock(health.join("face-live"), now).unwrap();
        let second = hold_shared_lock(health.join("face-live"), now).unwrap();
        assert!(live_requested(journal).unwrap());
        assert!(priority_requested(journal).unwrap());
        drop(history);
        assert!(backfill_lease(journal).is_err());
        drop(first);
        assert!(backfill_lease(journal).is_err());
        drop(second);

        // A live user holding only the model lock still bars backfill.
        let model = hold_shared_lock(health.join("face-inference"), now).unwrap();
        assert!(!priority_requested(journal).unwrap());
        assert!(backfill_lease(journal).is_err());
        drop(model);
        assert!(backfill_lease(journal).is_ok());
    }
    #[test]
    fn live_preempts_history_and_history_cannot_reacquire_until_live_finishes() {
        let root = crate::test_support::TempDir::new();
        let history = backfill_lease(root.path()).unwrap();
        let (send, recv) = std::sync::mpsc::channel();
        let journal = root.path().to_owned();
        let live = std::thread::spawn(move || {
            let lease = live_lease(&journal).unwrap();
            send.send(()).unwrap();
            lease
        });
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while !live_requested(root.path()).unwrap() {
            assert!(
                std::time::Instant::now() < deadline,
                "live waiter never announced intent"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(backfill_lease(root.path()).is_err());
        assert!(recv.try_recv().is_err());
        // The same condition makes the native backfill helper yield.
        drop(history);
        recv.recv_timeout(Duration::from_secs(5)).unwrap();
        let lease = live.join().unwrap();
        assert!(backfill_lease(root.path()).is_err());
        drop(lease);
        assert!(backfill_lease(root.path()).is_ok());
    }
}
