// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Moves a bundle to the journal's Trash.

use std::collections::HashSet;

use solstone_core_bundles::WorkError;
use solstone_core_import::bundle_trash;
use solstone_core_removals::{Entry, Event, Surface, Unit};
use solstone_core_trash::{Item, TrashError};

use crate::{Bundles, Done, JournalError};

/// Far more than can be removed while something is done twice.
const NEWEST: usize = 1000;

/// Somebody works on the bundle, or changes the Trash right now.
fn is_busy(error: &TrashError) -> bool {
    error.busy() || matches!(error, TrashError::Held(why) if why == bundle_trash::BUSY)
}

impl Bundles<'_> {
    /// The bundles that are in the Trash, or on their way there or back.
    pub(crate) fn trashed(&self) -> Done<HashSet<String>> {
        let items = solstone_core_trash::list(&self.journal);
        let items = items.map_err(JournalError::NotRemoved)?.into_iter();
        let bundles = items.filter_map(|item| match item.unit {
            Unit::Bundle { id } => Some(id),
            _ => None,
        });
        Ok(bundles.collect())
    }

    /// The same as the Trash's item with this id, which the caller made up. Done
    /// twice, it's done once, also when the owner has it back by then.
    pub fn remove_as(&self, bundle: &str, item: &str, surface: Surface) -> Done<()> {
        let there = solstone_core_trash::item(&self.journal, item);
        if there.map_err(JournalError::NotRemoved)?.is_none() {
            let was_moved =
                |entry: &Entry| entry.event == Event::Trashed && entry.operation == item;
            let history = solstone_core_removals::history(&self.journal, NEWEST);
            let history = history.map_err(std::io::Error::other)?;
            if history.entries.iter().any(was_moved) {
                return Ok(());
            }
            self.workspace.note_pieces(bundle)?;
        }
        let name = self.name_of(bundle)?;
        let moved = bundle_trash::Bundles::trash_as(&self.journal, bundle, name, surface, item);
        match moved {
            // The Trash does the rest by itself.
            Ok(_) | Err(TrashError::Unfinished(_)) => Ok(()),
            Err(error) if is_busy(&error) => Err(WorkError::Busy.into()),
            Err(TrashError::Missing(_)) => Err(WorkError::NoSuchBundle.into()),
            Err(error) => Err(JournalError::NotRemoved(error)),
        }
    }

    fn name_of(&self, bundle: &str) -> Done<Option<String>> {
        let saved = self.workspace.saved_bundles()?.saved.into_iter();
        let mut names = saved.filter(|saved| saved.id == bundle);
        Ok(names.next().map(|saved| saved.name))
    }

    /// It can come back until the Trash erases it. Its pieces stay on the
    /// drives until then, and go the next time each is used. What was brought in
    /// from it stays.
    pub fn remove(&self, bundle: &str) -> Done<Item> {
        // First, while the bundle still says which pieces it has.
        self.workspace.note_pieces(bundle)?;
        let name = self.name_of(bundle)?;
        let moved = bundle_trash::Bundles::trash(&self.journal, bundle, name, Surface::Cli);
        moved.or_else(|error| match error {
            error if is_busy(&error) => Err(WorkError::Busy.into()),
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
