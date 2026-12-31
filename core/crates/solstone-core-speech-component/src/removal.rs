// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Removal of one component generation no speech pack runs in any more.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use solstone_core_journal_io::{LockError, LockOptions, hold_lock};

use crate::paths::{
    check_existing_plain_dir, ensure_owned_plain_dir, fetch_archive_path, fetch_root,
    install_lock_path, remove_dir_all_clearing_readonly, staging_root, use_lock_path,
    validate_roots_and_ancestors,
};
use crate::spec::SpeechComponentSpec;

/// What [`remove_component`] found and did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentRemoval {
    /// Nothing of this generation is here. No lock file was created.
    Absent,
    Removed,
    /// A worker or an install holds it. Nothing was removed.
    InUse,
}

/// Remove everything `spec` left under `<data_root>`: its installed directory, its downloaded or
/// partly downloaded archive, and any staged leftover. Other generations are left alone.
///
/// Waits for nothing: a generation in use stays, for a later call. A call that stops partway
/// leaves something the next one still recognises.
pub fn remove_component(
    data_root: &Path,
    spec: &SpeechComponentSpec,
) -> Result<ComponentRemoval, &'static str> {
    validate_roots_and_ancestors(data_root, None)?;
    if leftovers(data_root, spec)?.is_empty() {
        return Ok(ComponentRemoval::Absent);
    }
    ensure_owned_plain_dir(data_root, &[".locks"])?;
    let no_wait = || LockOptions {
        timeout: Duration::ZERO,
        ..LockOptions::default()
    };
    // The installer takes these two in the same order.
    let mut held = Vec::with_capacity(2);
    for target in [
        install_lock_path(data_root),
        use_lock_path(data_root, spec.manifest_sha256()),
    ] {
        match hold_lock(&target, no_wait()) {
            Ok(lock) => held.push(lock),
            Err(LockError::Timeout(_)) => return Ok(ComponentRemoval::InUse),
            Err(_) => return Err("speech_runtime_remove_failed"),
        }
    }
    for path in leftovers(data_root, spec)? {
        remove_dir_all_clearing_readonly(&path).map_err(|_| "speech_runtime_remove_failed")?;
    }
    drop(held);
    Ok(ComponentRemoval::Removed)
}

/// Every path that belongs to this generation and exists.
fn leftovers(data_root: &Path, spec: &SpeechComponentSpec) -> Result<Vec<PathBuf>, &'static str> {
    let mut found = vec![spec.component_dir(data_root)];
    let fetch = fetch_root(data_root);
    check_existing_plain_dir(&fetch, "speech_runtime_ancestor_symlink")?;
    if let Some(sha256) = spec.archive_sha256() {
        let archive = fetch_archive_path(data_root, sha256, spec.archive_format());
        found.extend(archive.parent().map(Path::to_path_buf));
    }
    let staging = staging_root(data_root);
    check_existing_plain_dir(&staging, "speech_runtime_ancestor_symlink")?;
    let prefix = format!("{}-", spec.manifest_sha256());
    match fs::read_dir(&staging) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry.map_err(|_| "speech_runtime_remove_failed")?;
                if entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with(&prefix))
                {
                    found.push(entry.path());
                }
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Err("speech_runtime_remove_failed"),
    }
    found.retain(|path| fs::symlink_metadata(path).is_ok());
    Ok(found)
}
