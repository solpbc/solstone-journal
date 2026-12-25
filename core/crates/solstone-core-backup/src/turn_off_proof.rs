// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a hosted turn-off had shown before it deleted anything.
//!
//! The record can list uploaded files that aren't here and that the storage
//! doesn't have either. A turn-off passes them once it has seen that in the
//! storage. The last thing it deletes is what opens the backup, and a try that
//! stops there leaves nothing to see it in again. So the files it passed are
//! saved first, and only the end of that same turn-off goes by them.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::atomic::{DetailedAtomicOutcome, atomic_replace_detailed};
use solstone_core_journal_io::saved_place::SavedPlace;

/// Local state: backups and copies omit it.
pub const TURN_OFF_PROOF_FILE: &str = "health/hosted-turn-off.json";
const VERSION: u32 = 1;

/// Uploaded files that weren't in a backup's storage when a turn-off looked, and
/// which journal, setup and storage that was.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TurnOffProof {
    version: u32,
    journal_id: String,
    journal_path: String,
    /// `backup_setup_fingerprint`, which holds none of what it stands for.
    setup: String,
    repository_id: String,
    /// By witness.
    gone: BTreeSet<String>,
}

impl TurnOffProof {
    /// `None` when the journal's path can't be written down.
    pub fn new(
        root: &JournalRoot,
        setup: String,
        repository_id: String,
        gone: BTreeSet<String>,
    ) -> Option<Self> {
        Some(Self {
            version: VERSION,
            journal_id: root.identity().observation_id(),
            journal_path: root.canonical_path().to_str()?.to_owned(),
            setup,
            repository_id,
            gone,
        })
    }

    /// The saved one, if it reads whole and is about this journal and setup.
    pub fn saved(root: &JournalRoot, setup: &str) -> Option<Self> {
        let bytes = fs::read(root.canonical_path().join(TURN_OFF_PROOF_FILE)).ok()?;
        let saved: Self = serde_json::from_slice(&bytes).ok()?;
        let here = SavedPlace::at_path(root, &saved.journal_id, &saved.journal_path).is_some();
        (saved.version == VERSION && here && saved.setup == setup).then_some(saved)
    }

    pub fn gone(&self) -> &BTreeSet<String> {
        &self.gone
    }

    /// Have it on the disk. One that an earlier try saved for the same storage
    /// stays as it is, and is only made sure of: that try may have stopped before
    /// it was.
    pub fn keep(&self, root: &JournalRoot) -> io::Result<()> {
        let path = root.canonical_path().join(TURN_OFF_PROOF_FILE);
        if Self::saved(root, &self.setup)
            .is_some_and(|saved| saved.repository_id == self.repository_id)
        {
            return make_sure_of(root, &path);
        }
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let bytes = serde_json::to_vec(self)?;
        let outcome =
            atomic_replace_detailed(&path, &bytes, 0o600).map_err(|error| error.source)?;
        match outcome {
            DetailedAtomicOutcome::Published => Ok(()),
            // Windows has no flush for a folder. The file itself was synced.
            DetailedAtomicOutcome::PublishedDurabilityUncertain { .. } if cfg!(windows) => Ok(()),
            DetailedAtomicOutcome::PublishedDurabilityUncertain { source } => Err(source),
            _ => Err(io::Error::other("the journal folder changed")),
        }
    }
}

fn make_sure_of(root: &JournalRoot, path: &Path) -> io::Result<()> {
    let file = OpenOptions::new().read(true).write(true).open(path)?;
    #[cfg(unix)]
    solstone_core_journal_io::atomic::sync_file(&file)?;
    #[cfg(not(unix))]
    file.sync_all()?;
    let folder = TURN_OFF_PROOF_FILE.rsplit_once('/').expect("in a folder").0;
    solstone_core_journal_io::entry::sync_dir(root.canonical_path(), folder)
        .map_err(io::Error::other)
}

/// A turn-off ended, or another setup took this one's place. One that can't be
/// removed fits no later setup.
pub fn forget_turn_off_proof(journal: &Path) {
    let removed = fs::remove_file(journal.join(TURN_OFF_PROOF_FILE));
    if let Err(error) = removed
        && error.kind() != io::ErrorKind::NotFound
    {
        log::warn!("a finished turn-off's record was left behind: {error}");
    }
}

#[cfg(test)]
mod tests;
