// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The trash: where what an owner removes waits before it is erased.
//!
//! A thing in the journal is its files plus some metadata. Each kind of thing
//! has one **detach** and one **attach**, and the trash runs both the same way
//! for every kind:
//!
//! - **Detach** moves the thing's files into one folder at the journal root,
//!   [`TRASH_DIR`], and tells the kind to point the journal's references away
//!   from it ([`Kind::references`]). The item keeps what attach needs.
//! - **Attach** moves the files back to where they were, overwriting anything
//!   that has arrived there since, and tells the kind to heal its references.
//! - **Erase** unlinks the files, after the days the owner set
//!   ([`erase_after_days`]) or at once.
//!
//! Every trashed, recovered and erased unit is recorded in the deletion record
//! through `solstone-core-removals`.
//!
//! # One item
//!
//! `TRASH_DIR/<id>/item.json` is the item: its unit, when it was trashed, the
//! journal-relative paths it moved, and its [`State`]. `TRASH_DIR/<id>/files/`
//! holds those paths at the same relative names. Each step publishes the
//! item's state before it moves anything, and every step can run again from
//! what is on disk, so a step a stop interrupts is finished by [`sweep`].
//! A recording is one directory moved by one rename, so it is never partly in
//! the trash and partly in place.
//!
//! # Hidden
//!
//! Nothing that reads or walks the journal looks inside [`TRASH_DIR`], and
//! nothing writes into it but this crate and a whole-journal restore. A root
//! walk skips it through [`is_trash_root_name`].

use std::fmt;
use std::path::{Path, PathBuf};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use solstone_core_journal_io::atomic::{atomic_replace, write_bytes_exclusive};
use solstone_core_journal_io::entry::sync_dir;
use solstone_core_journal_io::locking::{FileLock, LockOptions, hold_lock};
use solstone_core_journal_io::paths::{contained_path, path_lexists};
use solstone_core_journal_io::{AtomicWriteOptions, PathError};
use solstone_core_removals::{Action, Event, OperationId, Removal, Surface, Unit};
use solstone_core_time::{Precision, parse_rfc3339, utc_z};

/// The trash folder, at the journal root.
pub use solstone_core_journal::TRASH_DIR;

/// The item's own record inside its folder.
const ITEM_FILE: &str = "item.json";

/// The item's files, at their journal-relative names.
const FILES_DIR: &str = "files";

/// What attach moved out of the way before it put the item back.
const DISPLACED_DIR: &str = "displaced";

/// What a kind kept with an item for its own attach ([`keep`]).
const KEPT_DIR: &str = "kept";

/// The lock every change to the trash takes: `TRASH_DIR/trash.lock`.
const LOCK_STEM: &str = "trash";

/// The item format this build writes.
pub const SCHEMA: u32 = 1;

/// Days an item waits before the trash erases it, unless the owner set others.
pub const DEFAULT_ERASE_AFTER_DAYS: u32 = 7;

/// The fewest days the owner can set.
pub const MIN_ERASE_AFTER_DAYS: u32 = 1;

/// The most days the owner can set.
pub const MAX_ERASE_AFTER_DAYS: u32 = 30;

/// Where the owner's setting lives in `config/journal.json`: this section,
/// then [`ERASE_AFTER_DAYS_KEY`].
pub const SETTINGS_SECTION: &str = "trash";

/// The setting's key in [`SETTINGS_SECTION`].
pub const ERASE_AFTER_DAYS_KEY: &str = "erase_after_days";

/// The owner's setting, in [`SETTINGS_SECTION`], that what the trash erases is
/// also removed from their backups, and that erase now starts ticked.
pub const ERASE_FROM_BACKUPS_KEY: &str = "erase_from_backups";

pub use solstone_core_journal::is_trash_root_name;

pub mod backup_erase;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod backup_erase_tests;
pub mod erasure_epoch;
mod linked;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod needs_tests;
#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods,
    reason = "test code"
)]
mod originals_tests;
pub use erasure_epoch::{ErasureEpoch, read_erasure_epoch};
pub use linked::{Linked, detach_linked, finish_linked};

/// Where an item stands.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Its files are moving into the trash.
    Detaching,
    /// It is in the trash.
    Trashed,
    /// Its files are moving back.
    Attaching,
    /// Its files are being erased.
    Erasing,
}

/// What an owner act asked of an item that is now attaching or erasing, so a
/// resumed step records the act the owner made.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Pending {
    pub action: Action,
    #[serde(flatten)]
    pub surface: Surface,
    /// When the owner asked.
    pub at: String,
    /// The owner act's operation, when it spans several items (a selection
    /// recovered or erased together); otherwise the item's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    /// The owner chose to also remove it from their backups. Every item the
    /// act erases carries it, so each leaves its own entry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub backups: bool,
    /// The other items of its stretch this act takes, by id, only until each is
    /// marked too ([`mark_rest`]). On the first item marked, whose record then
    /// holds the whole act; nothing finishes that item while it names any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rest: Vec<String>,
}

/// One thing in the trash.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Item {
    pub schema: u32,
    pub id: String,
    pub state: State,
    /// What it is, in the owner's terms and without content.
    pub unit: Unit,
    /// What the owner did to trash it.
    pub action: Action,
    #[serde(flatten)]
    pub surface: Surface,
    /// When it moved to the trash: when the move began.
    pub trashed_at: String,
    /// When its move finished and it was in the trash. A backup taken from then
    /// on holds it only in the trash, or by the marker its detach left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled_at: Option<String>,
    /// When the trash erases it: fixed when it was trashed, so a later change
    /// to the setting never moves an item already waiting.
    pub erase_at: String,
    /// Its journal-relative paths, where attach puts them back.
    pub paths: Vec<String>,
    /// The size of its files.
    pub bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<Pending>,
    /// The owner's own name for it, where nothing else tells two items apart
    /// (an import's file name). Kept with the item and erased with it; never
    /// in the removal history.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Paths it names but didn't take, because another thing still in the
    /// journal held them too ([`Kind::refs`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refs: Vec<String>,
    /// Paths outside it that it can't come back without ([`Kind::needs`]): a
    /// segment's import record, which holds the file the import was given. An
    /// item holding one of them never erases before this one, and erasing it
    /// erases this one too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// The owner act's operation, when it moved several things together (a
    /// set); otherwise the item's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    /// Its files were linked here before a mechanism of the kind's own removed
    /// them from the journal ([`detach_linked`]): settled by what left, never
    /// moved.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub linked: bool,
    /// The stretch of time it was deleted with, when it was ([`detach_stretch`]):
    /// every item of a stretch carries it, so the trash shows, recovers and
    /// erases them as one thing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stretch: Option<Stretch>,
}

/// A stretch of time the owner deleted as one thing. Each item it moved carries
/// it; nothing else records it, so it is gone when the last of them is.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Stretch {
    /// The stretch: the operation it was deleted under, which every item of it
    /// shares.
    #[serde(default)]
    pub id: String,
    /// Its bounds as the owner was shown them, whole segments counted, in the
    /// owner's local wall time (`YYYY-MM-DDTHH:MM:SS`).
    pub from: String,
    pub to: String,
    /// The kinds of recording it took, in the owner's terms (`audio`,
    /// `screen`, `location`, `body`, ...), never what they held.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<String>,
}

impl Item {
    /// When it moved to the trash.
    pub fn trashed_at(&self) -> Option<Timestamp> {
        parse_rfc3339(&self.trashed_at)
            .ok()
            .map(|at| at.timestamp())
    }

    /// Whether the act it is under still names items to mark ([`Pending::rest`]).
    fn still_marking(&self) -> bool {
        matches!(self.state, State::Attaching | State::Erasing)
            && self
                .pending
                .as_ref()
                .is_some_and(|pending| !pending.rest.is_empty())
    }

    /// When the trash erases it.
    pub fn erase_at(&self) -> Option<Timestamp> {
        parse_rfc3339(&self.erase_at).ok().map(|at| at.timestamp())
    }
}

/// Which way a thing's files just moved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    /// They left the journal for the trash.
    Detached,
    /// They came back from the trash.
    Attached,
}

/// What keeps the journal's other writers off a thing's places while its files
/// move. Checked before each move; released when dropped.
pub trait Hold {
    /// Whether moving may continue.
    fn check(&self) -> Result<(), String>;

    /// About to move `path`: whether it may, holding whatever that one path
    /// needs until the next call or the hold is dropped.
    fn moving(&self, _path: &str) -> Result<(), String> {
        self.check()
    }

    /// Let go of the last path lock before references may edit that file.
    /// Keep the item's wider exclusion through the end of recovery.
    fn finish_moving(&self) {}
}

/// One kind of thing the trash can hold: its exclusion and its references.
/// The trash itself does the moving.
pub trait Kind {
    /// Whether this kind holds `unit`.
    fn handles(&self, unit: &Unit) -> bool;

    /// Hold the thing's places in the journal for the length of a move.
    fn hold<'a>(&'a self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'a>, String>;

    /// Revalidate a selection immediately before moving its files, including
    /// after a restart. Called under the trash lock and the path hold, never
    /// for a file already moved. A refusal before a single file moves leaves
    /// it on its original side.
    fn check_move(&self, _journal: &Path, _item: &Item) -> Result<(), String> {
        Ok(())
    }

    /// Recheck claims under the trash lock, before moving any paths or
    /// committing to irreversible removal, including after interruption.
    fn check_claims(&self, _journal: &Path, _item: &Item, _erase: bool) -> Result<(), String> {
        Ok(())
    }

    /// Whether `path` holds the thing itself, rather than nothing or only the
    /// marker its detach left there. Asked under the hold.
    fn present(&self, journal: &Path, path: &str) -> bool;

    /// After the files moved, point the journal's references at what is now
    /// true. `files` names every journal-relative file that moved. Runs again
    /// when a step is resumed, so it must be safe to repeat; an item moves on
    /// only once this has succeeded, so a failure is retried by the sweep.
    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        files: &[String],
    ) -> Result<(), String>;

    /// The thing's paths as they are now, worked out under its hold when it
    /// moves: for a thing chosen earlier and moved later (a set the owner
    /// confirmed), and for one moved at once, so what changed since it was chosen
    /// is what moves. `None` keeps the paths it was chosen with. `chosen` are
    /// those paths, for a kind whose unit doesn't say which thing it is.
    fn current_paths(
        &self,
        _journal: &Path,
        _unit: &Unit,
        _chosen: &[String],
    ) -> Option<Vec<String>> {
        None
    }

    /// Paths the thing names but doesn't hold, kept with its item so recovering
    /// it can tell what it shares with another thing in the trash.
    fn refs(&self, _journal: &Path, _unit: &Unit) -> Vec<String> {
        Vec::new()
    }

    /// Paths outside the thing that it can't come back without, kept with its
    /// item ([`Item::needs`]). The kind's hold refuses a recover while one is
    /// missing or in the trash.
    fn needs(&self, _journal: &Path, _unit: &Unit) -> Vec<String> {
        Vec::new()
    }

    /// Whether a thing of `unit` can hold a path another item needs, so its
    /// detach looks for them ([`Item::needs`]).
    fn may_be_needed(&self, _unit: &Unit) -> bool {
        false
    }

    /// Files outside the thing's primary paths that must travel with it.
    /// Discovered under its hold before publishing the detach intent; after
    /// that, the persisted paths govern every resumed move, recover and erase.
    fn companions(&self, _journal: &Path, _item: &Item) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }

    /// Whether one of the item's paths still has a home to come back to.
    /// One that doesn't stays with the item and goes when the item does: it
    /// belonged to a thing the owner removed since (a recording, an entity, a
    /// facet), and putting it back would make a folder holding only it. The
    /// recover records it erased. A home still waiting in the trash is the
    /// kind's hold to refuse, not this.
    fn returns(&self, _journal: &Path, _item: &Item, _path: &str) -> bool {
        true
    }

    /// The unit for an item [`detach_linked`] kept only `paths` of.
    fn narrowed(&self, unit: &Unit, _paths: &[String]) -> Unit {
        unit.clone()
    }

    /// What must be done before anything is unlinked: keep what honors the
    /// erasure when the thing arrives again, and take its own copies elsewhere in
    /// the journal into the item ([`set_aside`]). Unlike [`Kind::erasing`], a
    /// failure leaves the item erasing, and a sweep tries again.
    fn prepare_erase(&self, _journal: &Path, _item: &Item) -> Result<(), String> {
        Ok(())
    }

    /// Before the item's files are unlinked by an erase: let go of what the
    /// thing still leaves in the journal outside them. Runs again when a
    /// stopped erase is finished, so it must be safe to repeat. A failure is
    /// logged and never stops the item's own erase.
    fn erasing(&self, _journal: &Path, _item: &Item) -> Result<(), String> {
        Ok(())
    }
}

/// Why a trash step did not happen.
#[derive(Debug, thiserror::Error)]
pub enum TrashError {
    /// There is nothing at a path the owner asked to trash.
    #[error("there is no such {0} in your journal")]
    Missing(String),
    /// No item has that id.
    #[error("that is no longer in the trash")]
    NotInTrash,
    /// The item is part-way through another step.
    #[error("that is already being recovered or erased")]
    InFlight,
    /// No kind handles this item.
    #[error("this build can't recover that")]
    UnknownKind,
    /// It left the journal for the trash, and a step after the move failed;
    /// the trash finishes it on its next sweep.
    #[error("it's in the trash, which will finish putting it away")]
    Unfinished(String),
    /// The kind's hold refused, in words the owner can read.
    #[error("{0}")]
    Held(String),
    /// The trash could not be read or changed.
    #[error("your trash couldn't be changed: {0}")]
    Io(String),
}

const BUSY: &str = "your trash is busy; try again";
const LOCK_FAILED: &str = "your trash couldn't be changed";

impl TrashError {
    /// The global Trash lock timed out, so the same choice can be retried.
    pub fn busy(&self) -> bool {
        matches!(self, Self::Held(reason) if reason == BUSY)
    }

    /// What went wrong, without the words about changing the trash: for
    /// reading it.
    pub fn cause(&self) -> String {
        match self {
            Self::Io(error) => error.clone(),
            error => error.to_string(),
        }
    }

    pub fn message_for(&self, locale: &str) -> String {
        use TrashError as E;
        match self {
            E::Missing(item) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.facet.trash.missing",
                [("item", &(item))],
            ),
            E::NotInTrash => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.facet.trash.absent",
                &[],
            ),
            E::InFlight => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.facet.trash.busy",
                &[],
            ),
            E::UnknownKind => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.facet.trash.unknown",
                &[],
            ),
            E::Unfinished(_) => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.journal.facet.trash.unfinished",
                &[],
            ),
            E::Held(message) => message.clone(),
            E::Io(error) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.journal.facet.trash.io",
                [("error", &(error))],
            ),
        }
    }
}

impl From<PathError> for TrashError {
    fn from(error: PathError) -> Self {
        Self::Io(error.to_string())
    }
}

/// Move the paths of one thing into the trash.
///
/// `paths` are journal-relative and must exist. The thing is moved whole or
/// not at all: a stop part-way leaves an item in [`State::Detaching`], which
/// [`sweep`] finishes. It is erased after the days the owner set now
/// ([`erase_after_days`]). Records [`Event::Trashed`].
pub fn detach(
    journal: &Path,
    kind: &dyn Kind,
    unit: Unit,
    action: Action,
    surface: Surface,
    paths: Vec<String>,
) -> Result<Item, TrashError> {
    detach_labelled(journal, kind, unit, action, surface, paths, None)
}

/// [`detach`], keeping the owner's own name for the thing with the item.
pub fn detach_labelled(
    journal: &Path,
    kind: &dyn Kind,
    unit: Unit,
    action: Action,
    surface: Surface,
    paths: Vec<String>,
    label: Option<String>,
) -> Result<Item, TrashError> {
    detach_as(
        journal,
        kind,
        item_id(Timestamp::now()),
        unit,
        action,
        surface,
        paths,
        label,
        Placed::default(),
    )
}

/// Move one member of a durable selection. The caller persists the unique
/// id before this call and never reuses it after recovery. A stop after
/// publication resumes the same item, just as a sweep would.
pub fn detach_reserved(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    chosen: Chosen,
    action: Action,
    surface: Surface,
    operation: &OperationId,
) -> Result<Item, TrashError> {
    if !valid_id(id) {
        return Err(TrashError::NotInTrash);
    }
    if let Some(item) = read_item(journal, id)? {
        if item.operation.as_deref() != Some(operation.as_str()) || item.unit != chosen.unit {
            return Err(TrashError::InFlight);
        }
        if item.state == State::Detaching {
            resume_detach(journal, kinds, id)?;
        }
        return read_item(journal, id)?
            .filter(|v| v.state == State::Trashed)
            .ok_or(TrashError::NotInTrash);
    }
    detach_as(
        journal,
        kind_for(kinds, &chosen.unit)?,
        id.into(),
        chosen.unit,
        action,
        surface,
        chosen.paths,
        chosen.label,
        Placed {
            operation: Some(operation.to_string()),
            ..Placed::default()
        },
    )
}

/// A short run of distinct single-segment reservations. The caller holds
/// the source, every target and entity trust together. Keep the Trash lock
/// through the shared reference writes and the last publication.
pub struct ReservedGroup<'a> {
    pub choices: Vec<(String, Chosen)>,
    pub operation: &'a str,
    pub recovery: Option<&'a str>,
    pub surface: Surface,
}

impl ReservedGroup<'_> {
    /// False means nothing started. The individual path deals with interrupted
    /// moves, changed choices, dependencies and anything with companions.
    pub fn try_move(
        self,
        journal: &Path,
        kind: &dyn Kind,
        hold: &dyn Hold,
        mut references: impl FnMut(&Item, &[String]) -> Result<(), String>,
        commit_references: impl FnOnce(&[Item]) -> Result<(), String>,
    ) -> Result<bool, TrashError> {
        hold.check().map_err(TrashError::Held)?;
        let _lock = lock(journal)?;
        let mut items = Vec::with_capacity(self.choices.len());
        for (id, chosen) in self.choices {
            let [path] = chosen.paths.as_slice() else {
                return Ok(false);
            };
            if !valid_id(&id) || !matches!(chosen.unit, Unit::Segment { .. }) {
                return Ok(false);
            }
            let found = read_item(journal, &id)?;
            let item = if self.recovery.is_some() {
                let Some(item) = found else { return Ok(false) };
                if item.state != State::Trashed
                    || item.unit != chosen.unit
                    || item.paths != chosen.paths
                    || item.operation.as_deref() != Some(self.operation)
                    || item.stretch.is_some()
                    || item.linked
                    || !item.needs.is_empty()
                    || !path_lexists(&trash_entry(journal, &files_rel(&id, path))?)?
                {
                    return Ok(false);
                }
                item
            } else {
                if found.is_some()
                    || kind.may_be_needed(&chosen.unit)
                    || !kind.needs(journal, &chosen.unit).is_empty()
                    || kind
                        .current_paths(journal, &chosen.unit, &chosen.paths)
                        .is_some()
                    || !kind.present(journal, path)
                    || trash_root(journal)
                        .join(&id)
                        .try_exists()
                        .map_err(|e| TrashError::Io(e.to_string()))?
                {
                    return Ok(false);
                }
                let mut item = new_item(
                    journal,
                    id,
                    chosen,
                    Action::SegmentDelete,
                    self.surface,
                    Placed {
                        operation: Some(self.operation.to_owned()),
                        ..Default::default()
                    },
                )?;
                item.refs = kind.refs(journal, &item.unit);
                if !kind
                    .companions(journal, &item)
                    .map_err(TrashError::Io)?
                    .is_empty()
                    || kind.check_move(journal, &item).is_err()
                {
                    return Ok(false);
                }
                item.bytes = item
                    .paths
                    .iter()
                    .map(|path| tree_bytes(&journal.join(path)))
                    .sum();
                item
            };
            if kind.check_claims(journal, &item, false).is_err() {
                return Ok(false);
            }
            items.push(item);
        }
        if self.recovery.is_none() {
            ensure_trash(journal)?;
            independent_files(&mut items, |item| {
                std::fs::create_dir(trash_root(journal).join(&item.id))
                    .map_err(|e| TrashError::Io(e.to_string()))?;
                publish_new(journal, item)
            })?;
        }
        // A later move may change what the earlier recording contributed
        // to an activity. Finish its snapshot and edits before proceeding.
        for item in &mut items {
            let files = if let Some(recovery) = self.recovery {
                hold.moving(&item.paths[0]).map_err(TrashError::Held)?;
                kind.check_claims(journal, item, false)
                    .map_err(TrashError::Held)?;
                item.state = State::Attaching;
                item.pending = Some(Pending {
                    action: Action::Recover,
                    surface: self.surface,
                    at: utc_z(Timestamp::now(), Precision::Millis),
                    operation: Some(recovery.to_owned()),
                    backups: false,
                    rest: Vec::new(),
                });
                publish(journal, item)?;
                move_back(journal, kind, item, hold)?
            } else {
                let files = move_out(journal, kind, item, hold)?;
                if files.is_empty() && !any_moved(journal, item) {
                    return Err(TrashError::Missing(describe(&item.unit).to_owned()));
                }
                files
            };
            references(item, &files).map_err(TrashError::Io)?;
        }
        commit_references(&items).map_err(TrashError::Io)?;
        independent_files(&mut items, |item| {
            if self.recovery.is_some() {
                settle_attach(journal, item)
            } else {
                settle_detach(journal, item)
            }
        })?;
        Ok(true)
    }
}

// Overlap unrelated disk flushes. All workers join, even on a failed write.
fn independent_files(
    items: &mut [Item],
    write: impl Fn(&mut Item) -> Result<(), TrashError> + Sync,
) -> Result<(), TrashError> {
    std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for chunk in items.chunks_mut(items.len().div_ceil(8).max(1)) {
            let write = &write;
            workers.push(
                std::thread::Builder::new()
                    .spawn_scoped(scope, move || chunk.iter_mut().try_for_each(write))
                    .map_err(|e| TrashError::Io(e.to_string()))?,
            );
        }
        for worker in workers {
            worker
                .join()
                .map_err(|_| TrashError::Io("trash publication worker stopped".into()))??;
        }
        Ok(())
    })
}

/// What a set gives each item it moves: its operation, and for a stretch the
/// stretch and the one moment the owner confirmed it, so every item of it
/// shares one trash date and one erase date.
#[derive(Clone, Debug, Default)]
struct Placed {
    operation: Option<String>,
    stretch: Option<Stretch>,
    at: Option<Timestamp>,
    /// The stretch's erase date, fixed when the owner confirmed it.
    erase_at: Option<Timestamp>,
}

/// [`detach_labelled`] under an item id the caller chose, so a set can write
/// the id down before anything moves, and under the set's operation.
#[expect(
    clippy::too_many_arguments,
    reason = "one private step of the public detach, and of a set's"
)]
fn detach_as(
    journal: &Path,
    kind: &dyn Kind,
    id: String,
    unit: Unit,
    action: Action,
    surface: Surface,
    paths: Vec<String>,
    label: Option<String>,
    placed: Placed,
) -> Result<Item, TrashError> {
    let mut item = new_item(
        journal,
        id,
        Chosen { unit, paths, label },
        action,
        surface,
        placed,
    )?;
    let hold = kind.hold(journal, &item).map_err(TrashError::Held)?;
    hold.check().map_err(TrashError::Held)?;
    // What the thing holds is worked out again under its hold, so a writer that
    // changed it since it was chosen can't have its own work taken with it.
    if let Some(paths) = kind.current_paths(journal, &item.unit, &item.paths) {
        if paths.is_empty() {
            return Err(TrashError::Missing(describe(&item.unit).to_owned()));
        }
        item.paths = paths;
    }
    item.refs = kind.refs(journal, &item.unit);
    item.needs = kind.needs(journal, &item.unit);
    let _lock = lock(journal)?;
    let companions = kind.companions(journal, &item).map_err(TrashError::Io)?;
    item.paths.extend(companions);
    // An interrupted publication is a durable claim in its own right.
    // Check before creating it, while no other item can move.
    kind.check_claims(journal, &item, false)
        .map_err(TrashError::Held)?;
    if kind.may_be_needed(&item.unit) {
        item.erase_at = not_before_needing(journal, &item)?;
    }
    for path in &item.paths {
        if !kind.present(journal, path) {
            return Err(TrashError::Missing(describe(&item.unit).to_owned()));
        }
    }
    item.bytes = item
        .paths
        .iter()
        .map(|path| tree_bytes(&journal.join(path)))
        .sum();
    ensure_trash(journal)?;
    let dir = trash_root(journal).join(&item.id);
    match std::fs::create_dir(&dir) {
        Ok(()) => {}
        // A set names its item before moving it, so a stop here leaves the
        // folder with no record yet, and nothing moved into it.
        Err(error)
            if error.kind() == std::io::ErrorKind::AlreadyExists
                && read_item(journal, &item.id)?.is_none() => {}
        Err(error) => return Err(TrashError::Io(error.to_string())),
    }
    if let Err(error) = publish_new(journal, &item) {
        abandon(journal, &item);
        return Err(error);
    }
    match finish_detach(journal, kind, &mut item, hold.as_ref()) {
        Ok(()) => Ok(item),
        // Nothing has moved: the recording is where it was, so leave no item
        // behind for a sweep to finish later.
        Err(error) if !any_moved(journal, &item) => {
            abandon(journal, &item);
            Err(error)
        }
        // It has left the journal; the sweep finishes what remains.
        Err(error) => {
            let locale = solstone_core_cli_copy::manual_log_locale();
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.journal.facet.log.trash.unfinished",
                    [("id", &(item.id)), ("error", &(error.message_for(locale)))]
                )
            );
            Err(TrashError::Unfinished(item.id.clone()))
        }
    }
}

fn new_item(
    journal: &Path,
    id: String,
    chosen: Chosen,
    action: Action,
    surface: Surface,
    placed: Placed,
) -> Result<Item, TrashError> {
    let Chosen { unit, paths, label } = chosen;
    if paths.is_empty() {
        return Err(TrashError::Missing(describe(&unit).to_owned()));
    }
    let Placed {
        operation,
        stretch,
        at,
        erase_at: fixed_erase_at,
    } = placed;
    let now = at.unwrap_or_else(Timestamp::now);
    let erase_at = fixed_erase_at.unwrap_or_else(|| {
        now + SignedDuration::from_hours(24 * i64::from(erase_after_days(journal)))
    });
    Ok(Item {
        schema: SCHEMA,
        id,
        state: State::Detaching,
        unit,
        action,
        surface,
        trashed_at: utc_z(now, Precision::Millis),
        settled_at: None,
        erase_at: utc_z(erase_at, Precision::Millis),
        paths,
        bytes: 0,
        pending: None,
        refs: Vec::new(),
        needs: Vec::new(),
        label,
        operation,
        linked: false,
        stretch,
    })
}

/// Whether any of an item's paths is already in the trash.
fn any_moved(journal: &Path, item: &Item) -> bool {
    item.paths.iter().any(|path| {
        trash_entry(journal, &files_rel(&item.id, path))
            .and_then(|held| Ok(path_lexists(&held)?))
            .unwrap_or(true)
    })
}

/// Whether `item`, on its way into the trash or back, may be part way between
/// the two. Only a recovery with every path still in the trash, and nothing set
/// aside for it, has not begun. What can't be read counts as begun.
pub fn begun(journal: &Path, item: &Item) -> bool {
    let lexists = |rel: &str| Ok::<_, TrashError>(path_lexists(&trash_entry(journal, rel)?)?);
    item.state != State::Attaching
        || lexists(&format!("{}/{DISPLACED_DIR}", item.id)).unwrap_or(true)
        || item
            .paths
            .iter()
            .any(|path| !lexists(&files_rel(&item.id, path)).unwrap_or(false))
}

/// Remove an item whose detach moved nothing.
fn abandon(journal: &Path, item: &Item) {
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: the trash removing an item folder that never held anything"
    )]
    let removed = solstone_core_journal_io::removal::remove_contained_tree(
        journal,
        &trash_root(journal).join(&item.id),
    );
    if let Err(error) = removed {
        log::warn!("trash item {}: an empty item was left: {error}", item.id);
    }
}

/// Move the files of one item back where they were, and heal its references.
/// Something now in the way is overwritten. Records [`Event::Recovered`].
pub fn attach(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
) -> Result<Item, TrashError> {
    attach_as(journal, kinds, id, action, surface, None)
}

/// [`attach`] as one of several items an owner act recovers together,
/// recorded under that act's `operation`.
pub fn attach_in(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: &OperationId,
) -> Result<Item, TrashError> {
    attach_as(
        journal,
        kinds,
        id,
        action,
        surface,
        Some(operation.to_string()),
    )
}

fn attach_as(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: Option<String>,
) -> Result<Item, TrashError> {
    let mut item = read_item(journal, id)?.ok_or(TrashError::NotInTrash)?;
    // A detach hold cannot authorize a recovery even if a concurrent sweep
    // finishes detaching before we get the lock.
    if matches!(item.state, State::Detaching | State::Erasing) {
        return Err(TrashError::InFlight);
    }
    let kind = kind_for(kinds, &item.unit)?;
    let hold = kind.hold(journal, &item).map_err(TrashError::Held)?;
    hold.check().map_err(TrashError::Held)?;
    let _lock = lock(journal)?;
    // Read again under the lock: another step may have settled it.
    item = whole_act(journal, id)?;
    match item.state {
        State::Trashed => {}
        State::Attaching => {}
        State::Detaching | State::Erasing => return Err(TrashError::InFlight),
    }
    kind.check_claims(journal, &item, false)
        .map_err(TrashError::Held)?;
    if item.state == State::Trashed {
        // Asked again under the trash's lock, before it starts back: a home that
        // moved into the trash just now is seen. A recover already under way
        // is finished, never refused part way.
        hold.check().map_err(TrashError::Held)?;
        item.state = State::Attaching;
        item.pending = Some(Pending {
            action,
            surface,
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation,
            backups: false,
            rest: Vec::new(),
        });
        publish(journal, &item)?;
    }
    finish_attach(journal, kind, &item, hold.as_ref())?;
    Ok(item)
}

/// Erase one item now. Records [`Event::Erased`]. `kinds` are the kinds of
/// what it erases (it and what goes with it); one whose kind isn't given is
/// left erasing, for the sweep to finish.
pub fn erase(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
) -> Result<(), TrashError> {
    erase_as(journal, kinds, id, action, surface, None)
}

/// [`erase`] as one of several items an owner act erases together, recorded
/// under that act's `operation`.
pub fn erase_in(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: &OperationId,
) -> Result<(), TrashError> {
    erase_as(
        journal,
        kinds,
        id,
        action,
        surface,
        Some(operation.to_string()),
    )
}

/// [`erase`], with the owner's choice to also remove it from their backups:
/// every item the act erases leaves an entry for the backup to drain
/// ([`backup_erase`]), written before anything is unlinked.
pub fn erase_with(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: Option<&OperationId>,
    backups: bool,
) -> Result<(), TrashError> {
    erase_as_choosing(
        journal,
        kinds,
        id,
        action,
        surface,
        operation.map(ToString::to_string),
        backups,
    )
}

fn erase_as(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: Option<String>,
) -> Result<(), TrashError> {
    erase_as_choosing(journal, kinds, id, action, surface, operation, false)
}

/// Refuse an erase that a kind, or an act still being marked, has a claim
/// against: on `item`, or on what needs it and goes with it. Under the trash's
/// lock.
fn check_erase(journal: &Path, kinds: &[&dyn Kind], item: &Item) -> Result<(), TrashError> {
    if let Ok(kind) = kind_for(kinds, &item.unit) {
        kind.check_claims(journal, item, true)
            .map_err(TrashError::Held)?;
    }
    let needing = needing(journal, item)?;
    for other in &needing {
        if let Ok(kind) = kind_for(kinds, &other.unit) {
            kind.check_claims(journal, other, true)
                .map_err(TrashError::Held)?;
        }
    }
    not_owed(journal, &needing)
}

// A large selection can expire together. Reading the entire Trash for
// every independent item would turn one timer pass into quadratic work.
// Index every possible dependency, including unfinished records. A linked
// record can narrow its paths after publication, never add new ones.
const TIMER_WATCH: &str = ".timer-watch";
struct EraseAct<'a> {
    action: Action,
    surface: Surface,
    operation: Option<&'a OperationId>,
    backups: bool,
}

/// Share the timer's dependency check across one confirmed selection.
/// An uncertain answer always takes the ordinary path.
pub struct EraseBatch<'a> {
    journal: &'a Path,
    index: Option<TimerIndex>,
    act: EraseAct<'a>,
}

impl<'a> EraseBatch<'a> {
    pub fn new(
        journal: &'a Path,
        count: usize,
        action: Action,
        surface: Surface,
        operation: &'a OperationId,
        backups: bool,
    ) -> Self {
        Self {
            journal,
            index: if count >= 64 {
                TimerIndex::start(journal).ok()
            } else {
                None
            },
            act: EraseAct {
                action,
                surface,
                operation: Some(operation),
                backups,
            },
        }
    }

    /// Share a media scrub across independent recordings. None means
    /// nothing started. Once a mark is attempted each id gets its own
    /// result, even if a sibling's claim, write or cleanup failed.
    pub fn try_segments(
        &self,
        kinds: &[&dyn Kind],
        ids: &[String],
        eligible: impl Fn(&Item) -> bool,
        flush: impl FnOnce(),
    ) -> Option<Vec<Result<(), TrashError>>> {
        let index = self.index.as_ref()?;
        if !(2..=32).contains(&ids.len()) {
            return None;
        }
        let journal = self.journal;
        let guard = lock(journal).ok()?;
        let mut items = Vec::new();
        let mut paths = std::collections::BTreeSet::new();
        for id in ids {
            let item = read_item(journal, id).ok()??;
            if item.state != State::Trashed
                || item.linked
                || !item.needs.is_empty()
                || !matches!(item.unit, Unit::Segment { .. })
                || item.paths.len() != 1
                || !index.independent(journal, &item)
                || !eligible(&item)
                || !paths.insert(item.paths[0].clone())
            {
                return None;
            }
            items.push(item);
        }
        // No stretch can owe a mark for a plain item. Keep the same claim
        // and epoch boundary immediately before every Erasing publication.
        let mut results: Vec<_> = items
            .iter_mut()
            .map(|item| index.mark(journal, kinds, item, &self.act))
            .collect();
        drop(guard);
        for (item, result) in items.iter().zip(&mut results) {
            if result.is_ok() {
                *result = prepare_unlink(journal, kinds, item);
            }
        }
        flush();
        for (item, result) in items.iter().zip(&mut results) {
            if result.is_ok() {
                *result = unlink_erased(journal, item);
                if result.is_ok() && !index.independent(journal, item) {
                    erase_linked_within(journal, kinds, item);
                }
            }
        }
        Some(results)
    }

    pub fn erase(&self, kinds: &[&dyn Kind], id: &str) -> Result<(), TrashError> {
        match &self.index {
            Some(index) => index.erase(self.journal, kinds, id, &self.act),
            None => self.act.single(self.journal, kinds, id),
        }
    }
}

impl Drop for EraseBatch<'_> {
    fn drop(&mut self) {
        if self.index.is_some() {
            maybe_settle_erasure(self.journal);
        }
    }
}

impl EraseAct<'_> {
    fn single(&self, journal: &Path, kinds: &[&dyn Kind], id: &str) -> Result<(), TrashError> {
        erase_with(
            journal,
            kinds,
            id,
            self.action,
            self.surface,
            self.operation,
            self.backups,
        )
    }
}

struct TimerIndex {
    watch: String,
    homes: std::collections::BTreeSet<String>,
}

impl TimerIndex {
    fn start(journal: &Path) -> Result<Self, TrashError> {
        let watch = item_id(Timestamp::now());
        {
            let _lock = lock(journal)?;
            atomic_replace(
                trash_root(journal).join(TIMER_WATCH),
                watch.as_bytes(),
                AtomicWriteOptions { mode: Some(0o600) },
            )
            .map_err(|e| TrashError::Io(e.to_string()))?;
        }
        let mut homes = std::collections::BTreeSet::new();
        for item in every_item(journal)? {
            for path in item
                .needs
                .iter()
                .chain(item.paths.iter().filter(|_| item.linked))
            {
                homes.insert(path.clone());
                for (at, _) in path.match_indices('/') {
                    if let Some(parent) = path.get(..at) {
                        homes.insert(parent.to_owned());
                    }
                }
            }
        }
        Ok(Self { watch, homes })
    }

    fn independent(&self, journal: &Path, item: &Item) -> bool {
        item.stretch.is_none()
            && item.paths.iter().all(|p| !self.homes.contains(p))
            && std::fs::read(trash_root(journal).join(TIMER_WATCH))
                .is_ok_and(|v| v == self.watch.as_bytes())
    }

    fn mark(
        &self,
        journal: &Path,
        kinds: &[&dyn Kind],
        item: &mut Item,
        act: &EraseAct<'_>,
    ) -> Result<(), TrashError> {
        kind_for(kinds, &item.unit)?
            .check_claims(journal, item, true)
            .map_err(TrashError::Held)?;
        erasure_epoch::begin_erasure(journal)?;
        item.state = State::Erasing;
        item.pending = Some(Pending {
            action: act.action,
            surface: act.surface,
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: act.operation.map(ToString::to_string),
            backups: act.backups,
            rest: Vec::new(),
        });
        publish(journal, item)?;
        Ok(())
    }

    fn erase(
        &self,
        journal: &Path,
        kinds: &[&dyn Kind],
        id: &str,
        act: &EraseAct<'_>,
    ) -> Result<(), TrashError> {
        let guard = lock(journal)?;
        let mut item = whole_act(journal, id)?;
        if item.state != State::Trashed || !self.independent(journal, &item) {
            drop(guard);
            return act.single(journal, kinds, id);
        }
        self.mark(journal, kinds, &mut item, act)?;
        drop(guard);
        finish_erase(journal, kinds, &item)?;
        if !self.independent(journal, &item) {
            erase_linked_within(journal, kinds, &item);
        }
        // The caller settles the epoch once after the entire pass.
        Ok(())
    }
}

fn erase_as_choosing(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: Option<String>,
    backups: bool,
) -> Result<(), TrashError> {
    let lock = lock(journal)?;
    let mut item = whole_act(journal, id)?;
    match item.state {
        State::Trashed => {
            check_erase(journal, kinds, &item)?;
            // Advance the permanent-erasure epoch and set erasing=true BEFORE
            // publishing State::Erasing, running hooks, or unlinking files so
            // any concurrent export or watcher sees the invalidation in O(1)
            // without scanning .trash, and an epoch write failure fails closed
            // before mutating Trash state or removing any files.
            erasure_epoch::begin_erasure(journal)?;
            item.state = State::Erasing;
            item.pending = Some(Pending {
                action,
                surface,
                at: utc_z(Timestamp::now(), Precision::Millis),
                operation,
                backups,
                rest: Vec::new(),
            });
            publish(journal, &item)?;
        }
        State::Erasing => {
            check_erase(journal, kinds, &item)?;
            erasure_epoch::begin_erasure(journal)?;
        }
        State::Detaching | State::Attaching => return Err(TrashError::InFlight),
    }
    // What needs it is marked erasing under the same act and the same lock, so a
    // stop part way leaves those erasing too, for the sweep to finish: never
    // waiting in the trash without what they need.
    let needing = mark_needing_erased(journal, &item)?;
    // Once it is marked erasing nothing else takes it, so the unlink, which
    // can take a while for a long recording, runs without the trash's lock.
    drop(lock);
    let result = (|| -> Result<(), TrashError> {
        finish_erase(journal, kinds, &item)?;
        erase_linked_within(journal, kinds, &item);
        for other in needing {
            match finish_erase(journal, kinds, &other) {
                // What was released from it goes with it too, as when it is
                // erased on its own.
                Ok(()) => erase_linked_within(journal, kinds, &other),
                Err(error) => log::warn!(
                    "trash item {}: not erased with {}: {error}",
                    other.id,
                    item.id
                ),
            }
        }
        Ok(())
    })();
    maybe_settle_erasure(journal);
    result
}

/// Whether `path` is below `home`. Asked of every pair of a large import's
/// segments and the originals waiting in the trash, so it makes no string.
fn below(path: &str, home: &str) -> bool {
    path.strip_prefix(home)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether `held`, a path an item holds, is `needed` or above it.
fn holds_needed(held: &str, needed: &str) -> bool {
    needed == held || below(needed, held)
}

/// Whether `item` needs something at or below one of `held`.
fn needs_any(item: &Item, held: &[String]) -> bool {
    item.needs
        .iter()
        .any(|needed| held.iter().any(|held| holds_needed(held, needed)))
}

/// The erase date for `item`, never before any item still in the trash that
/// needs what it holds: an import's record is erased with the last of its
/// segments to be erased. Read under the trash's lock.
fn not_before_needing(journal: &Path, item: &Item) -> Result<String, TrashError> {
    let mut at = item.erase_at.clone();
    let mut latest = item.erase_at();
    for other in all_items(journal)? {
        if other.id == item.id || other.state == State::Erasing {
            continue;
        }
        if needs_any(&other, &item.paths)
            && let Some(theirs) = other.erase_at()
            && latest.is_none_or(|mine| theirs > mine)
        {
            latest = Some(theirs);
            at = other.erase_at.clone();
        }
    }
    Ok(at)
}

/// Mark erasing, under the act erasing `erased`, every item in the trash that
/// needs something it held: a segment is never back without its import's
/// record. Under the trash's lock. Returns them, to erase after it.
fn mark_needing_erased(journal: &Path, erased: &Item) -> Result<Vec<Item>, TrashError> {
    let mut marked = Vec::new();
    for mut other in needing(journal, erased)? {
        other.state = State::Erasing;
        other.pending = erased.pending.clone();
        publish(journal, &other)?;
        marked.push(other);
    }
    Ok(marked)
}

/// Items still in the trash that need a path `item` holds: what erasing it
/// erases too.
pub fn needing(journal: &Path, item: &Item) -> Result<Vec<Item>, TrashError> {
    Ok(all_items(journal)?
        .into_iter()
        .filter(|other| {
            other.id != item.id && other.state == State::Trashed && needs_any(other, &item.paths)
        })
        .collect())
}

/// Whether every file of `item` lived inside one of `homes`.
fn inside(item: &Item, homes: &[String]) -> bool {
    !item.paths.is_empty()
        && item
            .paths
            .iter()
            .all(|path| homes.iter().any(|home| below(path, home)))
}

/// Whether an erase of `homes` takes `item` with it: the originals released
/// from a recording go with it, and anything else in the trash keeps its own
/// date.
fn goes_within(item: &Item, homes: &[String]) -> bool {
    item.linked && inside(item, homes)
}

/// Whether original files that came from something being erased wait in the
/// trash, by what the erase does with them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OriginalsWithin {
    /// Some are erased with it.
    pub goes: bool,
    /// Some stay until their own date, and can't be recovered once what they
    /// came from is erased.
    pub stays: bool,
}

/// What erasing `homes` now, and the items `erasing` names, does with the
/// originals waiting in the trash, by the test the erase itself uses. An item
/// it names is erased as itself, and isn't one of them. `homes` is asked only
/// when something in the trash could count.
///
/// An error when that can't be told: a record that can't be read holds files
/// of theirs, or an original of theirs is still moving. Reads only.
pub fn originals_within(
    journal: &Path,
    erasing: &[String],
    homes: impl FnOnce() -> Result<Vec<String>, TrashError>,
) -> Result<OriginalsWithin, TrashError> {
    let mut unread = Vec::new();
    let items = items_read(journal, |id, error| {
        unread.push((id.to_owned(), error));
        Ok(())
    })?;
    let erasing: std::collections::BTreeSet<_> = erasing.iter().collect();
    let mut found = OriginalsWithin::default();
    let waiting: Vec<&Item> = items
        .iter()
        .filter(|item| {
            matches!(item.unit, Unit::Originals { .. })
                && item.state != State::Erasing
                && !erasing.contains(&item.id)
        })
        .collect();
    if waiting.is_empty() && unread.is_empty() {
        return Ok(found);
    }
    let mut homes = homes()?;
    homes.extend(
        items
            .iter()
            .filter(|item| erasing.contains(&item.id))
            .flat_map(|item| item.paths.iter().cloned()),
    );
    // What needs something erased goes too, with the originals released from it.
    let needing: Vec<String> = items
        .iter()
        .filter(|item| item.state == State::Trashed && needs_any(item, &homes))
        .flat_map(|item| item.paths.iter().cloned())
        .collect();
    homes.extend(needing);
    for (id, error) in unread {
        for home in &homes {
            if path_lexists(&trash_root(journal).join(files_rel(&id, home)))? {
                return Err(error);
            }
        }
    }
    for item in waiting.into_iter().filter(|item| inside(item, &homes)) {
        if item.state != State::Trashed {
            return Err(TrashError::InFlight);
        }
        if goes_within(item, &homes) {
            found.goes = true;
        } else {
            found.stays = true;
        }
    }
    Ok(found)
}

/// A linked item whose every file lived inside the item just erased goes with
/// it, under the same act: an owner who erases a recording has erased the
/// originals released from it too. A stop before this leaves it on its own
/// timer, and a recover of it refuses, its home being gone.
fn erase_linked_within(journal: &Path, kinds: &[&dyn Kind], erased: &Item) {
    let Ok(items) = all_items(journal) else {
        return;
    };
    let pending = erased.pending.clone();
    for other in items {
        if other.id == erased.id
            || other.state != State::Trashed
            || !goes_within(&other, &erased.paths)
        {
            continue;
        }
        let backups = pending.as_ref().is_some_and(|pending| pending.backups);
        let (action, surface, operation) = pending
            .clone()
            .map_or((Action::Erase, timer_surface(), None), |pending| {
                (pending.action, pending.surface, pending.operation)
            });
        if let Err(error) = erase_as_choosing(
            journal, kinds, &other.id, action, surface, operation, backups,
        ) {
            log::warn!(
                "trash item {}: not erased with {}: {error}",
                other.id,
                erased.id
            );
        }
    }
}

/// Every item in the trash that stretch `id` moved, whatever its state: what
/// recovering or erasing the stretch acts on.
pub fn stretch_members(journal: &Path, id: &str) -> Result<Vec<Item>, TrashError> {
    let mut members: Vec<Item> = all_items(journal)?
        .into_iter()
        .filter(|item| {
            item.stretch
                .as_ref()
                .is_some_and(|stretch| stretch.id == id)
        })
        .collect();
    members.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(members)
}

/// Why a stretch can't be recovered or erased now, as a code the pages give
/// their own words: a stop left it part way into the trash, and the sweep is
/// still moving the rest in.
pub const STRETCH_FINISHING: &str = "stretch_finishing";

/// Why a stretch can't be recovered yet: one of its things needs an import
/// that waits in the trash outside it. Recover that first.
pub const STRETCH_NEEDS: &str = "import_in_trash";

fn refused_code(code: &str, extra: Option<(&str, String)>) -> TrashError {
    let mut value = serde_json::json!({ "code": code });
    if let Some((key, text)) = extra {
        value[key] = serde_json::json!(text);
    }
    TrashError::Held(value.to_string())
}

/// Whether stretch `id`'s set is still owed something.
fn stretch_finishing(journal: &Path, id: &str) -> bool {
    stretches_unfinished(journal)
        .iter()
        .any(|(stretch, owed)| stretch.id == id && *owed > 0)
}

/// Recover a stretch of time whole, as one act. Every one of its items is
/// marked recovering under the trash's lock before any moves, so a stop part
/// way leaves them all recovering, and the sweep finishes every one: no part
/// of a stretch comes back alone. Refused whole while its set is still being
/// moved in, while any item of it is part way through another step, and while
/// one of its things needs something outside it that waits in the trash.
/// Imports come back before what needs them.
pub fn recover_stretch(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: &OperationId,
) -> Result<Vec<Item>, TrashError> {
    let mut ordered = {
        let _lock = lock(journal)?;
        if stretch_finishing(journal, id) {
            return Err(refused_code(STRETCH_FINISHING, None));
        }
        finish_marking(journal);
        let members = stretch_members(journal, id)?;
        if members.is_empty() {
            return Err(TrashError::NotInTrash);
        }
        if members.iter().any(|item| item.state != State::Trashed) {
            return Err(TrashError::InFlight);
        }
        let inside: Vec<&str> = members.iter().map(|item| item.id.as_str()).collect();
        let everything = all_items(journal)?;
        for item in &members {
            kind_for(kinds, &item.unit)?
                .check_claims(journal, item, false)
                .map_err(TrashError::Held)?;
            for need in &item.needs {
                let outside = everything.iter().find(|other| {
                    !inside.contains(&other.id.as_str())
                        && other.paths.iter().any(|held| holds_needed(held, need))
                });
                if let Some(other) = outside {
                    return Err(refused_code(
                        STRETCH_NEEDS,
                        Some(("item", other.id.clone())),
                    ));
                }
                let met_inside = members
                    .iter()
                    .any(|other| other.paths.iter().any(|held| holds_needed(held, need)));
                if !met_inside && !journal.join(need).exists() {
                    return Err(refused_code("import_gone", None));
                }
            }
        }
        let pending = Pending {
            action,
            surface,
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: Some(operation.to_string()),
            backups: false,
            rest: Vec::new(),
        };
        mark_whole(journal, members, State::Attaching, pending)?
    };
    ordered.sort_by_key(|item| return_order(kinds, item));
    let mut first_error = None;
    for item in &ordered {
        // Marked recovering: each is finished, now or by the sweep.
        if let Err(error) = attach_as(journal, kinds, &item.id, action, surface, None)
            && first_error.is_none()
        {
            log::warn!(
                "trash item {}: recover of its stretch left for the sweep: {error}",
                item.id
            );
            first_error = Some(TrashError::Unfinished(item.id.clone()));
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(ordered),
    }
}

/// Erase a stretch of time whole, as one act. Every one of its items, and
/// every item outside it that needs one of them (an import's segments deleted
/// earlier, never back without it), is marked erasing under the trash's lock
/// before anything is unlinked, so a stop part way leaves them all erasing for
/// the sweep. Refused while its set is still being moved in.
pub fn erase_stretch(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: &OperationId,
) -> Result<Vec<Item>, TrashError> {
    erase_stretch_with(journal, kinds, id, action, surface, operation, false)
}

/// [`erase_stretch`], with the owner's choice to also remove it from their
/// backups.
pub fn erase_stretch_with(
    journal: &Path,
    kinds: &[&dyn Kind],
    id: &str,
    action: Action,
    surface: Surface,
    operation: &OperationId,
    backups: bool,
) -> Result<Vec<Item>, TrashError> {
    let (members, needing) = {
        let _lock = lock(journal)?;
        if stretch_finishing(journal, id) {
            return Err(refused_code(STRETCH_FINISHING, None));
        }
        finish_marking(journal);
        let members = stretch_members(journal, id)?;
        if members.is_empty() {
            return Err(TrashError::NotInTrash);
        }
        if members.iter().any(|item| {
            matches!(item.state, State::Detaching | State::Attaching) || item.still_marking()
        }) {
            return Err(TrashError::InFlight);
        }
        for item in &members {
            check_erase(journal, kinds, item)?;
        }
        erasure_epoch::begin_erasure(journal)?;
        let pending = Pending {
            action,
            surface,
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: Some(operation.to_string()),
            backups,
            rest: Vec::new(),
        };
        let marked = mark_whole(journal, members, State::Erasing, pending)?;
        let mut needing = Vec::new();
        for item in &marked {
            needing.extend(mark_needing_erased(journal, item)?);
        }
        (marked, needing)
    };
    for item in members.iter().chain(needing.iter()) {
        match finish_erase(journal, kinds, item) {
            Ok(()) => erase_linked_within(journal, kinds, item),
            Err(error) => log::warn!(
                "trash item {}: erase of its stretch left for the sweep: {error}",
                item.id
            ),
        }
    }
    maybe_settle_erasure(journal);
    Ok(members)
}

/// What comes back first when several do: what another may need, then what
/// needs nothing.
fn return_order(kinds: &[&dyn Kind], item: &Item) -> (bool, bool) {
    let needed = kind_for(kinds, &item.unit).is_ok_and(|kind| kind.may_be_needed(&item.unit));
    (!needed, !item.needs.is_empty())
}

/// Mark every waiting item of a stretch `state` under one act, and return all
/// of `members` as they are now. The first record written names the rest, so
/// from that write on the act is the owner's whole act: a stop, or an item that
/// can't be written, leaves the rest for the sweep to mark. Under the trash's
/// lock.
fn mark_whole(
    journal: &Path,
    members: Vec<Item>,
    state: State,
    mut pending: Pending,
) -> Result<Vec<Item>, TrashError> {
    let (waiting, mut marked): (Vec<Item>, Vec<Item>) = members
        .into_iter()
        .partition(|item| item.state == State::Trashed);
    let mut waiting = waiting.into_iter();
    let Some(mut first) = waiting.next() else {
        return Ok(marked);
    };
    pending.rest = waiting.map(|item| item.id).collect();
    first.state = state;
    first.pending = Some(pending);
    publish(journal, &first)?;
    let id = first.id.clone();
    marked.extend(mark_rest(journal, first).map_err(|error| {
        log::warn!("trash item {id}: the rest of its stretch left for the sweep: {error}");
        TrashError::Unfinished(id)
    })?);
    Ok(marked)
}

/// Mark the items `first`'s act still names, as it is marked, then let `first`
/// go on: its record names them until every one is. Returns it and what it
/// marked. Only a waiting item of the same stretch is taken: whatever else a
/// record names says nothing about what the owner chose. One that can't be
/// read or written doesn't hold up the others, and `first` waits for it.
/// Safe to run again. Under the trash's lock.
fn mark_rest(journal: &Path, mut first: Item) -> Result<Vec<Item>, TrashError> {
    let stretch = first.stretch.as_ref().map(|stretch| stretch.id.clone());
    let rest = match &mut first.pending {
        Some(pending) if !pending.rest.is_empty() => std::mem::take(&mut pending.rest),
        _ => return Ok(vec![first]),
    };
    let mut marked = Vec::new();
    let mut failed = None;
    for id in rest {
        let one = read_item(journal, &id).and_then(|other| {
            let Some(mut other) = other.filter(|other| {
                other.state == State::Trashed
                    && stretch.is_some()
                    && other.stretch.as_ref().map(|stretch| &stretch.id) == stretch.as_ref()
            }) else {
                return Ok(None);
            };
            other.state = first.state;
            other.pending.clone_from(&first.pending);
            publish(journal, &other)?;
            Ok(Some(other))
        });
        match one {
            Ok(other) => marked.extend(other),
            Err(error) => failed = Some(error),
        }
    }
    if let Some(error) = failed {
        return Err(error);
    }
    publish(journal, &first)?;
    marked.insert(0, first);
    Ok(marked)
}

/// Finish marking every act over a stretch that a stop left part way, before
/// anything decides on what its items are. Under the trash's lock.
fn finish_marking(journal: &Path) {
    for item in all_items(journal).unwrap_or_default() {
        let id = item.id.clone();
        if let Err(error) = finish_marking_of(journal, item) {
            log::warn!("trash item {id}: the rest of its stretch isn't marked yet: {error}");
        }
    }
}

fn finish_marking_of(journal: &Path, item: Item) -> Result<(), TrashError> {
    if !item.still_marking() {
        return Ok(());
    }
    if item.state == State::Erasing {
        // As when the act began: before another item is marked erasing.
        erasure_epoch::begin_erasure(journal)?;
    }
    mark_rest(journal, item).map(|_| ())
}

/// Item `id`, once the act it is under has marked all it takes: finishing it
/// sooner would lose which others the owner chose with it. Under the trash's
/// lock.
fn whole_act(journal: &Path, id: &str) -> Result<Item, TrashError> {
    let item = read_item(journal, id)?.ok_or(TrashError::NotInTrash)?;
    match item.state {
        State::Trashed => not_owed(journal, std::slice::from_ref(&item))?,
        _ => finish_marking_of(journal, item)?,
    }
    read_item(journal, id)?.ok_or(TrashError::NotInTrash)
}

/// Refuse while an act over a stretch still owes one of `items` its mark, after
/// marking what can be: another act taking it first would split the stretch.
/// Under the trash's lock.
fn not_owed(journal: &Path, items: &[Item]) -> Result<(), TrashError> {
    // An act only takes items of its own stretch.
    if items.iter().all(|item| item.stretch.is_none()) {
        return Ok(());
    }
    finish_marking(journal);
    let owed = owed_ids(&all_items(journal)?, |_| true);
    if items.iter().any(|item| owed.contains(&item.id)) {
        return Err(TrashError::InFlight);
    }
    Ok(())
}

/// The items that acts not done marking still name, by id.
fn owed_ids(items: &[Item], act: impl Fn(&Item) -> bool) -> std::collections::BTreeSet<String> {
    items
        .iter()
        .filter(|item| act(item))
        .filter_map(|item| item.pending.as_ref())
        .flat_map(|pending| pending.rest.iter().cloned())
        .collect()
}

/// What a recover that stopped part way will still bring back, on the next
/// sweep: each item marked recovering, and any its act names and hasn't marked.
pub fn coming_back(journal: &Path) -> Result<Vec<Item>, TrashError> {
    let mut items = all_items(journal)?;
    let owed = owed_ids(&items, |item| item.state == State::Attaching);
    items.retain(|item| item.state == State::Attaching || owed.contains(&item.id));
    Ok(items)
}

/// Stretches whose set a stop left part way: still being moved into the trash,
/// for the sweep to finish. Each with how many of its things are still owed.
pub fn stretches_unfinished(journal: &Path) -> Vec<(Stretch, usize)> {
    waiting_sets(journal)
        .into_iter()
        .filter_map(|set| {
            let owed = set.entries.iter().filter(|entry| !entry.settled).count();
            set.stretch.map(|stretch| (stretch, owed))
        })
        .collect()
}

/// Everything in the trash, newest first. Items part-way through a step are
/// left out: they are on their way in, back or out.
pub fn list(journal: &Path) -> Result<Vec<Item>, TrashError> {
    let mut items: Vec<Item> = all_items(journal)?
        .into_iter()
        .filter(|item| item.state == State::Trashed)
        .collect();
    items.sort_by(|left, right| {
        right
            .trashed_at
            .cmp(&left.trashed_at)
            .then(right.id.cmp(&left.id))
    });
    Ok(items)
}

/// Items part-way through a step: on their way in, back or out, or stopped
/// there until the next sweep finishes them.
pub fn unfinished(journal: &Path) -> Result<usize, TrashError> {
    Ok(all_items(journal)?
        .iter()
        .filter(|item| item.state != State::Trashed)
        .count())
}

/// Items stopped part way, oldest first, for a page that shows each: the
/// ones [`unfinished`] counts, but only while no step is moving one now (a
/// step holds the trash's lock while it moves), so an item a live request is
/// moving isn't shown as stopped.
pub fn stopped(journal: &Path) -> Result<Vec<Item>, TrashError> {
    let Ok(_quiet) = hold_lock(
        trash_root(journal).join(LOCK_STEM),
        LockOptions {
            timeout: std::time::Duration::ZERO,
            ..LockOptions::default()
        },
    ) else {
        return Ok(Vec::new());
    };
    let mut items: Vec<Item> = all_items(journal)?
        .into_iter()
        .filter(|item| matches!(item.state, State::Detaching | State::Attaching))
        // A linked item waits on its own request's removal, outside the
        // trash's lock: it is moving, not stopped, while that holds it.
        .filter(|item| !(item.linked && linked::running(journal, &item.id)))
        .collect();
    items.sort_by(|left, right| left.trashed_at.cmp(&right.trashed_at));
    Ok(items)
}

/// Items moving now, or stopped part way and waiting for the sweep: on their
/// way into the trash or back out of it. A writer that would write where one
/// of them moves waits for it.
pub fn moving(journal: &Path) -> Result<Vec<Item>, TrashError> {
    // An item whose record can't be read could be one of them.
    Ok(every_item(journal)?
        .into_iter()
        .filter(|item| matches!(item.state, State::Detaching | State::Attaching))
        .collect())
}

/// Clear the `erasing` flag in `health/trash-erasure-epoch.json` under the
/// Trash lock once no `State::Erasing` items remain. Never runs on the export
/// hot path; exports inspect only `read_erasure_epoch` in O(1).
fn maybe_settle_erasure(journal: &Path) {
    let Ok(epoch) = erasure_epoch::read_erasure_epoch(journal) else {
        return;
    };
    if !epoch.erasing {
        return;
    }
    let root = trash_root(journal);
    if !root.is_dir() {
        let _ = erasure_epoch::settle_erasure(journal);
        return;
    }
    let Ok(_lock) = hold_lock(root.join(LOCK_STEM), LockOptions::default()) else {
        return;
    };
    if every_item(journal)
        .is_ok_and(|items| !items.into_iter().any(|item| item.state == State::Erasing))
    {
        let _ = erasure_epoch::settle_erasure(journal);
    }
}

/// Exclusive, nonblocking access for a domain clearing derived data from all
/// restorable payloads. Item records remain intact, so recovery keeps working.
pub struct PayloadScrub<'a> {
    journal: &'a Path,
    _lock: FileLock,
}

pub fn hold_payload_scrub(journal: &Path) -> Result<PayloadScrub<'_>, TrashError> {
    ensure_trash(journal)?;
    let lock = hold_lock(
        trash_root(journal).join(LOCK_STEM),
        LockOptions {
            timeout: std::time::Duration::ZERO,
            ..LockOptions::default()
        },
    )
    .map_err(|e| TrashError::Held(e.to_string()))?;
    Ok(PayloadScrub {
        journal,
        _lock: lock,
    })
}

impl PayloadScrub<'_> {
    /// `accept` sees the original journal-relative file coordinate. Only the
    /// trash walks and removes its payloads, including displaced recovery copies.
    pub fn remove_files(&self, accept: impl Fn(&str) -> bool) -> Result<usize, TrashError> {
        let mut removed = 0;
        for item in every_item(self.journal)? {
            for part in [FILES_DIR, DISPLACED_DIR] {
                let base = format!("{}/{part}", item.id);
                let mut pending = vec![(base, String::new())];
                while let Some((relative, original)) = pending.pop() {
                    let path = trash_entry(self.journal, &relative)?;
                    let metadata = match std::fs::symlink_metadata(&path) {
                        Ok(m) => m,
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                        Err(e) => return Err(TrashError::Io(e.to_string())),
                    };
                    if metadata.is_dir() {
                        for entry in
                            std::fs::read_dir(&path).map_err(|e| TrashError::Io(e.to_string()))?
                        {
                            let entry = entry.map_err(|e| TrashError::Io(e.to_string()))?;
                            let name = entry
                                .file_name()
                                .into_string()
                                .map_err(|_| TrashError::Io("invalid trash filename".into()))?;
                            let original = if original.is_empty() {
                                name.clone()
                            } else {
                                format!("{original}/{name}")
                            };
                            pending.push((format!("{relative}/{name}"), original));
                        }
                    } else if accept(&original) {
                        std::fs::remove_file(&path).map_err(|e| TrashError::Io(e.to_string()))?;
                        sync_trash_parent(self.journal, &relative);
                        removed += 1;
                    }
                }
            }
        }
        Ok(removed)
    }

    /// Rewrite matching regular files inside trash payloads in place, preserving
    /// item records and recoverability. Symlinks are refused. Returning `Ok(None)`
    /// leaves the file untouched.
    pub fn rewrite_files(
        &self,
        accept: impl Fn(&str) -> bool,
        transform: impl Fn(&[u8]) -> Result<Option<Vec<u8>>, String>,
    ) -> Result<usize, TrashError> {
        let mut rewritten = 0;
        for item in every_item(self.journal)? {
            for part in [FILES_DIR, DISPLACED_DIR] {
                let base = format!("{}/{part}", item.id);
                let mut pending = vec![(base, String::new())];
                while let Some((relative, original)) = pending.pop() {
                    let path = trash_entry(self.journal, &relative)?;
                    let metadata = match std::fs::symlink_metadata(&path) {
                        Ok(m) => m,
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                        Err(e) => return Err(TrashError::Io(e.to_string())),
                    };
                    if metadata.file_type().is_symlink() {
                        if accept(&original) {
                            return Err(TrashError::Io(format!(
                                "refusing to rewrite linked trash file: {relative}"
                            )));
                        }
                        continue;
                    }
                    if metadata.is_dir() {
                        for entry in
                            std::fs::read_dir(&path).map_err(|e| TrashError::Io(e.to_string()))?
                        {
                            let entry = entry.map_err(|e| TrashError::Io(e.to_string()))?;
                            let name = entry
                                .file_name()
                                .into_string()
                                .map_err(|_| TrashError::Io("invalid trash filename".into()))?;
                            let original = if original.is_empty() {
                                name.clone()
                            } else {
                                format!("{original}/{name}")
                            };
                            pending.push((format!("{relative}/{name}"), original));
                        }
                    } else if metadata.is_file() && accept(&original) {
                        let bytes =
                            std::fs::read(&path).map_err(|e| TrashError::Io(e.to_string()))?;
                        if let Some(updated) = transform(&bytes).map_err(TrashError::Io)? {
                            atomic_replace(
                                &path,
                                &updated,
                                solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
                            )
                            .map_err(|e| TrashError::Io(e.to_string()))?;
                            sync_trash_parent(self.journal, &relative);
                            rewritten += 1;
                        }
                    }
                }
            }
        }
        Ok(rewritten)
    }
}

/// Where an item keeps its own copy of journal-relative `path`, for a kind that
/// needs to read or settle it before it moves back. Inside the trash.
pub fn held_file(journal: &Path, id: &str, path: &str) -> Result<PathBuf, TrashError> {
    if !valid_id(id) {
        return Err(TrashError::NotInTrash);
    }
    trash_entry(journal, &files_rel(id, path))
}

/// Where item `id` keeps what its recover set aside at journal-relative `path`,
/// for a kind to read. Nothing is there when nothing was in the way. `None` once
/// the item is being cleaned up: its files folder goes first, and what a stop
/// leaves of the rest no longer says what was there.
pub fn set_aside_file(journal: &Path, id: &str, path: &str) -> Result<Option<PathBuf>, TrashError> {
    if !valid_id(id) {
        return Err(TrashError::NotInTrash);
    }
    if !path_lexists(&trash_root(journal).join(id).join(FILES_DIR))? {
        return Ok(None);
    }
    trash_entry(journal, &displaced_rel(id, path)).map(Some)
}

/// Set aside a live journal path into item `id`, whose removal takes it. For a
/// kind whose recover replaces what is there, inside its own
/// [`Kind::references`], and then the recover records it erased. Or for one
/// whose erase takes more than its files, inside its own
/// [`Kind::prepare_erase`]. Nothing at `path` is a no-op, so a resumed call can
/// ask again; something at `path` that was already set aside once is an error.
pub fn set_aside(journal: &Path, item: &Item, path: &str) -> Result<(), TrashError> {
    let live = journal_entry(journal, path)?;
    if !path_lexists(&live)? {
        return Ok(());
    }
    let displaced = displaced_rel(&item.id, path);
    ensure_trash_parent(journal, &displaced)?;
    let aside = trash_entry(journal, &displaced)?;
    if path_lexists(&aside)? {
        return Err(TrashError::Io(format!(
            "item {} already set aside what was at {path}",
            item.id
        )));
    }
    // Recorded before it moves, so a stop between the two leaves no erase
    // unrecorded. One that is being erased always finishes, and is recorded then.
    if item.state != State::Erasing {
        record_pending(journal, item, Event::Erased);
    }
    move_entry(&live, &aside)?;
    sync_parent(journal, path);
    Ok(())
}

/// Keep `bytes` with item `id` under `name`, for the kind's own attach: what a
/// detach rewrote elsewhere, so attach can put it back. Written once: a
/// resumed detach never replaces what the first one kept. Goes with the item.
pub fn keep(journal: &Path, id: &str, name: &str, bytes: &[u8]) -> Result<(), TrashError> {
    let path = kept_path(journal, id, name)?;
    if path_lexists(&path)? {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| TrashError::Io(error.to_string()))?;
    }
    match write_bytes_exclusive(&path, bytes, AtomicWriteOptions::default()) {
        Ok(()) => Ok(()),
        Err(_) if path_lexists(&path).unwrap_or(false) => Ok(()),
        Err(error) => Err(TrashError::Io(error.to_string())),
    }
}

/// What [`keep`] kept with item `id` under `name`, if anything.
pub fn kept(journal: &Path, id: &str, name: &str) -> Result<Option<Vec<u8>>, TrashError> {
    let path = kept_path(journal, id, name)?;
    match std::fs::read(&path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(TrashError::Io(error.to_string())),
    }
}

/// Let `change` give anew what each item kept under `name`. One that can't be read can't be
/// put back either, so it is passed over. One that can't be written is told of once the
/// rest are done.
pub fn change_kept(
    journal: &Path,
    name: &str,
    mut change: impl FnMut(&[u8]) -> Option<Vec<u8>>,
) -> Result<(), TrashError> {
    if !trash_root(journal).exists() {
        return Ok(());
    }
    let _lock = lock(journal)?;
    let mut done = Ok(());
    for item in all_items(journal)? {
        // What is being erased never comes back, and its files go without the lock.
        if item.state == State::Erasing {
            continue;
        }
        let bytes = match kept(journal, &item.id, name) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(error) => {
                log::warn!("trash: what item {} kept can't be read: {error}", item.id);
                continue;
            }
        };
        if let Some(new) = change(&bytes) {
            let path = kept_path(journal, &item.id, name)?;
            if let Err(error) = atomic_replace(path, &new, AtomicWriteOptions::default()) {
                done = Err(TrashError::Io(error.to_string()));
            }
        }
    }
    done
}

fn kept_path(journal: &Path, id: &str, name: &str) -> Result<PathBuf, TrashError> {
    if !valid_id(id) || name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return Err(TrashError::NotInTrash);
    }
    trash_entry(journal, &format!("{id}/{KEPT_DIR}/{name}"))
}

/// The journal-relative paths of everything that could still come back out of
/// the trash: every item but one already being erased.
///
/// An item that can't be read is an error, not nothing: what it holds could
/// still come back.
pub fn held_paths(journal: &Path) -> Result<Vec<String>, TrashError> {
    let dir = trash_root(journal);
    let listing = match std::fs::read_dir(&dir) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(TrashError::Io(error.to_string())),
    };
    let mut paths = Vec::new();
    for entry in listing {
        let entry = entry.map_err(|error| TrashError::Io(error.to_string()))?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if name == SETS_DIR
            || !valid_id(&name)
            || !entry.file_type().is_ok_and(|kind| kind.is_dir())
        {
            continue;
        }
        if let Some(item) = read_item(journal, &name)?
            && item.state != State::Erasing
        {
            paths.extend(item.paths);
        }
    }
    paths.sort();
    Ok(paths)
}

/// Every item that still holds its files: whatever its state but erasing. One
/// read of the trash, for an answer about many paths. An unreadable record is
/// an error: without it, what it holds would look deleted.
pub fn holding(journal: &Path) -> Result<Vec<Item>, TrashError> {
    let mut items = every_item(journal)?;
    items.retain(|item| item.state != State::Erasing);
    Ok(items)
}

/// Every item that holds `path` (or a path above it), whatever its state but
/// erasing, other than `except`.
pub fn holders(journal: &Path, path: &str, except: &str) -> Result<Vec<String>, TrashError> {
    let mut found = Vec::new();
    for item in all_items(journal)? {
        if item.id == except || item.state == State::Erasing {
            continue;
        }
        if item
            .paths
            .iter()
            .any(|held| held == path || path.starts_with(&format!("{held}/")))
        {
            found.push(item.id);
        }
    }
    Ok(found)
}

/// All outstanding path claims, including unfinished moves and erasures.
/// Like holding(), this reads the records without acquiring the trash lock.
pub fn claimed_paths(
    journal: &Path,
    except: &str,
) -> Result<std::collections::BTreeSet<String>, TrashError> {
    Ok(every_item(journal)?
        .into_iter()
        .filter(|i| i.id != except)
        .flat_map(|i| i.paths)
        .collect())
}

/// The id of every item the trash holds, whatever its state.
pub fn ids(journal: &Path) -> Result<Vec<String>, TrashError> {
    Ok(all_items(journal)?
        .into_iter()
        .map(|item| item.id)
        .collect())
}

/// One item by id, whatever its state.
pub fn item(journal: &Path, id: &str) -> Result<Option<Item>, TrashError> {
    read_item(journal, id)
}

/// The days the owner set before the trash erases an item, or the default.
/// An unreadable or out-of-range setting reads as the default.
pub fn erase_after_days(journal: &Path) -> u32 {
    let Ok(read) = solstone_core_journal_config::read_journal_config(journal) else {
        // Settings that can't be read must never erase sooner than the owner
        // asked: wait the longest the setting allows.
        return MAX_ERASE_AFTER_DAYS;
    };
    Some(read)
        .and_then(|read| {
            read.config?
                .get(SETTINGS_SECTION)
                .and_then(|section| section.get(ERASE_AFTER_DAYS_KEY))
                .and_then(serde_json::Value::as_u64)
        })
        .and_then(|days| u32::try_from(days).ok())
        .filter(|days| (MIN_ERASE_AFTER_DAYS..=MAX_ERASE_AFTER_DAYS).contains(days))
        .unwrap_or(DEFAULT_ERASE_AFTER_DAYS)
}

/// Whether the owner set what the trash erases to also leave their backups.
/// Off when unset or unreadable: a backup half is never taken unasked.
pub fn erase_from_backups(journal: &Path) -> bool {
    erase_from_backups_checked(journal).unwrap_or(false)
}

/// [`erase_from_backups`], with settings that can't be read as an error, so
/// the timer never erases on a guess about the owner's choice.
pub fn erase_from_backups_checked(journal: &Path) -> Result<bool, TrashError> {
    let read = solstone_core_journal_config::read_journal_config(journal).map_err(|error| {
        TrashError::Io(format!("the journal's settings can't be read: {error}"))
    })?;
    Ok(read
        .config
        .and_then(|config| {
            config
                .get(SETTINGS_SECTION)
                .and_then(|section| section.get(ERASE_FROM_BACKUPS_KEY))
                .and_then(serde_json::Value::as_bool)
        })
        .unwrap_or(false))
}

/// What one [`sweep`] did.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Swept {
    /// Steps a stop had interrupted, now finished.
    pub resumed: usize,
    /// Items whose time ran out, now erased.
    pub erased: usize,
    /// Items still waiting.
    pub waiting: usize,
    /// Steps that failed and stay for the next sweep, in words for a log.
    pub failed: Vec<String>,
}

/// One thing of a set the owner chose together.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Chosen {
    pub unit: Unit,
    /// Its journal-relative paths, as its kind listed them when the owner
    /// chose it. A kind that can say what the thing is now
    /// ([`Kind::current_paths`]) is asked again when it moves.
    pub paths: Vec<String>,
    /// The owner's own name for it, as [`Item::label`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Where one thing of a set stands.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Entry {
    chosen: Chosen,
    /// The item it becomes, named before anything of it moves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    item: Option<String>,
    /// That item has existed. An item gone after this was erased or recovered
    /// by the owner, so nothing more is owed; only one that never arrived is
    /// still to move.
    #[serde(default)]
    arrived: bool,
    /// Nothing more is owed for it: it moved (and was erased if the owner
    /// asked), or it was refused for good.
    #[serde(default)]
    settled: bool,
    /// What of a stretch this thing is: its own bounds and kinds, which its
    /// item carries under the stretch's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    part: Option<Stretch>,
}

/// A set the owner chose together and confirmed once, kept until every thing
/// in it is settled, so a stop part-way through is finished by [`sweep`].
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Set {
    schema: u32,
    id: String,
    action: Action,
    #[serde(flatten)]
    surface: Surface,
    /// Erase each now, as well as moving it.
    erase: bool,
    /// And remove each from the backups too, as the owner chose.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    backups: bool,
    entries: Vec<Entry>,
    /// The operation every item of the set records under, so the history
    /// shows the set as the one act the owner confirmed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    operation: Option<String>,
    /// The stretch of time this set is, when it is one: each item it moves
    /// carries it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stretch: Option<Stretch>,
    /// When the owner confirmed it, for a stretch: every item of it is trashed
    /// at this moment, and so erased at one moment too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<String>,
    /// The stretch's erase date, fixed when the owner confirmed it: every item
    /// of it erases then, whenever the sweep moves it in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    erase_at: Option<String>,
}

/// Where sets wait, inside the trash.
const SETS_DIR: &str = "sets";

/// What became of one thing of a set.
#[derive(Debug)]
pub enum SetResult {
    /// In the trash; `erased` when the owner asked it erased now and it was.
    Moved { item: Box<Item>, erased: bool },
    /// Not moved, and why.
    Refused(TrashError),
}

/// Move a set of things to the trash under one owner act, each as its own
/// item, in the order given. One that is refused never stops the rest. The set
/// is written down first and kept until each thing is settled, so a stop
/// part-way through is finished by [`sweep`]: the owner confirmed the whole
/// set. Results come back in the order of `chosen`.
pub fn detach_set(
    journal: &Path,
    kinds: &[&dyn Kind],
    chosen: Vec<Chosen>,
    action: Action,
    surface: Surface,
    erase: bool,
) -> Result<Vec<SetResult>, TrashError> {
    detach_set_with(journal, kinds, chosen, action, surface, erase, false)
}

/// [`detach_set`], with the owner's choice, for an erase now, to also remove
/// each thing from their backups.
pub fn detach_set_with(
    journal: &Path,
    kinds: &[&dyn Kind],
    chosen: Vec<Chosen>,
    action: Action,
    surface: Surface,
    erase: bool,
    backups: bool,
) -> Result<Vec<SetResult>, TrashError> {
    let parts = chosen.into_iter().map(|chosen| (chosen, None)).collect();
    detach_set_as(
        journal,
        kinds,
        parts,
        action,
        surface,
        (erase, erase && backups),
        None,
    )
    .map(|(_, results)| results)
}

/// Move a stretch of time to the trash as one thing: [`detach_set`], each
/// thing given with its own part of the stretch (its bounds and kinds), which
/// its item carries under the stretch's id, the set's operation, filled in
/// here. Every item is trashed at the moment the owner confirmed and erases at
/// one date, fixed then. Returns `whole` with its id, and the results.
pub fn detach_stretch(
    journal: &Path,
    kinds: &[&dyn Kind],
    parts: Vec<(Chosen, Stretch)>,
    action: Action,
    surface: Surface,
    erase: bool,
    whole: Stretch,
) -> Result<(Stretch, Vec<SetResult>), TrashError> {
    detach_stretch_with(journal, kinds, parts, action, surface, erase, false, whole)
}

/// [`detach_stretch`], with the owner's choice, for an erase now, to also
/// remove it from their backups.
#[allow(clippy::too_many_arguments, reason = "the owner act's every part")]
pub fn detach_stretch_with(
    journal: &Path,
    kinds: &[&dyn Kind],
    parts: Vec<(Chosen, Stretch)>,
    action: Action,
    surface: Surface,
    erase: bool,
    backups: bool,
    whole: Stretch,
) -> Result<(Stretch, Vec<SetResult>), TrashError> {
    let parts = parts
        .into_iter()
        .map(|(chosen, part)| (chosen, Some(part)))
        .collect();
    let (stretch, results) = detach_set_as(
        journal,
        kinds,
        parts,
        action,
        surface,
        (erase, erase && backups),
        Some(whole),
    )?;
    let stretch = stretch.ok_or_else(|| TrashError::Io("the stretch wasn't written".into()))?;
    Ok((stretch, results))
}

fn detach_set_as(
    journal: &Path,
    kinds: &[&dyn Kind],
    parts: Vec<(Chosen, Option<Stretch>)>,
    action: Action,
    surface: Surface,
    (erase, backups): (bool, bool),
    stretch: Option<Stretch>,
) -> Result<(Option<Stretch>, Vec<SetResult>), TrashError> {
    let at = Timestamp::now();
    let id = item_id(at);
    let operation = OperationId::durable(at, &id).to_string();
    let stretch = stretch.map(|mut stretch| {
        stretch.id = operation.clone();
        stretch
    });
    let fixed = stretch.is_some();
    let mut set = Set {
        schema: SCHEMA,
        operation: Some(operation),
        at: fixed.then(|| utc_z(at, Precision::Millis)),
        erase_at: fixed.then(|| {
            utc_z(
                at + SignedDuration::from_hours(24 * i64::from(erase_after_days(journal))),
                Precision::Millis,
            )
        }),
        stretch: stretch.clone(),
        id,
        action,
        surface,
        erase,
        backups,
        entries: parts
            .into_iter()
            .map(|(chosen, part)| Entry {
                chosen,
                item: None,
                arrived: false,
                settled: false,
                part,
            })
            .collect(),
    };
    // Held from before the set exists until its run ends, so a sweep never
    // takes a set a request is still running for one a stop left.
    ensure_sets(journal)?;
    let running = set_lock(journal, &set.id, LockOptions::default())?;
    publish_set(journal, &set, true)?;
    let results = run_set(journal, kinds, &mut set, false);
    drop(running);
    remove_set_lock(journal, &set.id);
    Ok((
        stretch,
        results.into_iter().map(|(_, result)| result).collect(),
    ))
}

/// Work through what of a set is still owed. `resuming` is a sweep finishing
/// a set a stop interrupted: a thing held for now is left for the next sweep,
/// where a live request reports it refused at once. Returns each entry's
/// result, by index, for the entries this run acted on.
fn run_set(
    journal: &Path,
    kinds: &[&dyn Kind],
    set: &mut Set,
    resuming: bool,
) -> Vec<(usize, SetResult)> {
    let mut results = Vec::new();
    for index in 0..set.entries.len() {
        let Some(entry) = set.entries.get(index).cloned() else {
            continue;
        };
        if entry.settled {
            continue;
        }
        // Its item's id is written down before anything of it moves, so a
        // stop part-way knows which item it became.
        let mut entry = entry;
        if entry.item.is_none() {
            entry.item = Some(item_id(Timestamp::now()));
            if let Some(slot) = set.entries.get_mut(index) {
                *slot = entry.clone();
            }
            if let Err(error) = publish_set(journal, set, false) {
                log::warn!("trash set {}: its progress wasn't written: {error}", set.id);
            }
        }
        let result = settle(journal, kinds, set, entry, resuming);
        let (entry, result) = result;
        if let Some(slot) = set.entries.get_mut(index) {
            *slot = entry;
        }
        if let Err(error) = publish_set(journal, set, false) {
            log::warn!("trash set {}: its progress wasn't written: {error}", set.id);
        }
        if let Some(result) = result {
            results.push((index, result));
        }
    }
    if set.entries.iter().all(|entry| entry.settled) {
        remove_set(journal, &set.id);
    }
    results
}

/// Move one thing of a set, then erase it if the owner asked. Returns the entry
/// as it now stands and, when this run acted on it, the result.
fn settle(
    journal: &Path,
    kinds: &[&dyn Kind],
    set: &Set,
    mut entry: Entry,
    resuming: bool,
) -> (Entry, Option<SetResult>) {
    let Some(id) = entry.item.clone() else {
        entry.settled = true;
        return (entry, Some(SetResult::Refused(TrashError::NotInTrash)));
    };
    let existing = match read_item(journal, &id) {
        Ok(existing) => existing,
        // An item that can't be read can't be settled by trying again.
        Err(error) => {
            log::warn!("trash set {}: item {id}: {error}", set.id);
            entry.settled = true;
            return (entry, Some(SetResult::Refused(error)));
        }
    };
    let item = match existing {
        Some(item) => {
            entry.arrived = true;
            item
        }
        // It arrived and has gone: the owner recovered or erased it. Moving
        // it again would undo what they just did.
        None if entry.arrived => {
            entry.settled = true;
            return (entry, None);
        }
        // Not moved yet. A stop before this leaves it to do; a thing gone
        // since is refused as missing, so every entry answers.
        None => {
            let kind = match kind_for(kinds, &entry.chosen.unit) {
                Ok(kind) => kind,
                Err(error) => {
                    entry.settled = true;
                    return (entry, Some(SetResult::Refused(error)));
                }
            };
            let paths = kind
                .current_paths(journal, &entry.chosen.unit, &entry.chosen.paths)
                .unwrap_or_else(|| entry.chosen.paths.clone());
            match detach_as(
                journal,
                kind,
                id.clone(),
                entry.chosen.unit.clone(),
                set.action,
                set.surface,
                paths,
                entry.chosen.label.clone(),
                Placed {
                    operation: set.operation.clone(),
                    stretch: entry.part.clone().map(|mut part| {
                        part.id = set.operation.clone().unwrap_or_default();
                        part
                    }),
                    at: parse_utc(set.at.as_deref()),
                    erase_at: parse_utc(set.erase_at.as_deref()),
                },
            ) {
                Ok(_) | Err(TrashError::Unfinished(_)) => {}
                Err(error @ (TrashError::Held(_) | TrashError::InFlight)) if resuming => {
                    // Held for now: the next sweep tries again.
                    return (entry, Some(SetResult::Refused(error)));
                }
                Err(error) => {
                    entry.settled = true;
                    return (entry, Some(SetResult::Refused(error)));
                }
            }
            match read_item(journal, &id) {
                Ok(Some(item)) => {
                    entry.arrived = true;
                    item
                }
                // A detach that found nothing to move keeps no item.
                Ok(None) => {
                    entry.settled = true;
                    let what = describe(&entry.chosen.unit).to_owned();
                    return (entry, Some(SetResult::Refused(TrashError::Missing(what))));
                }
                Err(error) => {
                    entry.settled = true;
                    return (entry, Some(SetResult::Refused(error)));
                }
            }
        }
    };
    if !set.erase {
        entry.settled = item.state != State::Detaching;
        return (
            entry,
            Some(SetResult::Moved {
                item: Box::new(item),
                erased: false,
            }),
        );
    }
    match item.state {
        State::Trashed | State::Erasing => {
            match erase_as_choosing(
                journal,
                kinds,
                &id,
                set.action,
                set.surface,
                set.operation.clone(),
                set.backups,
            ) {
                Ok(()) => {
                    entry.settled = true;
                    (
                        entry,
                        Some(SetResult::Moved {
                            item: Box::new(item),
                            erased: true,
                        }),
                    )
                }
                Err(error) => {
                    log::warn!("trash item {id}: erase now was refused: {error}");
                    (
                        entry,
                        Some(SetResult::Moved {
                            item: Box::new(item),
                            erased: false,
                        }),
                    )
                }
            }
        }
        // Still moving in, or being recovered: a sweep settles it later.
        State::Detaching | State::Attaching => (
            entry,
            Some(SetResult::Moved {
                item: Box::new(item),
                erased: false,
            }),
        ),
    }
}

fn parse_utc(at: Option<&str>) -> Option<Timestamp> {
    at.and_then(|at| parse_rfc3339(at).ok())
        .map(|at| at.timestamp())
}

fn set_rel(id: &str) -> String {
    format!("{SETS_DIR}/{id}.json")
}

fn set_lock(journal: &Path, id: &str, options: LockOptions) -> Result<FileLock, TrashError> {
    hold_lock(trash_entry(journal, &set_rel(id))?, options)
        .map_err(|_| TrashError::Held("that set is being moved now".to_owned()))
}

fn ensure_sets(journal: &Path) -> Result<(), TrashError> {
    ensure_trash(journal)?;
    solstone_core_journal_io::paths::create_directory_with_mode(
        &trash_root(journal).join(SETS_DIR),
        0o700,
    )?;
    Ok(())
}

fn publish_set(journal: &Path, set: &Set, new: bool) -> Result<(), TrashError> {
    ensure_sets(journal)?;
    let bytes =
        serde_json::to_vec_pretty(set).map_err(|error| TrashError::Io(error.to_string()))?;
    let path = trash_entry(journal, &set_rel(&set.id))?;
    let options = AtomicWriteOptions { mode: Some(0o600) };
    if new {
        write_bytes_exclusive(&path, &bytes, options)
    } else {
        atomic_replace(path, &bytes, options)
    }
    .map_err(|error| TrashError::Io(error.to_string()))
}

fn remove_set(journal: &Path, id: &str) {
    let removed =
        trash_entry(journal, &set_rel(id)).and_then(|path| match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(TrashError::Io(error.to_string())),
        });
    if let Err(error) = removed {
        log::warn!("trash set {id}: its record was left: {error}");
    }
}

/// A set's run lock leaves a sidecar file; once the set is gone and its lock
/// let go, the sidecar goes too.
fn remove_set_lock(journal: &Path, id: &str) {
    if trash_entry(journal, &set_rel(id)).is_ok_and(|path| path.exists()) {
        return;
    }
    if let Ok(path) = trash_entry(journal, &format!("{}.lock", set_rel(id))) {
        let _ = std::fs::remove_file(path);
    }
}

/// Sets still owed something, oldest first.
fn waiting_sets(journal: &Path) -> Vec<Set> {
    let Ok(listing) = std::fs::read_dir(trash_root(journal).join(SETS_DIR)) else {
        return Vec::new();
    };
    let mut sets: Vec<Set> = listing
        .flatten()
        .filter_map(|entry| {
            let name = entry
                .file_name()
                .to_str()?
                .strip_suffix(".json")?
                .to_owned();
            if !valid_id(&name) {
                return None;
            }
            let bytes = std::fs::read(trash_entry(journal, &set_rel(&name)).ok()?).ok()?;
            serde_json::from_slice::<Set>(&bytes)
                .inspect_err(|error| log::warn!("trash set {name} can't be read: {error}"))
                .ok()
        })
        .collect();
    sets.sort_by(|left, right| left.id.cmp(&right.id));
    sets
}

/// Finish what of each waiting set is owed, skipping a set a live request is
/// running now.
fn sweep_sets(journal: &Path, kinds: &[&dyn Kind], swept: &mut Swept) {
    for set in waiting_sets(journal) {
        let id = set.id.clone();
        sweep_set(journal, kinds, set, swept);
        remove_set_lock(journal, &id);
    }
}

/// Finish one waiting set, unless a live request holds it.
fn sweep_set(journal: &Path, kinds: &[&dyn Kind], mut set: Set, swept: &mut Swept) {
    {
        let Ok(_running) = set_lock(
            journal,
            &set.id,
            LockOptions {
                timeout: std::time::Duration::ZERO,
                ..LockOptions::default()
            },
        ) else {
            return;
        };
        // Read again under the lock: the request may have just finished it.
        let Some(current) = waiting_sets(journal)
            .into_iter()
            .find(|waiting| waiting.id == set.id)
        else {
            return;
        };
        set = current;
        for (_, result) in run_set(journal, kinds, &mut set, true) {
            match result {
                SetResult::Moved { .. } => swept.resumed += 1,
                // Gone already, or settled: nothing to say.
                SetResult::Refused(TrashError::Missing(_)) => {}
                SetResult::Refused(error) => swept.failed.push(format!("set {}: {error}", set.id)),
            }
        }
    }
}

/// Finish every step a stop interrupted, then erase what is due by `now`.
/// Runs at start and on the maintenance schedule.
pub fn sweep(journal: &Path, kinds: &[&dyn Kind], now: Timestamp) -> Swept {
    let mut swept = Swept::default();
    // What the timer erases follows the owner's setting for backups. Settings
    // that can't be read leave what's due in the trash until they can: the
    // owner's choice is never guessed. Interrupted steps still finish.
    let backups = match erase_from_backups_checked(journal) {
        Ok(backups) => Some(backups),
        Err(error) => {
            swept.failed.push(error.to_string());
            None
        }
    };
    // An act over a stretch is whole before any of it is finished or found due.
    // What can't be marked yet is said when its own step is tried below.
    let mut read = all_items(journal);
    if read
        .as_ref()
        .is_ok_and(|items| items.iter().any(Item::still_marking))
    {
        match lock(journal) {
            Ok(_lock) => finish_marking(journal),
            Err(error) => swept.failed.push(error.to_string()),
        }
        read = all_items(journal);
    }
    // What is coming back first, in the order a recover brings it; then the
    // soonest due, so an item erased with one it needed is met after.
    let items = match read {
        Ok(mut items) => {
            items.sort_by_cached_key(|item| {
                let back = item.state == State::Attaching;
                (
                    !back,
                    back.then(|| return_order(kinds, item)),
                    item.erase_at.clone(),
                    item.id.clone(),
                )
            });
            items
        }
        Err(error) => {
            swept.failed.push(error.to_string());
            return swept;
        }
    };
    // When each stretch is due: when the last of its items is.
    let mut stretch_due: std::collections::BTreeMap<String, Timestamp> =
        std::collections::BTreeMap::new();
    for item in &items {
        if let (Some(stretch), Some(at)) = (&item.stretch, item.erase_at()) {
            let due = stretch_due.entry(stretch.id.clone()).or_insert(at);
            if at > *due {
                *due = at;
            }
        }
    }
    let timer = if backups.is_some()
        && items
            .iter()
            .filter(|i| {
                i.state == State::Trashed
                    && i.stretch.is_none()
                    && i.erase_at().is_some_and(|at| at <= now)
            })
            .nth(63)
            .is_some()
    {
        TimerIndex::start(journal).ok()
    } else {
        None
    };
    let mut stretch_erased = std::collections::BTreeSet::new();
    for item in items {
        let result = match item.state {
            State::Detaching => resume_detach(journal, kinds, &item.id).map(|()| {
                swept.resumed += 1;
            }),
            State::Attaching => attach(
                journal,
                kinds,
                &item.id,
                Action::Recover,
                Surface::Policy {
                    policy: solstone_core_removals::Policy::Trash,
                },
            )
            .map(|_| {
                swept.resumed += 1;
            }),
            State::Erasing => {
                let pending = item.pending.clone();
                let (action, surface) = pending
                    .map(|pending| (pending.action, pending.surface))
                    .unwrap_or((Action::Erase, timer_surface()));
                erase(journal, kinds, &item.id, action, surface).map(|()| {
                    swept.resumed += 1;
                })
            }
            State::Trashed if item.stretch.is_some() => {
                let id = item
                    .stretch
                    .as_ref()
                    .map(|stretch| stretch.id.clone())
                    .unwrap_or_default();
                // A stretch is due when the last of it is, and the timer erases
                // it whole, as the owner would.
                match stretch_due.get(&id) {
                    Some(at) if *at <= now && backups.is_none() => {
                        swept.waiting += 1;
                        Ok(())
                    }
                    Some(at) if *at <= now => {
                        if stretch_erased.insert(id.clone()) {
                            erase_stretch_with(
                                journal,
                                kinds,
                                &id,
                                Action::Erase,
                                timer_surface(),
                                &OperationId::fresh(now),
                                backups.unwrap_or(false),
                            )
                            .map(|erased| {
                                swept.erased += erased.len();
                            })
                        } else {
                            Ok(())
                        }
                    }
                    _ => {
                        swept.waiting += 1;
                        Ok(())
                    }
                }
            }
            State::Trashed => match item.erase_at() {
                Some(at) if at <= now && backups.is_none() => {
                    swept.waiting += 1;
                    Ok(())
                }
                Some(at) if at <= now => match &timer {
                    Some(index) => index.erase(
                        journal,
                        kinds,
                        &item.id,
                        &EraseAct {
                            action: Action::Erase,
                            surface: timer_surface(),
                            operation: None,
                            backups: backups.unwrap_or(false),
                        },
                    ),
                    None => erase_with(
                        journal,
                        kinds,
                        &item.id,
                        Action::Erase,
                        timer_surface(),
                        None,
                        backups.unwrap_or(false),
                    ),
                }
                .map(|()| {
                    swept.erased += 1;
                }),
                Some(_) => {
                    swept.waiting += 1;
                    Ok(())
                }
                None => {
                    swept.waiting += 1;
                    Err(TrashError::Io(format!(
                        "item {} has an unreadable erase date",
                        item.id
                    )))
                }
            },
        };
        match result {
            // Erased already, with an item it needed.
            Ok(()) | Err(TrashError::NotInTrash) => {}
            Err(error) => swept.failed.push(format!("{}: {error}", item.id)),
        }
    }
    // After the items, so a set's thing whose move a stop interrupted is in
    // the trash now and can be erased if the owner asked.
    sweep_sets(journal, kinds, &mut swept);
    linked::tidy_run_locks(journal);
    maybe_settle_erasure(journal);
    swept
}

/// The surface of the trash's own timer.
pub(crate) fn timer_surface() -> Surface {
    Surface::Policy {
        policy: solstone_core_removals::Policy::Trash,
    }
}

fn resume_detach(journal: &Path, kinds: &[&dyn Kind], id: &str) -> Result<(), TrashError> {
    let item = read_item(journal, id)?.ok_or(TrashError::NotInTrash)?;
    let kind = kind_for(kinds, &item.unit)?;
    if item.linked {
        return linked::resume(journal, kind, id);
    }
    let hold = kind.hold(journal, &item).map_err(TrashError::Held)?;
    hold.check().map_err(TrashError::Held)?;
    let _lock = lock(journal)?;
    let Some(mut item) = read_item(journal, id)? else {
        return Ok(());
    };
    if item.state != State::Detaching {
        return Ok(());
    }
    kind.check_claims(journal, &item, false)
        .map_err(TrashError::Held)?;
    finish_detach(journal, kind, &mut item, hold.as_ref())
}

/// Move whatever of `item` is still in place into the trash, then tell the
/// kind, record, and mark it trashed. Safe to run again.
fn finish_detach(
    journal: &Path,
    kind: &dyn Kind,
    item: &mut Item,
    hold: &dyn Hold,
) -> Result<(), TrashError> {
    let files = move_out(journal, kind, item, hold)?;
    if files.is_empty() && !any_moved(journal, item) {
        // Nothing of it was ever moved: there is nothing to keep or record.
        abandon(journal, item);
        return Ok(());
    }
    kind.references(journal, item, Change::Detached, &files)
        .map_err(TrashError::Io)?;
    settle_detach(journal, item)
}

fn move_out(
    journal: &Path,
    kind: &dyn Kind,
    item: &Item,
    hold: &dyn Hold,
) -> Result<Vec<String>, TrashError> {
    let mut files = Vec::new();
    for path in &item.paths {
        let trashed = files_rel(&item.id, path);
        let held = trash_entry(journal, &trashed)?;
        if !path_lexists(&held)? {
            let live = journal_entry(journal, path)?;
            if !kind.present(journal, path) {
                // Not in the trash and not in place (or only a marker is
                // there): nothing of it is left to move.
                continue;
            }
            hold.moving(path).map_err(TrashError::Held)?;
            if let Err(reason) = kind.check_move(journal, item) {
                if item.paths.len() == 1 {
                    abandon(journal, item);
                }
                return Err(TrashError::Held(reason));
            }
            ensure_trash_parent(journal, &trashed)?;
            move_entry(&live, &held)?;
            sync_parent(journal, path);
            sync_trash_parent(journal, &trashed);
        }
        files.extend(tree_files(&held, path));
    }
    Ok(files)
}

fn settle_detach(journal: &Path, item: &mut Item) -> Result<(), TrashError> {
    let at = item.trashed_at().unwrap_or_else(Timestamp::now);
    removal(
        journal,
        item,
        item.operation.as_deref(),
        at,
        item.action,
        item.surface,
    )
    .record_event(Event::Trashed, item.unit.clone());
    item.state = State::Trashed;
    item.settled_at = Some(utc_z(Timestamp::now(), Precision::Millis));
    publish(journal, item)
}

/// Put every path of `item` back, overwriting what is in the way, then tell
/// the kind, record, and remove the item. Safe to run again.
fn finish_attach(
    journal: &Path,
    kind: &dyn Kind,
    item: &Item,
    hold: &dyn Hold,
) -> Result<(), TrashError> {
    let files = move_back(journal, kind, item, hold)?;
    kind.references(journal, item, Change::Attached, &files)
        .map_err(TrashError::Io)?;
    settle_attach(journal, item)
}

fn move_back(
    journal: &Path,
    kind: &dyn Kind,
    item: &Item,
    hold: &dyn Hold,
) -> Result<Vec<String>, TrashError> {
    let mut overwrote = false;
    let mut files = Vec::new();
    for path in &item.paths {
        let trashed = files_rel(&item.id, path);
        let held = trash_entry(journal, &trashed)?;
        if path_lexists(&held)? {
            hold.moving(path).map_err(TrashError::Held)?;
            if let Err(reason) = kind.check_move(journal, item) {
                // No partial move or displacement to finish. Keep the
                // original item, including its expiry, available in trash.
                if item.paths.len() == 1
                    && !path_lexists(&trash_entry(journal, &displaced_rel(&item.id, path))?)?
                {
                    let mut waiting = item.clone();
                    waiting.state = State::Trashed;
                    waiting.pending = None;
                    publish(journal, &waiting)?;
                }
                return Err(TrashError::Held(reason));
            }
            // Asked under the path's own hold, so its home can't go between
            // the answer and the move.
            if !kind.returns(journal, item, path) {
                // No home for it now: it goes with the item, and the recover
                // says so.
                if !overwrote {
                    record_pending(journal, item, Event::Erased);
                    overwrote = true;
                }
                continue;
            }
            ensure_journal_parent(journal, path)?;
            let live = journal_entry(journal, path)?;
            if path_lexists(&live)? {
                // Something is where it was: the tombstone it left, or the
                // same thing arriving again. Recovery overwrites: set it
                // aside inside the item, where the item's removal takes it,
                // and the record says so when it was more than a marker.
                let displaced = displaced_rel(&item.id, path);
                ensure_trash_parent(journal, &displaced)?;
                let aside = trash_entry(journal, &displaced)?;
                if path_lexists(&aside)? {
                    return Err(TrashError::Io(format!(
                        "item {} already set aside what was at {path}",
                        item.id
                    )));
                }
                let overwrote = kind.present(journal, path);
                move_entry(&live, &aside)?;
                if overwrote {
                    record_pending(journal, item, Event::Erased);
                }
            }
            move_entry(&held, &live)?;
            sync_parent(journal, path);
        }
        files.extend(tree_files(&journal_entry(journal, path)?, path));
    }
    hold.finish_moving();
    Ok(files)
}

fn settle_attach(journal: &Path, item: &Item) -> Result<(), TrashError> {
    record_pending(journal, item, Event::Recovered);
    remove_item_dir(journal, item)
}

/// Record `event` for an item under the owner act it is attaching or erasing for.
fn record_pending(journal: &Path, item: &Item, event: Event) {
    if let Some(pending) = &item.pending {
        let at = parse_rfc3339(&pending.at)
            .map(|at| at.timestamp())
            .unwrap_or_else(|_| Timestamp::now());
        removal(
            journal,
            item,
            pending.operation.as_deref(),
            at,
            pending.action,
            pending.surface,
        )
        .record_event(event, item.unit.clone());
    }
}

/// The removal an item's step records through: under the owner act's
/// operation when it spans several items, each entry then named by its item;
/// otherwise under the item's own, which already names it.
fn removal(
    journal: &Path,
    item: &Item,
    shared: Option<&str>,
    at: Timestamp,
    action: Action,
    surface: Surface,
) -> Removal {
    let span = item
        .stretch
        .as_ref()
        .map(|stretch| solstone_core_removals::Span {
            from: stretch.from.clone(),
            to: stretch.to.clone(),
        });
    match shared {
        Some(operation) => {
            Removal::with_id(journal, OperationId::recorded(operation), action, surface)
                .for_item(&item.id)
        }
        None => Removal::with_id(journal, OperationId::durable(at, &item.id), action, surface),
    }
    .in_stretch(span)
}

/// Unlink the item's files, record, and remove the item. Safe to run again.
fn finish_erase(journal: &Path, kinds: &[&dyn Kind], item: &Item) -> Result<(), TrashError> {
    prepare_unlink(journal, kinds, item)?;
    unlink_erased(journal, item)
}

fn prepare_unlink(journal: &Path, kinds: &[&dyn Kind], item: &Item) -> Result<(), TrashError> {
    // Its kind lets go of what it leaves outside its files first. No kind
    // given: it stays erasing, and the sweep, which has every kind, finishes.
    let kind = kind_for(kinds, &item.unit)?;
    kind.prepare_erase(journal, item).map_err(TrashError::Io)?;
    if let Err(error) = kind.erasing(journal, item) {
        log::warn!(
            "trash item {}: erased, but what it left wasn't: {error}",
            item.id
        );
    }
    Ok(())
}

fn unlink_erased(journal: &Path, item: &Item) -> Result<(), TrashError> {
    let pending = item.pending.clone().unwrap_or(Pending {
        action: Action::Erase,
        surface: timer_surface(),
        at: utc_z(Timestamp::now(), Precision::Millis),
        operation: None,
        backups: false,
        rest: Vec::new(),
    });
    let at = parse_rfc3339(&pending.at)
        .map(|at| at.timestamp())
        .unwrap_or_else(|_| Timestamp::now());
    // The saved list's first half, before anything is unlinked: what it was,
    // where, and when, for the backup to remove it from every backup.
    if pending.backups && backup_erase::backups_on_checked(journal)? {
        backup_erase::write(journal, item)?;
    }
    // Permanent-erasure epoch was already advanced under the Trash lock before
    // State::Erasing was published; verify it is still readable and nonzero
    // before unlinking any files so a damaged or missing epoch file fails closed.
    if erasure_epoch::read_erasure_epoch(journal)?.epoch == 0 {
        erasure_epoch::begin_erasure(journal)?;
    }
    // What the kind set aside is erased with it, so it goes before the history
    // says so.
    let held = trash_root(journal).join(&item.id);
    let (files, displaced) = (held.join(FILES_DIR), held.join(DISPLACED_DIR));
    removal(
        journal,
        item,
        pending.operation.as_deref(),
        at,
        pending.action,
        pending.surface,
    )
    .commit_event(Event::Erased, item.unit.clone(), |io| {
        io.remove_contained_tree(&displaced)?;
        io.remove_contained_tree(&files)
    })
    .map_err(|error| TrashError::Io(error.to_string()))?;
    remove_item_dir(journal, item)
}

/// Remove an item's own folder once its files are gone or back: its record,
/// and anything attach set aside.
fn remove_item_dir(journal: &Path, item: &Item) -> Result<(), TrashError> {
    // The item record goes last, so a stop before it leaves a step that a
    // sweep finishes. The files go first: `set_aside_file` tells by them.
    let dir = trash_root(journal).join(&item.id);
    for part in [FILES_DIR, DISPLACED_DIR] {
        #[expect(
            clippy::disallowed_methods,
            reason = "system internal: the trash removing its own item folder after the item's files were erased or put back; what attach set aside was in the recovered item's place, which recovery overwrites by the owner's act"
        )]
        solstone_core_journal_io::removal::remove_contained_tree(journal, &dir.join(part))?;
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: the trash removing its own item folder, now holding only its record"
    )]
    solstone_core_journal_io::removal::remove_contained_tree(journal, &dir)?;
    sync_trash_root(journal);
    Ok(())
}

fn kind_for<'k>(kinds: &[&'k dyn Kind], unit: &Unit) -> Result<&'k dyn Kind, TrashError> {
    kinds
        .iter()
        .copied()
        .find(|kind| kind.handles(unit))
        .ok_or(TrashError::UnknownKind)
}

fn describe(unit: &Unit) -> &'static str {
    match unit {
        Unit::Memory { .. } => "memory",
        Unit::Segment { .. } => "recording",
        Unit::Import { .. } => "import",
        Unit::Workout { .. } => "workout",
        Unit::Originals { .. } => "original",
        Unit::QuarantinedIngest { .. } => "file",
        Unit::Bundle { .. } => "bundle",
        _ => "thing",
    }
}

fn item_id(at: Timestamp) -> String {
    let mut bytes = [0_u8; 4];
    if getrandom::fill(&mut bytes).is_err() {
        bytes = std::process::id().to_be_bytes();
    }
    format!(
        "{}-{:02x}{:02x}{:02x}{:02x}",
        at.strftime("%Y%m%dT%H%M%S%3fZ"),
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3]
    )
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

/// Where the trash is. Paths inside it are resolved against it as their own
/// root: the journal's resolver refuses the trash for everyone else.
fn trash_root(journal: &Path) -> PathBuf {
    journal.join(TRASH_DIR)
}

/// `rel` is relative to the trash folder.
fn files_rel(id: &str, path: &str) -> String {
    format!("{id}/{FILES_DIR}/{path}")
}

fn displaced_rel(id: &str, path: &str) -> String {
    format!("{id}/{DISPLACED_DIR}/{path}")
}

/// An entry inside the trash, its parent resolved and contained, its leaf not
/// followed.
fn trash_entry(journal: &Path, rel: &str) -> Result<PathBuf, TrashError> {
    entry_below(&trash_root(journal), rel)
}

/// An entry in the journal, its parent resolved and contained, its leaf not
/// followed.
fn journal_entry(journal: &Path, rel: &str) -> Result<PathBuf, TrashError> {
    entry_below(journal, rel)
}

fn entry_below(root: &Path, rel: &str) -> Result<PathBuf, TrashError> {
    match rel.rsplit_once('/') {
        Some((parent, leaf)) => Ok(contained_path(root, parent)?.join(leaf)),
        None => Ok(root
            .canonicalize()
            .map_err(|error| TrashError::Io(error.to_string()))?
            .join(rel)),
    }
}

fn ensure_trash(journal: &Path) -> Result<(), TrashError> {
    solstone_core_journal_io::paths::create_directory_with_mode(&trash_root(journal), 0o700)?;
    Ok(())
}

fn lock(journal: &Path) -> Result<FileLock, TrashError> {
    ensure_trash(journal)?;
    hold_lock(trash_root(journal).join(LOCK_STEM), LockOptions::default()).map_err(|error| {
        match error {
            solstone_core_journal_io::LockError::Timeout(_) => TrashError::Held(BUSY.to_owned()),
            solstone_core_journal_io::LockError::Io { .. } => {
                TrashError::Held(LOCK_FAILED.to_owned())
            }
        }
    })
}

fn ensure_parent_below(root: &Path, rel: &str) -> Result<(), TrashError> {
    if let Some((parent, _)) = rel.rsplit_once('/') {
        // Resolve the deepest existing ancestor, then create below it.
        let lexical = root.join(parent);
        solstone_core_journal_io::paths::ensure_directory(&lexical)?;
        contained_path(root, parent)?;
    }
    Ok(())
}

fn ensure_trash_parent(journal: &Path, rel: &str) -> Result<(), TrashError> {
    ensure_parent_below(&trash_root(journal), rel)
}

fn ensure_journal_parent(journal: &Path, rel: &str) -> Result<(), TrashError> {
    ensure_parent_below(journal, rel)
}

fn sync_parent(journal: &Path, rel: &str) {
    if let Some((parent, _)) = rel.rsplit_once('/')
        && let Err(error) = sync_dir(journal, parent)
    {
        log::warn!("trash: {parent} was not flushed: {error}");
    }
}

/// Flush the trash folder's own entries. Windows has no directory flush.
fn sync_trash_root(journal: &Path) {
    #[cfg(not(windows))]
    if let Err(error) = std::fs::File::open(trash_root(journal)).and_then(|dir| dir.sync_all()) {
        log::warn!("trash: the trash folder was not flushed: {error}");
    }
    #[cfg(windows)]
    let _ = journal;
}

fn sync_trash_parent(journal: &Path, rel: &str) {
    sync_parent(&trash_root(journal), rel);
}

/// Rename one entry to another place in the journal's volume, never over
/// something.
///
/// Windows refuses to rename a directory while a reader holds a file below
/// it, so a short read is waited out, for up to ten seconds; a move is never
/// replaced by an erase.
fn move_entry(from: &Path, to: &Path) -> Result<(), TrashError> {
    let mut retries: u16 = if cfg!(windows) { 400 } else { 0 };
    loop {
        if path_lexists(to)? {
            return Err(TrashError::Io(format!("{} is already taken", to.display())));
        }
        // Both ends were resolved and contained just before.
        let renamed = std::fs::rename(from, to);
        match renamed {
            Ok(()) => return Ok(()),
            Err(error) if retries > 0 && matches!(error.raw_os_error(), Some(5 | 32)) => {
                retries = retries.saturating_sub(1);
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            Err(error) => {
                return Err(TrashError::Io(format!("{}: {error}", from.display())));
            }
        }
    }
}

fn read_item(journal: &Path, id: &str) -> Result<Option<Item>, TrashError> {
    if !valid_id(id) {
        return Ok(None);
    }
    let path = trash_entry(journal, &format!("{id}/{ITEM_FILE}"))?;
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| TrashError::Io(format!("item {id}: {error}"))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(TrashError::Io(error.to_string())),
    }
}

fn all_items(journal: &Path) -> Result<Vec<Item>, TrashError> {
    items_read(journal, |_, error| {
        log::warn!("trash: {error}");
        Ok(())
    })
}

/// Every item whatever its state, for a reader whose answer must not miss one:
/// an unreadable record is an error.
pub fn every_item(journal: &Path) -> Result<Vec<Item>, TrashError> {
    items_read(journal, |_, error| Err(error))
}

/// How many items have a record that can't be read. Nothing lists them, brings
/// them back or erases them.
pub fn unread_items(journal: &Path) -> Result<usize, TrashError> {
    let mut unread = 0;
    items_read(journal, |_, _| {
        unread += 1;
        Ok(())
    })?;
    Ok(unread)
}

/// Every item whose record can be read, and `unread` for each one that can't.
fn items_read(
    journal: &Path,
    mut unread: impl FnMut(&str, TrashError) -> Result<(), TrashError>,
) -> Result<Vec<Item>, TrashError> {
    let dir = trash_root(journal);
    let listing = match std::fs::read_dir(&dir) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(TrashError::Io(error.to_string())),
    };
    let mut items = Vec::new();
    for entry in listing {
        let entry = entry.map_err(|error| TrashError::Io(error.to_string()))?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !valid_id(&name) || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        match read_item(journal, &name) {
            Ok(Some(item)) => items.push(item),
            // A folder with no record is a detach that stopped before its
            // record was published: nothing has moved into it.
            Ok(None) => {}
            Err(error) => unread(&name, error)?,
        }
    }
    Ok(items)
}

fn item_file(journal: &Path, item: &Item) -> Result<PathBuf, TrashError> {
    trash_entry(journal, &format!("{}/{ITEM_FILE}", item.id))
}

fn publish_new(journal: &Path, item: &Item) -> Result<(), TrashError> {
    // Any new dependence invalidates a running timer's negative answers.
    // Both publication and the timer's final check hold the Trash lock.
    if (item.linked || !item.needs.is_empty())
        && let Err(error) = std::fs::remove_file(trash_root(journal).join(TIMER_WATCH))
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(TrashError::Io(error.to_string()));
    }
    let bytes =
        serde_json::to_vec_pretty(item).map_err(|error| TrashError::Io(error.to_string()))?;
    write_bytes_exclusive(
        &item_file(journal, item)?,
        &bytes,
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|error| TrashError::Io(error.to_string()))
}

fn publish(journal: &Path, item: &Item) -> Result<(), TrashError> {
    let bytes =
        serde_json::to_vec_pretty(item).map_err(|error| TrashError::Io(error.to_string()))?;
    atomic_replace(
        item_file(journal, item)?,
        &bytes,
        AtomicWriteOptions { mode: Some(0o600) },
    )
    .map_err(|error| TrashError::Io(error.to_string()))
}

/// Every file below `path`, named as it reads below `named`.
fn tree_files(path: &Path, named: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![(path.to_path_buf(), named.to_owned())];
    while let Some((path, name)) = stack.pop() {
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            if let Ok(listing) = std::fs::read_dir(&path) {
                for entry in listing.flatten() {
                    if let Some(child) = entry.file_name().to_str() {
                        stack.push((entry.path(), format!("{name}/{child}")));
                    }
                }
            }
        } else {
            found.push(name);
        }
    }
    found.sort();
    found
}

fn tree_bytes(path: &Path) -> u64 {
    let mut total = 0_u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(path) = stack.pop() {
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            if let Ok(listing) = std::fs::read_dir(&path) {
                stack.extend(listing.flatten().map(|entry| entry.path()));
            }
        } else {
            total = total.saturating_add(metadata.len());
        }
    }
    total
}

impl fmt::Display for State {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Detaching => "detaching",
            Self::Trashed => "trashed",
            Self::Attaching => "attaching",
            Self::Erasing => "erasing",
        })
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test code"
)]
mod tests {
    use super::*;
    use solstone_core_removals::Page;
    use std::cell::RefCell;
    use std::fs;

    struct Free<'a>(&'a std::cell::Cell<u32>);
    impl Hold for Free<'_> {
        fn check(&self) -> Result<(), String> {
            // Counts down to a refusal when a test arms it.
            match self.0.get() {
                0 => Ok(()),
                1 => Err("held".into()),
                n => {
                    self.0.set(n - 1);
                    Ok(())
                }
            }
        }
    }

    #[derive(Default)]
    struct Fake {
        conflict: bool,
        refuse_erase: Option<String>,
        fail_prepare: Option<String>,
        seen: RefCell<Vec<(Change, Vec<String>)>>,
        fail_references: std::cell::Cell<bool>,
        refuse_check_at: std::cell::Cell<u32>,
        companion: bool,
        homeless: Vec<String>,
        aside: Vec<String>,
    }

    impl Kind for Fake {
        fn prepare_erase(&self, _: &Path, item: &Item) -> Result<(), String> {
            if self.fail_prepare.as_ref() == Some(&item.id) {
                return Err("not saved".into());
            }
            Ok(())
        }
        fn check_claims(&self, journal: &Path, item: &Item, erase: bool) -> Result<(), String> {
            if erase && self.refuse_erase.as_ref() == Some(&item.id) {
                return Err("held".into());
            }
            if self.conflict && !erase && item.state == State::Detaching {
                assert!(read_item(journal, &item.id).unwrap().is_none());
                return Err("another item holds the path".into());
            }
            if self.conflict && erase && !item.needs.is_empty() {
                return Err("another item holds the dependent path".into());
            }
            Ok(())
        }
        fn handles(&self, unit: &Unit) -> bool {
            matches!(unit, Unit::Segment { .. })
        }
        fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
            Ok(Box::new(Free(&self.refuse_check_at)))
        }
        fn present(&self, journal: &Path, path: &str) -> bool {
            let place = journal.join(path);
            place.is_file() || (place.is_dir() && !place.join("tombstone.json").exists())
        }
        fn returns(&self, _: &Path, _: &Item, path: &str) -> bool {
            !self.homeless.iter().any(|gone| gone == path)
        }
        fn companions(&self, _: &Path, _: &Item) -> Result<Vec<String>, String> {
            Ok(if self.companion {
                vec!["config/private-note.json".into()]
            } else {
                Vec::new()
            })
        }
        fn references(
            &self,
            journal: &Path,
            item: &Item,
            change: Change,
            files: &[String],
        ) -> Result<(), String> {
            if self.fail_references.get() {
                return Err("synthetic failure".into());
            }
            if change == Change::Attached {
                for path in &self.aside {
                    set_aside(journal, item, path).map_err(|error| error.to_string())?;
                }
            }
            if change == Change::Detached {
                let place = journal.join(SEGMENT);
                fs::create_dir_all(&place).unwrap();
                let _ = fs::write(place.join("tombstone.json"), b"{}");
            }
            self.seen.borrow_mut().push((change, files.to_vec()));
            Ok(())
        }
    }

    const SEGMENT: &str = "chronicle/20261108/phone/070000_300";

    #[test]
    fn domain_scrub_clears_files_and_displaced_payloads_and_preserves_item_records() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = detach(
            &root,
            &kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec![SEGMENT.into()],
        )
        .unwrap();
        for part in [FILES_DIR, DISPLACED_DIR] {
            let dir = trash_root(&root)
                .join(&item.id)
                .join(part)
                .join("entities/person");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("derived.bin"), b"private").unwrap();
            fs::write(dir.join("keep.txt"), b"keep").unwrap();
        }
        let scrub = hold_payload_scrub(&root).unwrap();
        assert_eq!(
            scrub
                .remove_files(|p| p == "entities/person/derived.bin")
                .unwrap(),
            2
        );
        drop(scrub);
        assert!(
            trash_entry(&root, &format!("{}/item.json", item.id))
                .unwrap()
                .is_file()
        );
        for part in [FILES_DIR, DISPLACED_DIR] {
            let dir = trash_root(&root)
                .join(&item.id)
                .join(part)
                .join("entities/person");
            assert!(!dir.join("derived.bin").exists());
            assert!(dir.join("keep.txt").is_file());
        }
    }

    #[test]
    fn domain_scrub_rewrites_matching_payload_files_and_leaves_others_untouched() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = detach(
            &root,
            &kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec![SEGMENT.into()],
        )
        .unwrap();
        let obs_rel = "chronicle/20261108/photos/141200_0/photo_observation.json";
        for part in [FILES_DIR, DISPLACED_DIR] {
            let path = trash_root(&root).join(&item.id).join(part).join(obs_rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(
                &path,
                br#"{"faces":[{"entity_id":"p1"}],"faces_checked":true,"keep":"ok"}"#,
            )
            .unwrap();
        }
        let scrub = hold_payload_scrub(&root).unwrap();
        let rewritten = scrub
            .rewrite_files(
                |p| p == obs_rel,
                |bytes| {
                    let mut val: serde_json::Value = serde_json::from_slice(bytes).unwrap();
                    val["faces"] = serde_json::json!([]);
                    val["faces_checked"] = serde_json::json!(false);
                    Ok(Some(serde_json::to_vec(&val).unwrap()))
                },
            )
            .unwrap();
        assert_eq!(rewritten, 2);
        drop(scrub);
        for part in [FILES_DIR, DISPLACED_DIR] {
            let path = trash_root(&root).join(&item.id).join(part).join(obs_rel);
            let val: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            assert_eq!(val["faces"], serde_json::json!([]));
            assert_eq!(val["faces_checked"], serde_json::json!(false));
            assert_eq!(val["keep"], serde_json::json!("ok"));
        }
    }

    #[test]
    fn companion_paths_survive_an_interrupted_detach_and_recovery() {
        let (_dir, root) = journal();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/private-note.json"), b"private text").unwrap();
        let kind = Fake {
            companion: true,
            ..Fake::default()
        };
        kind.fail_references.set(true);
        assert!(matches!(
            detach(
                &root,
                &kind,
                unit(),
                Action::SegmentDelete,
                web(),
                vec![SEGMENT.into()]
            ),
            Err(TrashError::Unfinished(_))
        ));
        let item = all_items(&root).unwrap().remove(0);
        assert_eq!(item.state, State::Detaching);
        assert!(item.paths.contains(&"config/private-note.json".into()));
        assert!(!root.join("config/private-note.json").exists());
        kind.fail_references.set(false);
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 1);
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert_eq!(
            fs::read(root.join("config/private-note.json")).unwrap(),
            b"private text"
        );
    }

    fn journal() -> (tempfile_dir::Dir, PathBuf) {
        let dir = tempfile_dir::Dir::new();
        let root = dir.path().to_path_buf();
        fs::create_dir_all(root.join(SEGMENT)).unwrap();
        fs::write(root.join(SEGMENT).join("audio.flac"), b"sound").unwrap();
        fs::write(root.join(SEGMENT).join("transcript.jsonl"), b"{}\n").unwrap();
        (dir, root)
    }

    fn unit() -> Unit {
        Unit::Segment {
            day: "20261108".into(),
            stream: "phone".into(),
            segment: "070000_300".into(),
        }
    }

    fn web() -> Surface {
        Surface::Web {
            page: Page::Transcripts,
        }
    }

    fn events(root: &Path) -> Vec<(Event, Action)> {
        let mut found: Vec<_> = solstone_core_removals::history(root, 100)
            .unwrap()
            .entries
            .into_iter()
            .map(|entry| (entry.event, entry.action))
            .collect();
        found.sort_by_key(|(event, _)| format!("{event:?}"));
        found
    }

    fn trash(root: &Path, kind: &Fake) -> Item {
        detach(
            root,
            kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec![SEGMENT.into()],
        )
        .unwrap()
    }

    #[test]
    fn trashing_moves_the_recording_whole_and_records_it() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        assert!(!root.join(SEGMENT).join("audio.flac").exists());
        let held = root
            .join(TRASH_DIR)
            .join(&item.id)
            .join("files")
            .join(SEGMENT);
        assert!(
            root.join(TRASH_DIR)
                .join(&item.id)
                .join("item.json")
                .is_file()
        );
        assert_eq!(fs::read(held.join("audio.flac")).unwrap(), b"sound");
        assert_eq!(item.state, State::Trashed);
        assert_eq!(item.bytes, 8);
        assert_eq!(list(&root).unwrap().len(), 1);
        let seen = kind.seen.borrow();
        assert_eq!(seen[0].0, Change::Detached);
        assert_eq!(
            seen[0].1,
            vec![
                format!("{SEGMENT}/audio.flac"),
                format!("{SEGMENT}/transcript.jsonl")
            ]
        );
        assert_eq!(events(&root), vec![(Event::Trashed, Action::SegmentDelete)]);
    }

    #[test]
    fn timer_erases_a_large_selection_but_respects_a_protected_claim() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut original = trash(&root, &kind);
        for i in 0..64 {
            let mut entry = original.clone();
            entry.id = format!("waiting-{i}");
            entry.paths = vec![format!("independent-{i}")];
            let held = trash_root(&root).join(&entry.id).join(FILES_DIR);
            fs::create_dir_all(&held).unwrap();
            fs::write(held.join(&entry.paths[0]), "saved").unwrap();
            publish_new(&root, &entry).unwrap();
        }
        original.needs = vec!["protected".into()];
        publish(&root, &original).unwrap();
        let protected = Fake {
            conflict: true,
            ..Fake::default()
        };
        let swept = sweep(
            &root,
            &[&protected],
            original.erase_at().unwrap() + SignedDuration::from_secs(1),
        );
        assert_eq!(swept.erased, 64, "{swept:?}");
        assert_eq!(swept.failed.len(), 1);
        assert_eq!(list(&root).unwrap(), [original]);
        assert!(!read_erasure_epoch(&root).unwrap().erasing);
    }

    #[test]
    fn selected_segments_keep_individual_claims_epoch_and_replay() {
        let (_dir, root) = journal();
        let original = trash(&root, &Fake::default());
        let mut ids = vec![original.id.clone()];
        for id in ["claimed", "unsaved", "last"] {
            let mut entry = original.clone();
            entry.id = id.into();
            ids.push(entry.id.clone());
            entry.paths = vec![format!("other-{id}")];
            let held = trash_root(&root).join(&entry.id).join(FILES_DIR);
            fs::create_dir_all(&held).unwrap();
            fs::write(held.join(&entry.paths[0]), "saved").unwrap();
            publish_new(&root, &entry).unwrap();
        }
        let kind = Fake {
            refuse_erase: Some("claimed".into()),
            fail_prepare: Some("unsaved".into()),
            ..Default::default()
        };
        let op = OperationId::fresh(Timestamp::now());
        let batch = EraseBatch::new(&root, 64, Action::EmptyTrash, web(), &op, true);
        let result = batch
            .try_segments(
                &[&kind],
                &ids,
                |_| true,
                || {
                    assert!(read_erasure_epoch(&root).unwrap().erasing);
                    for id in &ids {
                        let item = read_item(&root, id).unwrap().unwrap();
                        if id == "claimed" {
                            assert_eq!(item.state, State::Trashed);
                            continue;
                        }
                        assert_eq!(item.state, State::Erasing);
                        let pending = item.pending.unwrap();
                        assert!(pending.backups);
                        assert_eq!(pending.operation.as_deref(), Some(op.as_str()));
                        assert_eq!(pending.action, Action::EmptyTrash);
                        assert!(trash_root(&root).join(id).join(FILES_DIR).exists());
                    }
                },
            )
            .unwrap();
        assert!(
            matches!(
                result.as_slice(),
                [
                    Ok(()),
                    Err(TrashError::Held(_)),
                    Err(TrashError::Io(_)),
                    Ok(())
                ]
            ),
            "{result:?}"
        );
        drop(batch);
        assert!(read_erasure_epoch(&root).unwrap().erasing);
        assert_eq!(
            read_item(&root, "unsaved").unwrap().unwrap().state,
            State::Erasing
        );
        let swept = sweep(&root, &[&Fake::default()], Timestamp::now());
        assert!(swept.failed.is_empty(), "{swept:?}");
        assert!(!read_erasure_epoch(&root).unwrap().erasing);
        assert!(read_item(&root, "unsaved").unwrap().is_none());
        assert_eq!(list(&root).unwrap()[0].id, "claimed");
    }

    #[test]
    fn timer_checks_independence_again_when_a_new_need_appears() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let original = trash(&root, &kind);
        let index = TimerIndex::start(&root).unwrap();
        assert!(index.independent(&root, &original));
        let mut dependent = original.clone();
        dependent.id = item_id(Timestamp::now());
        dependent.needs = original.paths.clone();
        dependent.paths = vec!["another".into()];
        fs::create_dir_all(trash_root(&root).join(&dependent.id)).unwrap();
        publish_new(&root, &dependent).unwrap();
        assert!(!index.independent(&root, &original));
        let rebuilt = TimerIndex::start(&root).unwrap();
        assert!(!rebuilt.independent(&root, &original));
    }

    #[test]
    fn a_missing_recording_is_refused_and_leaves_nothing() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let error = detach(
            &root,
            &kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec!["chronicle/20261108/phone/080000_300".into()],
        )
        .unwrap_err();
        assert!(matches!(error, TrashError::Missing(_)));
        assert!(list(&root).unwrap().is_empty());
        assert!(events(&root).is_empty());
    }

    #[test]
    fn recovering_puts_it_back_exactly_and_records_it() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert_eq!(
            fs::read(root.join(SEGMENT).join("audio.flac")).unwrap(),
            b"sound"
        );
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        assert!(list(&root).unwrap().is_empty());
        assert_eq!(kind.seen.borrow()[1].0, Change::Attached);
        assert_eq!(
            events(&root),
            vec![
                (Event::Recovered, Action::Recover),
                (Event::Trashed, Action::SegmentDelete)
            ]
        );
    }

    #[test]
    fn recovering_overwrites_what_arrived_in_its_place() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        // The same recording arrives again: its tombstone gives way to it.
        fs::remove_file(root.join(SEGMENT).join("tombstone.json")).unwrap();
        fs::write(root.join(SEGMENT).join("audio.flac"), b"again").unwrap();
        fs::write(root.join(SEGMENT).join("extra.json"), b"{}").unwrap();
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert_eq!(
            fs::read(root.join(SEGMENT).join("audio.flac")).unwrap(),
            b"sound"
        );
        assert!(!root.join(SEGMENT).join("extra.json").exists());
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        // The copy it replaced is recorded as erased by the recover.
        assert!(events(&root).contains(&(Event::Erased, Action::Recover)));
    }

    #[test]
    fn a_kind_putting_its_things_back_sets_aside_what_it_replaces() {
        let (_dir, root) = journal();
        let kept = "facets/work/notes.md";
        let kind = Fake {
            aside: vec![kept.into(), "facets/work/absent.md".into()],
            ..Fake::default()
        };
        let item = trash(&root, &kind);
        fs::create_dir_all(root.join("facets/work")).unwrap();
        fs::write(root.join(kept), b"what the merge kept").unwrap();
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert!(!root.join(kept).exists());
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        assert!(events(&root).contains(&(Event::Erased, Action::Recover)));
    }

    #[test]
    fn a_path_with_no_home_goes_with_the_item_instead_of_coming_back() {
        let (_dir, root) = journal();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/private-note.json"), b"private text").unwrap();
        let mut kind = Fake {
            companion: true,
            ..Fake::default()
        };
        let item = trash(&root, &kind);
        kind.homeless = vec!["config/private-note.json".into()];
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert!(root.join(SEGMENT).join("audio.flac").exists());
        assert!(!root.join("config/private-note.json").exists());
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        // Nothing leaves without the record saying so.
        assert!(events(&root).contains(&(Event::Erased, Action::Recover)));
    }

    #[test]
    fn what_a_kind_keeps_is_written_once_and_goes_with_the_item() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        keep(&root, &item.id, "before.json", b"first").unwrap();
        keep(&root, &item.id, "before.json", b"second").unwrap();
        assert_eq!(
            kept(&root, &item.id, "before.json").unwrap().unwrap(),
            b"first"
        );
        assert!(kept(&root, &item.id, "other.json").unwrap().is_none());
        assert!(keep(&root, &item.id, "../escape", b"x").is_err());
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
    }

    #[test]
    fn a_stopped_step_is_listed_only_while_nothing_is_moving() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        kind.fail_references.set(true);
        let Err(TrashError::Unfinished(id)) = detach(
            &root,
            &kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec![SEGMENT.into()],
        ) else {
            panic!("the detach should stop after the move");
        };
        assert_eq!(unfinished(&root).unwrap(), 1);
        let listed = stopped(&root).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, id);
        assert_eq!(listed[0].state, State::Detaching);
        // A step moving now holds the lock: nothing is shown as stopped.
        let _moving = lock(&root).unwrap();
        assert!(stopped(&root).unwrap().is_empty());
        assert_eq!(unfinished(&root).unwrap(), 1);
    }

    #[test]
    fn recovering_over_its_own_tombstone_records_no_erase() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert!(
            !events(&root)
                .iter()
                .any(|(event, _)| *event == Event::Erased)
        );
    }

    /// A refusal before anything moved leaves the recording in place and no
    /// item for a sweep to finish later.
    #[test]
    fn trash_claim_refusal_precedes_publication_and_leaves_the_first_recoverable() {
        let (_dir, root) = journal();
        let mut kind = Fake::default();
        let first = trash(&root, &kind);
        fs::remove_file(root.join(SEGMENT).join("tombstone.json")).unwrap();
        fs::write(root.join(SEGMENT).join("audio.flac"), b"replacement").unwrap();
        kind.conflict = true;
        assert!(matches!(
            detach(
                &root,
                &kind,
                unit(),
                Action::SegmentDelete,
                web(),
                vec![SEGMENT.into()]
            ),
            Err(TrashError::Held(_))
        ));
        assert_eq!(all_items(&root).unwrap().len(), 1);
        attach(&root, &[&kind], &first.id, Action::Recover, web()).unwrap();
    }

    #[test]
    fn trash_claim_rechecked_before_resumed_erase_marks_dependent() {
        let (_dir, root) = journal();
        let mut kind = Fake::default();
        let mut first = trash(&root, &kind);
        let path = "config/related";
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join(path), b"dependent").unwrap();
        let mut child = detach(
            &root,
            &kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec![path.into()],
        )
        .unwrap();
        child.needs = vec![SEGMENT.into()];
        publish(&root, &child).unwrap();
        first.state = State::Erasing;
        first.pending = Some(Pending {
            action: Action::EmptyTrash,
            surface: web(),
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: None,
            backups: false,
            rest: Vec::new(),
        });
        publish(&root, &first).unwrap();
        kind.conflict = true;
        assert!(matches!(
            erase(&root, &[&kind], &first.id, Action::Erase, web()),
            Err(TrashError::Held(_))
        ));
        assert_eq!(
            read_item(&root, &child.id).unwrap().unwrap().state,
            State::Trashed
        );
    }

    #[test]
    fn a_detach_refused_before_the_move_leaves_nothing_behind() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        kind.refuse_check_at.set(2);
        let error = detach(
            &root,
            &kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec![SEGMENT.into()],
        )
        .unwrap_err();
        assert!(matches!(error, TrashError::Held(_)), "{error:?}");
        assert!(root.join(SEGMENT).join("audio.flac").is_file());
        assert_eq!(unfinished(&root).unwrap(), 0);
        assert!(events(&root).is_empty());
        kind.refuse_check_at.set(0);
        sweep(&root, &[&kind], Timestamp::now());
        assert!(
            root.join(SEGMENT).join("audio.flac").is_file(),
            "no later sweep moves it"
        );
    }

    /// A failure after the move says so, never "nothing was deleted", and the
    /// sweep finishes the step once its references can be healed.
    #[test]
    fn a_detach_that_fails_after_the_move_is_finished_by_the_sweep() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        kind.fail_references.set(true);
        let error = detach(
            &root,
            &kind,
            unit(),
            Action::SegmentDelete,
            web(),
            vec![SEGMENT.into()],
        )
        .unwrap_err();
        let TrashError::Unfinished(id) = error else {
            panic!("expected unfinished, got {error:?}");
        };
        assert!(!root.join(SEGMENT).join("audio.flac").exists());
        assert!(list(&root).unwrap().is_empty());
        assert_eq!(unfinished(&root).unwrap(), 1);
        assert!(
            events(&root).is_empty(),
            "nothing recorded before it is settled"
        );
        kind.fail_references.set(false);
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 1, "{swept:?}");
        assert_eq!(list(&root).unwrap()[0].id, id);
        assert!(root.join(SEGMENT).join("tombstone.json").is_file());
        assert_eq!(events(&root), vec![(Event::Trashed, Action::SegmentDelete)]);
    }

    /// Only the marker a removal left is where it was: there is nothing to
    /// trash, from any surface.
    #[test]
    fn a_removed_recording_is_not_trashed_again() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        trash(&root, &kind);
        let again = detach(
            &root,
            &kind,
            unit(),
            Action::RetentionTool,
            Surface::Cli,
            vec![SEGMENT.into()],
        );
        assert!(matches!(again, Err(TrashError::Missing(_))));
        assert_eq!(list(&root).unwrap().len(), 1);
        assert_eq!(events(&root).len(), 1);
    }

    /// An item that never moved anything, whose place another removal has
    /// since emptied to its tombstone, is dropped by the sweep, not filled
    /// with that tombstone.
    #[test]
    fn a_stale_detach_never_takes_another_removals_tombstone() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let other = trash(&root, &kind);
        let stale = Item {
            schema: SCHEMA,
            id: item_id(Timestamp::now() + SignedDuration::from_secs(1)),
            state: State::Detaching,
            unit: unit(),
            action: Action::SegmentDelete,
            surface: web(),
            trashed_at: utc_z(Timestamp::now(), Precision::Millis),
            settled_at: None,
            erase_at: utc_z(Timestamp::now(), Precision::Millis),
            paths: vec![SEGMENT.into()],
            bytes: 8,
            pending: None,
            label: None,
            refs: Vec::new(),
            needs: Vec::new(),
            operation: None,
            linked: false,
            stretch: None,
        };
        fs::create_dir(root.join(TRASH_DIR).join(&stale.id)).unwrap();
        publish_new(&root, &stale).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(root.join(SEGMENT).join("tombstone.json").is_file());
        assert!(!root.join(TRASH_DIR).join(&stale.id).exists());
        assert_eq!(list(&root).unwrap().len(), 1);
        assert_eq!(list(&root).unwrap()[0].id, other.id);
        assert_eq!(events(&root).len(), 1);
    }

    #[test]
    fn unreadable_settings_never_erase_sooner_than_asked() {
        let (_dir, root) = journal();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/journal.json"), b"{not json").unwrap();
        assert_eq!(erase_after_days(&root), MAX_ERASE_AFTER_DAYS);
    }

    #[test]
    fn erasing_unlinks_and_records_it() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        assert!(!root.join(SEGMENT).join("audio.flac").exists());
        assert!(matches!(
            attach(&root, &[&kind], &item.id, Action::Recover, web()),
            Err(TrashError::NotInTrash)
        ));
        assert_eq!(
            events(&root),
            vec![
                (Event::Erased, Action::Erase),
                (Event::Trashed, Action::SegmentDelete)
            ]
        );
    }

    #[test]
    fn the_timer_erases_only_what_has_waited_long_enough() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        let trashed = item.trashed_at().unwrap();
        assert_eq!(
            item.erase_at().unwrap(),
            trashed + SignedDuration::from_hours(24 * 7)
        );
        let early = sweep(
            &root,
            &[&kind],
            trashed + SignedDuration::from_hours(24 * 6),
        );
        assert_eq!((early.erased, early.waiting), (0, 1));
        let due = sweep(
            &root,
            &[&kind],
            trashed + SignedDuration::from_hours(24 * 7),
        );
        assert_eq!((due.erased, due.waiting), (1, 0));
        assert!(list(&root).unwrap().is_empty());
        let history = solstone_core_removals::history(&root, 10).unwrap();
        let erased = history
            .entries
            .iter()
            .find(|entry| entry.event == Event::Erased)
            .unwrap();
        assert_eq!(
            erased.surface,
            Surface::Policy {
                policy: solstone_core_removals::Policy::Trash
            }
        );
    }

    /// A stop after the move but before the item was marked trashed: the
    /// recording is wholly in the trash, and a sweep finishes the step.
    #[test]
    fn a_detach_stopped_after_the_move_is_finished_by_a_sweep() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut item = trash(&root, &kind);
        item.state = State::Detaching;
        publish(&root, &item).unwrap();
        assert!(list(&root).unwrap().is_empty());
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 1);
        assert_eq!(list(&root).unwrap().len(), 1);
        assert!(!root.join(SEGMENT).join("audio.flac").exists());
        // Recorded once, whatever the number of runs.
        assert_eq!(events(&root).len(), 1);
    }

    fn chosen() -> Chosen {
        Chosen {
            unit: unit(),
            paths: vec![SEGMENT.into()],
            label: Some("the owner's name".into()),
        }
    }

    fn set_of(erase: bool) -> Set {
        Set {
            schema: SCHEMA,
            id: item_id(Timestamp::now()),
            action: Action::SegmentDelete,
            surface: web(),
            erase,
            backups: false,
            entries: vec![Entry {
                chosen: chosen(),
                item: None,
                arrived: false,
                settled: false,
                part: None,
            }],
            operation: None,
            stretch: None,
            at: None,
            erase_at: None,
        }
    }

    /// A set stopped after it was written down and before anything moved: the
    /// sweep moves what the owner confirmed, then forgets the set.
    #[test]
    fn a_set_stopped_before_anything_moved_is_finished_by_a_sweep() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        publish_set(&root, &set_of(false), true).unwrap();
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 1);
        let items = list(&root).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label.as_deref(), Some("the owner's name"));
        assert!(waiting_sets(&root).is_empty());
        // A second sweep has nothing left of it to do.
        assert_eq!(sweep(&root, &[&kind], Timestamp::now()).resumed, 0);
    }

    /// A set stopped after its thing moved but before the set said so: the
    /// sweep finds it gone, moves nothing twice, and forgets the set.
    #[test]
    fn a_set_stopped_after_its_thing_moved_moves_nothing_twice() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        publish_set(&root, &set_of(false), true).unwrap();
        trash(&root, &kind);
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 0);
        assert!(swept.failed.is_empty());
        assert_eq!(list(&root).unwrap().len(), 1);
        assert!(waiting_sets(&root).is_empty());
    }

    /// The owner asked the set erased; a stop came after the move and before
    /// the erase. The sweep erases it.
    #[test]
    fn a_set_asked_erased_is_erased_after_a_stop() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        let mut set = set_of(true);
        set.entries[0].item = Some(item.id.clone());
        publish_set(&root, &set, true).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(list(&root).unwrap().is_empty());
        assert!(waiting_sets(&root).is_empty());
        assert!(
            events(&root)
                .iter()
                .any(|(event, _)| *event == Event::Erased)
        );
    }

    /// The stop came mid-move: the item is on its way in, and the set knows
    /// which it is. The sweep finishes the move and then the erase.
    #[test]
    fn a_set_asked_erased_is_erased_after_a_stop_mid_move() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut item = trash(&root, &kind);
        item.state = State::Detaching;
        publish(&root, &item).unwrap();
        let mut set = set_of(true);
        set.entries[0].item = Some(item.id.clone());
        publish_set(&root, &set, true).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(list(&root).unwrap().is_empty());
        assert!(all_items(&root).unwrap().is_empty());
        assert!(waiting_sets(&root).is_empty());
    }

    /// The stop came after the set named the item and before it existed.
    #[test]
    fn a_set_asked_erased_is_erased_when_stopped_before_its_item_exists() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut set = set_of(true);
        set.entries[0].item = Some(item_id(Timestamp::now()));
        publish_set(&root, &set, true).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(all_items(&root).unwrap().is_empty());
        assert!(!root.join(SEGMENT).join("audio.flac").exists());
        assert!(waiting_sets(&root).is_empty());
    }

    /// The owner recovered it while the set still owed its erase: a sweep
    /// leaves it alone.
    #[test]
    fn a_set_never_moves_again_what_the_owner_took_back() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        let mut set = set_of(true);
        set.entries[0].item = Some(item.id.clone());
        set.entries[0].arrived = true;
        publish_set(&root, &set, true).unwrap();
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(root.join(SEGMENT).join("audio.flac").exists());
        assert!(all_items(&root).unwrap().is_empty());
        assert!(waiting_sets(&root).is_empty());
    }

    /// A recover a stop interrupted is finished first, and the set leaves it.
    #[test]
    fn a_set_leaves_alone_a_recover_a_stop_interrupted() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut item = trash(&root, &kind);
        item.state = State::Attaching;
        item.pending = Some(Pending {
            action: Action::Recover,
            surface: web(),
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: None,
            backups: false,
            rest: Vec::new(),
        });
        publish(&root, &item).unwrap();
        let mut set = set_of(true);
        set.entries[0].item = Some(item.id.clone());
        set.entries[0].arrived = true;
        publish_set(&root, &set, true).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(root.join(SEGMENT).join("audio.flac").exists());
        assert!(waiting_sets(&root).is_empty());
    }

    /// The stop came after the item's folder and before its record.
    #[test]
    fn a_set_moves_a_thing_whose_item_folder_has_no_record_yet() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let id = item_id(Timestamp::now());
        fs::create_dir_all(root.join(TRASH_DIR).join(&id)).unwrap();
        let mut set = set_of(false);
        set.entries[0].item = Some(id.clone());
        publish_set(&root, &set, true).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(item(&root, &id).unwrap().unwrap().state, State::Trashed);
        assert!(!root.join(SEGMENT).join("audio.flac").exists());
        assert!(waiting_sets(&root).is_empty());
    }

    /// Every thing of a set answers, a thing already gone included, in order.
    #[test]
    fn a_set_answers_once_for_each_thing_it_was_given() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let gone = Chosen {
            unit: unit(),
            paths: vec!["chronicle/20261108/phone/080000_300".into()],
            label: None,
        };
        let results = detach_set(
            &root,
            &[&kind],
            vec![gone, chosen()],
            Action::SegmentDelete,
            web(),
            false,
        )
        .unwrap();
        assert_eq!(results.len(), 2);
        assert!(matches!(
            results[0],
            SetResult::Refused(TrashError::Missing(_))
        ));
        assert!(matches!(results[1], SetResult::Moved { .. }));
    }

    /// A thing held on resume stays owed, and the next sweep moves it.
    #[test]
    fn a_set_thing_held_on_resume_is_moved_by_a_later_sweep() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        publish_set(&root, &set_of(false), true).unwrap();
        kind.refuse_check_at.set(1);
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 0);
        assert_eq!(waiting_sets(&root).len(), 1);
        kind.refuse_check_at.set(0);
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(list(&root).unwrap().len(), 1);
        assert!(waiting_sets(&root).is_empty());
    }

    /// A sweep leaves alone a set a live request is running.
    #[test]
    fn a_sweep_skips_a_set_a_request_is_running() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let set = set_of(false);
        publish_set(&root, &set, true).unwrap();
        let running = set_lock(&root, &set.id, LockOptions::default()).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(list(&root).unwrap().is_empty());
        drop(running);
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(list(&root).unwrap().len(), 1);
        // Nothing of the set is left behind, its lock's sidecar included.
        let sets = std::fs::read_dir(root.join(TRASH_DIR).join(SETS_DIR))
            .unwrap()
            .count();
        assert_eq!(sets, 0);
    }

    /// A set the owner asked erased is erased, each thing as its own item.
    #[test]
    fn a_set_asked_erased_leaves_nothing_in_the_trash() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let results = detach_set(
            &root,
            &[&kind],
            vec![chosen()],
            Action::SegmentDelete,
            web(),
            true,
        )
        .unwrap();
        assert!(matches!(results[0], SetResult::Moved { erased: true, .. }));
        assert!(list(&root).unwrap().is_empty());
        assert!(waiting_sets(&root).is_empty());
    }

    /// A kind whose unit says nothing of which thing it is, as an entity's.
    #[derive(Default)]
    struct Plain(std::cell::Cell<u32>);

    impl Kind for Plain {
        fn handles(&self, unit: &Unit) -> bool {
            matches!(unit, Unit::Entity)
        }
        fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
            Ok(Box::new(Free(&self.0)))
        }
        fn present(&self, journal: &Path, path: &str) -> bool {
            journal.join(path).exists()
        }
        fn references(&self, _: &Path, _: &Item, _: Change, _: &[String]) -> Result<(), String> {
            Ok(())
        }
    }

    const PEOPLE: [&str; 2] = ["entities/alice", "entities/bob"];

    fn people(root: &Path) -> Vec<Chosen> {
        PEOPLE
            .iter()
            .map(|path| {
                fs::create_dir_all(root.join(path)).unwrap();
                fs::write(root.join(path).join("entity.json"), b"{}").unwrap();
                Chosen {
                    unit: Unit::Entity,
                    paths: vec![(*path).into()],
                    label: None,
                }
            })
            .collect()
    }

    fn entries(root: &Path) -> Vec<solstone_core_removals::Entry> {
        solstone_core_removals::history(root, 100).unwrap().entries
    }

    fn one_operation(entries: &[solstone_core_removals::Entry]) -> String {
        let operations: std::collections::BTreeSet<&str> = entries
            .iter()
            .map(|entry| entry.operation.as_str())
            .collect();
        assert_eq!(operations.len(), 1, "{operations:?}");
        operations.into_iter().next().unwrap().to_owned()
    }

    /// Two things whose units read the same, moved as one set: two entries,
    /// under the set's one operation.
    #[test]
    fn a_set_records_each_thing_under_its_one_operation() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let results = detach_set(
            &root,
            &[&kind],
            people(&root),
            Action::EntityDelete,
            web(),
            false,
        )
        .unwrap();
        assert!(
            results
                .iter()
                .all(|result| matches!(result, SetResult::Moved { .. }))
        );
        let found = entries(&root);
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|entry| entry.event == Event::Trashed));
        let operation = one_operation(&found);
        for item in list(&root).unwrap() {
            assert_eq!(item.operation.as_deref(), Some(operation.as_str()));
        }
    }

    /// A set asked erased now records its erases under the same operation.
    #[test]
    fn a_set_erased_now_records_its_erases_under_its_operation() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        detach_set(
            &root,
            &[&kind],
            people(&root),
            Action::EntityDelete,
            web(),
            true,
        )
        .unwrap();
        let found = entries(&root);
        assert_eq!(found.len(), 4);
        assert_eq!(
            found
                .iter()
                .filter(|entry| entry.event == Event::Erased)
                .count(),
            2
        );
        one_operation(&found);
    }

    /// A set's item stopped after its record and before it said so: the
    /// sweep finishes it, and it is recorded once, under the set's operation.
    #[test]
    fn a_set_item_resumed_after_a_stop_records_once_under_the_set_operation() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        detach_set(
            &root,
            &[&kind],
            people(&root),
            Action::EntityDelete,
            web(),
            false,
        )
        .unwrap();
        let mut item = list(&root).unwrap().remove(0);
        item.state = State::Detaching;
        publish(&root, &item).unwrap();
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 1);
        let found = entries(&root);
        assert_eq!(found.len(), 2);
        assert_eq!(
            item.operation.as_deref(),
            Some(one_operation(&found).as_str())
        );
    }

    /// A set a stop left before anything moved: the sweep moves each thing
    /// under the set's operation.
    #[test]
    fn a_set_finished_by_a_sweep_keeps_its_operation() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let set = Set {
            schema: SCHEMA,
            id: item_id(Timestamp::now()),
            action: Action::EntityDelete,
            surface: web(),
            erase: false,
            backups: false,
            entries: people(&root)
                .into_iter()
                .map(|chosen| Entry {
                    chosen,
                    item: None,
                    arrived: false,
                    settled: false,
                    part: None,
                })
                .collect(),
            operation: Some("20261111T000000000Z-20261111T000000000Zabcd1234".into()),
            stretch: None,
            at: None,
            erase_at: None,
        };
        publish_set(&root, &set, true).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        let found = entries(&root);
        assert_eq!(found.len(), 2);
        assert_eq!(Some(one_operation(&found)), set.operation);
    }

    fn a_stretch(id: &str) -> Stretch {
        Stretch {
            id: id.into(),
            from: "2026-08-01T14:00:00".into(),
            to: "2026-08-01T15:30:00".into(),
            kinds: vec!["audio".into()],
        }
    }

    /// A stretch a stop interrupted after its first thing moved: the sweep
    /// moves the rest, each carrying the stretch, at the moment the owner
    /// confirmed it, so the stretch keeps one erase date; while it waits, it
    /// reports as unfinished.
    #[test]
    fn a_stretch_stopped_part_way_is_finished_by_a_sweep_as_one_thing() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let operation = "20261111T000000000Z-20261111T000000000Zabcd1234";
        let confirmed = "2026-11-11T00:00:00.000Z";
        let mut set = Set {
            schema: SCHEMA,
            id: item_id(Timestamp::now()),
            action: Action::StretchDelete,
            surface: web(),
            erase: false,
            backups: false,
            entries: people(&root)
                .into_iter()
                .map(|chosen| Entry {
                    chosen,
                    item: None,
                    arrived: false,
                    settled: false,
                    part: Some(a_stretch("")),
                })
                .collect(),
            operation: Some(operation.into()),
            stretch: Some(a_stretch(operation)),
            at: Some(confirmed.into()),
            erase_at: Some("2026-11-18T00:00:00.000Z".into()),
        };
        publish_set(&root, &set, true).unwrap();
        // The first thing moves; then the stop.
        let mut first = set.entries.first().cloned().unwrap();
        first.item = Some(item_id(Timestamp::now()));
        let (first, _) = settle(&root, &[&kind], &set, first, false);
        set.entries[0] = first;
        publish_set(&root, &set, false).unwrap();
        assert_eq!(stretch_members(&root, operation).unwrap().len(), 1);
        let waiting = stretches_unfinished(&root);
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].1, 1);
        sweep(&root, &[&kind], Timestamp::now());
        let members = stretch_members(&root, operation).unwrap();
        assert_eq!(members.len(), 2);
        assert!(stretches_unfinished(&root).is_empty());
        for member in &members {
            assert_eq!(
                member.stretch.as_ref().map(|s| s.id.as_str()),
                Some(operation)
            );
            assert_eq!(member.trashed_at, confirmed);
            assert_eq!(member.erase_at, "2026-11-18T00:00:00.000Z");
        }
        assert_eq!(Some(one_operation(&entries(&root))), set.operation);
    }

    /// A kind whose hold refuses while `balks` is set: a stop between steps.
    #[derive(Default)]
    struct Balky {
        balks: std::cell::Cell<bool>,
        free: std::cell::Cell<u32>,
    }

    impl Kind for Balky {
        fn handles(&self, unit: &Unit) -> bool {
            matches!(unit, Unit::Entity)
        }
        fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
            if self.balks.get() {
                Err("busy".into())
            } else {
                Ok(Box::new(Free(&self.free)))
            }
        }
        fn present(&self, journal: &Path, path: &str) -> bool {
            journal.join(path).exists()
        }
        fn references(&self, _: &Path, _: &Item, _: Change, _: &[String]) -> Result<(), String> {
            Ok(())
        }
    }

    fn stretch_of_people(root: &Path, kind: &dyn Kind) -> Stretch {
        detach_stretch(
            root,
            &[kind],
            people(root)
                .into_iter()
                .map(|chosen| (chosen, a_stretch("")))
                .collect(),
            Action::StretchDelete,
            web(),
            false,
            a_stretch(""),
        )
        .unwrap()
        .0
    }

    /// A stretch recover that stops part way leaves every item of it
    /// recovering, never some back and some waiting, and the sweep brings back
    /// the rest.
    #[test]
    fn a_stretch_recover_stopped_part_way_is_finished_whole_by_the_sweep() {
        let (_dir, root) = journal();
        let kind = Balky::default();
        let stretch = stretch_of_people(&root, &kind);
        kind.balks.set(true);
        let operation = OperationId::fresh(Timestamp::now());
        let stopped = recover_stretch(
            &root,
            &[&kind],
            &stretch.id,
            Action::Recover,
            web(),
            &operation,
        );
        assert!(
            matches!(stopped, Err(TrashError::Unfinished(_))),
            "{stopped:?}"
        );
        let members = stretch_members(&root, &stretch.id).unwrap();
        assert_eq!(members.len(), 2);
        assert!(members.iter().all(|item| item.state == State::Attaching));
        assert!(
            list(&root).unwrap().is_empty(),
            "no part of it waits as trashed"
        );
        kind.balks.set(false);
        sweep(&root, &[&kind], Timestamp::now());
        assert!(stretch_members(&root, &stretch.id).unwrap().is_empty());
        for path in PEOPLE {
            assert!(root.join(path).join("entity.json").is_file());
        }
    }

    /// A stop while a stretch's items are still being marked: the second one's
    /// record can't be written.
    #[cfg(unix)]
    fn stopped_while_marking(
        root: &Path,
        stretch: &Stretch,
        act: impl FnOnce() -> Result<Vec<Item>, TrashError>,
        meanwhile: impl FnOnce(),
    ) {
        use std::os::unix::fs::PermissionsExt;
        let members = stretch_members(root, &stretch.id).unwrap();
        let second = root.join(TRASH_DIR).join(&members[1].id);
        fs::set_permissions(&second, fs::Permissions::from_mode(0o500)).unwrap();
        assert!(act().is_err());
        meanwhile();
        fs::set_permissions(&second, fs::Permissions::from_mode(0o700)).unwrap();
    }

    /// A recover accepted for a stretch brings all of it back, whenever the stop
    /// came, and a timer due meanwhile erases none of it.
    #[cfg(unix)]
    #[test]
    fn a_stretch_recover_stopped_while_marking_is_finished_whole() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let stretch = stretch_of_people(&root, &kind);
        let due = Timestamp::now() + SignedDuration::from_hours(24 * 60);
        let operation = OperationId::fresh(Timestamp::now());
        stopped_while_marking(
            &root,
            &stretch,
            || {
                recover_stretch(
                    &root,
                    &[&kind],
                    &stretch.id,
                    Action::Recover,
                    web(),
                    &operation,
                )
            },
            || {
                // Still stopped: no part of it comes back or is erased alone.
                sweep(&root, &[&kind], due);
                assert_eq!(stretch_members(&root, &stretch.id).unwrap().len(), 2);
            },
        );
        let swept = sweep(&root, &[&kind], due);
        assert_eq!(swept.erased, 0, "{swept:?}");
        assert!(stretch_members(&root, &stretch.id).unwrap().is_empty());
        for path in PEOPLE {
            assert!(root.join(path).join("entity.json").is_file());
        }
        let recovered: Vec<_> = entries(&root)
            .into_iter()
            .filter(|entry| entry.event == Event::Recovered)
            .collect();
        assert_eq!(recovered.len(), 2);
        assert_eq!(one_operation(&recovered), operation.to_string());
    }

    /// An erase accepted for a stretch erases all of it, as it was asked: one
    /// operation, one action, and gone from the backups too.
    #[cfg(unix)]
    #[test]
    fn a_stretch_erase_stopped_while_marking_is_finished_whole_as_asked() {
        let (_dir, root) = journal();
        backed_up(&root);
        let kind = Plain::default();
        let stretch = stretch_of_people(&root, &kind);
        let operation = OperationId::fresh(Timestamp::now());
        stopped_while_marking(
            &root,
            &stretch,
            || {
                erase_stretch_with(
                    &root,
                    &[&kind],
                    &stretch.id,
                    Action::EmptyTrash,
                    web(),
                    &operation,
                    true,
                )
            },
            || {
                // Nothing goes, or is let go of, while the second can't be
                // marked: not by the timer, by erasing again without the
                // backups, or by recovering the one that still waits.
                let due = Timestamp::now() + SignedDuration::from_hours(24 * 60);
                sweep(&root, &[&kind], due);
                let again = OperationId::fresh(Timestamp::now());
                let erased = erase_stretch_with(
                    &root,
                    &[&kind],
                    &stretch.id,
                    Action::Erase,
                    web(),
                    &again,
                    false,
                );
                assert!(matches!(erased, Err(TrashError::InFlight)), "{erased:?}");
                let left = stretch_members(&root, &stretch.id).unwrap();
                assert_eq!(left.len(), 2);
                let waits = left.iter().find(|item| item.state == State::Trashed);
                let recovered = attach(&root, &[&kind], &waits.unwrap().id, Action::Recover, web());
                assert!(recovered.is_err(), "{recovered:?}");
                assert_eq!(stretch_members(&root, &stretch.id).unwrap().len(), 2);
            },
        );
        sweep(&root, &[&kind], Timestamp::now());
        assert!(stretch_members(&root, &stretch.id).unwrap().is_empty());
        let erased: Vec<_> = entries(&root)
            .into_iter()
            .filter(|entry| entry.event == Event::Erased)
            .collect();
        assert_eq!(erased.len(), 2);
        assert!(
            erased
                .iter()
                .all(|entry| entry.action == Action::EmptyTrash)
        );
        assert_eq!(one_operation(&erased), operation.to_string());
        assert_eq!(backup_erase::pending(&root).0.len(), 2);
    }

    /// Backup set up: what an erase removes from backups is kept to drain.
    fn backed_up(root: &Path) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"backup":{"enabled":true}}"#,
        )
        .unwrap();
    }

    /// Three things deleted as one stretch, and one deleted on its own.
    fn stretch_of_three(root: &Path, kind: &dyn Kind) -> (Vec<Item>, Item) {
        let chosen = |name: &str| {
            let path = format!("entities/{name}");
            fs::create_dir_all(root.join(&path)).unwrap();
            fs::write(root.join(&path).join("entity.json"), b"{}").unwrap();
            Chosen {
                unit: Unit::Entity,
                paths: vec![path],
                label: None,
            }
        };
        let (stretch, _) = detach_stretch(
            root,
            &[kind],
            ["alice", "bob", "cleo"]
                .map(|name| (chosen(name), a_stretch("")))
                .into(),
            Action::StretchDelete,
            web(),
            false,
            a_stretch(""),
        )
        .unwrap();
        let alone = chosen("dina");
        let alone = detach(
            root,
            kind,
            alone.unit,
            Action::SegmentDelete,
            web(),
            alone.paths,
        )
        .unwrap();
        (stretch_members(root, &stretch.id).unwrap(), alone)
    }

    /// `item` as an act left it: `state`, naming `rest`.
    fn left(root: &Path, item: &Item, state: State, rest: Vec<String>) {
        let mut item = item.clone();
        item.state = state;
        item.pending = Some(Pending {
            action: match state {
                State::Erasing => Action::EmptyTrash,
                _ => Action::Recover,
            },
            surface: web(),
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: Some(OperationId::fresh(Timestamp::now()).to_string()),
            backups: state == State::Erasing,
            rest,
        });
        publish(root, &item).unwrap();
    }

    /// Wherever a stop came while an act was being marked, a second one while it
    /// was being resumed included, the sweep finishes the whole act as it was
    /// asked, and no timer takes any of it first.
    #[test]
    fn a_stretch_act_stopped_anywhere_while_marking_is_finished_whole() {
        let due = Timestamp::now() + SignedDuration::from_hours(24 * 60);
        for state in [State::Attaching, State::Erasing] {
            for marked in 1..=3 {
                let (_dir, root) = journal();
                backed_up(&root);
                let kind = Plain::default();
                let (members, _) = stretch_of_three(&root, &kind);
                let rest = members[1..].iter().map(|item| item.id.clone()).collect();
                left(&root, &members[0], state, rest);
                let first = read_item(&root, &members[0].id).unwrap().unwrap();
                for other in &members[1..marked] {
                    let mut other = other.clone();
                    other.state = state;
                    other.pending = first.pending.clone();
                    if let Some(pending) = &mut other.pending {
                        pending.rest.clear();
                    }
                    publish(&root, &other).unwrap();
                }
                sweep(&root, &[&kind], due);
                assert!(
                    members
                        .iter()
                        .all(|item| read_item(&root, &item.id).unwrap().is_none()),
                    "{state:?} after {marked}"
                );
                let back = state == State::Attaching;
                for item in &members {
                    assert_eq!(
                        root.join(&item.paths[0]).join("entity.json").is_file(),
                        back
                    );
                }
                let event = if back {
                    Event::Recovered
                } else {
                    Event::Erased
                };
                let done: Vec<_> = entries(&root)
                    .into_iter()
                    .filter(|entry| entry.event == event && entry.action != Action::Erase)
                    .collect();
                assert_eq!(done.len(), 3, "{state:?} after {marked}");
                one_operation(&done);
                assert_eq!(
                    backup_erase::pending(&root).0.len(),
                    if back { 0 } else { 3 }
                );
            }
        }
    }

    /// An act a stop left before records named the rest finishes what it marked.
    /// The others wait: nothing says the owner's act took them.
    #[test]
    fn a_part_marked_stretch_that_names_no_rest_finishes_only_what_was_marked() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let (members, _) = stretch_of_three(&root, &kind);
        left(&root, &members[0], State::Attaching, Vec::new());
        let record = fs::read_to_string(item_file(&root, &members[0]).unwrap()).unwrap();
        assert!(!record.contains("\"rest\""), "{record}");
        sweep(&root, &[&kind], Timestamp::now());
        assert!(read_item(&root, &members[0].id).unwrap().is_none());
        for other in &members[1..] {
            let other = read_item(&root, &other.id).unwrap().unwrap();
            assert_eq!(other.state, State::Trashed);
        }
    }

    /// A record naming something outside its stretch takes nothing of it.
    #[test]
    fn a_stretch_act_takes_only_its_own_items() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let (members, alone) = stretch_of_three(&root, &kind);
        let rest = vec![alone.id.clone(), "../outside".into(), members[1].id.clone()];
        left(&root, &members[0], State::Erasing, rest);
        sweep(&root, &[&kind], Timestamp::now());
        let state = |item: &Item| {
            read_item(&root, &item.id)
                .ok()
                .flatten()
                .map(|item| item.state)
        };
        assert_eq!(state(&alone), Some(State::Trashed));
        assert_eq!(state(&members[1]), None);
        assert_eq!(state(&members[2]), Some(State::Trashed), "never named");
    }

    /// One of its own items that something else took meanwhile is that act's: a
    /// record that still names it changes nothing about it.
    #[test]
    fn a_stretch_act_leaves_an_item_another_act_already_took() {
        let (_dir, root) = journal();
        backed_up(&root);
        let kind = Plain::default();
        let (members, _) = stretch_of_three(&root, &kind);
        left(&root, &members[1], State::Attaching, Vec::new());
        let rest = members[1..].iter().map(|item| item.id.clone()).collect();
        left(&root, &members[0], State::Erasing, rest);
        sweep(&root, &[&kind], Timestamp::now());
        assert!(
            stretch_members(&root, &members[0].stretch.clone().unwrap().id)
                .unwrap()
                .is_empty()
        );
        assert!(
            root.join(&members[1].paths[0]).exists(),
            "recovered, not erased"
        );
        assert_eq!(backup_erase::pending(&root).0.len(), 2);
    }

    /// Asked anything else while an act is still being marked, a stretch keeps to
    /// the first, whichever way it is asked and whichever of its items: the
    /// asking marks the rest for the first act, before it is answered.
    #[test]
    fn a_stretch_asked_again_while_marking_keeps_the_first_act() {
        let kind = Plain::default();
        let marking = |state: State| {
            let (dir, root) = journal();
            backed_up(&root);
            let (members, _) = stretch_of_three(&root, &kind);
            let rest = members[1..].iter().map(|item| item.id.clone()).collect();
            left(&root, &members[0], state, rest);
            let first = read_item(&root, &members[0].id).unwrap().unwrap();
            let operation = first.pending.unwrap().operation.unwrap();
            let id = members[0].stretch.clone().unwrap().id;
            (dir, root, id, members, operation)
        };
        let by = |root: &Path, event: Event| {
            let found: Vec<_> = entries(root)
                .into_iter()
                .filter(|entry| entry.event == event)
                .collect();
            assert_eq!(found.len(), 3);
            one_operation(&found)
        };
        let states = |root: &Path, id: &str| -> Vec<State> {
            let members = stretch_members(root, id).unwrap();
            members.iter().map(|item| item.state).collect()
        };
        let again = OperationId::fresh(Timestamp::now());

        for (state, event) in [
            (State::Erasing, Event::Erased),
            (State::Attaching, Event::Recovered),
        ] {
            let (_dir, root, id, _, first) = marking(state);
            let refused = recover_stretch(&root, &[&kind], &id, Action::Recover, web(), &again);
            assert!(matches!(refused, Err(TrashError::InFlight)), "{refused:?}");
            assert_eq!(states(&root, &id), [state; 3]);
            sweep(&root, &[&kind], Timestamp::now());
            assert_eq!(by(&root, event), first);
        }

        let (_dir, root, id, members, _) = marking(State::Erasing);
        let refused = attach(&root, &[&kind], &members[1].id, Action::Recover, web());
        assert!(matches!(refused, Err(TrashError::InFlight)), "{refused:?}");
        assert_eq!(states(&root, &id), [State::Erasing; 3]);

        let (_dir, root, id, _, first) = marking(State::Erasing);
        erase_stretch(&root, &[&kind], &id, Action::Erase, web(), &again).unwrap();
        assert_eq!(by(&root, Event::Erased), first);
        assert_eq!(backup_erase::pending(&root).0.len(), 3);
    }

    /// While the rest of a stretch can't be marked, nothing else takes one of
    /// them: not a recover of it alone, nor an erase of something it needs.
    #[test]
    fn an_item_a_stopped_act_still_owes_is_not_taken_another_way() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let (mut members, other) = stretch_of_three(&root, &kind);
        members[1].needs = other.paths.clone();
        publish(&root, &members[1]).unwrap();
        let rest = members[1..].iter().map(|item| item.id.clone()).collect();
        left(&root, &members[0], State::Erasing, rest);
        // Nothing can be marked for erasing while this can't be written.
        let health = root.join("health");
        let kept = root.join("health-kept");
        fs::create_dir_all(&health).unwrap();
        fs::rename(&health, &kept).unwrap();
        fs::write(&health, b"").unwrap();
        let alone = attach(&root, &[&kind], &members[1].id, Action::Recover, web());
        assert!(matches!(alone, Err(TrashError::InFlight)), "{alone:?}");
        let needed = erase(&root, &[&kind], &other.id, Action::Erase, web());
        assert!(matches!(needed, Err(TrashError::InFlight)), "{needed:?}");
        for item in members[1..].iter().chain([&other]) {
            let now = read_item(&root, &item.id).unwrap().unwrap();
            assert_eq!(now.state, State::Trashed);
        }
        fs::remove_file(&health).unwrap();
        fs::rename(&kept, &health).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        let left: Vec<String> = every_item(&root)
            .unwrap()
            .into_iter()
            .map(|item| item.id)
            .collect();
        assert_eq!(left, [other.id]);
    }

    /// Whoever read the journal between a stop and the rest being marked for
    /// erasing learns that it changed.
    #[test]
    fn marking_the_rest_for_erasing_begins_an_erasure_again() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let (members, _) = stretch_of_three(&root, &kind);
        erasure_epoch::begin_erasure(&root).unwrap();
        left(
            &root,
            &members[0],
            State::Erasing,
            vec![members[1].id.clone()],
        );
        let before = read_erasure_epoch(&root).unwrap().epoch;
        finish_marking(&root);
        assert_eq!(
            read_item(&root, &members[1].id).unwrap().unwrap().state,
            State::Erasing
        );
        assert!(read_erasure_epoch(&root).unwrap().epoch > before);
    }

    /// The sweep brings back what needs nothing before what needs something, as
    /// a recover does.
    #[test]
    fn a_sweep_brings_things_back_in_a_recovers_order() {
        #[derive(Default)]
        struct Told {
            plain: Plain,
            back: std::cell::RefCell<Vec<String>>,
        }
        impl Kind for Told {
            fn handles(&self, unit: &Unit) -> bool {
                self.plain.handles(unit)
            }
            fn hold<'a>(&'a self, root: &Path, item: &Item) -> Result<Box<dyn Hold + 'a>, String> {
                self.plain.hold(root, item)
            }
            fn present(&self, root: &Path, path: &str) -> bool {
                self.plain.present(root, path)
            }
            fn references(
                &self,
                _: &Path,
                item: &Item,
                change: Change,
                _: &[String],
            ) -> Result<(), String> {
                if change == Change::Attached {
                    self.back.borrow_mut().push(item.id.clone());
                }
                Ok(())
            }
        }
        let (_dir, root) = journal();
        let kind = Told::default();
        let (mut members, _) = stretch_of_three(&root, &kind);
        members[0].needs = members[2].paths.clone();
        for item in &members {
            left(&root, item, State::Attaching, Vec::new());
        }
        sweep(&root, &[&kind], Timestamp::now());
        let back = kind.back.borrow();
        assert_eq!(back.len(), 3, "{back:?}");
        assert_eq!(back[2], members[0].id, "{back:?}");
    }

    /// Only the record that begins an act names the others, and only until they
    /// are marked.
    #[test]
    fn a_marked_stretch_names_its_items_nowhere() {
        let (_dir, root) = journal();
        let kind = Balky::default();
        let stretch = stretch_of_people(&root, &kind);
        kind.balks.set(true);
        let op = OperationId::fresh(Timestamp::now());
        recover_stretch(&root, &[&kind], &stretch.id, Action::Recover, web(), &op).unwrap_err();
        for item in stretch_members(&root, &stretch.id).unwrap() {
            assert_eq!(item.state, State::Attaching);
            assert!(item.pending.unwrap().rest.is_empty());
        }
    }

    /// Erasing a stretch erases all of it under one operation.
    #[test]
    fn a_stretch_erased_now_goes_whole_under_one_operation() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let stretch = stretch_of_people(&root, &kind);
        let operation = OperationId::fresh(Timestamp::now());
        let erased = erase_stretch(
            &root,
            &[&kind],
            &stretch.id,
            Action::Erase,
            web(),
            &operation,
        )
        .unwrap();
        assert_eq!(erased.len(), 2);
        assert!(stretch_members(&root, &stretch.id).unwrap().is_empty());
        let found: Vec<_> = entries(&root)
            .into_iter()
            .filter(|entry| entry.event == Event::Erased)
            .collect();
        assert_eq!(one_operation(&found), operation.to_string());
    }

    /// While a stop has left a stretch part way into the trash, it can be
    /// neither recovered nor erased: the sweep finishes moving it first.
    #[test]
    fn a_stretch_still_moving_in_is_refused_whole() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let operation = "20261111T000000000Z-20261111T000000000Zabcd1234";
        let mut set = Set {
            schema: SCHEMA,
            id: item_id(Timestamp::now()),
            action: Action::StretchDelete,
            surface: web(),
            erase: false,
            backups: false,
            entries: people(&root)
                .into_iter()
                .map(|chosen| Entry {
                    chosen,
                    item: None,
                    arrived: false,
                    settled: false,
                    part: Some(a_stretch("")),
                })
                .collect(),
            operation: Some(operation.into()),
            stretch: Some(a_stretch(operation)),
            at: None,
            erase_at: None,
        };
        publish_set(&root, &set, true).unwrap();
        let mut first = set.entries.first().cloned().unwrap();
        first.item = Some(item_id(Timestamp::now()));
        let (first, _) = settle(&root, &[&kind], &set, first, false);
        set.entries[0] = first;
        publish_set(&root, &set, false).unwrap();
        let op = OperationId::fresh(Timestamp::now());
        for refused in [
            recover_stretch(&root, &[&kind], operation, Action::Recover, web(), &op).map(|_| ()),
            erase_stretch(&root, &[&kind], operation, Action::Erase, web(), &op).map(|_| ()),
        ] {
            let Err(TrashError::Held(text)) = refused else {
                panic!("not refused: {refused:?}");
            };
            assert!(text.contains(STRETCH_FINISHING), "{text}");
        }
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(stretch_members(&root, operation).unwrap().len(), 2);
    }

    /// A stretch's items come due together, and the timer erases them as one
    /// act.
    #[test]
    fn the_timer_erases_a_stretch_as_one_act() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let (stretch, results) = detach_stretch(
            &root,
            &[&kind],
            people(&root)
                .into_iter()
                .map(|chosen| (chosen, a_stretch("")))
                .collect(),
            Action::StretchDelete,
            web(),
            false,
            a_stretch(""),
        )
        .unwrap();
        assert!(!stretch.id.is_empty());
        assert_eq!(results.len(), 2);
        let swept = sweep(
            &root,
            &[&kind],
            Timestamp::now() + SignedDuration::from_hours(24 * 60),
        );
        assert_eq!(swept.erased, 2);
        let erased: Vec<_> = entries(&root)
            .into_iter()
            .filter(|entry| entry.event == Event::Erased)
            .collect();
        assert_eq!(erased.len(), 2);
        one_operation(&erased);
    }

    /// Several items recovered together, then several erased together: each
    /// act's entries share its one operation.
    #[test]
    fn a_selection_recovered_or_erased_together_records_under_one_operation() {
        let (_dir, root) = journal();
        let kind = Plain::default();
        let trash_people = |root: &Path| -> Vec<String> {
            people(root)
                .into_iter()
                .map(|chosen| {
                    detach(
                        root,
                        &kind,
                        chosen.unit,
                        Action::EntityDelete,
                        web(),
                        chosen.paths,
                    )
                    .unwrap()
                    .id
                })
                .collect()
        };
        let recover = OperationId::fresh(Timestamp::now());
        for id in trash_people(&root) {
            attach_in(&root, &[&kind], &id, Action::Recover, web(), &recover).unwrap();
        }
        let recovered: Vec<_> = entries(&root)
            .into_iter()
            .filter(|entry| entry.event == Event::Recovered)
            .collect();
        assert_eq!(recovered.len(), 2);
        assert_eq!(one_operation(&recovered), recover.as_str());

        let erase = OperationId::fresh(Timestamp::now());
        for id in trash_people(&root) {
            erase_in(&root, &[&kind], &id, Action::Erase, web(), &erase).unwrap();
        }
        let erased: Vec<_> = entries(&root)
            .into_iter()
            .filter(|entry| entry.event == Event::Erased)
            .collect();
        assert_eq!(erased.len(), 2);
        assert_eq!(one_operation(&erased), erase.as_str());
    }

    /// An item written before items carried an operation still recovers and
    /// erases, each under its own.
    #[test]
    fn an_item_written_without_an_operation_still_recovers_and_erases() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        let raw = fs::read_to_string(root.join(TRASH_DIR).join(&item.id).join(ITEM_FILE)).unwrap();
        assert!(!raw.contains("operation"));
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        let again = trash(&root, &kind);
        erase(&root, &[&kind], &again.id, Action::Erase, web()).unwrap();
        assert_eq!(
            events(&root),
            vec![
                (Event::Erased, Action::Erase),
                (Event::Recovered, Action::Recover),
                (Event::Trashed, Action::SegmentDelete),
                (Event::Trashed, Action::SegmentDelete),
            ]
        );
    }

    /// The paths the trash could still give back: every item but one being
    /// erased.
    #[test]
    fn held_paths_name_what_could_come_back() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        assert_eq!(held_paths(&root).unwrap(), vec![SEGMENT.to_owned()]);
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert!(held_paths(&root).unwrap().is_empty());
    }

    /// A stop after the item was published but before anything moved: the
    /// sweep moves it, as the owner asked.
    #[test]
    fn a_detach_stopped_before_the_move_is_finished_by_a_sweep() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = Item {
            schema: SCHEMA,
            id: item_id(Timestamp::now()),
            state: State::Detaching,
            unit: unit(),
            action: Action::SegmentDelete,
            surface: web(),
            trashed_at: utc_z(Timestamp::now(), Precision::Millis),
            settled_at: None,
            erase_at: utc_z(Timestamp::now(), Precision::Millis),
            paths: vec![SEGMENT.into()],
            bytes: 8,
            pending: None,
            label: None,
            refs: Vec::new(),
            needs: Vec::new(),
            operation: None,
            linked: false,
            stretch: None,
        };
        ensure_trash(&root).unwrap();
        fs::create_dir(root.join(TRASH_DIR).join(&item.id)).unwrap();
        publish_new(&root, &item).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(!root.join(SEGMENT).join("audio.flac").exists());
        assert_eq!(list(&root).unwrap().len(), 1);
    }

    /// A recovery has begun once anything of it left the trash or was set aside
    /// for it, and whenever that can't be told. A delete always has.
    #[test]
    fn a_recovery_has_begun_unless_all_of_it_is_still_in_the_trash() {
        let (_dir, root) = journal();
        let mut item = trash(&root, &Fake::default());
        item.state = State::Detaching;
        assert!(begun(&root, &item));
        item.state = State::Attaching;
        assert!(!begun(&root, &item));

        let folder = root.join(TRASH_DIR).join(&item.id);
        let (files, away) = (folder.join(FILES_DIR), folder.join("away"));
        // One path of several is back.
        item.paths.push("imports/one".into());
        assert!(begun(&root, &item));
        fs::create_dir_all(files.join("imports/one")).unwrap();
        assert!(!begun(&root, &item));

        // What was in the way is set aside, with every path still in the trash.
        let displaced = trash_root(&root).join(displaced_rel(&item.id, SEGMENT));
        fs::create_dir_all(&displaced).unwrap();
        assert!(begun(&root, &item));
        fs::remove_dir_all(folder.join(DISPLACED_DIR)).unwrap();
        assert!(!begun(&root, &item));

        // A file where the folder of its files goes.
        fs::rename(&files, &away).unwrap();
        fs::write(&files, b"").unwrap();
        assert!(begun(&root, &item));
    }

    /// A stop half-way through a recovery that had set aside what was in the
    /// way: the sweep puts the item back and drops what was set aside.
    #[test]
    fn an_attach_stopped_part_way_is_finished_by_a_sweep() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut item = trash(&root, &kind);
        fs::create_dir_all(root.join(SEGMENT)).unwrap();
        fs::write(root.join(SEGMENT).join("audio.flac"), b"again").unwrap();
        // Recovery published its intent and set aside what was there, then stopped.
        item.state = State::Attaching;
        item.pending = Some(Pending {
            action: Action::Recover,
            surface: web(),
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: None,
            backups: false,
            rest: Vec::new(),
        });
        publish(&root, &item).unwrap();
        let displaced = displaced_rel(&item.id, SEGMENT);
        ensure_trash_parent(&root, &displaced).unwrap();
        move_entry(
            &journal_entry(&root, SEGMENT).unwrap(),
            &trash_entry(&root, &displaced).unwrap(),
        )
        .unwrap();
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 1, "{swept:?}");
        assert_eq!(
            fs::read(root.join(SEGMENT).join("audio.flac")).unwrap(),
            b"sound"
        );
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        assert!(
            events(&root)
                .iter()
                .any(|(event, action)| *event == Event::Recovered && *action == Action::Recover)
        );
    }

    /// A stop part-way through an erase: the sweep finishes it.
    #[test]
    fn an_erase_stopped_part_way_is_finished_by_a_sweep() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut item = trash(&root, &kind);
        item.state = State::Erasing;
        item.pending = Some(Pending {
            action: Action::EmptyTrash,
            surface: web(),
            at: utc_z(Timestamp::now(), Precision::Millis),
            operation: None,
            backups: false,
            rest: Vec::new(),
        });
        publish(&root, &item).unwrap();
        fs::remove_file(
            root.join(TRASH_DIR)
                .join(&item.id)
                .join("files")
                .join(SEGMENT)
                .join("audio.flac"),
        )
        .unwrap();
        let swept = sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(swept.resumed, 1);
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        assert!(events(&root).contains(&(Event::Erased, Action::EmptyTrash)));
    }

    #[test]
    fn an_in_flight_item_refuses_another_step() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let mut item = trash(&root, &kind);
        item.state = State::Erasing;
        publish(&root, &item).unwrap();
        assert!(matches!(
            attach(&root, &[&kind], &item.id, Action::Recover, web()),
            Err(TrashError::InFlight)
        ));
    }

    #[test]
    fn the_setting_reads_in_range_or_the_default() {
        let (_dir, root) = journal();
        assert_eq!(erase_after_days(&root), DEFAULT_ERASE_AFTER_DAYS);
        fs::create_dir_all(root.join("config")).unwrap();
        for (value, expected) in [("12", 12), ("0", 7), ("31", 7), ("\"x\"", 7), ("30", 30)] {
            fs::write(
                root.join("config/journal.json"),
                format!("{{\"{SETTINGS_SECTION}\":{{\"{ERASE_AFTER_DAYS_KEY}\":{value}}}}}"),
            )
            .unwrap();
            assert_eq!(erase_after_days(&root), expected, "{value}");
        }
    }

    /// A shorter setting never brings an item's erase date forward.
    #[test]
    fn a_new_setting_applies_only_to_what_is_trashed_after_it() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let item = trash(&root, &kind);
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            format!("{{\"{SETTINGS_SECTION}\":{{\"{ERASE_AFTER_DAYS_KEY}\":1}}}}"),
        )
        .unwrap();
        let swept = sweep(
            &root,
            &[&kind],
            item.trashed_at().unwrap() + SignedDuration::from_hours(24 * 2),
        );
        assert_eq!((swept.erased, swept.waiting), (0, 1));
    }

    #[test]
    fn an_id_cannot_reach_outside_the_trash() {
        let (_dir, root) = journal();
        for id in ["../config", "", "a/b", ".."] {
            assert!(read_item(&root, id).unwrap().is_none());
        }
    }

    const AUDIO: &str = "chronicle/20261108/phone/070000_300/audio.flac";

    fn link(root: &Path, kind: &Fake, paths: &[&str]) -> Linked {
        detach_linked(
            root,
            kind,
            unit(),
            Action::OriginalsRelease,
            web(),
            paths.iter().map(|path| (*path).to_owned()).collect(),
            &[("class", b"policy_raw_release")],
            None,
        )
        .unwrap()
    }

    /// The mechanism removed the journal's name: the trash keeps the file,
    /// records it trashed, and recovering puts the same bytes back.
    #[test]
    fn a_linked_file_the_release_removed_is_kept_and_comes_back() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        assert!(
            root.join(AUDIO).is_file(),
            "linking changes nothing in place"
        );
        fs::remove_file(root.join(AUDIO)).unwrap();
        let item = finish_linked(&root, &kind, linked).unwrap().unwrap();
        assert_eq!(item.state, State::Trashed);
        assert_eq!(item.paths, vec![AUDIO.to_owned()]);
        assert_eq!(item.bytes, 5);
        assert_eq!(
            kept(&root, &item.id, "class").unwrap().unwrap(),
            b"policy_raw_release"
        );
        let held = root
            .join(TRASH_DIR)
            .join(&item.id)
            .join(FILES_DIR)
            .join(AUDIO);
        assert_eq!(fs::read(&held).unwrap(), b"sound");
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(
                fs::metadata(&held).unwrap().nlink(),
                1,
                "the trash's name is the last"
            );
        }
        assert_eq!(list(&root).unwrap().len(), 1);
        assert_eq!(
            events(&root),
            vec![(Event::Trashed, Action::OriginalsRelease)]
        );
        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert_eq!(fs::read(root.join(AUDIO)).unwrap(), b"sound");
        assert!(list(&root).unwrap().is_empty());
        assert!(
            !root
                .join(TRASH_DIR)
                .join(format!("{}.run.lock", item.id))
                .exists()
        );
    }

    /// The mechanism refused: the journal still has the file, so the trash
    /// drops its second name and keeps no item.
    #[test]
    fn a_linked_file_the_release_left_leaves_no_item() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        assert!(finish_linked(&root, &kind, linked).unwrap().is_none());
        assert_eq!(fs::read(root.join(AUDIO)).unwrap(), b"sound");
        assert!(all_items(&root).unwrap().is_empty());
        assert!(events(&root).is_empty());
        assert!(
            kind.seen.borrow().is_empty(),
            "no references for what stayed"
        );
    }

    /// Of two files, the release removed one: the item keeps only that one.
    #[test]
    fn a_linked_item_keeps_only_what_left() {
        let (_dir, root) = journal();
        let other = "chronicle/20261108/phone/070000_300/screen.webm";
        fs::write(root.join(other), b"pixels!").unwrap();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO, other]);
        fs::remove_file(root.join(other)).unwrap();
        let item = finish_linked(&root, &kind, linked).unwrap().unwrap();
        assert_eq!(item.paths, vec![other.to_owned()]);
        assert_eq!(item.bytes, 7);
        assert_eq!(fs::read(root.join(AUDIO)).unwrap(), b"sound");
        let dropped = root
            .join(TRASH_DIR)
            .join(&item.id)
            .join(FILES_DIR)
            .join(AUDIO);
        assert!(!dropped.exists());
        assert_eq!(
            kind.seen.borrow()[0],
            (Change::Detached, vec![other.to_owned()])
        );
    }

    /// A stop after linking: a live request's item is left alone and isn't
    /// shown as stopped; once its request is gone the sweep settles it by
    /// what left, either way.
    #[test]
    fn a_stopped_linked_item_is_settled_by_the_sweep_only_once_its_request_is_gone() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        let id = linked.id().to_owned();
        fs::remove_file(root.join(AUDIO)).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(item(&root, &id).unwrap().unwrap().state, State::Detaching);
        assert!(stopped(&root).unwrap().is_empty(), "running, not stopped");
        drop(linked);
        assert_eq!(stopped(&root).unwrap().len(), 1);
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(item(&root, &id).unwrap().unwrap().state, State::Trashed);

        let (_dir, root) = journal();
        let linked = link(&root, &kind, &[AUDIO]);
        let id = linked.id().to_owned();
        drop(linked);
        sweep(&root, &[&kind], Timestamp::now());
        assert!(item(&root, &id).unwrap().is_none());
        assert_eq!(fs::read(root.join(AUDIO)).unwrap(), b"sound");
    }

    /// Settled by what the trash's name is the name of: a different file now
    /// at the journal's name means the original was released, and is kept.
    #[test]
    fn a_replaced_name_still_keeps_the_released_original() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        fs::remove_file(root.join(AUDIO)).unwrap();
        fs::write(root.join(AUDIO), b"another").unwrap();
        let item = finish_linked(&root, &kind, linked).unwrap().unwrap();
        let held = root
            .join(TRASH_DIR)
            .join(&item.id)
            .join(FILES_DIR)
            .join(AUDIO);
        assert_eq!(fs::read(held).unwrap(), b"sound");
        assert_eq!(fs::read(root.join(AUDIO)).unwrap(), b"another");
    }

    /// Kept whatever a mechanism reports: the journal's name is gone and no
    /// other name holds the file, so the trash's is the last. The date is
    /// provisional until then, never already past.
    #[test]
    fn a_gone_name_is_kept_and_the_date_is_never_past() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        let before = item(&root, linked.id()).unwrap().unwrap();
        assert!(before.erase_at().unwrap() > Timestamp::now() + SignedDuration::from_hours(24 * 6));
        fs::remove_file(root.join(AUDIO)).unwrap();
        let kept = finish_linked(&root, &kind, linked).unwrap().unwrap();
        assert_eq!(kept.state, State::Trashed);
    }

    /// Where there are no hard links the item holds a copy: dropped when the
    /// journal's name still holds the same bytes, kept when it's gone, and
    /// erased with the item.
    #[test]
    fn a_copy_is_dropped_only_when_the_journal_still_holds_its_bytes() {
        linked::NO_HARD_LINKS.with(|cell| cell.set(true));
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        assert_eq!(
            kept(&root, linked.id(), "linked-copies").unwrap().unwrap(),
            AUDIO.as_bytes()
        );
        assert!(finish_linked(&root, &kind, linked).unwrap().is_none());
        assert_eq!(fs::read(root.join(AUDIO)).unwrap(), b"sound");

        let linked = link(&root, &kind, &[AUDIO]);
        fs::remove_file(root.join(AUDIO)).unwrap();
        let item = finish_linked(&root, &kind, linked).unwrap().unwrap();
        let held = root
            .join(TRASH_DIR)
            .join(&item.id)
            .join(FILES_DIR)
            .join(AUDIO);
        assert_eq!(fs::read(&held).unwrap(), b"sound");
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert!(!held.exists());
        linked::NO_HARD_LINKS.with(|cell| cell.set(false));
    }

    /// The recording went to the trash, this file in it, before the release:
    /// that item holds the file, so the trash's second name goes. A name
    /// outside the trash that also holds it proves nothing, and ours stays.
    #[test]
    fn a_file_only_another_trash_item_holds_is_left_to_it() {
        let (_dir, root) = journal();
        let kind = Fake {
            homeless: vec![AUDIO.into()],
            ..Fake::default()
        };
        let linked = link(&root, &kind, &[AUDIO]);
        let recording = trash(&root, &kind);
        assert!(
            root.join(TRASH_DIR)
                .join(&recording.id)
                .join(FILES_DIR)
                .join(AUDIO)
                .is_file()
        );
        assert!(finish_linked(&root, &kind, linked).unwrap().is_none());

        let (_dir, root) = journal();
        let linked = link(&root, &kind, &[AUDIO]);
        let outside = root.join("backup-copy.flac");
        fs::hard_link(root.join(AUDIO), &outside).unwrap();
        fs::remove_file(root.join(AUDIO)).unwrap();
        assert!(
            finish_linked(&root, &kind, linked).unwrap().is_some(),
            "an outside name proves nothing"
        );
    }

    /// Two acts that link the same file both keep it until one settles: the
    /// first finds the journal's name is still the file and drops its own; the
    /// second, whose release took the name, keeps its own. Nothing is lost.
    #[test]
    fn two_acts_on_one_file_never_lose_it() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let first = link(&root, &kind, &[AUDIO]);
        let second = link(&root, &kind, &[AUDIO]);
        assert!(finish_linked(&root, &kind, first).unwrap().is_none());
        fs::remove_file(root.join(AUDIO)).unwrap();
        let kept = finish_linked(&root, &kind, second).unwrap().unwrap();
        let held = root
            .join(TRASH_DIR)
            .join(&kept.id)
            .join(FILES_DIR)
            .join(AUDIO);
        assert_eq!(fs::read(held).unwrap(), b"sound");
    }

    /// The owner's days count from when it settled, not when it was linked.
    #[test]
    fn a_linked_item_counts_its_days_from_when_it_settles() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        let id = linked.id().to_owned();
        let mut stale = item(&root, &id).unwrap().unwrap();
        stale.trashed_at = "2026-01-01T00:00:00.000Z".into();
        stale.erase_at = "2026-01-02T00:00:00.000Z".into();
        publish(&root, &stale).unwrap();
        fs::remove_file(root.join(AUDIO)).unwrap();
        let item = finish_linked(&root, &kind, linked).unwrap().unwrap();
        assert!(item.erase_at().unwrap() > Timestamp::now() + SignedDuration::from_hours(24 * 6));
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(list(&root).unwrap().len(), 1);
    }

    /// Erasing the recording erases the originals released from it, which
    /// wait in their own item, in the same act.
    #[test]
    fn erasing_a_recording_erases_its_originals_item_too() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        fs::remove_file(root.join(AUDIO)).unwrap();
        let originals = finish_linked(&root, &kind, linked).unwrap().unwrap();
        // The fake's references leave a tombstone; the recording is still here.
        fs::remove_file(root.join(SEGMENT).join("tombstone.json")).unwrap();
        let recording = trash(&root, &kind);
        erase(&root, &[&kind], &recording.id, Action::Erase, web()).unwrap();
        assert!(item(&root, &originals.id).unwrap().is_none());
        assert!(!root.join(TRASH_DIR).join(&originals.id).exists());
    }

    /// Erase takes the trash's name, the last one, and records it erased.
    #[test]
    fn erasing_a_linked_item_frees_the_file() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let linked = link(&root, &kind, &[AUDIO]);
        fs::remove_file(root.join(AUDIO)).unwrap();
        let item = finish_linked(&root, &kind, linked).unwrap().unwrap();
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert!(!root.join(TRASH_DIR).join(&item.id).exists());
        assert!(!root.join(AUDIO).exists());
    }

    /// A path that isn't there refuses before anything is published.
    #[test]
    fn linking_a_missing_file_refuses_and_leaves_nothing() {
        let (_dir, root) = journal();
        let kind = Fake::default();
        let refused = detach_linked(
            &root,
            &kind,
            unit(),
            Action::OriginalsRelease,
            web(),
            vec!["chronicle/20261108/phone/070000_300/gone.flac".into()],
            &[],
            None,
        );
        assert!(matches!(refused, Err(TrashError::Missing(_))));
        assert!(all_items(&root).unwrap().is_empty());
    }

    /// A temporary journal root, removed when dropped.
    pub(crate) mod tempfile_dir {
        use std::path::{Path, PathBuf};

        pub struct Dir(PathBuf);

        impl Dir {
            pub fn new() -> Self {
                let mut bytes = [0_u8; 8];
                getrandom::fill(&mut bytes).unwrap();
                let name: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
                let path = std::env::temp_dir().join(format!("solstone-trash-test-{name}"));
                std::fs::create_dir_all(&path).unwrap();
                Self(path.canonicalize().unwrap())
            }

            pub fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    /// A kind that counts its erase hook, and can fail it.
    #[derive(Default)]
    struct Erasing {
        hold: std::cell::Cell<u32>,
        erased: std::cell::Cell<u32>,
        fails: bool,
    }

    impl Kind for Erasing {
        fn handles(&self, unit: &Unit) -> bool {
            matches!(unit, Unit::Entity)
        }
        fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
            Ok(Box::new(Free(&self.hold)))
        }
        fn present(&self, journal: &Path, path: &str) -> bool {
            journal.join(path).exists()
        }
        fn references(&self, _: &Path, _: &Item, _: Change, _: &[String]) -> Result<(), String> {
            Ok(())
        }
        fn erasing(&self, _: &Path, _: &Item) -> Result<(), String> {
            self.erased.set(self.erased.get() + 1);
            if self.fails {
                Err("broken".into())
            } else {
                Ok(())
            }
        }
    }

    fn trashed_person(root: &Path, kind: &dyn Kind) -> Item {
        fs::create_dir_all(root.join("entities/alice")).unwrap();
        fs::write(root.join("entities/alice/entity.json"), b"{}").unwrap();
        detach(
            root,
            kind,
            Unit::Entity,
            Action::EntityDelete,
            web(),
            vec!["entities/alice".into()],
        )
        .unwrap()
    }

    /// Erase now and the timer both let the kind go of what it left first.
    #[test]
    fn every_erase_runs_its_kinds_erase_hook_once() {
        let (_dir, root) = journal();
        let kind = Erasing::default();
        let item = trashed_person(&root, &kind);
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert_eq!(kind.erased.get(), 1);
        assert!(list(&root).unwrap().is_empty());

        let item = trashed_person(&root, &kind);
        let due = item.erase_at().unwrap() + SignedDuration::from_hours(1);
        sweep(&root, &[&kind], due);
        assert_eq!(kind.erased.get(), 2);
        assert!(list(&root).unwrap().is_empty());
    }

    /// An erase given no kind for the item leaves it erasing, its files kept,
    /// and the sweep finishes it with the hook.
    #[test]
    fn an_erase_without_its_kind_is_left_for_the_sweep() {
        let (_dir, root) = journal();
        let kind = Erasing::default();
        let item = trashed_person(&root, &kind);
        let other = Fake::default();
        assert!(erase(&root, &[&other], &item.id, Action::Erase, web()).is_err());
        assert_eq!(
            read_item(&root, &item.id).unwrap().unwrap().state,
            State::Erasing
        );
        assert!(trash_root(&root).join(&item.id).join(FILES_DIR).exists());
        sweep(&root, &[&kind], Timestamp::now());
        assert_eq!(kind.erased.get(), 1);
        assert!(read_item(&root, &item.id).unwrap().is_none());
    }

    /// A hook that fails never keeps the owner's erase from happening.
    #[test]
    fn a_failing_erase_hook_still_erases() {
        let (_dir, root) = journal();
        let kind = Erasing {
            fails: true,
            ..Erasing::default()
        };
        let item = trashed_person(&root, &kind);
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert_eq!(kind.erased.get(), 1);
        assert!(read_item(&root, &item.id).unwrap().is_none());
    }

    #[test]
    fn permanent_erase_advances_erasure_epoch_while_trash_and_recover_do_not() {
        let (_dir, root) = journal();
        let kind = Erasing::default();
        let initial = read_erasure_epoch(&root).unwrap();
        assert_eq!(initial.epoch, 0);

        let item = trashed_person(&root, &kind);
        assert_eq!(read_erasure_epoch(&root).unwrap(), initial);

        attach(&root, &[&kind], &item.id, Action::Recover, web()).unwrap();
        assert_eq!(read_erasure_epoch(&root).unwrap(), initial);

        let item = trashed_person(&root, &kind);
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        let after_erase = read_erasure_epoch(&root).unwrap();
        assert_eq!(after_erase.epoch, 1);
        assert!(!after_erase.token.is_empty());

        let item = trashed_person(&root, &kind);
        let due = item.erase_at().unwrap() + SignedDuration::from_hours(1);
        sweep(&root, &[&kind], due);
        let after_sweep = read_erasure_epoch(&root).unwrap();
        assert_eq!(after_sweep.epoch, 2);
        assert_ne!(after_sweep.token, after_erase.token);
    }

    #[test]
    fn permanent_erase_fails_before_removing_files_when_epoch_bump_fails() {
        let (_dir, root) = journal();
        let kind = Erasing::default();
        let item = trashed_person(&root, &kind);
        let files_dir = trash_root(&root).join(&item.id).join(FILES_DIR);
        assert!(files_dir.exists());

        // Block health/trash-erasure-epoch.json creation by placing a regular file at health.
        let health = root.join("health");
        if health.is_dir() {
            std::fs::remove_dir_all(&health).unwrap();
        }
        std::fs::write(&health, b"not-a-directory").unwrap();

        let err = erase(&root, &[&kind], &item.id, Action::Erase, web())
            .expect_err("erase must fail if erasure epoch cannot advance");
        assert!(matches!(err, TrashError::Io(_)));
        assert!(
            files_dir.exists(),
            "trashed files must NOT be unlinked before erasure epoch advances"
        );
        assert_eq!(
            read_item(&root, &item.id).unwrap().unwrap().state,
            State::Trashed,
            "failed epoch advance must fail closed before publishing State::Erasing"
        );
        assert!(read_erasure_epoch(&root).is_err());

        // Once health/ is restored as a directory, retrying erase succeeds and settles cleanly.
        std::fs::remove_file(&health).unwrap();
        erase(&root, &[&kind], &item.id, Action::Erase, web()).unwrap();
        assert!(read_item(&root, &item.id).unwrap().is_none());
        let after_first = read_erasure_epoch(&root).unwrap();
        assert_eq!(after_first.epoch, 1);
        assert!(!after_first.erasing);

        // A pre-existing State::Erasing item recovered by sweep also fails closed when
        // health/ is blocked, and succeeds once health/ is restored.
        let item2 = trashed_person(&root, &kind);
        let files_dir2 = trash_root(&root).join(&item2.id).join(FILES_DIR);
        let mut marked = read_item(&root, &item2.id).unwrap().unwrap();
        marked.state = State::Erasing;
        publish(&root, &marked).unwrap();
        std::fs::remove_dir_all(&health).unwrap();
        std::fs::write(&health, b"not-a-directory").unwrap();
        let swept_blocked = sweep(&root, &[&kind], Timestamp::now());
        assert!(!swept_blocked.failed.is_empty());
        assert!(files_dir2.exists());

        std::fs::remove_file(&health).unwrap();
        sweep(&root, &[&kind], Timestamp::now());
        assert!(read_item(&root, &item2.id).unwrap().is_none());
        let after_second = read_erasure_epoch(&root).unwrap();
        assert_eq!(after_second.epoch, 1);
        assert_ne!(after_second.token, after_first.token);
        assert!(!after_second.erasing);
    }

    #[test]
    fn permanent_erase_advances_epoch_and_marks_erasing_before_kind_hook_runs() {
        use std::cell::Cell;
        struct InspectEpochKind {
            hold: Cell<u32>,
            observed_epoch: Cell<Option<ErasureEpoch>>,
        }
        impl Kind for InspectEpochKind {
            fn handles(&self, unit: &Unit) -> bool {
                matches!(unit, Unit::Entity)
            }
            fn hold<'a>(&'a self, _: &Path, _: &Item) -> Result<Box<dyn Hold + 'a>, String> {
                Ok(Box::new(Free(&self.hold)))
            }
            fn present(&self, journal: &Path, path: &str) -> bool {
                journal.join(path).exists()
            }
            fn references(
                &self,
                _: &Path,
                _: &Item,
                _: Change,
                _: &[String],
            ) -> Result<(), String> {
                Ok(())
            }
            fn erasing(&self, journal: &Path, _item: &Item) -> Result<(), String> {
                self.observed_epoch
                    .set(Some(read_erasure_epoch(journal).unwrap()));
                Ok(())
            }
        }
        let (_dir, root) = journal();
        let seed_kind = Erasing::default();
        let item = trashed_person(&root, &seed_kind);
        let inspect = InspectEpochKind {
            hold: Cell::new(0),
            observed_epoch: Cell::new(None),
        };
        erase(&root, &[&inspect], &item.id, Action::Erase, web()).unwrap();
        let during_hook = inspect
            .observed_epoch
            .take()
            .expect("Kind::erasing must run");
        assert_eq!(during_hook.epoch, 1);
        assert!(
            during_hook.erasing,
            "erasing flag must already be true before Kind::erasing runs"
        );
        let settled = read_erasure_epoch(&root).unwrap();
        assert_eq!(settled.epoch, 1);
        assert_eq!(settled.token, during_hook.token);
        assert!(!settled.erasing);
    }
}
