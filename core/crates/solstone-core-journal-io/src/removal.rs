// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Contained recursive directory removal.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::errors::{FlatDirectoryError, PathError, PathEscapeError};
use crate::paths::{realpath_non_strict, resolve_journal_path};

/// What the record of a discarded import is renamed to, in one step, before the
/// rest of its folder goes. A folder with it and no record is what a stop left.
pub const DISCARDED_IMPORT_RECORD: &str = ".import.json.discarded";

/// Whether a folder under `imports/` is what a stop left of a discarded import.
#[must_use]
pub fn is_discarded_import(import_dir: &Path) -> bool {
    import_dir.join(DISCARDED_IMPORT_RECORD).is_file() && !import_dir.join("import.json").exists()
}

/// Remove the directory named by a journal-relative path. A missing directory
/// succeeds. The journal root, links and reparse points on the way to or at
/// the directory are refused. Inspection and removal errors propagate.
/// Callers hold the locks that exclude other writers.
pub fn remove_dir_all(root: &Path, rel: &str) -> Result<(), PathError> {
    remove_tree_at(root, &resolve_journal_path(root, rel)?)
}

/// Remove a discovered directory, preserving its native spelling. Only the
/// chosen root may be an alias. The root itself and redirects below it are
/// refused. An absent directory succeeds. Other failures can leave a partial
/// tree for retry. Callers must exclude concurrent writers.
pub fn remove_contained_tree(root: &Path, path: &Path) -> Result<(), PathError> {
    remove_tree_at(root, path)
}

fn remove_tree_at(root: &Path, path: &Path) -> Result<(), PathError> {
    let canonical = realpath_non_strict(root)?;
    let relative = path
        .strip_prefix(root)
        .or_else(|_| path.strip_prefix(&canonical))
        .map_err(|_| escape(path))?;
    if relative.as_os_str().is_empty() {
        return Err(PathError::InvalidRelativePath {
            rel: path.to_string_lossy().into_owned(),
            message: "cannot remove the journal root",
        });
    }
    if relative
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(escape(path));
    }
    #[cfg(unix)]
    let result = crate::FlatDirectory::remove_relative_tree(&canonical, relative);
    #[cfg(windows)]
    let result = windows::remove_relative_tree(&canonical, relative);
    result.map_err(|error| match error {
        FlatDirectoryError::SymlinkRefused { .. } => escape(path),
        FlatDirectoryError::Io { source, .. } => failed(path, source),
        FlatDirectoryError::NotDirectory { .. } => {
            failed(path, io::ErrorKind::NotADirectory.into())
        }
        other => failed(path, io::Error::other(other)),
    })
}

/// Check a scratch directory before using it under the caller's lock. Missing
/// components are allowed for creation or retry. Keep the lexical path so a
/// later removal can check each component again.
pub fn checked_tree_path(root: &Path, rel: &str) -> Result<PathBuf, PathError> {
    let path = resolve_journal_path(root, rel)?;
    let mut current = root.to_owned();
    for name in path.strip_prefix(root).map_err(|_| escape(&path))? {
        current.push(name);
        match fs::symlink_metadata(&current) {
            Ok(meta) if crate::paths::is_plain_contained_dir_meta(&meta) => {}
            Ok(meta) if meta.is_file() => {
                return Err(failed(&current, io::ErrorKind::NotADirectory.into()));
            }
            Ok(_) => return Err(escape(&current)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => break,
            Err(error) => return Err(failed(&current, error)),
        }
    }
    Ok(path)
}

fn failed(path: &Path, source: io::Error) -> PathError {
    PathError::Io {
        path: path.to_owned(),
        source,
    }
}

fn escape(path: &Path) -> PathError {
    PathError::Escape(PathEscapeError {
        path: path.to_owned(),
        rel: path.to_string_lossy().into_owned(),
    })
}

#[cfg(windows)]
mod windows;

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "tests of the removal primitives themselves"
)]
mod tests {
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn removes_a_contained_tree_and_keeps_its_parent() {
        let temporary = TempDir::new();
        let parent = temporary.path().join("entities");
        let target = parent.join("alice/history");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("event.json"), b"event").unwrap();

        remove_dir_all(temporary.path(), "entities/alice").unwrap();

        assert!(parent.is_dir());
        assert!(!parent.join("alice").exists());
    }

    #[test]
    fn removing_an_absent_path_is_idempotent() {
        let temporary = TempDir::new();

        remove_dir_all(temporary.path(), "entities/missing").unwrap();

        assert!(!temporary.path().join("entities/missing").exists());
    }

    #[test]
    fn rejects_a_literal_escape_before_removing_anything() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        let outside = temporary.path().join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("keep"), b"keep").unwrap();

        assert!(matches!(
            remove_dir_all(&root, "../outside"),
            Err(PathError::InvalidRelativePath { .. })
        ));
        assert!(outside.join("keep").is_file());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_symlink_escape_before_removing_anything() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        let outside = temporary.path().join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("keep"), b"keep").unwrap();
        symlink(&outside, root.join("escape")).unwrap();

        assert!(matches!(
            remove_dir_all(&root, "escape/tree"),
            Err(PathError::Escape(_))
        ));
        assert!(outside.join("keep").is_file());
    }

    #[test]
    fn removal_failure_is_a_path_io_error() {
        let temporary = TempDir::new();
        let target = temporary.path().join("file");
        fs::write(&target, b"not a directory").unwrap();

        let error = remove_dir_all(temporary.path(), "file").unwrap_err();

        assert!(matches!(error, PathError::Io { path, .. } if path == target));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn remove_contained_tree_deletes_a_non_utf8_directory() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        let target = root.join(OsStr::from_bytes(b"seg\xff"));
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("keep.txt"), b"gone").unwrap();

        remove_contained_tree(&root, &target).unwrap();

        assert!(!target.exists());
        assert!(root.is_dir());
    }

    #[test]
    fn remove_contained_tree_refuses_the_journal_root() {
        let temporary = TempDir::new();
        let root = temporary.path().join("journal");
        fs::create_dir(&root).unwrap();

        assert!(matches!(
            remove_contained_tree(&root, &root),
            Err(PathError::InvalidRelativePath { .. })
        ));
        assert!(root.is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_refuses_a_redirect_even_when_its_destination_is_missing() {
        let temp = TempDir::new();
        let root = temp.path();
        symlink(root.join("absent"), root.join("alias")).unwrap();
        assert!(remove_dir_all(root, "alias/nested").is_err());
        assert!(remove_contained_tree(root, &root.join("alias")).is_err());
        assert!(root.join("alias").is_symlink());
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_refuses_a_replacement_between_observation_and_open() {
        use crate::flat_directory::{FlatDirectoryTestPrimitive, run_with_flat_directory_hook};

        let temp = TempDir::new();
        let root = temp.path();
        let target = root.join("target");
        let neighbor = root.join("neighbor");
        fs::create_dir(&target).unwrap();
        fs::create_dir(&neighbor).unwrap();
        fs::write(neighbor.join("keep"), b"original").unwrap();
        let (result, fired) = run_with_flat_directory_hook(
            FlatDirectoryTestPrimitive::BeforeDescendantOpen,
            move || {
                fs::rename(&target, target.with_file_name("saved")).unwrap();
                fs::rename(neighbor, target).unwrap();
            },
            || remove_dir_all(root, "target"),
        );
        assert!(fired && result.is_err());
        assert_eq!(fs::read(root.join("target/keep")).unwrap(), b"original");
        assert!(root.join("saved").is_dir());
    }

    #[cfg(any(unix, all(windows, feature = "full-tests")))]
    #[test]
    fn cleanup_keeps_the_chosen_root_and_its_neighbors() {
        fn redirect(target: &Path, link: &Path) {
            #[cfg(unix)]
            symlink(target, link).unwrap();
            #[cfg(windows)]
            assert!(
                std::process::Command::new("cmd")
                    .args(["/d", "/c", "mklink", "/J"])
                    .arg(link)
                    .arg(target)
                    .status()
                    .unwrap()
                    .success()
            );
        }

        let temp = TempDir::new();
        let root = temp.path().join("journal");
        let alias = temp.path().join("alias");
        let neighbor = root.join("neighbor");
        fs::create_dir_all(neighbor.join("nested")).unwrap();
        let keep = neighbor.join("nested/keep");
        fs::write(&keep, b"original").unwrap();
        redirect(&root, &alias);
        redirect(&neighbor, &root.join("redirect"));
        for rel in ["redirect/nested", "redirect"] {
            assert!(remove_dir_all(&alias, rel).is_err());
            assert!(remove_contained_tree(&alias, &alias.join(rel)).is_err());
            assert_eq!(fs::read(&keep).unwrap(), b"original");
        }
        redirect(&root, &root.join("back"));
        assert!(remove_dir_all(&alias, "back").is_err());
        assert!(remove_contained_tree(&alias, &alias.join("back")).is_err());
        assert!(remove_contained_tree(&alias, &root).is_err());
        let day = root.join("chronicle").join("20261201");
        fs::create_dir_all(&day).unwrap();
        redirect(&neighbor, &day.join("inside"));
        remove_dir_all(&alias, "20261201").unwrap();
        assert!(!day.exists());
        remove_dir_all(&alias, "20261201").unwrap();
        assert_eq!(fs::read(keep).unwrap(), b"original");
        fs::create_dir(root.join("done")).unwrap();
        remove_contained_tree(&alias, &fs::canonicalize(&root).unwrap().join("done")).unwrap();
        assert!(!root.join("done").exists());
    }

    // APFS refuses a file name that is not valid UTF-8, so a Mac cannot make these fixtures.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn cleanup_preserves_native_names_in_the_root_and_contents() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let temp = TempDir::new();
        let root = temp.path().join(OsStr::from_bytes(b"root\xff"));
        let tree = root.join(OsStr::from_bytes(b"tree\xff"));
        let child = tree.join(OsStr::from_bytes(b"a\\b\xfe"));
        fs::create_dir_all(&child).unwrap();
        fs::write(child.join("item"), b"gone").unwrap();
        remove_contained_tree(&root, &tree).unwrap();
        assert!(!tree.exists());
        assert!(root.exists());
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_refuses_a_replacement_between_listing_and_stat() {
        use crate::flat_directory::{
            FlatDirectoryTestPrimitive, run_with_flat_directory_entry_hook,
        };

        let temp = TempDir::new();
        let root = temp.path();
        let child = root.join("tree/child");
        let neighbor = root.join("neighbor");
        fs::create_dir_all(&child).unwrap();
        fs::create_dir(&neighbor).unwrap();
        fs::write(neighbor.join("keep"), b"original").unwrap();
        let (result, fired) = run_with_flat_directory_entry_hook(
            FlatDirectoryTestPrimitive::BeforeEntryStat,
            "child",
            move || {
                fs::rename(&child, child.with_file_name("saved")).unwrap();
                fs::rename(neighbor, child).unwrap();
            },
            || remove_dir_all(root, "tree"),
        );
        assert!(fired && result.is_err());
        assert_eq!(fs::read(root.join("tree/child/keep")).unwrap(), b"original");
        assert!(root.join("tree/saved").is_dir());
    }
}
