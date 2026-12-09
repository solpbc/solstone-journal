// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Account-scoped executable component paths, scoped symlink/reparse checks,
//! whole-root disjointness verification, and safe staging cleanup.

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::fs;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::io;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::path::Component;
use std::path::{Path, PathBuf};

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::spec::ComponentArchiveFormat;
use crate::spec::{COMPONENTS_SUBDIR, SPEECH_WORKER_SUBDIR};

/// Account-scoped executable component family root:
/// `<data_root>/components/speech-worker`.
#[must_use]
pub fn components_root(data_root: &Path) -> PathBuf {
    data_root.join(COMPONENTS_SUBDIR).join(SPEECH_WORKER_SUBDIR)
}

/// Content-addressed published generation directory:
/// `<data_root>/components/speech-worker/<manifest_sha256>`.
#[must_use]
pub fn component_dir(data_root: &Path, manifest_sha256: &str) -> PathBuf {
    components_root(data_root).join(manifest_sha256)
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn fetch_root(data_root: &Path) -> PathBuf {
    components_root(data_root).join(".fetch")
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn fetch_archive_path(
    data_root: &Path,
    archive_sha256: &str,
    format: ComponentArchiveFormat,
) -> PathBuf {
    let prefix = &archive_sha256[..archive_sha256.len().min(16)];
    fetch_root(data_root)
        .join(prefix)
        .join(format.fetch_filename())
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn staging_root(data_root: &Path) -> PathBuf {
    components_root(data_root).join(".staging")
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn locks_root(data_root: &Path) -> PathBuf {
    components_root(data_root).join(".locks")
}

/// Target path passed to `hold_lock_checked` for `C1` (creates `.locks/install.lock`).
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn install_lock_path(data_root: &Path) -> PathBuf {
    locks_root(data_root).join("install")
}

/// Target path passed to `hold_shared_lock` / `hold_lock` for `C2`
/// (creates `.locks/<manifest_sha256>.use.lock`).
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn use_lock_path(data_root: &Path, manifest_sha256: &str) -> PathBuf {
    locks_root(data_root).join(format!("{manifest_sha256}.use"))
}

/// Returns `true` for symlinks on all platforms and reparse points on Windows.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn is_reparse_or_symlink(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn has_parent_dir_component(path: &Path) -> bool {
    path.components().any(|c| matches!(c, Component::ParentDir))
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn check_existing_plain_dir(
    path: &Path,
    err_code: &'static str,
) -> Result<(), &'static str> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if !meta.file_type().is_dir() || is_reparse_or_symlink(&meta) {
                return Err(err_code);
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(err_code),
    }
}

/// Verify that an owned subdirectory chain under `<components_root>` contains no
/// symlinks/reparse points or non-directory entries before creating it with `0o700`.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn ensure_owned_plain_dir(
    data_root: &Path,
    subdirs: &[&str],
) -> Result<PathBuf, &'static str> {
    let mut cursor = components_root(data_root);
    for seg in subdirs {
        cursor.push(seg);
        check_existing_plain_dir(&cursor, "speech_runtime_ancestor_symlink")?;
    }
    create_private_dir_all(&cursor).map_err(|_| "speech_runtime_install_failed")?;
    Ok(cursor)
}

/// Canonicalize the deepest existing ancestor of `path` and append the
/// remaining non-existent normal path components without creating directories.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn resolve_path_without_creating(path: &Path) -> Result<PathBuf, &'static str> {
    if !path.is_absolute() || has_parent_dir_component(path) {
        return Err("speech_runtime_roots_overlap");
    }
    let mut missing_tail: Vec<std::ffi::OsString> = Vec::new();
    let mut cursor = path;
    loop {
        match fs::symlink_metadata(cursor) {
            Ok(_) => {
                let mut resolved = cursor
                    .canonicalize()
                    .map_err(|_| "speech_runtime_roots_overlap")?;
                for seg in missing_tail.into_iter().rev() {
                    resolved.push(seg);
                }
                return Ok(resolved);
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let Some(name) = cursor.file_name() else {
                    return Err("speech_runtime_roots_overlap");
                };
                missing_tail.push(name.to_os_string());
                let Some(parent) = cursor.parent() else {
                    return Err("speech_runtime_roots_overlap");
                };
                cursor = parent;
            }
            Err(_) => return Err("speech_runtime_roots_overlap"),
        }
    }
}

/// Normalize a resolved absolute path for containment comparison.
/// On case-insensitive host filesystems (macOS APFS, Windows NTFS), folds ASCII
/// case so non-existent trailing segments cannot bypass overlap checks via casing.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn comparable_components(path: &Path) -> Vec<String> {
    let fold_case = cfg!(any(target_os = "macos", windows));
    path.components()
        .filter_map(|c| match c {
            Component::CurDir => None,
            other => {
                let s = other.as_os_str().to_string_lossy();
                if fold_case {
                    Some(s.to_ascii_lowercase())
                } else {
                    Some(s.into_owned())
                }
            }
        })
        .collect()
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn paths_overlap(a: &Path, b: &Path) -> bool {
    let ca = comparable_components(a);
    let cb = comparable_components(b);
    let min_len = ca.len().min(cb.len());
    min_len > 0 && ca[..min_len] == cb[..min_len]
}

/// Validate `data_root`, its owned `components`/`speech-worker` subpath, and
/// whole-`<components_root>` disjointness against `cache_root` without creating
/// any directories or rejecting OS parent symlinks (such as macOS `/var -> /private/var`).
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn validate_roots_and_ancestors(
    data_root: &Path,
    cache_root: Option<&Path>,
) -> Result<PathBuf, &'static str> {
    if !data_root.is_absolute() || has_parent_dir_component(data_root) {
        return Err("speech_runtime_roots_overlap");
    }
    let components_dir = data_root.join(COMPONENTS_SUBDIR);
    let speech_worker_dir = components_dir.join(SPEECH_WORKER_SUBDIR);

    check_existing_plain_dir(data_root, "speech_runtime_ancestor_symlink")?;
    check_existing_plain_dir(&components_dir, "speech_runtime_ancestor_symlink")?;
    check_existing_plain_dir(&speech_worker_dir, "speech_runtime_ancestor_symlink")?;

    let comp_resolved = resolve_path_without_creating(&speech_worker_dir)?;

    if let Some(cache) = cache_root {
        if !cache.is_absolute() || has_parent_dir_component(cache) {
            return Err("speech_runtime_roots_overlap");
        }
        // Keep symlinked cache_root handling identical before and after install
        // (matching `solstone_core_speech_wire::verify_disjoint_roots`).
        check_existing_plain_dir(cache, "speech_runtime_roots_overlap")?;
        let cache_resolved = resolve_path_without_creating(cache)?;
        if paths_overlap(&comp_resolved, &cache_resolved) {
            return Err("speech_runtime_roots_overlap");
        }
    }

    Ok(comp_resolved)
}

/// Deepest existing directory ancestor for `path` (does not create directories).
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn existing_ancestor(path: &Path) -> Option<PathBuf> {
    let mut cursor = Some(path);
    while let Some(candidate) = cursor {
        if let Ok(meta) = fs::metadata(candidate)
            && meta.is_dir()
        {
            return Some(candidate.to_path_buf());
        }
        cursor = candidate.parent();
    }
    None
}

/// Read-only check whether `<components_root>/.staging` exists and contains entries.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[must_use]
pub(crate) fn has_staging_orphans(data_root: &Path) -> bool {
    let staging = staging_root(data_root);
    let Ok(meta) = fs::symlink_metadata(&staging) else {
        return false;
    };
    if !meta.file_type().is_dir() || is_reparse_or_symlink(&meta) {
        return false;
    }
    fs::read_dir(&staging)
        .ok()
        .and_then(|mut it| it.next())
        .is_some()
}

/// Create `path` and any missing ancestors with owner-private (`0o700`) permissions on Unix.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn create_private_dir_all(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(path)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(path)
    }
}

/// Remove a staging directory tree safely without following symlinks and clearing
/// any read-only file/directory attributes first (important on Windows).
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn remove_dir_all_clearing_readonly(path: &Path) -> io::Result<()> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    if is_reparse_or_symlink(&meta) {
        return fs::remove_file(path).or_else(|_| fs::remove_dir(path));
    }
    if !meta.file_type().is_dir() {
        clear_readonly(path, &meta);
        return fs::remove_file(path);
    }
    clear_readonly(path, &meta);
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let child = entry.path();
        let child_meta = fs::symlink_metadata(&child)?;
        if child_meta.file_type().is_dir() && !is_reparse_or_symlink(&child_meta) {
            remove_dir_all_clearing_readonly(&child)?;
        } else if is_reparse_or_symlink(&child_meta) {
            let _ = fs::remove_file(&child).or_else(|_| fs::remove_dir(&child));
        } else {
            clear_readonly(&child, &child_meta);
            let _ = fs::remove_file(&child);
        }
    }
    fs::remove_dir(path)
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn clear_readonly(path: &Path, meta: &fs::Metadata) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        if meta.file_type().is_dir() && (mode & 0o700 != 0o700) {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode | 0o700));
        } else if meta.file_type().is_file() && (mode & 0o200 == 0) {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode | 0o200));
        }
    }
    #[cfg(windows)]
    #[allow(clippy::permissions_set_readonly_false)]
    // Windows-only: clears DOS READONLY attribute, never Unix mode bits.
    {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(path, perms);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn sync_dir_best_effort(dir: &Path) -> io::Result<()> {
    solstone_core_journal_io::sync_root(dir).map_err(|err| io::Error::other(err.to_string()))
}

#[cfg(windows)]
pub(crate) fn sync_dir_best_effort(_dir: &Path) -> io::Result<()> {
    Ok(())
}
