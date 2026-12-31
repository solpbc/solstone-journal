// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Immutable downloaded data sets. Control records and transfer checkpoints stay
//! outside these directories so older releases cannot sweep newer generations.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    AtomicWriteOptions, FileLock, LockOptions, atomic_replace, hold_lock, hold_shared_lock,
    sync_dir,
};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

const MANIFEST: &str = ".generation.json";
const RETIRING: &str = ".retiring.json";
/// Most segments a nested member path may have.
const MAX_SEGMENTS: usize = 4;

fn io_error(error: super::ArchiveError) -> io::Error {
    match error {
        super::ArchiveError::Io(error) => error,
        error => io::Error::other(error),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    pub file: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generation {
    schema: u32,
    pub unit: String,
    #[serde(default)]
    pub identity: serde_json::Value,
    pub files: Vec<Member>,
}

fn plain(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !meta.file_type().is_symlink()
}

fn segment(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':'])
        && !name.ends_with(['.', ' '])
}

fn nested_path(name: &str) -> bool {
    name.split('/').count() <= MAX_SEGMENTS && name.split('/').all(segment)
}

/// The directories above a member, outermost first.
fn parents(file: &str) -> impl Iterator<Item = &str> {
    file.match_indices('/').map(|(at, _)| &file[..at])
}

/// Every directory between the generation and `file` is a real directory, so no
/// link can lead a member's path out of it.
fn parents_are_plain(directory: &Path, file: &str) -> bool {
    parents(file).all(|parent| {
        fs::symlink_metadata(directory.join(parent)).is_ok_and(|m| plain(&m) && m.is_dir())
    })
}

impl Generation {
    /// A flat inventory: every member sits directly in the generation directory.
    pub fn new(unit: &str, files: Vec<Member>) -> io::Result<Self> {
        Self::with_paths(unit, files, segment)
    }

    /// An inventory whose members may sit in subdirectories, named by `/`-joined
    /// paths. For data sets whose consumer needs its own directory layout.
    pub fn nested(unit: &str, files: Vec<Member>) -> io::Result<Self> {
        Self::with_paths(unit, files, nested_path)
    }

    fn with_paths(
        unit: &str,
        mut files: Vec<Member>,
        allowed: fn(&str) -> bool,
    ) -> io::Result<Self> {
        files.sort_by(|a, b| a.file.cmp(&b.file));
        let names: BTreeSet<&str> = files.iter().map(|m| m.file.as_str()).collect();
        if files.is_empty()
            || names.len() != files.len()
            || names
                .iter()
                .any(|name| parents(name).any(|parent| names.contains(parent)))
            || files.iter().any(|m| {
                !(allowed(&m.file) || m.file == ".gitattributes")
                    || m.sha256.len() != 64
                    || !m.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            })
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid artifact generation inventory",
            ));
        }
        Ok(Self {
            schema: 1,
            unit: unit.into(),
            identity: serde_json::Value::Null,
            files,
        })
    }

    /// Every directory a member needs, each before the directories inside it.
    fn directories(&self) -> BTreeSet<&str> {
        self.files.iter().flat_map(|m| parents(&m.file)).collect()
    }

    /// Every file present, by its `/`-joined path. A link, an unreadable name or a
    /// directory no member needs is an error: this generation did not create it.
    fn files_present(&self, directory: &Path) -> io::Result<Vec<(String, fs::Metadata)>> {
        let unknown = || io::Error::other("unknown generation entry");
        let directories = self.directories();
        let mut found = Vec::new();
        let mut pending = vec![(String::new(), directory.to_path_buf())];
        while let Some((prefix, parent)) = pending.pop() {
            for entry in fs::read_dir(parent)? {
                let entry = entry?;
                let name = entry.file_name().into_string().map_err(|_| unknown())?;
                let name = format!("{prefix}{name}");
                let metadata = fs::symlink_metadata(entry.path())?;
                if plain(&metadata) && metadata.is_file() {
                    found.push((name, metadata));
                } else if plain(&metadata)
                    && metadata.is_dir()
                    && directories.contains(name.as_str())
                {
                    pending.push((format!("{name}/"), entry.path()));
                } else {
                    return Err(unknown());
                }
            }
        }
        Ok(found)
    }

    pub fn key(&self) -> String {
        format!(
            "g-{:x}",
            Sha256::digest(serde_json::to_vec(self).expect("serializable generation"))
        )
    }

    pub fn directory(&self, root: &Path) -> PathBuf {
        root.join(self.key())
    }

    pub fn verify(&self, directory: &Path) -> bool {
        self.verify_with_cancel(directory, None).unwrap_or(false)
    }

    pub fn verify_with_cancel(
        &self,
        directory: &Path,
        cancelled: Option<&dyn Fn() -> bool>,
    ) -> Result<bool, super::ArchiveError> {
        super::resume::checkpoint(cancelled)?;
        for m in &self.files {
            let path = directory.join(&m.file);
            if !parents_are_plain(directory, &m.file)
                || !fs::symlink_metadata(&path).is_ok_and(|meta| {
                    plain(&meta) && meta.file_type().is_file() && meta.len() == m.size_bytes
                })
                || !super::resume::verified_or_mismatch(&path, &m.sha256, cancelled)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn is_sealed(&self, directory: &Path) -> bool {
        self.is_sealed_with_cancel(directory, None).unwrap_or(false)
    }

    pub fn is_sealed_with_cancel(
        &self,
        directory: &Path,
        cancelled: Option<&dyn Fn() -> bool>,
    ) -> io::Result<bool> {
        super::resume::checkpoint(cancelled).map_err(io_error)?;
        Ok(read(directory).as_ref() == Some(self)
            && self.exact_entries(directory, true)
            && self
                .verify_with_cancel(directory, cancelled)
                .map_err(io_error)?)
    }

    /// Caller holds the destination's exclusive use lock. Retain immutable
    /// legacy bytes without relocating them or allocating another model copy.
    pub fn back_from(&self, source: &Path, destination: &Path) -> io::Result<()> {
        self.back_from_with_cancel(source, destination, None)
    }

    pub fn back_from_with_cancel(
        &self,
        source: &Path,
        destination: &Path,
        cancelled: Option<&dyn Fn() -> bool>,
    ) -> io::Result<()> {
        super::resume::checkpoint(cancelled).map_err(io_error)?;
        fs::create_dir_all(destination)?;
        for member in &self.files {
            super::resume::checkpoint(cancelled).map_err(io_error)?;
            let target = destination.join(&member.file);
            if fs::symlink_metadata(&target).is_ok() {
                if !super::resume::verified_or_mismatch(&target, &member.sha256, cancelled)
                    .map_err(io_error)?
                {
                    return Err(io::Error::other(
                        "generation member differs from its immutable pin",
                    ));
                }
            } else {
                fs::hard_link(source.join(&member.file), target)?;
            }
        }
        if self.unit == "local-model" {
            let name = ".solstone-provider-manifest.json";
            let metadata = fs::symlink_metadata(source.join(name))?;
            if !plain(&metadata) || !metadata.is_file() || metadata.len() > 65536 {
                return Err(io::Error::other("invalid legacy provider manifest"));
            }
            atomic_replace(
                destination.join(name),
                &fs::read(source.join(name))?,
                AtomicWriteOptions::default(),
            )
            .map_err(io::Error::other)?;
        }
        self.seal_with_cancel(destination, cancelled)
            .map_err(io_error)
    }

    /// Seal only an exact, verified inventory. The manifest is published last.
    pub fn seal(&self, directory: &Path) -> io::Result<()> {
        self.seal_with_cancel(directory, None).map_err(io_error)
    }

    pub fn seal_with_cancel(
        &self,
        directory: &Path,
        cancelled: Option<&dyn Fn() -> bool>,
    ) -> Result<(), super::ArchiveError> {
        let marker = directory.join(RETIRING);
        if self.verify_with_cancel(directory, cancelled)?
            && fs::read(&marker)
                .ok()
                .and_then(|b| serde_json::from_slice::<Generation>(&b).ok())
                .as_ref()
                == Some(self)
        {
            fs::remove_file(marker)?;
        }
        if !self.verify_with_cancel(directory, cancelled)? || !self.exact_entries(directory, false)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "artifact generation is incomplete or contains unrecognized entries",
            )
            .into());
        }
        super::resume::checkpoint(cancelled)?;
        // Publishing the manifest syncs its own directory. The ones below hold members
        // too, and must be durable before the manifest says they are there.
        for nested in self.directories() {
            sync_dir(directory, nested).map_err(io::Error::other)?;
        }
        atomic_replace(
            directory.join(MANIFEST),
            &serde_json::to_vec(self).map_err(io::Error::other)?,
            AtomicWriteOptions::default(),
        )
        .map_err(|error| io::Error::other(error).into())
    }

    /// Resume an admitted retirement after a transient unlink failure. Unknown
    /// additions or changed remaining bytes stop deletion; missing members are
    /// evidence only after this exact retirement record was durably written.
    pub fn retire(&self, directory: &Path) -> io::Result<()> {
        self.retire_with_cancel(directory, None)
    }

    pub fn retire_with_cancel(
        &self,
        directory: &Path,
        cancelled: Option<&dyn Fn() -> bool>,
    ) -> io::Result<()> {
        super::resume::checkpoint(cancelled).map_err(io_error)?;
        if !fs::symlink_metadata(directory).is_ok_and(|m| plain(&m) && m.is_dir()) {
            return Err(io::Error::other(
                "generation retirement root is not a plain directory",
            ));
        }
        let marker = directory.join(RETIRING);
        let retiring = fs::read(&marker)
            .ok()
            .and_then(|b| serde_json::from_slice::<Generation>(&b).ok())
            .as_ref()
            == Some(self);
        if !retiring {
            if !self.exact_entries(directory, false)
                || !self
                    .verify_with_cancel(directory, cancelled)
                    .map_err(io_error)?
            {
                return Err(io::Error::other("generation retirement inventory changed"));
            }
            atomic_replace(
                &marker,
                &serde_json::to_vec(self)?,
                AtomicWriteOptions::default(),
            )
            .map_err(io::Error::other)?;
        }
        for (name, metadata) in self.files_present(directory)? {
            super::resume::checkpoint(cancelled).map_err(io_error)?;
            if name == RETIRING
                || name == MANIFEST
                || (self.unit == "local-model" && name == ".solstone-provider-manifest.json")
            {
                continue;
            }
            let Some(member) = self.files.iter().find(|m| m.file == name) else {
                return Err(io::Error::other("unknown retirement entry"));
            };
            if metadata.len() != member.size_bytes
                || !super::resume::verified_or_mismatch(
                    &directory.join(&name),
                    &member.sha256,
                    cancelled,
                )
                .map_err(io_error)?
            {
                return Err(io::Error::other("retiring generation member changed"));
            }
        }
        // Once unlink begins, finish the existing finite retirement transaction.
        // A cancellation before this point retains every member and its marker.
        super::resume::checkpoint(cancelled).map_err(io_error)?;
        for member in &self.files {
            match fs::remove_file(directory.join(&member.file)) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                result => result?,
            }
        }
        // The marker goes last, so a stop at any point before it is resumed.
        for nested in self.directories().into_iter().rev() {
            match fs::remove_dir(directory.join(nested)) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                result => result?,
            }
        }
        for name in [MANIFEST, ".solstone-provider-manifest.json"] {
            if name.starts_with(".solstone") && self.unit != "local-model" {
                continue;
            }
            match fs::remove_file(directory.join(name)) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                result => result?,
            }
        }
        fs::remove_file(marker)?;
        fs::remove_dir(directory)
    }

    /// Published, with exactly these files at their pinned sizes. Reads no file's
    /// contents, so it says nothing about their digests: see [`Self::is_sealed`].
    pub fn is_structurally_sealed(&self, directory: &Path) -> bool {
        read(directory).as_ref() == Some(self) && self.exact_entries(directory, true)
    }

    /// Whether everything here is a file this generation would write, in any state.
    /// True only before sealing, since the published manifest is not a member.
    pub fn holds_only_members(&self, directory: &Path) -> bool {
        self.files_present(directory).is_ok_and(|present| {
            present
                .iter()
                .all(|(name, _)| self.files.iter().any(|m| m.file == *name))
        })
    }

    /// Delete this generation's files, and the directories that leaves empty, from a
    /// directory that was never sealed. The caller holds its write lock. Returns what
    /// was deleted, with sizes; anything else there stays.
    pub fn discard_unsealed(&self, directory: &Path) -> Vec<(PathBuf, u64)> {
        let mut removed = Vec::new();
        for member in &self.files {
            let path = directory.join(&member.file);
            if parents_are_plain(directory, &member.file)
                && let Ok(meta) = fs::symlink_metadata(&path)
                && meta.is_file()
                && fs::remove_file(&path).is_ok()
            {
                removed.push((path, meta.len()));
            }
        }
        for nested in self.directories().into_iter().rev() {
            let _ = fs::remove_dir(directory.join(nested));
        }
        let _ = fs::remove_dir(directory);
        removed
    }

    fn exact_entries(&self, directory: &Path, require_manifest: bool) -> bool {
        let Ok(present) = self.files_present(directory) else {
            return false;
        };
        let mut count = 0;
        let mut manifest = false;
        for (name, metadata) in present {
            if name == MANIFEST {
                manifest = true;
            } else if self.unit == "local-model" && name == ".solstone-provider-manifest.json" {
                // The provider owns this control record; it never becomes a model member.
            } else if self
                .files
                .iter()
                .any(|m| m.file == name && m.size_bytes == metadata.len())
            {
                count += 1;
            } else {
                return false;
            }
        }
        count == self.files.len() && (!require_manifest || manifest)
    }
}

fn read(directory: &Path) -> Option<Generation> {
    if !fs::symlink_metadata(directory)
        .ok()
        .is_some_and(|m| plain(&m) && m.file_type().is_dir())
    {
        return None;
    }
    let path = if directory.join(MANIFEST).exists() {
        directory.join(MANIFEST)
    } else {
        directory.join(RETIRING)
    };
    read_record(&path)
}

/// Recover only a previously admitted retirement, including after its original
/// provider manifest was removed. Callers still apply current-use protection.
pub fn pending_retirement(directory: &Path) -> Option<Generation> {
    if !fs::symlink_metadata(directory).is_ok_and(|m| plain(&m) && m.is_dir()) {
        return None;
    }
    read_record(&directory.join(RETIRING))
}

fn read_record(path: &Path) -> Option<Generation> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !plain(&meta) || !meta.file_type().is_file() || meta.len() > 65536 {
        return None;
    }
    let parsed: Generation = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let mut normalized = Generation::nested(&parsed.unit, parsed.files.clone()).ok()?;
    normalized.identity = parsed.identity.clone();
    (parsed == normalized).then_some(parsed)
}

pub fn reusable_member(root: &Path, member: &Member) -> Option<PathBuf> {
    reusable_member_with_cancel(root, member, None)
        .ok()
        .flatten()
}

pub fn reusable_member_with_cancel(
    root: &Path,
    member: &Member,
    cancelled: Option<&dyn Fn() -> bool>,
) -> Result<Option<PathBuf>, super::ArchiveError> {
    super::resume::checkpoint(cancelled)?;
    if !fs::symlink_metadata(root)
        .ok()
        .is_some_and(|m| plain(&m) && m.is_dir())
    {
        return Ok(None);
    }
    let Ok(entries) = fs::read_dir(root) else {
        return Ok(None);
    };
    for entry in entries.flatten() {
        super::resume::checkpoint(cancelled)?;
        let path = entry.path();
        let Some(record) = read(&path) else {
            continue;
        };
        if record.files.contains(member) {
            let candidate = path.join(&member.file);
            if parents_are_plain(&path, &member.file)
                && fs::symlink_metadata(&candidate)
                    .is_ok_and(|m| plain(&m) && m.is_file() && m.len() == member.size_bytes)
                && super::resume::verified_or_mismatch(&candidate, &member.sha256, cancelled)?
            {
                return Ok(Some(candidate));
            }
        }
    }
    Ok(None)
}

fn use_path(directory: &Path) -> io::Result<PathBuf> {
    let name = directory
        .file_name()
        .ok_or_else(|| io::Error::other("generation has no name"))?;
    Ok(directory
        .parent()
        .ok_or_else(|| io::Error::other("generation has no parent"))?
        .join(".use")
        .join(name))
}

/// Keep this guard until the last native reader or process has stopped.
pub fn hold_use(directory: &Path) -> io::Result<FileLock> {
    hold_shared_lock(use_path(directory)?, LockOptions::default()).map_err(io::Error::other)
}

/// Retain the same generation-use exclusion through a caller's admitted lock
/// opener. The generation module still owns the protected-path grammar.
pub fn hold_use_with_lock(
    directory: &Path,
    acquire: impl FnOnce(&Path, LockOptions) -> io::Result<FileLock>,
) -> io::Result<FileLock> {
    acquire(&use_path(directory)?, LockOptions::default())
}

pub fn hold_write(directory: &Path) -> io::Result<FileLock> {
    hold_lock(
        use_path(directory)?,
        LockOptions {
            timeout: Duration::ZERO,
            ..LockOptions::default()
        },
    )
    .map_err(|error| match error {
        solstone_core_journal_io::LockError::Timeout(_) => {
            io::Error::new(io::ErrorKind::WouldBlock, "generation is in use")
        }
        error => io::Error::other(error),
    })
}

/// Delete only sealed, exact, unchanged generations, under a real exclusive
/// lock. Unknown content and unavailable predecessor metadata retain bytes.
pub fn collect(
    root: &Path,
    unit: &str,
    current: &[Generation],
    preserve_previous: bool,
) -> io::Result<Vec<PathBuf>> {
    collect_with_cancel(root, unit, current, preserve_previous, None)
}

pub fn collect_with_cancel(
    root: &Path,
    unit: &str,
    current: &[Generation],
    preserve_previous: bool,
    cancelled: Option<&dyn Fn() -> bool>,
) -> io::Result<Vec<PathBuf>> {
    super::resume::checkpoint(cancelled).map_err(io_error)?;
    let predecessor = if preserve_previous {
        match solstone_core_assets::windows_predecessor::retention_predecessor() {
            Some(Ok(record)) => Some(record),
            Some(Err(reason)) => {
                log::warn!("{reason}");
                return Ok(Vec::new());
            }
            None => None,
        }
    } else {
        None
    };
    match fs::symlink_metadata(root) {
        Ok(m) if plain(&m) && m.file_type().is_dir() => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        _ => return Err(io::Error::other("generation root is not a plain directory")),
    }
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut removed = Vec::new();
    for entry in entries {
        super::resume::checkpoint(cancelled).map_err(io_error)?;
        let entry = entry?;
        let directory = entry.path();
        let Some(record) = read(&directory) else {
            continue;
        };
        if record.unit != unit {
            continue;
        }
        if directory
            .file_name()
            .is_none_or(|name| name != record.key().as_str())
            || current.contains(&record)
        {
            continue;
        }
        if predecessor.is_some_and(|p| {
            p.protects(
                &record.unit,
                &record
                    .files
                    .iter()
                    .map(|m| (m.sha256.as_str(), m.size_bytes))
                    .collect::<Vec<_>>(),
            )
        }) {
            continue;
        }
        let Ok(_hold) = hold_lock(
            use_path(&directory)?,
            LockOptions {
                timeout: Duration::ZERO,
                ..LockOptions::default()
            },
        ) else {
            continue;
        };
        if read(&directory).as_ref() != Some(&record) {
            continue;
        }
        let retiring = fs::read(directory.join(RETIRING))
            .ok()
            .and_then(|b| serde_json::from_slice::<Generation>(&b).ok())
            .as_ref()
            == Some(&record);
        if !retiring
            && (!record.exact_entries(&directory, true)
                || !record
                    .verify_with_cancel(&directory, cancelled)
                    .map_err(io_error)?)
        {
            continue;
        }
        match record.retire_with_cancel(&directory, cancelled) {
            Ok(()) => removed.push(directory),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => return Err(error),
            Err(error) => log::warn!("could not retire downloaded generation: {error}"),
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinned_git_attributes_are_data_but_control_names_are_not() {
        let member = |name: &str| Member {
            file: name.into(),
            sha256: "a".repeat(64),
            size_bytes: 1,
        };
        assert!(Generation::new("local-model-mlx", vec![member(".gitattributes")]).is_ok());
        for name in [
            ".generation.json",
            ".retiring.json",
            ".unexpected",
            "../weights",
            "nested/weights",
        ] {
            assert!(Generation::new("local-model-mlx", vec![member(name)]).is_err());
        }
    }

    fn generation(root: &Path, bytes: &[u8]) -> (Generation, PathBuf) {
        let record = Generation::new(
            "test",
            vec![Member {
                file: "model".into(),
                sha256: format!("{:x}", Sha256::digest(bytes)),
                size_bytes: bytes.len() as u64,
            }],
        )
        .unwrap();
        let path = record.directory(root);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("model"), bytes).unwrap();
        record.seal(&path).unwrap();
        (record, path)
    }
    const NESTED: [&str; 4] = [
        "model.mlmodelc/analytics/coremldata.bin",
        "model.mlmodelc/coremldata.bin",
        "model.mlmodelc/weights/weight.bin",
        "vocab.json",
    ];

    fn nested_generation(root: &Path) -> (Generation, PathBuf) {
        let files = NESTED
            .iter()
            .map(|file| Member {
                file: (*file).into(),
                sha256: format!("{:x}", Sha256::digest(file)),
                size_bytes: file.len() as u64,
            })
            .collect();
        let record = Generation::nested("nested", files).unwrap();
        let path = record.directory(root);
        for file in NESTED {
            fs::create_dir_all(path.join(file).parent().unwrap()).unwrap();
            fs::write(path.join(file), file).unwrap();
        }
        (record, path)
    }

    #[test]
    fn nested_paths_are_opt_in_and_stay_inside_the_generation() {
        let build = |names: &[&str]| {
            Generation::nested(
                "nested",
                names
                    .iter()
                    .map(|name| Member {
                        file: (*name).into(),
                        sha256: "a".repeat(64),
                        size_bytes: 1,
                    })
                    .collect(),
            )
        };
        assert!(build(&["a/b/c/d", "a/b/e", "f"]).is_ok());
        for name in [
            "../x",
            "/x",
            "a//b",
            "a/./b",
            "a/../b",
            "a/",
            "a/b/c/d/e",
            "a/.hidden",
            ".generation.json",
            "a\\b",
            "",
        ] {
            assert!(build(&[name]).is_err(), "{name:?}");
        }
        // One name cannot be both a file and a directory.
        assert!(build(&["a", "a/b"]).is_err());
        assert!(build(&["a/b", "a/b/c", "a.b"]).is_err());
    }

    #[test]
    fn nested_generation_seals_is_reused_and_retires_whole() {
        let root = tempfile::tempdir().unwrap();
        let (record, path) = nested_generation(root.path());
        assert!(!record.is_sealed(&path));
        record.seal(&path).unwrap();
        assert!(record.is_sealed(&path));
        assert_eq!(read(&path).as_ref(), Some(&record));
        for member in &record.files {
            assert_eq!(
                reusable_member(root.path(), member),
                Some(path.join(&member.file))
            );
        }
        assert!(
            collect(root.path(), "nested", std::slice::from_ref(&record), false)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            collect(root.path(), "nested", &[], false).unwrap(),
            vec![path.clone()]
        );
        assert!(!path.exists());
    }

    #[test]
    fn nested_generation_rejects_anything_it_did_not_write() {
        type Damage = fn(&Path);
        let cases: [(&str, Damage); 5] = [
            ("extra nested file", |p| {
                fs::write(p.join("model.mlmodelc/extra"), b"x").unwrap()
            }),
            ("extra empty directory", |p| {
                fs::create_dir(p.join("model.mlmodelc/empty")).unwrap()
            }),
            ("missing file", |p| {
                fs::remove_file(p.join(NESTED[0])).unwrap()
            }),
            ("changed byte", |p| {
                let mut bytes = fs::read(p.join(NESTED[2])).unwrap();
                bytes[0] ^= 1;
                fs::write(p.join(NESTED[2]), bytes).unwrap();
            }),
            ("directory in a member's place", |p| {
                fs::remove_file(p.join("vocab.json")).unwrap();
                fs::create_dir(p.join("vocab.json")).unwrap();
            }),
        ];
        for (name, damage) in cases {
            let root = tempfile::tempdir().unwrap();
            let (record, path) = nested_generation(root.path());
            record.seal(&path).unwrap();
            damage(&path);
            assert!(!record.is_sealed(&path), "{name}");
            assert!(record.seal(&path).is_err(), "{name}");
            assert!(
                collect(root.path(), "nested", &[], false)
                    .unwrap()
                    .is_empty(),
                "{name}"
            );
            assert!(path.join(MANIFEST).exists(), "{name}");
        }
    }

    #[test]
    fn an_unsealed_nested_directory_is_discarded_unless_it_holds_something_else() {
        let root = tempfile::tempdir().unwrap();
        let (record, path) = nested_generation(root.path());
        // A stopped install leaves some files, one of them short.
        fs::remove_file(path.join(NESTED[0])).unwrap();
        fs::write(path.join(NESTED[2]), b"x").unwrap();
        assert!(record.holds_only_members(&path));
        assert_eq!(record.discard_unsealed(&path).len(), 3);
        assert!(!path.exists());

        let (record, path) = nested_generation(root.path());
        let other = path.join("model.mlmodelc/weights/other");
        fs::write(&other, b"x").unwrap();
        assert!(!record.holds_only_members(&path));
        record.discard_unsealed(&path);
        assert_eq!(fs::read(&other).unwrap(), b"x");
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_directory_is_never_followed() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let (record, path) = nested_generation(root.path());
        record.seal(&path).unwrap();
        let moved = outside.path().join("weights");
        fs::rename(path.join("model.mlmodelc/weights"), &moved).unwrap();
        std::os::unix::fs::symlink(&moved, path.join("model.mlmodelc/weights")).unwrap();
        let weights = record
            .files
            .iter()
            .find(|m| m.file == NESTED[2])
            .unwrap()
            .clone();
        assert!(!record.verify(&path));
        assert!(!record.is_sealed(&path));
        assert_eq!(reusable_member(root.path(), &weights), None);
        assert!(record.retire(&path).is_err());
        // The same holds for a retirement that had already been admitted.
        fs::write(path.join(RETIRING), serde_json::to_vec(&record).unwrap()).unwrap();
        assert!(record.retire(&path).is_err());
        assert!(!record.holds_only_members(&path));
        record.discard_unsealed(&path);
        assert_eq!(
            fs::read(moved.join("weight.bin")).unwrap(),
            NESTED[2].as_bytes()
        );
    }

    #[test]
    fn nested_retirement_resumes_after_every_step() {
        // Files, then directories innermost first, then the manifest.
        let steps: Vec<&str> = NESTED
            .into_iter()
            .chain([
                "model.mlmodelc/weights",
                "model.mlmodelc/analytics",
                "model.mlmodelc",
                MANIFEST,
            ])
            .collect();
        for done in 0..=steps.len() {
            let root = tempfile::tempdir().unwrap();
            let (record, path) = nested_generation(root.path());
            record.seal(&path).unwrap();
            fs::write(path.join(RETIRING), serde_json::to_vec(&record).unwrap()).unwrap();
            for step in &steps[..done] {
                let target = path.join(step);
                if target.is_dir() {
                    fs::remove_dir(target).unwrap();
                } else {
                    fs::remove_file(target).unwrap();
                }
            }
            assert_eq!(
                collect(root.path(), "nested", &[], false).unwrap(),
                vec![path.clone()],
                "after {done} steps"
            );
            assert!(!path.exists());
        }
    }

    #[test]
    fn cancelled_seal_and_collection_keep_bytes_and_never_publish_partial_proof() {
        use std::cell::Cell;
        let root = tempfile::tempdir().unwrap();
        let bytes = vec![71_u8; 2 * 1024 * 1024 + 1];
        let (record, path) = generation(root.path(), &bytes);
        fs::remove_file(path.join(MANIFEST)).unwrap();
        let checkpoints = Cell::new(0);
        let error = record
            .seal_with_cancel(
                &path,
                Some(&|| {
                    checkpoints.set(checkpoints.get() + 1);
                    checkpoints.get() >= 4
                }),
            )
            .unwrap_err();
        assert!(
            matches!(error, super::super::ArchiveError::Io(error) if error.kind() == io::ErrorKind::Interrupted)
        );
        assert!(!path.join(MANIFEST).exists());
        assert_eq!(fs::read(path.join("model")).unwrap(), bytes);
        record.seal_with_cancel(&path, Some(&|| false)).unwrap();
        assert!(record.is_sealed(&path));
        let checkpoints = Cell::new(0);
        assert_eq!(
            collect_with_cancel(
                root.path(),
                "test",
                &[],
                false,
                Some(&|| {
                    checkpoints.set(checkpoints.get() + 1);
                    checkpoints.get() >= 6
                })
            )
            .unwrap_err()
            .kind(),
            io::ErrorKind::Interrupted
        );
        assert_eq!(fs::read(path.join("model")).unwrap(), bytes);
        let hold = hold_use(&path).unwrap();
        assert!(
            collect_with_cancel(root.path(), "test", &[], false, Some(&|| false))
                .unwrap()
                .is_empty()
        );
        drop(hold);
        assert_eq!(
            collect_with_cancel(root.path(), "test", &[], false, Some(&|| false)).unwrap(),
            vec![path]
        );
    }

    #[test]
    fn interrupted_admitted_retirement_retains_transaction_for_safe_retry() {
        let root = tempfile::tempdir().unwrap();
        let (record, path) = generation(root.path(), b"retained model");
        assert_eq!(
            record
                .retire_with_cancel(&path, Some(&|| path.join(RETIRING).exists()))
                .unwrap_err()
                .kind(),
            io::ErrorKind::Interrupted
        );
        assert_eq!(pending_retirement(&path), Some(record.clone()));
        assert_eq!(fs::read(path.join("model")).unwrap(), b"retained model");
        record.retire_with_cancel(&path, Some(&|| false)).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn collection_preserves_current_active_unknown_and_changed_generations() {
        let root = tempfile::tempdir().unwrap();
        let (_, obsolete) = generation(root.path(), b"obsolete");
        let (current, current_path) = generation(root.path(), b"current");
        let (_, active) = generation(root.path(), b"active");
        let active_hold = hold_use(&active).unwrap();
        let (_, unknown) = generation(root.path(), b"unknown");
        fs::write(unknown.join("owner-file"), b"preserve").unwrap();
        let (_, changed) = generation(root.path(), b"changed");
        fs::write(changed.join("model"), b"corrupt").unwrap();
        assert_eq!(
            collect(root.path(), "test", std::slice::from_ref(&current), false).unwrap(),
            vec![obsolete.clone()]
        );
        assert!(!obsolete.exists());
        assert!(active.exists());
        assert!(current_path.exists());
        assert!(unknown.exists());
        assert!(changed.exists());
        drop(active_hold);
        assert_eq!(
            collect(root.path(), "test", std::slice::from_ref(&current), false).unwrap(),
            vec![active]
        );
        assert!(
            collect(root.path(), "test", std::slice::from_ref(&current), false)
                .unwrap()
                .is_empty()
        );
    }
    #[cfg(feature = "runtime-fetch-test")]
    #[test]
    fn three_generations_keep_current_supported_predecessor_and_live_use() {
        use solstone_core_assets::windows_predecessor::{
            windows_predecessor, with_windows_predecessor_fixture,
        };
        let root = tempfile::tempdir().unwrap();
        let make = |value: u8| {
            let files: Vec<_> = ["containment.slpk", "venues.slpk"]
                .into_iter()
                .map(|name| Member {
                    file: name.into(),
                    sha256: format!("{:x}", Sha256::digest([value])),
                    size_bytes: 1,
                })
                .collect();
            let record = Generation::new("location-accuracy", files).unwrap();
            let path = record.directory(root.path());
            fs::create_dir_all(&path).unwrap();
            for f in &record.files {
                fs::write(path.join(&f.file), [value]).unwrap();
            }
            record.seal(&path).unwrap();
            (record, path)
        };
        let (_, a) = make(b'a');
        let (b, b_path) = make(b'b');
        let (c, c_path) = make(b'c');
        let mut previous = windows_predecessor().unwrap().clone();
        for asset in &mut previous
            .predecessor
            .groups
            .iter_mut()
            .find(|g| g.unit == "location-accuracy")
            .unwrap()
            .assets
        {
            let member = b
                .files
                .iter()
                .find(|m| asset.origin_key.ends_with(&format!("/{}", m.file)))
                .unwrap();
            asset.sha256 = member.sha256.clone();
            asset.size_bytes = member.size_bytes;
        }
        let hold = hold_use(&a).unwrap();
        with_windows_predecessor_fixture(previous.clone(), || {
            assert!(
                collect(
                    root.path(),
                    "location-accuracy",
                    std::slice::from_ref(&c),
                    true
                )
                .unwrap()
                .is_empty()
            );
            assert!(a.exists() && b_path.exists() && c_path.exists());
        });
        drop(hold);
        let mut malformed = previous.clone();
        malformed.schema_version = 999;
        with_windows_predecessor_fixture(malformed, || {
            assert!(
                collect(
                    root.path(),
                    "location-accuracy",
                    std::slice::from_ref(&c),
                    true
                )
                .unwrap()
                .is_empty()
            )
        });
        assert!(a.exists());
        with_windows_predecessor_fixture(previous, || {
            assert_eq!(
                collect(
                    root.path(),
                    "location-accuracy",
                    std::slice::from_ref(&c),
                    true
                )
                .unwrap(),
                vec![a.clone()]
            );
            for _ in 0..3 {
                assert!(
                    collect(
                        root.path(),
                        "location-accuracy",
                        std::slice::from_ref(&c),
                        true
                    )
                    .unwrap()
                    .is_empty()
                );
            }
        });
        assert!(b_path.exists() && c_path.exists());
    }

    #[test]
    fn admitted_retirement_retries_missing_members_but_keeps_unknown_owner_control() {
        let root = tempfile::tempdir().unwrap();
        let (record, path) = generation(root.path(), b"bytes");
        fs::write(path.join(RETIRING), serde_json::to_vec(&record).unwrap()).unwrap();
        fs::remove_file(path.join("model")).unwrap();
        assert_eq!(
            collect(root.path(), "test", &[], false).unwrap(),
            vec![path.clone()]
        );
        assert!(!path.exists());
        let record = Generation::new(
            "location-accuracy",
            vec![Member {
                file: "venues.slpk".into(),
                sha256: format!("{:x}", Sha256::digest(b"pack")),
                size_bytes: 4,
            }],
        )
        .unwrap();
        let path = record.directory(root.path());
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("venues.slpk"), b"pack").unwrap();
        record.seal(&path).unwrap();
        fs::write(path.join(".solstone-provider-manifest.json"), b"owner-file").unwrap();
        assert!(
            collect(root.path(), "location-accuracy", &[], false)
                .unwrap()
                .is_empty()
        );
        assert!(path.exists());
    }
}
