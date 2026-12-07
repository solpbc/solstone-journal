// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bounded, symlink-refusing file and directory helpers for `<journal_root>/tiles/**`.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use solstone_core_journal_io::create_directory_with_mode;

fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
            return true;
        }
    }
    false
}

/// Join a single normal path segment onto `dir` lexically without dereferencing
/// symlinks, so subsequent `symlink_metadata`, `O_NOFOLLOW`, and
/// `FILE_FLAG_OPEN_REPARSE_POINT` checks refuse both escaping and in-root
/// symlinks.
pub(crate) fn join_safe_segment(dir: &Path, name: &str) -> Result<PathBuf, String> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
    {
        return Err(format!("invalid path segment: {name:?}"));
    }
    let mut comps = Path::new(name).components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(_)), None) => Ok(dir.join(name)),
        _ => Err(format!("invalid path segment: {name:?}")),
    }
}

/// Fail closed when `path` already exists as a symlink, reparse point, or
/// non-regular file.
pub(crate) fn refuse_existing_symlink(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() => {
            Err("refusing symlink or non-regular file".to_owned())
        }
        Ok(_) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("cannot inspect target file: {err}")),
    }
}

/// Outcome of a single bounded no-follow regular-file read.
#[derive(Debug)]
pub(crate) enum BoundedFileRead {
    Absent,
    Present(Vec<u8>),
    /// The file was a symlink, non-regular file, exceeded `max_bytes`, had a
    /// non-directory ancestor, or suffered an I/O error.
    Invalid(String),
}

/// Check that every existing directory component from `root` down through
/// `rel_components` is a real directory (not a symlink or non-directory file).
/// Returns `Ok(true)` if the final directory exists as a real directory,
/// `Ok(false)` if any component is absent (with real directory ancestors above
/// it), or `Err(reason)` if a symlink or non-directory sits in the way.
pub(crate) fn probe_real_dir_chain(root: &Path, rel_components: &[&str]) -> Result<bool, String> {
    let mut current = root.to_path_buf();
    for &part in rel_components {
        current = join_safe_segment(&current, part)?;
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) {
                    return Err(format!("refusing symlink directory component: {part}"));
                }
                if !meta.file_type().is_dir() {
                    return Err(format!("expected directory component: {part}"));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(err) => return Err(format!("cannot inspect directory component {part}: {err}")),
        }
    }
    Ok(true)
}

/// Ensure every directory component from `root` down through `rel_components`
/// exists as a real owner-only (`0o700`) directory, refusing symlinks or
/// non-directory files at every step.
pub(crate) fn ensure_real_dir_chain_0700(
    root: &Path,
    rel_components: &[&str],
) -> Result<PathBuf, String> {
    let mut current = root.to_path_buf();
    for &part in rel_components {
        current = join_safe_segment(&current, part)?;
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) {
                    return Err(format!("refusing symlink directory component: {part}"));
                }
                if !meta.file_type().is_dir() {
                    return Err(format!("expected directory component: {part}"));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                create_directory_with_mode(&current, 0o700)
                    .map_err(|e| format!("create directory {part}: {e}"))?;
                // Re-check post-create to reject races replacing with a symlink.
                let meta = fs::symlink_metadata(&current)
                    .map_err(|e| format!("verify directory {part}: {e}"))?;
                if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                    return Err(format!("non-directory appeared at {part}"));
                }
            }
            Err(err) => return Err(format!("cannot inspect directory component {part}: {err}")),
        }
    }
    Ok(current)
}

/// Open a regular file strictly without following symlinks and read at most
/// `max_bytes`. Absence is determined from the single open call (no TOCTOU
/// between `read` and `exists`).
pub(crate) fn read_regular_nofollow_bounded(path: &Path, max_bytes: usize) -> BoundedFileRead {
    #[cfg(unix)]
    let open_res = {
        use nix::errno::Errno;
        use nix::fcntl::{AT_FDCWD, OFlag, openat};
        use nix::sys::stat::Mode;

        let flags = OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_NONBLOCK;
        match openat(AT_FDCWD, path, flags, Mode::empty()) {
            Ok(fd) => Ok(File::from(fd)),
            Err(Errno::ENOENT) => return BoundedFileRead::Absent,
            Err(Errno::ELOOP) => {
                return BoundedFileRead::Invalid("refusing symlink".to_owned());
            }
            Err(Errno::ENOTDIR) => {
                return BoundedFileRead::Invalid("ancestor is not a directory".to_owned());
            }
            Err(err) => Err(io::Error::from(err)),
        }
    };

    #[cfg(windows)]
    let open_res = {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        match fs::OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
        {
            Ok(file) => match file.metadata() {
                Ok(meta)
                    if meta.file_type().is_symlink()
                        || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0 =>
                {
                    return BoundedFileRead::Invalid("refusing symlink".to_owned());
                }
                Ok(_) => Ok(file),
                Err(err) => Err(err),
            },
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return BoundedFileRead::Absent;
            }
            Err(err) => Err(err),
        }
    };

    let file = match open_res {
        Ok(file) => file,
        Err(err) => return BoundedFileRead::Invalid(format!("open failed: {err}")),
    };

    let meta = match file.metadata() {
        Ok(meta) => meta,
        Err(err) => return BoundedFileRead::Invalid(format!("fstat failed: {err}")),
    };
    if !meta.file_type().is_file() {
        return BoundedFileRead::Invalid("not a regular file".to_owned());
    }
    if meta.len() > max_bytes as u64 {
        return BoundedFileRead::Invalid(format!(
            "file size {} exceeds limit {}",
            meta.len(),
            max_bytes
        ));
    }

    let cap = usize::try_from(meta.len())
        .unwrap_or(max_bytes)
        .min(max_bytes);
    let mut buf = Vec::with_capacity(cap);
    let limit = (max_bytes as u64).saturating_add(1);
    if let Err(err) = file.take(limit).read_to_end(&mut buf) {
        return BoundedFileRead::Invalid(format!("read failed: {err}"));
    }
    if buf.len() > max_bytes {
        return BoundedFileRead::Invalid(format!("file exceeds limit {max_bytes}"));
    }
    BoundedFileRead::Present(buf)
}

/// Remove a regular file (or symlink link itself without following it),
/// ignoring `NotFound`.
pub(crate) fn remove_entry_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

/// Remove a staging subdirectory recursively without following symlinks.
pub(crate) fn remove_dir_tree_nofollow(dir: &Path) -> io::Result<()> {
    let meta = match fs::symlink_metadata(dir) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return remove_entry_if_present(dir);
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let child = entry.path();
        let child_type = entry.file_type()?;
        if child_type.is_symlink() || !child_type.is_dir() {
            remove_entry_if_present(&child)?;
        } else {
            remove_dir_tree_nofollow(&child)?;
        }
    }
    match fs::remove_dir(dir) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

/// Open an existing regular file for read+write without following symlinks, or
/// create a new `0o600` regular file if absent.
pub(crate) fn open_rw_nofollow_0600(path: &Path) -> io::Result<File> {
    #[cfg(unix)]
    {
        use nix::fcntl::{AT_FDCWD, OFlag, openat};
        use nix::sys::stat::Mode;

        let flags = OFlag::O_RDWR | OFlag::O_CREAT | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC;
        let mode = Mode::from_bits_truncate(0o600);
        let fd = openat(AT_FDCWD, path, flags, mode).map_err(io::Error::from)?;
        let file = File::from(fd);
        let meta = file.metadata()?;
        if !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Ok(file)
    }

    #[cfg(windows)]
    {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)?;
        let meta = file.metadata()?;
        if meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
            || !meta.file_type().is_file()
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "refusing symlink or non-regular file",
            ));
        }
        Ok(file)
    }
}

/// Read Unix `(dev, ino)` or Windows file identity alongside `(mtime, len)`
/// strictly via `symlink_metadata` (never following symlinks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NoFollowFileStamp {
    pub(crate) len: u64,
    pub(crate) mtime: Option<std::time::SystemTime>,
    #[cfg(unix)]
    pub(crate) dev: u64,
    #[cfg(unix)]
    pub(crate) ino: u64,
    #[cfg(unix)]
    pub(crate) ctime: i64,
    #[cfg(unix)]
    pub(crate) ctime_nsec: i64,
    #[cfg(windows)]
    pub(crate) win_id: Option<solstone_core_journal_io::WindowsFileIdentity>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StampProbe {
    Absent,
    Regular(NoFollowFileStamp),
    Invalid,
}

pub(crate) fn probe_file_stamp_nofollow(root: &Path, dir: &str, file: &str) -> StampProbe {
    match probe_real_dir_chain(root, &[dir]) {
        Ok(true) => {}
        Ok(false) => return StampProbe::Absent,
        Err(_) => return StampProbe::Invalid,
    }
    let Ok(dir_path) = join_safe_segment(root, dir) else {
        return StampProbe::Invalid;
    };
    let Ok(path) = join_safe_segment(&dir_path, file) else {
        return StampProbe::Invalid;
    };
    let meta = match fs::symlink_metadata(&path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return StampProbe::Absent,
        Err(_) => return StampProbe::Invalid,
    };
    if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return StampProbe::Invalid;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        StampProbe::Regular(NoFollowFileStamp {
            len: meta.len(),
            mtime: meta.modified().ok(),
            dev: meta.dev(),
            ino: meta.ino(),
            ctime: meta.ctime(),
            ctime_nsec: meta.ctime_nsec(),
        })
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        const FILE_READ_ATTRIBUTES: u32 = 0x80;
        const FILE_SHARE_ALL: u32 = 0x1 | 0x2 | 0x4;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        let file = match fs::OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_ALL)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path)
        {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return StampProbe::Absent,
            Err(_) => return StampProbe::Invalid,
        };
        let Ok(file_meta) = file.metadata() else {
            return StampProbe::Invalid;
        };
        if file_meta.file_type().is_symlink()
            || (file_meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
            || !file_meta.file_type().is_file()
        {
            return StampProbe::Invalid;
        }
        let win_id = solstone_core_journal_io::windows_file_identity(&file).ok();
        StampProbe::Regular(NoFollowFileStamp {
            len: file_meta.len(),
            mtime: file_meta.modified().ok(),
            win_id,
        })
    }
}
