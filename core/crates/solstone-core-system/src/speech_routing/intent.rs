// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Portable per-raw-source spoken-language binding store and CAS pending retargeting.
//!
//! Records live under `config/speech-intent/<unit_id>.json` keyed by
//! [`crate::work_retry::Unit::Raw`] SHA-256 ID so they travel with the journal on backup/restore
//! and host moves, never get wiped by `health/` cleanup, and never pollute failure retry attempts.
//!
//! All mutations serialize through 16 bounded persistent shard locks
//! (`config/speech-intent/.shard-<0..f>`, sidecar `.shard-<n>.lock`, never unlinked) strictly
//! ordered innermost under `OutputClaims` -> `SegmentCommit` -> `shard_lock(unit_id)`.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_config::speech_language::{
    ActiveSpeechLane, CanonicalizeOutcome, ReleaseCatalog, SpeechLanguageOrigin,
    canonicalize_speech_language,
};
use solstone_core_journal_io::durability::{ArtifactId, artifact};
use solstone_core_journal_io::{FileLock, JsonWriteOptions, LockOptions, hold_lock, write_json};
use solstone_core_processing_record::{
    TerminalProofOutcome, evaluate_terminal_proof, is_failure_exhausted, jsonl_has_row_with_key,
    read_processing_record_header, vocab,
};
use solstone_core_time::{Precision, utc_z};
use thiserror::Error;

use crate::work_retry::Unit;

/// Current portable intent schema version.
pub const SPEECH_INTENT_VERSION: u32 = 1;

/// Journal-relative directory holding portable per-raw-source spoken-language intent records.
pub const SPEECH_INTENT_DIR: &str = "config/speech-intent";

/// Portable per-raw-source spoken-language intent persisted under `config/speech-intent/`.
///
/// Strictly portable: never carries host filesystem paths, signed URLs, access tokens, chosen
/// processing lane, or host readiness/error details.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeechIntentRecord {
    pub version: u32,
    pub unit: Unit,
    /// Exact segment-local physical audio filename (e.g. `"mic_audio.wav"`).
    pub raw_name: String,
    /// Lowercase 64-hex SHA-256 of the raw audio bytes bound at admission or correction.
    pub input_sha256: String,
    pub input_size: u64,
    /// Resolved canonical BCP-47 tag (non-empty, never `"follow"`).
    pub language: String,
    pub origin: SpeechLanguageOrigin,
    /// Monotonic per-source correction counter (`0` at initial binding).
    pub correction_revision: u64,
    /// Predecessor server-issued CAS token of the last accepted `OwnerCorrection`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied_from_revision: Option<String>,
    /// RFC 3339 UTC timestamp when bound or last updated.
    pub bound_at: String,
}

impl SpeechIntentRecord {
    /// Server-issued opaque compare-and-set revision bound to physical `unit_id`,
    /// `correction_revision`, and bound raw bytes.
    pub fn cas_revision(&self) -> Result<String, SpeechIntentError> {
        let unit_id = self
            .unit
            .id()
            .map_err(|detail| SpeechIntentError::InvalidIdentity { detail })?;
        Ok(format_cas_revision(
            &unit_id,
            self.correction_revision,
            &self.input_sha256,
        ))
    }

    pub fn unit_id(&self) -> Result<String, SpeechIntentError> {
        self.unit
            .id()
            .map_err(|detail| SpeechIntentError::InvalidIdentity { detail })
    }
}

/// Format the unit-bound opaque server-issued CAS revision token.
pub fn format_cas_revision(unit_id: &str, correction_revision: u64, input_sha256: &str) -> String {
    format!("v1:{unit_id}:{correction_revision}:{input_sha256}")
}

/// Canonical SHA-256 domain tag shared across routing (1B) and host pack storage (2A) for
/// opaque journal bindings.
pub const SPEECH_JOURNAL_BINDING_DOMAIN: &[u8] = b"solstone-speech-pack-journal-v1\0";

/// Derive the canonical opaque 64-hex binding key identifying one local journal directory on this
/// host without exposing its filesystem path or owner name.
///
/// Resolves symlinks first and normalizes through
/// `solstone_core_installation_identity::journal_token_from_path` (matching host pack storage
/// identically across Unix symlinks, trailing slashes, non-UTF-8 bytes, and Windows `\\?\`
/// extended paths) before hashing with [`SPEECH_JOURNAL_BINDING_DOMAIN`].
pub fn journal_binding_id_for(journal_root: &Path) -> String {
    let resolved = fs::canonicalize(journal_root).unwrap_or_else(|_| {
        if journal_root.is_absolute() {
            journal_root.to_path_buf()
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(journal_root))
                .unwrap_or_else(|_| journal_root.to_path_buf())
        }
    });
    let mut hasher = Sha256::new();
    hasher.update(SPEECH_JOURNAL_BINDING_DOMAIN);
    if let Ok(token) = solstone_core_installation_identity::journal_token_from_path(&resolved) {
        hasher.update(token.as_bytes());
    } else {
        hasher.update(resolved.as_os_str().as_encoded_bytes());
    }
    format!("{:x}", hasher.finalize())
}

/// Derive a non-leaking opaque claimant key from journal identity and raw-unit ID.
///
/// Never embeds raw filesystem paths or journal names.
pub fn claimant_id_for(journal_root: &Path, unit_id: &str) -> String {
    let binding = journal_binding_id_for(journal_root);
    let mut hasher = Sha256::new();
    hasher.update(b"solstone-speech-claimant-v1\0");
    hasher.update(binding.as_bytes());
    hasher.update(b"\0");
    hasher.update(unit_id.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// Errors returned by strict speech-intent persistence operations.
#[derive(Debug, Error)]
pub enum SpeechIntentError {
    #[error("invalid speech intent identity: {detail}")]
    InvalidIdentity { detail: String },
    #[error("corrupt speech intent record at {path}: {detail}")]
    Corrupt { path: PathBuf, detail: String },
    #[error("speech intent lock error: {0}")]
    Lock(#[from] solstone_core_journal_io::LockError),
    #[error("speech intent I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Errors returned by pending-source language retargeting.
#[derive(Debug, Error)]
pub enum RetargetError {
    #[error("requested spoken language is not supported or eligible on this route")]
    UnsupportedLanguage,
    #[error("audio source is already analyzed")]
    AlreadyAnalyzed,
    #[error("audio source has exhausted processing failure retries")]
    ExhaustedFailure,
    #[error("raw audio original is no longer available")]
    RawMediaNotAvailable,
    #[error("expected_revision did not match current source state")]
    RevisionMismatch,
    #[error("invalid source filename")]
    InvalidSource,
    #[error(transparent)]
    Intent(#[from] SpeechIntentError),
}

/// Result of an accepted pending-source language retarget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RetargetOutcome {
    Updated {
        record: SpeechIntentRecord,
        previous_language: Option<String>,
        unit_id: String,
    },
    IdempotentReplay {
        record: SpeechIntentRecord,
        unit_id: String,
    },
}

impl RetargetOutcome {
    pub fn record(&self) -> &SpeechIntentRecord {
        match self {
            Self::Updated { record, .. } | Self::IdempotentReplay { record, .. } => record,
        }
    }

    pub fn is_idempotent_replay(&self) -> bool {
        matches!(self, Self::IdempotentReplay { .. })
    }
}

/// Observed raw file bytes and metadata snapshot captured outside shard locks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawFileDigest {
    pub sha256: String,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// Whether `config/speech-intent` exists on disk.
///
/// Dark baseline European runs check this before taking shard locks so they create zero
/// `config/speech-intent/` directories or lock files.
pub fn intent_dir_exists(journal_root: &Path) -> bool {
    intent_dir(journal_root).is_dir()
}

/// Whether any recording in this journal has a language saved for it.
pub fn any_intent_saved(journal_root: &Path) -> bool {
    fs::read_dir(intent_dir(journal_root)).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
    })
}

/// Directory path for portable speech-intent files.
pub fn intent_dir(journal_root: &Path) -> PathBuf {
    journal_root.join("config").join("speech-intent")
}

/// Path to one portable speech-intent JSON file.
pub fn intent_path(journal_root: &Path, unit_id: &str) -> PathBuf {
    intent_dir(journal_root).join(format!("{unit_id}.json"))
}

/// Validate a single safe path component (no separators, traversal, or NUL).
pub fn is_safe_filename(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', '\0'])
        && name.len() <= 255
}

/// A Glow's voice notes write their words to a kind of file of their own.
fn output_extension(raw_name: &str) -> &'static str {
    if solstone_core_segment::glow::is_input(Path::new(raw_name)) {
        "gtext"
    } else {
        "jsonl"
    }
}

/// Whether transcribing `raw_name` writes `output`. The first of a run of voice notes writes the
/// run's file instead of its own.
fn writes_output(raw_name: &str, output: &str) -> bool {
    Path::new(raw_name).with_extension(output_extension(raw_name)) == Path::new(output)
        || solstone_core_segment::glow::runs::run_name(raw_name).as_deref() == Some(output)
}

/// Build the canonical [`Unit::Raw`] for a transcription raw audio file in a segment.
pub fn unit_for_segment_raw(
    day: &str,
    stream: &str,
    segment: &str,
    raw_name: &str,
    direct: bool,
) -> Result<Unit, SpeechIntentError> {
    if !is_safe_filename(raw_name) {
        return Err(SpeechIntentError::InvalidIdentity {
            detail: "raw_name must be a single safe filename".to_owned(),
        });
    }
    let output = Path::new(raw_name)
        .with_extension(output_extension(raw_name))
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| SpeechIntentError::InvalidIdentity {
            detail: "raw_name has no valid transcript stem".to_owned(),
        })?;
    let unit = Unit::Raw {
        day: day.to_owned(),
        stream: stream.to_owned(),
        segment: segment.to_owned(),
        handler: vocab::HANDLER_TRANSCRIBE.to_owned(),
        output,
        direct,
    };
    unit.validate()
        .map_err(|detail| SpeechIntentError::InvalidIdentity { detail })?;
    Ok(unit)
}

/// Resolve the physical segment directory for a [`Unit::Raw`].
pub fn segment_dir_for_unit(journal_root: &Path, unit: &Unit) -> Option<PathBuf> {
    match unit {
        Unit::Raw {
            day,
            stream,
            segment,
            direct,
            ..
        } => {
            if *direct {
                Some(journal_root.join("chronicle").join(day).join(segment))
            } else {
                Some(
                    journal_root
                        .join("chronicle")
                        .join(day)
                        .join(stream)
                        .join(segment),
                )
            }
        }
        _ => None,
    }
}

/// Acquire the persistent bounded shard lock for `unit_id`.
///
/// Uses 16 bounded shard lock files (`.shard-0.lock` .. `.shard-f.lock`) keyed on the first
/// lowercase hex nibble of `unit_id`, with `0o600` mode on Unix. Sidecars are never unlinked.
///
/// Lock order across the codebase: `OutputClaims` -> `SegmentCommit` -> `hold_intent_shard_lock`.
pub fn hold_intent_shard_lock(
    journal_root: &Path,
    unit_id: &str,
) -> Result<FileLock, SpeechIntentError> {
    let nibble = unit_id
        .bytes()
        .next()
        .filter(|b| b.is_ascii_hexdigit())
        .map(|b| (b as char).to_ascii_lowercase())
        .ok_or_else(|| SpeechIntentError::InvalidIdentity {
            detail: "unit_id must begin with a hex digit".to_owned(),
        })?;
    let dir = intent_dir(journal_root);
    ensure_private_dir(&dir)?;
    // `hold_lock` appends `.lock` to the target filename, producing `.shard-<n>.lock`.
    let target = dir.join(format!(".shard-{nibble}"));
    let options = LockOptions {
        mode: Some(0o600),
        ..LockOptions::default()
    };
    Ok(hold_lock(target, options)?)
}

fn ensure_private_dir(dir: &Path) -> Result<(), SpeechIntentError> {
    fs::create_dir_all(dir).map_err(|source| SpeechIntentError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

/// Validate semantic invariants of a deserialized [`SpeechIntentRecord`].
fn validate_intent_record(
    record: &SpeechIntentRecord,
    expected_unit_id: Option<&str>,
    path: &Path,
) -> Result<(), SpeechIntentError> {
    let corrupt = |detail: &str| SpeechIntentError::Corrupt {
        path: path.to_path_buf(),
        detail: detail.to_owned(),
    };
    if record.version != SPEECH_INTENT_VERSION {
        return Err(corrupt("unsupported speech intent schema version"));
    }
    match &record.unit {
        Unit::Raw { handler, .. } if handler == vocab::HANDLER_TRANSCRIBE => {}
        _ => return Err(corrupt("speech intent unit must be a transcribe Unit::Raw")),
    }
    record
        .unit
        .validate()
        .map_err(|detail| SpeechIntentError::Corrupt {
            path: path.to_path_buf(),
            detail,
        })?;
    let computed_id = record
        .unit
        .id()
        .map_err(|detail| SpeechIntentError::Corrupt {
            path: path.to_path_buf(),
            detail,
        })?;
    if let Some(expected) = expected_unit_id
        && expected != computed_id
    {
        return Err(corrupt(
            "speech intent filename stem does not match unit id",
        ));
    }
    if !is_safe_filename(&record.raw_name) {
        return Err(corrupt("speech intent raw_name is not a safe filename"));
    }
    if let Unit::Raw { output, .. } = &record.unit
        && !writes_output(&record.raw_name, output)
    {
        return Err(corrupt("speech intent raw_name does not match unit output"));
    }
    if record.input_sha256.len() != 64
        || !record
            .input_sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
    {
        return Err(corrupt(
            "speech intent input_sha256 must be 64 lowercase hex chars",
        ));
    }
    let lang = record.language.trim();
    if lang.is_empty() || lang.eq_ignore_ascii_case("follow") || lang != record.language {
        return Err(corrupt(
            "speech intent language must be a resolved non-follow tag",
        ));
    }
    if solstone_core_time::parse_rfc3339(&record.bound_at).is_err() {
        return Err(corrupt("speech intent bound_at must be valid RFC 3339"));
    }
    Ok(())
}

/// Strictly read one [`SpeechIntentRecord`], failing closed on symlinks, 0-byte / whitespace-only
/// files, malformed JSON, or semantic-validation failures.
pub fn read_intent_strict(
    journal_root: &Path,
    unit_id: &str,
) -> Result<Option<SpeechIntentRecord>, SpeechIntentError> {
    // Bind directly to the registered durability artifact entry for repository contract auditing.
    let _registered = artifact(ArtifactId::SpeechIntent);
    let path = intent_path(journal_root, unit_id);
    read_intent_file_strict(&path, Some(unit_id))
}

/// The speech intent a recording is bound to, or `None` when it has none that can be read.
pub fn bound_intent(journal_root: &Path, raw_path: &Path) -> Option<SpeechIntentRecord> {
    bound_intent_strict(journal_root, raw_path).ok()?
}

/// [`bound_intent`], telling a recording that isn't bound from one whose intent can't be read.
pub(super) fn bound_intent_strict(
    journal_root: &Path,
    raw_path: &Path,
) -> Result<Option<SpeechIntentRecord>, SpeechIntentError> {
    let unit = crate::work_retry::raw::unit_for_output(
        journal_root,
        &solstone_core_segment::glow::output(raw_path),
        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
    )
    .and_then(|unit| unit.id())
    .map_err(|detail| SpeechIntentError::InvalidIdentity { detail })?;
    read_intent_strict(journal_root, &unit)
}

fn read_intent_file_strict(
    path: &Path,
    expected_unit_id: Option<&str>,
) -> Result<Option<SpeechIntentRecord>, SpeechIntentError> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(SpeechIntentError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    if !meta.file_type().is_file() {
        return Err(SpeechIntentError::Corrupt {
            path: path.to_path_buf(),
            detail: "speech intent path is not a regular file".to_owned(),
        });
    }
    let bytes = fs::read(path).map_err(|source| SpeechIntentError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    if bytes.is_empty() || bytes.iter().all(|b| b.is_ascii_whitespace()) {
        return Err(SpeechIntentError::Corrupt {
            path: path.to_path_buf(),
            detail: "speech intent file is empty".to_owned(),
        });
    }
    let record: SpeechIntentRecord =
        serde_json::from_slice(&bytes).map_err(|error| SpeechIntentError::Corrupt {
            path: path.to_path_buf(),
            detail: error.to_string(),
        })?;
    validate_intent_record(&record, expected_unit_id, path)?;
    Ok(Some(record))
}

/// Atomically write a validated [`SpeechIntentRecord`] with `0o600` mode on Unix.
///
/// Caller must hold [`hold_intent_shard_lock`] for `record.unit_id()`.
pub fn write_intent_locked(
    journal_root: &Path,
    _lock: &FileLock,
    record: &SpeechIntentRecord,
) -> Result<PathBuf, SpeechIntentError> {
    let unit_id = record.unit_id()?;
    let path = intent_path(journal_root, &unit_id);
    validate_intent_record(record, Some(&unit_id), &path)?;
    ensure_private_dir(&intent_dir(journal_root))?;
    let options = JsonWriteOptions {
        mode: Some(0o600),
        indent: Some(2),
        sort_keys: true,
    };
    write_json(&path, record, options).map_err(|error| SpeechIntentError::Io {
        path: path.clone(),
        source: io::Error::other(error.to_string()),
    })?;
    Ok(path)
}

/// Remove a durable intent JSON file after publication or stale pruning.
///
/// Never removes shard `.lock` sidecars. Caller must hold [`hold_intent_shard_lock`].
pub fn remove_intent_locked(
    journal_root: &Path,
    _lock: &FileLock,
    unit_id: &str,
) -> Result<bool, SpeechIntentError> {
    let path = intent_path(journal_root, unit_id);
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(source) => Err(SpeechIntentError::Io { path, source }),
    }
}

/// List all valid [`SpeechIntentRecord`]s in the journal, isolating corrupt files per entry so one
/// damaged record never blocks reading or waking healthy recordings.
pub fn list_intents(journal_root: &Path) -> (Vec<SpeechIntentRecord>, Vec<String>) {
    let dir = intent_dir(journal_root);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return (Vec::new(), Vec::new()),
        Err(error) => return (Vec::new(), vec![format!("{}: {error}", dir.display())]),
    };
    let mut records = Vec::new();
    let mut errors = Vec::new();
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') || !name.ends_with(".json") {
            continue;
        }
        let stem = name.trim_end_matches(".json");
        match read_intent_file_strict(&path, Some(stem)) {
            Ok(Some(record)) => records.push(record),
            Ok(None) => {}
            Err(error) => errors.push(error.to_string()),
        }
    }
    (records, errors)
}

/// Stream-hash a regular non-symlink raw audio file outside any shard lock.
pub fn hash_raw_file(path: &Path) -> io::Result<RawFileDigest> {
    let before = fs::symlink_metadata(path)?;
    if !before.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "raw audio path is not a regular file",
        ));
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 65536];
    let mut total = 0_u64;
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
        total = total.saturating_add(read as u64);
    }
    let after = fs::symlink_metadata(path)?;
    if !after.file_type().is_file()
        || before.len() != after.len()
        || total != after.len()
        || before.modified().ok() != after.modified().ok()
    {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "raw audio file changed while hashing",
        ));
    }
    Ok(RawFileDigest {
        sha256: format!("{:x}", hasher.finalize()),
        size: total,
        modified: after.modified().ok(),
    })
}

/// Check whether a raw audio file in `segment_dir` already has an accepted terminal transcript
/// (`analyzed`, `empty`, or a legacy transcript without a modern processing header).
pub fn source_is_analyzed(segment_dir: &Path, raw_name: &str, raw_size: u64) -> bool {
    let output = solstone_core_segment::glow::output(segment_dir.join(raw_name));
    let record = read_processing_record_header(&output);
    if evaluate_terminal_proof(record.as_ref(), vocab::HANDLER_TRANSCRIBE, raw_size)
        == TerminalProofOutcome::Held
    {
        return true;
    }
    record.is_none() && jsonl_has_row_with_key(&output, vocab::AUDIO_TRANSCRIPT_ROW_KEY)
}

/// Check whether a raw audio file has an exhausted failed processing header matching `raw_size`.
pub fn source_is_exhausted_failed(segment_dir: &Path, raw_name: &str, raw_size: u64) -> bool {
    failed_record(segment_dir, raw_name, raw_size)
        .is_some_and(|record| is_failure_exhausted(&record))
}

/// Check whether the last run on a raw audio file of `raw_size` bytes failed.
pub(super) fn source_has_failed(segment_dir: &Path, raw_name: &str, raw_size: u64) -> bool {
    failed_record(segment_dir, raw_name, raw_size).is_some()
}

fn failed_record(segment_dir: &Path, raw_name: &str, raw_size: u64) -> Option<serde_json::Value> {
    let output = solstone_core_segment::glow::output(segment_dir.join(raw_name));
    read_processing_record_header(&output).filter(|record| {
        record.get("schema").and_then(|v| v.as_str()) == Some(vocab::SCHEMA)
            && record.get("handler").and_then(|v| v.as_str()) == Some(vocab::HANDLER_TRANSCRIBE)
            && record.get("input_size").and_then(|v| v.as_u64()) == Some(raw_size)
            && record.get("state").and_then(|v| v.as_str()) == Some(vocab::STATE_FAILED)
    })
}

/// Whether the segment directory carries a deletion tombstone.
pub fn segment_is_tombstoned(segment_dir: &Path) -> bool {
    segment_dir.join("tombstone.json").exists()
}

/// Parameters for pending-source language retargeting.
pub struct RetargetRequest<'a> {
    pub day: &'a str,
    pub stream: &'a str,
    pub segment: &'a str,
    pub raw_name: &'a str,
    pub direct: bool,
    pub requested_language: &'a str,
    pub expected_revision: &'a str,
    pub os: &'a str,
    pub arch: &'a str,
    pub active_lane: ActiveSpeechLane,
    pub hosted_admits_language: bool,
}

/// Atomically retarget a pending raw audio source's bound spoken language.
///
/// Never acquires `OutputClaims` (enabling live mid-flight retargeting while a decode holds
/// `OutputClaims`). Hashes raw audio bytes outside the shard lock and verifies freshness under
/// the shard lock.
pub fn retarget_pending_source(
    journal_root: &Path,
    catalog: &ReleaseCatalog,
    request: RetargetRequest<'_>,
) -> Result<RetargetOutcome, RetargetError> {
    if !is_safe_filename(request.raw_name) {
        return Err(RetargetError::InvalidSource);
    }
    // 1. Validate requested language eligibility before touching disk.
    let CanonicalizeOutcome::Known { canonical, .. } =
        canonicalize_speech_language(request.requested_language)
    else {
        return Err(RetargetError::UnsupportedLanguage);
    };
    let Some(availability) = catalog.evaluate(
        canonical,
        request.os,
        request.arch,
        request.active_lane,
        request.hosted_admits_language,
    ) else {
        return Err(RetargetError::UnsupportedLanguage);
    };
    // Allow retargeting to any selectable language on the active lane (or to baseline when
    // additional offers exist so an owner can move a waiting recording back to English).
    if !availability.is_selectable() {
        return Err(RetargetError::UnsupportedLanguage);
    }
    // On a strictly dark catalog with zero additional offers and no existing intent directory,
    // fail closed before creating any directory or shard lock.
    if !catalog.has_any_additional_offer() && !intent_dir_exists(journal_root) {
        return Err(RetargetError::UnsupportedLanguage);
    }
    let unit = unit_for_segment_raw(
        request.day,
        request.stream,
        request.segment,
        request.raw_name,
        request.direct,
    )?;
    let unit_id = unit
        .id()
        .map_err(|detail| SpeechIntentError::InvalidIdentity { detail })?;
    let segment_dir =
        segment_dir_for_unit(journal_root, &unit).ok_or(RetargetError::InvalidSource)?;
    if !segment_dir.is_dir() || segment_is_tombstoned(&segment_dir) {
        return Err(RetargetError::RawMediaNotAvailable);
    }
    let raw_path = segment_dir.join(request.raw_name);

    // 2. Hash raw bytes outside the shard lock to keep lock hold time sub-millisecond.
    let mut digest = hash_raw_file(&raw_path).map_err(|_| RetargetError::RawMediaNotAvailable)?;

    // 3. Acquire ONLY the bounded shard lock (never OutputClaims).
    let lock = hold_intent_shard_lock(journal_root, &unit_id)?;

    if segment_is_tombstoned(&segment_dir) {
        return Err(RetargetError::RawMediaNotAvailable);
    }
    let meta = fs::symlink_metadata(&raw_path).map_err(|_| RetargetError::RawMediaNotAvailable)?;
    if !meta.file_type().is_file() {
        return Err(RetargetError::RawMediaNotAvailable);
    }
    if meta.len() != digest.size || meta.modified().ok() != digest.modified {
        digest = hash_raw_file(&raw_path).map_err(|_| RetargetError::RawMediaNotAvailable)?;
    }
    if source_is_analyzed(&segment_dir, request.raw_name, digest.size) {
        return Err(RetargetError::AlreadyAnalyzed);
    }
    if source_is_exhausted_failed(&segment_dir, request.raw_name, digest.size) {
        return Err(RetargetError::ExhaustedFailure);
    }

    let existing = read_intent_strict(journal_root, &unit_id)?;
    if !catalog.has_any_additional_offer() && existing.is_none() {
        return Err(RetargetError::UnsupportedLanguage);
    }

    // 4. Exact idempotent duplicate replay check before stale-revision refusal.
    if let Some(record) = &existing
        && record.origin == SpeechLanguageOrigin::OwnerCorrection
        && record.input_sha256 == digest.sha256
        && record.input_size == digest.size
        && record.language == canonical
        && record.applied_from_revision.as_deref() == Some(request.expected_revision)
    {
        return Ok(RetargetOutcome::IdempotentReplay {
            record: record.clone(),
            unit_id,
        });
    }

    // 5. Compare-and-set verification against current state (bound to unit_id + rev + live bytes).
    let (current_rev, previous_language) = match &existing {
        Some(record)
            if record.input_sha256 == digest.sha256 && record.input_size == digest.size =>
        {
            (record.correction_revision, Some(record.language.clone()))
        }
        Some(_) => {
            // Raw bytes changed since the old intent was bound; any client holding an older
            // revision must reload fresh state.
            return Err(RetargetError::RevisionMismatch);
        }
        None => (0, None),
    };
    let current_cas = format_cas_revision(&unit_id, current_rev, &digest.sha256);
    if current_cas != request.expected_revision {
        return Err(RetargetError::RevisionMismatch);
    }

    let updated = SpeechIntentRecord {
        version: SPEECH_INTENT_VERSION,
        unit,
        raw_name: request.raw_name.to_owned(),
        input_sha256: digest.sha256,
        input_size: digest.size,
        language: canonical.to_owned(),
        origin: SpeechLanguageOrigin::OwnerCorrection,
        correction_revision: current_rev.saturating_add(1),
        applied_from_revision: Some(request.expected_revision.to_owned()),
        bound_at: utc_z(Timestamp::now(), Precision::Secs),
    };
    write_intent_locked(journal_root, &lock, &updated)?;
    Ok(RetargetOutcome::Updated {
        record: updated,
        previous_language,
        unit_id,
    })
}

/// Bind an initial portable speech-intent record at transcription admission when unbound, or
/// return the existing valid binding (discarding and rebinding if the raw bytes changed on disk).
#[allow(clippy::too_many_arguments)]
pub fn bind_intent_at_admission(
    journal_root: &Path,
    unit: &Unit,
    raw_name: &str,
    input_sha256: &str,
    input_size: u64,
    resolved_canonical_language: &str,
    origin: SpeechLanguageOrigin,
) -> Result<(SpeechIntentRecord, Option<SpeechIntentRecord>), SpeechIntentError> {
    let unit_id = unit
        .id()
        .map_err(|detail| SpeechIntentError::InvalidIdentity { detail })?;
    let lock = hold_intent_shard_lock(journal_root, &unit_id)?;
    let existing = read_intent_strict(journal_root, &unit_id)?;
    match existing {
        Some(record) if record.input_sha256 == input_sha256 && record.input_size == input_size => {
            Ok((record, None))
        }
        stale => {
            let fresh = SpeechIntentRecord {
                version: SPEECH_INTENT_VERSION,
                unit: unit.clone(),
                raw_name: raw_name.to_owned(),
                input_sha256: input_sha256.to_owned(),
                input_size,
                language: resolved_canonical_language.to_owned(),
                origin,
                correction_revision: 0,
                applied_from_revision: None,
                bound_at: utc_z(Timestamp::now(), Precision::Secs),
            };
            write_intent_locked(journal_root, &lock, &fresh)?;
            Ok((fresh, stale))
        }
    }
}
