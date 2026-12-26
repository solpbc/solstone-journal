// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What was made from recordings, reached when they leave or come back.
//!
//! The trash moves a recording; what the journal made from it (the activities
//! over it, the day's briefing, the week's page) lives in stores this crate
//! can't see. Every kind that moves a recording takes a [`MadeFrom`] when it
//! is built, so none can move one without reaching what was made from it.

use std::path::Path;

use solstone_core_trash::{Change, Item};

use crate::receipt::Target;

/// What was made from recordings.
pub trait MadeFrom {
    /// Recordings are about to be deleted, and nothing is held for it yet. What takes
    /// long to read is read now, as others wait for those holds.
    fn before_delete(&self, _journal: &Path) {}

    /// The item's recordings `segments` just left (`Detached`) or came back
    /// (`Attached`), under the hold the trash took for them. Runs again, with
    /// the same item, when a stopped change is finished by the sweep, so it
    /// must be safe to repeat.
    fn recordings_changed(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        segments: &[Target],
    ) -> Result<(), String>;

    /// The item is being erased: take its recordings' words out of the earlier
    /// versions of what was made from them. It comes before anything is unlinked,
    /// while the item's own copies still say where those are. An error leaves the
    /// item erasing with its copies, and the erase is tried again:
    /// [`RECORDING_BUSY`](crate::let_go::RECORDING_BUSY) when another job is in
    /// the way, or why something couldn't be saved. A file that can't be read is
    /// only logged, as it would be in the way every time.
    fn forget_recordings(&self, journal: &Path, item: &Item) -> Result<(), String>;

    /// The item's recordings `segments` are being erased: let go of what was
    /// made from them that still names them. Runs again when a stopped
    /// erase is finished, so it must be safe to repeat.
    fn recordings_erased(
        &self,
        _journal: &Path,
        _item: &Item,
        _segments: &[Target],
    ) -> Result<(), String> {
        Ok(())
    }
}

/// For a test or a tool that moves recordings with nothing made from them.
pub struct NothingMade;

impl MadeFrom for NothingMade {
    fn forget_recordings(&self, _journal: &Path, _item: &Item) -> Result<(), String> {
        Ok(())
    }

    fn recordings_changed(
        &self,
        _journal: &Path,
        _item: &Item,
        _change: Change,
        _segments: &[Target],
    ) -> Result<(), String> {
        Ok(())
    }
}
