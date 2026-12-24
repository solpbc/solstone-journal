// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a file looked like when it was read, to tell later whether anything
//! worked out from it still stands.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::paths::is_not_there;
use crate::side_by_side::side_by_side;

/// How something worked out earlier stands against what the journal holds now,
/// the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    /// Nothing it was worked out from has changed.
    Same,
    /// Something has, and everything it shows may still be shown.
    Changed,
    /// It shows something the owner has since hidden or taken away, or that
    /// can't be told.
    Withdrawn,
}

/// Two equal stamps of one path mean that the file wasn't written in between:
/// a write replaces the file or moves its times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStamp {
    len: u64,
    modified: (i64, i64),
    /// When the file's record last changed, or where the platform doesn't say,
    /// when the file was created. A replaced file moves either.
    changed: (i64, i64),
    file: (u64, u64),
}

impl FileStamp {
    /// The stamp of the file at `path`, `None` when nothing is there. Take it
    /// before reading the file, so that a write during the read shows as a
    /// change.
    ///
    /// # Errors
    ///
    /// When it can't be told, or something other than a plain file is there: a
    /// link's own stamp says nothing of the file it leads to.
    pub fn at(path: &Path) -> io::Result<Option<Self>> {
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() => Ok(Some(Self::of(&metadata))),
            Ok(_) => Err(io::Error::from(io::ErrorKind::InvalidInput)),
            Err(error) if is_not_there(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }

    #[cfg(unix)]
    fn of(metadata: &fs::Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;
        Self {
            len: metadata.len(),
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            changed: (metadata.ctime(), metadata.ctime_nsec()),
            file: (metadata.dev(), metadata.ino()),
        }
    }

    #[cfg(not(unix))]
    fn of(metadata: &fs::Metadata) -> Self {
        let at = |time: io::Result<std::time::SystemTime>| {
            time.ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or((0, 0), |since| {
                    (
                        i64::try_from(since.as_secs()).unwrap_or(i64::MAX),
                        i64::from(since.subsec_nanos()),
                    )
                })
        };
        Self {
            len: metadata.len(),
            modified: at(metadata.modified()),
            changed: at(metadata.created()),
            file: (0, 0),
        }
    }
}

/// The stamps of many files in one, so that thousands take no room to keep.
#[derive(Debug, Clone, Copy)]
pub struct FileStamps(Option<[u8; 32]>);

impl FileStamps {
    /// One stamp of every path in `paths`, whether or not a file is there.
    #[must_use]
    pub fn at(paths: &[PathBuf]) -> Self {
        let mut digest = Sha256::new();
        for (path, stamp) in paths
            .iter()
            .zip(side_by_side(paths, |path| FileStamp::at(path)))
        {
            let Ok(stamp) = stamp else {
                return Self::unknown();
            };
            digest.update(path.as_os_str().as_encoded_bytes());
            digest.update([0, u8::from(stamp.is_some())]);
            let Some(stamp) = stamp else { continue };
            digest.update(stamp.len.to_le_bytes());
            for part in [
                stamp.modified.0,
                stamp.modified.1,
                stamp.changed.0,
                stamp.changed.1,
            ] {
                digest.update(part.to_le_bytes());
            }
            digest.update(stamp.file.0.to_le_bytes());
            digest.update(stamp.file.1.to_le_bytes());
        }
        Self(Some(digest.finalize().into()))
    }

    /// The stamp of files that couldn't all be looked at.
    #[must_use]
    pub fn unknown() -> Self {
        Self(None)
    }

    /// Whether these are the same files, none of them written since. What
    /// couldn't be looked at is never the same.
    #[must_use]
    pub fn same_as(&self, other: &Self) -> bool {
        self.0.is_some() && self.0 == other.0
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn a_replaced_file_never_keeps_its_stamp() {
        let dir = TempDir::new();
        let path = dir.path().join("a.json");
        let absent = dir.path().join("b.json");
        assert_eq!(FileStamp::at(&path).unwrap(), None);
        fs::write(&path, "one").unwrap();
        let paths = [path.clone(), absent.clone()];
        let first = FileStamp::at(&path).unwrap();
        let all = FileStamps::at(&paths);
        assert!(first.is_some());
        assert_eq!(FileStamp::at(&path).unwrap(), first);
        assert!(FileStamps::at(&paths).same_as(&all));

        // The same length, with the first file's times put on it.
        let next = dir.path().join("next.json");
        fs::write(&next, "two").unwrap();
        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        fs::File::options()
            .write(true)
            .open(&next)
            .unwrap()
            .set_modified(modified)
            .unwrap();
        fs::rename(&next, &path).unwrap();
        assert_ne!(FileStamp::at(&path).unwrap(), first);
        let replaced = FileStamps::at(&paths);
        assert!(!replaced.same_as(&all));

        // A file where there was none counts too.
        fs::write(&absent, "").unwrap();
        assert!(!FileStamps::at(&paths).same_as(&replaced));
    }

    #[test]
    fn what_a_link_leads_to_is_never_the_same() {
        let dir = TempDir::new();
        let link = dir.path().join("link.json");
        std::os::unix::fs::symlink(dir.path().join("a.json"), &link).unwrap();
        assert!(FileStamp::at(&link).is_err());
        let paths = [link];
        assert!(!FileStamps::at(&paths).same_as(&FileStamps::at(&paths)));
    }
}
