// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashSet;
use std::error::Error;
use std::fmt;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use serde_json::{Number, Value};
use solstone_core_journal_io::AtomicWriteError;
#[cfg(not(unix))]
use solstone_core_journal_io::AtomicWriteOptions;
use solstone_core_journal_io::LockError;
use solstone_core_journal_io::LockOptions;
use solstone_core_journal_io::PathError;
use solstone_core_journal_io::ReadError;
use solstone_core_journal_io::Removed;
#[cfg(not(unix))]
use solstone_core_journal_io::atomic_replace_checked;
use solstone_core_journal_io::hold_lock;
use solstone_core_journal_io::path_lexists;
use solstone_core_journal_io::read_bytes;
use solstone_core_journal_io::remove_file;
use solstone_core_journal_io::zip2_name::{Zip2NameFailure, prove_zip2_directory};
use solstone_core_journal_io::{DEFAULT_STREAM, SegmentLayout};
use solstone_core_npy::{NpyBlob, parse_npy, write_npy};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::entity_paths::entity_memory_path;
use super::error::EntityStoreError;
use super::lifecycle::EntityLifecycleError;
use super::reconcile::{float_to_integer, integer_value, python_optional_json_equal};

pub(crate) const EMBEDDING_WIDTH: usize = 256;
const EMBEDDINGS_MEMBER: &str = "embeddings.npy";
const METADATA_MEMBER: &str = "metadata.npy";
const ENVELOPE_MEMBER: &str = "envelope.npy";
const ENVELOPE_FORMAT: &str = "solstone-voiceprint-envelope";
const CURRENT_ENVELOPE_VERSION: u32 = 1;

/// The encoder which produced a voiceprint embedding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderIdentity {
    pub id: String,
    pub sha256: String,
    pub width: usize,
}

/// Self-describing metadata for a voiceprint archive.
#[derive(Debug, Clone, PartialEq)]
pub struct VoiceprintEnvelope {
    pub version: u32,
    pub encoder: Option<EncoderIdentity>,
    pub extra: serde_json::Map<String, Value>,
}

impl Default for VoiceprintEnvelope {
    fn default() -> Self {
        Self {
            version: 0,
            encoder: None,
            extra: serde_json::Map::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VoiceprintArchive {
    pub embeddings: Vec<f32>,
    pub rows: usize,
    pub metadata: Vec<String>,
    pub envelope: VoiceprintEnvelope,
    pub unrecognized_members: Vec<String>,
}

impl VoiceprintArchive {
    /// Refuse formats we could not preserve when pruning removed recordings.
    pub fn ensure_editable(&self) -> Result<(), VoiceprintOperationError> {
        if let Some(member) = self.unrecognized_members.first() {
            return Err(VoiceprintOperationError::UnrecognizedNpzMember {
                member: member.clone(),
            });
        }
        if self.envelope.version > CURRENT_ENVELOPE_VERSION {
            return Err(VoiceprintOperationError::UnsupportedEnvelopeVersion {
                found: self.envelope.version,
                max_supported: CURRENT_ENVELOPE_VERSION,
            });
        }
        Ok(())
    }

    /// Whether this archive positively identifies the supplied running encoder.
    pub fn matches_running_encoder(&self, running_encoder: &EncoderIdentity) -> bool {
        self.envelope.encoder.as_ref() == Some(running_encoder)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceprintNpzError {
    Archive(String),
    NameProof(Zip2NameFailure),
    Invalid(String),
    EmbeddingWidth { found: usize },
}

impl fmt::Display for VoiceprintNpzError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Archive(message) | Self::Invalid(message) => formatter.write_str(message),
            Self::NameProof(failure) => write!(formatter, "invalid voiceprint archive: {failure}"),
            Self::EmbeddingWidth { found } => write!(
                formatter,
                "embeddings.npy width {found} does not match {EMBEDDING_WIDTH}"
            ),
        }
    }
}

impl Error for VoiceprintNpzError {}

/// One voiceprint row supplied to the durable batch writer.
#[derive(Debug, Clone, PartialEq)]
pub struct VoiceprintItem {
    pub embedding: Vec<f32>,
    pub metadata: Value,
}

/// A canonical, Python-equality-compatible metadata key field.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CanonicalKeyField {
    Absent,
    Bool(bool),
    Int(i128),
    Float(u64),
    Str(String),
}

/// The six metadata fields that identify a voiceprint row.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VoiceprintKey(pub [CanonicalKeyField; 6]);

/// One requested row removal with an optional expected complete metadata value.
///
/// A present value provides the exact-match safety required by durable undo.
/// `None` removes every row with the canonical six-field key `(day, segment_key, source, sentence_id, stream, stream_layout)`, matching the
/// authenticated direct speaker-management operation.
#[derive(Debug, Clone, PartialEq)]
pub struct VoiceprintRemoval {
    pub key: Value,
    pub expected_metadata: Option<Value>,
}

/// Per-cause count for rows that were not removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VoiceprintSkipReasons {
    pub missing: usize,
    pub metadata_mismatch: usize,
}

/// Result of applying one or more voiceprint removals.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VoiceprintRemovalReport {
    pub removed_count: usize,
    pub skipped_count: usize,
    pub skipped_reasons: VoiceprintSkipReasons,
    pub file_removed: bool,
}

/// Failure while reading or mutating an entity voiceprint archive.
#[derive(Debug)]
pub enum VoiceprintOperationError {
    Lifecycle(EntityLifecycleError),
    Lock(LockError),
    Read(ReadError),
    Write(AtomicWriteError),
    Path(PathError),
    Npz(VoiceprintNpzError),
    MetadataJson(String),
    PublicationRefused(String),
    MetadataNotObject,
    InvalidRemovalKey,
    UnsupportedKeyField {
        field: &'static str,
    },
    DuplicateExactMatch,
    UnrecognizedNpzMember {
        member: String,
    },
    EncoderIdentityMismatch {
        stored_encoder_id: String,
        caller_encoder_id: String,
    },
    UnsupportedEnvelopeVersion {
        found: u32,
        max_supported: u32,
    },
}

impl fmt::Display for VoiceprintOperationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lifecycle(error) => error.fmt(formatter),
            Self::Lock(error) => error.fmt(formatter),
            Self::Read(error) => error.fmt(formatter),
            Self::Write(error) => error.fmt(formatter),
            Self::Path(error) => error.fmt(formatter),
            Self::Npz(error) => error.fmt(formatter),
            Self::PublicationRefused(detail) => formatter.write_str(detail),
            Self::MetadataJson(error) => {
                write!(formatter, "invalid voiceprint metadata JSON: {error}")
            }
            Self::MetadataNotObject => formatter.write_str("voiceprint metadata must be an object"),
            Self::InvalidRemovalKey => {
                formatter.write_str("voiceprint removal key must be an object")
            }
            Self::UnsupportedKeyField { field } => {
                write!(formatter, "voiceprint key field {field} must be a scalar")
            }
            Self::DuplicateExactMatch => {
                formatter.write_str("voiceprint removal locator matched multiple rows")
            }
            Self::UnrecognizedNpzMember { member } => {
                write!(
                    formatter,
                    "voiceprint archive has unrecognized member {member}"
                )
            }
            Self::EncoderIdentityMismatch {
                stored_encoder_id,
                caller_encoder_id,
            } => write!(
                formatter,
                "voiceprint encoder {stored_encoder_id} does not match {caller_encoder_id}"
            ),
            Self::UnsupportedEnvelopeVersion {
                found,
                max_supported,
            } => write!(
                formatter,
                "voiceprint envelope version {found} exceeds supported version {max_supported}"
            ),
        }
    }
}

impl Error for VoiceprintOperationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lifecycle(error) => Some(error),
            Self::Lock(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::Write(error) => Some(error),
            Self::Path(error) => Some(error),
            Self::Npz(error) => Some(error),
            Self::PublicationRefused(_)
            | Self::MetadataJson(_)
            | Self::MetadataNotObject
            | Self::InvalidRemovalKey
            | Self::UnsupportedKeyField { .. }
            | Self::DuplicateExactMatch
            | Self::UnrecognizedNpzMember { .. }
            | Self::EncoderIdentityMismatch { .. }
            | Self::UnsupportedEnvelopeVersion { .. } => None,
        }
    }
}

impl From<EntityLifecycleError> for VoiceprintOperationError {
    fn from(error: EntityLifecycleError) -> Self {
        Self::Lifecycle(error)
    }
}

impl From<LockError> for VoiceprintOperationError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}

impl From<ReadError> for VoiceprintOperationError {
    fn from(error: ReadError) -> Self {
        Self::Read(error)
    }
}

impl From<AtomicWriteError> for VoiceprintOperationError {
    fn from(error: AtomicWriteError) -> Self {
        Self::Write(error)
    }
}

impl From<PathError> for VoiceprintOperationError {
    fn from(error: PathError) -> Self {
        Self::Path(error)
    }
}

impl From<VoiceprintNpzError> for VoiceprintOperationError {
    fn from(error: VoiceprintNpzError) -> Self {
        Self::Npz(error)
    }
}

/// L2-normalize an embedding vector, returning `None` for a zero vector.
pub fn normalize_embedding(embedding: &[f32]) -> Option<Vec<f32>> {
    let norm = embedding
        .iter()
        .map(|value| value * value)
        .sum::<f32>()
        .sqrt();
    (norm > 0.0).then(|| embedding.iter().map(|value| value / norm).collect())
}

/// Load a valid entity voiceprint archive, collapsing absence and read failures to `None`.
pub fn load_entity_voiceprints_file(
    journal_root: &Path,
    entity_id: &str,
) -> Option<VoiceprintArchive> {
    match try_load_entity_voiceprints_file(journal_root, entity_id) {
        Ok(archive) => archive,
        Err(error) => {
            log::warn!(
                "failed to load voiceprints for entity {}: {}",
                entity_id,
                error
            );
            None
        }
    }
}

/// Load an entity voiceprint archive while preserving read and parse failures.
pub fn try_load_entity_voiceprints_file(
    journal_root: &Path,
    entity_id: &str,
) -> Result<Option<VoiceprintArchive>, VoiceprintOperationError> {
    let (_directory, path) = resolve_voiceprint_path(journal_root, entity_id, false)?;
    load_voiceprints(&path)
}

/// Load an entity voiceprint archive from an already-resolved entity directory.
///
/// `try_load_entity_voiceprints_file` resolves `entity_id` through the journal
/// identity map, and building that map reads every `entities/*/entity.json` on
/// disk. A caller that resolves many entities in one pass holds the map itself
/// and calls this instead, so the scan happens once rather than once per lookup.
pub fn try_load_entity_voiceprints_in_dir(
    journal_root: &Path,
    entity_dir: &str,
) -> Result<Option<VoiceprintArchive>, VoiceprintOperationError> {
    let path =
        entity_voiceprints_path(journal_root, entity_dir).map_err(EntityLifecycleError::from)?;
    load_voiceprints(&path)
}

/// The voiceprint archive path of the entity folder `entity_dir`, present or not.
pub fn entity_voiceprints_path(
    journal_root: &Path,
    entity_dir: &str,
) -> Result<PathBuf, EntityStoreError> {
    let identity = super::paths::identity_path(journal_root, entity_dir)?;
    Ok(identity
        .parent()
        .expect("identity path always has an entity directory")
        .join("voiceprints.npz"))
}

/// Return saved voiceprint identity keys for idempotency checks.
pub fn load_existing_voiceprint_keys(
    journal_root: &Path,
    entity_id: &str,
) -> HashSet<VoiceprintKey> {
    let Some(archive) = load_entity_voiceprints_file(journal_root, entity_id) else {
        return HashSet::new();
    };
    let mut keys = HashSet::with_capacity(archive.metadata.len());
    for metadata in &archive.metadata {
        match voiceprint_removal_key(metadata) {
            Ok(key) => {
                keys.insert(key);
            }
            Err(error) => {
                log::warn!(
                    "failed to read voiceprint key for entity {}: {}",
                    entity_id,
                    error
                );
                return HashSet::new();
            }
        }
    }
    keys
}

/// Append a batch of caller-normalized voiceprints in one locked write.
pub fn save_voiceprints_batch(
    journal_root: &Path,
    entity_id: &str,
    new_items: &[VoiceprintItem],
    running_encoder: &EncoderIdentity,
) -> Result<usize, VoiceprintOperationError> {
    save_voiceprints_batch_checked(journal_root, entity_id, new_items, running_encoder, &|| {
        Ok(())
    })
}

pub fn save_voiceprints_batch_checked(
    journal_root: &Path,
    entity_id: &str,
    new_items: &[VoiceprintItem],
    running_encoder: &EncoderIdentity,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<usize, VoiceprintOperationError> {
    if new_items.is_empty() {
        return Ok(0);
    }
    checkpoint().map_err(VoiceprintOperationError::PublicationRefused)?;
    let _trust =
        crate::hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::TrustLock)?;
    checkpoint().map_err(VoiceprintOperationError::PublicationRefused)?;
    // A voice drawn from a recording that went to the trash while it was read
    // isn't saved: its voices left with it. Checked under the trust lock,
    // which the trash holds while a recording moves.
    let kept_items: Vec<VoiceprintItem>;
    let new_items = if new_items
        .iter()
        .any(|item| recording_removed(journal_root, &item.metadata))
    {
        kept_items = new_items
            .iter()
            .filter(|item| !recording_removed(journal_root, &item.metadata))
            .cloned()
            .collect();
        if kept_items.is_empty() {
            return Ok(0);
        }
        &kept_items[..]
    } else {
        new_items
    };
    let (_directory, path) = resolve_voiceprint_path(journal_root, entity_id, true)?;
    let parent = capture_voiceprint_parent(&path)?;
    let admitted = || {
        checkpoint()?;
        parent
            .revalidate_canonical_binding()
            .map_err(|error| error.to_string())
    };
    let _lock = hold_lock(&path, LockOptions::default())?;
    admitted().map_err(VoiceprintOperationError::PublicationRefused)?;
    let mut archive = load_voiceprints(&path)?.unwrap_or_else(empty_archive);
    ensure_mutation_allowed(&archive, running_encoder)?;
    for item in new_items {
        archive.embeddings.extend_from_slice(&item.embedding);
        archive.metadata.push(serialize_metadata(&item.metadata)?);
    }
    archive.rows = archive.metadata.len();
    admitted().map_err(VoiceprintOperationError::PublicationRefused)?;
    write_and_verify_voiceprints_bound(&path, &parent, &archive, running_encoder, &admitted)?;
    Ok(new_items.len())
}

/// Rewrite metadata in place only when the mutator reports changes.
pub fn rewrite_voiceprint_metadata<F>(
    journal_root: &Path,
    entity_id: &str,
    running_encoder: &EncoderIdentity,
    mutator: F,
) -> Result<usize, VoiceprintOperationError>
where
    F: FnOnce(&mut [Value]) -> usize,
{
    let _trust =
        crate::hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::TrustLock)?;
    let Ok((_directory, path)) = resolve_voiceprint_path(journal_root, entity_id, false) else {
        return Ok(0);
    };
    if !path_lexists(&path)? {
        return Ok(0);
    }
    let _lock = hold_lock(&path, LockOptions::default())?;
    let Some(mut archive) = load_voiceprints(&path)? else {
        return Ok(0);
    };
    ensure_mutation_allowed(&archive, running_encoder)?;
    let mut metadata = parse_metadata_values(&archive.metadata)?;
    let updates = mutator(&mut metadata);
    if updates == 0 {
        return Ok(0);
    }
    archive.metadata = metadata
        .iter()
        .map(serialize_metadata)
        .collect::<Result<_, _>>()?;
    write_and_verify_voiceprints(&path, &archive, running_encoder, &|| Ok(()))?;
    Ok(updates)
}

/// One voiceprint row that left with a recording going to the trash, kept with
/// it so a recover puts the row back exactly as it was.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TakenVoiceprint {
    pub entity_id: String,
    pub embedding: Vec<f32>,
    pub metadata: Value,
}

/// A recording, as a voiceprint row names it: `(day, stream, segment key)`,
/// the default stream as `_default`.
pub type VoiceprintRecording = (String, String, String);

fn row_recording(metadata: &Value) -> Option<VoiceprintRecording> {
    let object = metadata.as_object()?;
    let day = object.get("day")?.as_str()?.to_owned();
    let key = object.get("segment_key")?.as_str()?.to_owned();
    let stream = match object.get("stream").and_then(Value::as_str) {
        Some(stream) if !stream.is_empty() => stream.to_owned(),
        _ => "_default".to_owned(),
    };
    Some((day, stream, key))
}

/// Whether the owner removed the recording a row was drawn from.
fn recording_removed(journal_root: &Path, metadata: &Value) -> bool {
    row_recording(metadata).is_some_and(|(day, stream, key)| {
        solstone_core_segment::segment_removed(journal_root, &day, &stream, &key)
    })
}

/// The encoder every writer stamps while the running one isn't resolved.
pub fn unresolved_encoder() -> EncoderIdentity {
    EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0".repeat(64),
        width: EMBEDDING_WIDTH,
    }
}

/// Every live entity's voiceprint rows drawn from `recordings`, as they are.
pub fn recording_voiceprints(
    journal_root: &Path,
    recordings: &std::collections::BTreeSet<VoiceprintRecording>,
) -> Result<Vec<TakenVoiceprint>, VoiceprintOperationError> {
    voiceprints_of(journal_root, recordings, false)
}

/// Take every live entity's voiceprint rows drawn from `recordings` out of
/// its archive, for the trash, and return them. Under the entity trust lock
/// (re-entrant for a trash hold that has it), then each archive's own.
pub fn take_recording_voiceprints(
    journal_root: &Path,
    recordings: &std::collections::BTreeSet<VoiceprintRecording>,
) -> Result<Vec<TakenVoiceprint>, VoiceprintOperationError> {
    voiceprints_of(journal_root, recordings, true)
}

fn voiceprints_of(
    journal_root: &Path,
    recordings: &std::collections::BTreeSet<VoiceprintRecording>,
    take: bool,
) -> Result<Vec<TakenVoiceprint>, VoiceprintOperationError> {
    let mut taken = Vec::new();
    if recordings.is_empty() {
        return Ok(taken);
    }
    let _trust =
        crate::hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::TrustLock)?;
    let entities = super::journal_entities::live_journal_entities(journal_root)
        .map_err(|error| VoiceprintOperationError::Lifecycle(EntityLifecycleError::Store(error)))?;
    for (entity_dir, entity) in entities {
        // Each person on their own: one whose voices can't be read keeps
        // them, and is named; the rest still go. The folder comes from the
        // one identity scan above: resolving each id again would read every
        // identity once per person.
        let archive = match try_load_entity_voiceprints_in_dir(journal_root, &entity_dir) {
            Ok(Some(archive)) => archive,
            Ok(None) => continue,
            Err(error) => {
                log::warn!("voices of {} left as they are: {error}", entity.id);
                continue;
            }
        };
        let Ok(metadata) = parse_metadata_values(&archive.metadata) else {
            log::warn!("voices of {} left as they are: unreadable rows", entity.id);
            continue;
        };
        let mut removals = Vec::new();
        for (embedding, row) in archive
            .embeddings
            .chunks_exact(EMBEDDING_WIDTH)
            .zip(metadata.iter())
        {
            if row_recording(row).is_some_and(|recording| recordings.contains(&recording)) {
                taken.push(TakenVoiceprint {
                    entity_id: entity.id.clone(),
                    embedding: embedding.to_vec(),
                    metadata: row.clone(),
                });
                removals.push(VoiceprintRemoval {
                    key: row.clone(),
                    expected_metadata: None,
                });
            }
        }
        if removals.is_empty() || !take {
            continue;
        }
        let encoder = archive
            .envelope
            .encoder
            .clone()
            .unwrap_or_else(unresolved_encoder);
        if let Err(error) =
            remove_voiceprints_by_key_in_dir(journal_root, &entity_dir, &removals, &encoder)
        {
            log::warn!("voices of {} left as they are: {error}", entity.id);
        }
    }
    Ok(taken)
}

/// Remove the rows drawn from recordings the owner removed, from `entity`'s
/// voiceprints or, with `None`, every live entity's: for a person or a
/// speakers wipe coming back from the trash, which a recording's delete
/// couldn't reach while it waited. Returns how many went.
pub fn prune_removed_recording_voiceprints(
    journal_root: &Path,
    entity: Option<&str>,
) -> Result<usize, VoiceprintOperationError> {
    let _trust =
        crate::hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::TrustLock)?;
    // Every live entity comes with its folder from one identity scan; a
    // single named one is resolved on its own.
    let entities: Vec<(Option<String>, String)> = match entity {
        Some(id) => vec![(None, id.to_owned())],
        None => super::journal_entities::live_journal_entities(journal_root)
            .map_err(|error| {
                VoiceprintOperationError::Lifecycle(EntityLifecycleError::Store(error))
            })?
            .into_iter()
            .map(|(entity_dir, entity)| (Some(entity_dir), entity.id))
            .collect(),
    };
    let mut pruned = 0;
    for (entity_dir, id) in entities {
        let archive = match &entity_dir {
            Some(entity_dir) => try_load_entity_voiceprints_in_dir(journal_root, entity_dir)?,
            None => try_load_entity_voiceprints_file(journal_root, &id)?,
        };
        let Some(archive) = archive else {
            continue;
        };
        let removals: Vec<VoiceprintRemoval> = parse_metadata_values(&archive.metadata)?
            .into_iter()
            .filter(|row| recording_removed(journal_root, row))
            .map(|row| VoiceprintRemoval {
                key: row,
                expected_metadata: None,
            })
            .collect();
        if removals.is_empty() {
            continue;
        }
        let encoder = archive
            .envelope
            .encoder
            .clone()
            .unwrap_or_else(unresolved_encoder);
        pruned += match &entity_dir {
            Some(entity_dir) => {
                remove_voiceprints_by_key_in_dir(journal_root, entity_dir, &removals, &encoder)
            }
            None => remove_voiceprints_by_key(journal_root, &id, &removals, &encoder),
        }?
        .removed_count;
    }
    Ok(pruned)
}

/// Put back rows [`take_recording_voiceprints`] took, for a recover: each to
/// its entity when it's live and the row's key isn't there. Returns how many
/// went back, and how many had no live entity to go to.
pub fn put_back_recording_voiceprints(
    journal_root: &Path,
    rows: &[TakenVoiceprint],
) -> Result<(usize, usize), VoiceprintOperationError> {
    let mut by_entity = std::collections::BTreeMap::<&str, Vec<&TakenVoiceprint>>::new();
    for row in rows {
        by_entity
            .entry(row.entity_id.as_str())
            .or_default()
            .push(row);
    }
    let _trust =
        crate::hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::TrustLock)?;
    let live: HashSet<String> = super::journal_entities::live_journal_entities(journal_root)
        .map_err(|error| VoiceprintOperationError::Lifecycle(EntityLifecycleError::Store(error)))?
        .into_iter()
        .map(|(_, entity)| entity.id)
        .collect();
    let (mut put, mut homeless) = (0, 0);
    for (taken_by, rows) in by_entity {
        // A person merged since takes them as their survivor.
        let Some(entity_id) = crate::answered_or_survivor(journal_root, taken_by, |id| {
            live.contains(id).then(|| id.to_owned())
        }) else {
            homeless += rows.len();
            continue;
        };
        let entity_id = entity_id.as_str();
        let existing = load_existing_voiceprint_keys(journal_root, entity_id);
        let items: Vec<VoiceprintItem> = rows
            .into_iter()
            .filter(|row| {
                voiceprint_key_from_metadata(&row.metadata)
                    .is_ok_and(|key| !existing.contains(&key))
            })
            .map(|row| VoiceprintItem {
                embedding: row.embedding.clone(),
                metadata: row.metadata.clone(),
            })
            .collect();
        let encoder = try_load_entity_voiceprints_file(journal_root, entity_id)?
            .and_then(|archive| archive.envelope.encoder)
            .unwrap_or_else(unresolved_encoder);
        put += save_voiceprints_batch(journal_root, entity_id, &items, &encoder)?;
    }
    Ok((put, homeless))
}

/// Remove rows by exact Python-equality-compatible key and metadata match.
pub fn remove_voiceprints_by_key(
    journal_root: &Path,
    entity_id: &str,
    removals: &[VoiceprintRemoval],
    running_encoder: &EncoderIdentity,
) -> Result<VoiceprintRemovalReport, VoiceprintOperationError> {
    if removals.is_empty() {
        return Ok(VoiceprintRemovalReport::default());
    }
    let _trust =
        crate::hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::TrustLock)?;
    remove_voiceprints_at(
        resolve_voiceprint_path(journal_root, entity_id, false).ok(),
        removals,
        running_encoder,
    )
}

/// [`remove_voiceprints_by_key`] for a caller whose own read of the journal's
/// entities gave the folder: finding an id's folder reads every identity, so a
/// caller going through many entities passes each folder instead.
pub fn remove_voiceprints_by_key_in_dir(
    journal_root: &Path,
    entity_dir: &str,
    removals: &[VoiceprintRemoval],
    running_encoder: &EncoderIdentity,
) -> Result<VoiceprintRemovalReport, VoiceprintOperationError> {
    if removals.is_empty() {
        return Ok(VoiceprintRemovalReport::default());
    }
    let _trust =
        crate::hold_entity_trust_lock(journal_root).map_err(EntityLifecycleError::TrustLock)?;
    let place = entity_voiceprints_path(journal_root, entity_dir)
        .ok()
        .and_then(|path| Some((path.parent()?.to_path_buf(), path)));
    remove_voiceprints_at(place, removals, running_encoder)
}

/// Remove `removals` from the archive at `place` (its folder and its file);
/// with no place, every row counts as missing. The caller holds the trust lock.
#[expect(
    clippy::disallowed_methods,
    reason = "not moved in stage 1: a speaker correction or undo removing voiceprint rows derived from it (board row 12, a product call left to the stage that moves it)"
)]
fn remove_voiceprints_at(
    place: Option<(PathBuf, PathBuf)>,
    removals: &[VoiceprintRemoval],
    running_encoder: &EncoderIdentity,
) -> Result<VoiceprintRemovalReport, VoiceprintOperationError> {
    let mut report = VoiceprintRemovalReport::default();
    let Some((directory, path)) = place else {
        mark_all_missing(&mut report, removals.len());
        return Ok(report);
    };
    if !path_lexists(&path)? {
        mark_all_missing(&mut report, removals.len());
        return Ok(report);
    }
    let normalized_removals = removals
        .iter()
        .map(removal_key)
        .collect::<Result<Vec<_>, _>>()?;

    let _lock = hold_lock(&path, LockOptions::default())?;
    let Some(archive) = load_voiceprints(&path)? else {
        mark_all_missing(&mut report, removals.len());
        return Ok(report);
    };
    ensure_mutation_allowed(&archive, running_encoder)?;
    let metadata = parse_metadata_values(&archive.metadata)?;
    let keys = archive
        .metadata
        .iter()
        .map(|value| voiceprint_removal_key(value))
        .collect::<Result<Vec<_>, _>>()?;
    let mut remove_indexes = HashSet::new();
    for (removal, key) in removals.iter().zip(&normalized_removals) {
        let key_matches = metadata
            .iter()
            .enumerate()
            .filter_map(|(index, stored)| (keys[index] == *key).then_some((index, stored)))
            .collect::<Vec<_>>();
        if removal.expected_metadata.is_none() {
            if key_matches.is_empty() {
                report.skipped_reasons.missing += 1;
            } else {
                remove_indexes.extend(key_matches.into_iter().map(|(index, _)| index));
            }
            continue;
        }
        let exact_matches = key_matches
            .iter()
            .filter_map(|(index, stored)| {
                python_optional_json_equal(Some(*stored), removal.expected_metadata.as_ref())
                    .then_some(*index)
            })
            .collect::<Vec<_>>();
        if exact_matches.len() > 1 {
            return Err(VoiceprintOperationError::DuplicateExactMatch);
        }
        if let Some(index) = exact_matches.first() {
            remove_indexes.insert(*index);
            continue;
        }
        if !key_matches.is_empty() {
            report.skipped_reasons.metadata_mismatch += 1;
        } else {
            report.skipped_reasons.missing += 1;
        }
    }
    report.skipped_count =
        report.skipped_reasons.missing + report.skipped_reasons.metadata_mismatch;
    if remove_indexes.is_empty() {
        return Ok(report);
    }
    report.removed_count = remove_indexes.len();
    if remove_indexes.len() == archive.rows {
        let removed = remove_file(&directory, "voiceprints.npz")?;
        report.file_removed = matches!(removed, Removed::Unlinked);
        return Ok(report);
    }
    let mut kept = empty_archive();
    for (index, (embedding, metadata)) in archive
        .embeddings
        .chunks_exact(EMBEDDING_WIDTH)
        .zip(metadata.iter())
        .enumerate()
    {
        if !remove_indexes.contains(&index) {
            kept.embeddings.extend_from_slice(embedding);
            kept.metadata.push(serialize_metadata(metadata)?);
        }
    }
    kept.rows = kept.metadata.len();
    write_and_verify_voiceprints(&path, &kept, running_encoder, &|| Ok(()))?;
    Ok(report)
}

/// Extract the normalized six-field key `(day, segment_key, source, sentence_id, stream, stream_layout)` from one serialized metadata row.
pub(crate) fn voiceprint_removal_key(
    metadata: &str,
) -> Result<VoiceprintKey, VoiceprintOperationError> {
    let value = serde_json::from_str(metadata)
        .map_err(|error| VoiceprintOperationError::MetadataJson(error.to_string()))?;
    voiceprint_key_from_metadata(&value)
}

pub(crate) fn resolve_voiceprint_path(
    journal_root: &Path,
    entity_id: &str,
    create: bool,
) -> Result<(PathBuf, PathBuf), EntityLifecycleError> {
    let directory = entity_memory_path(journal_root, entity_id, create)?;
    Ok((directory.clone(), directory.join("voiceprints.npz")))
}

fn empty_archive() -> VoiceprintArchive {
    VoiceprintArchive {
        embeddings: Vec::new(),
        rows: 0,
        metadata: Vec::new(),
        envelope: VoiceprintEnvelope::default(),
        unrecognized_members: Vec::new(),
    }
}

fn load_voiceprints(path: &Path) -> Result<Option<VoiceprintArchive>, VoiceprintOperationError> {
    if !path_lexists(path)? {
        return Ok(None);
    }
    let bytes = read_bytes(path, Vec::new())?;
    read_voiceprints_npz(&bytes).map(Some).map_err(Into::into)
}

fn write_and_verify_voiceprints(
    path: &Path,
    archive: &VoiceprintArchive,
    selected_encoder: &EncoderIdentity,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), VoiceprintOperationError> {
    checkpoint().map_err(VoiceprintOperationError::PublicationRefused)?;
    let parent = capture_voiceprint_parent(path)?;
    write_and_verify_voiceprints_bound(path, &parent, archive, selected_encoder, checkpoint)
}

fn capture_voiceprint_parent(
    path: &Path,
) -> Result<solstone_core_journal_io::JournalRoot, VoiceprintOperationError> {
    solstone_core_journal_io::JournalRoot::open(path.parent().expect("voiceprints have a parent"))
        .map_err(|error| {
            VoiceprintOperationError::Write(AtomicWriteError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::other(error.to_string()),
            })
        })
}

fn write_and_verify_voiceprints_bound(
    path: &Path,
    parent: &solstone_core_journal_io::JournalRoot,
    archive: &VoiceprintArchive,
    selected_encoder: &EncoderIdentity,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), VoiceprintOperationError> {
    let publication_checkpoint = || {
        checkpoint()?;
        parent
            .revalidate_canonical_binding()
            .map_err(|error| error.to_string())
    };
    publication_checkpoint().map_err(VoiceprintOperationError::PublicationRefused)?;
    let expected_written_archive = VoiceprintArchive {
        embeddings: archive.embeddings.clone(),
        rows: archive.rows,
        metadata: archive.metadata.clone(),
        envelope: stamped_envelope(&archive.envelope, selected_encoder),
        unrecognized_members: Vec::new(),
    };
    let bytes = write_voiceprints_npz(
        &archive.embeddings,
        &archive.metadata,
        &archive.envelope,
        selected_encoder,
    )?;
    #[cfg(unix)]
    {
        let outcome = solstone_core_journal_io::atomic_replace_bound_checked(
            parent,
            path.file_name().expect("voiceprints have a name"),
            &bytes,
            0o600,
            &publication_checkpoint,
        )
        .map_err(|error| {
            VoiceprintOperationError::Write(AtomicWriteError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::new(error.source.kind(), error.to_string()),
            })
        })?;
        match outcome {
            solstone_core_journal_io::BoundAtomicOutcome::Published { .. } => {}
            solstone_core_journal_io::BoundAtomicOutcome::PublishedObservationUncertain {
                source,
                ..
            } => {
                return Err(VoiceprintOperationError::Write(AtomicWriteError::Io {
                    path: path.to_path_buf(),
                    source: std::io::Error::new(
                        source.kind(),
                        format!("published; observation uncertain: {source}"),
                    ),
                }));
            }
            solstone_core_journal_io::BoundAtomicOutcome::PublishedDurabilityUncertain {
                source,
                ..
            } => {
                return Err(VoiceprintOperationError::Write(AtomicWriteError::Io {
                    path: path.to_path_buf(),
                    source: std::io::Error::new(
                        source.kind(),
                        format!("published; durability uncertain: {source}"),
                    ),
                }));
            }
        }
    }
    #[cfg(not(unix))]
    atomic_replace_checked(
        path,
        &bytes,
        AtomicWriteOptions::default(),
        &publication_checkpoint,
    )?;
    let verified = load_voiceprints(path)?.ok_or_else(|| {
        VoiceprintOperationError::Npz(VoiceprintNpzError::Invalid(
            "voiceprint archive disappeared after write".to_owned(),
        ))
    })?;
    if verified != expected_written_archive {
        return Err(VoiceprintOperationError::Npz(VoiceprintNpzError::Invalid(
            "voiceprint archive changed after write".to_owned(),
        )));
    }
    Ok(())
}

fn ensure_mutation_allowed(
    archive: &VoiceprintArchive,
    running_encoder: &EncoderIdentity,
) -> Result<(), VoiceprintOperationError> {
    archive.ensure_editable()?;
    if let Some(stored) = &archive.envelope.encoder
        && stored != running_encoder
    {
        return Err(VoiceprintOperationError::EncoderIdentityMismatch {
            stored_encoder_id: stored.id.clone(),
            caller_encoder_id: running_encoder.id.clone(),
        });
    }
    Ok(())
}

fn parse_metadata_values(values: &[String]) -> Result<Vec<Value>, VoiceprintOperationError> {
    values
        .iter()
        .map(|value| {
            serde_json::from_str(value)
                .map_err(|error| VoiceprintOperationError::MetadataJson(error.to_string()))
        })
        .collect()
}

fn serialize_metadata(value: &Value) -> Result<String, VoiceprintOperationError> {
    serde_json::to_string(value)
        .map_err(|error| VoiceprintOperationError::MetadataJson(error.to_string()))
}

fn removal_key(removal: &VoiceprintRemoval) -> Result<VoiceprintKey, VoiceprintOperationError> {
    if !removal.key.is_object() {
        return Err(VoiceprintOperationError::InvalidRemovalKey);
    }
    voiceprint_key_from_metadata(&removal.key)
}

/// The folder layout of a row saved before layouts were written down: only a
/// direct recording is on the default stream.
pub fn guess_stream_layout(stream: &str) -> SegmentLayout {
    if stream == DEFAULT_STREAM {
        SegmentLayout::Direct
    } else {
        SegmentLayout::Named
    }
}

/// The folder layout a saved row names, or the guess for a row with no text there.
/// `None` for a layout this version doesn't know.
pub fn saved_stream_layout(layout: Option<&Value>, stream: &str) -> Option<SegmentLayout> {
    match layout.and_then(Value::as_str) {
        Some("direct") => Some(SegmentLayout::Direct),
        Some("named") => Some(SegmentLayout::Named),
        Some(_) => None,
        None => Some(guess_stream_layout(stream)),
    }
}

/// Construct a row's canonical provenance key without reading or writing an archive.
/// Missing or empty streams use `_default`; absent/null layout is inferred from
/// the stream. An explicit named `_default` remains distinct from direct layout.
/// Callers with stricter metadata requirements must validate their row first.
pub fn voiceprint_key_from_metadata(
    value: &Value,
) -> Result<VoiceprintKey, VoiceprintOperationError> {
    let object = value
        .as_object()
        .ok_or(VoiceprintOperationError::MetadataNotObject)?;
    let stream_val = match object.get("stream").and_then(Value::as_str) {
        Some(stream) if !stream.is_empty() => stream.to_owned(),
        _ => DEFAULT_STREAM.to_owned(),
    };
    let layout = object.get("stream_layout");
    let stream_layout = saved_stream_layout(layout, &stream_val)
        .filter(|_| layout.is_none_or(|layout| layout.is_string() || layout.is_null()))
        .ok_or(VoiceprintOperationError::UnsupportedKeyField {
            field: "stream_layout",
        })?;
    Ok(VoiceprintKey([
        canonical_key_field(object.get("day"), "day")?,
        canonical_key_field(object.get("segment_key"), "segment_key")?,
        canonical_key_field(object.get("source"), "source")?,
        canonical_key_field(object.get("sentence_id"), "sentence_id")?,
        CanonicalKeyField::Str(stream_val),
        CanonicalKeyField::Str(stream_layout.as_str().to_owned()),
    ]))
}

fn canonical_key_field(
    value: Option<&Value>,
    field: &'static str,
) -> Result<CanonicalKeyField, VoiceprintOperationError> {
    match value {
        None | Some(Value::Null) => Ok(CanonicalKeyField::Absent),
        Some(Value::Bool(value)) => Ok(CanonicalKeyField::Bool(*value)),
        Some(Value::String(value)) => Ok(CanonicalKeyField::Str(value.clone())),
        Some(Value::Number(value)) => canonical_number(value),
        Some(Value::Array(_)) | Some(Value::Object(_)) => {
            Err(VoiceprintOperationError::UnsupportedKeyField { field })
        }
    }
}

fn canonical_number(value: &Number) -> Result<CanonicalKeyField, VoiceprintOperationError> {
    if let Some(integer) = integer_value(value) {
        return Ok(CanonicalKeyField::Int(integer));
    }
    let float = value.as_f64().ok_or_else(|| {
        VoiceprintOperationError::MetadataJson(
            "voiceprint key number is not representable".to_owned(),
        )
    })?;
    if let Some(integer) = float_to_integer(float) {
        return Ok(CanonicalKeyField::Int(integer));
    }
    let bits = if float == 0.0 {
        0.0_f64.to_bits()
    } else {
        float.to_bits()
    };
    Ok(CanonicalKeyField::Float(bits))
}

fn mark_all_missing(report: &mut VoiceprintRemovalReport, count: usize) {
    report.skipped_reasons.missing = count;
    report.skipped_count = count;
}

/// Decode a saved archive, including one held in the trash.
pub fn read_voiceprints_npz(bytes: &[u8]) -> Result<VoiceprintArchive, VoiceprintNpzError> {
    let archive = ZipArchive::new(Cursor::new(bytes)).map_err(|error| {
        VoiceprintNpzError::Archive(format!("invalid voiceprint archive: {error}"))
    })?;
    let (mut archive, mut names) =
        prove_open_zip(archive).map_err(VoiceprintNpzError::NameProof)?;
    let original_names = names.clone();
    names.sort();
    if names
        .iter()
        .filter(|name| name.as_str() == EMBEDDINGS_MEMBER)
        .count()
        != 1
        || names
            .iter()
            .filter(|name| name.as_str() == METADATA_MEMBER)
            .count()
            != 1
    {
        return Err(VoiceprintNpzError::Invalid(
            "voiceprint archive must contain exactly one embeddings.npy and metadata.npy"
                .to_owned(),
        ));
    }
    let embeddings = read_member(&mut archive, &original_names, EMBEDDINGS_MEMBER)?;
    let metadata = read_member(&mut archive, &original_names, METADATA_MEMBER)?;
    let (embedding_rows, values) = parse_embeddings(&embeddings)?;
    let (metadata_rows, metadata) = parse_metadata(&metadata)?;
    if embedding_rows != metadata_rows {
        return Err(VoiceprintNpzError::Invalid(
            "voiceprint embedding and metadata row counts differ".to_owned(),
        ));
    }
    let envelope_count = original_names
        .iter()
        .filter(|name| name.as_str() == ENVELOPE_MEMBER)
        .count();
    let envelope = if envelope_count == 1 {
        read_member(&mut archive, &original_names, ENVELOPE_MEMBER)
            .ok()
            .map_or_else(VoiceprintEnvelope::default, |bytes| parse_envelope(&bytes))
    } else {
        VoiceprintEnvelope::default()
    };
    let unrecognized_members = names
        .into_iter()
        .filter(|name| {
            name != EMBEDDINGS_MEMBER && name != METADATA_MEMBER && name != ENVELOPE_MEMBER
        })
        .collect();
    Ok(VoiceprintArchive {
        embeddings: values,
        rows: embedding_rows,
        metadata,
        envelope,
        unrecognized_members,
    })
}

pub(crate) fn write_voiceprints_npz(
    embeddings: &[f32],
    metadata: &[String],
    prior_envelope: &VoiceprintEnvelope,
    selected_encoder: &EncoderIdentity,
) -> Result<Vec<u8>, VoiceprintNpzError> {
    let expected_embeddings = metadata.len().checked_mul(EMBEDDING_WIDTH).ok_or_else(|| {
        VoiceprintNpzError::Invalid("voiceprint row count is too large".to_owned())
    })?;
    if embeddings.len() != expected_embeddings {
        return Err(VoiceprintNpzError::Invalid(format!(
            "voiceprint embeddings length {} does not match {} rows",
            embeddings.len(),
            metadata.len()
        )));
    }
    validate_metadata(metadata)?;
    let embeddings = write_embeddings_npy(embeddings, metadata.len());
    let metadata = write_metadata_npy(metadata)?;
    let envelope = write_envelope_npy(&stamped_envelope(prior_envelope, selected_encoder))?;
    let cursor = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(cursor);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    writer
        .start_file(EMBEDDINGS_MEMBER, options)
        .map_err(zip_error)?;
    writer.write_all(&embeddings).map_err(io_error)?;
    writer
        .start_file(METADATA_MEMBER, options)
        .map_err(zip_error)?;
    writer.write_all(&metadata).map_err(io_error)?;
    writer
        .start_file(ENVELOPE_MEMBER, options)
        .map_err(zip_error)?;
    writer.write_all(&envelope).map_err(io_error)?;
    writer
        .finish()
        .map_err(zip_error)
        .map(|cursor| cursor.into_inner())
}

pub(super) fn prove_open_zip<R: Read + std::io::Seek>(
    mut archive: ZipArchive<R>,
) -> Result<(ZipArchive<R>, Vec<String>), Zip2NameFailure> {
    let mut coords = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|error| Zip2NameFailure::Unreadable {
                detail: error.to_string().into(),
            })?;
        coords.push((entry.header_start(), entry.central_header_start()));
    }
    let central_start = archive.central_directory_start();
    let mut reader = archive.into_inner();
    let names = prove_zip2_directory(&mut reader, central_start, &coords)?;
    let archive = ZipArchive::new(reader).map_err(|error| Zip2NameFailure::Unreadable {
        detail: error.to_string().into(),
    })?;
    Ok((archive, names))
}

pub(super) fn read_member(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    names: &[String],
    name: &str,
) -> Result<Vec<u8>, VoiceprintNpzError> {
    let index = names
        .iter()
        .position(|proved| proved == name)
        .ok_or_else(|| zip_error(zip::result::ZipError::FileNotFound))?;
    let mut member = archive.by_index(index).map_err(zip_error)?;
    let mut bytes = Vec::new();
    member.read_to_end(&mut bytes).map_err(io_error)?;
    Ok(bytes)
}

fn parse_embeddings(bytes: &[u8]) -> Result<(usize, Vec<f32>), VoiceprintNpzError> {
    let NpyBlob {
        descr,
        fortran_order,
        shape,
        payload,
    } = parse_npy(bytes).map_err(|error| VoiceprintNpzError::Invalid(error.to_string()))?;
    if shape.len() == 2 && shape[1] != EMBEDDING_WIDTH {
        return Err(VoiceprintNpzError::EmbeddingWidth { found: shape[1] });
    }
    if descr != "<f4" || fortran_order || shape.len() != 2 {
        return Err(VoiceprintNpzError::Invalid(
            "embeddings.npy must be a little-endian float32 C-order (N, 256) array".to_owned(),
        ));
    }
    let rows = shape[0];
    let values = payload
        .chunks_exact(4)
        .map(|bytes| f32::from_le_bytes(bytes.try_into().expect("exact chunk length")))
        .collect();
    Ok((rows, values))
}

fn parse_metadata(bytes: &[u8]) -> Result<(usize, Vec<String>), VoiceprintNpzError> {
    let values = parse_unicode_npy(bytes, METADATA_MEMBER)?;
    validate_metadata(&values)?;
    Ok((values.len(), values))
}

fn write_embeddings_npy(values: &[f32], rows: usize) -> Vec<u8> {
    let mut payload = Vec::with_capacity(values.len() * 4);
    for value in values {
        payload.extend_from_slice(&value.to_le_bytes());
    }
    write_npy("<f4", &format!("({rows}, {EMBEDDING_WIDTH})"), &payload)
}

fn write_metadata_npy(values: &[String]) -> Result<Vec<u8>, VoiceprintNpzError> {
    Ok(write_unicode_npy(values))
}

pub(super) fn write_unicode_npy(values: &[String]) -> Vec<u8> {
    let width = values
        .iter()
        .map(|value| value.chars().count())
        .max()
        .unwrap_or(0);
    let mut payload = Vec::new();
    for value in values {
        for character in value.chars() {
            payload.extend_from_slice(&(character as u32).to_le_bytes());
        }
        for _ in value.chars().count()..width {
            payload.extend_from_slice(&0_u32.to_le_bytes());
        }
    }
    write_npy(
        &format!("<U{width}"),
        &format!("({},)", values.len()),
        &payload,
    )
}

pub(super) fn parse_unicode_npy(
    bytes: &[u8],
    name: &str,
) -> Result<Vec<String>, VoiceprintNpzError> {
    let NpyBlob {
        descr,
        fortran_order,
        shape,
        payload,
    } = parse_npy(bytes).map_err(|error| VoiceprintNpzError::Invalid(error.to_string()))?;
    if fortran_order || shape.len() != 1 {
        return Err(VoiceprintNpzError::Invalid(format!(
            "{name} must be a C-order one-dimensional unicode array"
        )));
    }
    let width = descr
        .strip_prefix("<U")
        .ok_or_else(|| {
            VoiceprintNpzError::Invalid(format!(
                "{name} must use a little-endian unicode dtype, never pickle or object values"
            ))
        })?
        .parse::<usize>()
        .map_err(|_| VoiceprintNpzError::Invalid(format!("{name} has an invalid unicode dtype")))?;
    let rows = shape[0];
    if width == 0 {
        if rows == 0 && payload.is_empty() {
            return Ok(Vec::new());
        }
        return Err(VoiceprintNpzError::Invalid(format!(
            "{name} has an invalid zero-width unicode dtype"
        )));
    }
    let row_width = width
        .checked_mul(4)
        .ok_or_else(|| VoiceprintNpzError::Invalid(format!("{name} unicode dtype is too large")))?;
    payload
        .chunks_exact(row_width)
        .map(|row| {
            row.chunks_exact(4)
                .map(|bytes| u32::from_le_bytes(bytes.try_into().expect("exact chunk length")))
                .take_while(|codepoint| *codepoint != 0)
                .map(|codepoint| {
                    char::from_u32(codepoint).ok_or_else(|| {
                        VoiceprintNpzError::Invalid(format!(
                            "{name} contains an invalid unicode code point"
                        ))
                    })
                })
                .collect::<Result<String, _>>()
        })
        .collect()
}

fn stamped_envelope(
    prior_envelope: &VoiceprintEnvelope,
    selected_encoder: &EncoderIdentity,
) -> VoiceprintEnvelope {
    VoiceprintEnvelope {
        version: CURRENT_ENVELOPE_VERSION,
        encoder: Some(selected_encoder.clone()),
        extra: prior_envelope.extra.clone(),
    }
}

fn write_envelope_npy(envelope: &VoiceprintEnvelope) -> Result<Vec<u8>, VoiceprintNpzError> {
    let encoder = envelope.encoder.as_ref().ok_or_else(|| {
        VoiceprintNpzError::Invalid("voiceprint envelope writer requires an encoder".to_owned())
    })?;
    let mut value = envelope.extra.clone();
    value.insert(
        "format".to_owned(),
        Value::String(ENVELOPE_FORMAT.to_owned()),
    );
    value.insert("version".to_owned(), Value::from(envelope.version));
    value.insert("encoder".to_owned(), Value::String(encoder.id.clone()));
    value.insert(
        "encoder_sha256".to_owned(),
        Value::String(encoder.sha256.clone()),
    );
    value.insert("width".to_owned(), Value::from(encoder.width));
    let serialized = serde_json::to_string(&Value::Object(value)).map_err(|error| {
        VoiceprintNpzError::Invalid(format!("voiceprint envelope cannot be serialized: {error}"))
    })?;
    Ok(write_unicode_npy(&[serialized]))
}

fn parse_envelope(bytes: &[u8]) -> VoiceprintEnvelope {
    let Ok(values) = parse_unicode_npy(bytes, ENVELOPE_MEMBER) else {
        return VoiceprintEnvelope::default();
    };
    let [serialized] = values.as_slice() else {
        return VoiceprintEnvelope::default();
    };
    let Ok(Value::Object(mut value)) = serde_json::from_str(serialized) else {
        return VoiceprintEnvelope::default();
    };
    let Some(Value::String(format)) = value.remove("format") else {
        return VoiceprintEnvelope::default();
    };
    if format != ENVELOPE_FORMAT {
        return VoiceprintEnvelope::default();
    }
    let Some(version) = value
        .remove("version")
        .and_then(|value| value.as_u64())
        .and_then(|value| u32::try_from(value).ok())
    else {
        return VoiceprintEnvelope::default();
    };
    let Some(Value::String(id)) = value.remove("encoder") else {
        return VoiceprintEnvelope::default();
    };
    let Some(Value::String(sha256)) = value.remove("encoder_sha256") else {
        return VoiceprintEnvelope::default();
    };
    let Some(width) = value
        .remove("width")
        .and_then(|value| value.as_u64())
        .and_then(|value| usize::try_from(value).ok())
    else {
        return VoiceprintEnvelope::default();
    };
    if id.is_empty() || sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return VoiceprintEnvelope::default();
    }
    VoiceprintEnvelope {
        version,
        encoder: Some(EncoderIdentity { id, sha256, width }),
        extra: value,
    }
}

fn validate_metadata(values: &[String]) -> Result<(), VoiceprintNpzError> {
    for value in values {
        serde_json::from_str::<serde_json::Value>(value).map_err(|error| {
            VoiceprintNpzError::Invalid(format!("voiceprint metadata must be JSON: {error}"))
        })?;
    }
    Ok(())
}

fn zip_error(error: zip::result::ZipError) -> VoiceprintNpzError {
    VoiceprintNpzError::Archive(format!("voiceprint archive error: {error}"))
}

fn io_error(error: std::io::Error) -> VoiceprintNpzError {
    VoiceprintNpzError::Archive(format!("voiceprint archive I/O error: {error}"))
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)]
mod tests {
    #[test]
    fn a_saved_rows_layout_is_read_or_guessed_from_its_stream() {
        use super::{SegmentLayout, saved_stream_layout};
        use serde_json::json;

        for (stream, guess) in [
            ("_default", SegmentLayout::Direct),
            ("phone", SegmentLayout::Named),
            ("", SegmentLayout::Named),
        ] {
            assert_eq!(saved_stream_layout(None, stream), Some(guess));
            for (layout, expected) in [
                (json!(null), Some(guess)),
                (json!(2), Some(guess)),
                (json!("direct"), Some(SegmentLayout::Direct)),
                (json!("named"), Some(SegmentLayout::Named)),
                (json!("stacked"), None),
            ] {
                assert_eq!(saved_stream_layout(Some(&layout), stream), expected);
            }
        }
    }

    #[cfg(all(unix, feature = "full-tests"))]
    struct PublicationDirectory(std::path::PathBuf);

    #[cfg(all(unix, feature = "full-tests"))]
    impl PublicationDirectory {
        fn new() -> Self {
            let directory = Self(std::env::temp_dir().join(format!(
                    "solstone-voiceprints-publication-{}-{}",
                    std::process::id(),
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                )));
            std::fs::create_dir(&directory.0).unwrap();
            directory
        }
    }

    #[cfg(all(unix, feature = "full-tests"))]
    impl Drop for PublicationDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn public_voiceprint_writer_refuses_child_replacement_after_lock() {
        let temp = PublicationDirectory::new();
        let entity = temp.0.join("entities/voiceprint_fixture");
        let parked = temp.0.join("parked");
        std::fs::create_dir_all(&entity).unwrap();
        let identity = br#"{"id":"voiceprint_fixture","name":"Fixture"}"#;
        std::fs::write(entity.join("entity.json"), identity).unwrap();
        let item = |sentence_id, value| VoiceprintItem {
            embedding: vec![value; EMBEDDING_WIDTH],
            metadata: serde_json::json!({"day":"20261017","segment_key":"fixture","source":"mic_audio","sentence_id":sentence_id}),
        };
        let encoder = test_encoder();
        assert_eq!(
            save_voiceprints_batch(&temp.0, "voiceprint_fixture", &[item(1, 0.25)], &encoder)
                .unwrap(),
            1
        );
        let root = solstone_core_journal_io::JournalRoot::open(&temp.0).unwrap();
        let path = entity.join("voiceprints.npz");
        let before = std::fs::read(&path).unwrap();
        let replaced = std::cell::Cell::new(false);
        let checkpoint = || {
            if !replaced.get()
                && solstone_core_journal_io::locking::lock_is_held(&path)
                    .map_err(|error| error.to_string())?
            {
                replaced.set(true);
                std::fs::rename(&entity, &parked).unwrap();
                std::fs::create_dir(&entity).unwrap();
                std::fs::write(entity.join("entity.json"), identity).unwrap();
                std::fs::write(&path, &before).unwrap();
            }
            Ok(())
        };
        let result = save_voiceprints_batch_checked(
            &temp.0,
            "voiceprint_fixture",
            &[item(2, 0.5)],
            &encoder,
            &checkpoint,
        );
        assert!(replaced.get(), "actual public sidecar must be held");
        assert!(result.is_err());
        root.revalidate_canonical_binding().unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(
            std::fs::read(parked.join("voiceprints.npz")).unwrap(),
            before
        );
        assert_eq!(
            save_voiceprints_batch_checked(
                &temp.0,
                "voiceprint_fixture",
                &[item(2, 0.5)],
                &encoder,
                &|| Ok(())
            )
            .unwrap(),
            1
        );
        let saved = load_voiceprints(&path).unwrap().unwrap();
        assert_eq!(saved.rows, 2);
        assert_eq!(
            &saved.embeddings[EMBEDDING_WIDTH..],
            vec![0.5; EMBEDDING_WIDTH]
        );
    }
    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn native_stage_cancellation_and_parent_replacement_preserve_both_destinations() {
        for replace_parent in [false, true] {
            let temp = PublicationDirectory::new();
            let parent = temp.0.join("owner");
            let parked = temp.0.join("parked");
            std::fs::create_dir(&parent).unwrap();
            let path = parent.join("voiceprints.npz");
            let mut archive = empty_archive();
            archive.embeddings = vec![0.0; EMBEDDING_WIDTH];
            archive.rows = 1;
            archive.metadata = vec![r#"{"day":"20261018","source":"screen"}"#.to_owned()];
            let encoder = test_encoder();
            write_and_verify_voiceprints(&path, &archive, &encoder, &|| Ok(())).unwrap();
            archive.embeddings[0] = 1.0;
            let before = std::fs::read(&path).unwrap();
            let saw_stage = std::cell::Cell::new(false);
            let checkpoint = || {
                if !saw_stage.get()
                    && std::fs::read_dir(&parent).unwrap().any(|entry| {
                        solstone_core_journal_io::is_publication_candidate_name(
                            &entry.unwrap().file_name(),
                        )
                    })
                {
                    saw_stage.set(true);
                    if replace_parent {
                        std::fs::rename(&parent, &parked).unwrap();
                        std::fs::create_dir(&parent).unwrap();
                        std::fs::write(&path, &before).unwrap();
                    } else {
                        return Err("declared cancellation after staging".to_owned());
                    }
                }
                Ok(())
            };
            let result = write_and_verify_voiceprints(&path, &archive, &encoder, &checkpoint);
            assert!(
                saw_stage.get(),
                "the actual owner must reach a native stage"
            );
            assert!(result.is_err());
            assert_eq!(std::fs::read(&path).unwrap(), before);
            if replace_parent {
                assert_eq!(
                    std::fs::read(parked.join("voiceprints.npz")).unwrap(),
                    before
                );
            }
        }
    }

    use super::*;

    fn test_encoder() -> EncoderIdentity {
        EncoderIdentity {
            id: "test-encoder".to_owned(),
            sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
            width: EMBEDDING_WIDTH,
        }
    }

    #[test]
    fn round_trips_embeddings_and_unicode_json_metadata() {
        let embeddings = (0..EMBEDDING_WIDTH * 2)
            .map(|index| index as f32 / 10.0)
            .collect::<Vec<_>>();
        let metadata = vec![
            r#"{"day":"20260101","source":"screen"}"#.to_owned(),
            r#"{"day":"20260102","label":"José"}"#.to_owned(),
        ];

        let bytes = write_voiceprints_npz(
            &embeddings,
            &metadata,
            &VoiceprintEnvelope::default(),
            &test_encoder(),
        )
        .unwrap();
        let actual = read_voiceprints_npz(&bytes).unwrap();

        assert_eq!(
            actual
                .embeddings
                .iter()
                .map(|value| value.to_bits())
                .collect::<Vec<_>>(),
            embeddings
                .iter()
                .map(|value| value.to_bits())
                .collect::<Vec<_>>()
        );
        assert_eq!(actual.rows, 2);
        assert_eq!(actual.metadata, metadata);
    }

    #[test]
    fn metadata_npy_bytes_match_the_literal_legacy_fixture() {
        const FIXTURE_HEX: &str = "934e554d5059010076007b276465736372273a20273c5532272c2027666f727472616e5f6f72646572273a2046616c73652c20277368617065273a2028312c292c207d2020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020202020200a7b0000007d000000";
        let expected = (0..FIXTURE_HEX.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&FIXTURE_HEX[index..index + 2], 16).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(write_metadata_npy(&["{}".to_owned()]).unwrap(), expected);
    }

    #[test]
    fn rejects_object_metadata_dtype() {
        let bytes = write_npy("|O", "(1,)", &[0; 8]);
        assert!(matches!(
            parse_metadata(&bytes),
            Err(VoiceprintNpzError::Invalid(_))
        ));
    }

    #[test]
    fn voiceprint_embeddings_reject_exact_length_mismatches() {
        let mut payload = vec![0_u8; EMBEDDING_WIDTH * 4];
        payload.push(0);
        let overlong = write_npy("<f4", "(1, 256)", &payload);
        assert!(parse_embeddings(&overlong).is_err());

        let short = write_npy("<f4", "(1, 256)", &payload[..payload.len() - 2]);
        assert!(parse_embeddings(&short).is_err());
    }

    #[test]
    fn voiceprint_embeddings_reject_scalar_shape_at_the_domain_layer() {
        let scalar = write_npy("<f4", "()", &0_f32.to_le_bytes());
        assert!(matches!(
            parse_embeddings(&scalar),
            Err(VoiceprintNpzError::Invalid(message)) if message.contains("(N, 256)")
        ));
    }

    #[test]
    fn round_trips_empty_voiceprints() {
        let bytes =
            write_voiceprints_npz(&[], &[], &VoiceprintEnvelope::default(), &test_encoder())
                .unwrap();
        assert_eq!(
            read_voiceprints_npz(&bytes).unwrap(),
            VoiceprintArchive {
                embeddings: Vec::new(),
                rows: 0,
                metadata: Vec::new(),
                envelope: stamped_envelope(&VoiceprintEnvelope::default(), &test_encoder()),
                unrecognized_members: Vec::new(),
            }
        );
    }

    fn colliding_member(name: &str, data: &[u8]) -> Vec<u8> {
        const UTF8_FLAG: u16 = 1 << 11;
        let flagged = "é".as_bytes();
        stored_zip(&[
            (name.as_bytes(), UTF8_FLAG, &[], data),
            (&[0x82], 0, &[], b"a"),
            (flagged, UTF8_FLAG, &[], b"b"),
        ])
    }

    type ZipMember<'a> = (&'a [u8], u16, &'a [u8], &'a [u8]);

    fn stored_zip(members: &[ZipMember<'_>]) -> Vec<u8> {
        use solstone_core_journal_io::zip2_name::crc32_ieee;
        let mut local = Vec::new();
        let mut offsets = Vec::new();
        for (name, flags, _extra, data) in members {
            offsets.push(local.len() as u32);
            let crc = crc32_ieee(data);
            let size = data.len() as u32;
            local.extend_from_slice(b"PK\x03\x04");
            local.extend_from_slice(&20_u16.to_le_bytes());
            local.extend_from_slice(&flags.to_le_bytes());
            local.extend_from_slice(&[0; 6]);
            local.extend_from_slice(&crc.to_le_bytes());
            local.extend_from_slice(&size.to_le_bytes());
            local.extend_from_slice(&size.to_le_bytes());
            local.extend_from_slice(&(name.len() as u16).to_le_bytes());
            local.extend_from_slice(&0_u16.to_le_bytes());
            local.extend_from_slice(name);
            local.extend_from_slice(data);
        }
        let cd_start = local.len() as u32;
        let mut central = Vec::new();
        for (index, (name, flags, extra, data)) in members.iter().enumerate() {
            let crc = crc32_ieee(data);
            let size = data.len() as u32;
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&20_u16.to_le_bytes());
            central.extend_from_slice(&20_u16.to_le_bytes());
            central.extend_from_slice(&flags.to_le_bytes());
            central.extend_from_slice(&[0; 6]);
            central.extend_from_slice(&crc.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&size.to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&(extra.len() as u16).to_le_bytes());
            central.extend_from_slice(&0_u16.to_le_bytes());
            central.extend_from_slice(&0_u16.to_le_bytes());
            central.extend_from_slice(&0_u16.to_le_bytes());
            central.extend_from_slice(&0_u32.to_le_bytes());
            central.extend_from_slice(&offsets[index].to_le_bytes());
            central.extend_from_slice(name);
            central.extend_from_slice(extra);
        }
        let mut bytes = local;
        bytes.extend_from_slice(&central);
        let count = members.len() as u16;
        bytes.extend_from_slice(b"PK\x05\x06");
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(&(central.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&cd_start.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes
    }

    #[test]
    fn read_voiceprints_npz_refuses_colliding_member_names() {
        let good = write_voiceprints_npz(&[], &[], &VoiceprintEnvelope::default(), &test_encoder())
            .unwrap();
        read_voiceprints_npz(&good).expect("literal success");

        let colliding = colliding_member("embeddings.npy", b"not-npy");
        assert!(matches!(
            read_voiceprints_npz(&colliding),
            Err(VoiceprintNpzError::NameProof(_))
        ));
    }
}
