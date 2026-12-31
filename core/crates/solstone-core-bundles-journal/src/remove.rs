// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Moves a bundle to the journal's Trash.

use solstone_core_bundles::WorkError;
use solstone_core_import::bundle_trash;
use solstone_core_removals::Surface;
use solstone_core_trash::{Item, TrashError};

use crate::{Bundles, Done, JournalError};

impl Bundles<'_> {
    /// It can come back until the Trash erases it. Its pieces stay on the
    /// drives until then, and go the next time each is used. What was brought in
    /// from it stays.
    pub fn remove(&self, bundle: &str) -> Done<Item> {
        // First, while the bundle still says which pieces it has.
        self.workspace.note_pieces(bundle)?;
        let saved = self.workspace.saved_bundles()?.saved.into_iter();
        let mut names = saved.filter(|saved| saved.id == bundle);
        let name = names.next().map(|saved| saved.name);
        let moved = bundle_trash::Bundles::trash(&self.journal, bundle, name, Surface::Cli);
        moved.or_else(|error| match error {
            TrashError::Held(why) if why == bundle_trash::BUSY => Err(WorkError::Busy.into()),
            TrashError::Missing(_) => Err(WorkError::NoSuchBundle.into()),
            // It has left the journal, and the Trash does the rest by itself.
            TrashError::Unfinished(id) => {
                let item = solstone_core_trash::item(&self.journal, &id).ok().flatten();
                item.ok_or(JournalError::NotFinished)
            }
            error => Err(JournalError::NotRemoved(error)),
        })
    }
}
