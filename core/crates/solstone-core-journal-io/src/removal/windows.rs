// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows_sys::Wdk::Storage::FileSystem::{
    FILE_OPEN, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
};
use windows_sys::Win32::Foundation::{
    ERROR_INVALID_FUNCTION, ERROR_INVALID_LEVEL, ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
    SYNCHRONIZE,
};

use crate::FlatDirectoryError as Error;
use crate::windows_identity::file_identity;
use crate::windows_ntcreate::{nt_create_relative_deny_delete_sharing, nt_create_relative_exact};
use crate::windows_sync_dir::{delete_open_entry, list_directory_bounded, list_directory_names};

const INSPECT: u32 = FILE_READ_ATTRIBUTES | SYNCHRONIZE;
const OPTIONS: u32 = FILE_OPEN_REPARSE_POINT | FILE_SYNCHRONOUS_IO_NONALERT;

fn failed(path: &Path, source: io::Error) -> Error {
    Error::Io {
        operation: "remove directory tree",
        path: path.to_owned(),
        source,
    }
}

fn require_directory(file: &File, path: &Path) -> Result<(), Error> {
    let meta = file.metadata().map_err(|e| failed(path, e))?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(Error::SymlinkRefused {
            path: path.to_owned(),
        });
    }
    if !meta.is_dir() {
        return Err(Error::NotDirectory {
            path: path.to_owned(),
        });
    }
    Ok(())
}

fn check_name(name: &OsStr, path: &Path) -> Result<(), Error> {
    use std::os::windows::ffi::OsStrExt;
    if name == "."
        || name == ".."
        || name.is_empty()
        || name.encode_wide().any(|c| matches!(c, 0 | 47 | 58 | 92))
    {
        return Err(Error::InvalidRelativePath {
            path: path.to_owned(),
            reason: "expected one directory entry",
        });
    }
    Ok(())
}

pub(super) fn remove_relative_tree(root: &Path, relative: &Path) -> Result<(), Error> {
    let mut parent = match OpenOptions::new()
        .access_mode(INSPECT | FILE_TRAVERSE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(root)
    {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(failed(root, e)),
    };
    require_directory(&parent, root)?;
    let mut path = root.to_owned();
    let mut names = relative.iter().peekable();
    while let Some(name) = names.next() {
        check_name(name, &path)?;
        path.push(name);
        let last = names.peek().is_none();
        let access = INSPECT
            | FILE_TRAVERSE
            | if last {
                DELETE | FILE_LIST_DIRECTORY
            } else {
                0
            };
        parent = match nt_create_relative_deny_delete_sharing(
            parent.as_raw_handle(),
            name,
            access,
            FILE_OPEN,
            OPTIONS,
        ) {
            Ok(handle) => File::from(handle),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(failed(&path, e)),
        };
        require_directory(&parent, &path)?;
        if last {
            return remove_open_tree(parent, &path);
        }
    }
    Err(Error::InvalidRelativePath {
        path,
        reason: "cannot remove the journal root",
    })
}

struct Entry {
    name: OsString,
    attributes: u32,
    /// None on FAT and exFAT, which list none. Each entry is opened by its name
    /// in a folder that's held open, and a link is removed as what it is. So
    /// nothing outside is reached without an ID either.
    file_id: Option<[u8; 16]>,
}

/// Whether a file system can't be asked this at all.
fn has_no_ids(error: &Error) -> bool {
    let Error::Io { source, .. } = error else {
        return false;
    };
    let code = source.raw_os_error().and_then(|code| code.try_into().ok());
    matches!(
        code,
        Some(
            ERROR_INVALID_FUNCTION
                | ERROR_NOT_SUPPORTED
                | ERROR_INVALID_PARAMETER
                | ERROR_INVALID_LEVEL
        )
    )
}

fn list(dir: &File, path: &Path) -> Result<Vec<Entry>, Error> {
    #[cfg(test)]
    let listed = match tests::WITHOUT_IDS.get() {
        true => Err(failed(
            path,
            io::Error::from_raw_os_error(ERROR_INVALID_PARAMETER as i32),
        )),
        false => list_directory_bounded(dir.as_raw_handle(), path, usize::MAX),
    };
    #[cfg(not(test))]
    let listed = list_directory_bounded(dir.as_raw_handle(), path, usize::MAX);
    match listed {
        Ok(Some(entries)) => Ok(entries
            .into_iter()
            .map(|entry| Entry {
                name: entry.name,
                attributes: entry.file_attributes,
                file_id: Some(entry.file_id),
            })
            .collect()),
        Ok(None) => Err(Error::EnumerationChanged {
            path: path.to_owned(),
        }),
        Err(error) if has_no_ids(&error) => {
            let names = list_directory_names(dir.as_raw_handle(), path)?;
            let entry = |(name, attributes)| Entry {
                name,
                attributes,
                file_id: None,
            };
            Ok(names.into_iter().map(entry).collect())
        }
        Err(error) => Err(error),
    }
}

fn remove_open_tree(tree: File, path: &Path) -> Result<(), Error> {
    let mut stack = vec![(list(&tree, path)?, tree)];
    while let Some((entries, dir)) = stack.last_mut() {
        let Some(entry) = entries.pop() else {
            delete_open_entry(dir).map_err(|e| failed(path, e))?;
            stack.pop();
            continue;
        };
        check_name(&entry.name, path)?;
        #[cfg(test)]
        crate::windows_sync_dir::before_removal_open(&entry.name);
        let is_directory = |attributes: u32| {
            attributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)
                == FILE_ATTRIBUTE_DIRECTORY
        };
        let descend = is_directory(entry.attributes);
        let access = INSPECT
            | DELETE
            | if descend {
                FILE_LIST_DIRECTORY | FILE_TRAVERSE
            } else {
                0
            };
        let child = match nt_create_relative_exact(
            dir.as_raw_handle(),
            &entry.name,
            access,
            FILE_OPEN,
            OPTIONS,
        ) {
            Ok(handle) => File::from(handle),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(failed(path, e)),
        };
        let is_same = match entry.file_id {
            Some(listed) => {
                let identity = file_identity(child.as_raw_handle());
                identity.map_err(|e| failed(path, e))?.file_id() == listed
            }
            None => true,
        };
        let attributes = child
            .metadata()
            .map_err(|e| failed(path, e))?
            .file_attributes();
        if !is_same || descend != is_directory(attributes) {
            return Err(Error::IdentityChanged {
                path: path.join(entry.name),
            });
        }
        if descend {
            stack.push((list(&child, path)?, child));
        } else {
            delete_open_entry(&child).map_err(|e| failed(path, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    thread_local! {
        /// As if the file system listed no IDs, like FAT and exFAT.
        pub(super) static WITHOUT_IDS: Cell<bool> = const { Cell::new(false) };
    }

    // Only another program makes a junction, so the gate stays
    // `all(test, feature = "full-tests")`.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_tree_goes_without_ids_and_what_a_junction_leads_to_stays() {
        use std::{fs, process::Command};

        let temporary = tempfile::tempdir().unwrap();
        let (root, outside) = (
            temporary.path().join("drive"),
            temporary.path().join("outside"),
        );
        let tree = root.join("took out/more");
        fs::create_dir_all(&tree).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("keep"), b"keep").unwrap();
        fs::write(root.join("next to it"), b"keep").unwrap();
        for n in 0..300 {
            fs::write(tree.join(format!("{n} {}", "x".repeat(60))), b"x").unwrap();
        }
        let linked = Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(tree.join("link"))
            .arg(&outside)
            .output()
            .unwrap();
        assert!(linked.status.success(), "{linked:?}");

        WITHOUT_IDS.set(true);
        let removed = remove_relative_tree(&root, Path::new("took out"));
        WITHOUT_IDS.set(false);
        removed.unwrap();

        assert!(!root.join("took out").exists());
        assert_eq!(fs::read(outside.join("keep")).unwrap(), b"keep");
        assert_eq!(fs::read(root.join("next to it")).unwrap(), b"keep");
    }

    #[test]
    fn a_denied_listing_is_no_sign_of_missing_ids() {
        let denied = |code: u32| {
            let code = i32::try_from(code).unwrap();
            has_no_ids(&failed(Path::new("x"), io::Error::from_raw_os_error(code)))
        };
        assert!(denied(ERROR_INVALID_PARAMETER) && denied(ERROR_NOT_SUPPORTED));
        // Access denied, not ready, and a sharing violation.
        assert!([5, 21, 32].into_iter().all(|code| !denied(code)));
    }
}
