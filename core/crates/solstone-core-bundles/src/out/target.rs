// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Our folder in one of the owner's. Nothing outside of it is ever opened for
//! writing, and whatever is in it is ours.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirBuilder, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use super::log::{Line, Log, NotOut, State};
use super::names::{Names, Node, Takes, nodes};
use crate::disk::{self, Disks, Step, from_drive};
use crate::meter::hex;
use crate::recover::private_options;
use crate::workspace::{is_folder, is_for_now, isnt_there};

/// By this file we know that it's our folder.
const ID: &str = "id";
/// For finding out what the disk can do.
const TRY: &str = "try";
/// What comes out, until it gets its name.
pub(crate) const INSIDE: &str = "files";
/// This many names are kept at a time, when it's looked what's there.
const MOST_LISTED: usize = 200_000;

/// Why something couldn't be done there.
#[derive(Debug)]
pub(crate) enum Wrong {
    /// It's only this one. The next can be fine.
    Not(NotOut),
    /// Our folder isn't there.
    Gone,
    Full,
    /// Nothing can be written there, and nobody knows why.
    Failed,
    /// It's about the computer right now, or somebody wants this to end.
    Now(io::Error),
    /// It's about the journal's own record.
    Own(io::Error),
}

pub(crate) struct Target<'a> {
    pub(crate) disks: &'a dyn Disks,
    /// The owner's folder.
    pub(crate) around: PathBuf,
    /// Ours.
    pub(crate) folder: PathBuf,
    id: String,
    /// The folders that are known to be there.
    known: HashSet<PathBuf>,
    /// The names in them, as the disk has them, for as long as a piece takes.
    listed: HashMap<PathBuf, HashSet<Vec<u8>>>,
    /// The longest file that the disk takes, when it wouldn't say so itself.
    longest: Option<u64>,
    written: Written,
}

/// Where something goes, and its own record.
pub(crate) struct Into<'i> {
    pub(crate) top: &'i Path,
    pub(crate) names: &'i mut Names,
    pub(crate) log: &'i mut Log,
    pub(crate) state: &'i mut State,
}

impl<'a> Target<'a> {
    pub(crate) fn new(disks: &'a dyn Disks, around: &Path, name: &OsStr, id: &str) -> Self {
        Self {
            disks,
            around: around.to_path_buf(),
            folder: around.join(name),
            id: id.to_owned(),
            known: HashSet::new(),
            listed: HashMap::new(),
            longest: None,
            written: Written::default(),
        }
    }

    /// Long enough that no disk keeps it with the name, where the computer would
    /// remember it after the disk is gone.
    fn mark(&self) -> String {
        format!("{}\n", self.id).repeat(256)
    }

    /// Whether our folder is there. That's asked of the disk itself.
    pub(crate) fn is_ours(&self) -> bool {
        let mark = self.mark();
        let mut there = Vec::new();
        let read = from_drive(&self.folder.join(ID))
            .and_then(|file| file.take(mark.len() as u64 + 1).read_to_end(&mut there));
        read.is_ok() && there == mark.as_bytes()
    }

    /// Whether it's one that we only just made, or had almost removed.
    fn has_nothing(&self) -> bool {
        let names = match is_folder(&self.folder) {
            true => list(&self.folder).ok(),
            false => None,
        };
        let is_ours = |name: &OsString| name == ID || name == TRY;
        let is_half = || {
            let there = fs::read(self.folder.join(ID)).ok();
            there.is_some_and(|there| self.mark().as_bytes().starts_with(&there))
        };
        names.is_some_and(|names| names.is_empty() || names.iter().all(is_ours) && is_half())
    }

    pub(crate) fn step(&self, step: Step, path: &Path) -> Result<(), Wrong> {
        self.disks
            .step(step, path)
            .map_err(|error| self.wrong(error))
    }

    /// Makes the folder, and the file by which we know it. False when somebody
    /// else has that name.
    pub(crate) fn make(&self) -> io::Result<bool> {
        self.disks.step(Step::Make, &self.folder)?;
        match make_private(&self.folder) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if !self.has_nothing() {
                    return Ok(false);
                }
            }
            made => made?,
        }
        let id = self.folder.join(ID);
        self.disks.step(Step::Make, &id)?;
        let mut options = private_options();
        let mut file = options.create(true).truncate(true).open(id)?;
        file.write_all(self.mark().as_bytes())?;
        file.sync_all()?;
        disk::sync_folder(&self.folder)?;
        disk::sync_folder(&self.around)?;
        Ok(true)
    }

    /// Finds out what the disk does with some names.
    pub(crate) fn try_it(&self) -> io::Result<Takes> {
        let folder = self.folder.join(TRY);
        if folder.exists() {
            self.remove_all(&folder)?;
        }
        self.disks.step(Step::Make, &folder)?;
        make_private(&folder)?;
        let makes = |name: &str| {
            let path = folder.join(name);
            self.disks.step(Step::Make, &path)?;
            private_options().create_new(true).open(path)
        };
        let odd = "a:b?";
        let any_name = match makes(odd) {
            Ok(_) => list(&folder)?.iter().any(|name| name == odd),
            // That's about the name only when nothing else is wrong.
            Err(error) if error.kind() == io::ErrorKind::StorageFull || is_for_now(&error) => {
                return Err(error);
            }
            Err(_) => false,
        };
        makes("\u{e9}")?;
        let one_accent = !isnt_there(&folder.join("e\u{301}"));
        self.remove_all(&folder)?;
        Ok(Takes {
            any_name,
            one_accent,
        })
    }

    fn remove_all(&self, path: &Path) -> io::Result<()> {
        self.disks.step(Step::Make, path)?;
        disk::remove_tree(&self.around, path)
    }

    /// Removes our folder. What we know it by goes last.
    pub(crate) fn clear(&self) -> Result<(), Wrong> {
        if isnt_there(&self.folder) {
            return Ok(());
        }
        if !self.is_ours() && !self.has_nothing() {
            return Err(Wrong::Gone);
        }
        let clear = || {
            for name in list(&self.folder)? {
                let path = self.folder.join(&name);
                if name == ID {
                    continue;
                }
                match is_folder(&path) {
                    true => self.remove_all(&path)?,
                    false => {
                        self.disks.step(Step::Make, &path)?;
                        disk::remove(&path)?;
                    }
                }
            }
            let id = self.folder.join(ID);
            self.disks.step(Step::Make, &id)?;
            disk::remove(&id)?;
            self.disks.step(Step::Make, &self.folder)?;
            disk::remove_folder(&self.folder)?;
            disk::sync_folder(&self.around)
        };
        clear().map_err(|error| self.wrong(error))
    }

    /// What an error there means. It's asked right when it happens, because
    /// nobody can work it out later.
    pub(crate) fn wrong(&self, error: io::Error) -> Wrong {
        use io::ErrorKind::{FileTooLarge, QuotaExceeded, StorageFull};
        if is_for_now(&error) {
            return Wrong::Now(error);
        }
        if !self.is_ours() {
            return Wrong::Gone;
        }
        match error.kind() {
            StorageFull | QuotaExceeded => Wrong::Full,
            FileTooLarge => Wrong::Not(NotOut::TooLargeThere),
            _ => match self.takes_anything() {
                Ok(()) => Wrong::Not(NotOut::CannotWriteThere),
                Err(error) if matches!(error.kind(), StorageFull | QuotaExceeded) => Wrong::Full,
                Err(_) => Wrong::Failed,
            },
        }
    }

    fn takes_anything(&self) -> io::Result<()> {
        let path = self.folder.join(TRY);
        let mut file = private_options().create(true).truncate(true).open(&path)?;
        file.write_all(b"a")?;
        file.sync_all()?;
        disk::remove(&path).map(drop)
    }

    /// From here on, whatever is written is made safe together. All of it goes
    /// into `top`.
    pub(crate) fn begin(&mut self, top: &Path) -> Result<(), Wrong> {
        self.listed.clear();
        self.longest = self.disks.longest(&self.folder);
        if let Err(error) = self.written.begin(&self.folder) {
            return Err(self.wrong(error));
        }
        if !is_folder(top) {
            self.known.clear();
            self.step(Step::Make, top)?;
            make_private(top).map_err(|error| self.wrong(error))?;
            self.written.folder(&self.folder);
        }
        Ok(())
    }

    pub(crate) fn sync(&mut self) -> Result<(), Wrong> {
        self.step(Step::Sync, &self.folder)?;
        let synced = self.written.sync(&self.folder);
        synced.map_err(|error| self.wrong(error))?;
        self.step(Step::Synced, &self.folder)
    }

    pub(crate) fn wrote(&mut self, file: &File) -> Result<(), Wrong> {
        let kept = self.written.file(file);
        kept.map_err(|error| self.wrong(error))
    }

    /// Whether the folder has just this name. Another one that the disk takes
    /// for the same isn't.
    fn has(&mut self, folder: &Path, name: &OsStr, takes: Takes) -> io::Result<bool> {
        if !self.listed.contains_key(folder) {
            self.disks.step(Step::Look, folder)?;
            let names = list(folder)?;
            let names = names.iter().map(|name| takes.form(name)).collect();
            self.listed.insert(folder.to_path_buf(), names);
        }
        Ok(self.listed[folder].contains(&takes.form(name)))
    }

    fn is_there_now(&mut self, path: &Path, takes: Takes) {
        if let (Some(folder), Some(name)) = (path.parent(), path.file_name()) {
            self.written.folder(folder);
            if let Some(names) = self.listed.get_mut(folder) {
                names.insert(takes.form(name));
            }
        }
    }

    /// Makes something under its own name, and gives it another one when there's
    /// something else that the disk takes for the same. What has just this name
    /// is from an earlier try, and `ours` says what becomes of it.
    fn place<T>(
        &mut self,
        into: &mut Into<'_>,
        node: Node<'_>,
        is_folder: bool,
        make: impl Fn(&Path) -> io::Result<T>,
        ours: impl Fn(&Path) -> io::Result<Option<T>>,
    ) -> Result<(PathBuf, T), Wrong> {
        let takes = into.names.takes();
        let mut again = false;
        loop {
            let path = into.top.join(into.names.place(node.path));
            let made = self.disks.step(Step::Make, &path);
            // What was just removed there can still have its name.
            let make = || match again {
                true => disk::patiently(|| make(&path)),
                false => make(&path),
            };
            let error = match made.and_then(|()| make()) {
                Ok(made) => {
                    self.is_there_now(&path, takes);
                    return Ok((path, made));
                }
                Err(error) => error,
            };
            let (folder, name) = (path.parent(), path.file_name());
            let (folder, name) = folder.zip(name).ok_or(Wrong::Failed)?;
            let name = match error.kind() {
                io::ErrorKind::AlreadyExists => {
                    let ours = match self.has(folder, name, takes) {
                        Ok(true) => ours(&path),
                        Ok(false) => {
                            let name = into.names.next(node, is_folder);
                            self.call(into, node, name)?;
                            continue;
                        }
                        Err(error) => Err(error),
                    };
                    match ours {
                        Ok(Some(ours)) => {
                            self.is_there_now(&path, takes);
                            return Ok((path, ours));
                        }
                        Ok(None) if !again => {
                            again = true;
                            continue;
                        }
                        Ok(None) => return Err(self.wrong(error)),
                        Err(error) => return Err(self.wrong(error)),
                    }
                }
                // Somebody took a folder that was there.
                io::ErrorKind::NotFound if !again && self.known.contains(folder) => {
                    again = true;
                    self.known.clear();
                    self.listed.clear();
                    self.folders(into, node.path)?;
                    continue;
                }
                _ if is_about_the_name(&error) => into.names.plainer(node, is_folder),
                _ => None,
            };
            let Some(name) = name else {
                return Err(self.wrong(error));
            };
            self.call(into, node, name)?;
        }
    }

    /// It goes on record before anything has that name.
    fn call(&self, into: &mut Into<'_>, node: Node<'_>, name: OsString) -> Result<(), Wrong> {
        let line = Line::Name {
            path: hex(node.path),
            name: hex(name.as_encoded_bytes()),
        };
        into.names.call(node, name);
        self.note(into, &line)
    }

    pub(crate) fn note(&self, into: &mut Into<'_>, line: &Line) -> Result<(), Wrong> {
        self.disks.step(Step::Noted, into.top).map_err(Wrong::Own)?;
        into.log.add(line, into.state).map_err(Wrong::Own)
    }

    /// The folders that something is in.
    fn folders(&mut self, into: &mut Into<'_>, path: &[u8]) -> Result<(), Wrong> {
        for node in nodes(path).filter(|node| node.path.len() < path.len()) {
            self.one_folder(into, node)?;
        }
        Ok(())
    }

    fn one_folder(&mut self, into: &mut Into<'_>, node: Node<'_>) -> Result<(), Wrong> {
        if self
            .known
            .contains(&into.top.join(into.names.place(node.path)))
        {
            return Ok(());
        }
        let ours = |path: &Path| match is_folder(path) {
            true => Ok(Some(())),
            // Whatever that is, it isn't a folder of ours.
            false => disk::remove(path).map(|_| None),
        };
        let (path, ()) = self.place(into, node, true, make_private, ours)?;
        self.known.insert(path);
        Ok(())
    }

    pub(crate) fn folder(&mut self, into: &mut Into<'_>, path: &[u8]) -> Result<(), Wrong> {
        self.folders(into, path)?;
        match nodes(path).last() {
            Some(node) => self.one_folder(into, node),
            None => Ok(()),
        }
    }

    /// Whether a file can be this long there.
    pub(crate) fn takes(&self, size: u64) -> bool {
        self.longest.is_none_or(|longest| size <= longest)
    }

    /// An empty file, for something of this size. What an earlier try left in
    /// its place goes.
    pub(crate) fn file(
        &mut self,
        into: &mut Into<'_>,
        path: &[u8],
        size: u64,
    ) -> Result<(PathBuf, File), Wrong> {
        self.folders(into, path)?;
        let node = nodes(path).last().ok_or(Wrong::Failed)?;
        let fits = self.takes(size);
        let make = |path: &Path| match fits {
            true => private_options().create_new(true).open(path),
            false => Err(io::ErrorKind::FileTooLarge.into()),
        };
        self.place(into, node, false, make, |path| {
            disk::remove(path).map(|_| None)
        })
    }

    pub(crate) fn link(
        &mut self,
        into: &mut Into<'_>,
        path: &[u8],
        to: &[u8],
    ) -> Result<(), Wrong> {
        self.folders(into, path)?;
        let node = nodes(path).last().ok_or(Wrong::Failed)?;
        let make = |path: &Path| crate::recover::make_link(to, path);
        let ours = |path: &Path| {
            if fs::read_link(path).is_ok_and(|there| there.as_os_str().as_encoded_bytes() == to) {
                return Ok(Some(()));
            }
            disk::remove(path).map(|_| None)
        };
        self.place(into, node, false, make, ours).map(drop)
    }

    /// What's there under just this name.
    pub(crate) fn there(
        &mut self,
        path: &Path,
        takes: Takes,
    ) -> Result<Option<fs::Metadata>, Wrong> {
        let Some((folder, name)) = path.parent().zip(path.file_name()) else {
            return Ok(None);
        };
        // There can be a great many folders.
        if self.listed.values().map(HashSet::len).sum::<usize>() > MOST_LISTED {
            self.listed.clear();
        }
        let there = match self.has(folder, name, takes) {
            Ok(true) => fs::symlink_metadata(path),
            Ok(false) => return Ok(None),
            Err(error) => Err(error),
        };
        match there {
            Ok(there) => Ok(Some(there)),
            // It's the same error when the whole disk is gone, and then it says
            // nothing of this one.
            Err(error) if is_missing(&error) && self.is_ours() => {
                self.listed.entry(folder.to_path_buf()).or_default();
                Ok(None)
            }
            Err(error) => Err(self.wrong(error)),
        }
    }

    /// Whether the disk takes links at all.
    pub(crate) fn takes_links(&self) -> Result<bool, Wrong> {
        let path = self.folder.join(TRY);
        self.step(Step::Make, &path)?;
        // Whatever an earlier try left there is ours.
        let _ = disk::remove(&path);
        let made = crate::recover::make_link(b"a", &path);
        let _ = disk::remove(&path);
        match made.map_err(|error| self.wrong(error)) {
            Ok(()) => Ok(true),
            Err(Wrong::Not(_)) => Ok(false),
            Err(wrong) => Err(wrong),
        }
    }

    /// Room for something of ours that isn't part of what comes out.
    pub(crate) fn beside(&self, name: &str) -> Result<(PathBuf, File), Wrong> {
        let path = self.folder.join(name);
        self.step(Step::Make, &path)?;
        let mut options = private_options();
        let options = options.read(true).create(true).truncate(true);
        let file = options.open(&path);
        Ok((path, file.map_err(|error| self.wrong(error))?))
    }

    /// It isn't there after this.
    pub(crate) fn remove(&mut self, path: &Path) -> Result<(), Wrong> {
        self.step(Step::Make, path)?;
        if let Some(folder) = path.parent() {
            self.written.folder(folder);
            self.listed.remove(folder);
        }
        match disk::remove(path) {
            Err(error) if !is_missing(&error) => Err(self.wrong(error)),
            _ => Ok(()),
        }
    }

    /// A folder that nothing came out into, with all that's in it.
    pub(crate) fn drop_folder(&mut self, folder: &Path) -> Result<(), Wrong> {
        if isnt_there(folder) {
            return Ok(());
        }
        self.known.clear();
        self.listed.clear();
        let removed = self.remove_all(folder);
        removed.map_err(|error| self.wrong(error))?;
        if let Some(around) = folder.parent() {
            self.written.folder(around);
        }
        Ok(())
    }

    /// Something was given its date, and that's to be made safe too.
    pub(crate) fn touched(&mut self, folder: &Path) {
        self.written.folder(folder);
    }
}

fn is_missing(error: &io::Error) -> bool {
    use io::ErrorKind::{NotADirectory, NotFound};
    matches!(error.kind(), NotADirectory | NotFound)
}

/// A disk that's read by other systems says so in many ways.
pub(crate) fn is_about_the_name(error: &io::Error) -> bool {
    let bad_letters = match cfg!(target_os = "linux") {
        true => 84,
        false => 92,
    };
    let kinds = [io::ErrorKind::InvalidFilename, io::ErrorKind::InvalidInput];
    kinds.contains(&error.kind()) || cfg!(unix) && error.raw_os_error() == Some(bad_letters)
}

fn make_private(folder: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    #[cfg(not(unix))]
    let _ = &mut builder;
    builder.create(folder)
}

pub(crate) fn list(folder: &Path) -> io::Result<Vec<OsString>> {
    fs::read_dir(folder)?
        .map(|entry| Ok(entry?.file_name()))
        .collect()
}

/// What was written and isn't safe yet: everything on that disk, since it was
/// opened for that. An error that came in between shows there.
#[cfg(target_os = "linux")]
#[derive(Default)]
struct Written(Option<File>);

#[cfg(target_os = "linux")]
impl Written {
    fn begin(&mut self, folder: &Path) -> io::Result<()> {
        self.0 = Some(File::open(folder)?);
        Ok(())
    }

    fn file(&mut self, _: &File) -> io::Result<()> {
        Ok(())
    }

    fn folder(&mut self, _: &Path) {}

    fn sync(&mut self, folder: &Path) -> io::Result<()> {
        let _asking = disk::asking();
        let all = match self.0.take() {
            Some(all) => all,
            None => File::open(folder)?,
        };
        disk::flush_around(&all)
    }
}

/// What was written and isn't safe yet. Each file goes to the disk by itself,
/// then the folders, and then the disk is told to write down all of it.
#[cfg(not(target_os = "linux"))]
#[derive(Default)]
struct Written(HashSet<PathBuf>);

#[cfg(not(target_os = "linux"))]
impl Written {
    fn begin(&mut self, _: &Path) -> io::Result<()> {
        self.0.clear();
        Ok(())
    }

    fn file(&mut self, file: &File) -> io::Result<()> {
        let _asking = disk::asking();
        to_the_disk(file)
    }

    fn folder(&mut self, folder: &Path) {
        if !self.0.contains(folder) {
            self.0.insert(folder.to_path_buf());
        }
    }

    fn sync(&mut self, folder: &Path) -> io::Result<()> {
        let _asking = disk::asking();
        // The one around is all that Windows can be asked for.
        #[cfg(windows)]
        self.0.clear();
        #[cfg(windows)]
        disk::sync_folder(folder)?;
        for folder in self.0.drain() {
            match File::open(folder).and_then(|folder| to_the_disk(&folder)) {
                // It went with what was in it, or the disk has no way to ask.
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::NotFound
                            | io::ErrorKind::InvalidInput
                            | io::ErrorKind::Unsupported
                    ) => {}
                done => done?,
            }
        }
        private_options().open(folder.join(ID))?.sync_all()
    }
}

/// On a Mac, the disk can still have it in its own memory after this.
#[cfg(not(target_os = "linux"))]
fn to_the_disk(file: &File) -> io::Result<()> {
    #[cfg(unix)]
    return Ok(rustix::fs::fsync(file)?);
    #[cfg(not(unix))]
    file.sync_all()
}
