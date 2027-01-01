// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsString;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::vec;

use crate::disk::asking;
use crate::entry::What;
use crate::list::Source;
use crate::meter::hex;

/// One item of the source itself.
pub(crate) struct Found {
    /// Its place in the order: each part of its path, in hex. A file that
    /// came with others is placed by its number among them.
    pub(crate) at: Vec<String>,
    pub(crate) file: PathBuf,
    pub(crate) path: String,
    pub(crate) raw_path: Option<String>,
    /// None when even its name leads nowhere.
    pub(crate) what: Option<What>,
    pub(crate) size: Option<u64>,
    pub(crate) modified: Option<String>,
    pub(crate) link: Option<String>,
    /// A folder whose names can't all be read.
    pub(crate) unreadable: bool,
    /// A folder with nothing in it. One without its drive looks like that.
    pub(crate) empty: bool,
    /// It doesn't open, and it's the system's.
    pub(crate) systems_own: bool,
}

/// Goes through the source in the same order every time, with one folder's
/// names in memory for each level. Links are never followed.
pub(crate) struct Walk {
    levels: Vec<Level>,
    skip: Vec<Identity>,
}

/// Which folder it is, however it's reached. A path doesn't always say: a Mac
/// also has everything under `/System/Volumes/Data`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Identity(#[cfg(unix)] (u64, u64), #[cfg(not(unix))] PathBuf);

impl Identity {
    pub(crate) fn of(folder: &Path) -> io::Result<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let metadata = fs::metadata(folder)?;
            Ok(Self((metadata.dev(), metadata.ino())))
        }
        #[cfg(not(unix))]
        fs::canonicalize(folder).map(Self)
    }

    /// Whether `path` is this folder, or somewhere in it.
    pub(crate) fn holds(&self, path: &Path) -> bool {
        let mut folders = path.ancestors();
        folders.any(|folder| Self::of(folder).is_ok_and(|folder| folder == *self))
    }
}

struct Level {
    parts: Vec<OsString>,
    at: Vec<String>,
    names: vec::IntoIter<Name>,
}

struct Name {
    file: PathBuf,
    name: OsString,
    /// Its place among the others, when that isn't its name.
    order: Option<String>,
}

/// What systems put at the top of a drive for themselves, and keep closed.
const SYSTEMS_OWN: [&str; 7] = [
    "lost+found",
    "System Volume Information",
    "$RECYCLE.BIN",
    ".DocumentRevisions-V100",
    ".Spotlight-V100",
    ".TemporaryItems",
    ".fseventsd",
];

fn is_systems_own(folder: &Path) -> bool {
    let name = folder.file_name().and_then(|name| name.to_str());
    name.is_some_and(|name| {
        let is = |own: &&str| own.eq_ignore_ascii_case(name);
        SYSTEMS_OWN.iter().any(is)
    })
}

impl Walk {
    pub(crate) fn new(source: &Source, skip: &[PathBuf]) -> io::Result<Self> {
        let names = match source {
            Source::Folder(folder) => {
                let (names, complete) = names_in(folder)?;
                complete?;
                names
            }
            Source::Files(files) => {
                let names = files.iter().enumerate().map(|(index, file)| Name {
                    file: file.clone(),
                    name: file.file_name().unwrap_or(file.as_os_str()).to_owned(),
                    order: Some(format!("{index:08}")),
                });
                names.collect::<Vec<_>>()
            }
        };
        Ok(Self {
            levels: vec![Level {
                parts: Vec::new(),
                at: Vec::new(),
                names: names.into_iter(),
            }],
            skip: skip
                .iter()
                .filter_map(|path| Identity::of(path).ok())
                .collect(),
        })
    }

    fn is_skipped(&self, folder: &Path) -> bool {
        !self.skip.is_empty() && Identity::of(folder).is_ok_and(|it| self.skip.contains(&it))
    }
}

impl Iterator for Walk {
    type Item = Found;

    fn next(&mut self) -> Option<Found> {
        loop {
            let level = self.levels.last_mut()?;
            let Some(Name { file, name, order }) = level.names.next() else {
                self.levels.pop();
                continue;
            };
            let mut at = level.at.clone();
            at.push(order.unwrap_or_else(|| hex(name.as_encoded_bytes())));
            let mut parts = level.parts.clone();
            parts.push(name);
            let (path, raw_path) = text(&parts);
            let asked = asking();
            let metadata = fs::symlink_metadata(&file).ok();
            drop(asked);
            let what = metadata.as_ref().map(what);
            let mut found = Found {
                at,
                path,
                raw_path,
                what,
                size: None,
                modified: metadata.as_ref().and_then(modified),
                link: None,
                unreadable: false,
                empty: false,
                systems_own: false,
                file,
            };
            match what {
                Some(What::Folder) => {
                    if self.is_skipped(&found.file) {
                        continue;
                    }
                    let (names, complete) =
                        names_in(&found.file).unwrap_or_else(|error| (Vec::new(), Err(error)));
                    found.unreadable = complete.is_err();
                    found.empty = names.is_empty();
                    found.systems_own =
                        found.unreadable && found.empty && is_systems_own(&found.file);
                    self.levels.push(Level {
                        parts,
                        at: found.at.clone(),
                        names: names.into_iter(),
                    });
                }
                Some(What::Link) => {
                    found.link = fs::read_link(&found.file)
                        .ok()
                        .map(|to| to.to_string_lossy().into_owned());
                }
                _ => found.size = metadata.map(|metadata| metadata.len()),
            }
            return Some(found);
        }
    }
}

/// The names in a folder, sorted, and whether that's all of them.
fn names_in(folder: &Path) -> io::Result<(Vec<Name>, io::Result<()>)> {
    let _asking = asking();
    let mut names = Vec::new();
    let mut complete = Ok(());
    for entry in fs::read_dir(folder)? {
        match entry {
            Ok(entry) => names.push(Name {
                file: entry.path(),
                name: entry.file_name(),
                order: None,
            }),
            Err(error) => {
                complete = Err(error);
                break;
            }
        }
    }
    names.sort_unstable_by(|a, b| a.name.as_encoded_bytes().cmp(b.name.as_encoded_bytes()));
    Ok((names, complete))
}

fn what(metadata: &Metadata) -> What {
    let kind = metadata.file_type();
    if kind.is_symlink() {
        What::Link
    } else if kind.is_dir() {
        What::Folder
    } else if kind.is_file() {
        What::File
    } else {
        What::Special
    }
}

fn modified(metadata: &Metadata) -> Option<String> {
    rfc3339(metadata.modified().ok()?)
}

pub(crate) fn rfc3339(at: SystemTime) -> Option<String> {
    Some(jiff::Timestamp::try_from(at).ok()?.to_string())
}

fn text(parts: &[OsString]) -> (String, Option<String>) {
    let plain = parts.iter().all(|part| part.to_str().is_some());
    let path = parts
        .iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    let raw = (!plain).then(|| {
        let parts: Vec<_> = parts.iter().map(|part| part.as_encoded_bytes()).collect();
        hex(&parts.join(&b'/'))
    });
    (path, raw)
}

/// Opens a file for reading, and nothing else that might be there by now.
pub(crate) fn open(file: &Path) -> io::Result<(File, Metadata)> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use rustix::fs::OFlags;
        use std::os::unix::fs::OpenOptionsExt;
        // Without NONBLOCK, opening a pipe waits for someone to write to it.
        let flags = OFlags::NOFOLLOW | OFlags::NONBLOCK;
        options.custom_flags(flags.bits().cast_signed());
    }
    let _asking = asking();
    // Opened as what they are, files that only look like a link to Windows
    // can't be read, as with the ones that are still in a cloud.
    #[cfg(windows)]
    if fs::symlink_metadata(file)?.is_symlink() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let file = options.open(file)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok((file, metadata))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What was a file when its folder was read can be something else by now.
    #[test]
    fn only_a_file_is_opened() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("file");
        fs::write(&file, "file").unwrap();
        assert!(open(&file).is_ok());
        #[cfg(unix)]
        {
            let link = folder.path().join("link");
            std::os::unix::fs::symlink(&file, &link).unwrap();
            assert!(open(&link).is_err());
        }
        #[cfg(windows)]
        {
            const NOT_ALLOWED: i32 = 1314;
            let link = folder.path().join("link");
            match std::os::windows::fs::symlink_file(&file, &link) {
                // Only an administrator can make one.
                Err(error) if error.raw_os_error() == Some(NOT_ALLOWED) => {}
                made => {
                    made.unwrap();
                    assert!(open(&link).is_err());
                }
            }
        }
        assert!(open(folder.path()).is_err());
        #[cfg(target_os = "linux")]
        {
            use rustix::fs::{CWD, FileType, Mode, mknodat};
            let pipe = folder.path().join("pipe");
            mknodat(CWD, &pipe, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
            // Waiting for someone to write to it would be waiting for ever.
            assert!(open(&pipe).is_err());
        }
    }
}
