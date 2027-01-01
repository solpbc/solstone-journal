// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Saved bundles in the trash. What's sealed in one is on the owner's drives,
//! which the trash never touches: it moves the journal's own record of it, and
//! says when that was erased. The bundles' own code removes the rest.

use std::fs::{self, DirBuilder, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use solstone_core_journal_io::lease::{
    DEFAULT_LEASE_MODE, FileLease, LeaseOptions, acquire_file_lease,
};
use solstone_core_journal_io::removal::remove_contained_tree;
use solstone_core_removals::{Action, OperationId, Surface, Unit};
use solstone_core_trash::{
    Change, Chosen, Hold, Item, Kind, TrashError, detach_labelled, detach_reserved,
};

/// Whoever lists, saves or checks a bundle has this.
const LEASE: &str = "bundles/.workspace/lease";
/// The lease of whoever waits for that one.
const WANTED: &str = "bundles/.workspace/wanted";
/// A file that's being read, or a piece that's being sealed, can be finished.
const A_WHILE: LeaseOptions = LeaseOptions {
    attempts: 300,
    retry_max: Duration::from_secs(30),
    mode: DEFAULT_LEASE_MODE,
};
/// An empty file with a bundle's id for its name, once that was erased. It's
/// what the pieces on a drive wait for.
const ERASED: &str = "bundles/erased";
/// What was taken out of one to look at it, and the lease of whoever does that.
const TAKEN: &str = "bundles/.workspace/taken";
const TAKING: &str = "bundles/.workspace/taking";
/// What was made from a bundle to find things in it.
const SEARCH: &str = "indexer/bundles";
const PARTS: &str = "indexer/bundle-parts";

/// Why it isn't moved while a bundle is listed, saved or checked. The trash's
/// page has its own words for it.
pub const BUSY: &str = r#"{"code":"busy"}"#;

pub struct Bundles;

impl Bundles {
    /// Moves a saved bundle to the trash. `name` is its owner's own.
    pub fn trash(
        journal: &Path,
        id: &str,
        name: Option<String>,
        surface: Surface,
    ) -> Result<Item, TrashError> {
        if !is_id(id) {
            return Err(TrashError::Missing("bundle".to_owned()));
        }
        let unit = Unit::Bundle { id: id.to_owned() };
        let paths = vec![format!("bundles/{id}")];
        detach_labelled(
            journal,
            &Self,
            unit,
            Action::BundleDelete,
            surface,
            paths,
            name,
        )
    }
}

impl Bundles {
    /// The same as the item with an id that was written down before, and is used
    /// for nothing else. What a stop cut off goes on.
    pub fn trash_as(
        journal: &Path,
        id: &str,
        name: Option<String>,
        surface: Surface,
        item: &str,
    ) -> Result<Item, TrashError> {
        if !is_id(id) {
            return Err(TrashError::Missing("bundle".to_owned()));
        }
        let chosen = Chosen {
            unit: Unit::Bundle { id: id.to_owned() },
            paths: vec![format!("bundles/{id}")],
            label: name,
        };
        let operation = OperationId::recorded(item);
        let (kinds, action): ([&dyn Kind; 1], _) = ([&Self], Action::BundleDelete);
        detach_reserved(journal, &kinds, item, chosen, action, surface, &operation)
    }
}

fn is_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn id_of(unit: &Unit) -> Result<&str, String> {
    match unit {
        Unit::Bundle { id } if is_id(id) => Ok(id),
        _ => Err("this isn't a bundle".to_owned()),
    }
}

struct Leased {
    _lease: FileLease,
}

impl Hold for Leased {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

impl Kind for Bundles {
    fn handles(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Bundle { .. })
    }

    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        id_of(&item.unit)?;
        let lease = journal.join(LEASE);
        create_private(lease.parent().unwrap_or(journal)).map_err(|error| error.to_string())?;
        let acquire =
            |path, options| acquire_file_lease(path, options).map_err(|error| error.to_string());
        if let Some(lease) = acquire(lease.clone(), LeaseOptions::default())? {
            return Ok(Box::new(Leased { _lease: lease }));
        }
        // A large bundle can be worked on for days. Whoever does that sees that
        // somebody waits, and lets go for as long as this is held.
        let wanted = acquire(journal.join(WANTED), A_WHILE)?;
        match wanted.map(|_wanted| acquire(lease, A_WHILE)) {
            Some(Ok(Some(lease))) => Ok(Box::new(Leased { _lease: lease })),
            Some(Err(error)) => Err(error),
            None | Some(Ok(None)) => Err(BUSY.to_owned()),
        }
    }

    /// Whichever way it goes, it isn't erased. So a mark that's there is an old
    /// one, from a journal that was put back.
    fn check_move(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let (folder, id) = (journal.join(ERASED), id_of(&item.unit)?);
        match remove(&folder.join(id))? {
            // A power cut may not bring it back, with the bundle in the trash.
            true => sync_folder(&folder).map_err(|error| error.to_string()),
            false => Ok(()),
        }
    }

    fn present(&self, journal: &Path, path: &str) -> bool {
        fs::symlink_metadata(journal.join(path)).is_ok_and(|metadata| metadata.is_dir())
    }

    fn references(
        &self,
        journal: &Path,
        item: &Item,
        _: Change,
        _: &[String],
    ) -> Result<(), String> {
        forget(journal, id_of(&item.unit)?)?;
        // Half of one that a crash left doesn't say whose it is. Whoever writes
        // them has the lease, and that's held here.
        remove_all(&journal.join(PARTS), |name| name.starts_with('.'))
    }

    /// Nothing gets it back from here on. If the mark can't be written, the
    /// bundle isn't erased either, and the next sweep tries both again.
    fn prepare_erase(&self, journal: &Path, item: &Item) -> Result<(), String> {
        let id = id_of(&item.unit)?;
        // A search that was running when it moved can have left something.
        forget(journal, id)?;
        mark(&journal.join(ERASED), id).map_err(|error| error.to_string())
    }
}

/// Removes everything that was made from it. All of that can be made again.
fn forget(journal: &Path, id: &str) -> Result<(), String> {
    let made = |name: &str| name.split_once(['-', '.']).is_some_and(|(of, _)| of == id);
    for folder in [SEARCH, PARTS] {
        remove_all(&journal.join(folder), made)?;
    }
    clear_taken(journal)
}

fn remove_all(folder: &Path, which: impl Fn(&str) -> bool) -> Result<(), String> {
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries.map_err(|error| error.to_string())?,
    };
    for entry in entries {
        let name = entry.map_err(|error| error.to_string())?.file_name();
        if name.to_str().is_some_and(&which) {
            remove(&folder.join(name))?;
        }
    }
    Ok(())
}

/// A crash can leave a whole file there. Whoever's still at it does this too.
#[expect(
    clippy::disallowed_methods,
    reason = "system-internal: copies of files that a bundle has"
)]
fn clear_taken(journal: &Path) -> Result<(), String> {
    let taken = journal.join(TAKEN);
    if !fs::symlink_metadata(&taken).is_ok_and(|taken| taken.is_dir()) {
        return Ok(());
    }
    let lease = acquire_file_lease(journal.join(TAKING), LeaseOptions::default());
    match lease.map_err(|error| error.to_string())? {
        Some(_lease) => remove_contained_tree(journal, &taken).map_err(|error| error.to_string()),
        None => Ok(()),
    }
}

/// False when it wasn't there.
fn remove(file: &Path) -> Result<bool, String> {
    match fs::remove_file(file) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

fn mark(folder: &Path, id: &str) -> io::Result<()> {
    create_private(folder)?;
    let path: PathBuf = folder.join(id);
    let mut options = File::options();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.sync_all()?;
    sync_folder(folder)
}

/// Windows has no way to do that.
fn sync_folder(folder: &Path) -> io::Result<()> {
    #[cfg(unix)]
    File::open(folder)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = folder;
    Ok(())
}

fn create_private(folder: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}
