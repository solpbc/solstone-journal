// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Contained operations on a single directory entry.
//!
//! [`remove_dir_all`](crate::removal::remove_dir_all) resolves the *target* it is
//! about to delete, which is right for a recursive tree. `unlink(2)` and
//! `rename(2)` are different: they mutate a **directory entry**, and they do not
//! follow the final path component. So these resolve the **parent** and validate
//! the leaf as a plain component.
//!
//! That is not a stylistic difference, and getting it wrong is measurable:
//! resolving the leaf through [`contained_path`] returns
//! `Err(Io { NotFound, .. })` for a **dangling symlink**, which is
//! indistinguishable at the caller from the `NotFound` a genuinely absent entry
//! produces after `unlink`. A caller that treats the two alike reports *already
//! gone* for an entry still on disk that it failed to remove — and for a
//! whole-segment removal, one dangling symlink inside a segment would make the
//! owner's delete fail forever with a reason that says the file was not there.
//! Resolving the leaf is also over-strict: it refuses a symlink pointing outside
//! the journal, which `unlink` would have removed safely, leaving the entry
//! permanently un-removable.

use std::fs;
use std::io;
#[cfg(unix)]
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};

use crate::errors::PathError;
use crate::paths::{contained_path, path_lexists};

/// Whether a directory entry was there to begin with.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Removed {
    /// The entry existed and this call unlinked it.
    Unlinked,
    /// The entry was already absent. Nothing was removed by this call.
    ///
    /// ⛔ Callers reporting to an owner must not describe this as a removal they
    /// performed. It is the difference between *"I deleted this"* and *"this was
    /// already gone"*, and a receipt that conflates them describes a run that did
    /// not happen.
    AlreadyAbsent,
}

/// Split a journal-relative path into its parent's rel and its leaf name.
///
/// A single-component `rel` has the journal root as its parent, expressed as the
/// empty string, which [`contained_path`] rejects — so the root is resolved
/// directly for that case.
fn split_leaf(rel: &str) -> Result<(Option<&str>, &str), PathError> {
    let trimmed = rel.trim_end_matches('/');
    let leaf = trimmed.rsplit('/').next().unwrap_or_default();
    if leaf.is_empty() || leaf == "." || leaf == ".." {
        return Err(PathError::InvalidRelativePath {
            rel: rel.to_owned(),
            message: "journal path must end in a plain component",
        });
    }
    let parent = trimmed
        .len()
        .checked_sub(leaf.len())
        .and_then(|end| end.checked_sub(1))
        .map(|end| &trimmed[..end]);
    Ok((parent.filter(|value| !value.is_empty()), leaf))
}

/// Resolve `rel`'s parent below `root` and return `parent/leaf`.
///
/// The parent is resolved through [`contained_path`] immediately before the
/// caller's syscall, so a symlinked parent that escapes the journal is refused
/// while a symlinked *leaf* stays operable.
fn contained_entry(root: &Path, rel: &str) -> Result<PathBuf, PathError> {
    let (parent, leaf) = split_leaf(rel)?;
    let directory = match parent {
        Some(parent) => contained_path(root, parent)?,
        // A single-component entry sits in the journal root, whose containment is
        // trivially satisfied. `contained_path` cannot express it: it rejects `.`
        // and the empty string, so resolve the root itself.
        None => fs::canonicalize(root).map_err(|source| PathError::Io {
            path: root.to_path_buf(),
            source,
        })?,
    };
    Ok(directory.join(leaf))
}

/// Remove the single entry `rel` below `root`, reporting whether it was there.
///
/// ⚠ Unlike [`remove_dir_all`](crate::removal::remove_dir_all), an absent target
/// is **not** silently a success: it returns [`Removed::AlreadyAbsent`] so a
/// caller can describe its own run truthfully. ⛔ And an entry this call could
/// not *inspect* is an error, never an absence — see [`Removed::AlreadyAbsent`].
///
/// Removes the entry, not what it points at: a symlink is unlinked even when its
/// target lies outside the journal.
pub fn remove_file(root: &Path, rel: &str) -> Result<Removed, PathError> {
    let path = contained_entry(root, rel)?;
    // ⛔ Never `unwrap_or(false)`. `path_lexists` reports an inspection failure
    // (a permission error on the parent, say) as `Err`, and folding that into
    // "absent" would authorize an irreversible claim about a file nothing looked
    // at. Unknown is not no.
    if !path_lexists(&path)? {
        return Ok(Removed::AlreadyAbsent);
    }
    match fs::remove_file(&path) {
        Ok(()) => Ok(Removed::Unlinked),
        // Lost a race with another remover between the check and the syscall.
        // Reported as the absence it is, not as a removal this call performed.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Removed::AlreadyAbsent),
        Err(source) => Err(PathError::Io { path, source }),
    }
}

/// Remove a single system-internal file immediately without leaving a delete-pending
/// directory entry on NTFS when another handle holds it open with `FILE_SHARE_DELETE`.
///
/// Owner experience data must still route through `solstone-core-removals`. Callers
/// must verify parent containment separately before calling this helper. Symlinks
/// (including dangling symlinks) are unlinked directly without following the leaf;
/// directories are refused.
#[cfg(unix)]
pub fn remove_file_immediate(path: &Path) -> io::Result<Removed> {
    match fs::remove_file(path) {
        Ok(()) => Ok(Removed::Unlinked),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Removed::AlreadyAbsent),
        Err(error) => Err(error),
    }
}

#[cfg(any(windows, test))]
const WIN32_ERROR_INVALID_FUNCTION: i32 = 1;
#[cfg(any(windows, test))]
const WIN32_ERROR_NOT_SUPPORTED: i32 = 50;
#[cfg(any(windows, test))]
const WIN32_ERROR_INVALID_PARAMETER: i32 = 87;

#[cfg(any(windows, test))]
fn should_fallback_to_legacy_disposition(raw_os_error: Option<i32>) -> bool {
    matches!(
        raw_os_error,
        Some(
            WIN32_ERROR_INVALID_FUNCTION
                | WIN32_ERROR_NOT_SUPPORTED
                | WIN32_ERROR_INVALID_PARAMETER
        )
    )
}

/// Remove a single system-internal file immediately using NTFS POSIX delete semantics
/// when supported, falling back to legacy delete-on-close only on filesystems that do
/// not implement `FileDispositionInfoEx`.
#[cfg(windows)]
pub fn remove_file_immediate(path: &Path) -> io::Result<Removed> {
    use std::mem::size_of;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        DELETE, FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
        FILE_DISPOSITION_INFO, FILE_DISPOSITION_INFO_EX, FILE_FLAG_OPEN_REPARSE_POINT,
        FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FileDispositionInfo,
        FileDispositionInfoEx, SetFileInformationByHandle,
    };

    // Omitting FILE_FLAG_BACKUP_SEMANTICS refuses directories, and
    // FILE_FLAG_OPEN_REPARSE_POINT unlinks symlinks without following targets.
    let file = match fs::OpenOptions::new()
        .access_mode(DELETE)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Removed::AlreadyAbsent),
        Err(error) => return Err(error),
    };

    let posix = FILE_DISPOSITION_INFO_EX {
        Flags: FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS,
    };
    // SAFETY: `file` is a valid handle opened with DELETE access and `posix` is an
    // initialized `FILE_DISPOSITION_INFO_EX` of the declared byte size.
    #[allow(unsafe_code)]
    let mut set = unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfoEx,
            (&posix as *const FILE_DISPOSITION_INFO_EX).cast(),
            size_of::<FILE_DISPOSITION_INFO_EX>() as u32,
        )
    };
    if set == 0 {
        let first_error = io::Error::last_os_error();
        if !should_fallback_to_legacy_disposition(first_error.raw_os_error()) {
            return Err(first_error);
        }
        let legacy = FILE_DISPOSITION_INFO { DeleteFile: true };
        // SAFETY: as above, with the legacy disposition structure for filesystems
        // without POSIX delete semantics.
        #[allow(unsafe_code)]
        let retried = unsafe {
            SetFileInformationByHandle(
                file.as_raw_handle(),
                FileDispositionInfo,
                (&legacy as *const FILE_DISPOSITION_INFO).cast(),
                size_of::<FILE_DISPOSITION_INFO>() as u32,
            )
        };
        set = retried;
    }
    if set == 0 {
        return Err(io::Error::last_os_error());
    }
    drop(file);
    Ok(Removed::Unlinked)
}

/// Rename `from_rel` to `to_rel`, both contained below `root`.
///
/// Both ends' parents are resolved immediately before the syscall, because
/// `rename(2)` follows symlinks in prefix components.
///
/// ⛔ **Does not inspect the destination.** `rename(2)` silently replaces an
/// existing empty directory and fails `ENOTEMPTY` on a non-empty one, so a caller
/// staging owner data owns the collision refusal. Losing that refusal destroys
/// whatever occupied the destination.
pub fn rename_within(root: &Path, from_rel: &str, to_rel: &str) -> Result<(), PathError> {
    let from = contained_entry(root, from_rel)?;
    let to = contained_entry(root, to_rel)?;
    fs::rename(&from, &to).map_err(|source| PathError::Io { path: from, source })
}

/// Flush the directory `dir_rel`'s own entries to disk.
///
/// 🔴 Returns its error. The crate's internal `fsync_dir` warns and returns
/// success, which cannot carry a durability claim: if a record says a removal
/// happened at a given moment, the removal has to be durable at that moment.
/// `fsync` on a file does not persist the directory entry naming it, so a
/// caller that has just unlinked something and intends to say so must call this.
///
/// ⚠ Takes the **directory's** own rel, not a file's. A parameter meaning
/// "the parent of this file" invites a caller to sync the wrong directory and be
/// told `Ok`.
///
/// On Windows there is no documented directory-entry flush, so this is the
/// documented no-op of the filesystem contract: it confirms `dir_rel` is still a
/// contained directory and flushes nothing. A Windows success therefore makes no
/// claim about the durability of the directory entry.
pub fn sync_dir(root: &Path, dir_rel: &str) -> Result<(), PathError> {
    let path = contained_path(root, dir_rel)?;
    sync_contained_directory(&path).map_err(|source| PathError::Io { path, source })
}

/// How many names the file at `path` has, the leaf's own if it is a link.
///
/// For a caller that keeps a second name for a file and must know whether its
/// name is now the last one: one means nothing else in the filesystem holds
/// those bytes.
#[cfg(unix)]
pub fn link_count(path: &Path) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    Ok(fs::symlink_metadata(path)?.nlink())
}

/// How many names the file at `path` has, the leaf's own if it is a link.
#[cfg(windows)]
pub fn link_count(path: &Path) -> io::Result<u64> {
    use std::os::windows::io::AsRawHandle;
    crate::windows_identity::file_link_count(open_attributes(path)?.as_raw_handle())
}

/// Whether `left` and `right` name the same file, neither leaf followed.
#[cfg(unix)]
pub fn same_file(left: &Path, right: &Path) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let (left, right) = (fs::symlink_metadata(left)?, fs::symlink_metadata(right)?);
    Ok(left.dev() == right.dev() && left.ino() == right.ino())
}

/// Whether `left` and `right` name the same file, neither leaf followed.
#[cfg(windows)]
pub fn same_file(left: &Path, right: &Path) -> io::Result<bool> {
    let identity =
        |path: &Path| crate::windows_identity::windows_file_identity(&open_attributes(path)?);
    Ok(identity(left)? == identity(right)?)
}

#[cfg(windows)]
fn open_attributes(path: &Path) -> io::Result<fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_READ_ATTRIBUTES: u32 = 0x80;
    const FILE_SHARE_ALL: u32 = 0x1 | 0x2 | 0x4;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_ALL)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

#[cfg(not(windows))]
fn sync_contained_directory(path: &Path) -> io::Result<()> {
    fs::File::open(path)?.sync_all()
}

// `File::open` on a directory is always refused on Windows ("Access is denied"),
// which made every owner-approved removal report itself as not removed after it
// had removed the file.
#[cfg(windows)]
fn sync_contained_directory(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        Ok(())
    } else {
        Err(io::Error::other("not a directory"))
    }
}

/// Flush the journal root's entries, including newly created domain directories.
#[cfg(unix)]
pub fn sync_root(root: &Path) -> Result<(), PathError> {
    fs::File::open(root)
        .and_then(|directory| directory.sync_all())
        .map_err(|source| PathError::Io {
            path: root.to_owned(),
            source,
        })
}

/// Flush an already-bound directory's own entries to disk.
///
/// Returns its error. This never opens a directory via `AT_FDCWD`.
#[cfg(unix)]
pub(crate) fn sync_dir_bound(directory: &impl AsFd) -> Result<(), io::Error> {
    nix::unistd::fsync(directory).map_err(|error| io::Error::from_raw_os_error(error as i32))
}

#[cfg(all(test, windows))]
mod windows_tests {
    use std::fs;

    use super::*;
    use crate::test_support::TempDir;

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "tests of the removal primitives themselves"
    )]
    fn a_contained_directory_syncs_on_windows() {
        let temporary = TempDir::new();
        fs::create_dir_all(
            temporary
                .path()
                .join("chronicle/20260922/import.audio/120010_3"),
        )
        .unwrap();
        fs::write(
            temporary
                .path()
                .join("chronicle/20260922/import.audio/120010_3/imported_audio.wav"),
            b"bytes",
        )
        .unwrap();
        assert_eq!(
            remove_file(
                temporary.path(),
                "chronicle/20260922/import.audio/120010_3/imported_audio.wav"
            )
            .unwrap(),
            Removed::Unlinked
        );
        sync_dir(temporary.path(), "chronicle/20260922/import.audio/120010_3").unwrap();
    }

    #[test]
    fn a_file_or_absent_directory_does_not_sync_on_windows() {
        let temporary = TempDir::new();
        fs::write(temporary.path().join("file"), b"bytes").unwrap();
        assert!(sync_dir(temporary.path(), "file").is_err());
        assert!(sync_dir(temporary.path(), "absent").is_err());
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "tests of the removal primitives themselves"
    )]
    fn remove_file_immediate_unlinks_name_while_reader_handle_is_open_on_windows() {
        use windows_sys::Win32::Foundation::{
            ERROR_ACCESS_DENIED, ERROR_INVALID_FUNCTION, ERROR_INVALID_PARAMETER,
            ERROR_NOT_SUPPORTED, ERROR_SHARING_VIOLATION,
        };

        assert_eq!(WIN32_ERROR_INVALID_FUNCTION, ERROR_INVALID_FUNCTION as i32);
        assert_eq!(WIN32_ERROR_NOT_SUPPORTED, ERROR_NOT_SUPPORTED as i32);
        assert_eq!(
            WIN32_ERROR_INVALID_PARAMETER,
            ERROR_INVALID_PARAMETER as i32
        );
        assert!(!should_fallback_to_legacy_disposition(Some(
            ERROR_ACCESS_DENIED as i32
        )));
        assert!(!should_fallback_to_legacy_disposition(Some(
            ERROR_SHARING_VIOLATION as i32
        )));

        let temporary = TempDir::new();
        let file_path = temporary.path().join("record.json");
        fs::write(&file_path, b"first").unwrap();
        let dir_path = temporary.path().join("subdir");
        fs::create_dir(&dir_path).unwrap();

        assert!(remove_file_immediate(&dir_path).is_err());
        assert_eq!(
            remove_file_immediate(&temporary.path().join("missing.json")).unwrap(),
            Removed::AlreadyAbsent
        );

        let reader = fs::File::open(&file_path).unwrap();
        assert_eq!(
            remove_file_immediate(&file_path).unwrap(),
            Removed::Unlinked
        );
        assert!(!file_path.exists());
        let remaining: Vec<_> = fs::read_dir(temporary.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(remaining, vec![std::ffi::OsString::from("subdir")]);
        assert_eq!(
            remove_file_immediate(&file_path).unwrap(),
            Removed::AlreadyAbsent
        );
        fs::write(&file_path, b"second").unwrap();
        assert_eq!(fs::read(&file_path).unwrap(), b"second");
        drop(reader);
    }
}

#[cfg(test)]
mod immediate_unlink_tests {
    use super::*;

    #[test]
    fn windows_posix_delete_fallback_classifier_only_matches_unsupported_fs_codes() {
        assert!(should_fallback_to_legacy_disposition(Some(
            WIN32_ERROR_INVALID_FUNCTION
        )));
        assert!(should_fallback_to_legacy_disposition(Some(
            WIN32_ERROR_NOT_SUPPORTED
        )));
        assert!(should_fallback_to_legacy_disposition(Some(
            WIN32_ERROR_INVALID_PARAMETER
        )));
        // ERROR_ACCESS_DENIED (5) and ERROR_SHARING_VIOLATION (32) must never fall back.
        assert!(!should_fallback_to_legacy_disposition(Some(5)));
        assert!(!should_fallback_to_legacy_disposition(Some(32)));
        assert!(!should_fallback_to_legacy_disposition(None));
    }
}

#[cfg(all(test, unix))]
#[allow(
    clippy::disallowed_methods,
    reason = "tests of the removal primitives themselves"
)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::TempDir;

    fn journal() -> TempDir {
        let temporary = TempDir::new();
        fs::create_dir_all(temporary.path().join("chronicle/20260805/field.audio")).unwrap();
        temporary
    }

    #[test]
    fn removes_a_contained_entry_and_reports_it() {
        let temporary = journal();
        let rel = "chronicle/20260805/field.audio/audio.flac";
        fs::write(temporary.path().join(rel), b"bytes").unwrap();
        assert_eq!(
            remove_file(temporary.path(), rel).unwrap(),
            Removed::Unlinked
        );
        assert!(!temporary.path().join(rel).exists());
    }

    #[test]
    fn an_absent_entry_is_reported_as_already_absent_not_as_a_removal() {
        let temporary = journal();
        assert_eq!(
            remove_file(temporary.path(), "chronicle/20260805/field.audio/gone.flac").unwrap(),
            Removed::AlreadyAbsent
        );
    }

    /// A dangling symlink is present and removable, and must not read as absent.
    ///
    /// Resolving the leaf through `contained_path` yields `Err(Io { NotFound })`
    /// here, which is exactly what an absent entry looks like to a caller.
    #[test]
    fn a_dangling_symlink_is_removed_and_never_reported_as_absent() {
        let temporary = journal();
        let rel = "chronicle/20260805/field.audio/dangling.flac";
        symlink("/nonexistent/target", temporary.path().join(rel)).unwrap();
        assert_eq!(
            remove_file(temporary.path(), rel).unwrap(),
            Removed::Unlinked,
            "a dangling symlink is an entry that exists; removing it is a removal"
        );
        assert!(!path_lexists(&temporary.path().join(rel)).unwrap());
    }

    /// `unlink` does not follow the final component, so an escaping symlink leaf
    /// is removable — refusing it would leave the entry permanently stuck.
    #[test]
    fn a_symlink_leaf_pointing_outside_the_journal_is_removed_not_refused() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        fs::create_dir_all(root.join("chronicle/20260805/field.audio")).unwrap();
        let outside = temporary.path().join("outside.flac");
        fs::write(&outside, b"survives").unwrap();
        let rel = "chronicle/20260805/field.audio/escaping.flac";
        symlink(&outside, root.join(rel)).unwrap();

        assert_eq!(remove_file(&root, rel).unwrap(), Removed::Unlinked);
        assert!(!path_lexists(&root.join(rel)).unwrap());
        assert!(outside.exists(), "the target outside the journal survives");
        assert_eq!(fs::read(&outside).unwrap(), b"survives");
    }

    #[test]
    fn a_symlinked_parent_escaping_the_journal_is_refused() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        fs::create_dir_all(root.join("chronicle/20260805")).unwrap();
        let outside = temporary.path().join("elsewhere");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("audio.flac"), b"keep").unwrap();
        symlink(&outside, root.join("chronicle/20260805/field.audio")).unwrap();

        let error = remove_file(&root, "chronicle/20260805/field.audio/audio.flac").unwrap_err();
        assert!(matches!(error, PathError::Escape(_)), "got {error:?}");
        assert!(outside.join("audio.flac").exists());
    }

    #[test]
    fn a_literal_escape_is_refused() {
        let temporary = journal();
        let error = remove_file(temporary.path(), "chronicle/../../outside.flac").unwrap_err();
        assert!(
            matches!(
                error,
                PathError::Escape(_) | PathError::InvalidRelativePath { .. }
            ),
            "got {error:?}"
        );
    }

    #[test]
    fn a_single_component_entry_resolves_against_the_journal_root() {
        let temporary = journal();
        fs::write(temporary.path().join("tombstone.json"), b"{}").unwrap();
        assert_eq!(
            remove_file(temporary.path(), "tombstone.json").unwrap(),
            Removed::Unlinked
        );
    }

    #[test]
    fn a_trailing_component_that_is_not_plain_is_refused() {
        let temporary = journal();
        for rel in ["chronicle/20260805/.", "chronicle/20260805/..", ""] {
            assert!(remove_file(temporary.path(), rel).is_err(), "{rel:?}");
        }
    }

    #[test]
    fn renames_within_the_journal_and_moves_the_bytes() {
        let temporary = journal();
        let from = "chronicle/20260805/field.audio/070000_17";
        let to = "chronicle/20260805/field.audio/.removing_070000_17";
        fs::create_dir_all(temporary.path().join(from)).unwrap();
        fs::write(temporary.path().join(from).join("audio.flac"), b"bytes").unwrap();

        rename_within(temporary.path(), from, to).unwrap();

        assert!(!temporary.path().join(from).exists());
        assert_eq!(
            fs::read(temporary.path().join(to).join("audio.flac")).unwrap(),
            b"bytes"
        );
    }

    #[test]
    fn a_rename_whose_source_parent_escapes_is_refused() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        fs::create_dir_all(root.join("chronicle/20260805")).unwrap();
        let outside = temporary.path().join("elsewhere");
        fs::create_dir_all(outside.join("070000_17")).unwrap();
        symlink(&outside, root.join("chronicle/20260805/field.audio")).unwrap();

        let error = rename_within(
            &root,
            "chronicle/20260805/field.audio/070000_17",
            "chronicle/20260805/field.audio/.removing_070000_17",
        )
        .unwrap_err();
        assert!(matches!(error, PathError::Escape(_)), "got {error:?}");
        assert!(outside.join("070000_17").exists());
    }

    #[test]
    fn a_rename_whose_destination_parent_escapes_is_refused() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        fs::create_dir_all(root.join("chronicle/20260805/field.audio/070000_17")).unwrap();
        let outside = temporary.path().join("elsewhere");
        fs::create_dir_all(&outside).unwrap();
        symlink(&outside, root.join("chronicle/20260805/away")).unwrap();

        let error = rename_within(
            &root,
            "chronicle/20260805/field.audio/070000_17",
            "chronicle/20260805/away/070000_17",
        )
        .unwrap_err();
        assert!(matches!(error, PathError::Escape(_)), "got {error:?}");
        assert!(
            temporary
                .path()
                .join("journal/chronicle/20260805/field.audio/070000_17")
                .exists()
        );
    }

    #[test]
    fn syncs_an_existing_directory() {
        let temporary = journal();
        sync_dir(temporary.path(), "chronicle/20260805/field.audio").unwrap();
    }

    #[test]
    fn sync_dir_bound_syncs_an_open_directory() {
        use nix::fcntl::{AT_FDCWD, OFlag, openat};
        use nix::sys::stat::Mode;

        let temporary = journal();
        let directory = openat(
            AT_FDCWD,
            &temporary.path().join("chronicle/20260805/field.audio"),
            OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_CLOEXEC | OFlag::O_NOFOLLOW,
            Mode::empty(),
        )
        .unwrap();
        sync_dir_bound(&directory).unwrap();
    }

    /// A missing directory is an error, not a silent success.
    ///
    /// This is the route pinned deliberately: a *regular file* passed here
    /// returns `Ok` on Linux, so a "the parent is a file" test proves nothing, and
    /// a mode-`0o000` directory succeeds under root.
    #[test]
    fn syncing_a_missing_directory_returns_its_error() {
        let temporary = journal();
        let error = sync_dir(temporary.path(), "chronicle/20260806/field.audio").unwrap_err();
        assert!(
            matches!(
                error,
                PathError::Io { .. } | PathError::Escape(_) | PathError::InvalidRelativePath { .. }
            ),
            "got {error:?}"
        );
    }

    #[test]
    fn remove_file_immediate_handles_regular_missing_directory_and_symlinks() {
        let temporary = journal();
        let file = temporary.path().join("regular.json");
        fs::write(&file, b"payload").unwrap();
        assert_eq!(remove_file_immediate(&file).unwrap(), Removed::Unlinked);
        assert!(!file.exists());
        assert_eq!(
            remove_file_immediate(&file).unwrap(),
            Removed::AlreadyAbsent
        );

        let dir = temporary.path().join("dir");
        fs::create_dir(&dir).unwrap();
        assert!(remove_file_immediate(&dir).is_err());
        assert!(dir.is_dir());

        let target = temporary.path().join("target.json");
        fs::write(&target, b"survives").unwrap();
        let link = temporary.path().join("link.json");
        symlink(&target, &link).unwrap();
        assert_eq!(remove_file_immediate(&link).unwrap(), Removed::Unlinked);
        assert!(!path_lexists(&link).unwrap());
        assert_eq!(fs::read(&target).unwrap(), b"survives");

        let dangling = temporary.path().join("dangling.json");
        symlink("/nonexistent/target", &dangling).unwrap();
        assert_eq!(remove_file_immediate(&dangling).unwrap(), Removed::Unlinked);
        assert!(!path_lexists(&dangling).unwrap());
    }
}
