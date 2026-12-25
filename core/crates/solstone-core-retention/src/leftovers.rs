// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a removal or a restore that was cut off left in the journal, cleared the
//! same way by every job that does it.
//!
//! Clearing lets a job go on. It never makes one do what it would refuse in a
//! journal with nothing left over, and nothing that may be the only copy goes:
//! whatever isn't proven to be a spare one stays, and the job's own look at the
//! journal refuses over it.

use std::io;
use std::sync::Arc;

use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::activity_obligations::{observe_obligations, observe_settled};
use solstone_core_journal_io::media::exclusive_local_activity;
use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks;

use crate::remove_marked::{InterruptedRemoval, recover_interrupted_removals};
use crate::restore_intent::{AbandonedRestore, recover_abandoned_restores};

/// What became of each leftover that was found.
#[derive(Debug, Default)]
pub struct Cleared {
    pub removals: Vec<InterruptedRemoval>,
    pub restores: Vec<AbandonedRestore>,
}

/// Finish or undo every removal and restore that was cut off, and remove the
/// empty folders they left. Call only with a lease that was just taken, before
/// creating anything.
///
/// `go_on` is asked before each item. So is whether the journal is being
/// restored whole: until that's done, what looks left over may be a file it's
/// still copying. Where the lease doesn't keep every other writer out, such as
/// on a network drive, a computer does nothing and a phone refuses.
pub fn clear_leftovers(
    activity: &Arc<ActivityLease>,
    go_on: &dyn Fn() -> bool,
) -> io::Result<Cleared> {
    let journal = activity.journal_root().canonical_path();
    let go_on = || !whole_journal_restore_blocks(journal) && go_on();
    Ok(Cleared {
        removals: recover_interrupted_removals(activity, &go_on)?,
        restores: recover_abandoned_restores(activity, &go_on)?,
    })
}

/// Look first, and clear only when something is there. True when nothing was:
/// under a lease that keeps every other writer out, that holds until it's let go.
pub(crate) fn clear_any_leftovers(
    activity: &Arc<ActivityLease>,
    go_on: &dyn Fn() -> bool,
) -> io::Result<bool> {
    if matches!(exclusive_local_activity(activity), Ok(true))
        && observe_settled(|| observe_obligations(activity.journal_root()))
            .map_err(io::Error::other)?
            .entries()
            .is_empty()
    {
        return Ok(true);
    }
    clear_leftovers(activity, go_on)?;
    Ok(false)
}

/// What a recovery answers when it can't look: a computer has cleared nothing,
/// and a phone refuses. A step that must report the failure itself, such as
/// [`clear_any_leftovers`], doesn't use this.
pub(crate) fn platform_miss<T>(error: Option<io::Error>) -> io::Result<Vec<T>> {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        Err(error.unwrap_or_else(unsupported_storage))
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _reason = error;
        Ok(Vec::new())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub(crate) fn unsupported_storage() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "the activity lease does not exclude every writer here",
    )
}

/// The answer when the lease doesn't keep every other writer out, or can't say.
/// `None` when it does.
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows",
    target_os = "ios",
    target_os = "android"
))]
pub(crate) fn storage_miss<T>(qualified: io::Result<bool>) -> Option<io::Result<Vec<T>>> {
    match qualified {
        Ok(true) => None,
        Ok(false) => Some(platform_miss(None)),
        Err(error) => Some(platform_miss(Some(error))),
    }
}

/// The answer when the journal can't be inspected. Every job looks for itself
/// afterwards, and refuses there. This only says why nothing was cleared.
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows",
    target_os = "ios",
    target_os = "android"
))]
pub(crate) fn census_miss<T>(error: impl std::fmt::Display) -> io::Result<Vec<T>> {
    log::warn!("nothing cut off was cleared: {error}");
    platform_miss(Some(io::Error::other(error.to_string())))
}

#[cfg(all(test, any(unix, windows)))]
#[allow(
    clippy::unwrap_used,
    clippy::disallowed_methods,
    reason = "disposable journals"
)]
mod tests {
    use super::*;
    use solstone_core_journal_io::JournalRoot;
    use solstone_core_journal_io::whole_journal_restore::{
        hold_target_for_restore, release_target_for_restore,
    };

    /// Until a restore of the whole journal is done, what looks left over may be
    /// what it's still copying.
    #[test]
    fn nothing_is_cleared_while_the_journal_is_restored_whole() {
        let journal = tempfile::tempdir().unwrap();
        let folder = journal.path().join(".tmp-offload-left");
        std::fs::create_dir(&folder).unwrap();
        let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
        let clear = || {
            let activity = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
            clear_leftovers(&activity, &|| true).unwrap()
        };
        hold_target_for_restore(root.canonical_path());
        clear();
        assert!(folder.exists());
        release_target_for_restore(root.canonical_path());
        clear();
        assert!(!folder.exists());
        assert!(observe_obligations(&root).unwrap().entries().is_empty());
    }

    #[test]
    fn a_journal_with_nothing_left_over_says_so() {
        let journal = tempfile::tempdir().unwrap();
        let folder = journal.path().join(".tmp-offload-left");
        std::fs::create_dir(&folder).unwrap();
        let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
        let activity = ActivityLease::try_acquire(root).unwrap();
        assert!(!clear_any_leftovers(&activity, &|| true).unwrap());
        assert!(!folder.exists());
        assert!(clear_any_leftovers(&activity, &|| true).unwrap());
    }
}
