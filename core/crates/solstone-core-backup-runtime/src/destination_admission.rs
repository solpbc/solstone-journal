// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fmt;
use std::path::Path;
#[cfg(all(unix, not(target_os = "ios")))]
use std::path::PathBuf;

#[cfg(not(target_os = "ios"))]
use solstone_core_backup::FilesUntold;
use solstone_core_journal_io::JournalRoot;
#[cfg(not(target_os = "ios"))]
use solstone_core_journal_io::activity::ActivityLease;
use std::sync::Arc;
#[cfg(any(target_os = "linux", target_os = "android"))]
use std::{
    os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd},
    sync::atomic::{AtomicBool, Ordering},
};

#[derive(Debug)]
pub enum DestinationAdmissionError {
    Failed,
}

/// How many files that aren't here it couldn't tell about, and for each day why.
#[cfg(not(target_os = "ios"))]
fn files_untold(
    listed: Result<solstone_core_retention::brought_back::ListedAgain, String>,
) -> Option<FilesUntold> {
    let untold = match listed {
        Ok(found) => found.untold,
        Err(error) => {
            log::warn!("restore: files brought back and not here weren't looked at: {error}");
            return Some(FilesUntold {
                files: 0,
                why: error,
            });
        }
    };
    let why: Vec<_> = untold
        .iter()
        .map(|untold| match untold.files {
            Some(files) => format!("{}: {files} ({})", untold.day, untold.why),
            None => format!("{}: {}", untold.day, untold.why),
        })
        .collect();
    (!untold.is_empty()).then(|| FilesUntold {
        // A sum without one of them would say too few, so then it's unknown.
        files: untold
            .iter()
            .map(|untold| untold.files.map(|files| files as u64))
            .sum::<Option<u64>>()
            .unwrap_or(0),
        why: why.join("\n"),
    })
}

impl fmt::Display for DestinationAdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "destination admission failed")
    }
}

impl std::error::Error for DestinationAdmissionError {}

#[cfg(any(test, feature = "test-hooks", feature = "test-support"))]
thread_local! {
    #[cfg(target_os = "android")]
    static FORCE_ADMISSION_FAILURE: Box<std::cell::Cell<bool>> = Box::new(std::cell::Cell::new(false));
    #[cfg(not(target_os = "android"))]
    static FORCE_ADMISSION_FAILURE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(any(test, feature = "test-hooks", feature = "test-support"))]
pub fn with_forced_admission_failure<T>(f: impl FnOnce() -> T) -> T {
    FORCE_ADMISSION_FAILURE.with(|cell| {
        struct Reset<'a>(&'a std::cell::Cell<bool>, bool);
        impl Drop for Reset<'_> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }
        let previous = cell.replace(true);
        let _reset = Reset(cell, previous);
        f()
    })
}

pub struct AdmittedDestination {
    #[cfg(windows)]
    root: Arc<JournalRoot>,
    #[cfg(any(target_os = "linux", target_os = "android"))]
    root: Arc<JournalRoot>,
    #[cfg(any(target_os = "linux", target_os = "android"))]
    activity: Arc<ActivityLease>,
    #[cfg(any(target_os = "linux", target_os = "android"))]
    child_lock: OwnedFd,
    #[cfg(any(target_os = "linux", target_os = "android"))]
    callback_path: PathBuf,
    /// The copy can bring a stopped job's leftovers with it, and until
    /// [`Self::settle_leftovers`] they don't end the restore. Never set on
    /// storage where nothing would settle them.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    leftovers_expected: AtomicBool,
    #[cfg(all(
        unix,
        not(any(target_os = "linux", target_os = "android", target_os = "ios"))
    ))]
    path: PathBuf,
    #[cfg(all(
        unix,
        not(any(target_os = "linux", target_os = "android", target_os = "ios"))
    ))]
    retained_root: Arc<JournalRoot>,
    #[cfg(target_os = "ios")]
    target: crate::ios_callable::RestoreTarget,
}

impl AdmittedDestination {
    /// Admit the host's original target without reopening its pathname.
    pub fn admit_bound(root: Arc<JournalRoot>) -> Result<Self, DestinationAdmissionError> {
        #[cfg(any(test, feature = "test-hooks", feature = "test-support"))]
        if FORCE_ADMISSION_FAILURE.with(|cell| cell.get()) {
            return Err(DestinationAdmissionError::Failed);
        }
        root.revalidate_canonical_binding()
            .map_err(|_| DestinationAdmissionError::Failed)?;
        #[cfg(windows)]
        {
            Ok(Self { root })
        }
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            root.canonical_path()
                .to_str()
                .ok_or(DestinationAdmissionError::Failed)?;
            let activity = ActivityLease::try_acquire(Arc::clone(&root))
                .map_err(|_| DestinationAdmissionError::Failed)?;
            let child_lock = activity
                .duplicate_descriptor_for_child()
                .map_err(|_| DestinationAdmissionError::Failed)?;
            let callback_path = PathBuf::from(format!(
                "/proc/self/fd/{}/.",
                root.as_ref().as_fd().as_raw_fd()
            ));
            let leftovers_expected = AtomicBool::new(
                solstone_core_journal_io::media::exclusive_local_activity(&activity)
                    .unwrap_or(false),
            );
            let admitted = Self {
                root,
                activity,
                child_lock,
                callback_path,
                leftovers_expected,
            };
            admitted.revalidate_for_target()?;
            Ok(admitted)
        }
        #[cfg(target_os = "ios")]
        {
            // The native activity lease on the journal root lasts until this
            // admission drops, through every later restore step.
            let target = crate::ios_callable::RestoreTarget::admit(root)
                .map_err(|_| DestinationAdmissionError::Failed)?;
            Ok(Self { target })
        }
        #[cfg(all(
            unix,
            not(any(target_os = "linux", target_os = "android", target_os = "ios"))
        ))]
        {
            Ok(Self {
                path: root.canonical_path().to_owned(),
                retained_root: root,
            })
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = root;
            Err(DestinationAdmissionError::Failed)
        }
    }

    pub fn revalidate_for_target(&self) -> Result<&Path, DestinationAdmissionError> {
        #[cfg(any(test, feature = "test-hooks", feature = "test-support"))]
        {
            if FORCE_ADMISSION_FAILURE.with(|cell| cell.get()) {
                return Err(DestinationAdmissionError::Failed);
            }
        }
        #[cfg(windows)]
        {
            self.root
                .revalidate_canonical_binding()
                .map_err(|_| DestinationAdmissionError::Failed)?;
            Ok(self.root.canonical_path())
        }
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            self.activity
                .revalidate()
                .map_err(|_| DestinationAdmissionError::Failed)?;
            if !self.leftovers_expected.load(Ordering::Relaxed) {
                self.refuse_leftovers()?;
            }
            self.activity
                .revalidate()
                .map_err(|_| DestinationAdmissionError::Failed)?;
            Ok(self.root.canonical_path())
        }
        #[cfg(all(
            unix,
            not(any(target_os = "linux", target_os = "android", target_os = "ios"))
        ))]
        {
            self.retained_root
                .revalidate_canonical_binding()
                .map_err(|_| DestinationAdmissionError::Failed)?;
            Ok(&self.path)
        }
        #[cfg(target_os = "ios")]
        {
            self.target
                .revalidate()
                .map_err(|_| DestinationAdmissionError::Failed)?;
            Ok(self.target.path())
        }
        #[cfg(not(any(unix, windows)))]
        {
            Err(DestinationAdmissionError::Failed)
        }
    }

    /// Refuse a journal with a stopped job's leftovers in it. A first restore
    /// asks before it copies anything: they are this journal's own.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub(crate) fn refuse_leftovers(&self) -> Result<(), DestinationAdmissionError> {
        no_leftovers(&self.root)?
            .then_some(())
            .ok_or(DestinationAdmissionError::Failed)
    }

    /// Settle what the copy brought along, once, and refuse any from then on. Say
    /// which files that aren't here it couldn't tell about.
    #[cfg(not(target_os = "ios"))]
    pub(crate) fn settle_leftovers(
        &self,
        repository: &dyn Fn() -> Option<String>,
        backup: &solstone_core_retention::brought_back::CopiedBackup,
    ) -> Result<Option<FilesUntold>, DestinationAdmissionError> {
        use solstone_core_retention::{brought_back, restore_intent};
        #[cfg(any(target_os = "linux", target_os = "android", windows))]
        let root = &self.root;
        #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
        let root = &self.retained_root;
        // Asked before the lock, which a restore holds only on some systems and
        // storage. Most backups carry nothing.
        let mut untold = None;
        let leftovers = !no_leftovers(root)?;
        if leftovers || brought_back::some_may_be_missing(root) {
            #[cfg(any(target_os = "linux", target_os = "android"))]
            let activity = Ok::<_, std::io::Error>(Arc::clone(&self.activity));
            #[cfg(not(any(target_os = "linux", target_os = "android")))]
            let activity = ActivityLease::try_acquire(Arc::clone(root));
            if leftovers {
                let activity = activity.as_ref().map_err(|error| {
                    log::warn!("restore: the backup's leftovers can't be settled: {error}");
                    DestinationAdmissionError::Failed
                })?;
                restore_intent::settle_carried_leftovers(activity, repository).map_err(
                    |error| {
                        log::warn!("restore: the backup's leftovers weren't settled: {error}");
                        DestinationAdmissionError::Failed
                    },
                )?;
                if !no_leftovers(root)? {
                    return Err(DestinationAdmissionError::Failed);
                }
            }
            // An original just put back is here again. Nothing about these stops
            // a restore: the uploaded copies stay where they are either way.
            let listed = activity
                .map_err(|error| error.to_string())
                .and_then(|activity| {
                    brought_back::list_again(&activity, backup).map_err(|error| error.to_string())
                });
            untold = files_untold(listed);
        }
        #[cfg(any(target_os = "linux", target_os = "android"))]
        self.leftovers_expected.store(false, Ordering::Relaxed);
        Ok(untold)
    }

    pub(crate) fn callback_target(&self) -> &Path {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            &self.callback_path
        }
        #[cfg(windows)]
        {
            self.root.canonical_path()
        }
        #[cfg(all(
            unix,
            not(any(target_os = "linux", target_os = "android", target_os = "ios"))
        ))]
        {
            &self.path
        }
        #[cfg(target_os = "ios")]
        {
            self.target.path()
        }
        #[cfg(not(any(unix, windows)))]
        {
            Path::new("")
        }
    }

    #[cfg(target_os = "ios")]
    pub(crate) fn ios_restore_target(&self) -> &crate::ios_callable::RestoreTarget {
        &self.target
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub(crate) fn child_lock(&self) -> BorrowedFd<'_> {
        self.child_lock.as_fd()
    }
}

#[cfg(not(target_os = "ios"))]
fn no_leftovers(root: &Arc<JournalRoot>) -> Result<bool, DestinationAdmissionError> {
    solstone_core_retention::restore_intent::leftovers_here(root)
        .map(|found| found.is_empty())
        .map_err(|_| DestinationAdmissionError::Failed)
}

#[cfg(all(test, not(target_os = "ios")))]
mod tests {
    use super::*;
    use solstone_core_retention::brought_back::{ListedAgain, Untold};

    #[test]
    fn files_nobody_could_count_are_never_said_to_be_a_number() {
        let day = |files| Untold {
            day: "20260101".into(),
            files,
            why: "no record says",
        };
        let said = |untold| files_untold(Ok(ListedAgain { listed: 1, untold }));
        assert_eq!(said(vec![]), None);
        let counted = said(vec![day(Some(2)), day(Some(3))]).unwrap();
        assert_eq!(counted.files, 5);
        assert_eq!(counted.why.lines().count(), 2);
        assert_eq!(said(vec![day(Some(2)), day(None)]).unwrap().files, 0);
        // It couldn't look at all.
        let never = files_untold(Err("no list".into())).unwrap();
        assert_eq!((never.files, &*never.why), (0, "no list"));
    }
}
