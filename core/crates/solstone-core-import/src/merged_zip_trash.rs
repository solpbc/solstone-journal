// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The ZIP uploaded for a journal merge, in the trash.
//!
//! A merge that finishes now deletes the ZIP it was given. Merges from before
//! that kept theirs, and it can still hold something the owner erased since.
//! Once per journal, [`trash_finished`] moves each such ZIP to the trash, with
//! the copies the import page made to preview it, as one item. The import
//! itself, its record and what it brought in stay where they are.
//!
//! Only a merge whose own record says it finished with nothing left out goes.
//! The item is stored as an import's, with [`MERGED_ZIP`] as its source, so
//! releases that don't know it can still read it and put it back.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::whole_journal_restore::{
    TargetUse, begin_target_use, whole_journal_restore_blocks,
};
use solstone_core_journal_io::{
    AtomicWriteOptions, FileLock, LockError, LockOptions, atomic_replace, hold_lock,
};
use solstone_core_removals::{Action, Policy, Surface, Unit};
use solstone_core_trash::{Change, Hold, Item, Kind, TrashError};

use crate::import_trash::{STILL_IMPORTING, import_label, is_import_id};
use crate::metadata::{AttemptHolder, ImportMetadata, attempt_holder};
use crate::projection::ProjectionStatus;

/// The source an item of this kind is stored under.
pub const MERGED_ZIP: &str = "journal_archive_zip";

/// What the pass has done, in `config/` because a journal put back from a
/// backup must remember it.
const NOTE: &str = "config/merged-zips.json";

/// One pass at a time.
const LOCK: &str = "health/locks/merged-zips";

/// The merge counters that say something in the ZIP wasn't brought in.
const LEFT_OUT: [&str; 2] = ["imports_skipped", "entity_links_skipped"];

/// Whether `unit` is the ZIP of a journal merge rather than an import.
pub fn is_merged_zip(unit: &Unit) -> bool {
    matches!(unit, Unit::Import { source, .. } if source == MERGED_ZIP)
}

/// Whether a merge's recorded summary says it left nothing out. One that
/// doesn't carry every counter doesn't say.
pub fn says_nothing_left_out(summary: &Value) -> bool {
    LEFT_OUT
        .iter()
        .all(|counter| summary.get(counter).and_then(Value::as_u64) == Some(0))
}

/// Where an import stands with the pass.
enum Standing {
    /// A merge that finished with nothing left out, and what is here of its
    /// ZIP: the upload and the page's copies.
    Finished(Vec<String>),
    /// A merge still running or waiting to.
    Running,
    /// Anything else, which keeps what it has.
    Stays,
}

/// An error is a record that couldn't be read just now, never one that is
/// missing or damaged: that one doesn't say, so its ZIP stays.
fn standing(journal: &Path, id: &str) -> io::Result<Standing> {
    let folder = journal.join("imports").join(id);
    let Some(record) = read(&folder.join("import.json"))?
        .and_then(|bytes| serde_json::from_slice::<ImportMetadata>(&bytes).ok())
    else {
        return Ok(Standing::Stays);
    };
    let word = |key: &str| record.get(key).and_then(Value::as_str);
    if word("source_type").or_else(|| word("source_hint")) != Some("journal_archive") {
        return Ok(Standing::Stays);
    }
    match crate::project_import_result(journal, id).status {
        ProjectionStatus::Running => return Ok(Standing::Running),
        ProjectionStatus::Success => {}
        ProjectionStatus::Unavailable => {
            for name in ["import.json", "imported.json", "manifest.json"] {
                read(&folder.join(name))?;
            }
            return Ok(Standing::Stays);
        }
        _ => return Ok(Standing::Stays),
    }
    if !record
        .get("merge_summary")
        .is_some_and(says_nothing_left_out)
    {
        return Ok(Standing::Stays);
    }
    Ok(Standing::Finished(zip_paths(journal, id, &record)?))
}

/// A file's bytes, or `None` when there is no such file.
fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// What is in the import's own folder of the ZIP it was given.
fn zip_paths(journal: &Path, id: &str, record: &ImportMetadata) -> io::Result<Vec<String>> {
    let folder = journal.join("imports").join(id);
    let mut paths = Vec::new();
    if let Some(name) = uploaded_name(record, id)
        && is_file(&folder.join(name))?
    {
        paths.push(format!("imports/{id}/{name}"));
    }
    for copy in crate::snapshot::preview_copies(&folder)? {
        if let Some(name) = copy.file_name().and_then(|name| name.to_str())
            && holds_anything(&copy)?
        {
            paths.push(format!("imports/{id}/{name}"));
        }
    }
    Ok(paths)
}

/// The upload's name, when the record says it was put in this import's folder.
/// The path is from wherever the journal was then, so only its end is used: a
/// file it names anywhere else is never looked at.
fn uploaded_name<'a>(record: &'a ImportMetadata, id: &str) -> Option<&'a str> {
    let (folder, name) = record
        .get("file_path")?
        .as_str()?
        .rsplit_once(['/', '\\'])?;
    format!("/{}", folder.replace('\\', "/"))
        .ends_with(&format!("/imports/{id}"))
        .then_some(name)
}

/// A regular file, never a link to one.
fn is_file(path: &Path) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn holds_anything(folder: &Path) -> io::Result<bool> {
    Ok(std::fs::read_dir(folder)?.next().transpose()?.is_some())
}

/// The trash's kind for the ZIP of a finished journal merge.
pub struct MergedZips;

impl MergedZips {
    fn trash(journal: &Path, id: &str, paths: Vec<String>) -> Result<Item, TrashError> {
        solstone_core_trash::detach_labelled(
            journal,
            &Self,
            Unit::Import {
                source: MERGED_ZIP.to_owned(),
                id: id.to_owned(),
            },
            Action::ImportDelete,
            Surface::Policy {
                policy: Policy::Trash,
            },
            paths,
            import_label(journal, id),
        )
    }
}

/// The import's folder held: no merge of it starts, ends or cleans up while
/// its ZIP moves.
struct ZipHold {
    _target: TargetUse,
    _import: FileLock,
}

impl Hold for ZipHold {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

impl Kind for MergedZips {
    fn handles(&self, unit: &Unit) -> bool {
        is_merged_zip(unit)
    }

    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        let Unit::Import { id, .. } = &item.unit else {
            return Err("this isn't a merged ZIP".to_owned());
        };
        let target = begin_target_use(journal).map_err(|error| error.to_string())?;
        // A merge holds its import's lock for as long as it runs.
        if attempt_holder(journal, id) == AttemptHolder::Held {
            return Err(STILL_IMPORTING.to_owned());
        }
        let import = crate::hold_import_lock(journal, id).map_err(|error| error.to_string())?;
        Ok(Box::new(ZipHold {
            _target: target,
            _import: import,
        }))
    }

    /// Read again under the hold, so a merge that ran again since keeps its ZIP.
    fn current_paths(
        &self,
        journal: &Path,
        unit: &Unit,
        _chosen: &[String],
    ) -> Option<Vec<String>> {
        let Unit::Import { id, .. } = unit else {
            return None;
        };
        Some(match standing(journal, id) {
            Ok(Standing::Finished(paths)) => paths,
            _ => Vec::new(),
        })
    }

    fn present(&self, journal: &Path, path: &str) -> bool {
        std::fs::symlink_metadata(journal.join(path)).is_ok()
    }

    fn references(
        &self,
        _journal: &Path,
        _item: &Item,
        _change: Change,
        _files: &[String],
    ) -> Result<(), String> {
        // Nothing reads an upload once its merge has finished.
        Ok(())
    }
}

/// What the pass has done so far.
#[derive(Debug, Default, Deserialize, Serialize)]
struct Note {
    /// Imports whose ZIP went to the trash. One the owner took back is theirs
    /// to keep, so none of these is ever moved again.
    #[serde(default)]
    moved: BTreeSet<String>,
    /// The import whose ZIP is about to move, written down first. Left here by a
    /// stop, on either side of the move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    moving: Option<String>,
    /// Every import was settled: the pass never runs again.
    #[serde(default)]
    done: bool,
}

impl Note {
    fn read(journal: &Path) -> Result<Self, String> {
        match read(&journal.join(NOTE)).map_err(|error| format!("{NOTE}: {error}"))? {
            Some(bytes) => {
                serde_json::from_slice(&bytes).map_err(|error| format!("{NOTE}: {error}"))
            }
            None => Ok(Self::default()),
        }
    }

    fn write(&self, journal: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        atomic_replace(
            journal.join(NOTE),
            &bytes,
            AtomicWriteOptions { mode: Some(0o600) },
        )
        .map_err(|error| format!("{NOTE}: {error}"))
    }
}

/// What one run of the pass did.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Passed {
    /// How many merges' ZIPs went to the trash.
    pub moved: usize,
    /// Imports it couldn't settle yet, and why. They are tried again.
    pub waiting: Vec<(String, String)>,
}

/// Move the ZIP of every merge that had already finished with nothing left out
/// to the trash. Runs until each import is settled, then never again.
///
/// An error means something it needed couldn't be read or written, and nothing
/// it couldn't judge was moved.
pub fn trash_finished(journal: &Path) -> Result<Passed, String> {
    let mut passed = Passed::default();
    if Note::read(journal)?.done {
        return Ok(passed);
    }
    // A journal still being restored hasn't got all its imports back yet.
    let _target = begin_target_use(journal).map_err(|error| error.to_string())?;
    let Some(ids) = import_ids(journal).map_err(|error| format!("imports: {error}"))? else {
        return Ok(passed);
    };
    // An hourly pass can come while the last one still runs: that one has it.
    let options = LockOptions {
        timeout: Duration::ZERO,
        ..LockOptions::default()
    };
    let _one_at_a_time = match hold_lock(journal.join(LOCK), options) {
        Ok(lock) => lock,
        Err(LockError::Timeout(_)) => return Ok(passed),
        Err(error) => return Err(format!("{LOCK}: {error}")),
    };
    let mut note = Note::read(journal)?;
    // One already in the trash, in any state, is the trash's to finish: a stop
    // part way must not become a second item for the same import.
    let in_trash: BTreeSet<String> = solstone_core_trash::holding(journal)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter_map(|item| match item.unit {
            Unit::Import { source, id } if source == MERGED_ZIP => Some(id),
            _ => None,
        })
        .collect();
    if let Some(id) = note.moving.take() {
        if in_trash.contains(&id) || was_trashed(journal, &id)? {
            note.moved.insert(id);
        }
        note.write(journal)?;
    }
    for id in ids {
        if note.moved.contains(&id) {
            continue;
        }
        if in_trash.contains(&id) {
            note.moved.insert(id);
            note.write(journal)?;
            continue;
        }
        let paths = match standing(journal, &id) {
            Ok(Standing::Finished(paths)) if !paths.is_empty() => paths,
            Ok(Standing::Finished(_) | Standing::Stays) => continue,
            Ok(Standing::Running) => {
                passed.waiting.push((id, STILL_IMPORTING.to_owned()));
                continue;
            }
            Err(error) => {
                passed.waiting.push((id, error.to_string()));
                continue;
            }
        };
        // Written down first: the owner can take it back as soon as it's in
        // the trash, and the next pass must not undo that.
        note.moving = Some(id.clone());
        note.write(journal)?;
        let moved = MergedZips::trash(journal, &id, paths);
        note.moving = None;
        match moved {
            // The trash's sweep finishes one stopped part way.
            Ok(_) | Err(TrashError::Unfinished(_)) => {
                passed.moved += 1;
                note.moved.insert(id);
            }
            // Nothing of it moved.
            Err(error) => passed.waiting.push((id, error.to_string())),
        }
        note.write(journal)?;
    }
    if passed.waiting.is_empty() && !whole_journal_restore_blocks(journal) {
        note.done = true;
        note.write(journal)?;
    }
    Ok(passed)
}

/// Whether the removal history has this import's ZIP going to the trash. One
/// that can't all be read may have.
fn was_trashed(journal: &Path, id: &str) -> Result<bool, String> {
    let history =
        solstone_core_removals::history(journal, usize::MAX).map_err(|error| error.to_string())?;
    Ok(history.total > history.entries.len()
        || history.entries.iter().any(|entry| {
            matches!(&entry.unit, Unit::Import { source, id: of } if source == MERGED_ZIP && of == id)
        }))
}

/// Every import's id, in order. `None` when the journal has never had one.
fn import_ids(journal: &Path) -> io::Result<Option<Vec<String>>> {
    let entries = match std::fs::read_dir(journal.join("imports")) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut ids = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir()
            && let Some(id) = entry.file_name().to_str().filter(|name| is_import_id(name))
        {
            ids.push(id.to_owned());
        }
    }
    ids.sort();
    Ok(Some(ids))
}

#[cfg(test)]
#[path = "merged_zip_trash_tests.rs"]
mod tests;
