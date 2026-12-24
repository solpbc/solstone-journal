// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether a saved record is about this journal's folder.
//!
//! Records save the folder's device number and inode. A Unix system gives out
//! the device number when it mounts a disk, so a restart can change it, and the
//! journal would then take its own record for another journal's. The inode stays,
//! but it isn't enough: every btrfs subvolume's top folder has the same one. So
//! the record's path, or the other folders it names, have to match as well.
//!
//! Only for a record read back from disk. What is compared while the journal
//! runs, and on Windows, stays exact.

use crate::journal_root::{JournalRoot, is_canonical_identity_observation};
use crate::media::MediaIdentity;

/// The device number a record was saved with, and the same disk's number now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SavedPlace(Option<(u64, u64)>);

impl SavedPlace {
    /// For a record that saves the journal's path.
    pub fn at_path(root: &JournalRoot, number: &str, path: &str) -> Option<Self> {
        (root.canonical_path().to_str() == Some(path))
            .then(|| Self::with_inode(root, number))
            .flatten()
    }

    /// For a record that names folders in the journal, each given as it was
    /// saved and as it is now.
    pub fn with_folders(
        root: &JournalRoot,
        number: &str,
        folders: &[(MediaIdentity, MediaIdentity)],
    ) -> Option<Self> {
        let place = Self::with_inode(root, number)?;
        (!folders.is_empty()
            && folders
                .iter()
                .all(|(saved, now)| place.now(*saved) == Some(*now)))
        .then_some(place)
    }

    fn with_inode(root: &JournalRoot, number: &str) -> Option<Self> {
        let current = root.identity().observation_id();
        if number == current {
            return Some(Self(None));
        }
        let (saved, inode) = unix_numbers(number)?;
        let (now, current) = unix_numbers(&current)?;
        (inode == current).then_some(Self(Some((saved, now))))
    }

    /// What a folder or file the record names would be saved as now. `None` for
    /// one the record puts on another disk than its journal.
    pub fn now(self, saved: MediaIdentity) -> Option<MediaIdentity> {
        match (self.0, saved) {
            (None, saved) => Some(saved),
            (Some((was, device)), MediaIdentity::Unix { device: on, inode }) if on == was => {
                Some(MediaIdentity::Unix { device, inode })
            }
            _ => None,
        }
    }
}

/// The device number and inode in a number saved on a Unix system.
pub(crate) fn unix_numbers(number: &str) -> Option<(u64, u64)> {
    if !is_canonical_identity_observation(number) {
        return None;
    }
    let (device, inode) = number
        .strip_prefix("native-root-v1:unix:")?
        .split_once(':')?;
    Some((
        u64::from_str_radix(device, 16).ok()?,
        u64::from_str_radix(inode, 16).ok()?,
    ))
}

/// `saved` as it would read if this journal's disk had been given another
/// device number since, as a restart can do.
#[cfg(any(test, feature = "test-hooks"))]
pub fn saved_before_a_restart(root: &JournalRoot, saved: &str) -> String {
    let (device, _) =
        unix_numbers(&root.identity().observation_id()).expect("a journal's own number");
    let was = device ^ 0x10_0000;
    let before = saved
        .replace(
            &format!("native-root-v1:unix:{device:016x}:"),
            &format!("native-root-v1:unix:{was:016x}:"),
        )
        .replace(
            &format!("\"device\":{device},"),
            &format!("\"device\":{was},"),
        );
    assert_ne!(before, saved, "it names no folder in this journal");
    before
}

#[cfg(all(test, unix))]
mod tests;
