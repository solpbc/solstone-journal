// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Facet names that no longer belong to a live facet.
//!
//! A facet's directory name is fixed when it is created. When a facet is
//! merged or renamed away, its name is recorded in `facets/retired.json`
//! together with the facet's id and the id of the facet it now leads to.
//! Stored references to the name (segment assignments and per-segment
//! `talents/<name>/` output) resolve through that record, and creating a new
//! facet under the name is refused.
//!
//! A deleted facet waits in the trash and writes nothing here. Earlier builds
//! wrote a `deleted` entry; it stays on disk, and no reader counts it.
//!
//! The file sits directly under `facets/` and is not a directory, so every
//! reader that lists facet directories ignores it.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde_json::{Map, Value};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, JsonWriteOptions, ReadError, atomic_replace,
    serialize_json_bytes, write_bytes_exclusive, write_json,
};

use super::declaration::read_facet_declaration;
use super::error::{FacetStoreError, FacetWriteError};
use super::facet_id::is_well_formed_facet_id;
use super::paths::facets_dir;

pub const RETIRED_FACETS_FILE: &str = "retired.json";
const PREVIOUS_SUFFIX: &str = ".prev";

/// Why a facet name was retired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetiredFacetState {
    Merged,
    Renamed,
    Deleted,
}

impl RetiredFacetState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Merged => "merged",
            Self::Renamed => "renamed",
            Self::Deleted => "deleted",
        }
    }
}

/// One retired facet name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetiredFacet {
    pub state: RetiredFacetState,
    /// The retired facet's own id, when it had one.
    pub id: Option<String>,
    /// For a merge or rename, the id of the live facet references now resolve to.
    pub successor: Option<String>,
    pub title: Option<String>,
    pub at: Option<String>,
}

impl RetiredFacet {
    pub fn deleted(id: Option<String>, title: Option<String>) -> Self {
        Self {
            state: RetiredFacetState::Deleted,
            id,
            successor: None,
            title,
            at: Some(solstone_core_time::utc_rfc3339(Timestamp::now())),
        }
    }

    pub fn merged(id: Option<String>, successor: String, title: Option<String>) -> Self {
        Self {
            state: RetiredFacetState::Merged,
            id,
            successor: Some(successor),
            title,
            at: Some(solstone_core_time::utc_rfc3339(Timestamp::now())),
        }
    }

    pub fn renamed(id: Option<String>, successor: String) -> Self {
        Self {
            state: RetiredFacetState::Renamed,
            id,
            successor: Some(successor),
            title: None,
            at: Some(solstone_core_time::utc_rfc3339(Timestamp::now())),
        }
    }

    /// Whether the name leads to another facet: merged or renamed. A deleted
    /// entry, which builds before the trash wrote, leads nowhere and reserves
    /// nothing: every reader ignores it.
    pub fn redirects(&self) -> bool {
        matches!(
            self.state,
            RetiredFacetState::Merged | RetiredFacetState::Renamed
        )
    }

    /// Entries are compared on what resolution depends on; title and time are
    /// informational.
    pub fn same_identity(&self, other: &Self) -> bool {
        self.state == other.state && self.id == other.id && self.successor == other.successor
    }

    fn to_value(&self) -> Value {
        let mut object = Map::new();
        object.insert(
            "state".to_owned(),
            Value::String(self.state.as_str().to_owned()),
        );
        object.insert(
            "id".to_owned(),
            self.id.clone().map_or(Value::Null, Value::String),
        );
        if let Some(successor) = &self.successor {
            object.insert("successor".to_owned(), Value::String(successor.clone()));
        }
        if let Some(title) = &self.title {
            object.insert("title".to_owned(), Value::String(title.clone()));
        }
        if let Some(at) = &self.at {
            object.insert("at".to_owned(), Value::String(at.clone()));
        }
        Value::Object(object)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetiredRecordError {
    NotObject,
    MissingNames,
    External(String),
}

impl std::fmt::Display for RetiredRecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotObject => f.write_str("not a JSON object"),
            Self::MissingNames => f.write_str("missing names object"),
            Self::External(message) => f.write_str(message),
        }
    }
}
impl From<&str> for RetiredRecordError {
    fn from(message: &str) -> Self {
        Self::External(message.to_owned())
    }
}
impl From<String> for RetiredRecordError {
    fn from(message: String) -> Self {
        Self::External(message)
    }
}

/// What `facets/retired.json` currently holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetiredFacets {
    Absent,
    Loaded(BTreeMap<String, RetiredFacet>),
    /// The file was read but is not a valid record.
    Malformed(RetiredRecordError),
    /// The file exists but could not be read.
    Unreadable(RetiredRecordError),
}

impl RetiredFacets {
    /// Entries a reader may rely on. A damaged file yields none, which fails
    /// closed: every name that is not live then resolves to no facet.
    pub fn entries(&self) -> BTreeMap<String, RetiredFacet> {
        match self {
            Self::Loaded(entries) => entries.clone(),
            _ => BTreeMap::new(),
        }
    }

    /// Entries a writer may build on. A damaged file is never overwritten.
    pub fn entries_for_write(self) -> Result<BTreeMap<String, RetiredFacet>, FacetWriteError> {
        match self {
            Self::Absent => Ok(BTreeMap::new()),
            Self::Loaded(entries) => Ok(entries),
            Self::Malformed(detail) | Self::Unreadable(detail) => {
                Err(FacetWriteError::RetiredFileDamaged { detail })
            }
        }
    }
}

pub fn retired_facets_path(journal_root: &Path) -> Result<PathBuf, FacetWriteError> {
    Ok(facets_dir(journal_root)
        .map_err(FacetWriteError::Read)?
        .join(RETIRED_FACETS_FILE))
}

/// Outcome of attempting to repair a malformed `facets/retired.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetiredRepairOutcome<T> {
    /// `facets/retired.json` is absent or parses cleanly; nothing was changed.
    NotMalformed,
    /// `facets/retired.json` exists but could not be read as a regular file.
    Unreadable(RetiredRecordError),
    /// `facets/retired.json` was malformed, its raw bytes were preserved
    /// exclusively at `evidence_path`, and the rebuilt record was published in
    /// one atomic write without altering `.prev`.
    Repaired {
        detail: RetiredRecordError,
        evidence_path: PathBuf,
        report: T,
    },
}

enum PrimaryRetiredFile {
    Absent,
    Loaded(BTreeMap<String, RetiredFacet>),
    Malformed {
        detail: RetiredRecordError,
        bytes: Vec<u8>,
    },
    Unreadable(RetiredRecordError),
}

fn observe_retired_file(path: &Path) -> PrimaryRetiredFile {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return PrimaryRetiredFile::Absent,
        Err(error) => return PrimaryRetiredFile::Unreadable(error.to_string().into()),
    };
    if !metadata.file_type().is_file() {
        return PrimaryRetiredFile::Unreadable("not a regular file".into());
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return PrimaryRetiredFile::Absent,
        Err(error) => return PrimaryRetiredFile::Unreadable(error.to_string().into()),
    };
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(error) => {
            return PrimaryRetiredFile::Malformed {
                detail: error.to_string().into(),
                bytes,
            };
        }
    };
    match parse_retired_facets(text) {
        RetiredFacets::Absent => PrimaryRetiredFile::Absent,
        RetiredFacets::Loaded(entries) => PrimaryRetiredFile::Loaded(entries),
        RetiredFacets::Malformed(detail) => PrimaryRetiredFile::Malformed { detail, bytes },
        RetiredFacets::Unreadable(detail) => PrimaryRetiredFile::Unreadable(detail),
    }
}

/// Read `facets/retired.json`.
///
/// Keep the parse behaviorally identical to the indexer's reader in
/// `solstone-core-indexer-store` (`classification.rs` `read_retired_names`);
/// both are checked against one shared fixture corpus.
pub fn read_retired_facets(journal_root: &Path) -> RetiredFacets {
    let path = match retired_facets_path(journal_root) {
        Ok(path) => path,
        Err(error) => return RetiredFacets::Unreadable(error.to_string().into()),
    };
    match observe_retired_file(&path) {
        PrimaryRetiredFile::Absent => RetiredFacets::Absent,
        PrimaryRetiredFile::Loaded(entries) => RetiredFacets::Loaded(entries),
        PrimaryRetiredFile::Malformed { detail, .. } => RetiredFacets::Malformed(detail),
        PrimaryRetiredFile::Unreadable(detail) => RetiredFacets::Unreadable(detail),
    }
}

pub fn parse_retired_facets(text: &str) -> RetiredFacets {
    let root = match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(root)) => root,
        Ok(_) => return RetiredFacets::Malformed(RetiredRecordError::NotObject),
        Err(error) => return RetiredFacets::Malformed(error.to_string().into()),
    };
    let Some(Value::Object(names)) = root.get("names") else {
        return RetiredFacets::Malformed(RetiredRecordError::MissingNames);
    };
    let well_formed = |value: Option<&Value>| {
        value
            .and_then(Value::as_str)
            .filter(|id| is_well_formed_facet_id(id))
            .map(str::to_owned)
    };
    let mut entries = BTreeMap::new();
    for (name, entry) in names {
        let Some(entry) = entry.as_object() else {
            continue;
        };
        // An unknown state reserves the name like a deletion: no successor.
        let state = match entry.get("state").and_then(Value::as_str) {
            Some("merged") => RetiredFacetState::Merged,
            Some("renamed") => RetiredFacetState::Renamed,
            _ => RetiredFacetState::Deleted,
        };
        let successor = match state {
            RetiredFacetState::Merged | RetiredFacetState::Renamed => {
                well_formed(entry.get("successor"))
            }
            RetiredFacetState::Deleted => None,
        };
        entries.insert(
            name.clone(),
            RetiredFacet {
                state,
                id: well_formed(entry.get("id")),
                successor,
                title: entry
                    .get("title")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                at: entry.get("at").and_then(Value::as_str).map(str::to_owned),
            },
        );
    }
    RetiredFacets::Loaded(entries)
}

/// The retired entry for `name`, refusing when the file is damaged.
pub fn retired_facet_entry(
    journal_root: &Path,
    name: &str,
) -> Result<Option<RetiredFacet>, FacetWriteError> {
    Ok(read_retired_facets(journal_root)
        .entries_for_write()?
        .remove(name))
}

/// The id of the live facet at `name`, when its declaration carries one.
fn live_id(journal_root: &Path, name: &str) -> Result<Option<String>, FacetWriteError> {
    Ok(
        read_facet_declaration(journal_root, name)?.and_then(|snapshot| {
            snapshot
                .value()
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| is_well_formed_facet_id(id))
                .map(str::to_owned)
        }),
    )
}

/// Record a retired name under the facet trust lock (re-entrant for callers
/// that already hold it).
///
/// Writing an entry with the same identity is a no-op. An existing entry may
/// be replaced when it is a deleted entry from an earlier build, which no
/// reader counts, or a leftover of an operation on the live facet at the same
/// name that did not complete, and the new entry is written by that same
/// facet: every other difference is refused, because a committed redirect is
/// permanent.
pub fn record_retired_facet(
    journal_root: &Path,
    name: &str,
    entry: RetiredFacet,
) -> Result<(), FacetWriteError> {
    let _trust = crate::hold_facet_trust_lock(journal_root)?;
    let mut entries = read_retired_facets(journal_root).entries_for_write()?;
    if let Some(existing) = entries.get(name) {
        if existing.same_identity(&entry) {
            return Ok(());
        }
        if !existing.redirects() {
            entries.insert(name.to_owned(), entry);
            return write_retired_facets(journal_root, &entries);
        }
        let live = live_id(journal_root, name)?;
        let leftover = match (&live, &existing.id) {
            (Some(live), Some(existing)) => live == existing,
            // An id-less leftover of a facet that has been given an id since.
            (Some(_), None) => true,
            (None, _) => false,
        };
        if !(leftover && live.is_some() && live == entry.id) {
            return Err(FacetWriteError::RetiredEntryConflict {
                name: name.to_owned(),
            });
        }
    }
    entries.insert(name.to_owned(), entry);
    write_retired_facets(journal_root, &entries)
}

/// The exact bytes of the retired record and its last-good copy, taken before
/// an operation writes to them, so a rollback can put both back as they were.
#[derive(Clone, Debug)]
pub struct RetiredFilesSnapshot {
    record: Option<Vec<u8>>,
    previous: Option<Vec<u8>>,
}

fn previous_path(path: &Path) -> PathBuf {
    let mut previous = path.to_path_buf().into_os_string();
    previous.push(PREVIOUS_SUFFIX);
    PathBuf::from(previous)
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, FacetWriteError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(FacetWriteError::RetiredFileDamaged {
            detail: error.to_string().into(),
        }),
    }
}

pub fn snapshot_retired_files(
    journal_root: &Path,
) -> Result<RetiredFilesSnapshot, FacetWriteError> {
    let path = retired_facets_path(journal_root)?;
    Ok(RetiredFilesSnapshot {
        record: read_optional(&path)?,
        previous: read_optional(&previous_path(&path))?,
    })
}

/// Put the retired record back exactly as a snapshot found it.
pub fn restore_retired_files(
    journal_root: &Path,
    snapshot: &RetiredFilesSnapshot,
) -> Result<(), FacetWriteError> {
    let _trust = crate::hold_facet_trust_lock(journal_root)?;
    let path = retired_facets_path(journal_root)?;
    for (target, bytes) in [
        (path.clone(), &snapshot.record),
        (previous_path(&path), &snapshot.previous),
    ] {
        match bytes {
            Some(bytes) => solstone_core_journal_io::atomic_replace(
                &target,
                bytes,
                solstone_core_journal_io::AtomicWriteOptions { mode: Some(0o600) },
            )
            .map_err(FacetWriteError::DeclarationWrite)?,
            None => match fs::remove_file(&target) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(FacetWriteError::RetiredFileDamaged {
                        detail: error.to_string().into(),
                    });
                }
            },
        }
    }
    Ok(())
}

fn retired_json_options() -> JsonWriteOptions {
    JsonWriteOptions {
        mode: Some(0o600),
        indent: Some(2),
        sort_keys: false,
    }
}

fn retired_facets_value(entries: &BTreeMap<String, RetiredFacet>) -> Value {
    let names = entries
        .iter()
        .map(|(name, entry)| (name.clone(), entry.to_value()))
        .collect::<Map<_, _>>();
    let mut root = Map::new();
    root.insert("names".to_owned(), Value::Object(names));
    Value::Object(root)
}

fn serialize_retired_facets(
    path: &Path,
    entries: &BTreeMap<String, RetiredFacet>,
) -> Result<Vec<u8>, FacetWriteError> {
    let value = retired_facets_value(entries);
    serialize_json_bytes(&value, retired_json_options()).map_err(|source| {
        FacetWriteError::DeclarationWrite(AtomicWriteError::Io {
            path: path.to_path_buf(),
            source: io::Error::new(ErrorKind::InvalidData, source),
        })
    })
}

fn write_retired_primary_bytes(path: &Path, contents: &[u8]) -> Result<(), FacetWriteError> {
    atomic_replace(path, contents, AtomicWriteOptions { mode: Some(0o600) })
        .map_err(FacetWriteError::DeclarationWrite)
}

fn write_retired_facets(
    journal_root: &Path,
    entries: &BTreeMap<String, RetiredFacet>,
) -> Result<(), FacetWriteError> {
    let path = retired_facets_path(journal_root)?;
    let options = retired_json_options();
    // Keep the last good record beside the new one, so a later damaged write
    // can be recovered without freeing any name.
    if let Ok(previous) = fs::read_to_string(&path)
        && let RetiredFacets::Loaded(_) = parse_retired_facets(&previous)
        && let Ok(value) = serde_json::from_str::<Value>(&previous)
    {
        write_json(previous_path(&path), &value, options)
            .map_err(FacetWriteError::DeclarationWrite)?;
    }
    let contents = serialize_retired_facets(&path, entries)?;
    write_retired_primary_bytes(&path, &contents)
}

fn previous_read_error(path: &Path, source: io::Error) -> FacetWriteError {
    FacetWriteError::Read(FacetStoreError::Read(ReadError::Io {
        path: path.to_path_buf(),
        source,
    }))
}

fn read_previous_retired(path: &Path) -> Result<BTreeMap<String, RetiredFacet>, FacetWriteError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(previous_read_error(path, error)),
    };
    if !metadata.file_type().is_file() {
        return Err(previous_read_error(
            path,
            io::Error::new(ErrorKind::InvalidData, "not a regular file"),
        ));
    }
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(previous_read_error(path, error)),
    };
    match parse_retired_facets(&text) {
        RetiredFacets::Loaded(entries) => Ok(entries),
        RetiredFacets::Malformed(detail) | RetiredFacets::Unreadable(detail) => {
            Err(previous_read_error(
                path,
                io::Error::new(ErrorKind::InvalidData, detail.to_string()),
            ))
        }
        RetiredFacets::Absent => Err(previous_read_error(
            path,
            io::Error::new(ErrorKind::InvalidData, "missing retired facets record"),
        )),
    }
}

fn preserve_damaged_evidence(
    primary: &Path,
    damaged_bytes: &[u8],
) -> Result<PathBuf, FacetWriteError> {
    let stamp = Timestamp::now().strftime("%Y%m%dT%H%M%SZ").to_string();
    preserve_damaged_evidence_with_stamp(primary, damaged_bytes, &stamp)
}

fn preserve_damaged_evidence_with_stamp(
    primary: &Path,
    damaged_bytes: &[u8],
    stamp: &str,
) -> Result<PathBuf, FacetWriteError> {
    let base = format!("retired.json.malformed-{stamp}");
    let options = AtomicWriteOptions { mode: Some(0o600) };
    for attempt in 0..10_000u32 {
        let file_name = if attempt == 0 {
            base.clone()
        } else {
            format!("{base}-{attempt}")
        };
        let candidate = primary.with_file_name(file_name);
        match write_bytes_exclusive(&candidate, damaged_bytes, options) {
            Ok(()) => return Ok(candidate),
            Err(AtomicWriteError::Io { source, .. })
                if source.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(FacetWriteError::DeclarationWrite(error)),
        }
    }
    Err(FacetWriteError::DeclarationWrite(AtomicWriteError::Io {
        path: primary.with_file_name(base),
        source: io::Error::new(
            ErrorKind::AlreadyExists,
            "exhausted damaged evidence file suffixes",
        ),
    }))
}

#[cfg(test)]
mod repair_test_hooks {
    use std::cell::RefCell;
    use std::io;
    use std::path::Path;

    type BeforeLockHook = Box<dyn FnOnce()>;
    type BeforePublishHook = Box<dyn FnOnce(&Path) -> Result<(), io::Error>>;

    thread_local! {
        static BEFORE_LOCK: RefCell<Option<BeforeLockHook>> = RefCell::new(None);
        static BEFORE_PUBLISH: RefCell<Option<BeforePublishHook>> = RefCell::new(None);
    }

    pub(super) fn run_before_lock() {
        if let Some(hook) = BEFORE_LOCK.with(|slot| slot.borrow_mut().take()) {
            hook();
        }
    }

    pub(super) fn run_before_publish(evidence_path: &Path) -> Result<(), io::Error> {
        if let Some(hook) = BEFORE_PUBLISH.with(|slot| slot.borrow_mut().take()) {
            hook(evidence_path)
        } else {
            Ok(())
        }
    }

    pub(super) fn with_before_lock<T>(hook: impl FnOnce() + 'static, op: impl FnOnce() -> T) -> T {
        BEFORE_LOCK.with(|slot| {
            assert!(slot.borrow().is_none(), "before-lock hook already set");
            *slot.borrow_mut() = Some(Box::new(hook));
        });
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                BEFORE_LOCK.with(|slot| {
                    slot.borrow_mut().take();
                });
            }
        }
        let _reset = Reset;
        op()
    }

    pub(super) fn with_before_publish<T>(
        hook: impl FnOnce(&Path) -> Result<(), io::Error> + 'static,
        op: impl FnOnce() -> T,
    ) -> T {
        BEFORE_PUBLISH.with(|slot| {
            assert!(slot.borrow().is_none(), "before-publish hook already set");
            *slot.borrow_mut() = Some(Box::new(hook));
        });
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                BEFORE_PUBLISH.with(|slot| {
                    slot.borrow_mut().take();
                });
            }
        }
        let _reset = Reset;
        op()
    }
}

/// Rebuild a malformed `facets/retired.json` under the facet trust lock in one
/// atomic primary write, leaving `facets/retired.json.prev` untouched.
///
/// The record is re-observed after acquiring the lock. An absent `.prev`
/// backup starts from an empty map, whereas an unreadable, non-regular, or
/// malformed `.prev` backup stops safely before modifying any file. The caller
/// builds the complete replacement map from the damaged text and any loaded
/// `.prev` entries; every redirecting entry from `.prev` must survive with the
/// same identity. Exact damaged bytes are saved durably with exclusive
/// creation before replacing `facets/retired.json`.
pub fn repair_malformed_retired_facets<T, E, F>(
    journal_root: &Path,
    build: F,
) -> Result<RetiredRepairOutcome<T>, E>
where
    F: FnOnce(
        &str,
        BTreeMap<String, RetiredFacet>,
    ) -> Result<(BTreeMap<String, RetiredFacet>, T), E>,
    E: From<FacetWriteError>,
{
    #[cfg(test)]
    repair_test_hooks::run_before_lock();

    let _trust = crate::hold_facet_trust_lock(journal_root).map_err(FacetWriteError::from)?;
    let path = retired_facets_path(journal_root)?;
    let (detail, damaged_bytes) = match observe_retired_file(&path) {
        PrimaryRetiredFile::Absent | PrimaryRetiredFile::Loaded(_) => {
            return Ok(RetiredRepairOutcome::NotMalformed);
        }
        PrimaryRetiredFile::Unreadable(detail) => {
            return Ok(RetiredRepairOutcome::Unreadable(detail));
        }
        PrimaryRetiredFile::Malformed { detail, bytes } => (detail, bytes),
    };

    let previous = read_previous_retired(&previous_path(&path))?;
    let previous_redirects: BTreeMap<String, RetiredFacet> = previous
        .iter()
        .filter(|(_, entry)| entry.redirects())
        .map(|(name, entry)| (name.clone(), entry.clone()))
        .collect();

    let damaged_text = String::from_utf8_lossy(&damaged_bytes);
    let (rebuilt, report) = build(&damaged_text, previous)?;

    for (name, expected) in &previous_redirects {
        if !rebuilt
            .get(name)
            .is_some_and(|actual| actual.same_identity(expected))
        {
            return Err(FacetWriteError::RetiredEntryConflict { name: name.clone() }.into());
        }
    }

    let serialized = serialize_retired_facets(&path, &rebuilt)?;
    let evidence_path = preserve_damaged_evidence(&path, &damaged_bytes)?;

    #[cfg(test)]
    if let Err(source) = repair_test_hooks::run_before_publish(&evidence_path) {
        return Err(
            FacetWriteError::DeclarationWrite(AtomicWriteError::Io { path, source }).into(),
        );
    }

    write_retired_primary_bytes(&path, &serialized)?;

    Ok(RetiredRepairOutcome::Repaired {
        detail,
        evidence_path,
        report,
    })
}

/// Whether `name` is free for a new facet: no directory of any kind, and no
/// merged or renamed entry leading it to another facet. A deleted entry from
/// an earlier build doesn't count. A damaged retired file refuses.
pub fn facet_name_is_free(journal_root: &Path, name: &str) -> Result<bool, FacetWriteError> {
    let dir = facets_dir(journal_root)
        .map_err(FacetWriteError::Read)?
        .join(name);
    if solstone_core_journal_io::path_lexists(&dir)
        .map_err(|error| FacetWriteError::Read(super::error::FacetStoreError::from(error)))?
    {
        return Ok(false);
    }
    Ok(!retired_facet_entry(journal_root, name)?.is_some_and(|entry| entry.redirects()))
}

/// The first free name among `base`, `base-2`, `base-3`, ...
pub fn first_free_facet_name(journal_root: &Path, base: &str) -> Result<String, FacetWriteError> {
    if facet_name_is_free(journal_root, base)? {
        return Ok(base.to_owned());
    }
    for suffix in 2..10_000 {
        let candidate = format!("{base}-{suffix}");
        if facet_name_is_free(journal_root, &candidate)? {
            return Ok(candidate);
        }
    }
    Err(FacetWriteError::NameRetired {
        name: base.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        RetiredFacet, RetiredFacetState, RetiredFacets, RetiredRepairOutcome, facet_name_is_free,
        parse_retired_facets, preserve_damaged_evidence_with_stamp, read_retired_facets,
        record_retired_facet, repair_malformed_retired_facets, repair_test_hooks,
        retired_facets_path,
    };
    use crate::{FacetWriteError, create_facet, hold_facet_trust_lock};
    use serde_json::Value;
    use std::collections::BTreeMap;
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Barrier};
    use std::thread;

    const JUNIPER: &str = "11111111-1111-4111-8111-111111111111";
    const CEDAR: &str = "22222222-2222-4222-8222-222222222222";
    const BIRCH: &str = "33333333-3333-4333-8333-333333333333";

    fn seed_live_facet(root: &Path, name: &str, id: &str) {
        let dir = root.join("facets").join(name);
        fs::create_dir_all(&dir).expect("facet dir");
        fs::write(
            dir.join("facet.json"),
            format!(r#"{{"id":"{id}","title":"{name}"}}"#),
        )
        .expect("declaration");
    }

    fn evidence_files(root: &Path) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir(root.join("facets"))
            .expect("facets dir")
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("retired.json.malformed-"))
            })
            .collect();
        found.sort();
        found
    }

    #[test]
    fn retired_record_parse_matches_the_shared_corpus() {
        let corpus: Value = serde_json::from_str(
            &std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures/retired-facets-corpus.json"),
            )
            .expect("corpus"),
        )
        .expect("corpus json");
        for case in corpus["cases"].as_array().expect("cases") {
            let input = case["input"].as_str().expect("input");
            let parsed = match parse_retired_facets(input) {
                RetiredFacets::Loaded(entries) => Some(entries),
                _ => None,
            };
            match case["expected"].as_object() {
                None => assert!(parsed.is_none(), "{input}"),
                Some(expected) => {
                    let parsed = parsed.expect("loaded");
                    assert_eq!(parsed.len(), expected.len(), "{input}");
                    for (name, entry) in expected {
                        let got = &parsed[name];
                        assert_eq!(got.id.as_deref(), entry["id"].as_str(), "{input}");
                        assert_eq!(
                            got.successor.as_deref(),
                            entry["successor"].as_str(),
                            "{input}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn repair_publishes_all_entries_in_one_write_preserving_prev_and_enforcing_creation() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        seed_live_facet(root, "juniper", JUNIPER);
        seed_live_facet(root, "cedar", CEDAR);

        let prev_body = format!(
            "{{\n  \"names\": {{\n    \"alder\": {{\"state\": \"merged\", \"id\": null, \"successor\": \"{JUNIPER}\"}},\n    \"maple\": {{\"state\": \"renamed\", \"id\": \"{BIRCH}\", \"successor\": \"{CEDAR}\"}}\n  }}\n}}\n"
        );
        let prev_path = root.join("facets/retired.json.prev");
        let primary_path = root.join("facets/retired.json");
        fs::write(&prev_path, prev_body.as_bytes()).expect("prev");
        let damaged = b"{\"names\":{\"alder\":{},\"maple\":{},\"willow\":{},";
        fs::write(&primary_path, damaged).expect("damaged");

        // Ordinary writers still refuse while primary is damaged.
        assert!(matches!(
            record_retired_facet(root, "extra", RetiredFacet::deleted(None, None)),
            Err(FacetWriteError::RetiredFileDamaged { .. })
        ));

        let outcome = repair_malformed_retired_facets::<(), FacetWriteError, _>(
            root,
            |_text, mut previous| {
                previous.insert("willow".to_owned(), RetiredFacet::deleted(None, None));
                Ok((previous, ()))
            },
        )
        .expect("repair");

        let RetiredRepairOutcome::Repaired { evidence_path, .. } = outcome else {
            panic!("expected repaired, got {outcome:?}");
        };
        assert_eq!(fs::read(&evidence_path).expect("evidence"), damaged);
        assert_eq!(
            fs::read(&prev_path).expect("prev untouched"),
            prev_body.as_bytes(),
            "repair must never overwrite .prev"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&evidence_path)
                    .expect("meta")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
            assert_eq!(
                fs::metadata(&primary_path)
                    .expect("meta")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }

        let entries = match read_retired_facets(root) {
            RetiredFacets::Loaded(entries) => entries,
            other => panic!("expected loaded after repair, got {other:?}"),
        };
        assert_eq!(entries["alder"].successor.as_deref(), Some(JUNIPER));
        assert_eq!(entries["maple"].successor.as_deref(), Some(CEDAR));
        assert_eq!(entries["maple"].id.as_deref(), Some(BIRCH));
        assert_eq!(entries["willow"].state, RetiredFacetState::Deleted);
        assert!(entries["willow"].successor.is_none());

        // Redirects block creation; deleted-only name is reusable.
        assert!(!facet_name_is_free(root, "alder").expect("free check"));
        assert!(!facet_name_is_free(root, "maple").expect("free check"));
        assert!(matches!(
            create_facet(root, "alder", "Alder", "", "", "", None),
            Err(FacetWriteError::NameRetired { .. })
        ));
        assert!(facet_name_is_free(root, "willow").expect("deleted reusable"));
        create_facet(root, "willow", "Willow", "", "", "", None).expect("reused deleted name");
    }

    #[test]
    fn repair_succeeds_when_prev_is_absent_and_handles_invalid_utf8_primary() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        seed_live_facet(root, "juniper", JUNIPER);
        let primary = root.join("facets/retired.json");
        let raw_bad: &[u8] = b"\xff\xfe{\"names\":{\"willow\":";
        fs::write(&primary, raw_bad).expect("corrupt utf8");

        assert!(matches!(
            read_retired_facets(root),
            RetiredFacets::Malformed(_)
        ));
        assert!(matches!(
            record_retired_facet(root, "x", RetiredFacet::deleted(None, None)),
            Err(FacetWriteError::RetiredFileDamaged { .. })
        ));

        let outcome = repair_malformed_retired_facets::<(), FacetWriteError, _>(
            root,
            |_text, mut previous| {
                assert!(previous.is_empty());
                previous.insert("willow".to_owned(), RetiredFacet::deleted(None, None));
                Ok((previous, ()))
            },
        )
        .expect("repair without prev");

        let RetiredRepairOutcome::Repaired { evidence_path, .. } = outcome else {
            panic!("expected repaired, got {outcome:?}");
        };
        assert_eq!(
            fs::read(&evidence_path).expect("raw bytes preserved"),
            raw_bad
        );
        assert!(!root.join("facets/retired.json.prev").exists());
        let entries = read_retired_facets(root).entries();
        assert_eq!(entries["willow"].state, RetiredFacetState::Deleted);
    }

    #[test]
    fn repair_stops_safely_on_unreadable_non_regular_or_malformed_prev_then_retries() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        seed_live_facet(root, "juniper", JUNIPER);
        let primary = root.join("facets/retired.json");
        let prev = root.join("facets/retired.json.prev");
        let damaged = b"{\"names\":{";
        fs::write(&primary, damaged).expect("damaged");

        // 1. Cross-platform unreadable .prev: directory at .prev.
        fs::create_dir(&prev).expect("dir prev");
        assert!(
            repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, _| {
                panic!("build must not run when .prev is unreadable")
            })
            .is_err()
        );
        assert_eq!(fs::read(&primary).expect("primary unchanged"), damaged);
        assert!(evidence_files(root).is_empty());
        fs::remove_dir(&prev).expect("rm dir prev");

        // 2. Malformed JSON in .prev.
        let bad_prev = b"{\"names\": not-json";
        fs::write(&prev, bad_prev).expect("bad prev");
        assert!(
            repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, _| {
                panic!("build must not run when .prev is malformed")
            })
            .is_err()
        );
        assert_eq!(fs::read(&primary).expect("primary unchanged"), damaged);
        assert_eq!(fs::read(&prev).expect("prev unchanged"), bad_prev);
        assert!(evidence_files(root).is_empty());

        // 3. Valid JSON missing "names" in .prev.
        fs::write(&prev, b"{}").expect("missing names prev");
        assert!(
            repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, _| {
                panic!("build must not run when .prev misses names")
            })
            .is_err()
        );
        assert!(evidence_files(root).is_empty());

        // 4. Symlink at .prev (skip symlink creation on Windows without privilege).
        fs::remove_file(&prev).expect("rm prev");
        let target = temp.path().join("external.json");
        fs::write(&target, b"{\"names\":{}}").expect("target");
        #[cfg(unix)]
        let symlink_created = std::os::unix::fs::symlink(&target, &prev).is_ok();
        #[cfg(windows)]
        let symlink_created = match std::os::windows::fs::symlink_file(&target, &prev) {
            Ok(()) => true,
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => false,
            Err(error) => panic!("unexpected symlink error: {error}"),
        };
        if symlink_created {
            assert!(
                repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, _| {
                    panic!("build must not run when .prev is a symlink")
                })
                .is_err()
            );
            assert!(evidence_files(root).is_empty());
            fs::remove_file(&prev).expect("rm symlink prev");
        }

        // 5. Unix mode 0o000 unreadable .prev.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::write(&prev, b"{\"names\":{}}").expect("mode prev");
            fs::set_permissions(&prev, fs::Permissions::from_mode(0o000)).expect("chmod");
            if fs::read(&prev).is_err() {
                assert!(
                    repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, _| {
                        panic!("build must not run when .prev cannot be read")
                    })
                    .is_err()
                );
                assert!(evidence_files(root).is_empty());
            }
            fs::set_permissions(&prev, fs::Permissions::from_mode(0o600)).expect("chmod back");
        }

        // Restore valid .prev and retry: succeeds cleanly.
        let good_prev = format!(
            r#"{{"names":{{"alder":{{"state":"merged","id":null,"successor":"{JUNIPER}"}}}}}}"#
        );
        fs::write(&prev, &good_prev).expect("good prev");
        let outcome =
            repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_text, previous| {
                Ok((previous, ()))
            })
            .expect("retry succeeds");
        assert!(matches!(outcome, RetiredRepairOutcome::Repaired { .. }));
        assert_eq!(
            read_retired_facets(root).entries()["alder"]
                .successor
                .as_deref(),
            Some(JUNIPER)
        );
        assert_eq!(fs::read_to_string(&prev).expect("prev kept"), good_prev);
    }

    #[test]
    fn repair_stop_after_evidence_preserves_damaged_primary_and_retry_uses_distinct_suffix() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        seed_live_facet(root, "juniper", JUNIPER);
        let prev = root.join("facets/retired.json.prev");
        let primary = root.join("facets/retired.json");
        let good_prev = format!(
            r#"{{"names":{{"alder":{{"state":"merged","id":null,"successor":"{JUNIPER}"}}}}}}"#
        );
        let damaged = b"{\"names\":{\"alder\":";
        fs::write(&prev, &good_prev).expect("prev");
        fs::write(&primary, damaged).expect("damaged");

        let first_evidence = std::sync::Arc::new(std::sync::Mutex::new(None::<PathBuf>));
        let capture = Arc::clone(&first_evidence);
        let stopped = repair_test_hooks::with_before_publish(
            move |evidence| {
                *capture.lock().unwrap() = Some(evidence.to_path_buf());
                Err(io::Error::other("simulated stop before publish"))
            },
            || {
                repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, previous| {
                    Ok((previous, ()))
                })
            },
        );
        assert!(stopped.is_err());

        // Primary is still malformed, .prev is untouched, ordinary writers still refuse,
        // and the first evidence file is preserved intact.
        assert_eq!(fs::read(&primary).expect("primary intact"), damaged);
        assert_eq!(fs::read_to_string(&prev).expect("prev intact"), good_prev);
        assert!(matches!(
            record_retired_facet(root, "other", RetiredFacet::deleted(None, None)),
            Err(FacetWriteError::RetiredFileDamaged { .. })
        ));
        let first_path = first_evidence.lock().unwrap().clone().expect("saved first");
        assert_eq!(fs::read(&first_path).expect("first evidence"), damaged);

        // Retry completes cleanly and picks a distinct evidence path without clobbering the first.
        let retried =
            repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, previous| {
                Ok((previous, ()))
            })
            .expect("retry");
        let RetiredRepairOutcome::Repaired {
            evidence_path: second_path,
            ..
        } = retried
        else {
            panic!("expected repaired on retry");
        };
        assert_ne!(second_path, first_path);
        assert_eq!(fs::read(&first_path).expect("first untouched"), damaged);
        assert_eq!(fs::read(&second_path).expect("second evidence"), damaged);
        assert_eq!(
            read_retired_facets(root).entries()["alder"]
                .successor
                .as_deref(),
            Some(JUNIPER)
        );
        assert_eq!(
            fs::read_to_string(&prev).expect("prev untouched"),
            good_prev
        );

        // Deterministically prove same-second collision allocates -1 and -2 without clobbering.
        let fixed_stamp = "20260801T120000Z";
        let first = preserve_damaged_evidence_with_stamp(&primary, b"first", fixed_stamp)
            .expect("first stamped evidence");
        let second = preserve_damaged_evidence_with_stamp(&primary, b"second", fixed_stamp)
            .expect("second stamped evidence");
        let third = preserve_damaged_evidence_with_stamp(&primary, b"third", fixed_stamp)
            .expect("third stamped evidence");
        assert_eq!(
            first.file_name().and_then(|n| n.to_str()),
            Some("retired.json.malformed-20260801T120000Z")
        );
        assert_eq!(
            second.file_name().and_then(|n| n.to_str()),
            Some("retired.json.malformed-20260801T120000Z-1")
        );
        assert_eq!(
            third.file_name().and_then(|n| n.to_str()),
            Some("retired.json.malformed-20260801T120000Z-2")
        );
        assert_eq!(fs::read(&first).expect("first bytes"), b"first");
        assert_eq!(fs::read(&second).expect("second bytes"), b"second");
        assert_eq!(fs::read(&third).expect("third bytes"), b"third");
    }

    #[test]
    fn repair_rejects_dropping_or_altering_a_redirect_from_prev() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        seed_live_facet(root, "juniper", JUNIPER);
        let prev = root.join("facets/retired.json.prev");
        let primary = root.join("facets/retired.json");
        fs::write(
            &prev,
            format!(
                r#"{{"names":{{"alder":{{"state":"merged","id":null,"successor":"{JUNIPER}"}}}}}}"#
            ),
        )
        .expect("prev");
        fs::write(&primary, b"{bad").expect("damaged");

        let err = repair_malformed_retired_facets::<(), FacetWriteError, _>(root, |_, _| {
            Ok((BTreeMap::new(), ()))
        })
        .expect_err("must reject dropped prev redirect");
        assert!(matches!(err, FacetWriteError::RetiredEntryConflict { .. }));
        assert_eq!(fs::read(&primary).expect("primary untouched"), b"{bad");
        assert!(evidence_files(root).is_empty());
    }

    #[test]
    fn repair_rechecks_state_under_lock_when_primary_changes_before_lock_acquisition() {
        for turn_into_unreadable in [false, true] {
            let temp = tempfile::tempdir().expect("tempdir");
            let root = temp.path().to_path_buf();
            seed_live_facet(&root, "juniper", JUNIPER);
            let primary = retired_facets_path(&root).expect("path");
            fs::write(&primary, b"{malformed").expect("damaged");

            let trust = hold_facet_trust_lock(&root).expect("lock");
            let entered = Arc::new(Barrier::new(2));
            let worker_entered = Arc::clone(&entered);
            let worker_root = root.clone();

            let handle = thread::spawn(move || {
                repair_test_hooks::with_before_lock(
                    move || {
                        worker_entered.wait();
                    },
                    || {
                        repair_malformed_retired_facets::<(), FacetWriteError, _>(
                            &worker_root,
                            |_, _| panic!("build must not run after post-lock state change"),
                        )
                    },
                )
            });

            // Wait until the worker enters repair while primary is still malformed,
            // then replace primary under the lock before releasing it.
            entered.wait();
            if turn_into_unreadable {
                fs::remove_file(&primary).expect("rm malformed");
                fs::create_dir(&primary).expect("dir unreadable");
            } else {
                fs::write(
                    &primary,
                    format!(
                        r#"{{"names":{{"alder":{{"state":"merged","id":null,"successor":"{JUNIPER}"}}}}}}"#
                    ),
                )
                .expect("valid primary");
            }
            drop(trust);

            let outcome = handle.join().expect("join").expect("repair outcome");
            if turn_into_unreadable {
                assert!(matches!(outcome, RetiredRepairOutcome::Unreadable(_)));
                assert!(matches!(
                    read_retired_facets(&root),
                    RetiredFacets::Unreadable(_)
                ));
            } else {
                assert!(matches!(outcome, RetiredRepairOutcome::NotMalformed));
                assert_eq!(
                    read_retired_facets(&root).entries()["alder"]
                        .successor
                        .as_deref(),
                    Some(JUNIPER)
                );
            }
            assert!(evidence_files(&root).is_empty());
        }
    }
}
