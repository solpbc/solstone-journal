// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an erase leaves for the backup: the first half of the saved list.
//!
//! When the owner chose to also remove an erased thing from their backups, the
//! trash writes one entry for it here before unlinking anything: its paths in
//! the journal, where it sat in the trash, when its move began and when it
//! settled, and which backup destination was set up. The journal's backup
//! drains these entries when it can (the local erase never waits). The folder
//! is a local obligation, never copied or restored with the journal.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use solstone_core_journal_io::AtomicWriteOptions;
use solstone_core_journal_io::atomic::atomic_replace;
use solstone_core_journal_io::entry::sync_dir;
use solstone_core_removals::{Surface, Unit};
use solstone_core_time::{Precision, utc_z};

use crate::{FILES_DIR, Item, TRASH_DIR, TrashError};

/// The folder, relative to the journal.
pub const DIR: &str = "health/backup-erase";

/// The entry format this build writes.
pub const SCHEMA: u32 = 1;

/// The name of the marker a kind's detach leaves where the thing was, and the
/// key in it that names the item.
pub const MARKER_NAME: &str = "tombstone.json";
pub const MARKER_KEY: &str = "cid";

/// Where a restore sets aside what it can't place, each in a folder of its own.
/// An erase takes the folders that hold what it erases.
const SET_ASIDE_IN: &str = "health/offload";

/// What each of their names is kept under with the item.
const KEPT_PREFIX: &str = "set-aside.";

/// One erased thing, still to leave the backups.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Entry {
    pub schema: u32,
    /// The trash item it was.
    pub id: String,
    pub unit: Unit,
    /// Where the owner erased it, for the removal history.
    #[serde(flatten)]
    pub surface: Surface,
    /// Its journal-relative paths where it was.
    pub paths: Vec<String>,
    /// Where it sat in the trash, relative to the journal.
    pub trash_path: String,
    /// When its move to the trash began, and when it settled there, if known.
    pub trashed_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settled_at: Option<String>,
    /// When it was erased here.
    pub erased_at: String,
    /// The backup destination set up when it was erased. An entry drains only
    /// to that one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// The names of the folders a restore had set copies of it aside in, which
    /// the erase took too. A backup made since the restore holds them there.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub set_aside: BTreeSet<String>,
}

impl Entry {
    /// The moment a backup holds it only in the trash or by its marker: when it
    /// settled, else when its move began.
    pub fn settled(&self) -> &str {
        self.settled_at.as_deref().unwrap_or(&self.trashed_at)
    }
}

fn dir(journal: &Path) -> PathBuf {
    journal.join(DIR)
}

fn entry_path(journal: &Path, id: &str) -> Result<PathBuf, TrashError> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(TrashError::Io(format!("trash item id {id:?}")));
    }
    Ok(dir(journal).join(format!("{id}.json")))
}

/// Whether backup is set up on this journal: on, paused or unreachable.
pub fn backups_on(journal: &Path) -> bool {
    backups_on_checked(journal).unwrap_or(false)
}

/// [`backups_on`], with a configuration that can't be read as an error: an
/// erase the owner chose to take from the backups never goes ahead on a guess.
pub fn backups_on_checked(journal: &Path) -> Result<bool, TrashError> {
    let read = solstone_core_journal_config::read_journal_config(journal).map_err(|error| {
        TrashError::Io(format!("the journal's settings can't be read: {error}"))
    })?;
    Ok(read
        .config
        .and_then(|config| {
            config
                .get("backup")
                .and_then(|backup| backup.get("enabled"))
                .and_then(serde_json::Value::as_bool)
        })
        .unwrap_or(false))
}

/// Write `item`'s entry, durably. Safe to repeat: a resumed erase leaves what
/// the entry says, and adds only the set-aside folders it took since.
pub(crate) fn write(journal: &Path, item: &Item) -> Result<(), TrashError> {
    let path = entry_path(journal, &item.id)?;
    let saved = read(&path, &item.id);
    if saved.is_none() && crate::path_lexists(&path)? {
        // It may be for another backup than the one set up now, so nothing is
        // asked of that one in its place. It stays as it is, and the backup
        // half says there is one it can't read.
        log::warn!(
            "trash item {}: what to remove from the backups can't be read",
            item.id
        );
        return Ok(());
    }
    let mut entry = match &saved {
        Some(entry) => entry.clone(),
        None => Entry {
            schema: SCHEMA,
            id: item.id.clone(),
            unit: item.unit.clone(),
            surface: item
                .pending
                .as_ref()
                .map_or(crate::timer_surface(), |pending| pending.surface),
            paths: item.paths.clone(),
            trash_path: format!("{TRASH_DIR}/{}", item.id),
            trashed_at: item.trashed_at.clone(),
            settled_at: item.settled_at.clone(),
            erased_at: utc_z(Timestamp::now(), Precision::Millis),
            // Which backup it drains to. One that can't be read stops the erase,
            // for the sweep to try again, rather than leave an entry bound to none.
            destination: solstone_core_backup::destination_identity(journal).map_err(|error| {
                TrashError::Io(format!("the backup set up can't be read: {error}"))
            })?,
            set_aside: BTreeSet::new(),
        },
    };
    entry.set_aside.extend(taken(journal, item)?);
    keep_with_item(journal, item, &mut entry);
    if saved.as_ref() == Some(&entry) {
        return Ok(());
    }
    std::fs::create_dir_all(dir(journal)).map_err(|error| TrashError::Io(error.to_string()))?;
    let bytes =
        serde_json::to_vec_pretty(&entry).map_err(|error| TrashError::Io(error.to_string()))?;
    atomic_replace(&path, &bytes, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(|error| TrashError::Io(error.to_string()))?;
    sync_dir(journal, DIR).map_err(|error| TrashError::Io(error.to_string()))
}

/// The set-aside folders `item`'s erase has taken, by name.
fn taken(journal: &Path, item: &Item) -> Result<BTreeSet<String>, TrashError> {
    names_in(&crate::trash_root(journal).join(crate::displaced_rel(&item.id, SET_ASIDE_IN)))
        .map_err(|error| TrashError::Io(error.to_string()))
}

/// Keep those names with the item too, each with the backup it was saved for,
/// and add the ones kept before for this same backup. The entry is dropped when
/// another backup is set up, and the folders are gone before the item is.
/// Nothing waits for this: without it, a backup may be said to still hold a copy.
fn keep_with_item(journal: &Path, item: &Item, entry: &mut Entry) {
    let backup = entry.destination.as_deref().unwrap_or_default().as_bytes();
    let warn = |what: &str, error: &dyn std::fmt::Display| {
        log::warn!("trash item {}: {what} isn't kept with it: {error}", item.id);
    };
    for name in &entry.set_aside {
        // One entry for each name, since what is kept is written only once.
        if let Err(error) = crate::keep(journal, &item.id, &format!("{KEPT_PREFIX}{name}"), backup)
        {
            warn(name, &error);
        }
    }
    let kept = crate::trash_root(journal)
        .join(&item.id)
        .join(crate::KEPT_DIR);
    let names = names_in(&kept).unwrap_or_else(|error| {
        warn("a set-aside copy", &error);
        BTreeSet::new()
    });
    for kept in names {
        if let Some(name) = kept.strip_prefix(KEPT_PREFIX)
            && crate::kept(journal, &item.id, &kept)
                .is_ok_and(|saved| saved.as_deref() == Some(backup))
        {
            entry.set_aside.insert(name.to_owned());
        }
    }
}

/// The items that still sit in the trash, by their folders. A backup's copy of
/// one of them isn't an earlier copy that an erase of something else may take.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct InTrash {
    pub ids: Vec<String>,
    /// Those of them with no record that says what they are.
    pub unread: Vec<String>,
}

/// Every item still in the trash, one whose record can't be read too. A folder
/// with neither a record nor files holds nothing: a detach stopped before its
/// first move, or an erase after its last. A trash that can't be listed is an
/// error, never an empty one.
pub fn in_trash(journal: &Path) -> Result<InTrash, TrashError> {
    let mut found = InTrash::default();
    let root = crate::trash_root(journal);
    for id in names_in(&root).map_err(|error| TrashError::Io(error.to_string()))? {
        let folder = root.join(&id);
        if !crate::valid_id(&id)
            || std::fs::symlink_metadata(&folder).is_ok_and(|entry| !entry.is_dir())
        {
            continue;
        }
        match crate::read_item(journal, &id) {
            Ok(Some(_)) => {}
            Ok(None) if names_in(&folder.join(FILES_DIR)).is_ok_and(|files| files.is_empty()) => {
                continue;
            }
            _ => found.unread.push(id.clone()),
        }
        found.ids.push(id);
    }
    Ok(found)
}

/// Where a backup of the journal has what item `id` held at `path`, relative to
/// the journal.
pub fn path_in_trash(id: &str, path: &str) -> String {
    format!("{TRASH_DIR}/{id}/{FILES_DIR}/{path}")
}

/// The search pattern for `place`, itself one, in any item: among what it moved
/// or what it set aside.
pub fn pattern_in_trash(place: &str) -> String {
    format!("{TRASH_DIR}/*/*/{place}")
}

/// The names in a folder, or none when it isn't there.
fn names_in(folder: &Path) -> std::io::Result<BTreeSet<String>> {
    match std::fs::read_dir(folder) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        listing => listing?
            .map(|found| Ok(found?.file_name().to_string_lossy().into_owned()))
            .collect(),
    }
}

/// The entry at `path`, when it can be read and is this item's.
fn read(path: &Path, id: &str) -> Option<Entry> {
    serde_json::from_slice::<Entry>(&std::fs::read(path).ok()?)
        .ok()
        .filter(|entry| entry.id == id && entry.schema == SCHEMA)
}

/// Every entry still to drain, oldest first. One that can't be read is named
/// in the second list and left in place.
pub fn pending(journal: &Path) -> (Vec<Entry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut unreadable = Vec::new();
    let listing = match std::fs::read_dir(dir(journal)) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (entries, unreadable);
        }
        // A folder that can't be listed is not an empty one.
        Err(_) => return (entries, vec![DIR.to_owned()]),
    };
    for found in listing {
        let Ok(found) = found else {
            unreadable.push(DIR.to_owned());
            continue;
        };
        let name = found.file_name().to_string_lossy().into_owned();
        let Some(id) = name.strip_suffix(".json") else {
            continue;
        };
        // The runner's own files sit beside the entries.
        if RUNNER_FILES.contains(&name.as_str()) {
            continue;
        }
        match read(&found.path(), id) {
            Some(entry) => entries.push(entry),
            None => unreadable.push(name),
        }
    }
    entries.sort_by(|a, b| a.erased_at.cmp(&b.erased_at).then(a.id.cmp(&b.id)));
    (entries, unreadable)
}

/// Files the backup-erase runner keeps beside the entries; not entries.
pub const RUNNER_FILES: &[&str] = &["status.json", "pieces.json", "request.json"];

/// Retire an entry once its outcome is recorded.
pub fn retire(journal: &Path, id: &str) -> Result<(), TrashError> {
    match std::fs::remove_file(entry_path(journal, id)?) {
        Ok(()) => sync_dir(journal, DIR).map_err(|error| TrashError::Io(error.to_string())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(TrashError::Io(error.to_string())),
    }
}
