// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsStr;
use std::fs::File;
use std::io;
use std::path::{Component, Path};

#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(unix)]
use std::os::fd::OwnedFd;
#[cfg(windows)]
use std::os::windows::{
    fs::{MetadataExt, OpenOptionsExt},
    io::AsHandle,
};

#[cfg(unix)]
use nix::fcntl::{AtFlags, OFlag, open, openat};
#[cfg(unix)]
use nix::sys::stat::{Mode, SFlag, fstat, fstatat};

#[cfg(windows)]
use solstone_core_journal_io::{
    open_windows_flat_directory_bound, open_windows_regular_file_from_bound_parent,
};

#[cfg(unix)]
const DIRECTORY_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_DIRECTORY)
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW);
#[cfg(unix)]
const FILE_FLAGS: OFlag = OFlag::O_RDONLY
    .union(OFlag::O_CLOEXEC)
    .union(OFlag::O_NOFOLLOW)
    .union(OFlag::O_NONBLOCK);
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
#[cfg(windows)]
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// Open one regular source file without following its final path component.
pub(crate) fn open_regular_file(path: &Path) -> io::Result<File> {
    open_file(path, true)
}

/// Journal attachments also require a real containing directory.
pub(crate) fn open_attachment_file(path: &Path) -> io::Result<File> {
    open_file(path, false)
}

fn open_file(path: &Path, follow_parent: bool) -> io::Result<File> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let leaf = path.file_name().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "body source has no file name")
    })?;
    open_components(parent, &[leaf], follow_parent)
}

/// Open a regular, no-follow descendant beneath `root`.
pub(crate) fn open_descendant_regular(root: &Path, relative: &str) -> io::Result<File> {
    let components = normal_components(Path::new(relative))?;
    open_components(root, &components, false)
}

fn normal_components(path: &Path) -> io::Result<Vec<&OsStr>> {
    path.components()
        .map(|component| match component {
            Component::Normal(name) => Ok(name),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "journal document path has an invalid component",
            )),
        })
        .collect()
}

#[cfg(unix)]
fn open_components(root: &Path, components: &[&OsStr], follow_parent: bool) -> io::Result<File> {
    let (leaf, directories) = components
        .split_last()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty document path"))?;

    let mut directory = open(
        root,
        if follow_parent {
            DIRECTORY_FLAGS - OFlag::O_NOFOLLOW
        } else {
            DIRECTORY_FLAGS
        },
        Mode::empty(),
    )
    .map_err(nix_io)?;
    for component in directories {
        require_entry_kind(&directory, component, SFlag::S_IFDIR)?;
        directory =
            openat(&directory, *component, DIRECTORY_FLAGS, Mode::empty()).map_err(nix_io)?;
    }
    require_entry_kind(&directory, leaf, SFlag::S_IFREG)?;
    let file: OwnedFd = openat(&directory, *leaf, FILE_FLAGS, Mode::empty()).map_err(nix_io)?;
    let stat = fstat(&file).map_err(nix_io)?;
    if !SFlag::from_bits_truncate(stat.st_mode).contains(SFlag::S_IFREG) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "journal document is not a regular file",
        ));
    }
    Ok(File::from(file))
}

#[cfg(unix)]
fn require_entry_kind(directory: &OwnedFd, name: &OsStr, required: SFlag) -> io::Result<()> {
    let stat = fstatat(directory, name, AtFlags::AT_SYMLINK_NOFOLLOW).map_err(nix_io)?;
    let actual = SFlag::from_bits_truncate(stat.st_mode);
    if actual.contains(SFlag::S_IFLNK) {
        return Err(io::Error::from_raw_os_error(nix::libc::ELOOP));
    }
    if !actual.contains(required) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "journal document path has the wrong entry type",
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn nix_io(error: nix::errno::Errno) -> io::Error {
    io::Error::from_raw_os_error(error as i32)
}

#[cfg(windows)]
fn open_components(root: &Path, components: &[&OsStr], follow_parent: bool) -> io::Result<File> {
    let directory = OpenOptions::new()
        .read(true)
        .custom_flags(
            FILE_FLAG_BACKUP_SEMANTICS
                | if follow_parent {
                    0
                } else {
                    FILE_FLAG_OPEN_REPARSE_POINT
                },
        )
        .open(root)?;
    let metadata = directory.metadata()?;
    if !metadata.file_type().is_dir()
        || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "body source root is not a non-reparse directory",
        ));
    }
    open_windows_components(&directory, root, components)
}

#[cfg(windows)]
fn open_windows_components(
    parent: &impl AsHandle,
    parent_diagnostic: &Path,
    components: &[&OsStr],
) -> io::Result<File> {
    let (leaf, directories) = components
        .split_last()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "empty document path"))?;
    open_windows_descendant(parent, parent_diagnostic, directories, leaf)
}

#[cfg(windows)]
fn open_windows_descendant(
    parent: &impl AsHandle,
    parent_diagnostic: &Path,
    directories: &[&OsStr],
    leaf: &OsStr,
) -> io::Result<File> {
    let Some((directory_name, remaining)) = directories.split_first() else {
        return open_windows_regular_file_from_bound_parent(parent, leaf, parent_diagnostic)
            .map_err(flat_directory_io)?
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound));
    };
    let directory = open_windows_flat_directory_bound(parent, directory_name, parent_diagnostic)
        .map_err(flat_directory_io)?
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    open_windows_descendant(
        &directory,
        &parent_diagnostic.join(directory_name),
        remaining,
        leaf,
    )
}

#[cfg(windows)]
fn flat_directory_io(error: solstone_core_journal_io::FlatDirectoryError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error)
}

#[cfg(feature = "full-tests")]
#[test]
fn import_choices_linked_parent_only_for_source_files() {
    #[cfg(unix)]
    use std::os::unix::fs::{symlink as symlink_dir, symlink as symlink_file};
    #[cfg(windows)]
    use std::os::windows::fs::{symlink_dir, symlink_file};
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("folder");
    let link = temp.path().join("link");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("one"), "one").unwrap();
    if let Err(error) = symlink_dir(&folder, &link) {
        if cfg!(windows) && error.raw_os_error() == Some(1314) {
            return;
        }
        panic!("{error}");
    }
    symlink_file(folder.join("one"), folder.join("two")).unwrap();
    assert!(open_descendant_regular(&link, "one").is_err());
    assert!(open_regular_file(&link.join("two")).is_err());
    assert!(open_regular_file(&folder).is_err());
    assert!(open_attachment_file(&link.join("one")).is_err());
    open_attachment_file(&folder.join("one")).unwrap();
    open_regular_file(&link.join("one")).unwrap();
}
