// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Watched-folder ingest, per-folder received ledger, per-file validation, and
//! linked-device discovery endpoints (`/supported`, `/estimate`, `/facets`).
//!
//! Each watched folder uploads under the wire source `"folder"`, carrying one
//! `folder_<sha256>.jsonl` activity file per 5-minute window (`HHMMSS_300`) and
//! zero or more companion content parts referenced by `part` fields on lines in
//! that activity file.
//!
//! Internally, each folder binds its own stream source `folder_<12 hex>` (a
//! prefix of SHA-256 of `meta.folder.id`) so multiple folders active in the
//! same 5-minute window each keep their own segment without colliding.
//!
//! Per-folder state lives under `config/folders/<sha256(folder_id)[..32]>/`:
//! - `folder.json`: folder metadata, devices, renames, last sync time.
//! - `received/<hash[..2]>/<hash>.json`: erase-surviving record of every event
//!   and content item this folder has received, committed only after durable
//!   segment writes and read fail-closed (`503 retryable` when unreadable).
//! - `notes/<path_hash[..2]>/<path_hash>.json`: per-note latest text for
//!   first-sight + net-change diffing (same model as Obsidian).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use image::{ImageFormat, ImageReader};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_callosum::{
    DeviceIngestEvent, DurableEvent, FileDescriptor, append_durable_event,
};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_format::calendar::names_calendar_file;
use solstone_core_format::folder::{
    DOCUMENT_REVISION_COOLDOWN_SECONDS, DOCUMENT_TRANSCRIPT_FILE, FOLDER_ACTIVITY_FILE,
    FOLDER_SOURCE, FOLDER_TRANSCRIPT_FILE, FOLDER_WINDOW_SECONDS, FolderActivityLine,
    FolderEventKind, FolderMeta, MAX_NOTE_BYTES, StoredFolderActivity, StoredFolderEvent,
    event_offset_ms, extract_non_folder_screen_text, folder_stream_source, is_valid_folder_id,
    merge_folder_activity_with_screen_text, names_folder_file, validate_folder_file,
    validate_folder_meta,
};
use solstone_core_format::obsidian::{NOTE_TRANSCRIPT_FILE, names_obsidian_file};
use solstone_core_format::photo_collection::{
    DigestEvidence, DigestTrust, IdentityResolutionState, MetadataAck, OriginalDigest,
    OriginalDigestTrust, PhotoCollectionRef, PhotoSegmentCoordinate, RenditionIdentity,
    RenditionKind,
};
use solstone_core_format::screenshots::{SCREENSHOT_STEM, names_screenshot_file};
use solstone_core_format::stored_markdown::Message;
use solstone_core_import::folder_erasure::{ErasedVersions, details_key};
use solstone_core_import::triage::{self, Kind as TriageKind};
use solstone_core_import_sources::document::{
    InstalledLocalPdfOcr, LocalPdfOcrOptions, PdfPageOcr, PdfPayload, PdfWorker, WorkerFailure,
    extract_pdf_bytes_with_local_ocr,
};
use solstone_core_ingest_resolve::IngestNotice;
use solstone_core_journal_io::{
    AtomicWriteOptions, LockOptions, atomic_replace, create_directory_with_mode,
};
use solstone_core_photos_library::{
    FolderActivityLinkUpdate, collection_root, folder_pending_pixels_remaining,
    folder_photos_enabled, record_folder_event_links, record_has_live_or_pending_custody,
    resolve_folder_item_id,
};
use solstone_core_segment::output_attempt::SegmentMutation;
use solstone_core_segment::photo_receipt::{
    FolderEventLink, PhotoReceiptError, PhotoReceiptLookup, PhotoReceiptMatch, PhotoReceiptRecord,
    PhotoReceiptRequest, PhotoSourceRef, ReceiptAliasKey,
};
use solstone_core_segment::{
    Kind as StreamKind, SegmentDir, StreamHints, advance_bound_stream, lookup_stream,
    reclaim_for_arrival, retry_bound_stream,
};
use solstone_core_time::{Precision, zoned_rfc3339};

use solstone_core_import::folder_erasure::{
    NotePosition, NotePositions, note_positions_path, note_source,
};

use crate::model::{IncomingFile, ReasonCode};
use crate::note_changes::{NoteChanges, NoteState, Renamed, StoredRename, remember_renames};
use crate::router::{
    IngestCompletion, IngestState, activity_timestamp, outcome_error, refusal, today,
};
use crate::screenshots::MAX_SCREENSHOT_PIXELS;
use crate::stream_identity::bind_ingest_stream;
use crate::validation::{validate_access, validate_protocol};

const STATE_DIR: &str = "config/folders";
const PDF_WORKER_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_ESTIMATE_ITEMS: usize = 50_000;
const PRIVATE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };

/// Why a PDF content part could not be extracted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PdfReadError {
    /// The file itself is corrupt, encrypted, or unreadable.
    FileInvalid(String),
    /// The journal's PDF extractor runtime is unavailable; caller should retry.
    Unavailable(String),
}

/// Injectable PDF text-extraction boundary so unit tests can exercise PDF
/// extraction, corrupt/encrypted file refusals, and worker unavailability
/// without spawning an external binary.
pub(crate) trait FolderPdfReader: Send + Sync {
    fn extract(&self, journal_root: &Path, bytes: &[u8]) -> Result<PdfPayload, PdfReadError>;
}

/// Production PDF reader backed by the sibling `solstone-core-pdf` worker and
/// local `solstone-screen-ocr-helper` for scanned or image-only pages.
pub(crate) struct SystemFolderPdfReader;

impl FolderPdfReader for SystemFolderPdfReader {
    fn extract(&self, journal_root: &Path, bytes: &[u8]) -> Result<PdfPayload, PdfReadError> {
        let worker =
            solstone_core_import_sources::document::installed_pdf_worker(PDF_WORKER_TIMEOUT)
                .map_err(PdfReadError::Unavailable)?;
        let mut ocr = InstalledLocalPdfOcr::for_journal(journal_root);
        extract_folder_pdf_with(journal_root, bytes, worker.as_ref(), &mut ocr)
    }
}

pub(crate) fn extract_folder_pdf_with(
    journal_root: &Path,
    bytes: &[u8],
    worker: &dyn PdfWorker,
    ocr: &mut dyn PdfPageOcr,
) -> Result<PdfPayload, PdfReadError> {
    let tmp_dir = journal_root.join(STATE_DIR).join(".tmp");
    create_directory_with_mode(&tmp_dir, 0o700)
        .map_err(|e| PdfReadError::Unavailable(format!("cannot create pdf staging dir: {e}")))?;
    let outcome = extract_pdf_bytes_with_local_ocr(
        &tmp_dir,
        bytes,
        worker,
        ocr,
        LocalPdfOcrOptions::default(),
    )
    .map_err(map_worker_failure)?;
    if outcome.ocr_not_installed {
        log::warn!(
            "local PDF OCR runtime is not installed; scanned PDF pages will keep placeholder text"
        );
    }
    let has_any_text = outcome
        .payload
        .pages
        .iter()
        .any(|p| p.text.as_deref().is_some_and(|t| !t.trim().is_empty()));
    if outcome.ocr_pages_failed > 0 && !has_any_text {
        return Err(PdfReadError::Unavailable(
            "local PDF OCR failed on scanned pages; try again".to_owned(),
        ));
    }
    Ok(outcome.payload)
}

fn map_worker_failure(failure: WorkerFailure) -> PdfReadError {
    match failure {
        WorkerFailure::Process { error, detail, .. } => {
            let msg = match detail {
                Some(d) if !d.is_empty() => format!("{error}: {d}"),
                _ => error,
            };
            PdfReadError::FileInvalid(format!("PDF could not be read ({msg})"))
        }
        WorkerFailure::TimedOut { .. } => {
            PdfReadError::FileInvalid("PDF extraction timed out".to_owned())
        }
        WorkerFailure::ProtocolViolation { detail } => {
            PdfReadError::Unavailable(format!("PDF worker protocol error: {detail}"))
        }
        WorkerFailure::Cancelled => {
            PdfReadError::Unavailable("PDF extraction cancelled".to_owned())
        }
    }
}

/// Checked envelope-level folder upload ready for per-file checking and landing.
#[derive(Debug)]
pub(crate) struct CheckedFolderUpload {
    pub(crate) meta: FolderMeta,
    pub(crate) activity_file_name: String,
    pub(crate) lines: Vec<FolderActivityLine>,
    pub(crate) parts: BTreeMap<String, Vec<u8>>,
}

/// Per-file refusal surfaced alongside landed items when a single file in a
/// window is broken or invalid.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct RefusedFile {
    pub(crate) path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) part: Option<String>,
    pub(crate) reason_code: String,
    pub(crate) detail: String,
}

/// Persisted folder metadata at `config/folders/<hash32>/folder.json`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct FolderState {
    pub v: u32,
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub devices: BTreeMap<String, String>,
    /// Devices that factually synced this folder before the shared folder-photo
    /// path was active (while `folder_photos.enabled` was off or by delivering
    /// legacy inline photo payloads). Strictly per-device evidence.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub pre_photo_path_devices: BTreeSet<String>,
    #[serde(default)]
    renames: Vec<StoredRename>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<String>,
    #[serde(default)]
    pub event_count: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct ReceivedRecord {
    day: String,
    segment: String,
    received_at: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn folder_dir(journal: &Path, folder_id: &str) -> PathBuf {
    journal
        .join(STATE_DIR)
        .join(&sha256_hex(folder_id.as_bytes())[..32])
}

fn received_dir(journal: &Path, folder_id: &str) -> PathBuf {
    folder_dir(journal, folder_id).join("received")
}

fn received_path(journal: &Path, folder_id: &str, key_hash: &str) -> PathBuf {
    received_dir(journal, folder_id)
        .join(&key_hash[..2])
        .join(format!("{key_hash}.json"))
}

fn note_file(journal: &Path, folder_id: &str, path: &str) -> PathBuf {
    journal.join(solstone_core_import::folder_erasure::note_relative_path(
        folder_id, path,
    ))
}

/// Apply folder events against both the last text and the last known
/// change of name or kind. A vault always supplies its own text.
struct FolderNotes<R> {
    changes: NoteChanges<R>,
    positions: NotePositions,
    positions_changed: bool,
}

impl<R> FolderNotes<R>
where
    R: Fn(&str, &str) -> io::Result<Option<NoteState>>,
{
    fn current(&mut self, folder: &str, path: &str, at: i64) -> io::Result<bool> {
        if self
            .positions
            .get(&sha256_hex(path.as_bytes()))
            .is_some_and(|p| p.at_ms > at)
        {
            return Ok(false);
        }
        Ok(self
            .changes
            .held(&(folder.into(), path.into()))?
            .is_none_or(|n| n.changed_at_ms <= at))
    }

    fn set_position(&mut self, key: String, position: NotePosition) {
        if self.positions.get(&key) != Some(&position) {
            self.positions.insert(key, position);
            self.positions_changed = true;
        }
    }

    fn retire(&mut self, path: &str, at_ms: i64) {
        self.set_position(
            sha256_hex(path.as_bytes()),
            NotePosition {
                at_ms,
                source: None,
            },
        );
    }

    fn source(&self, path: &str, changed: i64) -> String {
        self.positions
            .get(&sha256_hex(path.as_bytes()))
            .and_then(|p| p.source.clone())
            .unwrap_or_else(|| note_source(path, changed))
    }

    fn activity(&mut self, folder: &str, line: &FolderActivityLine) -> io::Result<()> {
        let path = &line.path;
        let at = line.at_ms();
        if line.event == FolderEventKind::Removed {
            if self.current(folder, path, at)? {
                self.changes.removed(folder, path, at)?;
                self.retire(path, at);
            }
        } else if let Some(old) = &line.previous_path {
            if old == path {
                return Ok(());
            }
            let source_current = self.current(folder, old, at)?;
            let held = if source_current {
                self.changes.held(&(folder.into(), old.clone()))?
            } else {
                None
            };
            if self.current(folder, path, at)? {
                if let Some(mut note) = held {
                    let source = self.source(old, note.changed_at_ms);
                    note.path.clone_from(path);
                    note.changed_at_ms = at;
                    self.changes.detach(folder, path);
                    self.changes.move_open(folder, old, path);
                    self.changes
                        .notes
                        .insert((folder.into(), path.clone()), Some(note));
                    self.set_position(
                        sha256_hex(path.as_bytes()),
                        NotePosition {
                            at_ms: at,
                            source: Some(source),
                        },
                    );
                } else if !self
                    .positions
                    .get(&sha256_hex(path.as_bytes()))
                    .is_some_and(|p| p.at_ms == at)
                {
                    self.changes.detach(folder, path);
                    self.retire(path, at);
                }
            }
            if source_current {
                self.changes.detach(folder, old);
                self.retire(old, at);
            }
        }
        Ok(())
    }

    fn write(&mut self, folder: &str, from: Option<&str>, note: NoteState) -> io::Result<bool> {
        let at = note.changed_at_ms;
        let path = note.path.clone();
        let current = self.current(folder, &path, at)?;
        if let Some(old) = from
            && self.current(folder, old, at)?
        {
            self.retire(old, at);
            if !current {
                self.changes.detach(folder, old);
                return Ok(false);
            }
            match self.changes.renamed(folder, old, note)? {
                Renamed::Applied(changed) => {
                    self.positions_changed |= self
                        .positions
                        .remove(&sha256_hex(path.as_bytes()))
                        .is_some();
                    return Ok(changed);
                }
                Renamed::NotHeld(note) => return self.write(folder, None, note),
            }
        }
        if !current {
            return Ok(false);
        }
        let key = (folder.to_owned(), path.clone());
        let held = self.changes.held(&key)?;
        let changed = self.changes.written(folder, note.clone())?;
        let hash = sha256_hex(path.as_bytes());
        if changed {
            self.positions_changed |= self.positions.remove(&hash).is_some();
        } else if let Some(before) = held
            && before.changed_at_ms < at
        {
            // A later identical observation still outranks an intervening deletion.
            let source = self.source(&path, before.changed_at_ms);
            self.set_position(
                hash,
                NotePosition {
                    at_ms: at,
                    source: Some(source),
                },
            );
            self.changes.notes.insert(key, Some(note));
        }
        Ok(changed)
    }

    fn document(&mut self, folder: &str, line: &FolderActivityLine) -> io::Result<bool> {
        let at = line.at_ms();
        let mut changed = false;
        if let Some(old) = &line.previous_path
            && self.current(folder, old, at)?
        {
            self.changes.detach(folder, old);
            self.retire(old, at);
            changed = true;
        }
        if self.current(folder, &line.path, at)? {
            changed |= self
                .changes
                .held(&(folder.to_owned(), line.path.clone()))?
                .is_some();
            self.changes.forget(folder, &line.path);
            self.retire(&line.path, at);
        }
        Ok(changed)
    }

    fn save(&self, journal: &Path, folder: &str) -> io::Result<()> {
        if self.changes.notes.is_empty() && !self.positions_changed {
            return Ok(());
        }
        // A failed move can be retried with the original bytes until the
        // destination and the way to find it from Trash are both durable.
        let moved = |path: &str| {
            self.positions
                .get(&sha256_hex(path.as_bytes()))
                .is_some_and(|p| p.source.is_some())
        };
        for ((_, path), state) in &self.changes.notes {
            if let Some(note) = state
                && moved(path)
            {
                write_json_private(&note_file(journal, folder, path), note)?;
            }
        }
        if self.positions_changed {
            write_json_private(&journal.join(note_positions_path(folder)), &self.positions)?;
        }
        for ((_, path), state) in &self.changes.notes {
            if let Some(note) = state {
                if !moved(path) {
                    write_json_private(&note_file(journal, folder, path), note)?;
                }
            } else if let Err(error) = std::fs::remove_file(note_file(journal, folder, path))
                && error.kind() != io::ErrorKind::NotFound
            {
                return Err(error);
            }
        }
        Ok(())
    }
}

fn read_json_optional<T: for<'de> Deserialize<'de>>(path: &Path) -> io::Result<Option<T>> {
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn write_json_private<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        create_private_ancestors(parent)?;
    }
    let mut bytes = serde_json::to_vec(value).map_err(io::Error::other)?;
    bytes.push(b'\n');
    atomic_replace(path, &bytes, PRIVATE).map_err(io::Error::other)?;
    Ok(())
}

fn create_private_ancestors(dir: &Path) -> io::Result<()> {
    let mut missing = Vec::new();
    let mut cursor = Some(dir);
    while let Some(current) = cursor {
        if current.exists() {
            break;
        }
        missing.push(current.to_path_buf());
        cursor = current.parent();
    }
    for path in missing.into_iter().rev() {
        create_directory_with_mode(&path, 0o700).map_err(io::Error::other)?;
    }
    Ok(())
}

/// Fail-closed received lookup: anything other than a clean miss or valid
/// record returns an error so an unreadable ledger never re-admits erased data.
fn lookup_received(
    journal: &Path,
    folder_id: &str,
    key_hash: &str,
) -> io::Result<Option<ReceivedRecord>> {
    match std::fs::read(received_path(journal, folder_id, key_hash)) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            match std::fs::symlink_metadata(received_dir(journal, folder_id)) {
                Ok(metadata) if metadata.is_dir() => Ok(None),
                Ok(_) => Err(io::Error::other(
                    "folder received record is not a directory",
                )),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error),
            }
        }
        Err(error) => Err(error),
    }
}

fn record_received(
    journal: &Path,
    folder_id: &str,
    key_hash: &str,
    record: &ReceivedRecord,
) -> io::Result<()> {
    write_json_private(&received_path(journal, folder_id, key_hash), record)
}

fn event_dedup_key(line: &FolderActivityLine) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"event\0");
    hasher.update(line.event.as_str().as_bytes());
    hasher.update(b"\0");
    hasher.update(line.path.as_bytes());
    hasher.update(b"\0");
    if let Some(prev) = &line.previous_path {
        hasher.update(prev.as_bytes());
    }
    hasher.update(b"\0");
    hasher.update(line.at_ms().to_string().as_bytes());
    hasher.update(b"\0");
    if let Some(hash) = &line.content_hash {
        hasher.update(hash.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

fn once_content_key(kind_word: &str, content_hash: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"once\0");
    hasher.update(kind_word.as_bytes());
    hasher.update(b"\0");
    hasher.update(content_hash.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn revision_content_key(kind_word: &str, path: &str, content_hash: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"rev\0");
    hasher.update(kind_word.as_bytes());
    hasher.update(b"\0");
    hasher.update(path.as_bytes());
    hasher.update(b"\0");
    hasher.update(content_hash.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn invalid_envelope(detail: impl Into<String>) -> (ReasonCode, String) {
    (ReasonCode::FolderInvalid, detail.into())
}

fn is_reserved_companion_name(name: &str) -> bool {
    names_folder_file(name)
        || names_obsidian_file(name)
        || names_calendar_file(name)
        || names_screenshot_file(name)
        || (name.starts_with("browser_") && name.ends_with(".jsonl"))
        || matches!(
            name,
            NOTE_TRANSCRIPT_FILE | DOCUMENT_TRANSCRIPT_FILE | FOLDER_TRANSCRIPT_FILE
        )
}

/// Validate envelope-level structure for a `"folder"` upload.
///
/// Per-file content checks (hash match, image decoding, PDF extraction, UTF-8
/// decoding) run later in `write_folder` so one broken file is refused by name
/// without blocking the rest of the window.
pub(crate) fn validate_folder_upload(
    source: &str,
    day: &str,
    segment: &str,
    meta: &Map<String, Value>,
    files: &[IncomingFile],
) -> Result<Option<CheckedFolderUpload>, (ReasonCode, String)> {
    if source != FOLDER_SOURCE {
        if files.iter().any(|file| names_folder_file(&file.submitted)) {
            return Err(invalid_envelope(
                "folder activity files are accepted only from the folder source",
            ));
        }
        return Ok(None);
    }
    let folder_meta =
        validate_folder_meta(meta).map_err(|error| invalid_envelope(error.to_string()))?;
    let activity_files: Vec<&IncomingFile> = files
        .iter()
        .filter(|file| names_folder_file(&file.submitted))
        .collect();
    let [activity] = activity_files.as_slice() else {
        return Err(invalid_envelope(
            "the folder source requires exactly one folder_<sha256>.jsonl activity file per upload",
        ));
    };
    let mut lines = validate_folder_file(&activity.submitted, &activity.bytes, day, segment)
        .map_err(|error| invalid_envelope(error.to_string()))?;

    let mut parts = BTreeMap::new();
    for file in files {
        if file.submitted == activity.submitted {
            continue;
        }
        if is_reserved_companion_name(&file.submitted) {
            return Err(invalid_envelope(format!(
                "companion file part '{}' uses a reserved name",
                file.submitted
            )));
        }
        parts.insert(file.submitted.clone(), file.bytes.clone());
    }

    let mut referenced = BTreeSet::new();
    for (idx, line) in lines.iter_mut().enumerate() {
        if let Some(part) = &line.part {
            if !parts.contains_key(part) {
                return Err(invalid_envelope(format!(
                    "line {}: part '{}' is missing from multipart files",
                    idx + 1,
                    part
                )));
            }
            referenced.insert(part.clone());
        } else {
            // Only a hash verified against a companion identifies content.
            line.content_hash = None;
        }
    }
    for part in parts.keys() {
        if !referenced.contains(part) {
            return Err(invalid_envelope(format!(
                "file part '{}' is not referenced by any activity line",
                part
            )));
        }
    }

    Ok(Some(CheckedFolderUpload {
        meta: folder_meta,
        activity_file_name: activity.submitted.clone(),
        lines,
        parts,
    }))
}

/// Resolved live facet inventory for validating owner-chosen folder facets and
/// serving `GET /app/devices/ingest/folder/facets`.
#[derive(Clone, Debug, Serialize)]
struct FacetItem {
    name: String,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(skip_serializing)]
    muted: bool,
}

fn read_journal_facets(journal: &Path) -> io::Result<Vec<FacetItem>> {
    let names = solstone_core_facets::list_facet_directories(journal)
        .map_err(|error| io::Error::other(error.to_string()))?;
    let mut rows = Vec::new();
    for name in names {
        let Ok(Some(declaration)) = solstone_core_facets::observe_facet_declaration(journal, &name)
        else {
            continue;
        };
        let Some(obj) = declaration.value().as_object() else {
            continue;
        };
        if obj.contains_key("id")
            && !obj
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(solstone_core_facets::is_well_formed_facet_id)
        {
            continue;
        }
        let title = obj
            .get("title")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| name.clone());
        let color = obj.get("color").and_then(Value::as_str).map(str::to_owned);
        let muted = obj.get("muted").and_then(Value::as_bool).unwrap_or(false);
        rows.push(FacetItem {
            name,
            title,
            color,
            muted,
        });
    }
    rows.sort_by_key(|row| row.title.to_ascii_lowercase());
    Ok(rows)
}

fn resolve_declared_facet(journal: &Path, requested: Option<&str>) -> io::Result<Option<String>> {
    let Some(slug) = requested else {
        return Ok(None);
    };
    Ok(read_journal_facets(journal)?
        .iter()
        .any(|f| f.name == slug)
        .then(|| slug.to_owned()))
}

struct PendingDocument {
    markdown: String,
}

struct PendingTranscript {
    rows: Vec<Value>,
}

struct PendingImage {
    is_screenshot: bool,
    ext: &'static str,
    hash: String,
    bytes: Vec<u8>,
}

struct PendingInlinePhotoReceipt {
    item_id: String,
    relative_path: String,
    sha256: String,
    bytes: u64,
}

struct PendingLivePhotoAliasLink {
    new_alias: ReceiptAliasKey,
    relative_path: String,
    coord: PhotoSegmentCoordinate,
    record: PhotoReceiptRecord,
}

/// Process and durably land one watched-folder 5-minute window upload.
///
/// The caller holds `hold_source_mutation(&state.journal_root, "folder")`, so
/// uploads for a folder apply strictly serially against its received ledger and
/// note state.
pub(crate) fn write_folder(
    state: &IngestState,
    cid: &str,
    day: String,
    segment: String,
    meta: Map<String, Value>,
    upload: CheckedFolderUpload,
) -> IngestCompletion {
    let retryable = |code: ReasonCode, detail: &str| {
        IngestCompletion::rejected(
            code,
            outcome_error("retryable", code, StatusCode::SERVICE_UNAVAILABLE, detail),
        )
    };
    let failed = |code: ReasonCode, detail: &str| {
        IngestCompletion::rejected(
            code,
            outcome_error("failed", code, StatusCode::INTERNAL_SERVER_ERROR, detail),
        )
    };

    if day > today(&state.journal_root, (state.now_ms)()) {
        return IngestCompletion::rejected(
            ReasonCode::FolderAhead,
            refusal(
                ReasonCode::FolderAhead,
                StatusCode::CONFLICT,
                "this window is later than the journal's today; send it again later",
            ),
        );
    }

    let folder_id = &upload.meta.id;
    let folder_state_path = folder_dir(&state.journal_root, folder_id).join("folder.json");
    let mut folder_state = match read_json_optional::<FolderState>(&folder_state_path) {
        Ok(Some(existing)) => existing,
        Ok(None) => FolderState {
            v: 1,
            id: folder_id.clone(),
            name: upload.meta.name.clone(),
            facet: upload.meta.facet.clone(),
            kinds: upload.meta.kinds.clone(),
            ..FolderState::default()
        },
        Err(error) => {
            log::warn!("folder state unreadable for {folder_id}: {error}");
            return retryable(
                ReasonCode::JournalReadFailed,
                "cannot read watched folder state; try again",
            );
        }
    };

    let resolved_facet =
        match resolve_declared_facet(&state.journal_root, upload.meta.facet.as_deref()) {
            Ok(facet) => facet,
            Err(_) => {
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read the chosen folder facet",
                );
            }
        };

    let mut lines = upload.lines;
    lines.sort_by_key(FolderActivityLine::at_ms);

    // Stable across retries even if some individual received records were saved.
    let mut upload_digest = Sha256::new();
    for line in &lines {
        upload_digest.update(event_dedup_key(line).as_bytes());
        upload_digest.update([0]);
    }
    let upload_key = format!("{:x}", upload_digest.finalize());

    let positions =
        match read_json_optional(&state.journal_root.join(note_positions_path(folder_id))) {
            Ok(found) => found.unwrap_or_default(),
            Err(error) => {
                log::warn!("folder note positions unreadable: {error}");
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read folder note state; try again",
                );
            }
        };
    let mut notes = FolderNotes {
        positions,
        positions_changed: false,
        changes: NoteChanges::new(|folder: &str, path: &str| {
            read_json_optional::<NoteState>(&note_file(&state.journal_root, folder, path))
        }),
    };

    let mut pending_docs: Vec<PendingDocument> = Vec::new();
    let mut pending_transcripts: Vec<PendingTranscript> = Vec::new();
    let mut pending_images: Vec<PendingImage> = Vec::new();
    let mut pending_inline_photo_receipts: Vec<PendingInlinePhotoReceipt> = Vec::new();
    let mut pending_live_photo_links: Vec<PendingLivePhotoAliasLink> = Vec::new();
    let mut new_activity_events: Vec<StoredFolderEvent> = Vec::new();
    let mut pending_received: BTreeSet<String> = BTreeSet::new();
    let mut refused_files: Vec<RefusedFile> = Vec::new();
    let erased = match ErasedVersions::open(&state.journal_root) {
        Ok(versions) => versions,
        Err(error) => {
            log::warn!("folder erasure ledger unavailable: {error}");
            return retryable(
                ReasonCode::JournalReadFailed,
                "cannot read erased folder versions",
            );
        }
    };
    for line in &lines {
        let ev_key = event_dedup_key(line);
        let details = details_key(
            &line.path,
            line.size,
            line.modified_at
                .as_ref()
                .map_or_else(|| line.at_ms(), |t| t.timestamp().as_millisecond()),
        );
        // When the erased version had no bytes to hash, its metadata is all
        // the journal has. The owner's deletion still holds if bytes arrive later.
        let suppressed =
            erased
                .contains(&details)
                .and_then(|held| match (held, &line.content_hash) {
                    (true, _) => Ok(true),
                    (false, Some(hash)) => erased.contains(hash),
                    (false, None) => erased.contains(&format!("without-bytes:{details}")),
                });
        match suppressed {
            Ok(true) => continue,
            Ok(false) => {}
            Err(error) => {
                log::warn!("folder erasure ledger unreadable: {error}");
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read erased folder versions",
                );
            }
        }
        if pending_received.contains(&ev_key) {
            continue;
        }
        match lookup_received(&state.journal_root, folder_id, &ev_key) {
            Ok(Some(_)) => continue,
            Ok(None) => {}
            Err(error) => {
                log::warn!("folder received record unreadable: {error}");
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read what this folder has received; try again",
                );
            }
        }

        let Some(part_name) = line.part.as_deref() else {
            // Activity-only event (unsupported file, deleted before send,
            // rename, remove, or kind turned off).
            if let Err(error) = notes.activity(folder_id, line) {
                log::warn!("folder note state unreadable: {error}");
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read folder note state; try again",
                );
            }
            pending_received.insert(ev_key.clone());
            new_activity_events.push(stored_event(line, &day, &segment, ev_key, None, None));
            continue;
        };

        let bytes = &upload.parts[part_name];
        let actual_hash = sha256_hex(bytes);
        let expected_hash = line.content_hash.as_deref().unwrap_or_default();
        if actual_hash != expected_hash {
            refused_files.push(RefusedFile {
                path: line.path.clone(),
                part: Some(part_name.to_owned()),
                reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                detail: "content_hash does not match file bytes".to_owned(),
            });
            continue;
        }

        let rel_path = Path::new(&line.path);
        let basename = rel_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&line.path);
        let parent_dir = rel_path.parent().unwrap_or_else(|| Path::new(""));
        let verdict =
            triage::classify(bytes, basename, parent_dir, line.kind_hint.as_deref(), None);

        match verdict.kind {
            TriageKind::Notes => {
                if bytes.len() > MAX_NOTE_BYTES {
                    refused_files.push(RefusedFile {
                        path: line.path.clone(),
                        part: Some(part_name.to_owned()),
                        reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                        detail: "note exceeds 4 MiB limit".to_owned(),
                    });
                    continue;
                }
                let Some(decoded) = triage::decode_text(bytes) else {
                    refused_files.push(RefusedFile {
                        path: line.path.clone(),
                        part: Some(part_name.to_owned()),
                        reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                        detail: "note is not valid UTF-8 or UTF-16 text".to_owned(),
                    });
                    continue;
                };
                let note = NoteState {
                    path: line.path.clone(),
                    text: decoded.into_owned(),
                    content_hash: actual_hash.clone(),
                    changed_at_ms: line.at_ms(),
                };
                let applied = notes.write(folder_id, line.previous_path.as_deref(), note);
                match applied {
                    Ok(true) => {
                        pending_received.insert(ev_key.clone());
                        new_activity_events.push(stored_event(
                            line,
                            &day,
                            &segment,
                            ev_key,
                            Some("notes"),
                            Some(NOTE_TRANSCRIPT_FILE),
                        ));
                    }
                    Ok(false) => {
                        // Identical content_hash or older change: already held.
                        pending_received.insert(ev_key);
                    }
                    Err(error) => {
                        log::warn!("folder note state unreadable: {error}");
                        return retryable(
                            ReasonCode::JournalReadFailed,
                            "cannot read folder note state; try again",
                        );
                    }
                }
            }
            TriageKind::Documents => {
                let rev_key = revision_content_key("documents", &line.path, &actual_hash);
                if pending_received.contains(&rev_key)
                    || match lookup_received(&state.journal_root, folder_id, &rev_key) {
                        Ok(receipt) => receipt.is_some(),
                        Err(error) => {
                            log::warn!("folder received record unreadable: {error}");
                            return retryable(
                                ReasonCode::JournalReadFailed,
                                "cannot read what this folder has received; try again",
                            );
                        }
                    }
                {
                    match notes.document(folder_id, line) {
                        Ok(true) => {
                            pending_received.insert(ev_key.clone());
                            new_activity_events
                                .push(stored_event(line, &day, &segment, ev_key, None, None));
                        }
                        Ok(false) => {}
                        Err(error) => {
                            log::warn!("folder note state unreadable: {error}");
                            return retryable(
                                ReasonCode::JournalReadFailed,
                                "cannot read folder note state; try again",
                            );
                        }
                    }
                    continue;
                }
                let ext = rel_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(str::to_ascii_lowercase)
                    .unwrap_or_default();
                let is_pdf = ext == "pdf" || bytes.starts_with(b"%PDF-");
                let rendered = if is_pdf {
                    if !bytes.starts_with(b"%PDF-") {
                        refused_files.push(RefusedFile {
                            path: line.path.clone(),
                            part: Some(part_name.to_owned()),
                            reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                            detail: "PDF header is missing or malformed".to_owned(),
                        });
                        continue;
                    }
                    match state.pdf_reader.extract(&state.journal_root, bytes) {
                        Ok(payload) => match render_pdf_markdown(&line.path, &payload) {
                            Ok(md) => md,
                            Err(detail) => {
                                refused_files.push(RefusedFile {
                                    path: line.path.clone(),
                                    part: Some(part_name.to_owned()),
                                    reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                                    detail,
                                });
                                continue;
                            }
                        },
                        Err(PdfReadError::FileInvalid(detail)) => {
                            refused_files.push(RefusedFile {
                                path: line.path.clone(),
                                part: Some(part_name.to_owned()),
                                reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                                detail,
                            });
                            continue;
                        }
                        Err(PdfReadError::Unavailable(detail)) => {
                            log::warn!("folder PDF reader unavailable: {detail}");
                            return retryable(
                                ReasonCode::JournalReadFailed,
                                "PDF extraction is temporarily unavailable; try again",
                            );
                        }
                    }
                } else if solstone_core_doc_extract::is_supported_extension(&ext)
                    || solstone_core_doc_extract::is_supported_container(bytes)
                {
                    let limits = solstone_core_doc_extract::ExtractLimits::for_current_platform();
                    match solstone_core_doc_extract::extract_bytes(bytes, Some(basename), &limits) {
                        Ok(solstone_core_doc_extract::ExtractOutcome::Extracted(doc)) => {
                            render_extracted_document_markdown(&line.path, &doc)
                        }
                        Ok(solstone_core_doc_extract::ExtractOutcome::Encrypted) => {
                            refused_files.push(RefusedFile {
                                path: line.path.clone(),
                                part: Some(part_name.to_owned()),
                                reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                                detail: "document is password-protected and could not be read"
                                    .to_owned(),
                            });
                            continue;
                        }
                        Ok(solstone_core_doc_extract::ExtractOutcome::Empty { .. }) => {
                            refused_files.push(RefusedFile {
                                path: line.path.clone(),
                                part: Some(part_name.to_owned()),
                                reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                                detail: "document contains no extractable text".to_owned(),
                            });
                            continue;
                        }
                        Ok(solstone_core_doc_extract::ExtractOutcome::Unsupported) => {
                            refused_files.push(RefusedFile {
                                path: line.path.clone(),
                                part: Some(part_name.to_owned()),
                                reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                                detail: format!(
                                    "unsupported document format '.{ext}'; send metadata only"
                                ),
                            });
                            continue;
                        }
                        Err(
                            solstone_core_doc_extract::ExtractError::Invalid(detail)
                            | solstone_core_doc_extract::ExtractError::LimitExceeded(detail)
                            | solstone_core_doc_extract::ExtractError::Internal(detail),
                        ) => {
                            refused_files.push(RefusedFile {
                                path: line.path.clone(),
                                part: Some(part_name.to_owned()),
                                reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                                detail: format!("document could not be read ({detail})"),
                            });
                            continue;
                        }
                    }
                } else if matches!(ext.as_str(), "md" | "markdown" | "txt" | "log") {
                    match triage::decode_text(bytes) {
                        Some(decoded) if !decoded.trim().is_empty() => {
                            format!("# {}\n\n{}\n", line.path, decoded.trim_end())
                        }
                        _ => {
                            refused_files.push(RefusedFile {
                                path: line.path.clone(),
                                part: Some(part_name.to_owned()),
                                reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                                detail: "document text could not be decoded or was empty"
                                    .to_owned(),
                            });
                            continue;
                        }
                    }
                } else {
                    refused_files.push(RefusedFile {
                        path: line.path.clone(),
                        part: Some(part_name.to_owned()),
                        reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                        detail: format!("unsupported document format '.{ext}'; send metadata only"),
                    });
                    continue;
                };
                // If this path was previously tracked as a note and crossed the
                // document threshold, retire its note diff baseline.
                if let Err(error) = notes.document(folder_id, line) {
                    log::warn!("folder note state unreadable: {error}");
                    return retryable(
                        ReasonCode::JournalReadFailed,
                        "cannot read folder note state; try again",
                    );
                }
                pending_docs.push(PendingDocument { markdown: rendered });
                pending_received.insert(ev_key.clone());
                pending_received.insert(rev_key);
                new_activity_events.push(stored_event(
                    line,
                    &day,
                    &segment,
                    ev_key,
                    Some("documents"),
                    Some(DOCUMENT_TRANSCRIPT_FILE),
                ));
            }
            TriageKind::Transcripts => {
                let rev_key = revision_content_key("transcripts", &line.path, &actual_hash);
                if pending_received.contains(&rev_key) {
                    continue;
                }
                match lookup_received(&state.journal_root, folder_id, &rev_key) {
                    Ok(Some(_)) => continue,
                    Ok(None) => {}
                    Err(error) => {
                        log::warn!("folder received record unreadable: {error}");
                        return retryable(
                            ReasonCode::JournalReadFailed,
                            "cannot read what this folder has received; try again",
                        );
                    }
                }
                // A selected kind identifies the lane, while the parser needs
                // the observed format (for example Whisper TSV or Slack JSON).
                let detected;
                let transcript_verdict = if line.kind_hint.is_some() {
                    detected = triage::classify(bytes, basename, parent_dir, None, None);
                    &detected
                } else {
                    &verdict
                };
                let Some(rows) = solstone_core_import::text::parse_folder_transcript_rows(
                    bytes,
                    basename,
                    transcript_verdict,
                    line.at.timestamp(),
                    resolved_facet.as_deref(),
                ) else {
                    refused_files.push(RefusedFile {
                        path: line.path.clone(),
                        part: Some(part_name.to_owned()),
                        reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                        detail: "transcript could not be parsed or had no turns".to_owned(),
                    });
                    continue;
                };
                pending_transcripts.push(PendingTranscript { rows });
                pending_received.insert(ev_key.clone());
                pending_received.insert(rev_key);
                new_activity_events.push(stored_event(
                    line,
                    &day,
                    &segment,
                    ev_key,
                    Some("transcripts"),
                    Some(FOLDER_TRANSCRIPT_FILE),
                ));
            }
            TriageKind::Screenshots | TriageKind::Screen => {
                let once_key = once_content_key("screenshots", &actual_hash);
                if pending_received.contains(&once_key) {
                    continue;
                }
                match lookup_received(&state.journal_root, folder_id, &once_key) {
                    Ok(Some(_)) => continue,
                    Ok(None) => {}
                    Err(error) => {
                        log::warn!("folder received record unreadable: {error}");
                        return retryable(
                            ReasonCode::JournalReadFailed,
                            "cannot read what this folder has received; try again",
                        );
                    }
                }
                let ext = match check_folder_image(basename, bytes) {
                    Ok(ext) => ext,
                    Err(detail) => {
                        refused_files.push(RefusedFile {
                            path: line.path.clone(),
                            part: Some(part_name.to_owned()),
                            reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                            detail,
                        });
                        continue;
                    }
                };
                pending_images.push(PendingImage {
                    is_screenshot: true,
                    ext,
                    hash: actual_hash.clone(),
                    bytes: bytes.clone(),
                });
                pending_received.insert(ev_key.clone());
                pending_received.insert(once_key);
                new_activity_events.push(stored_event(
                    line,
                    &day,
                    &segment,
                    ev_key,
                    Some("screenshots"),
                    None,
                ));
            }
            TriageKind::Photos => {
                let once_key = once_content_key("photos", &actual_hash);
                if pending_received.contains(&once_key) {
                    continue;
                }
                match lookup_received(&state.journal_root, folder_id, &once_key) {
                    Ok(Some(_)) => continue,
                    Ok(None) => {}
                    Err(error) => {
                        log::warn!("folder received record unreadable: {error}");
                        return retryable(
                            ReasonCode::JournalReadFailed,
                            "cannot read what this folder has received; try again",
                        );
                    }
                }
                let ext = match check_folder_image(basename, bytes) {
                    Ok(ext) => ext,
                    Err(detail) => {
                        refused_files.push(RefusedFile {
                            path: line.path.clone(),
                            part: Some(part_name.to_owned()),
                            reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                            detail,
                        });
                        continue;
                    }
                };
                // Resolve canonical folder item_id (fail-closed 503 if collection
                // state exists and is corrupt; fallback to line.path only on Ok(None)).
                let resolved_item_id =
                    match resolve_folder_item_id(&state.journal_root, cid, folder_id, &line.path) {
                        Ok(Some(item_id)) => item_id,
                        Ok(None) => line.path.clone(),
                        Err(error) => {
                            log::warn!("folder photo collection lookup failed: {error}");
                            return retryable(
                                ReasonCode::JournalReadFailed,
                                "cannot read watched folder photo collection; try again",
                            );
                        }
                    };
                let folder_alias = ReceiptAliasKey::FolderItem {
                    device_cid: cid.to_owned(),
                    folder_id: folder_id.clone(),
                    item_id: resolved_item_id.clone(),
                };
                let photo_lookup = PhotoReceiptLookup {
                    aliases: vec![folder_alias.clone()],
                    original_digest: Some(OriginalDigest {
                        sha256: actual_hash.clone(),
                        bytes: Some(bytes.len() as u64),
                        trust: OriginalDigestTrust::JournalVerifiedOriginal,
                    }),
                    preview_sha256: None,
                };
                let pending_check = |rec: &PhotoReceiptRecord| {
                    record_has_live_or_pending_custody(&state.journal_root, rec)
                };
                match state
                    .photo_receipts
                    .lookup_photo_receipt(&photo_lookup, &pending_check)
                {
                    Ok(PhotoReceiptMatch::OwnerSuppressed { .. }) => {
                        // Owner trashed/erased this photo elsewhere: skip pixel write
                        // while still recording copy-day folder activity cleanly.
                        pending_received.insert(ev_key.clone());
                        pending_received.insert(once_key);
                        new_activity_events.push(stored_event(
                            line,
                            &day,
                            &segment,
                            ev_key,
                            Some("photos"),
                            None,
                        ));
                    }
                    Ok(PhotoReceiptMatch::Live { record, .. }) => {
                        // Photo is already live in the journal: skip writing duplicate
                        // pixel file while preserving copy-day folder activity and
                        // attaching this folder item alias/link.
                        pending_live_photo_links.push(PendingLivePhotoAliasLink {
                            new_alias: folder_alias,
                            relative_path: line.path.clone(),
                            coord: record.coordinate(),
                            record,
                        });
                        pending_received.insert(ev_key.clone());
                        pending_received.insert(once_key);
                        new_activity_events.push(stored_event(
                            line,
                            &day,
                            &segment,
                            ev_key,
                            Some("photos"),
                            None,
                        ));
                    }
                    Ok(
                        PhotoReceiptMatch::None
                        | PhotoReceiptMatch::UnresolvedPreviewOnly { .. }
                        | PhotoReceiptMatch::AdvisoryOriginalOverlap { .. },
                    ) => {
                        pending_images.push(PendingImage {
                            is_screenshot: false,
                            ext,
                            hash: actual_hash.clone(),
                            bytes: bytes.clone(),
                        });
                        pending_inline_photo_receipts.push(PendingInlinePhotoReceipt {
                            item_id: resolved_item_id,
                            relative_path: line.path.clone(),
                            sha256: actual_hash.clone(),
                            bytes: bytes.len() as u64,
                        });
                        pending_received.insert(ev_key.clone());
                        pending_received.insert(once_key);
                        new_activity_events.push(stored_event(
                            line,
                            &day,
                            &segment,
                            ev_key,
                            Some("photos"),
                            None,
                        ));
                    }
                    Err(error) => {
                        log::warn!("photo receipt store unavailable during folder ingest: {error}");
                        return retryable(
                            ReasonCode::JournalReadFailed,
                            "photo receipt ledger is temporarily unavailable; try again",
                        );
                    }
                }
            }
            other => {
                refused_files.push(RefusedFile {
                    path: line.path.clone(),
                    part: Some(part_name.to_owned()),
                    reason_code: ReasonCode::FolderFileInvalid.as_str().to_owned(),
                    detail: format!(
                        "file kind '{other:?}' is not supported for folder content; send metadata only"
                    ),
                });
            }
        }
    }

    // Build note transcript document (if any net note changes exist).
    let note_document = notes
        .changes
        .transcript(|_| &folder_state.renames, &Message::NoteRemovedFromFolder);

    let has_content = note_document.is_some()
        || !pending_docs.is_empty()
        || !pending_transcripts.is_empty()
        || !pending_images.is_empty();

    if new_activity_events.is_empty() && !has_content {
        if !refused_files.is_empty() {
            let detail = refused_files[0].detail.clone();
            let body = json!({
                "error": "Ingest request refused",
                "reason_code": ReasonCode::FolderFileInvalid.as_str(),
                "detail": detail,
                "refused_files": refused_files,
            });
            return IngestCompletion::rejected(
                ReasonCode::FolderFileInvalid,
                (StatusCode::BAD_REQUEST, Json(body)).into_response(),
            );
        }
        if let Err(error) = notes.save(&state.journal_root, folder_id) {
            log::warn!("folder note state not saved: {error}");
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot save folder note state",
            );
        }
        // Every item was already received before (including items since erased).
        let mut body = json!({
            "status": "duplicate",
            "existing_segment": segment,
            "message": "Nothing new in this window",
            "file_descriptors": [],
            "meta": meta,
        });
        if folder_photos_enabled(&state.journal_root) {
            let stream_source = folder_stream_source(folder_id);
            let resolved_stream = lookup_stream(&state.journal_root, cid, &stream_source)
                .ok()
                .flatten()
                .unwrap_or(stream_source);
            let folder_col = PhotoCollectionRef::Folder {
                device_cid: cid.to_owned(),
                folder_id: folder_id.clone(),
            };
            if let Some(pending_pixels) = folder_pending_pixels_remaining(
                &state.journal_root,
                cid,
                folder_id,
                state.photo_receipts.as_ref(),
            ) {
                let ack = MetadataAck::new(
                    folder_col,
                    PhotoSegmentCoordinate {
                        day: day.clone(),
                        stream: resolved_stream,
                        segment: segment.clone(),
                    },
                    0,
                    pending_pixels,
                );
                if ack.validate().is_ok() {
                    body["metadata_ack"] = serde_json::to_value(&ack).unwrap_or_default();
                }
            }
        }
        return IngestCompletion::accepted(day, segment, Json(body).into_response());
    }

    // Bind this folder's dedicated stream (`folder_<12 hex>`).
    let stream_source = folder_stream_source(folder_id);
    let hints = StreamHints {
        kind: Some(StreamKind::Observed),
        host: None,
        platform: None,
    };
    let bound = match bind_ingest_stream(
        &state.journal_root,
        &day,
        &segment,
        cid,
        &stream_source,
        &hints,
    ) {
        Ok(bound) => bound,
        Err((code, status, detail)) if status.is_client_error() => {
            return IngestCompletion::rejected(code, refusal(code, status, detail));
        }
        Err((code, status, detail)) => {
            return IngestCompletion::rejected(
                code,
                outcome_error("failed", code, status, &detail),
            );
        }
    };

    let seg_dir = match SegmentDir::resolve(&state.journal_root, &day, &segment, &bound.stream) {
        Ok(dir) => dir,
        Err(_) => {
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot resolve folder segment directory",
            );
        }
    };
    match reclaim_for_arrival(seg_dir.path()) {
        Ok(solstone_core_segment::Arrival::Removing) => {
            return failed(ReasonCode::SegmentRemoved, "this segment is being removed");
        }
        Ok(_) => {}
        Err(_) => {
            return failed(ReasonCode::JournalReadFailed, "cannot read segment state");
        }
    }
    let talents_dir = seg_dir.path().join("talents");
    if create_private_ancestors(&talents_dir).is_err() {
        return failed(
            ReasonCode::JournalWriteFailed,
            "cannot create folder segment directory",
        );
    }

    let merge_proofs = seg_dir.path().join(".folder-merge").join(upload_key);
    // Land content files into the 5-minute segment (merging cleanly when an
    // earlier upload already populated this window).
    let mut written_content_files: Vec<String> = Vec::new();
    let mut descriptors: Vec<FileDescriptor> = Vec::new();
    let mut total_written_bytes: u64 = 0;

    if let Some(doc) = &note_document {
        let note_path = seg_dir.path().join(NOTE_TRANSCRIPT_FILE);
        let mut merged_bytes = match std::fs::read(&note_path) {
            Ok(existing) if !existing.is_empty() => {
                let mut combined = existing;
                if !combined.ends_with(b"\n") {
                    combined.push(b'\n');
                }
                combined.push(b'\n');
                combined.extend_from_slice(doc.as_bytes());
                combined
            }
            Ok(_) => doc.as_bytes().to_vec(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => doc.as_bytes().to_vec(),
            Err(_) => {
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read existing folder notes",
                );
            }
        };
        if persist_merge(&merge_proofs, &note_path, &mut merged_bytes).is_err() {
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot write folder note transcript",
            );
        }
        if merged_bytes.as_slice() == doc.as_bytes()
            && let Err(error) = crate::obsidian_display::save(seg_dir.path(), doc)
        {
            log::warn!("folder note display receipt could not be saved: {error}");
        }
        written_content_files.push(NOTE_TRANSCRIPT_FILE.to_owned());
        total_written_bytes += merged_bytes.len() as u64;
        descriptors.push(written_descriptor(
            NOTE_TRANSCRIPT_FILE,
            NOTE_TRANSCRIPT_FILE,
            &merged_bytes,
        ));
    }

    if !pending_docs.is_empty() {
        let doc_path = seg_dir.path().join(DOCUMENT_TRANSCRIPT_FILE);
        let mut combined = match std::fs::read_to_string(&doc_path) {
            Ok(existing) => existing,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(_) => {
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read existing folder documents",
                );
            }
        };
        for doc in &pending_docs {
            if !combined.is_empty() {
                if !combined.ends_with('\n') {
                    combined.push('\n');
                }
                combined.push_str("\n---\n\n");
            }
            combined.push_str(&doc.markdown);
            if !combined.ends_with('\n') {
                combined.push('\n');
            }
        }
        let mut combined = combined.into_bytes();
        if persist_merge(&merge_proofs, &doc_path, &mut combined).is_err() {
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot write folder document transcript",
            );
        }
        written_content_files.push(DOCUMENT_TRANSCRIPT_FILE.to_owned());
        total_written_bytes += combined.len() as u64;
        descriptors.push(written_descriptor(
            DOCUMENT_TRANSCRIPT_FILE,
            DOCUMENT_TRANSCRIPT_FILE,
            &combined,
        ));
    }

    if !pending_transcripts.is_empty() {
        let tr_path = seg_dir.path().join(FOLDER_TRANSCRIPT_FILE);
        let mut combined = match std::fs::read(&tr_path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(_) => {
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read existing folder transcripts",
                );
            }
        };
        let existing_present = !combined.is_empty();
        for (idx, tr) in pending_transcripts.iter().enumerate() {
            let skip_header = existing_present || idx > 0;
            for (row_idx, row) in tr.rows.iter().enumerate() {
                if skip_header && row_idx == 0 {
                    continue;
                }
                if let Ok(line) = serde_json::to_string(row) {
                    combined.extend_from_slice(line.as_bytes());
                    combined.push(b'\n');
                }
            }
        }
        if persist_merge(&merge_proofs, &tr_path, &mut combined).is_err() {
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot write folder transcript",
            );
        }
        written_content_files.push(FOLDER_TRANSCRIPT_FILE.to_owned());
        total_written_bytes += combined.len() as u64;
        descriptors.push(written_descriptor(
            FOLDER_TRANSCRIPT_FILE,
            FOLDER_TRANSCRIPT_FILE,
            &combined,
        ));
    }

    let mut primary_screenshot_taken = has_primary_screenshot(seg_dir.path());
    for img in &pending_images {
        let filename = if img.is_screenshot {
            let proof = merge_proofs.join(format!("screenshot-{}", img.hash));
            let primary = match read_json_optional::<bool>(&proof) {
                Ok(Some(true)) => {
                    let primary_path = seg_dir
                        .path()
                        .join(format!("{SCREENSHOT_STEM}.{}", img.ext));
                    match std::fs::read(primary_path) {
                        Ok(current) => sha256_hex(&current) == img.hash,
                        Err(e) if e.kind() == io::ErrorKind::NotFound => !primary_screenshot_taken,
                        Err(_) => {
                            return retryable(
                                ReasonCode::JournalReadFailed,
                                "cannot read existing screenshot",
                            );
                        }
                    }
                }
                Ok(Some(false)) => false,
                Ok(None) => {
                    let primary = !primary_screenshot_taken;
                    if write_json_private(&proof, &primary).is_err() {
                        return failed(
                            ReasonCode::JournalWriteFailed,
                            "cannot record screenshot placement",
                        );
                    }
                    primary
                }
                Err(_) => {
                    return retryable(
                        ReasonCode::JournalReadFailed,
                        "cannot read screenshot placement",
                    );
                }
            };
            if primary {
                primary_screenshot_taken = true;
                format!("{SCREENSHOT_STEM}.{}", img.ext)
            } else {
                format!("screenshot_{}_screen.{}", &img.hash[..12], img.ext)
            }
        } else {
            format!("photo_{}.{}", &img.hash[..12], img.ext)
        };
        let target = seg_dir.path().join(&filename);
        if atomic_replace(&target, &img.bytes, PRIVATE).is_err() {
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot write folder image content",
            );
        }
        // Attach landed filename to matching activity event.
        if let Some(ev) = new_activity_events.iter_mut().find(|ev| {
            ev.content_hash.as_deref() == Some(img.hash.as_str()) && ev.landed_file.is_none()
        }) {
            ev.landed_file = Some(filename.clone());
        }
        written_content_files.push(filename.clone());
        total_written_bytes += img.bytes.len() as u64;
        descriptors.push(written_descriptor(&filename, &filename, &img.bytes));
    }

    // Merge and persist `talents/folder_activity.json` and deterministic
    // `talents/screen_text.md` (preserving any existing OCR blocks).
    // Describe joins the same two parts when it finishes a screenshot, so both
    // files are read and written under the exclusion it publishes under.
    let exclusion = match SegmentMutation::acquire(seg_dir.path(), LockOptions::default()) {
        Ok(exclusion) => exclusion,
        Err(error) => {
            log::warn!("folder activity can't claim its segment: {error}");
            return retryable(
                ReasonCode::JournalWriteFailed,
                "this segment is being written; try again",
            );
        }
    };
    let activity_json_path = talents_dir.join(FOLDER_ACTIVITY_FILE);
    let mut stored_activity = match read_json_optional::<StoredFolderActivity>(&activity_json_path)
    {
        Ok(Some(existing)) => existing,
        Ok(None) => StoredFolderActivity {
            v: 1,
            folder_id: folder_id.clone(),
            folder_name: upload.meta.name.clone(),
            owner_facet: resolved_facet.clone(),
            events: Vec::new(),
        },
        Err(error) => {
            log::warn!("folder_activity.json unreadable: {error}");
            return failed(
                ReasonCode::JournalReadFailed,
                "cannot read existing folder activity record",
            );
        }
    };
    stored_activity.folder_name = upload.meta.name.clone();
    if let Some(facet) = &resolved_facet {
        stored_activity.owner_facet = Some(facet.clone());
    }
    let existing_keys: BTreeSet<String> = stored_activity
        .events
        .iter()
        .map(|ev| ev.key.clone())
        .collect();
    for ev in &new_activity_events {
        if !existing_keys.contains(&ev.key) {
            stored_activity.events.push(ev.clone());
        }
    }
    stored_activity.events.sort_by_key(|event| event.at_ms);
    if write_json_private(&activity_json_path, &stored_activity).is_err() {
        return failed(
            ReasonCode::JournalWriteFailed,
            "cannot write folder activity record",
        );
    }

    let screen_text_path = talents_dir.join("screen_text.md");
    let existing_ocr = match std::fs::read_to_string(&screen_text_path) {
        Ok(existing) => extract_non_folder_screen_text(&existing),
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(_) => {
            return retryable(
                ReasonCode::JournalReadFailed,
                "cannot read existing folder screen text",
            );
        }
    };
    let rendered_screen_text =
        merge_folder_activity_with_screen_text(&stored_activity, &existing_ocr);
    if atomic_replace(&screen_text_path, rendered_screen_text.as_bytes(), PRIVATE).is_err() {
        return failed(
            ReasonCode::JournalWriteFailed,
            "cannot write folder screen_text record",
        );
    }
    drop(exclusion);
    if descriptors.is_empty() {
        total_written_bytes += rendered_screen_text.len() as u64;
        descriptors.push(written_descriptor(
            &upload.activity_file_name,
            "screen_text.md",
            rendered_screen_text.as_bytes(),
        ));
    }

    // Apply owner-chosen facet to `talents/facets.json` (unioning with any
    // facets already present so content processing never loses its facets and
    // facet-limited connections immediately see the folder segment).
    if let Some(slug) = &resolved_facet {
        let facets_path = talents_dir.join("facets.json");
        let mut rows: Vec<Value> = match read_json_optional(&facets_path) {
            Ok(Some(rows)) => rows,
            Ok(None) => Vec::new(),
            Err(_) => {
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "cannot read existing folder facets",
                );
            }
        };
        if !rows
            .iter()
            .any(|row| row.get("facet").and_then(Value::as_str) == Some(slug.as_str()))
        {
            rows.push(json!({"facet": slug, "level": "high"}));
            if write_json_private(&facets_path, &rows).is_err() {
                return failed(
                    ReasonCode::JournalWriteFailed,
                    "cannot write folder facet assignment",
                );
            }
        }
    }

    // Append custody receipt (`DeviceIngestEvent`) with `stream_source` matching
    // the bound `StreamRecord.source` so `GET /app/devices/ingest/segments/{day}`
    // verifies cleanly.
    let receipt = DeviceIngestEvent {
        record_type: "device_ingest".to_owned(),
        record_version: 1,
        outcome: "accepted".to_owned(),
        protocol_version: 3,
        cid: cid.to_owned(),
        source: stream_source.clone(),
        stream: bound.stream.clone(),
        day: day.clone(),
        segment: segment.clone(),
        files: descriptors.clone(),
        meta: meta.clone(),
        extra: Map::new(),
    };
    if append_durable_event(seg_dir.path(), &DurableEvent::DeviceIngest(receipt)).is_err() {
        return failed(
            ReasonCode::EventAppendFailed,
            "cannot append folder ingest event",
        );
    }

    let advance_ok = advance_bound_stream(
        &bound.stream,
        &day,
        &segment,
        &seg_dir,
        hints.clone(),
        cid,
        &stream_source,
    )
    .or_else(|_| {
        retry_bound_stream(
            &bound.stream,
            &day,
            &segment,
            &seg_dir,
            hints,
            cid,
            &stream_source,
        )
    });
    if advance_ok.is_err() {
        return failed(
            ReasonCode::StreamAdvanceFailed,
            "cannot advance folder stream",
        );
    }

    // Always index `talents/screen_text.md` immediately so activity records are
    // searchable without waiting for any talent or model pass.
    let screen_text_rel = format!("{day}/{}/{segment}/talents/screen_text.md", bound.stream);
    if let Err(error) =
        solstone_core_indexer_todo::enqueue_path(&state.journal_root, Path::new(&screen_text_rel))
    {
        log::warn!("folder screen_text indexer enqueue failed: {error}");
    }
    for file in &written_content_files {
        let rel = format!("{day}/{}/{segment}/{file}", bound.stream);
        if solstone_core_format::content::resolve_spec(&rel).is_some()
            && let Err(error) =
                solstone_core_indexer_todo::enqueue_path(&state.journal_root, Path::new(&rel))
        {
            log::warn!("folder content indexer enqueue failed for {rel}: {error}");
        }
    }

    // Only dirty the day and notify Callosum when content files actually landed.
    // Activity-only folder segments schedule zero talents and zero model passes.
    if !written_content_files.is_empty() {
        if solstone_core_ingest_resolve::bump_stream_marker(&state.journal_root, &day).is_err() {
            return failed(
                ReasonCode::StreamMarkerBumpFailed,
                "cannot advance stream marker",
            );
        }
        let notice = IngestNotice {
            cid,
            source: &stream_source,
            day: &day,
            stream: &bound.stream,
            segment: &segment,
            files: &written_content_files,
            meta: &meta,
        };
        if let Err(error) = state.notifier.notify(&notice) {
            log::warn!("folder ingest notification failed: {error}");
            return failed(ReasonCode::NotifyFailed, "cannot notify ingest listeners");
        }
    }

    // Record shared photo receipts for newly landed inline folder photos and
    // attach aliases for already-live matches BEFORE committing `received/<key>`
    // so retries remain cleanly idempotent on write failure.
    let now_rfc3339 = activity_timestamp((state.now_ms)());
    let folder_col = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.clone(),
    };
    let pending_check =
        |rec: &PhotoReceiptRecord| record_has_live_or_pending_custody(&state.journal_root, rec);
    for pending_photo in &pending_inline_photo_receipts {
        let req = PhotoReceiptRequest {
            source_ref: PhotoSourceRef {
                alias: ReceiptAliasKey::FolderItem {
                    device_cid: cid.to_owned(),
                    folder_id: folder_id.clone(),
                    item_id: pending_photo.item_id.clone(),
                },
                collection: Some(folder_col.clone()),
                coordinate: PhotoSegmentCoordinate {
                    day: day.clone(),
                    stream: bound.stream.clone(),
                    segment: segment.clone(),
                },
                facet: resolved_facet.clone(),
                folder_event: Some(FolderEventLink {
                    device_cid: cid.to_owned(),
                    folder_id: folder_id.clone(),
                    relative_path: pending_photo.relative_path.clone(),
                    event_day: day.clone(),
                    event_segment: segment.clone(),
                }),
            },
            additional_aliases: Vec::new(),
            received_at: now_rfc3339.clone(),
            receipt_id: Some(format!("fld-{}", &pending_photo.sha256[..16])),
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Original,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            digests: DigestEvidence {
                original: Some(OriginalDigest {
                    sha256: pending_photo.sha256.clone(),
                    bytes: Some(pending_photo.bytes),
                    trust: OriginalDigestTrust::JournalVerifiedOriginal,
                }),
                rendition: None,
                preview: None,
                resolution_state: IdentityResolutionState::ResolvedByOriginal,
            },
        };
        if let Err(error) = state
            .photo_receipts
            .record_photo_receipt(&req, &pending_check)
        {
            log::warn!("inline folder photo receipt write failed: {error}");
            if matches!(error, PhotoReceiptError::LedgerUnavailable(_)) {
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "photo receipt ledger unavailable; try again",
                );
            }
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot record inline folder photo receipt",
            );
        }
    }
    for live_link in &pending_live_photo_links {
        let req = PhotoReceiptRequest {
            source_ref: PhotoSourceRef {
                alias: live_link.new_alias.clone(),
                collection: Some(folder_col.clone()),
                coordinate: live_link.coord.clone(),
                facet: resolved_facet.clone(),
                folder_event: Some(FolderEventLink {
                    device_cid: cid.to_owned(),
                    folder_id: folder_id.clone(),
                    relative_path: live_link.relative_path.clone(),
                    event_day: day.clone(),
                    event_segment: segment.clone(),
                }),
            },
            additional_aliases: Vec::new(),
            received_at: live_link.record.received_at.clone(),
            receipt_id: live_link.record.receipt_id.clone(),
            rendition: live_link
                .record
                .rendition
                .clone()
                .unwrap_or(RenditionIdentity {
                    rendition_kind: RenditionKind::Original,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                }),
            digests: live_link.record.digests.clone().unwrap_or(DigestEvidence {
                original: None,
                rendition: None,
                preview: live_link.record.effective_preview_sha256().map(|sha| {
                    solstone_core_format::photo_collection::TypedDigest {
                        sha256: sha.to_owned(),
                        bytes: live_link.record.source_bytes,
                        trust: DigestTrust::JournalVerifiedPreview,
                    }
                }),
                resolution_state: IdentityResolutionState::ResolvedBySourceAlias,
            }),
        };
        if let Err(error) = state
            .photo_receipts
            .record_photo_receipt(&req, &pending_check)
        {
            log::warn!("live folder photo alias link failed: {error}");
            if matches!(error, PhotoReceiptError::LedgerUnavailable(_)) {
                return retryable(
                    ReasonCode::JournalReadFailed,
                    "photo receipt ledger unavailable; try again",
                );
            }
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot link folder event onto existing photo receipt",
            );
        }
    }

    // Commit per-folder received ledger, note overlay, and folder state AFTER
    // durable segment writes.
    let received_record = ReceivedRecord {
        day: day.clone(),
        segment: segment.clone(),
        received_at: now_rfc3339.clone(),
    };
    if let Err(error) = notes.save(&state.journal_root, folder_id) {
        log::warn!("folder note state not saved: {error}");
        return failed(
            ReasonCode::JournalWriteFailed,
            "cannot save folder note state",
        );
    }
    for key in &pending_received {
        if let Err(error) = record_received(&state.journal_root, folder_id, key, &received_record) {
            log::warn!("folder received record not saved: {error}");
            return failed(
                ReasonCode::JournalWriteFailed,
                "cannot record what this folder has received",
            );
        }
    }
    let sync_stamp = now_rfc3339;
    folder_state.v = 1;
    folder_state.id = folder_id.clone();
    folder_state.name = upload.meta.name.clone();
    folder_state.facet = upload.meta.facet.clone();
    folder_state.kinds = upload.meta.kinds.clone();
    folder_state
        .devices
        .insert(cid.to_owned(), sync_stamp.clone());
    if !folder_photos_enabled(&state.journal_root)
        || !pending_inline_photo_receipts.is_empty()
        || !pending_live_photo_links.is_empty()
    {
        folder_state.pre_photo_path_devices.insert(cid.to_owned());
    }
    folder_state.last_synced_at = Some(sync_stamp);
    folder_state.event_count = folder_state
        .event_count
        .saturating_add(new_activity_events.len() as u64);
    let renames = notes.changes.renames.remove(folder_id).unwrap_or_default();
    remember_renames(&mut folder_state.renames, renames);
    if let Err(error) = write_json_private(&folder_state_path, &folder_state) {
        log::warn!("folder state not saved: {error}");
        return failed(ReasonCode::JournalWriteFailed, "cannot save folder state");
    }

    // After the permanent event receipts land the temporary proofs are redundant.
    if let Err(error) = std::fs::remove_dir_all(&merge_proofs)
        && error.kind() != io::ErrorKind::NotFound
    {
        log::warn!("cannot retire folder merge proofs: {error}");
    }
    let written_names: Vec<String> = descriptors.iter().map(|d| d.written.clone()).collect();
    let mut body = json!({
        "status": "ok",
        "segment": segment,
        "files": written_names,
        "bytes": total_written_bytes,
        "file_descriptors": descriptors,
        "meta": meta,
    });
    if !refused_files.is_empty() {
        body["refused_files"] = serde_json::to_value(&refused_files).unwrap_or_default();
    }
    if folder_photos_enabled(&state.journal_root) {
        let should_track_links = upload.meta.kinds.iter().any(|k| k == "photos")
            || collection_root(&state.journal_root, &folder_col).is_dir();
        if should_track_links && !new_activity_events.is_empty() {
            let link_updates: Vec<FolderActivityLinkUpdate> = new_activity_events
                .iter()
                .map(|ev| FolderActivityLinkUpdate {
                    relative_path: ev.path.clone(),
                    previous_path: ev.previous_path.clone(),
                    removed: ev.event == FolderEventKind::Removed,
                    event_day: day.clone(),
                    event_segment: segment.clone(),
                })
                .collect();
            if let Err(error) = record_folder_event_links(
                &state.journal_root,
                cid,
                folder_id,
                &link_updates,
                state.photo_receipts.as_ref(),
            ) {
                log::warn!("folder event link update failed: {error}");
                if error.contains("photo receipt ledger unavailable") {
                    return retryable(
                        ReasonCode::JournalReadFailed,
                        "photo receipt ledger unavailable; try again",
                    );
                }
                return failed(
                    ReasonCode::JournalWriteFailed,
                    "cannot record watched folder photo event linkage",
                );
            }
        }
        if let Some(pending_pixels) = folder_pending_pixels_remaining(
            &state.journal_root,
            cid,
            folder_id,
            state.photo_receipts.as_ref(),
        ) {
            let ack = MetadataAck::new(
                folder_col,
                PhotoSegmentCoordinate {
                    day: day.clone(),
                    stream: bound.stream,
                    segment: segment.clone(),
                },
                new_activity_events.len() as u64,
                pending_pixels,
            );
            if ack.validate().is_ok() {
                body["metadata_ack"] = serde_json::to_value(&ack).unwrap_or_default();
            }
        }
    }
    IngestCompletion::accepted(day, segment, Json(body).into_response())
}

/// Remember the proposed prefix before replacing a merged transcript. A later
/// failure (notification, ledger, or process restart) can replay the upload
/// after another batch has appended more text. Keep both successful appends.
fn persist_merge(proofs: &Path, target: &Path, merged: &mut Vec<u8>) -> io::Result<()> {
    #[derive(Serialize, Deserialize)]
    struct Prefix {
        len: usize,
        sha256: String,
    }
    let filename = target.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let proof = proofs.join(filename);
    if let Some(prefix) = read_json_optional::<Prefix>(&proof)? {
        match std::fs::read(target) {
            Ok(current)
                if current
                    .get(..prefix.len)
                    .is_some_and(|bytes| sha256_hex(bytes) == prefix.sha256) =>
            {
                *merged = current;
                return Ok(());
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    write_json_private(
        &proof,
        &Prefix {
            len: merged.len(),
            sha256: sha256_hex(merged),
        },
    )?;
    atomic_replace(target, merged, PRIVATE).map_err(io::Error::other)
}

fn written_descriptor(submitted: &str, written: &str, bytes: &[u8]) -> FileDescriptor {
    let mut extra = Map::new();
    extra.insert(
        "disposition".to_owned(),
        Value::String("written".to_owned()),
    );
    FileDescriptor {
        submitted: submitted.to_owned(),
        written: written.to_owned(),
        size: bytes.len() as u64,
        sha256: sha256_hex(bytes),
        extra,
    }
}

fn stored_event(
    line: &FolderActivityLine,
    day: &str,
    segment: &str,
    key: String,
    kind: Option<&str>,
    landed_file: Option<&str>,
) -> StoredFolderEvent {
    StoredFolderEvent {
        key,
        event: line.event,
        path: line.path.clone(),
        previous_path: line.previous_path.clone(),
        at: zoned_rfc3339(&line.at, Precision::AutoSi, false),
        at_ms: line.at_ms(),
        offset_ms: event_offset_ms(day, segment, &line.at),
        observed_at_ms: Some(line.observed_at_ms()),
        already_there: line.already_there,
        file_type: line.file_type.clone(),
        size: line.size,
        modified_at_ms: line
            .modified_at
            .as_ref()
            .map(|t| t.timestamp().as_millisecond()),
        created_at_ms: line
            .created_at
            .as_ref()
            .map(|t| t.timestamp().as_millisecond()),
        platform: line.platform.clone(),
        content_hash: line.content_hash.clone(),
        origin_url: line.origin_url().map(str::to_owned),
        downloaded_by: line.downloaded_by().map(str::to_owned),
        source_app: line.source_app().map(str::to_owned),
        kind: kind.map(str::to_owned),
        landed_file: landed_file.map(str::to_owned),
    }
}

fn has_primary_screenshot(seg_dir: &Path) -> bool {
    solstone_core_format::screenshots::SCREENSHOT_EXTENSIONS
        .iter()
        .any(|ext| seg_dir.join(format!("{SCREENSHOT_STEM}.{ext}")).is_file())
}

fn check_folder_image(name: &str, bytes: &[u8]) -> Result<&'static str, String> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| "image could not be read".to_owned())?;
    let format = reader
        .format()
        .ok_or_else(|| "unsupported or unrecognized image format".to_owned())?;
    let ext = match format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::WebP => "webp",
        _ => {
            return Err(
                "unsupported image format; convert to png, jpg, jpeg or webp on the device"
                    .to_owned(),
            );
        }
    };
    if let Some((_, declared_ext)) = name.rsplit_once('.') {
        let lower = declared_ext.to_ascii_lowercase();
        let expected = match lower.as_str() {
            "png" => Some(ImageFormat::Png),
            "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
            "webp" => Some(ImageFormat::WebP),
            _ => None,
        };
        if let Some(exp) = expected
            && exp != format
        {
            return Err("image bytes do not match its extension".to_owned());
        }
    }
    let (width, height) = reader
        .into_dimensions()
        .map_err(|_| "image header could not be decoded".to_owned())?;
    if width == 0 || height == 0 {
        return Err("image has zero dimensions".to_owned());
    }
    if u64::from(width) * u64::from(height) > MAX_SCREENSHOT_PIXELS {
        return Err(format!(
            "image is {width}x{height}, over {MAX_SCREENSHOT_PIXELS} pixels"
        ));
    }
    Ok(ext)
}

fn render_pdf_markdown(path: &str, payload: &PdfPayload) -> Result<String, String> {
    if payload.encrypted {
        return Err("PDF is encrypted and could not be read".to_owned());
    }
    if payload.page_count == 0 {
        return Err("PDF has no pages".to_owned());
    }
    let title = payload
        .metadata
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or(path);
    let mut out = format!(
        "# {title}\n\n**Type:** Document\n**Pages:** {}\n**Source:** {path}\n\n---\n\n",
        payload.page_count
    );
    let mut pages = payload.pages.clone();
    pages.sort_by_key(|p| p.index);
    for (idx, page) in pages.iter().enumerate() {
        if idx > 0 {
            out.push_str("\n\n");
        }
        out.push_str(&format!("## Page {}\n\n", page.index));
        match &page.text {
            Some(text) if !text.trim().is_empty() => {
                out.push_str(text.trim_end());
                out.push('\n');
            }
            _ => {
                out.push_str("[No selectable text on this page]\n");
            }
        }
    }
    Ok(out)
}

fn sanitize_inline_text(raw: &str) -> String {
    raw.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_extracted_document_markdown(
    path: &str,
    doc: &solstone_core_doc_extract::ExtractedDocument,
) -> String {
    let sanitized_title = doc
        .title
        .as_deref()
        .map(sanitize_inline_text)
        .filter(|t| !t.is_empty());
    let sanitized_path = sanitize_inline_text(path);
    let title = sanitized_title.as_deref().unwrap_or(&sanitized_path);
    let mut out = format!(
        "# {title}\n\n**Type:** Document\n**Format:** {}\n**Source:** {sanitized_path}\n",
        doc.format
    );
    if !doc.warnings.is_empty() {
        out.push_str("\n**Warnings:**\n");
        for warning in &doc.warnings {
            let clean = sanitize_inline_text(warning);
            if !clean.is_empty() {
                out.push_str(&format!("- {clean}\n"));
            }
        }
    }
    out.push_str("\n---\n\n");
    out.push_str(doc.markdown.trim_end());
    out.push('\n');
    out
}

/// Published supported-file list for `GET /app/devices/ingest/folder/supported`.
#[must_use]
pub fn supported_payload() -> Value {
    let mut document_extensions: Vec<&'static str> = vec!["pdf"];
    document_extensions.extend_from_slice(solstone_core_doc_extract::SUPPORTED_EXTENSIONS);
    document_extensions.extend_from_slice(&["md", "markdown", "txt", "log"]);
    json!({
        "version": 1,
        "ruleset_version": triage::RULESET_VERSION,
        "window_seconds": FOLDER_WINDOW_SECONDS,
        "max_file_bytes": solstone_core_ingest_contract::MAX_PART_BYTES,
        "max_note_bytes": MAX_NOTE_BYTES,
        "max_image_pixels": MAX_SCREENSHOT_PIXELS,
        "document_revision_cooldown_seconds": DOCUMENT_REVISION_COOLDOWN_SECONDS,
        "kinds": {
            "notes": {
                "extensions": ["md", "markdown", "txt", "log"],
                "mode": "first_sight_and_net_change"
            },
            "documents": {
                "extensions": document_extensions,
                "mode": "each_revision",
                "thresholds": {
                    "structured_prose_min_words": 1500,
                    "structured_prose_min_heading_levels": 2,
                    "long_prose_min_words": 5000
                }
            },
            "transcripts": {
                "extensions": ["vtt", "srt", "md", "markdown", "txt", "log", "json", "csv", "tsv", "html"],
                "mode": "each_revision"
            },
            "screenshots": {
                "extensions": ["png", "jpg", "jpeg", "webp"],
                "convert_to_png_on_device": ["heic", "heif", "tif", "tiff", "gif", "bmp"],
                "mode": "once"
            },
            "photos": {
                "extensions": ["png", "jpg", "jpeg", "webp"],
                "convert_to_png_on_device": ["heic", "heif", "tif", "tiff", "gif", "bmp"],
                "mode": "once"
            },
            "other": {
                "extensions": [],
                "mode": "metadata_only"
            }
        },
        "activity_only": {
            "model_passes": 0
        }
    })
}

/// `GET /app/devices/ingest/folder/supported`
pub(crate) async fn folder_supported(
    Extension(basis): Extension<AccessBasis>,
    headers: HeaderMap,
) -> Response {
    if let Err((code, status, detail)) = validate_access(&basis) {
        return refusal(code, status, detail);
    }
    if let Err((code, status, detail)) = validate_protocol(&headers) {
        return refusal(code, status, detail);
    }
    Json(supported_payload()).into_response()
}

/// `GET /app/devices/ingest/folder/facets`
pub(crate) async fn folder_facets(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
) -> Response {
    if let Err((code, status, detail)) = validate_access(&basis) {
        return refusal(code, status, detail);
    }
    if let Err((code, status, detail)) = validate_protocol(&headers) {
        return refusal(code, status, detail);
    }
    spawn_blocking_response(
        OwnerReadRole::DeviceIngestSegments,
        move || match read_journal_facets(&state.journal_root) {
            Ok(facets) => {
                let enabled: Vec<FacetItem> = facets.into_iter().filter(|f| !f.muted).collect();
                Json(json!({ "facets": enabled })).into_response()
            }
            Err(error) => {
                log::warn!("folder facets list unreadable: {error}");
                refusal(
                    ReasonCode::JournalReadFailed,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "cannot read facets",
                )
            }
        },
    )
    .await
}

#[derive(Debug, Deserialize)]
struct EstimateRequest {
    #[serde(default)]
    folder_id: Option<String>,
    items: Vec<EstimateItem>,
}

#[derive(Debug, Deserialize)]
struct EstimateItem {
    #[serde(default)]
    path: Option<String>,
    at: String,
    #[serde(default)]
    file_type: Option<String>,
    #[serde(default)]
    kind_hint: Option<String>,
    #[serde(default)]
    content_hash: Option<String>,
    #[serde(default)]
    has_content: bool,
}

/// `POST /app/devices/ingest/folder/estimate`
///
/// Compute an honest backfill preview estimate in solstone units (`items`,
/// `segments`, `days`, `thoughts`, never money). Activity-only windows cost
/// zero thoughts; content windows count `sense`/`sense_static` plus vision
/// passes for screenshots and photos.
pub(crate) async fn folder_estimate(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err((code, status, detail)) = validate_access(&basis) {
        return refusal(code, status, detail);
    }
    if let Err((code, status, detail)) = validate_protocol(&headers) {
        return refusal(code, status, detail);
    }
    let request: EstimateRequest = match serde_json::from_slice(&body) {
        Ok(req) => req,
        Err(_) => {
            return refusal(
                ReasonCode::FolderInvalid,
                StatusCode::BAD_REQUEST,
                "estimate body must be valid JSON with an items array",
            );
        }
    };
    if request.items.len() > MAX_ESTIMATE_ITEMS {
        return refusal(
            ReasonCode::FolderInvalid,
            StatusCode::BAD_REQUEST,
            format!("estimate accepts at most {MAX_ESTIMATE_ITEMS} items"),
        );
    }
    if let Some(id) = &request.folder_id
        && !is_valid_folder_id(id)
    {
        return refusal(
            ReasonCode::FolderInvalid,
            StatusCode::BAD_REQUEST,
            "folder_id is invalid",
        );
    }
    spawn_blocking_response(
        OwnerReadRole::DeviceIngestSegments,
        move || match compute_estimate(&state.journal_root, request) {
            Ok(value) => Json(value).into_response(),
            Err((code, status, detail)) => refusal(code, status, detail),
        },
    )
    .await
}

fn compute_estimate(
    journal: &Path,
    request: EstimateRequest,
) -> Result<Value, (ReasonCode, StatusCode, String)> {
    let mut items = 0usize;
    let mut content_items = 0usize;
    let mut activity_only_items = 0usize;
    let mut already_in_journal = 0usize;
    let mut all_segments: BTreeSet<(String, String)> = BTreeSet::new();
    let mut content_segments: BTreeSet<(String, String)> = BTreeSet::new();
    let mut days: BTreeSet<String> = BTreeSet::new();
    let mut vision_passes: usize = 0;

    let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::from([
        ("notes", 0),
        ("documents", 0),
        ("transcripts", 0),
        ("screenshots", 0),
        ("photos", 0),
        ("activity_only", 0),
    ]);

    let erasure_read_error = |_| {
        (
            ReasonCode::JournalReadFailed,
            StatusCode::SERVICE_UNAVAILABLE,
            "cannot read erased folder versions".to_owned(),
        )
    };
    let erased = ErasedVersions::open(journal).map_err(erasure_read_error)?;
    for (idx, item) in request.items.iter().enumerate() {
        let at = solstone_core_time::parse_rfc3339(&item.at).map_err(|_| {
            (
                ReasonCode::FolderInvalid,
                StatusCode::BAD_REQUEST,
                format!("items[{idx}].at must be RFC 3339 with an offset"),
            )
        })?;
        let kind_bucket = classify_estimate_kind(item);

        if let Some(hash) = item.content_hash.as_deref()
            && erased.contains(hash).map_err(erasure_read_error)?
        {
            already_in_journal += 1;
            continue;
        }
        // If folder_id and content_hash were provided, check whether this item
        // is already recorded in the folder's received ledger. Unhinted
        // ambiguous structured text files (.csv/.tsv/.html/.htm) can land in
        // either "documents" or "transcripts" depending on content signatures,
        // so check both buckets.
        if let (Some(folder_id), Some(hash)) =
            (request.folder_id.as_deref(), item.content_hash.as_deref())
        {
            let check_keys: Vec<String> = match kind_bucket {
                "screenshots" | "photos" => vec![once_content_key(kind_bucket, hash)],
                "documents" | "transcripts" => {
                    if let Some(p) = item.path.as_deref() {
                        if item.kind_hint.is_none() && is_ambiguous_structured_ext(item) {
                            vec![
                                revision_content_key("documents", p, hash),
                                revision_content_key("transcripts", p, hash),
                            ]
                        } else {
                            vec![revision_content_key(kind_bucket, p, hash)]
                        }
                    } else {
                        Vec::new()
                    }
                }
                _ => Vec::new(),
            };
            let mut found = false;
            for key in check_keys {
                match lookup_received(journal, folder_id, &key) {
                    Ok(Some(_)) => {
                        found = true;
                        break;
                    }
                    Ok(None) => {}
                    Err(_) => {
                        return Err((
                            ReasonCode::JournalReadFailed,
                            StatusCode::SERVICE_UNAVAILABLE,
                            "cannot read what this folder has received; try again".to_owned(),
                        ));
                    }
                }
            }
            if found {
                already_in_journal += 1;
                continue;
            }
        }

        let local = at.datetime();
        let day = solstone_core_time::day_key(local.date());
        let secs =
            (local.hour() as u32) * 3600 + (local.minute() as u32) * 60 + (local.second() as u32);
        let slot = (secs / FOLDER_WINDOW_SECONDS) * FOLDER_WINDOW_SECONDS;
        let seg = format!(
            "{:02}{:02}{:02}_{FOLDER_WINDOW_SECONDS}",
            slot / 3600,
            (slot % 3600) / 60,
            slot % 60
        );

        items += 1;
        days.insert(day.clone());
        all_segments.insert((day.clone(), seg.clone()));
        *by_kind.entry(kind_bucket).or_insert(0) += 1;

        if kind_bucket == "activity_only" {
            activity_only_items += 1;
        } else {
            content_items += 1;
            content_segments.insert((day, seg));
            if matches!(kind_bucket, "screenshots" | "photos") {
                vision_passes += 1;
            }
        }
    }

    let total_segments = all_segments.len();
    let c_segments = content_segments.len();
    let activity_only_segments = total_segments.saturating_sub(c_segments);
    // ~1.1 thoughts per content segment (`sense`/`sense_static` + daily rollup)
    // plus one vision pass per screenshot or photo; zero for activity-only.
    let sense_thoughts = if c_segments == 0 {
        0
    } else {
        (c_segments * 11 + 5) / 10
    };
    let thoughts = sense_thoughts + vision_passes;

    let backfill_paused = solstone_core_journal_config::read_journal_config(journal)
        .ok()
        .and_then(|read| {
            read.config
                .as_ref()
                .and_then(|cfg| cfg.get("processing"))
                .and_then(|p| p.get("backfill_paused"))
                .and_then(Value::as_bool)
        })
        .unwrap_or(false);

    Ok(json!({
        "items": items,
        "content_items": content_items,
        "activity_only_items": activity_only_items,
        "already_in_journal": already_in_journal,
        "segments": total_segments,
        "content_segments": c_segments,
        "activity_only_segments": activity_only_segments,
        "days": days.len(),
        "thoughts": thoughts,
        "counts_by_kind": by_kind,
        "backfill_paused": backfill_paused,
    }))
}

fn estimate_item_ext(item: &EstimateItem) -> String {
    item.file_type
        .as_deref()
        .or_else(|| {
            item.path
                .as_deref()
                .and_then(|p| Path::new(p).extension().and_then(|e| e.to_str()))
        })
        .map(str::to_ascii_lowercase)
        .unwrap_or_default()
}

fn is_ambiguous_structured_ext(item: &EstimateItem) -> bool {
    matches!(
        estimate_item_ext(item).as_str(),
        "csv" | "tsv" | "html" | "htm"
    )
}

fn classify_estimate_kind(item: &EstimateItem) -> &'static str {
    if !item.has_content {
        return "activity_only";
    }
    if let Some(hint) = item.kind_hint.as_deref() {
        match hint {
            "notes" => return "notes",
            "documents" => return "documents",
            "transcripts" => return "transcripts",
            "screenshots" | "screen_text" => return "screenshots",
            "photos" => return "photos",
            _ => {}
        }
    }
    let ext = estimate_item_ext(item);
    match ext.as_str() {
        "pdf" => "documents",
        other if solstone_core_doc_extract::is_unambiguous_document_extension(other) => "documents",
        "md" | "markdown" | "txt" | "log" => "notes",
        "png" | "jpg" | "jpeg" | "webp" | "heic" | "heif" | "tif" | "tiff" | "gif" | "bmp" => {
            "photos"
        }
        "vtt" | "srt" | "json" | "csv" | "tsv" | "html" | "htm" => "transcripts",
        _ => "activity_only",
    }
}

/// Synced folders grouped by device `cid` → `folder_id` → `last_synced_at`,
/// used by `known_sources` so `/app/network/api/sources` joins observed folder
/// history with declared `("folder", Some(folder_id))` entries.
pub(crate) fn synced_folders(
    journal: &Path,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, String> {
    let root = journal.join(STATE_DIR);
    let entries = match std::fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error.to_string()),
    };
    let mut folders = BTreeMap::<String, BTreeMap<String, String>>::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        if entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with('.'))
        {
            continue;
        }
        let Some(held) = read_json_optional::<FolderState>(&entry.path().join("folder.json"))
            .map_err(|error| error.to_string())?
        else {
            continue;
        };
        for (device, last_synced_at) in &held.devices {
            if let Ok(ts) = last_synced_at.parse::<jiff::Timestamp>() {
                let per_device = folders.entry(device.clone()).or_default();
                let replace = per_device
                    .get(&held.id)
                    .and_then(|old| old.parse::<jiff::Timestamp>().ok())
                    .is_none_or(|old| ts > old);
                if replace {
                    per_device.insert(held.id.clone(), last_synced_at.clone());
                }
            }
        }
    }
    Ok(folders)
}

/// List all persisted watched folders on this journal, sorted by folder name.
pub fn list_synced_folders(journal: &Path) -> io::Result<Vec<FolderState>> {
    let root = journal.join(STATE_DIR);
    let entries = match std::fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut rows = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with('.'))
        {
            continue;
        }
        if let Some(held) = read_json_optional::<FolderState>(&entry.path().join("folder.json"))? {
            rows.push(held);
        }
    }
    rows.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(rows)
}

#[cfg(test)]
#[path = "folder_tests.rs"]
mod tests;
