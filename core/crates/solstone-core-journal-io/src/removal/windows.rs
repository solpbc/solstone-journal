// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use windows_sys::Wdk::Storage::FileSystem::{
    FILE_OPEN, FILE_OPEN_REPARSE_POINT, FILE_SYNCHRONOUS_IO_NONALERT,
};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
    SYNCHRONIZE,
};

use crate::FlatDirectoryError as Error;
use crate::windows_identity::file_identity;
use crate::windows_ntcreate::{nt_create_relative_deny_delete_sharing, nt_create_relative_exact};
use crate::windows_sync_dir::{delete_open_entry, list_directory_bounded};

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

fn remove_open_tree(tree: File, path: &Path) -> Result<(), Error> {
    let list = |dir: &File| {
        list_directory_bounded(dir.as_raw_handle(), path, usize::MAX)?.ok_or_else(|| {
            Error::EnumerationChanged {
                path: path.to_owned(),
            }
        })
    };
    let mut stack = vec![(list(&tree)?, tree)];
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
        let descend = is_directory(entry.file_attributes);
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
        let identity = file_identity(child.as_raw_handle()).map_err(|e| failed(path, e))?;
        let attributes = child
            .metadata()
            .map_err(|e| failed(path, e))?
            .file_attributes();
        if identity.file_id() != entry.file_id || descend != is_directory(attributes) {
            return Err(Error::IdentityChanged {
                path: path.join(entry.name),
            });
        }
        if descend {
            stack.push((list(&child)?, child));
        } else {
            delete_open_entry(&child).map_err(|e| failed(path, e))?;
        }
    }
    Ok(())
}
