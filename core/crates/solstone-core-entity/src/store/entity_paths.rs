// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Map-resolved paths for durable entity records and memory directories.

use std::path::{Path, PathBuf};

use solstone_core_journal_io::{DirEntryKind, contained_path, ensure_directory, list_dir_entries};

use super::error::EntityStoreError;
use super::lifecycle::{EntityLifecycleError, resolve_entity_dir};
use super::paths::identity_path;

/// Return the identity-record path of the entity folder `entity_dir`.
pub fn entity_identity_path(
    journal_root: &Path,
    entity_dir: &str,
) -> Result<PathBuf, EntityStoreError> {
    identity_path(journal_root, entity_dir)
}

/// Return the identity-record path of every entity folder, whether or not the
/// record is there.
pub fn entity_identity_files(journal_root: &Path) -> Result<Vec<PathBuf>, EntityStoreError> {
    let entities = contained_path(journal_root, "entities")?;
    if !entities.is_dir() {
        return Ok(Vec::new());
    }
    Ok(list_dir_entries(&entities)?
        .into_iter()
        .filter(|entry| entry.kind == DirEntryKind::Directory)
        .map(|entry| entry.path.join("entity.json"))
        .collect())
}

/// Return the identity-record path for a resolved entity id.
pub fn entity_path(journal_root: &Path, entity_id: &str) -> Result<PathBuf, EntityLifecycleError> {
    let entity_dir = resolve_entity_dir(journal_root, entity_id)?;
    identity_path(journal_root, &entity_dir).map_err(Into::into)
}

/// Return the memory directory for a resolved entity id, creating it when requested.
pub fn entity_memory_path(
    journal_root: &Path,
    entity_id: &str,
    create: bool,
) -> Result<PathBuf, EntityLifecycleError> {
    let path = entity_path(journal_root, entity_id)?;
    let directory = path
        .parent()
        .expect("identity path always has an entity directory")
        .to_path_buf();
    if create {
        ensure_directory(&directory).map_err(EntityStoreError::from)?;
    }
    Ok(directory)
}
