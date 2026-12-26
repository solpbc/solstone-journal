// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Import directories: which sources are already inside them, and how one is
//! made, moved and removed.

use solstone_core_removals::RemovalIo;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use solstone_core_journal_io::{create_directory_with_mode, path_lexists, realpath_non_strict};

use crate::ImportError;

/// Resolved relationship between an owner source and journal imports.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum SourceLocation {
    External { source: PathBuf },
    AlreadyInImports { source: PathBuf },
}

/// Resolve a source and classify it against the resolved imports directory.
pub fn classify_source_location(
    journal_root: &Path,
    source: &Path,
) -> Result<SourceLocation, ImportError> {
    let resolved_source = resolve(source)?;
    let imports = resolve(&journal_root.join("imports"))?;
    if resolved_source.starts_with(&imports) {
        Ok(SourceLocation::AlreadyInImports {
            source: resolved_source,
        })
    } else {
        Ok(SourceLocation::External {
            source: resolved_source,
        })
    }
}

/// Move an import directory within `imports/` and repair its privacy mode.
pub fn relocate_import(
    journal_root: &Path,
    from_import_id: &str,
    to_import_id: &str,
) -> Result<PathBuf, ImportError> {
    let source = import_directory(journal_root, from_import_id)?;
    let destination = import_directory(journal_root, to_import_id)?;
    if !path_lexists(&source).map_err(|error| path_error(&source, error.to_string()))? {
        return Err(ImportError::SourceMissing { path: source });
    }
    if fs::symlink_metadata(&source)
        .map_err(|error| path_error(&source, error.to_string()))?
        .file_type()
        .is_symlink()
    {
        return Err(ImportError::ImportDirectoryIsSymlink { path: source });
    }
    if path_lexists(&destination).map_err(|error| path_error(&destination, error.to_string()))? {
        return Err(ImportError::DestinationExists { path: destination });
    }
    fs::rename(&source, &destination).map_err(|error| ImportError::RelocationFailed {
        path: destination.clone(),
        message: error.to_string(),
    })?;
    ensure_import_private_chain(journal_root, to_import_id)
}

/// Remove an import's own records (`imports/<id>/`) after the owner deleted the
/// import. Returns `false` when there was nothing to remove.
///
/// The caller has already removed what the import brought into the journal; this
/// takes away its listing, so the import page no longer shows it and the same
/// download can be imported again. A symlinked or dot-named directory is refused.
/// It removes through the owner's removal operation, which records it.
pub fn remove_import_records(io: &RemovalIo<'_>, import_id: &str) -> Result<bool, ImportError> {
    remove_records_with(io.journal_root(), import_id, |rel| io.remove_tree(rel))
}

/// Remove the records of an upload the owner never started importing, once it
/// has been abandoned. Nothing from it was kept in the journal, so this is not
/// an owner removal and leaves no deletion record.
pub fn discard_abandoned_import_records(
    journal_root: &Path,
    import_id: &str,
) -> Result<bool, ImportError> {
    remove_records_with(journal_root, import_id, |rel| {
        #[expect(
            clippy::disallowed_methods,
            reason = "outside the deletion route: an abandoned upload that was never imported; nothing was kept"
        )]
        {
            use solstone_core_journal_io::{
                DISCARDED_IMPORT_RECORD, PathError, removal::checked_tree_path,
                remove_contained_tree,
            };
            // The record goes first and in one step, so a stop can't leave an import
            // listed without its file. Under its new name it goes last, so what a stop
            // leaves can still be told apart and removed.
            let dir = checked_tree_path(journal_root, rel)?;
            let failed = |path: &Path, source| PathError::Io {
                path: path.to_owned(),
                source,
            };
            let gone = |error: &io::Error| error.kind() == io::ErrorKind::NotFound;
            let record = dir.join("import.json");
            match fs::rename(&record, dir.join(DISCARDED_IMPORT_RECORD)) {
                Err(error) if !gone(&error) => return Err(failed(&record, error)),
                _ => {}
            }
            for entry in fs::read_dir(&dir).map_err(|error| failed(&dir, error))? {
                let entry = entry.map_err(|error| failed(&dir, error))?;
                let path = entry.path();
                if entry.file_name() == DISCARDED_IMPORT_RECORD {
                    continue;
                }
                if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    remove_contained_tree(journal_root, &path)?;
                } else if let Err(error) = fs::remove_file(&path)
                    && !gone(&error)
                {
                    return Err(failed(&path, error));
                }
            }
            solstone_core_journal_io::remove_dir_all(journal_root, rel)
        }
    })
}

fn remove_records_with(
    journal_root: &Path,
    import_id: &str,
    remove: impl FnOnce(&str) -> Result<(), solstone_core_journal_io::PathError>,
) -> Result<bool, ImportError> {
    let import_dir = import_directory(journal_root, import_id)?;
    if import_id.starts_with('.') {
        return Err(ImportError::InvalidImportId {
            import_id: import_id.to_owned(),
        });
    }
    solstone_core_journal_io::removal::checked_tree_path(journal_root, "imports").map_err(
        |error| ImportError::RemovalFailed {
            path: import_dir.clone(),
            message: error.to_string(),
        },
    )?;
    match fs::symlink_metadata(&import_dir) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(ImportError::ImportDirectoryIsSymlink { path: import_dir });
        }
        Ok(metadata) if !metadata.is_dir() => {
            return Err(ImportError::RemovalFailed {
                path: import_dir,
                message: "not a directory".to_owned(),
            });
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(ImportError::RemovalFailed {
                path: import_dir,
                message: error.to_string(),
            });
        }
    }
    remove(&format!("imports/{import_id}")).map_err(|error| ImportError::RemovalFailed {
        path: import_dir,
        message: error.to_string(),
    })?;
    Ok(true)
}

/// Resolve and validate one direct child of the journal's imports directory.
pub fn import_directory(journal_root: &Path, import_id: &str) -> Result<PathBuf, ImportError> {
    if !matches!(
        Path::new(import_id).components().next(),
        Some(Component::Normal(_))
    ) || Path::new(import_id).components().count() != 1
    {
        return Err(ImportError::InvalidImportId {
            import_id: import_id.to_owned(),
        });
    }
    Ok(journal_root.join("imports").join(import_id))
}

/// Create the private imports directory chain for one validated import id.
pub fn ensure_import_private_chain(
    journal_root: &Path,
    import_id: &str,
) -> Result<PathBuf, ImportError> {
    let imports = journal_root.join("imports");
    let imports_is_symlink = path_lexists(&imports)
        .map_err(|error| path_error(&imports, error.to_string()))?
        && fs::symlink_metadata(&imports)
            .map_err(|error| path_error(&imports, error.to_string()))?
            .file_type()
            .is_symlink();
    if !imports_is_symlink {
        create_directory_with_mode(&imports, 0o700)
            .map_err(|error| path_error(&imports, error.to_string()))?;
    }
    let import_dir = import_directory(journal_root, import_id)?;
    create_directory_with_mode(&import_dir, 0o700)
        .map_err(|error| path_error(&import_dir, error.to_string()))?;
    Ok(import_dir)
}

fn resolve(path: &Path) -> Result<PathBuf, ImportError> {
    realpath_non_strict(path).map_err(|error| path_error(path, error.to_string()))
}

fn path_error(path: &Path, message: String) -> ImportError {
    ImportError::PathResolution {
        path: path.to_path_buf(),
        message,
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use solstone_core_journal_io::is_discarded_import;

    use super::*;

    #[test]
    fn a_discard_that_stops_leaves_no_import_and_can_be_finished() {
        let journal = tempfile::tempdir().unwrap();
        let dir = journal.path().join("imports/20260101_000000");
        let stuck = dir.join("preview");
        fs::create_dir_all(&stuck).unwrap();
        fs::write(stuck.join("copy.zip"), b"export").unwrap();
        fs::write(dir.join("export.zip"), b"export").unwrap();
        fs::write(dir.join("import.json"), b"{}").unwrap();
        assert!(!is_discarded_import(&dir));
        fs::set_permissions(&stuck, fs::Permissions::from_mode(0o500)).unwrap();
        let stopped = discard_abandoned_import_records(journal.path(), "20260101_000000");
        fs::set_permissions(&stuck, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(stopped.is_err());
        assert!(is_discarded_import(&dir));
        discard_abandoned_import_records(journal.path(), "20260101_000000").unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn a_discard_outside_the_journal_changes_nothing() {
        let journal = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let dir = elsewhere.path().join("20260101_000000");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("import.json"), b"{}").unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), journal.path().join("imports")).unwrap();
        discard_abandoned_import_records(journal.path(), "20260101_000000").unwrap_err();
        assert!(dir.join("import.json").exists());
    }

    #[test]
    fn cleanup_refuses_an_imports_redirect_before_renaming_the_record() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let id = "20260101_000000";
        let dir = root.join("neighbor").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("import.json"), b"{}").unwrap();
        std::os::unix::fs::symlink(root.join("neighbor"), root.join("imports")).unwrap();
        discard_abandoned_import_records(root, id).unwrap_err();
        assert_eq!(fs::read(dir.join("import.json")).unwrap(), b"{}");
        let imports = root.join("imports");
        fs::remove_file(&imports).unwrap();
        std::os::unix::fs::symlink(root.join("missing"), &imports).unwrap();
        discard_abandoned_import_records(root, id).unwrap_err();
        fs::remove_file(&imports).unwrap();
        fs::create_dir(&imports).unwrap();
        assert!(!discard_abandoned_import_records(root, id).unwrap());
    }
}
