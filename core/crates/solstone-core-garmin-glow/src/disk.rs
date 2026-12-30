// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Every change on disk. Nothing here returns before what it wrote would outlast a power cut, and
//! nothing is moved away or removed before every name in the inbox would.

use std::{
    cell::RefCell,
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

/// What is about to happen, so that a test can stop there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Folder(PathBuf),
    Write(PathBuf),
    Flush(PathBuf),
    /// From, and to.
    Move(PathBuf, PathBuf),
    Remove(PathBuf),
}

/// One at a time, whichever thread asks and whichever inbox it is. It holds the inboxes that are on
/// disk with every name in their folders. A flush that failed takes one out, and so does a new start
/// of the app, which may have been stopped before a flush.
static SETTLED: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// The app starts anew.
#[cfg(test)]
pub fn forget(root: &Path) {
    Disk::new(root, &|_| Ok(()))
        .settled
        .borrow_mut()
        .remove(root);
}

pub struct Disk<'a> {
    step: &'a dyn Fn(Step) -> io::Result<()>,
    root: &'a Path,
    settled: RefCell<MutexGuard<'static, BTreeSet<PathBuf>>>,
}

pub fn above(path: &Path) -> &Path {
    path.parent().expect("a path inside the inbox")
}

/// `None` when there is nothing there.
pub fn some<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// What a folder holds, in order. Nothing when it isn't there.
pub fn list(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = match some(fs::read_dir(folder))? {
        Some(entries) => entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()?,
        None => Vec::new(),
    };
    found.sort();
    Ok(found)
}

/// What a folder lists. Elsewhere it can't be opened, and no phone app runs there.
#[cfg(unix)]
fn sync(folder: &Path) -> io::Result<()> {
    File::open(folder)?.sync_all()
}
#[cfg(not(unix))]
fn sync(_folder: &Path) -> io::Result<()> {
    Ok(())
}

impl<'a> Disk<'a> {
    pub fn new(root: &'a Path, step: &'a dyn Fn(Step) -> io::Result<()>) -> Self {
        // A panic can't come between a name and its flush, so what is held here is still right.
        let settled = SETTLED.lock().unwrap_or_else(|panicked| {
            SETTLED.clear_poison();
            panicked.into_inner()
        });
        Self {
            step,
            root,
            settled: RefCell::new(settled),
        }
    }

    fn flush(&self, folder: &Path) -> io::Result<()> {
        let flushed = (self.step)(Step::Flush(folder.to_owned())).and_then(|()| sync(folder));
        if flushed.is_err() {
            self.settled.borrow_mut().remove(self.root);
        }
        flushed
    }

    /// Makes up for every flush that may be missing. Costs nothing when none is.
    pub fn settle(&self) -> io::Result<()> {
        if self.settled.borrow().contains(self.root) {
            return Ok(());
        }
        self.flush(above(self.root))?;
        self.flush_all(self.root)?;
        self.settled.borrow_mut().insert(self.root.to_owned());
        Ok(())
    }

    fn flush_all(&self, folder: &Path) -> io::Result<()> {
        self.flush(folder)?;
        let mut found = list(folder)?;
        // Things move out of `garmin`. On disk where they went, before they are gone from there.
        found.sort_by_key(|path| path.ends_with("garmin"));
        for path in found {
            if path.is_dir() {
                self.flush_all(&path)?;
            }
        }
        Ok(())
    }

    /// A new folder can be lost with all it holds until the one above it is on disk too.
    fn folder(&self, path: &Path) -> io::Result<()> {
        if path.is_dir() {
            return Ok(());
        }
        self.folder(above(path))?;
        (self.step)(Step::Folder(path.to_owned()))?;
        fs::create_dir(path)?;
        self.flush(above(path))
    }

    pub fn put(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.folder(above(path))?;
        let mut temp = path.as_os_str().to_owned();
        temp.push(".tmp");
        let temp = PathBuf::from(temp);
        (self.step)(Step::Write(temp.clone()))?;
        let mut file = File::create(&temp)?;
        file.write_all(bytes)?;
        (self.step)(Step::Flush(temp.clone()))?;
        file.sync_all()?; // through this handle: Windows flushes no other
        drop(file);
        self.rename(&temp, path)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        (self.step)(Step::Move(from.to_owned(), to.to_owned()))?;
        fs::rename(from, to)?;
        self.flush(above(to))
    }

    pub fn shift(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.settle()?;
        self.folder(above(to))?;
        self.rename(from, to)?;
        self.flush(above(from))
    }

    pub fn drop(&self, path: &Path) -> io::Result<()> {
        let Some(found) = some(fs::symlink_metadata(path))? else {
            return Ok(());
        };
        self.settle()?;
        (self.step)(Step::Remove(path.to_owned()))?;
        if found.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        }
    }
}
