// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Receipt of library stills and the matching media Sense operation.
use std::fs;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};

use crate::holding::{
    CopyAssetLookup, WantedAssetStatus, WantedStateFile, device_access_attention_blocks,
    load_wanted_state, lock_holding, lookup_asset_for_copy_with_alias, receipt_allowed_for_device,
    save_wanted_state,
};
use crate::keep::{
    CopyIngestOutcome, CopyMetadataOverride, read_device_name, update_device_last_upload,
    validate_jpeg,
};
use crate::received::{PhotoReceipt, id_hash, lookup_received};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, metadata::Orientation};
use jiff::{SignedDuration, Timestamp, civil::DateTime, tz::TimeZone};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use solstone_core_callosum::{
    DeviceIngestEvent, DurableEvent, FileDescriptor, append_durable_event,
};
use solstone_core_format::content::{
    LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ as READING, LIBRARY_PHOTO_RESULT,
};
use solstone_core_format::photo_collection::{
    DeliveryMode, DigestEvidence, DigestTrust, IdentityResolutionState, ORIGINAL_MAX_BYTES,
    OriginalDigest, OriginalDigestTrust, PIXEL_RECEIPT_ACK_KIND, PREVIEW_512_MAX_BYTES,
    PREVIEW_512_MAX_EDGE, PhotoCollectionRef, PhotoSegmentCoordinate, PixelReceiptAck,
    PixelReceiptClientClass, RenditionIdentity, RenditionKind, TypedDigest, is_sha256_hex,
};
use solstone_core_import_sources::image::PhotoVisionOutcome;
use solstone_core_journal_io::locking::LockOptions;
use solstone_core_journal_io::{
    AtomicWriteOptions, atomic_replace, create_directory_with_mode, entry,
};
use solstone_core_segment::photo_observation::{
    PhotoTimeProvenance, find_photo_original_name, is_library_photo_original_filename,
    is_safe_photo_selector, library_photo_is_private,
};
use solstone_core_segment::photo_receipt::{
    FolderEventLink, JournalPhotoReceiptStore, PHOTO_RECEIPT_SCHEMA_V1, PhotoReceiptError,
    PhotoReceiptLookup, PhotoReceiptMatch, PhotoReceiptOutcome, PhotoReceiptRecord,
    PhotoReceiptRequest, PhotoReceiptStore, PhotoSourceRef, ReceiptAliasKey, ReceiptMatchKind,
    collection_ref_hash,
};
use solstone_core_segment::{PHOTOS_SOURCE, SegmentDir};

mod corroboration;
mod sense;
#[cfg(test)]
pub(crate) use sense::{
    STOP_AFTER_RESULT, STOP_BEFORE_RESULT, process_with, restore_direct_preview,
};
pub use sense::{
    process_raw_photo, process_raw_photo_batch, process_raw_photo_batch_with,
    process_raw_photo_batch_with_admission, process_raw_photo_with,
};

const FILE_MODE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };
const MAX_JPEG_BYTES: u64 = PREVIEW_512_MAX_BYTES;
const MAX_ORIGINAL_PIXELS: u64 = 100_000_000;
const DERIVED_PREVIEW_JPEG_QUALITY: u8 = 85;
const PHOTO_ORIGINAL_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "gif"];

pub(super) use solstone_core_import_sources::image::pending::CollectionInputSource;

/// Request to receive one selected photo copy or original from a watched folder
/// or scoped library into the shared `photos` stream and [`PhotoReceiptStore`].
#[derive(Clone, Debug)]
pub struct CollectionCopyRequest<'a> {
    pub collection: &'a PhotoCollectionRef,
    pub submitter_cid: &'a str,
    pub device_name: Option<&'a str>,
    pub candidate_id: &'a str,
    pub submitter_local_id: Option<&'a str>,
    pub cloud_id: Option<&'a str>,
    pub wanted_revision: Option<&'a str>,
    pub delivery_mode: DeliveryMode,
    pub rendition: RenditionIdentity,
    /// Optional sender-reported original SHA-256 (advisory only; never trusted
    /// for cross-source suppression unless verified over original bytes).
    pub sender_original_sha256: Option<&'a str>,
    pub facet: Option<&'a str>,
    pub folder_event_link: Option<FolderEventLink>,
    pub conditional_face_check: bool,
    pub bytes: &'a [u8],
    pub submitted_filename: &'a str,
}

/// Capture and presentation metadata resolved by the collection coordinator
/// before calling [`receive_collection_photo`].
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CollectionPhotoMetadata {
    pub captured_at: Option<String>,
    pub local_iso: Option<String>,
    pub timezone: Option<String>,
    pub time_provenance: Option<PhotoTimeProvenance>,
    pub caption: Option<String>,
    pub original_filename: Option<String>,
    pub camera: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub horizontal_accuracy_m: Option<f64>,
}

/// Structured result of [`receive_collection_photo`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CollectionPhotoReceiptOutcome {
    /// Newly received into a fresh `photos` segment; pending Sense processing.
    Received {
        coordinate: PhotoSegmentCoordinate,
        receipt_id: String,
        digests: DigestEvidence,
        rendition: RenditionIdentity,
        duplicate: bool,
        linked_existing: bool,
        written_filename: String,
    },
    /// Already received or linked onto an existing live observation (one retained
    /// rendition, zero second processing job).
    AlreadyReceived {
        coordinate: PhotoSegmentCoordinate,
        receipt_id: Option<String>,
        digests: DigestEvidence,
        rendition: RenditionIdentity,
        linked_existing: bool,
    },
    /// Suppressed because the owner trashed/erased a proven alias or
    /// journal-verified original copy.
    SuppressedByOwner {
        coordinate: PhotoSegmentCoordinate,
        match_kind: ReceiptMatchKind,
        digests: DigestEvidence,
    },
}

impl CollectionPhotoReceiptOutcome {
    /// Build a contract-valid [`PixelReceiptAck`] for this outcome.
    #[must_use]
    pub fn to_pixel_receipt_ack(
        &self,
        collection: PhotoCollectionRef,
        candidate_id: &str,
        wanted_revision: &str,
        fallback_rendition: &RenditionIdentity,
    ) -> PixelReceiptAck {
        match self {
            Self::Received {
                coordinate,
                receipt_id,
                digests,
                rendition,
                ..
            } => PixelReceiptAck {
                ack_kind: PIXEL_RECEIPT_ACK_KIND.to_owned(),
                collection,
                candidate_id: candidate_id.to_owned(),
                wanted_revision: wanted_revision.to_owned(),
                rendition: rendition.clone(),
                receipt_id: Some(receipt_id.clone()),
                coordinate: Some(coordinate.clone()),
                digests: Some(digests.clone()),
                client_class: PixelReceiptClientClass::Delivered,
            },
            Self::AlreadyReceived {
                coordinate,
                receipt_id,
                digests,
                rendition,
                ..
            } => PixelReceiptAck {
                ack_kind: PIXEL_RECEIPT_ACK_KIND.to_owned(),
                collection,
                candidate_id: candidate_id.to_owned(),
                wanted_revision: wanted_revision.to_owned(),
                rendition: rendition.clone(),
                receipt_id: receipt_id.clone(),
                coordinate: Some(coordinate.clone()),
                digests: Some(digests.clone()),
                client_class: PixelReceiptClientClass::Delivered,
            },
            Self::SuppressedByOwner {
                coordinate,
                digests,
                ..
            } => PixelReceiptAck {
                ack_kind: PIXEL_RECEIPT_ACK_KIND.to_owned(),
                collection,
                candidate_id: candidate_id.to_owned(),
                wanted_revision: wanted_revision.to_owned(),
                rendition: fallback_rendition.clone(),
                receipt_id: None,
                coordinate: Some(coordinate.clone()),
                digests: Some(digests.clone()),
                client_class: PixelReceiptClientClass::NotWanted,
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
struct SavedRead {
    reading: PhotoVisionOutcome,
    publishing: bool,
}

/// Why a library photo copy was not taken in.
#[derive(Debug)]
pub enum PhotoCopyError {
    /// The uploaded JPEG is not an acceptable reduced copy.
    Invalid(String),
    /// The journal has settled that it does not want this photo.
    NotWanted(String),
    /// The journal has not settled what it wants yet; send the copy again later.
    SelectionPending(String),
    /// The copy could not be saved now (lock timeout or I/O); send it again later.
    Retry(String),
}
impl std::fmt::Display for PhotoCopyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) | Self::NotWanted(s) | Self::SelectionPending(s) | Self::Retry(s) => {
                f.write_str(s)
            }
        }
    }
}
impl std::error::Error for PhotoCopyError {}
impl From<String> for PhotoCopyError {
    fn from(detail: String) -> Self {
        Self::Retry(detail)
    }
}
impl From<&str> for PhotoCopyError {
    fn from(detail: &str) -> Self {
        Self::Retry(detail.into())
    }
}

use solstone_core_import_sources::image::pending::Disposition;
type Input = solstone_core_import_sources::image::pending::Input<PhotoReceipt>;

fn write_json<T: Serialize>(dir: &Path, name: &str, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    atomic_replace(dir.join(name), &bytes, FILE_MODE).map_err(|e| e.to_string())
}

fn kept_selector_for_dir(dir: &Path) -> String {
    solstone_core_segment::photo_observation::read_photo_observation(dir)
        .map(|obs| obs.source.artifact_selector)
        .filter(|sel| is_safe_photo_selector(sel))
        .or_else(|| {
            find_photo_original_name(dir).filter(|name| {
                !name.starts_with("original.screenshot.") && name != "image_source.json"
            })
        })
        .unwrap_or_else(|| "original.jpg".to_owned())
}

fn write_result(dir: &Path, input: &Input, result: &Disposition) -> Result<(), String> {
    let mut proof = serde_json::to_value(result).map_err(|e| e.to_string())?;
    // The standard device_ingest contains the fingerprint. Its receipt instant
    // plus the segment binds even a negative verdict without retaining metadata.
    proof["receipt_id"] = serde_json::json!(input.receipt.receipt_id);
    // An archive can omit the event while the raw input is still being cleaned
    // up. Its original sending-device identity is needed to repair that event.
    proof["ingest_cid"] = serde_json::Value::String(input.cid.clone());
    if input.cloud_peer_supply {
        proof["cloud_peer_supply"] = serde_json::Value::Bool(true);
    }
    if matches!(result, Disposition::Kept { .. }) {
        let selector = kept_selector_for_dir(dir);
        let stamp = crate::holding::file_fingerprint(&dir.join(&selector))
            .map_err(|e| e.to_string())?
            .ok_or("missing kept pixels")?;
        proof["artifact_selector"] = serde_json::Value::String(selector);
        proof["original_file"] = serde_json::to_value(stamp).map_err(|e| e.to_string())?;
    }
    proof["input_received_at"] = serde_json::Value::String(input.receipt.received_at.clone());
    write_json(dir, LIBRARY_PHOTO_RESULT, &proof)
}

fn read_json<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<Option<T>, String> {
    match fs::read(dir.join(name)) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| format!("invalid {name}: {e}")),
        // A regular file can occupy a lost segment coordinate after restore.
        // It cannot contain the requested sidecar.
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(e) => Err(e.to_string()),
    }
}

fn segment_dir(journal: &Path, receipt: &PhotoReceipt) -> Result<PathBuf, String> {
    if receipt.stream != PHOTOS_SOURCE {
        return Err("unexpected photo stream".into());
    }
    SegmentDir::resolve(journal, &receipt.day, &receipt.segment, PHOTOS_SOURCE)
        .map(|dir| dir.path().to_owned())
        .map_err(|e| e.to_string())
}

fn eligible_directory(dir: &Path) -> bool {
    dir.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|s| !s.starts_with('.'))
        && dir.is_dir()
        && matches!(
            solstone_core_segment::owner_deletion_state(dir),
            Ok(solstone_core_segment::OwnerDeletionState::Live)
        )
}

pub(crate) fn listed_photo_dir(dir: &Path) -> bool {
    eligible_directory(dir)
        && !library_photo_is_private(dir)
        && (find_photo_original_name(dir).is_some() || dir.join("photo_observation.json").is_file())
}

// Normal wanted scans compare the committed file stamp, without reading JPEG
// contents. A changed or restored file is hashed once per observed stamp.
type RecheckedOriginals =
    std::collections::HashMap<PathBuf, (crate::holding::FileFingerprint, String, bool)>;
static RECHECKED_ORIGINALS: std::sync::LazyLock<std::sync::Mutex<RecheckedOriginals>> =
    std::sync::LazyLock::new(Default::default);

fn kept_pixels_match(
    pixel: &Path,
    proof: &serde_json::Value,
    receipt: &PhotoReceipt,
    force: bool,
) -> Result<bool, String> {
    let Some(stamp) = crate::holding::file_fingerprint(pixel).map_err(|e| e.to_string())? else {
        return Ok(false);
    };
    if receipt.source_bytes.is_some_and(|len| len != stamp.len) {
        return Ok(false);
    }
    let Some(expected) = receipt.source_sha256.as_deref() else {
        return Ok(false);
    };
    let original =
        serde_json::from_value::<crate::holding::FileFingerprint>(proof["original_file"].clone())
            .ok();
    if !force {
        if let Some((cached, sha, valid)) = RECHECKED_ORIGINALS
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(pixel)
            && *cached == stamp
            && sha == expected
        {
            return Ok(*valid);
        }
        if original == Some(stamp) {
            return Ok(true);
        }
    }
    let valid = format!(
        "{:x}",
        Sha256::digest(fs::read(pixel).map_err(|e| e.to_string())?)
    ) == expected;
    let mut cache = RECHECKED_ORIGINALS
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    if valid && original == Some(stamp) {
        cache.remove(pixel);
    } else {
        cache.insert(pixel.to_owned(), (stamp, expected.to_owned(), valid));
    }
    Ok(valid)
}

fn append_photo_ingest(
    dir: &Path,
    receipt: &PhotoReceipt,
    cid: &str,
    bytes: u64,
    sha256: &str,
) -> Result<(), String> {
    append_photo_ingest_files(
        dir,
        receipt,
        cid,
        vec![FileDescriptor {
            submitted: LIBRARY_PHOTO_RAW.into(),
            written: LIBRARY_PHOTO_RAW.into(),
            size: bytes,
            sha256: sha256.to_owned(),
            extra: Default::default(),
        }],
    )
}

fn append_photo_ingest_files(
    dir: &Path,
    receipt: &PhotoReceipt,
    cid: &str,
    files: Vec<FileDescriptor>,
) -> Result<(), String> {
    let ingest = DeviceIngestEvent {
        record_type: "device_ingest".into(),
        record_version: 1,
        outcome: "accepted".into(),
        protocol_version: 3,
        cid: cid.to_owned(),
        source: PHOTOS_SOURCE.into(),
        stream: PHOTOS_SOURCE.into(),
        day: receipt.day.clone(),
        segment: receipt.segment.clone(),
        meta: serde_json::Map::from_iter([(
            "receipt_id".to_owned(),
            serde_json::json!(receipt.receipt_id),
        )]),
        extra: Default::default(),
        files,
    };
    append_durable_event(dir, &DurableEvent::DeviceIngest(ingest)).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CustodyMode {
    /// Require an existing `library_photo_result.json`; use cached pixel checks.
    CachedStrict,
    /// Require an existing `library_photo_result.json`; re-hash pixels and verify events.
    VerifyStrict,
    /// Positive ledger keep: accept a finished keep whose result file is absent (read-only).
    CachedLedgerKeep,
    /// Positive ledger keep: re-hash pixels and rebuild an absent result file + missing event.
    VerifyAndRebuildLedgerKeep,
}

#[derive(Debug)]
pub(super) enum RebuildError {
    /// Permanent custody provenance conflict, malformed log/metadata, or missing `cid`.
    Provenance(String),
    /// Transient lock timeout or I/O error; must never settle a healthy observation.
    Transient(String),
}

impl RebuildError {
    pub(super) fn into_message(self) -> String {
        match self {
            Self::Provenance(msg) | Self::Transient(msg) => msg,
        }
    }
}

pub(super) enum RebuildOutcome {
    Rebuilt,
    AlreadyPresent(serde_json::Value),
    NotFinished,
}

pub(super) fn read_image_meta_optional(
    dir: &Path,
) -> Result<Option<serde_json::Map<String, serde_json::Value>>, RebuildError> {
    match fs::read(dir.join(solstone_core_format::content::IMAGE_META_FILENAME)) {
        Ok(bytes) => match serde_json::from_slice::<serde_json::Value>(&bytes) {
            Ok(serde_json::Value::Object(map)) => Ok(Some(map)),
            Ok(_) => Err(RebuildError::Provenance(
                "invalid image_meta.json: expected object".into(),
            )),
            Err(error) => Err(RebuildError::Provenance(format!(
                "invalid image_meta.json: {error}"
            ))),
        },
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(RebuildError::Transient(error.to_string())),
    }
}

fn read_json_typed<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<Option<T>, RebuildError> {
    match fs::read(dir.join(name)) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| RebuildError::Provenance(format!("invalid {name}: {e}"))),
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(e) => Err(RebuildError::Transient(e.to_string())),
    }
}

pub(super) fn matching_ingest_cid(
    dir: &Path,
    receipt: &PhotoReceipt,
) -> Result<Option<String>, RebuildError> {
    let events = solstone_core_callosum::read_device_ingest_events(dir)
        .map_err(|e| RebuildError::Transient(e.to_string()))?;
    if events.unparseable > 0 {
        return Err(RebuildError::Provenance(
            "photo custody event log is malformed".into(),
        ));
    }
    let mut matched_cid: Option<String> = None;
    for e in &events.records {
        let has_original_file = e
            .files
            .iter()
            .any(|f| is_library_photo_original_filename(&f.written));
        for f in &e.files {
            let is_primary = if has_original_file {
                is_library_photo_original_filename(&f.written)
            } else {
                f.written == LIBRARY_PHOTO_RAW
            };
            if !is_primary {
                continue;
            }
            if e.day != receipt.day
                || e.stream != receipt.stream
                || e.segment != receipt.segment
                || e.meta.get("receipt_id").and_then(|v| v.as_str())
                    != receipt.receipt_id.as_deref()
                || receipt.source_sha256.as_deref() != Some(f.sha256.as_str())
                || receipt.source_bytes.is_some_and(|n| n != f.size)
            {
                return Err(RebuildError::Provenance(
                    "photo custody event belongs to another revision".into(),
                ));
            }
            let cid = e.cid.trim();
            if cid.is_empty() {
                return Err(RebuildError::Provenance(
                    "missing photo sending-device provenance".into(),
                ));
            }
            if let Some(prev) = &matched_cid {
                if prev != cid {
                    return Err(RebuildError::Provenance(
                        "photo custody event has conflicting sending-device provenance".into(),
                    ));
                }
            } else {
                matched_cid = Some(cid.to_owned());
            }
        }
    }
    Ok(matched_cid)
}

fn has_ingest_event(dir: &Path, receipt: &PhotoReceipt) -> Result<bool, String> {
    matching_ingest_cid(dir, receipt)
        .map(|cid| cid.is_some())
        .map_err(RebuildError::into_message)
}

pub(super) fn finished_keep_matches(
    dir: &Path,
    receipt: &PhotoReceipt,
    force_hash: bool,
) -> Result<bool, String> {
    if receipt.receipt_id.is_none()
        || receipt.source_sha256.is_none()
        || receipt.source_bytes.is_none()
        || !solstone_core_segment::photo_observation::library_photo_processing_files_absent(dir)
    {
        return Ok(false);
    }
    let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(dir) else {
        return Ok(false);
    };
    if obs.source.day != receipt.day
        || obs.source.stream != receipt.stream
        || obs.source.segment != receipt.segment
        || !is_safe_photo_selector(&obs.source.artifact_selector)
        || obs.source.artifact_selector == "image_source.json"
        || obs.source.source_sha256 != receipt.source_sha256
    {
        return Ok(false);
    }
    kept_pixels_match(
        &dir.join(&obs.source.artifact_selector),
        &serde_json::Value::Null,
        receipt,
        force_hash,
    )
}

fn rebuilt_kept_disposition(
    obs: &solstone_core_segment::photo_observation::PhotoObservation,
) -> Disposition {
    use solstone_core_segment::photo_observation::{
        MAX_PHOTO_OBSERVATION_RETRIES, PhotoObservationState, photo_observation_retry_delay_secs,
    };
    let retry_vision = match obs.state {
        PhotoObservationState::ThinkingOff => true,
        PhotoObservationState::Pending | PhotoObservationState::TransientFailure => {
            obs.retry_count < MAX_PHOTO_OBSERVATION_RETRIES
        }
        PhotoObservationState::Ready | PhotoObservationState::AnalysisUnavailable => false,
    };
    let retry_after = retry_vision.then(|| {
        let delay = photo_observation_retry_delay_secs(obs.state, obs.retry_count);
        let base = obs
            .updated_at
            .parse::<Timestamp>()
            .map(|ts| ts.as_second())
            .unwrap_or_else(|_| Timestamp::now().as_second().saturating_sub(delay));
        base.saturating_add(delay)
    });
    Disposition::Kept {
        retry_after,
        retry_faces: false,
    }
}

// The ingest event names the sender of the pixels. For a cloud copy,
// only a matching device alias ties that sender to the scanner's local ID.
// Check the same evidence before and during repair of a missing result.
fn supplied_by_cloud_peer(
    journal: &Path,
    receipt: &PhotoReceipt,
    cid: &str,
    asset: &str,
    marked_peer: bool,
) -> Result<bool, RebuildError> {
    if receipt.receipt_id.is_none() {
        return Ok(marked_peer);
    }
    let scoped = ReceiptAliasKey::LibraryInventoryAsset {
        collection_id: solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
            .to_owned(),
        submitter_cid: cid.to_owned(),
        local_id: asset.to_owned(),
    };
    let store = JournalPhotoReceiptStore::new(journal);
    let coord = PhotoSegmentCoordinate {
        day: receipt.day.clone(),
        stream: receipt.stream.clone(),
        segment: receipt.segment.clone(),
    };
    // Every writer that adds a source reference also indexes the segment under
    // the same lock, so a schema 1 receipt without that entry has no evidence to
    // find. The store would read every receipt to say so, once for each photo.
    if receipt.schema <= PHOTO_RECEIPT_SCHEMA_V1
        && !store
            .has_segment_index(&coord)
            .map_err(|e| RebuildError::Transient(e.to_string()))?
    {
        return Ok(marked_peer);
    }
    let records = store
        .lookup_segment_receipts(&coord)
        .map_err(|e| RebuildError::Transient(e.to_string()))?;
    let scoped_hash = scoped.alias_key_hash();
    let refs = records
        .iter()
        .filter(|r| r.receipt_id == receipt.receipt_id)
        .flat_map(|r| &r.source_refs);
    if !refs.clone().any(|r| r.alias_namespace == "cloud") {
        return Ok(marked_peer);
    }
    if refs.clone().any(|r| r.alias_hash == scoped_hash) {
        return Ok(marked_peer);
    }
    // Learning a cloud ID after a local keep promotes both legacy aliases
    // without adding a device alias. Even a previous repair may have mistaken
    // that pair for a peer. Check the original keep before trusting that flag.
    if refs.clone().all(|r| {
        r.collection_hash.is_none() && matches!(r.alias_namespace.as_str(), "asset" | "cloud")
    }) {
        let bare = ReceiptAliasKey::LegacyLibraryAsset {
            local_id: asset.to_owned(),
        }
        .alias_key_hash();
        if refs.clone().any(|r| r.alias_hash == bare)
            && let Some(meta) = read_image_meta_optional(
                &segment_dir(journal, receipt).map_err(RebuildError::Provenance)?,
            )?
            && meta.get("asset_id").and_then(|v| v.as_str()) == Some(asset)
            && meta.get("device_cid").and_then(|v| v.as_str()) == Some(cid)
            && !meta.contains_key("cloud_id")
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn rebuild_kept_result_if_absent(
    journal: &Path,
    dir: &Path,
    receipt: &PhotoReceipt,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<RebuildOutcome, RebuildError> {
    let coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        dir,
        LockOptions::default(),
    )
    .map_err(|e| RebuildError::Transient(e.to_string()))?;
    if !eligible_directory(dir) || cancelled() {
        return Ok(RebuildOutcome::NotFinished);
    }
    if let Some(existing) = read_json_typed::<serde_json::Value>(dir, LIBRARY_PHOTO_RESULT)? {
        return Ok(RebuildOutcome::AlreadyPresent(existing));
    }
    if !finished_keep_matches(dir, receipt, true).map_err(RebuildError::Transient)? {
        return Ok(RebuildOutcome::NotFinished);
    }
    let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(dir) else {
        return Ok(RebuildOutcome::NotFinished);
    };
    let event_cid = matching_ingest_cid(dir, receipt)?;
    let cid = match &event_cid {
        Some(cid) => cid.clone(),
        None => match read_image_meta_optional(dir)? {
            Some(meta) => meta
                .get("device_cid")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .ok_or_else(|| {
                    RebuildError::Provenance("missing photo sending-device provenance".into())
                })?,
            None => {
                return Err(RebuildError::Provenance(
                    "missing photo sending-device provenance".into(),
                ));
            }
        },
    };
    let source_bytes = receipt
        .source_bytes
        .ok_or_else(|| RebuildError::Provenance("missing photo size".into()))?;
    let source_sha256 = receipt
        .source_sha256
        .as_deref()
        .ok_or_else(|| RebuildError::Provenance("missing photo fingerprint".into()))?;
    let selector = if is_safe_photo_selector(&obs.source.artifact_selector) {
        obs.source.artifact_selector.clone()
    } else {
        "original.jpg".to_owned()
    };
    let Some(stamp) = crate::holding::file_fingerprint(&dir.join(&selector))
        .map_err(|e| RebuildError::Transient(e.to_string()))?
    else {
        return Ok(RebuildOutcome::NotFinished);
    };
    let disposition = rebuilt_kept_disposition(&obs);
    let mut proof =
        serde_json::to_value(&disposition).map_err(|e| RebuildError::Transient(e.to_string()))?;
    proof["receipt_id"] = serde_json::json!(receipt.receipt_id);
    proof["ingest_cid"] = serde_json::Value::String(cid.clone());
    if let Some(asset) = obs.source.asset_id.as_deref()
        && supplied_by_cloud_peer(journal, receipt, &cid, asset, false)?
    {
        proof["cloud_peer_supply"] = serde_json::Value::Bool(true);
    }
    proof["artifact_selector"] = serde_json::Value::String(selector);
    proof["original_file"] =
        serde_json::to_value(stamp).map_err(|e| RebuildError::Transient(e.to_string()))?;
    proof["input_received_at"] = serde_json::Value::String(receipt.received_at.clone());
    if event_cid.is_none() {
        append_photo_ingest(dir, receipt, &cid, source_bytes, source_sha256)
            .map_err(RebuildError::Transient)?;
    }
    write_json(dir, LIBRARY_PHOTO_RESULT, &proof).map_err(RebuildError::Transient)?;
    sync_directory(dir).map_err(RebuildError::Transient)?;
    drop(coordinate);
    sync_segment_ancestors(journal, dir).map_err(RebuildError::Transient)?;
    Ok(RebuildOutcome::Rebuilt)
}

fn retire_missing_result_keep_locked(
    _coordinate: &solstone_core_segment::output_attempt::SegmentMutation,
    dir: &Path,
    receipt_id: Option<&str>,
) -> Result<(), String> {
    if !eligible_directory(dir)
        || !solstone_core_segment::photo_observation::library_photo_processing_files_absent(dir)
    {
        return Ok(());
    }
    let Ok(None) = read_json::<serde_json::Value>(dir, LIBRARY_PHOTO_RESULT) else {
        return Ok(());
    };
    let mut proof = serde_json::json!({ "status": "copy_unavailable" });
    if let Some(id) = receipt_id {
        proof["receipt_id"] = serde_json::Value::String(id.to_owned());
    }
    write_json(dir, LIBRARY_PHOTO_RESULT, &proof)?;
    sync_directory(dir)?;
    Ok(())
}

pub(super) fn retire_missing_result_keep(
    dir: &Path,
    receipt_id: Option<&str>,
) -> Result<(), String> {
    let coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    retire_missing_result_keep_locked(&coordinate, dir, receipt_id)
}

pub(crate) fn custody_present(
    journal: &Path,
    receipt: &PhotoReceipt,
    mode: CustodyMode,
) -> Result<bool, String> {
    let dir = segment_dir(journal, receipt)?;
    if !eligible_directory(&dir) {
        return Ok(false);
    }
    let proof = match read_json::<serde_json::Value>(&dir, LIBRARY_PHOTO_RESULT)? {
        Some(proof) => proof,
        None => match mode {
            CustodyMode::CachedStrict | CustodyMode::VerifyStrict => return Ok(false),
            CustodyMode::CachedLedgerKeep => return finished_keep_matches(&dir, receipt, false),
            CustodyMode::VerifyAndRebuildLedgerKeep => {
                match rebuild_kept_result_if_absent(journal, &dir, receipt, &|| false)
                    .map_err(RebuildError::into_message)?
                {
                    RebuildOutcome::Rebuilt => return Ok(true),
                    RebuildOutcome::AlreadyPresent(existing) => existing,
                    RebuildOutcome::NotFinished => return Ok(false),
                }
            }
        },
    };
    let verify_bytes = matches!(
        mode,
        CustodyMode::VerifyStrict | CustodyMode::VerifyAndRebuildLedgerKeep
    );
    match proof["status"].as_str() {
        Some("pending") => {
            let Some(input) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)? else {
                return Ok(false);
            };
            let pixel = dir.join(LIBRARY_PHOTO_RAW);
            let source_pixel = input.pixel_source_path(&dir);
            if input.needs_original
                || !input.receipt.same_receipt(receipt)
                || receipt.source_sha256.as_deref() != Some(input.expected_kept_sha256())
                || receipt
                    .source_bytes
                    .is_some_and(|n| n != input.expected_kept_bytes())
                || !pixel.is_file()
                || !source_pixel.is_file()
            {
                return Ok(false);
            }
            if verify_bytes {
                sense::verify_revision(&pixel, &input)?;
            }
        }
        Some("kept")
            if proof["receipt_id"].as_str() == receipt.receipt_id.as_deref()
                && receipt.receipt_id.is_some() =>
        {
            let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(&dir)
            else {
                return Ok(false);
            };
            if !is_safe_photo_selector(&obs.source.artifact_selector)
                || obs.source.artifact_selector == "image_source.json"
            {
                return Ok(false);
            }
            let pixel = dir.join(&obs.source.artifact_selector);
            if obs.source.source_sha256 != receipt.source_sha256
                || !kept_pixels_match(&pixel, &proof, receipt, verify_bytes)?
            {
                return Ok(false);
            }
        }
        Some("left_out")
            if matches!(mode, CustodyMode::CachedStrict | CustodyMode::VerifyStrict)
                && proof["receipt_id"].as_str() == receipt.receipt_id.as_deref()
                && receipt.receipt_id.is_some() => {}
        _ => return Ok(false),
    }
    if verify_bytes && !has_ingest_event(&dir, receipt)? {
        let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
            &dir,
            LockOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        if !eligible_directory(&dir)
            || !matches!(proof["status"].as_str(), Some("kept" | "left_out"))
            || read_json::<serde_json::Value>(&dir, LIBRARY_PHOTO_RESULT)?.as_ref() != Some(&proof)
        {
            return Err("photo custody event is missing or mismatched".into());
        }
        if !has_ingest_event(&dir, receipt)? {
            let cid = proof["ingest_cid"]
                .as_str()
                .ok_or("missing photo sending-device provenance")?;
            append_photo_ingest(
                &dir,
                receipt,
                cid,
                receipt.source_bytes.ok_or("missing photo size")?,
                receipt
                    .source_sha256
                    .as_deref()
                    .ok_or("missing photo fingerprint")?,
            )?;
            sync_directory(&dir)?;
        }
    }
    if verify_bytes {
        sync_segment_ancestors(journal, &dir)?;
    }
    Ok(true)
}
pub(crate) fn pending_pixels_missing(
    journal: &Path,
    dir: &Path,
    receipt_id: &str,
) -> Result<bool, String> {
    let Some(input) = read_json::<Input>(dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(false);
    };
    if input.receipt.receipt_id.as_deref() != Some(receipt_id) {
        return Ok(false);
    }
    if input.needs_original
        || !input
            .pixel_source_path(dir)
            .try_exists()
            .map_err(|e| e.to_string())?
    {
        return Ok(true);
    }
    Ok(!dir
        .join(LIBRARY_PHOTO_RAW)
        .try_exists()
        .map_err(|e| e.to_string())?
        && !has_explicit_import_attachment(journal, &input.receipt)?)
}
pub(crate) fn raw_committed(journal: &Path, receipt: &PhotoReceipt) -> bool {
    custody_present(journal, receipt, CustodyMode::CachedStrict).unwrap_or(false)
}
/// Stop listing a retained verdict whose kept contents were lost or damaged.
pub(crate) fn retire_unavailable_keep(
    journal: &Path,
    asset_id: &str,
    receipt: &PhotoReceipt,
) -> Result<(), String> {
    if receipt.receipt_id.is_none() || receipt.owner_suppressed {
        return Ok(());
    }
    let dir = segment_dir(journal, receipt)?;
    if !eligible_directory(&dir) {
        return Ok(());
    }
    let coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        &dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    // Retirement can change only a readable verdict tied to this receipt or a
    // missing-result directory positively owned by this receipt/asset.
    // A damaged marker already withholds the photo; preserve it for recovery.
    match read_json::<serde_json::Value>(&dir, LIBRARY_PHOTO_RESULT) {
        Ok(Some(mut proof)) => {
            if eligible_directory(&dir)
                && proof["status"] == "kept"
                && proof["receipt_id"].as_str() == receipt.receipt_id.as_deref()
                && !custody_present(journal, receipt, CustodyMode::CachedLedgerKeep)?
            {
                proof["status"] = serde_json::json!("copy_unavailable");
                proof
                    .as_object_mut()
                    .expect("kept disposition")
                    .remove("retry_after");
                write_json(&dir, LIBRARY_PHOTO_RESULT, &proof)?;
                crate::holding::invalidate_photos_dashboard_cache(journal);
            }
        }
        Ok(None) => {
            if !eligible_directory(&dir)
                || !solstone_core_segment::photo_observation::library_photo_processing_files_absent(
                    &dir,
                )
                || !(find_photo_original_name(&dir).is_some()
                    || dir
                        .join(solstone_core_format::content::PHOTO_OBSERVATION_FILENAME)
                        .is_file())
                || custody_present(journal, receipt, CustodyMode::CachedLedgerKeep)?
            {
                return Ok(());
            }
            let owned = match matching_ingest_cid(&dir, receipt) {
                Ok(Some(_)) => true,
                Ok(None) => {
                    let obs_matches =
                        solstone_core_segment::photo_observation::read_photo_observation(&dir)
                            .is_some_and(|obs| {
                                obs.source.day == receipt.day
                                    && obs.source.stream == PHOTOS_SOURCE
                                    && obs.source.segment == receipt.segment
                                    && obs.source.asset_id.as_deref() == Some(asset_id)
                            });
                    if !obs_matches {
                        false
                    } else {
                        match read_image_meta_optional(&dir) {
                            Ok(Some(meta)) => meta
                                .get("asset_id")
                                .is_none_or(|v| v.as_str() == Some(asset_id)),
                            Ok(None) => true,
                            Err(RebuildError::Provenance(_)) => false,
                            Err(RebuildError::Transient(e)) => return Err(e),
                        }
                    }
                }
                Err(RebuildError::Provenance(_)) => false,
                Err(RebuildError::Transient(e)) => return Err(e),
            };
            if owned {
                retire_missing_result_keep_locked(
                    &coordinate,
                    &dir,
                    receipt.receipt_id.as_deref(),
                )?;
                crate::holding::invalidate_photos_dashboard_cache(journal);
            }
        }
        Err(_) => {}
    }
    Ok(())
}
pub(crate) fn ledger_suppresses(journal: &Path, receipt: &PhotoReceipt) -> bool {
    if receipt.owner_suppressed {
        return true;
    }
    if receipt.stream != PHOTOS_SOURCE {
        return non_photos_stream_suppresses(
            journal,
            &receipt.day,
            &receipt.stream,
            &receipt.segment,
        );
    }
    receipt.receipt_id.is_none()
        || removed_by_owner(journal, receipt)
        || custody_present(journal, receipt, CustodyMode::CachedLedgerKeep).unwrap_or(false)
}

pub(crate) fn ledger_suppresses_record(journal: &Path, rec: &PhotoReceiptRecord) -> bool {
    if rec.owner_suppressed {
        return true;
    }
    if rec.stream != PHOTOS_SOURCE {
        return non_photos_stream_suppresses(journal, &rec.day, &rec.stream, &rec.segment);
    }
    let receipt = PhotoReceipt::from(rec);
    ledger_suppresses(journal, &receipt)
}

fn non_photos_stream_suppresses(journal: &Path, day: &str, stream: &str, segment: &str) -> bool {
    let Ok(resolved) = SegmentDir::resolve(journal, day, segment, stream) else {
        return false;
    };
    let dir = resolved.path();
    if !dir.is_dir() {
        return false;
    }
    match solstone_core_segment::owner_deletion_state(dir) {
        Ok(solstone_core_segment::OwnerDeletionState::Live) => {
            if solstone_core_segment::photo_observation::read_photo_observation(dir).is_some()
                || find_photo_original_name(dir).is_some()
            {
                return true;
            }
            // Legacy inline folder photo segments store `photo_<hash>.<ext>` files.
            fs::read_dir(dir).ok().is_some_and(|entries| {
                entries.flatten().any(|entry| {
                    entry.file_name().to_str().is_some_and(|name| {
                        let lower = name.to_ascii_lowercase();
                        lower.starts_with("photo_") && entry.path().is_file()
                    })
                })
            })
        }
        Ok(_) => true,
        Err(_) => false,
    }
}

pub(crate) fn removed_by_owner(journal: &Path, receipt: &PhotoReceipt) -> bool {
    segment_dir(journal, receipt).ok().is_none_or(|dir| {
        !matches!(
            solstone_core_segment::owner_deletion_state(&dir),
            Ok(solstone_core_segment::OwnerDeletionState::Live)
        )
    })
}
fn stage_path(dir: &Path, asset: &str) -> PathBuf {
    dir.with_file_name(format!(".library-photo-{}", id_hash("asset", asset)))
}

#[expect(
    clippy::disallowed_methods,
    reason = "system internal: release a processing-only file after committing its disposition"
)]
fn unlink(dir: &Path, name: &str) -> Result<(), String> {
    entry::remove_file(dir, name)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn sync_directory(dir: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        entry::sync_root(dir).map_err(|e| e.to_string())
    }
    // Windows has no documented directory-entry flush. Match journal-io's
    // directory-sync contract: verify the bound directory still exists.
    #[cfg(not(unix))]
    {
        if fs::symlink_metadata(dir)
            .map_err(|e| e.to_string())?
            .is_dir()
        {
            Ok(())
        } else {
            Err("expected photo directory".into())
        }
    }
}

fn sync_segment_ancestors(journal: &Path, dir: &Path) -> Result<(), String> {
    let root = journal.canonicalize().map_err(|e| e.to_string())?;
    let coordinate = dir.canonicalize().map_err(|e| e.to_string())?;
    if !coordinate.starts_with(&root) {
        return Err("photo stream is outside the journal".into());
    }
    for parent in coordinate.ancestors().skip(1) {
        if parent == root {
            return sync_directory(&root);
        }
        sync_directory(parent)?;
    }
    Err("photo stream is outside the journal".into())
}

fn unlink_pending_originals(dir: &Path) -> Result<(), String> {
    for ext in PHOTO_ORIGINAL_EXTENSIONS {
        unlink(dir, &format!("library_photo_original.{ext}"))?;
    }
    Ok(())
}

/// Only release artifacts owned by this unresolved photo.
fn cleanup_raw(dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Ok(());
    }
    unlink_pending_originals(dir)?;
    for name in [READING, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_INPUT] {
        unlink(dir, name)?;
    }
    sync_directory(dir)
}

fn rollback_publication(journal: &Path, dir: &Path, receipt: &PhotoReceipt) -> Result<(), String> {
    // This branch is possible only after the importer began materializing a
    // positive read in this newly allocated segment. Leave independent media.
    for ext in PHOTO_ORIGINAL_EXTENSIONS {
        let orig_name = format!("original.{ext}");
        unlink(dir, &orig_name)?;
        let crops = dir.join(format!(
            "{}-crops",
            solstone_core_entity::faceprints::accumulation::source_prefix(&orig_name)
        ));
        if crops.try_exists().map_err(|e| e.to_string())? {
            fs::remove_dir_all(crops).map_err(|e| e.to_string())?;
        }
    }
    for name in [
        "image_meta.json",
        "image_transcript.md",
        "photo_observation.json",
    ] {
        unlink(dir, name)?;
    }
    solstone_core_format::stored_markdown::remove_display_receipt(&dir.join("image_transcript.md"))
        .map_err(|e| e.to_string())?;
    let location = dir.join("location.jsonl");
    if let Ok(bytes) = fs::read(&location)
        && bytes
            .split(|c| *c == b'\n')
            .next()
            .and_then(|line| serde_json::from_slice::<serde_json::Value>(line).ok())
            .is_some_and(|h| h["source"] == "photo_exif")
    {
        unlink(dir, "location.jsonl")?;
    }
    solstone_core_entity::faceprints::remove_photo_rows(
        journal,
        &format!(
            "chronicle/{}/{}/{}",
            receipt.day, PHOTOS_SOURCE, receipt.segment
        ),
    )?;
    Ok(())
}

pub(crate) fn has_explicit_import_attachment(
    journal: &Path,
    receipt: &PhotoReceipt,
) -> Result<bool, String> {
    let coord = PhotoSegmentCoordinate {
        day: receipt.day.clone(),
        stream: receipt.stream.clone(),
        segment: receipt.segment.clone(),
    };
    direct_import_at(journal, &coord, receipt.receipt_id.as_deref())
}

fn direct_import_at(
    journal: &Path,
    coord: &PhotoSegmentCoordinate,
    receipt_id: Option<&str>,
) -> Result<bool, String> {
    let Some(id) = receipt_id else {
        return Ok(false);
    };
    let receipts = JournalPhotoReceiptStore::new(journal)
        .lookup_segment_receipts(coord)
        .map_err(|e| e.to_string())?;
    Ok(receipts.iter().any(|rec| {
        rec.receipt_id.as_deref() == Some(id)
            && !rec.owner_suppressed
            && rec
                .source_refs
                .iter()
                // Automatic selections carry a scoped import reference. Only
                // a direct attachment expresses a choice about this picture.
                .any(|sr| sr.alias_namespace == "import" && sr.collection_hash.is_none())
    }))
}

fn record_kept_receipt_atomic(
    journal: &Path,
    input: &Input,
) -> Result<PhotoReceiptOutcome, String> {
    let store = JournalPhotoReceiptStore::new(journal);
    let coord = PhotoSegmentCoordinate {
        day: input.receipt.day.clone(),
        stream: input.receipt.stream.clone(),
        segment: input.receipt.segment.clone(),
    };
    let req = if let Some(cs) = &input.collection_source {
        PhotoReceiptRequest {
            source_ref: PhotoSourceRef {
                alias: cs.primary_alias.clone(),
                collection: Some(cs.collection.clone()),
                coordinate: coord,
                facet: cs.facet.clone(),
                folder_event: None,
            },
            additional_aliases: cs.additional_aliases.clone(),
            received_at: input.receipt.received_at.clone(),
            receipt_id: input.receipt.receipt_id.clone(),
            rendition: cs.rendition.clone(),
            digests: cs.digests.clone(),
        }
    } else {
        let default_collection = PhotoCollectionRef::default_apple_library();
        let mut additional_aliases = Vec::new();
        if !input.cloud_peer_supply {
            additional_aliases.push(ReceiptAliasKey::LibraryInventoryAsset {
                collection_id:
                    solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                        .to_owned(),
                submitter_cid: input.cid.clone(),
                local_id: input.asset_id.clone(),
            });
            if let Some(local_id) = input
                .submitter_local_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != input.asset_id && !s.starts_with("cloud:"))
            {
                additional_aliases.push(ReceiptAliasKey::LibraryInventoryAsset {
                    collection_id:
                        solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                            .to_owned(),
                    submitter_cid: input.cid.clone(),
                    local_id: local_id.to_owned(),
                });
            }
        }
        if let Some(cid) = input
            .cloud_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            additional_aliases.push(ReceiptAliasKey::AppleCloud {
                cloud_id: cid.to_owned(),
            });
        }
        let preview_digest = input
            .receipt
            .source_sha256
            .as_ref()
            .filter(|s| is_sha256_hex(s))
            .map(|sha256| TypedDigest {
                sha256: sha256.clone(),
                bytes: input.receipt.source_bytes,
                trust: DigestTrust::JournalVerifiedPreview,
            });
        let resolution_state = if preview_digest.is_some() {
            IdentityResolutionState::UnresolvedPreviewOnly
        } else {
            IdentityResolutionState::ResolvedBySourceAlias
        };
        let original_digest = input
            .sender_original_sha256
            .as_ref()
            .filter(|s| is_sha256_hex(s))
            .map(|sha256| OriginalDigest {
                sha256: sha256.clone(),
                bytes: None,
                trust: OriginalDigestTrust::SenderReportedOriginal,
            });
        PhotoReceiptRequest {
            source_ref: PhotoSourceRef {
                alias: ReceiptAliasKey::LegacyLibraryAsset {
                    local_id: input.asset_id.clone(),
                },
                collection: Some(default_collection),
                coordinate: coord,
                facet: None,
                folder_event: None,
            },
            additional_aliases,
            received_at: input.receipt.received_at.clone(),
            receipt_id: input.receipt.receipt_id.clone(),
            rendition: RenditionIdentity {
                rendition_kind: RenditionKind::Preview,
                revision: None,
                edit_id: None,
                parent_original_sha256: None,
                transform_reason: None,
            },
            digests: DigestEvidence {
                original: original_digest,
                rendition: None,
                preview: preview_digest,
                resolution_state,
            },
        }
    };
    corroboration::record(
        journal,
        &store,
        &req,
        input.metadata.decision == Some(crate::types::DecisionKind::StageOthersFaceCheck),
    )
    .map_err(|e| e.to_string())
}

/// Cancel a pending collection-scoped raw photo revision (for example on folder
/// `turn_off`, candidate removal, or corrupt raw input) under `SegmentMutation`.
pub fn cancel_collection_revision(
    journal: &Path,
    coord: &PhotoSegmentCoordinate,
    receipt_id: &str,
    primary_alias: &ReceiptAliasKey,
    reason: &str,
) -> Result<(), String> {
    if coord.stream != PHOTOS_SOURCE {
        return Err("unexpected photo stream".into());
    }
    let resolved = SegmentDir::resolve(journal, &coord.day, &coord.segment, PHOTOS_SOURCE)
        .map_err(|e| e.to_string())?;
    let dir = resolved.path().to_owned();
    if !dir.try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        &dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    if !eligible_directory(&dir) {
        return Ok(());
    }
    let Some(input) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(());
    };
    let alias_matches = input
        .collection_source
        .as_ref()
        .is_some_and(|cs| cs.primary_alias == *primary_alias);
    if !alias_matches || input.receipt.receipt_id.as_deref() != Some(receipt_id) {
        return Ok(());
    }
    // The direct import took custody under this same segment lock.
    if matches!(reason, "selection_changed" | "source_off" | "copy_corrupt")
        && has_explicit_import_attachment(journal, &input.receipt)?
    {
        return Ok(());
    }
    match read_json::<Disposition>(&dir, LIBRARY_PHOTO_RESULT)? {
        Some(Disposition::Kept { .. })
            if custody_present(journal, &input.receipt, CustodyMode::CachedStrict)? =>
        {
            let _ = record_kept_receipt_atomic(journal, &input)?;
        }
        Some(Disposition::LeftOut { .. }) => {}
        _ => {
            if read_json::<SavedRead>(&dir, READING)?.is_some_and(|r| r.publishing) {
                rollback_publication(journal, &dir, &input.receipt)?;
            }
            let result = if matches!(reason, "copy_missing" | "copy_corrupt") {
                Disposition::CopyUnavailable
            } else {
                Disposition::LeftOut {
                    reason: reason.to_owned(),
                }
            };
            write_result(&dir, &input, &result)?;
        }
    }
    cleanup_raw(&dir)
}

/// Caller holds the Photos source lock. During removal of the source or
/// withdrawal of selection, clean only the accepted revision bound here.
pub(crate) fn cancel_revision(
    journal: &Path,
    asset: &str,
    receipt: &PhotoReceipt,
    reason: &str,
) -> Result<(), String> {
    let dir = segment_dir(journal, receipt)?;
    let stage = stage_path(&dir, asset);
    if stage.try_exists().map_err(|e| e.to_string())? {
        fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
    }
    // Restores can omit the entire stream holding this reservation. There is
    // no canonical file to undo and acquiring a segment lock requires a parent.
    if !dir.try_exists().map_err(|e| e.to_string())? {
        return Ok(());
    }
    let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        &dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    if !eligible_directory(&dir) {
        return Ok(());
    }
    let Some(input) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(());
    };
    if !input.receipt.same_receipt(receipt) || input.asset_id != asset {
        return Ok(());
    }
    match read_json::<Disposition>(&dir, LIBRARY_PHOTO_RESULT)? {
        Some(Disposition::Kept { .. })
            if custody_present(journal, receipt, CustodyMode::CachedStrict)? =>
        {
            let _ = record_kept_receipt_atomic(journal, &input)?;
        }
        Some(Disposition::LeftOut { .. }) => {}
        _ => {
            if read_json::<SavedRead>(&dir, READING)?.is_some_and(|r| r.publishing) {
                rollback_publication(journal, &dir, receipt)?;
            }
            let result = if matches!(reason, "copy_missing" | "copy_corrupt") {
                Disposition::CopyUnavailable
            } else {
                Disposition::LeftOut {
                    reason: reason.to_owned(),
                }
            };
            write_result(&dir, &input, &result)?;
        }
    }
    cleanup_raw(&dir)
}

pub(crate) fn reconcile_revision(
    journal: &Path,
    wanted: &mut WantedStateFile,
    asset: &str,
    state: &crate::holding::HoldingState,
) -> Result<(), String> {
    let Some(WantedAssetStatus::Received {
        receipt,
        bytes,
        conditional,
        ..
    }) = wanted.assets.get(asset).cloned()
    else {
        return Ok(());
    };
    let dir = segment_dir(journal, &receipt)?;
    let Some(mut input) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(());
    };
    if !input.receipt.same_receipt(&receipt) {
        // The previous reservation no longer owns this coordinate.
        wanted.remove(asset);
        return Ok(());
    }
    let current_pair = lookup_asset_for_copy_with_alias(
        journal,
        Some(&input.cid),
        &input.asset_id,
        input.cloud_id.as_deref(),
    )?;
    let resolved_canonical = current_pair
        .as_ref()
        .map(|(cid_id, _)| cid_id.as_str())
        .unwrap_or(asset);
    let current = current_pair.as_ref().map(|(_, m)| m.clone());
    let finished = read_json::<Disposition>(&dir, LIBRARY_PHOTO_RESULT)?;
    if let Some(result @ (Disposition::Kept { .. } | Disposition::LeftOut { .. })) = finished {
        // A scan can learn the cloud alias after the verdict and before the
        // ledger/wanted transaction. Finish that receipt with its current alias.
        if custody_present(journal, &receipt, CustodyMode::CachedStrict)? {
            if let Some(cloud) = current.as_ref().and_then(|m| m.cloud_id.clone()) {
                input.cloud_id = Some(cloud);
                write_json(&dir, LIBRARY_PHOTO_INPUT, &input)?;
            }
            match result {
                Disposition::Kept { .. } => {
                    let _ = record_kept_receipt_atomic(journal, &input)?;
                }
                Disposition::LeftOut { .. } => {
                    wanted.set(
                        asset.to_owned(),
                        WantedAssetStatus::Received {
                            receipt,
                            bytes,
                            conditional,
                            cloud_id: input.cloud_id,
                        },
                    );
                }
                _ => unreachable!(),
            }
        }
        return Ok(());
    }
    let permitted = current.as_ref().is_some_and(|m| {
        m.decision == input.metadata.decision
            && matches!(
                m.decision,
                Some(
                    crate::types::DecisionKind::Keep
                        | crate::types::DecisionKind::StageOthersFaceCheck
                )
            )
    });
    let unpaired_orphan = current.is_none()
        && crate::holding::is_unpaired_receipt_submitter(journal, state, &input.cid)
        && matches!(
            input.metadata.decision,
            Some(
                crate::types::DecisionKind::Keep | crate::types::DecisionKind::StageOthersFaceCheck
            )
        );
    if (!permitted && !unpaired_orphan)
        || (!unpaired_orphan
            && device_access_attention_blocks(journal, state, &input.cid, resolved_canonical))
    {
        cancel_revision(journal, asset, &receipt, "selection_changed")?;
        wanted.remove(asset);
        return Ok(());
    }
    if unpaired_orphan {
        // The submitting device already received durable custody before unpairing and
        // no remaining device owns this asset. Preserve it unless a shared cloud alias
        // has already been received.
        if let Some(ref cloud) = input.cloud_id {
            let already = crate::received::lookup_cloud_only(journal, cloud)
                .map_err(|e| e.to_string())?
                .is_some_and(|other| !other.same_receipt(&receipt))
                || matches!(wanted.status(asset, Some(cloud)), Some(WantedAssetStatus::Received { receipt: owner, .. }) if !owner.same_receipt(&receipt) && owner.received_at <= receipt.received_at);
            if already {
                cancel_revision(journal, asset, &receipt, "duplicate")?;
                wanted.remove(asset);
            }
        }
        return Ok(());
    }
    let current = current.expect("selected asset has metadata");
    let cloud = current.cloud_id.clone().or_else(|| input.cloud_id.clone());
    if let Some(ref cloud) = cloud {
        let already = crate::received::lookup_received_for_device(
            journal,
            &input.cid,
            asset,
            input.submitter_local_id.as_deref(),
            Some(cloud),
            state.had_unpaired_scanner,
        )
        .map_err(|e| e.to_string())?
        .is_some_and(|other| !other.same_receipt(&receipt))
            || (resolved_canonical != asset
                && crate::received::lookup_received_for_device(
                    journal,
                    &input.cid,
                    resolved_canonical,
                    input.submitter_local_id.as_deref(),
                    Some(cloud),
                    state.had_unpaired_scanner,
                )
                .map_err(|e| e.to_string())?
                .is_some_and(|other| !other.same_receipt(&receipt)))
            || matches!(wanted.status(asset,Some(cloud)),Some(WantedAssetStatus::Received{receipt:owner,..}) if !owner.same_receipt(&receipt) && owner.received_at<=receipt.received_at);
        if already {
            cancel_revision(journal, asset, &receipt, "duplicate")?;
            wanted.remove(asset);
            return Ok(());
        }
    }
    if input.metadata != current || input.cloud_id != cloud {
        let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
            &dir,
            LockOptions::default(),
        )
        .map_err(|e| e.to_string())?;
        if !eligible_directory(&dir) {
            return Ok(());
        }
        let mut old = input.metadata.clone();
        old.cloud_id = current.cloud_id.clone();
        if old != current {
            if read_json::<SavedRead>(&dir, READING)?.is_some_and(|r| r.publishing) {
                rollback_publication(journal, &dir, &receipt)?;
            }
            unlink(&dir, READING)?;
            input.overrides = None;
        }
        input.metadata = current;
        input.cloud_id = cloud.clone();
        write_json(&dir, LIBRARY_PHOTO_INPUT, &input)?;
    }
    wanted.set(
        asset.to_owned(),
        WantedAssetStatus::Received {
            receipt,
            bytes,
            conditional,
            cloud_id: cloud,
        },
    );
    Ok(())
}

// A face check applied only to the previous conditional selection. Only
// reopen a proven negative receipt for this asset, never legacy exclusions.
pub(crate) fn reopen_face_check(
    journal: &Path,
    wanted: &mut WantedStateFile,
    asset: &str,
    cloud: Option<&str>,
) -> Result<(), String> {
    let asset = wanted.stored_asset(asset, cloud);
    let Some(WantedAssetStatus::OthersNoFaceMatch {
        receipt: Some(receipt),
        reason: None,
        cloud_id,
        ..
    }) = wanted.assets.get(asset)
    else {
        return Ok(());
    };
    if matches!((cloud_id.as_deref(),cloud),(Some(old),Some(new)) if old!=new)
        || removed_by_owner(journal, receipt)
        || !custody_present(journal, receipt, CustodyMode::CachedStrict)?
    {
        return Ok(());
    }
    let dir = segment_dir(journal, receipt)?;
    if matches!(read_json::<Disposition>(&dir,LIBRARY_PHOTO_RESULT)?,Some(Disposition::LeftOut{reason}) if reason=="others_no_face_match")
    {
        let key = asset.to_owned();
        wanted.remove(&key);
    }
    Ok(())
}

pub(crate) fn record_face_withdrawal(wanted: &mut WantedStateFile, asset: &str) {
    if let Some(WantedAssetStatus::Received {
        receipt, cloud_id, ..
    }) = wanted.assets.get(asset).cloned()
    {
        wanted.set(
            asset.to_owned(),
            WantedAssetStatus::OthersNoFaceMatch {
                at: receipt.received_at.clone(),
                receipt: Some(receipt),
                cloud_id,
                reason: Some("face_check_off".into()),
            },
        );
    }
}

pub(crate) fn cancel_pending(journal: &Path) -> Result<(), String> {
    for (asset, state) in load_wanted_state(journal)?.assets {
        if let WantedAssetStatus::Received { receipt, .. } = state {
            cancel_revision(journal, &asset, &receipt, "source_off")?;
        }
    }
    Ok(())
}

fn received(
    receipt: &PhotoReceipt,
    duplicate: bool,
    settled: Option<CopyIngestOutcome>,
) -> CopyIngestOutcome {
    CopyIngestOutcome::Received {
        day: receipt.day.clone(),
        stream: receipt.stream.clone(),
        segment: receipt.segment.clone(),
        duplicate,
        receipt_id: receipt.receipt_id.clone().expect("raw custody has an ID"),
        settled: settled.map(Box::new),
    }
}

/// Best-effort submitting device `cid` proven by segment files on disk
/// (`library_photo_input.json`, `library_photo_result.json`, or `device_ingest`).
pub(crate) fn receipt_owner_cid(journal: &Path, receipt: &PhotoReceipt) -> Option<String> {
    let dir = segment_dir(journal, receipt).ok()?;
    if let Ok(Some(input)) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)
        && input.receipt.same_receipt(receipt)
        && !input.cid.trim().is_empty()
    {
        return (!input.cloud_peer_supply).then_some(input.cid);
    }
    // Old retry results can also be missing the peer flag.
    let owner = |cid: String, marked_peer: bool| {
        if receipt.receipt_id.is_some()
            && let Some(obs) =
                solstone_core_segment::photo_observation::read_photo_observation(&dir)
            && let Some(asset) = obs.source.asset_id.as_deref()
        {
            let peer = supplied_by_cloud_peer(journal, receipt, &cid, asset, marked_peer).ok()?;
            return (!peer).then_some(cid);
        }
        (!marked_peer).then_some(cid)
    };
    if let Ok(Some(proof)) = read_json::<serde_json::Value>(&dir, LIBRARY_PHOTO_RESULT) {
        let proof_matches = receipt.receipt_id.is_none()
            || proof.get("receipt_id").and_then(|v| v.as_str()) == receipt.receipt_id.as_deref();
        if proof_matches {
            let marked_peer = proof["cloud_peer_supply"] == true;
            if let Some(cid) = proof
                .get("ingest_cid")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return if proof["status"] == "kept" {
                    owner(cid.to_owned(), marked_peer)
                } else {
                    (!marked_peer).then(|| cid.to_owned())
                };
            }
            if marked_peer {
                return None;
            }
        }
    }
    let cid = matching_ingest_cid(&dir, receipt).ok().flatten()?;
    owner(cid, false)
}

fn format_prior_receipt(
    journal: &Path,
    receipt: PhotoReceipt,
) -> Result<Option<CopyIngestOutcome>, String> {
    let prior = CopyIngestOutcome::AlreadyReceived {
        day: receipt.day.clone(),
        stream: receipt.stream.clone(),
        segment: receipt.segment.clone(),
    };
    if receipt.receipt_id.is_some() {
        if !receipt.owner_suppressed
            && !removed_by_owner(journal, &receipt)
            && !custody_present(journal, &receipt, CustodyMode::VerifyAndRebuildLedgerKeep)?
        {
            return Ok(None);
        }
        return Ok(Some(received(&receipt, true, Some(prior))));
    }
    Ok(Some(prior))
}

fn received_before_scoped_local(
    journal: &Path,
    cid: &str,
    asset: &str,
    wanted: &WantedStateFile,
) -> Result<Option<CopyIngestOutcome>, String> {
    if let Some(receipt) =
        crate::received::lookup_scoped_local(journal, cid, asset).map_err(|e| e.to_string())?
        && let Some(outcome) = format_prior_receipt(journal, receipt)?
    {
        return Ok(Some(outcome));
    }
    if let Some(receipt) = lookup_received(journal, asset, None).map_err(|e| e.to_string())?
        && receipt_owner_cid(journal, &receipt).as_deref() == Some(cid)
        && let Some(outcome) = format_prior_receipt(journal, receipt)?
    {
        return Ok(Some(outcome));
    }
    if let Some(status) = wanted.assets.get(asset) {
        match status {
            WantedAssetStatus::Received { receipt, .. }
                if receipt_owner_cid(journal, receipt).as_deref() == Some(cid)
                    && custody_present(journal, receipt, CustodyMode::VerifyStrict)? =>
            {
                return Ok(Some(received(receipt, true, None)));
            }
            WantedAssetStatus::NoiseDropped {
                receipt: Some(receipt),
                ..
            }
            | WantedAssetStatus::OthersNoFaceMatch {
                receipt: Some(receipt),
                ..
            } if receipt_owner_cid(journal, receipt).as_deref() == Some(cid) => {
                if !custody_present(journal, receipt, CustodyMode::VerifyStrict)? {
                    return Err("the negative photo receipt cannot be verified".into());
                }
                let reason = match status {
                    WantedAssetStatus::OthersNoFaceMatch { reason, .. } => {
                        reason.as_deref().unwrap_or("others_no_face_match")
                    }
                    _ => "noise",
                };
                return Ok(Some(received(
                    receipt,
                    true,
                    Some(CopyIngestOutcome::LeftOut {
                        reason: reason.into(),
                    }),
                )));
            }
            _ => {}
        }
    }
    Ok(None)
}

fn received_before_wanted(
    journal: &Path,
    scoped_cid: &str,
    asset: &str,
    cloud: Option<&str>,
    wanted: &WantedStateFile,
    allow_unproven_bare: bool,
) -> Result<Option<CopyIngestOutcome>, String> {
    let Some(status) = wanted.status(asset, cloud) else {
        return Ok(None);
    };
    let req_cloud = cloud.map(str::trim).filter(|s| !s.is_empty());
    let same_cloud = |status_cloud: Option<&str>| {
        req_cloud.is_some() && status_cloud.map(str::trim).filter(|s| !s.is_empty()) == req_cloud
    };
    let cloud_conflict = |status_cloud: Option<&str>| match (
        req_cloud,
        status_cloud.map(str::trim).filter(|s| !s.is_empty()),
    ) {
        (Some(req_cl), Some(st_cl)) => req_cl != st_cl,
        _ => false,
    };
    let status_owned_by_caller = |receipt: &PhotoReceipt, status_cloud: Option<&str>| -> bool {
        if asset.starts_with("dev:") || same_cloud(status_cloud) {
            return true;
        }
        if cloud_conflict(status_cloud) {
            return false;
        }
        match receipt_owner_cid(journal, receipt) {
            Some(owner) => owner == scoped_cid,
            None => false,
        }
    };
    match status {
        WantedAssetStatus::Received {
            receipt, cloud_id, ..
        } if status_owned_by_caller(receipt, cloud_id.as_deref())
            && custody_present(journal, receipt, CustodyMode::VerifyStrict)? =>
        {
            return Ok(Some(received(receipt, true, None)));
        }
        WantedAssetStatus::NoiseDropped {
            receipt: Some(receipt),
            cloud_id,
            ..
        }
        | WantedAssetStatus::OthersNoFaceMatch {
            receipt: Some(receipt),
            cloud_id,
            ..
        } if status_owned_by_caller(receipt, cloud_id.as_deref()) => {
            if !custody_present(journal, receipt, CustodyMode::VerifyStrict)? {
                return Err("the negative photo receipt cannot be verified".into());
            }
            let reason = match status {
                WantedAssetStatus::OthersNoFaceMatch { reason, .. } => {
                    reason.as_deref().unwrap_or("others_no_face_match")
                }
                _ => "noise",
            };
            return Ok(Some(received(
                receipt,
                true,
                Some(CopyIngestOutcome::LeftOut {
                    reason: reason.into(),
                }),
            )));
        }
        WantedAssetStatus::NoiseDropped {
            receipt: None,
            cloud_id,
            ..
        }
        | WantedAssetStatus::OthersNoFaceMatch {
            receipt: None,
            cloud_id,
            ..
        } if asset.starts_with("dev:")
            || same_cloud(cloud_id.as_deref())
            || (allow_unproven_bare && !cloud_conflict(cloud_id.as_deref())) =>
        {
            let reason = match status {
                WantedAssetStatus::OthersNoFaceMatch { reason, .. } => {
                    reason.as_deref().unwrap_or("others_no_face_match")
                }
                _ => "noise",
            };
            return Ok(Some(CopyIngestOutcome::LeftOut {
                reason: reason.into(),
            }));
        }
        _ => {}
    }
    Ok(None)
}

fn allocate(
    journal: &Path,
    start: DateTime,
    at: Timestamp,
    wanted: &WantedStateFile,
) -> Result<(PhotoReceipt, PathBuf), String> {
    let day = start.strftime("%Y%m%d").to_string();
    let reserved: std::collections::HashSet<_> = wanted
        .pending_assets
        .iter()
        .filter_map(|asset| match wanted.assets.get(asset) {
            Some(WantedAssetStatus::Received { receipt, .. }) if receipt.day == day => {
                Some(receipt.segment.as_str())
            }
            _ => None,
        })
        .collect();
    // Preserve the capture day even when seconds close to midnight are occupied.
    for offset in 0..86400i64 {
        let step = if i64::from(start.hour()) * 3600
            + i64::from(start.minute()) * 60
            + i64::from(start.second())
            + offset
            < 86400
        {
            offset
        } else {
            offset - 86400
        };
        let candidate = start
            .checked_add(SignedDuration::from_secs(step))
            .map_err(|e| e.to_string())?;
        let segment = format!("{}_0", candidate.strftime("%H%M%S"));
        if reserved.contains(segment.as_str()) {
            continue;
        }
        let receipt = PhotoReceipt {
            schema: 1,
            day: day.clone(),
            stream: PHOTOS_SOURCE.to_owned(),
            segment,
            received_at: solstone_core_time::utc_rfc3339(at),
            receipt_id: None,
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: false,
        };
        let dir = segment_dir(journal, &receipt)?;
        let removing = dir.with_file_name(format!(".removing_{}", receipt.segment));
        if !dir.try_exists().map_err(|e| e.to_string())?
            && !removing.try_exists().map_err(|e| e.to_string())?
        {
            return Ok((receipt, dir));
        }
    }
    Err("no free photo segment on the capture day".into())
}

/// Return custody after a complete raw segment and its ingest event are durable.
pub fn receive_photo_copy(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    cloud_id: Option<&str>,
    jpeg: &[u8],
    overrides: Option<&CopyMetadataOverride>,
) -> Result<CopyIngestOutcome, PhotoCopyError> {
    receive_photo_copy_with_advisory_original(
        journal, cid, asset_id, cloud_id, jpeg, overrides, None,
    )
}

/// Return custody for a default Apple library preview copy, durably recording an
/// optional advisory `sender_original_sha256` (`SenderReportedOriginal`, never trusted
/// for cross-source suppression or verified `orig_sha256` sharding) on `library_photo_input.json`
/// and propagating it through [`JournalPhotoReceiptStore`] when Sense keeps the photo.
pub fn receive_photo_copy_with_advisory_original(
    journal: &Path,
    cid: &str,
    asset_id: &str,
    cloud_id: Option<&str>,
    jpeg: &[u8],
    overrides: Option<&CopyMetadataOverride>,
    sender_original_sha256: Option<&str>,
) -> Result<CopyIngestOutcome, PhotoCopyError> {
    if let Some(claimed) = sender_original_sha256
        && !is_sha256_hex(claimed)
    {
        return Err(PhotoCopyError::Invalid(
            "sender_original_sha256 must be 64 lowercase hexadecimal characters".into(),
        ));
    }
    let asset = asset_id.trim();
    let (w, h) = validate_jpeg(jpeg).map_err(PhotoCopyError::Invalid)?;
    if w.max(h) > 512 || jpeg.len() as u64 > MAX_JPEG_BYTES {
        return Err(PhotoCopyError::Invalid("invalid reduced photo copy".into()));
    }
    if !solstone_core_import_sources::image::reduced_library_jpeg_is_raster_only(jpeg) {
        return Err(PhotoCopyError::Invalid(
            "photo copy must be a complete reduced JPEG without embedded capture metadata".into(),
        ));
    }
    image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)
        .map_err(|e| PhotoCopyError::Invalid(format!("invalid photo JPEG: {e}")))?;
    if asset.is_empty() {
        return Err(PhotoCopyError::NotWanted(
            "an empty asset id names no photo".into(),
        ));
    }
    // Held from the wanted-state save through publication, so a lease that
    // finds a reservation without its published raw segment can reclaim it.
    let _holding = lock_holding(journal)?;
    let lookup_pair = lookup_asset_for_copy_with_alias(journal, Some(cid), asset, cloud_id)?;
    let canonical = lookup_pair
        .as_ref()
        .map(|(id, _)| id.as_str())
        .unwrap_or(asset);
    let metadata = lookup_pair.as_ref().map(|(_, m)| m.clone());
    let cloud = metadata
        .as_ref()
        .and_then(|m| m.cloud_id.as_deref())
        .or(cloud_id)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    // The receipt touches only its own asset. Selection changes reach other
    // pending photos through the lease and through Sense before it decides.
    let holding_state = crate::holding::load_holding_state(journal).unwrap_or_default();
    let caller_has_own_scan = crate::holding::device_scan_dir(journal, cid)
        .join("meta.json")
        .is_file();
    let allow_unproven_bare = !holding_state.had_unpaired_scanner
        && (lookup_pair.is_some()
            || holding_state
                .last_valid_scan_cid
                .as_deref()
                .is_none_or(|owner| owner == cid));
    let mut wanted = load_wanted_state(journal)?;
    if lookup_pair.is_some() {
        if metadata
            .as_ref()
            .is_some_and(|m| m.decision == Some(crate::types::DecisionKind::Keep))
        {
            reopen_face_check(journal, &mut wanted, canonical, cloud.as_deref())?;
        }
        if let Some(receipt) = crate::received::lookup_received_for_device(
            journal,
            cid,
            canonical,
            Some(asset),
            cloud.as_deref(),
            holding_state.had_unpaired_scanner || !allow_unproven_bare,
        )
        .map_err(|e| e.to_string())?
            && let Some(prior) = format_prior_receipt(journal, receipt)?
        {
            return Ok(prior);
        }
        if let Some(prior) = received_before_wanted(
            journal,
            cid,
            canonical,
            cloud.as_deref(),
            &wanted,
            allow_unproven_bare,
        )? {
            return Ok(prior);
        }
        if canonical != asset
            && let Some(prior) = received_before_scoped_local(journal, cid, asset, &wanted)?
        {
            return Ok(prior);
        }
    } else {
        if let Some(prior) = received_before_scoped_local(journal, cid, asset, &wanted)? {
            return Ok(prior);
        }
        if !caller_has_own_scan {
            if let Some(receipt) = crate::received::lookup_received_for_device(
                journal,
                cid,
                asset,
                Some(asset),
                cloud.as_deref(),
                holding_state.had_unpaired_scanner || !allow_unproven_bare,
            )
            .map_err(|e| e.to_string())?
                && let Some(prior) = format_prior_receipt(journal, receipt)?
            {
                return Ok(prior);
            }
            if let Some(prior) = received_before_wanted(
                journal,
                cid,
                asset,
                cloud.as_deref(),
                &wanted,
                allow_unproven_bare,
            )? {
                return Ok(prior);
            }
        } else if let Some(ref cl) = cloud {
            if let Some(receipt) =
                crate::received::lookup_cloud_only(journal, cl).map_err(|e| e.to_string())?
                && let Some(prior) = format_prior_receipt(journal, receipt)?
            {
                return Ok(prior);
            }
            if let Some(status) = wanted.status("", Some(cl.as_str()))
                && let WantedAssetStatus::Received { receipt, .. } = status
                && custody_present(journal, receipt, CustodyMode::VerifyStrict)?
            {
                return Ok(received(receipt, true, None));
            }
        }
    }
    receipt_allowed_for_device(journal, Some(cid), metadata.as_ref())?;
    let metadata = metadata.ok_or("missing selected photo")?;
    let conditional = metadata.decision == Some(crate::types::DecisionKind::StageOthersFaceCheck);
    let now = Timestamp::now();
    let zone = metadata
        .timezone
        .as_deref()
        .and_then(|s| TimeZone::get(s).ok())
        .unwrap_or(TimeZone::UTC);
    let captured = metadata
        .local_iso
        .as_deref()
        .or(metadata.captured_at.as_deref())
        .or(overrides.and_then(|m| m.captured_at.as_deref()));
    // A capture time the importer cannot place (a placeholder date or an
    // unusual format) is placed at the receipt instant, as Sense places it.
    let start =
        match captured.and_then(|s| solstone_core_import::parse_client_captured_at(s, &zone)) {
            Some(m) => {
                DateTime::strptime("%Y%m%d_%H%M%S", m.stamp.as_str()).map_err(|e| e.to_string())?
            }
            None => now.to_zoned_datetime(zone).datetime(),
        };
    let (mut receipt, dir) = allocate(journal, start, now, &wanted)?;
    let sha256 = format!("{:x}", Sha256::digest(jpeg));
    receipt.source_sha256 = Some(sha256.clone());
    receipt.source_bytes = Some(jpeg.len() as u64);
    receipt.receipt_id = Some(id_hash(
        "raw-receipt",
        &format!(
            "{}:{}:{}:{}:{}:{}",
            canonical, receipt.day, receipt.stream, receipt.segment, receipt.received_at, sha256
        ),
    ));
    let cloud_peer_supply = asset.starts_with("cloud:")
        || !crate::holding::caller_owns_canonical_local(journal, cid, canonical);
    let input = Input {
        asset_id: canonical.to_owned(),
        cloud_id: cloud,
        cid: cid.to_owned(),
        device: read_device_name(journal, cid),
        sha256,
        bytes: jpeg.len() as u64,
        receipt: receipt.clone(),
        metadata,
        overrides: overrides.cloned(),
        sender_original_sha256: sender_original_sha256.map(str::to_owned),
        submitter_local_id: (!cloud_peer_supply && canonical != asset).then(|| asset.to_owned()),
        cloud_peer_supply,
        needs_original: false,
        retained_source_file: None,
        retained_source_sha256: None,
        retained_source_bytes: None,
        collection_source: None,
    };
    let parent = dir.parent().ok_or("missing photo stream")?;
    create_directory_with_mode(parent, 0o700).map_err(|e| e.to_string())?;
    let stage = stage_path(&dir, canonical);
    // An unacknowledged partial attempt can be abandoned by this same lease.
    if stage.try_exists().map_err(|e| e.to_string())? {
        fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
    }
    wanted.set(
        canonical.to_owned(),
        WantedAssetStatus::Received {
            receipt: receipt.clone(),
            cloud_id: input.cloud_id.clone(),
            bytes: input.bytes,
            conditional,
        },
    );
    save_wanted_state(journal, &wanted)?;
    #[cfg(test)]
    AFTER_RECEIPT_SAVED.with(|hook| {
        if let Some(hook) = hook.borrow_mut().as_mut() {
            hook();
        }
    });
    create_directory_with_mode(&stage, 0o700).map_err(|e| e.to_string())?;
    write_json(&stage, LIBRARY_PHOTO_INPUT, &input)?;
    atomic_replace(
        stage.join(LIBRARY_PHOTO_RESULT),
        solstone_core_journal_io::copy_excludes::PENDING_LIBRARY_PHOTO_TAG.as_bytes(),
        FILE_MODE,
    )
    .map_err(|e| e.to_string())?;
    atomic_replace(stage.join(LIBRARY_PHOTO_RAW), jpeg, FILE_MODE).map_err(|e| e.to_string())?;
    append_photo_ingest(&stage, &receipt, &input.cid, input.bytes, &input.sha256)?;
    sync_directory(&stage)?;
    let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        &dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    if dir.try_exists().map_err(|e| e.to_string())? {
        return Err("photo coordinate occupied".into());
    }
    solstone_core_journal_io::staged::publish_durable_directory(&stage, &dir)
        .map_err(|e| e.to_string())?;
    sync_segment_ancestors(journal, &dir)?;
    update_device_last_upload(journal, cid, &receipt.received_at);
    Ok(received(&receipt, false, None))
}

fn digests_from_receipt_record(rec: &PhotoReceiptRecord) -> Option<DigestEvidence> {
    if let Some(digests) = rec.digests.clone() {
        return Some(digests);
    }
    rec.source_sha256
        .as_ref()
        .filter(|s| is_sha256_hex(s))
        .map(|sha256| DigestEvidence {
            original: None,
            rendition: None,
            preview: Some(TypedDigest {
                sha256: sha256.clone(),
                bytes: rec.source_bytes,
                trust: DigestTrust::JournalVerifiedPreview,
            }),
            resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
        })
}

/// Read the persisted [`DigestEvidence`] for an accepted default Apple library photo
/// strictly for the given coordinate `(day, stream, segment)` from its pending
/// `library_photo_input.json` or its settled [`JournalPhotoReceiptStore`] record.
///
/// Returns `None` when Sense left the photo out (`LeftOut` / `CopyUnavailable`) or
/// when no persisted digest record exists on disk for `coord`, so scoped ACKs never
/// borrow another device's colliding local-ID receipt or fabricate a digest from
/// unaccepted retry bytes.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn persisted_default_apple_photo_digests(
    journal: &Path,
    cid: &str,
    day: &str,
    stream: &str,
    segment: &str,
    asset_id: &str,
    cloud_id: Option<&str>,
) -> Option<DigestEvidence> {
    let dir = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join(segment);
    if let Ok(Some(input)) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT) {
        let preview = is_sha256_hex(&input.sha256).then_some(TypedDigest {
            sha256: input.sha256,
            bytes: Some(input.bytes),
            trust: DigestTrust::JournalVerifiedPreview,
        });
        let original = input
            .sender_original_sha256
            .filter(|s| is_sha256_hex(s))
            .map(|sha256| OriginalDigest {
                sha256,
                bytes: None,
                trust: OriginalDigestTrust::SenderReportedOriginal,
            });
        if preview.is_some() || original.is_some() {
            return Some(DigestEvidence {
                original,
                rendition: None,
                preview,
                resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
            });
        }
        return None;
    }

    if matches!(
        read_json::<Disposition>(&dir, LIBRARY_PHOTO_RESULT),
        Ok(Some(
            Disposition::LeftOut { .. } | Disposition::CopyUnavailable
        ))
    ) {
        return None;
    }

    let coord = PhotoSegmentCoordinate {
        day: day.to_owned(),
        stream: stream.to_owned(),
        segment: segment.to_owned(),
    };
    let store = JournalPhotoReceiptStore::new(journal);
    if let Ok(mut records) = store.lookup_segment_receipts(&coord) {
        records.retain(|rec| rec.coordinate() == coord);
        records.sort_by(|a, b| {
            let rank = |r: &PhotoReceiptRecord| {
                (
                    r.digests.is_some(),
                    r.digests.as_ref().is_some_and(|d| d.original.is_some()),
                    r.digests.as_ref().is_some_and(|d| d.preview.is_some()),
                    r.source_sha256.is_some(),
                )
            };
            rank(b)
                .cmp(&rank(a))
                .then_with(|| a.receipt_id.cmp(&b.receipt_id))
        });
        for rec in &records {
            if let Some(digests) = digests_from_receipt_record(rec) {
                return Some(digests);
            }
        }
    }

    // Legacy fallback when the reverse segment index is absent (pre-C shard):
    // strictly require `rec.coordinate() == coord` so a colliding bare local_id
    // can never return another device's receipt.
    let canonical = lock_holding(journal)
        .ok()
        .and_then(|_lock| {
            lookup_asset_for_copy_with_alias(journal, Some(cid), asset_id, cloud_id)
                .ok()
                .flatten()
        })
        .map(|(id, _)| id);
    let mut keys = vec![ReceiptAliasKey::LibraryInventoryAsset {
        collection_id: solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
            .to_owned(),
        submitter_cid: cid.to_owned(),
        local_id: asset_id.to_owned(),
    }];
    if let Some(ref can) = canonical {
        if can != asset_id {
            keys.push(ReceiptAliasKey::LibraryInventoryAsset {
                collection_id:
                    solstone_core_format::photo_collection::DEFAULT_APPLE_LIBRARY_COLLECTION_ID
                        .to_owned(),
                submitter_cid: cid.to_owned(),
                local_id: can.clone(),
            });
        }
        keys.push(ReceiptAliasKey::LegacyLibraryAsset {
            local_id: can.clone(),
        });
    } else {
        keys.push(ReceiptAliasKey::LegacyLibraryAsset {
            local_id: asset_id.to_owned(),
        });
    }
    if let Some(cl) = cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
        keys.push(ReceiptAliasKey::AppleCloud {
            cloud_id: cl.to_owned(),
        });
    }
    for key in keys {
        if let Ok(Some(rec)) = store.lookup_raw_alias(&key)
            && rec.coordinate() == coord
            && let Some(digests) = digests_from_receipt_record(&rec)
        {
            return Some(digests);
        }
    }

    None
}

// Turning a folder off clears its delivery history but a direct upload
// can still own the base alias. A different payload needs a revision alias.
fn changed_direct_original(
    journal: &Path,
    alias: &ReceiptAliasKey,
    incoming: &str,
) -> Result<bool, String> {
    let store = JournalPhotoReceiptStore::new(journal);
    let Some(rec) = store.lookup_raw_alias(alias).map_err(|e| e.to_string())? else {
        return Ok(false);
    };
    if rec.owner_suppressed || rec.stream != PHOTOS_SOURCE {
        return Ok(false);
    }
    let Some(original) = rec.verified_original_sha256() else {
        return Ok(false);
    };
    if !has_explicit_import_attachment(journal, &PhotoReceipt::from(&rec))? {
        return Ok(false);
    }
    let preview = rec.digests.as_ref().and_then(|d| d.preview.as_ref());
    Ok(incoming != original && !preview.is_some_and(|p| p.sha256 == incoming))
}

// A watched folder can be asked for the original again after a direct
// upload has released its staging copy. Repair that same receipt in place
// before the duplicate lookup can replace its alias.
fn repair_pending_direct_copy(
    journal: &Path,
    alias: &ReceiptAliasKey,
    original: Option<(&str, &str, u64, &[u8])>,
    preview: (&str, &[u8]),
) -> Result<(), String> {
    let store = JournalPhotoReceiptStore::new(journal);
    let Some(rec) = store.lookup_raw_alias(alias).map_err(|e| e.to_string())? else {
        return Ok(());
    };
    if rec.owner_suppressed || rec.stream != PHOTOS_SOURCE {
        return Ok(());
    }
    let receipt = PhotoReceipt::from(&rec);
    let dir = segment_dir(journal, &receipt)?;
    if !dir
        .join(LIBRARY_PHOTO_INPUT)
        .try_exists()
        .map_err(|e| e.to_string())?
        || !has_explicit_import_attachment(journal, &receipt)?
    {
        return Ok(());
    }
    let Some((name, sha, len, bytes)) = original else {
        // A later preview-only delivery cannot replace the alias of a
        // direct upload. Repair its preview from the retained original.
        let Some(input) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)? else {
            return Ok(());
        };
        let path = dir.join(LIBRARY_PHOTO_RAW);
        if input.receipt.same_receipt(&receipt)
            && read_json::<serde_json::Value>(&dir, LIBRARY_PHOTO_RESULT)?
                .is_some_and(|p| p["status"] == "pending")
            && sense::verify_revision(&path, &input).is_err()
        {
            sense::restore_direct_preview(journal, &path, &input)?;
        }
        return Ok(());
    };
    let _lock = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        &dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    let Some(mut input) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(());
    };
    let Some(proof) = read_json::<serde_json::Value>(&dir, LIBRARY_PHOTO_RESULT)? else {
        return Ok(());
    };
    if !eligible_directory(&dir)
        || proof["status"] != "pending"
        || !input.receipt.same_receipt(&receipt)
        || !has_explicit_import_attachment(journal, &input.receipt)?
    {
        return Ok(());
    }
    if input.retained_source_file.as_deref() != Some(name)
        || input.retained_source_sha256.as_deref() != Some(sha)
        || input.retained_source_bytes != Some(len)
        || input.sha256 != preview.0
    {
        return Err("the replacement does not match the accepted photo".into());
    }
    if !input.needs_original && sense::verify_revision(&dir.join(LIBRARY_PHOTO_RAW), &input).is_ok()
    {
        return Ok(());
    }
    atomic_replace(dir.join(name), bytes, FILE_MODE).map_err(|e| e.to_string())?;
    atomic_replace(dir.join(LIBRARY_PHOTO_RAW), preview.1, FILE_MODE).map_err(|e| e.to_string())?;
    sync_directory(&dir)?;
    input.needs_original = false;
    write_json(&dir, LIBRARY_PHOTO_INPUT, &input)
}

fn format_extension_for_original(format: ImageFormat) -> Option<&'static str> {
    match format {
        ImageFormat::Jpeg => Some(".jpg"),
        ImageFormat::Png => Some(".png"),
        ImageFormat::WebP => Some(".webp"),
        ImageFormat::Gif => Some(".gif"),
        _ => None,
    }
}

fn preview_from_original(bytes: &[u8], format: ImageFormat) -> Result<Vec<u8>, PhotoCopyError> {
    let mut decoder = ImageReader::with_format(Cursor::new(bytes), format)
        .into_decoder()
        .map_err(|e| PhotoCopyError::Invalid(format!("undecodable original photo: {e}")))?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MAX_ORIGINAL_PIXELS {
        return Err(PhotoCopyError::Invalid(format!(
            "invalid original photo dimensions {w}x{h}"
        )));
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let decoded = DynamicImage::from_decoder(decoder)
        .map_err(|e| PhotoCopyError::Invalid(format!("undecodable original photo: {e}")))?;
    derive_preview_512_jpeg(&decoded, orientation)
}

fn derive_preview_512_jpeg(
    image: &DynamicImage,
    orientation: Orientation,
) -> Result<Vec<u8>, PhotoCopyError> {
    let mut upright = image.clone();
    upright.apply_orientation(orientation);
    if upright.width().max(upright.height()) > PREVIEW_512_MAX_EDGE {
        upright = upright.resize(
            PREVIEW_512_MAX_EDGE,
            PREVIEW_512_MAX_EDGE,
            image::imageops::FilterType::Triangle,
        );
    }
    let rgb = upright.to_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, DERIVED_PREVIEW_JPEG_QUALITY)
        .encode_image(&rgb)
        .map_err(|e| PhotoCopyError::Invalid(format!("cannot derive 512 px preview JPEG: {e}")))?;
    if jpeg.len() as u64 > PREVIEW_512_MAX_BYTES {
        return Err(PhotoCopyError::Invalid(
            "derived 512 px preview exceeds 2 MiB limit".into(),
        ));
    }
    Ok(jpeg)
}

/// Canonical revision-scoped receipt identity for a collection item, shared
/// across `raw::receive_collection_photo`, wanted-list leasing, status counts,
/// folder-event linking, and pending-revision cancellation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CollectionReceiptIdentity {
    pub base_alias: ReceiptAliasKey,
    pub primary_alias: ReceiptAliasKey,
    pub additional_aliases: Vec<ReceiptAliasKey>,
    pub suppression_parent_aliases: Vec<ReceiptAliasKey>,
    pub is_default_apple_library: bool,
}

/// Canonical revision discriminator derived from a [`RenditionIdentity`].
///
/// Returns `Some(...)` whenever the delivery is revision-scoped (an explicit
/// `rendition.revision` / `rendition.edit_id`, or an unnamed `Edited` rendition
/// keyed by its journal-verified rendition digest), and `None` for base
/// unrevised deliveries.
pub(crate) fn rendition_revision_token(
    rendition: &RenditionIdentity,
    payload_sha256: Option<&str>,
) -> Option<String> {
    let rev = rendition
        .revision
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let edit = rendition
        .edit_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match (rendition.rendition_kind, rev, edit) {
        (_, Some(r), None) => Some(r.to_owned()),
        (_, None, Some(e)) => Some(format!("edit:{e}")),
        (_, Some(r), Some(e)) => {
            if r == e {
                Some(r.to_owned())
            } else {
                Some(format!("rev:{r}|edit:{e}"))
            }
        }
        (RenditionKind::Edited, None, None) => payload_sha256.map(|sha| format!("rendition:{sha}")),
        (_, None, None) => None,
    }
}

/// Typed base alias for an item in `collection`.
pub(crate) fn base_alias_for_collection(
    collection: &PhotoCollectionRef,
    submitter_cid: &str,
    local_id: &str,
) -> ReceiptAliasKey {
    match collection {
        PhotoCollectionRef::Folder {
            device_cid,
            folder_id,
        } => ReceiptAliasKey::FolderItem {
            device_cid: device_cid.clone(),
            folder_id: folder_id.clone(),
            item_id: local_id.to_owned(),
        },
        PhotoCollectionRef::Library { collection_id, .. } => {
            ReceiptAliasKey::LibraryInventoryAsset {
                collection_id: collection_id.clone(),
                submitter_cid: submitter_cid.to_owned(),
                local_id: local_id.to_owned(),
            }
        }
    }
}

/// Typed revision-scoped alias for an item revision in `collection`.
pub(crate) fn revision_alias_for_collection(
    collection: &PhotoCollectionRef,
    submitter_cid: &str,
    local_id: &str,
    revision: &str,
) -> ReceiptAliasKey {
    match collection {
        PhotoCollectionRef::Folder {
            device_cid,
            folder_id,
        } => ReceiptAliasKey::FolderItemRevision {
            device_cid: device_cid.clone(),
            folder_id: folder_id.clone(),
            item_id: local_id.to_owned(),
            revision: revision.to_owned(),
        },
        PhotoCollectionRef::Library { collection_id, .. } => {
            ReceiptAliasKey::LibraryInventoryAssetRevision {
                collection_id: collection_id.clone(),
                submitter_cid: submitter_cid.to_owned(),
                local_id: local_id.to_owned(),
                revision: revision.to_owned(),
            }
        }
    }
}

/// Derive the canonical base, primary, additional, and parent-suppression
/// aliases for a [`CollectionCopyRequest`].
pub(crate) fn derive_collection_receipt_identity(
    req: &CollectionCopyRequest<'_>,
    payload_sha256: Option<&str>,
) -> Result<CollectionReceiptIdentity, PhotoCopyError> {
    let local_id = req
        .submitter_local_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| req.candidate_id.trim());
    if local_id.is_empty() {
        return Err(PhotoCopyError::Invalid(
            "candidate_id / submitter_local_id must not be empty".into(),
        ));
    }
    let revision_token = rendition_revision_token(&req.rendition, payload_sha256);
    match req.collection {
        PhotoCollectionRef::Folder {
            device_cid,
            folder_id,
        } => {
            if device_cid != req.submitter_cid {
                return Err(PhotoCopyError::Invalid(
                    "folder device_cid does not match submitter_cid".into(),
                ));
            }
            let base_alias = ReceiptAliasKey::FolderItem {
                device_cid: device_cid.clone(),
                folder_id: folder_id.clone(),
                item_id: local_id.to_owned(),
            };
            if let Some(rev) = revision_token {
                let primary_alias = ReceiptAliasKey::FolderItemRevision {
                    device_cid: device_cid.clone(),
                    folder_id: folder_id.clone(),
                    item_id: local_id.to_owned(),
                    revision: rev,
                };
                Ok(CollectionReceiptIdentity {
                    suppression_parent_aliases: vec![base_alias.clone()],
                    base_alias,
                    primary_alias,
                    additional_aliases: Vec::new(),
                    is_default_apple_library: false,
                })
            } else {
                Ok(CollectionReceiptIdentity {
                    primary_alias: base_alias.clone(),
                    base_alias,
                    additional_aliases: Vec::new(),
                    suppression_parent_aliases: Vec::new(),
                    is_default_apple_library: false,
                })
            }
        }
        PhotoCollectionRef::Library { collection_id, .. } => {
            let is_default = *req.collection == PhotoCollectionRef::default_apple_library();
            let base_alias = ReceiptAliasKey::LibraryInventoryAsset {
                collection_id: collection_id.clone(),
                submitter_cid: req.submitter_cid.to_owned(),
                local_id: local_id.to_owned(),
            };
            let mut base_extras = Vec::new();
            if is_default {
                base_extras.push(ReceiptAliasKey::LegacyLibraryAsset {
                    local_id: local_id.to_owned(),
                });
            }
            if let Some(cid) = req.cloud_id.map(str::trim).filter(|s| !s.is_empty()) {
                base_extras.push(ReceiptAliasKey::AppleCloud {
                    cloud_id: cid.to_owned(),
                });
            }
            if let Some(rev) = revision_token {
                let primary_alias = ReceiptAliasKey::LibraryInventoryAssetRevision {
                    collection_id: collection_id.clone(),
                    submitter_cid: req.submitter_cid.to_owned(),
                    local_id: local_id.to_owned(),
                    revision: rev,
                };
                let mut suppression_parents = vec![base_alias.clone()];
                suppression_parents.extend(base_extras);
                Ok(CollectionReceiptIdentity {
                    base_alias,
                    primary_alias,
                    additional_aliases: Vec::new(),
                    suppression_parent_aliases: suppression_parents,
                    is_default_apple_library: is_default,
                })
            } else {
                Ok(CollectionReceiptIdentity {
                    primary_alias: base_alias.clone(),
                    base_alias,
                    additional_aliases: base_extras,
                    suppression_parent_aliases: Vec::new(),
                    is_default_apple_library: is_default,
                })
            }
        }
    }
}

/// Shared revision-aware folder receipt lookup result used by wanted leasing,
/// collection status snapshots, and folder upload coordination.
pub(crate) enum FolderReceiptLookupState {
    None,
    OwnerSuppressed,
    Live(Box<PhotoReceiptRecord>),
}

/// Shared typed revision-aware receipt lookup for a watched-folder item.
///
/// Guarantees:
/// - `OwnerSuppressed` on the base `FolderItem`, on the previously delivered
///   revision/alias, or on the current revision ALWAYS wins over any `Live`
///   receipt.
/// - When `is_edited_new_rev` is `true`, a `Live` receipt on the base
///   `FolderItem` (or on an earlier revision) does NOT suppress the new edit;
///   only a `Live` or `OwnerSuppressed` receipt for `current_rev` itself does.
/// - When `is_edited_new_rev` is `false`, a `Live` receipt on the delivered
///   alias, on `current_rev`, or on the base `FolderItem` suppresses re-lease
///   and reports the matching revision's receipt.
#[allow(clippy::too_many_arguments)]
pub(crate) fn lookup_folder_receipt_state(
    store: &dyn PhotoReceiptStore,
    device_cid: &str,
    folder_id: &str,
    item_id: &str,
    delivered_rev: Option<&str>,
    delivered_alias: Option<&ReceiptAliasKey>,
    current_rev: Option<&str>,
    is_edited_new_rev: bool,
    pending_check: &dyn Fn(&PhotoReceiptRecord) -> bool,
) -> Result<FolderReceiptLookupState, PhotoReceiptError> {
    let base_alias = ReceiptAliasKey::FolderItem {
        device_cid: device_cid.to_owned(),
        folder_id: folder_id.to_owned(),
        item_id: item_id.to_owned(),
    };
    let single_lookup = |alias: ReceiptAliasKey| {
        store.lookup_photo_receipt(
            &PhotoReceiptLookup {
                aliases: vec![alias],
                original_digest: None,
                preview_sha256: None,
            },
            pending_check,
        )
    };

    let base_match = single_lookup(base_alias.clone())?;
    if matches!(base_match, PhotoReceiptMatch::OwnerSuppressed { .. }) {
        return Ok(FolderReceiptLookupState::OwnerSuppressed);
    }

    let mut delivered_live: Option<PhotoReceiptRecord> = None;

    if let Some(prev_alias) = delivered_alias
        && *prev_alias != base_alias
    {
        let prev_match = single_lookup(prev_alias.clone())?;
        if matches!(prev_match, PhotoReceiptMatch::OwnerSuppressed { .. }) {
            return Ok(FolderReceiptLookupState::OwnerSuppressed);
        }
        if !is_edited_new_rev && let PhotoReceiptMatch::Live { record, .. } = prev_match {
            delivered_live = Some(record);
        }
    }

    if let Some(prev_rev) = delivered_rev {
        let prev_rev_alias = ReceiptAliasKey::FolderItemRevision {
            device_cid: device_cid.to_owned(),
            folder_id: folder_id.to_owned(),
            item_id: item_id.to_owned(),
            revision: prev_rev.to_owned(),
        };
        if delivered_alias != Some(&prev_rev_alias) {
            let prev_match = single_lookup(prev_rev_alias)?;
            if matches!(prev_match, PhotoReceiptMatch::OwnerSuppressed { .. }) {
                return Ok(FolderReceiptLookupState::OwnerSuppressed);
            }
            if !is_edited_new_rev
                && delivered_live.is_none()
                && let PhotoReceiptMatch::Live { record, .. } = prev_match
            {
                delivered_live = Some(record);
            }
        }
    }

    if let Some(curr_rev) = current_rev
        && delivered_rev != Some(curr_rev)
    {
        let curr_alias = ReceiptAliasKey::FolderItemRevision {
            device_cid: device_cid.to_owned(),
            folder_id: folder_id.to_owned(),
            item_id: item_id.to_owned(),
            revision: curr_rev.to_owned(),
        };
        match single_lookup(curr_alias)? {
            PhotoReceiptMatch::OwnerSuppressed { .. } => {
                return Ok(FolderReceiptLookupState::OwnerSuppressed);
            }
            PhotoReceiptMatch::Live { record, .. } => {
                return Ok(FolderReceiptLookupState::Live(Box::new(record)));
            }
            _ => {}
        }
    }

    if let Some(record) = delivered_live {
        return Ok(FolderReceiptLookupState::Live(Box::new(record)));
    }

    if !is_edited_new_rev
        && !matches!(
            delivered_alias,
            Some(ReceiptAliasKey::FolderItemRevision { .. })
        )
        && let PhotoReceiptMatch::Live { record, .. } = base_match
    {
        return Ok(FolderReceiptLookupState::Live(Box::new(record)));
    }

    Ok(FolderReceiptLookupState::None)
}

fn parse_collection_capture_datetime(
    metadata: &CollectionPhotoMetadata,
    now: Timestamp,
    zone: &TimeZone,
) -> DateTime {
    let raw = metadata
        .local_iso
        .as_deref()
        .or(metadata.captured_at.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(s) = raw {
        if let Some(m) = solstone_core_import::parse_client_captured_at(s, zone)
            && let Ok(dt) = DateTime::strptime("%Y%m%d_%H%M%S", m.stamp.as_str())
        {
            return dt;
        }
        if s.len() == 16
            && let Ok(dt) = DateTime::strptime("%Y-%m-%dT%H:%M", s)
        {
            return dt;
        }
        if s.len() == 10
            && let Ok(dt) = DateTime::strptime("%Y-%m-%d", s)
        {
            return dt;
        }
    }
    now.to_zoned_datetime(zone.clone()).datetime()
}

fn allocate_collection_segment(
    journal: &Path,
    start: DateTime,
    at: Timestamp,
    start_offset: i64,
) -> Result<(PhotoReceipt, PathBuf, i64), String> {
    let day = start.strftime("%Y%m%d").to_string();
    for offset in start_offset..86400i64 {
        let step = if i64::from(start.hour()) * 3600
            + i64::from(start.minute()) * 60
            + i64::from(start.second())
            + offset
            < 86400
        {
            offset
        } else {
            offset - 86400
        };
        let candidate = start
            .checked_add(SignedDuration::from_secs(step))
            .map_err(|e| e.to_string())?;
        let segment = format!("{}_0", candidate.strftime("%H%M%S"));
        let receipt = PhotoReceipt {
            schema: 2,
            day: day.clone(),
            stream: PHOTOS_SOURCE.to_owned(),
            segment,
            received_at: solstone_core_time::utc_rfc3339(at),
            receipt_id: None,
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: false,
        };
        let dir = segment_dir(journal, &receipt)?;
        let removing = dir.with_file_name(format!(".removing_{}", receipt.segment));
        if !dir.try_exists().map_err(|e| e.to_string())?
            && !removing.try_exists().map_err(|e| e.to_string())?
        {
            return Ok((receipt, dir, offset));
        }
    }
    Err("no free photo segment on the capture day".into())
}

fn map_photo_receipt_error(err: PhotoReceiptError) -> PhotoCopyError {
    match err {
        PhotoReceiptError::InvalidInput(msg) | PhotoReceiptError::UntrustedDigest(msg) => {
            PhotoCopyError::Invalid(msg)
        }
        PhotoReceiptError::LedgerUnavailable(msg) | PhotoReceiptError::WriteFailed(msg) => {
            PhotoCopyError::Retry(msg)
        }
    }
}

/// Durably receive one selected photo delivery (preview, original, edited
fn validate_submitted_filename(
    submitted_filename: &str,
    delivery_mode: DeliveryMode,
) -> Result<(), PhotoCopyError> {
    if submitted_filename.is_empty()
        || submitted_filename.contains('/')
        || submitted_filename.contains('\\')
        || submitted_filename.contains('\0')
        || submitted_filename.contains("..")
    {
        return Err(PhotoCopyError::Invalid("invalid submitted_filename".into()));
    }
    match delivery_mode {
        DeliveryMode::Preview512 => {
            if submitted_filename != "library_photo.jpg" {
                return Err(PhotoCopyError::Invalid(
                    "delivery_mode=preview_512 requires submitted_filename=\"library_photo.jpg\""
                        .into(),
                ));
            }
        }
        DeliveryMode::Original => {
            let valid_original = submitted_filename == "library_photo.jpg"
                || submitted_filename
                    .strip_prefix("photo_original.")
                    .is_some_and(|ext| PHOTO_ORIGINAL_EXTENSIONS.contains(&ext));
            if !valid_original {
                return Err(PhotoCopyError::Invalid(
                    "delivery_mode=original requires submitted_filename \"library_photo.jpg\" or \"photo_original.<ext>\" (jpg|jpeg|png|webp|gif)"
                        .into(),
                ));
            }
        }
    }
    Ok(())
}

/// Receive one photo copy or original (reduced preview, full-resolution
/// original, edited rendition, or provider-transformed payload) for a watched
/// folder or scoped library into the shared `photos` stream and
/// [`PhotoReceiptStore`].
///
/// Guarantees:
/// - Fail-closed on unavailable/corrupt receipt ledger.
/// - Atomic check-and-record serialized across concurrent submitters and direct
///   image imports; strictly one retained rendition and one Sense processing job
///   for matched arrivals.
/// - Holds `SegmentMutation` across `publish_durable_directory` and
///   `store.record_photo_receipt` (strict leaf lock below `SegmentMutation`),
///   rolling back any losing or suppressed private segment before releasing it.
pub fn receive_collection_photo(
    journal: &Path,
    req: &CollectionCopyRequest<'_>,
    metadata: &CollectionPhotoMetadata,
    store: &dyn PhotoReceiptStore,
) -> Result<CollectionPhotoReceiptOutcome, PhotoCopyError> {
    receive_scoped_photo(journal, req, metadata, store, None)
}

pub(crate) fn receive_scoped_photo(
    journal: &Path,
    req: &CollectionCopyRequest<'_>,
    metadata: &CollectionPhotoMetadata,
    store: &dyn PhotoReceiptStore,
    import: Option<ReceiptAliasKey>,
) -> Result<CollectionPhotoReceiptOutcome, PhotoCopyError> {
    let source = import.map_or(ScopedSource::Collection, ScopedSource::Import);
    Ok(receive_scoped_upload(journal, req.clone(), metadata, store, source)?.outcome)
}

pub(crate) enum ScopedSource {
    Collection,
    Import(ReceiptAliasKey),
    CheckDirectOriginal {
        alias: ReceiptAliasKey,
        candidate_revision: Option<String>,
    },
}

pub(crate) struct ScopedUpload {
    pub outcome: CollectionPhotoReceiptOutcome,
    pub primary_alias: ReceiptAliasKey,
    pub payload_sha256: String,
}

pub(crate) fn receive_scoped_upload(
    journal: &Path,
    mut req: CollectionCopyRequest<'_>,
    metadata: &CollectionPhotoMetadata,
    store: &dyn PhotoReceiptStore,
    source: ScopedSource,
) -> Result<ScopedUpload, PhotoCopyError> {
    let payload_sha256 = format!("{:x}", Sha256::digest(req.bytes));
    if let ScopedSource::CheckDirectOriginal {
        alias,
        candidate_revision,
    } = &source
        && changed_direct_original(journal, alias, &payload_sha256)
            .map_err(PhotoCopyError::Retry)?
    {
        req.rendition.revision = Some(
            candidate_revision
                .clone()
                .unwrap_or_else(|| payload_sha256.clone()),
        );
    }
    req.collection
        .validate()
        .map_err(|e| PhotoCopyError::Invalid(e.to_string()))?;
    req.rendition
        .validate()
        .map_err(|e| PhotoCopyError::Invalid(e.to_string()))?;
    validate_submitted_filename(req.submitted_filename, req.delivery_mode)?;
    if req.submitter_cid.trim().is_empty() {
        return Err(PhotoCopyError::Invalid(
            "submitter_cid must not be empty".into(),
        ));
    }
    if req.bytes.is_empty() {
        return Err(PhotoCopyError::Invalid("empty photo payload".into()));
    }
    if let Some(claimed) = req.sender_original_sha256
        && !is_sha256_hex(claimed)
    {
        return Err(PhotoCopyError::Invalid(
            "sender_original_sha256 must be 64 lowercase hexadecimal characters".into(),
        ));
    }

    let identity = if let ScopedSource::Import(alias) = source {
        CollectionReceiptIdentity {
            base_alias: alias.clone(),
            primary_alias: alias,
            additional_aliases: Vec::new(),
            suppression_parent_aliases: Vec::new(),
            is_default_apple_library: false,
        }
    } else {
        derive_collection_receipt_identity(&req, Some(&payload_sha256))?
    };
    let primary_alias = identity.primary_alias.clone();
    let outcome = store_scoped_photo(journal, &req, metadata, store, identity, &payload_sha256)?;
    Ok(ScopedUpload {
        outcome,
        primary_alias,
        payload_sha256,
    })
}

fn store_scoped_photo(
    journal: &Path,
    req: &CollectionCopyRequest<'_>,
    metadata: &CollectionPhotoMetadata,
    store: &dyn PhotoReceiptStore,
    identity: CollectionReceiptIdentity,
    payload_sha256: &str,
) -> Result<CollectionPhotoReceiptOutcome, PhotoCopyError> {
    let payload_bytes = req.bytes.len() as u64;
    let CollectionReceiptIdentity {
        primary_alias,
        additional_aliases,
        suppression_parent_aliases,
        is_default_apple_library,
        ..
    } = identity;

    let (preview_jpeg, preview_sha256, preview_bytes, retained_original, digests) = match req
        .delivery_mode
    {
        DeliveryMode::Preview512 => {
            let (w, h) = validate_jpeg(req.bytes).map_err(PhotoCopyError::Invalid)?;
            if w.max(h) > PREVIEW_512_MAX_EDGE || payload_bytes > PREVIEW_512_MAX_BYTES {
                return Err(PhotoCopyError::Invalid("invalid reduced photo copy".into()));
            }
            if !solstone_core_import_sources::image::reduced_library_jpeg_is_raster_only(req.bytes)
            {
                return Err(PhotoCopyError::Invalid(
                    "photo copy must be a complete reduced JPEG without embedded capture metadata"
                        .into(),
                ));
            }
            image::load_from_memory_with_format(req.bytes, ImageFormat::Jpeg)
                .map_err(|e| PhotoCopyError::Invalid(format!("invalid photo JPEG: {e}")))?;

            let sender_digest = || {
                req.sender_original_sha256.map(|sha| OriginalDigest {
                    sha256: sha.to_owned(),
                    bytes: None,
                    trust: OriginalDigestTrust::SenderReportedOriginal,
                })
            };
            let digests = match req.rendition.rendition_kind {
                RenditionKind::ProviderTransformed => DigestEvidence {
                    original: None,
                    rendition: Some(TypedDigest {
                        sha256: payload_sha256.to_owned(),
                        bytes: Some(payload_bytes),
                        trust: DigestTrust::JournalVerifiedTransformedPayload,
                    }),
                    preview: None,
                    resolution_state: IdentityResolutionState::UnresolvedTransformedPayload,
                },
                RenditionKind::Edited => DigestEvidence {
                    // An exported edit is itself a file. Its digest only narrows
                    // repeat searches for that edit, never the parent original.
                    original: if matches!(primary_alias, ReceiptAliasKey::ImportRecord { .. }) {
                        sender_digest()
                    } else {
                        None
                    },
                    rendition: Some(TypedDigest {
                        sha256: payload_sha256.to_owned(),
                        bytes: Some(payload_bytes),
                        trust: DigestTrust::JournalVerifiedRendition,
                    }),
                    preview: Some(TypedDigest {
                        sha256: payload_sha256.to_owned(),
                        bytes: Some(payload_bytes),
                        trust: DigestTrust::JournalVerifiedPreview,
                    }),
                    resolution_state: IdentityResolutionState::ResolvedBySourceAlias,
                },
                RenditionKind::Preview | RenditionKind::Original => DigestEvidence {
                    original: sender_digest(),
                    rendition: None,
                    preview: Some(TypedDigest {
                        sha256: payload_sha256.to_owned(),
                        bytes: Some(payload_bytes),
                        trust: DigestTrust::JournalVerifiedPreview,
                    }),
                    resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                },
            };
            (
                req.bytes.to_vec(),
                payload_sha256.to_owned(),
                payload_bytes,
                None,
                digests,
            )
        }
        DeliveryMode::Original => {
            if payload_bytes > ORIGINAL_MAX_BYTES {
                return Err(PhotoCopyError::Invalid(
                    "original photo exceeds 64 MiB limit".into(),
                ));
            }
            if req.rendition.rendition_kind == RenditionKind::Preview {
                return Err(PhotoCopyError::Invalid(
                    "delivery_mode=original cannot use rendition_kind=preview".into(),
                ));
            }
            let format = image::guess_format(req.bytes).map_err(|e| {
                PhotoCopyError::Invalid(format!("unsupported original photo format: {e}"))
            })?;
            let ext = format_extension_for_original(format).ok_or_else(|| {
                PhotoCopyError::Invalid(format!("unsupported original photo format: {format:?}"))
            })?;
            let preview_jpeg = preview_from_original(req.bytes, format)?;
            let preview_sha = format!("{:x}", Sha256::digest(&preview_jpeg));
            let preview_len = preview_jpeg.len() as u64;

            let digests = match req.rendition.rendition_kind {
                RenditionKind::Original => {
                    if let Some(claimed) = req.sender_original_sha256
                        && claimed != payload_sha256
                    {
                        return Err(PhotoCopyError::Invalid(
                            "uploaded original bytes do not match sender_original_sha256".into(),
                        ));
                    }
                    DigestEvidence {
                        original: Some(OriginalDigest {
                            sha256: payload_sha256.to_owned(),
                            bytes: Some(payload_bytes),
                            trust: OriginalDigestTrust::JournalVerifiedOriginal,
                        }),
                        rendition: None,
                        preview: Some(TypedDigest {
                            sha256: preview_sha.clone(),
                            bytes: Some(preview_len),
                            trust: DigestTrust::JournalVerifiedPreview,
                        }),
                        resolution_state: IdentityResolutionState::ResolvedByOriginal,
                    }
                }
                RenditionKind::Edited => DigestEvidence {
                    original: None,
                    rendition: Some(TypedDigest {
                        sha256: payload_sha256.to_owned(),
                        bytes: Some(payload_bytes),
                        trust: DigestTrust::JournalVerifiedRendition,
                    }),
                    preview: Some(TypedDigest {
                        sha256: preview_sha.clone(),
                        bytes: Some(preview_len),
                        trust: DigestTrust::JournalVerifiedPreview,
                    }),
                    resolution_state: IdentityResolutionState::ResolvedBySourceAlias,
                },
                RenditionKind::ProviderTransformed => DigestEvidence {
                    original: None,
                    rendition: Some(TypedDigest {
                        sha256: payload_sha256.to_owned(),
                        bytes: Some(payload_bytes),
                        trust: DigestTrust::JournalVerifiedTransformedPayload,
                    }),
                    preview: None,
                    resolution_state: IdentityResolutionState::UnresolvedTransformedPayload,
                },
                RenditionKind::Preview => unreachable!(),
            };
            (
                preview_jpeg,
                preview_sha,
                preview_len,
                Some((
                    format!("library_photo_original{ext}"),
                    payload_sha256.to_owned(),
                    payload_bytes,
                )),
                digests,
            )
        }
    };

    let lookup_aliases: Vec<ReceiptAliasKey> = std::iter::once(primary_alias.clone())
        .chain(additional_aliases.iter().cloned())
        .collect();
    let lookup_original = if !matches!(
        req.rendition.rendition_kind,
        RenditionKind::Edited | RenditionKind::ProviderTransformed
    ) {
        digests.original.clone()
    } else {
        None
    };
    let lookup = PhotoReceiptLookup {
        aliases: lookup_aliases,
        original_digest: lookup_original,
        preview_sha256: None,
    };
    let pending_suppresses = |rec: &PhotoReceiptRecord| ledger_suppresses_record(journal, rec);

    // 1a. For revision-scoped deliveries (edits or revised folder items), honor
    //     prior owner trash/erase on the parent/base item alias strictly for
    //     `OwnerSuppressed` without letting a `Live` base item capture or join
    //     the distinct edit.
    if !suppression_parent_aliases.is_empty() {
        let parent_lookup = PhotoReceiptLookup {
            aliases: suppression_parent_aliases.clone(),
            original_digest: None,
            preview_sha256: None,
        };
        if let PhotoReceiptMatch::OwnerSuppressed { match_kind, record } = store
            .lookup_photo_receipt(&parent_lookup, &pending_suppresses)
            .map_err(map_photo_receipt_error)?
        {
            return Ok(CollectionPhotoReceiptOutcome::SuppressedByOwner {
                coordinate: record.coordinate(),
                match_kind,
                digests: record.digests.unwrap_or(digests),
            });
        }
    }

    if matches!(req.collection, PhotoCollectionRef::Folder { .. }) {
        repair_pending_direct_copy(
            journal,
            &primary_alias,
            retained_original
                .as_ref()
                .map(|(name, sha, len)| (name.as_str(), sha.as_str(), *len, req.bytes)),
            (&preview_sha256, &preview_jpeg),
        )
        .map_err(PhotoCopyError::Retry)?;
    }

    // 1b. Fast-path fail-closed lookup before allocating any segment directory.
    match store
        .lookup_photo_receipt(&lookup, &pending_suppresses)
        .map_err(map_photo_receipt_error)?
    {
        PhotoReceiptMatch::OwnerSuppressed { match_kind, record } => {
            return Ok(CollectionPhotoReceiptOutcome::SuppressedByOwner {
                coordinate: record.coordinate(),
                match_kind,
                digests: record.digests.unwrap_or(digests),
            });
        }
        PhotoReceiptMatch::Live { record, .. } => {
            let existing_coord = record.coordinate();
            let link_req = PhotoReceiptRequest {
                source_ref: PhotoSourceRef {
                    alias: primary_alias.clone(),
                    collection: Some(req.collection.clone()),
                    coordinate: existing_coord.clone(),
                    facet: req.facet.map(str::to_owned),
                    folder_event: req.folder_event_link.clone(),
                },
                additional_aliases: additional_aliases.clone(),
                received_at: solstone_core_time::utc_rfc3339(Timestamp::now()),
                receipt_id: record.receipt_id.clone(),
                rendition: req.rendition.clone(),
                digests: digests.clone(),
            };
            match store
                .link_existing_live_receipt(&link_req, &pending_suppresses)
                .map_err(map_photo_receipt_error)?
            {
                Some(PhotoReceiptOutcome::SuppressedByOwner { match_kind, record }) => {
                    return Ok(CollectionPhotoReceiptOutcome::SuppressedByOwner {
                        coordinate: record.coordinate(),
                        match_kind,
                        digests: record.digests.unwrap_or(digests),
                    });
                }
                Some(
                    PhotoReceiptOutcome::LinkedExisting { record, .. }
                    | PhotoReceiptOutcome::Recorded(record)
                    | PhotoReceiptOutcome::AlreadySettledLeftOut(record),
                ) => {
                    return Ok(CollectionPhotoReceiptOutcome::AlreadyReceived {
                        coordinate: record.coordinate(),
                        receipt_id: record.receipt_id,
                        digests: record.digests.unwrap_or(digests),
                        rendition: record.rendition.unwrap_or_else(|| req.rendition.clone()),
                        linked_existing: true,
                    });
                }
                None => {
                    // The matched segment settled LeftOut or vanished before
                    // the link lock was acquired; fall through cleanly to Step 2
                    // fresh arrival rather than writing a phantom receipt.
                }
            }
        }
        PhotoReceiptMatch::None
        | PhotoReceiptMatch::UnresolvedPreviewOnly { .. }
        | PhotoReceiptMatch::AdvisoryOriginalOverlap { .. } => {}
    }

    // 2. Fresh arrival: allocate free coordinate, stage files, hold SegmentMutation
    //    across publish + atomic record_photo_receipt, retrying on coordinate races.
    let now = Timestamp::now();
    let zone = metadata
        .timezone
        .as_deref()
        .and_then(|s| TimeZone::get(s).ok())
        .unwrap_or(TimeZone::UTC);
    let start = parse_collection_capture_datetime(metadata, now, &zone);
    let primary_alias_hash = primary_alias.alias_key_hash();
    let col_hash = collection_ref_hash(req.collection);
    let decision = if req.conditional_face_check {
        Some(crate::types::DecisionKind::StageOthersFaceCheck)
    } else {
        Some(crate::types::DecisionKind::Keep)
    };
    let lookup_meta = CopyAssetLookup {
        decision,
        cloud_id: req.cloud_id.map(str::to_owned),
        timezone: metadata.timezone.clone(),
        local_iso: metadata.local_iso.clone(),
        captured_at: metadata.captured_at.clone(),
        caption: metadata.caption.clone(),
        original_filename: metadata.original_filename.clone(),
        camera: metadata.camera.clone(),
        latitude: metadata.latitude,
        longitude: metadata.longitude,
        horizontal_accuracy_m: metadata.horizontal_accuracy_m,
    };

    let mut next_offset = 0i64;
    for _attempt in 0..256 {
        let (mut receipt, dir, used_offset) =
            allocate_collection_segment(journal, start, now, next_offset)
                .map_err(PhotoCopyError::Retry)?;
        next_offset = used_offset + 1;

        let kept_sha = retained_original
            .as_ref()
            .map(|(_, sha, _)| sha.clone())
            .unwrap_or_else(|| preview_sha256.clone());
        let kept_bytes = retained_original
            .as_ref()
            .map(|(_, _, len)| *len)
            .unwrap_or(preview_bytes);
        receipt.source_sha256 = Some(kept_sha.clone());
        receipt.source_bytes = Some(kept_bytes);
        let receipt_id = id_hash(
            "raw-receipt",
            &format!(
                "{}:{}:{}:{}:{}:{}:{}",
                primary_alias_hash,
                receipt.day,
                receipt.stream,
                receipt.segment,
                receipt.received_at,
                kept_sha,
                used_offset
            ),
        );
        receipt.receipt_id = Some(receipt_id.clone());

        let coord = PhotoSegmentCoordinate {
            day: receipt.day.clone(),
            stream: receipt.stream.clone(),
            segment: receipt.segment.clone(),
        };
        let collection_source = CollectionInputSource {
            collection: req.collection.clone(),
            collection_hash: col_hash.clone(),
            primary_alias: primary_alias.clone(),
            additional_aliases: additional_aliases.clone(),
            wanted_revision: req.wanted_revision.map(str::to_owned),
            delivery_mode: req.delivery_mode,
            rendition: req.rendition.clone(),
            digests: digests.clone(),
            facet: req.facet.map(str::to_owned),
            linked_folder_event_hash: req
                .folder_event_link
                .as_ref()
                .map(FolderEventLink::opaque_hash),
            is_default_apple_library,
            time_provenance: metadata.time_provenance,
        };
        let input = Input {
            asset_id: if is_default_apple_library {
                req.submitter_local_id
                    .unwrap_or(req.candidate_id)
                    .trim()
                    .to_owned()
            } else {
                String::new()
            },
            cloud_id: req
                .cloud_id
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            cid: req.submitter_cid.to_owned(),
            device: req
                .device_name
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            sha256: preview_sha256.clone(),
            bytes: preview_bytes,
            receipt: receipt.clone(),
            metadata: lookup_meta.clone(),
            overrides: None,
            sender_original_sha256: None,
            submitter_local_id: None,
            cloud_peer_supply: false,
            needs_original: false,
            retained_source_file: retained_original.as_ref().map(|(f, _, _)| f.clone()),
            retained_source_sha256: retained_original.as_ref().map(|(_, sha, _)| sha.clone()),
            retained_source_bytes: retained_original.as_ref().map(|(_, _, len)| *len),
            collection_source: Some(collection_source),
        };

        let parent = dir.parent().ok_or("missing photo stream")?;
        create_directory_with_mode(parent, 0o700)
            .map_err(|e| PhotoCopyError::Retry(e.to_string()))?;
        let stage = dir.with_file_name(format!(
            ".library-photo-{}-{}",
            &primary_alias_hash[..16],
            &receipt_id[..16]
        ));
        if stage.try_exists().map_err(|e| e.to_string())? {
            fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
        }
        create_directory_with_mode(&stage, 0o700).map_err(|e| e.to_string())?;
        write_json(&stage, LIBRARY_PHOTO_INPUT, &input)?;
        atomic_replace(
            stage.join(LIBRARY_PHOTO_RESULT),
            solstone_core_journal_io::copy_excludes::PENDING_LIBRARY_PHOTO_TAG.as_bytes(),
            FILE_MODE,
        )
        .map_err(|e| e.to_string())?;
        atomic_replace(stage.join(LIBRARY_PHOTO_RAW), &preview_jpeg, FILE_MODE)
            .map_err(|e| e.to_string())?;
        let mut ingest_files = vec![FileDescriptor {
            submitted: if retained_original.is_none() {
                req.submitted_filename.to_owned()
            } else {
                LIBRARY_PHOTO_RAW.into()
            },
            written: LIBRARY_PHOTO_RAW.into(),
            size: preview_bytes,
            sha256: preview_sha256.clone(),
            extra: Default::default(),
        }];
        if let Some((ref orig_file, ref orig_sha, orig_len)) = retained_original {
            atomic_replace(stage.join(orig_file), req.bytes, FILE_MODE)
                .map_err(|e| e.to_string())?;
            ingest_files.push(FileDescriptor {
                submitted: req.submitted_filename.to_owned(),
                written: orig_file.clone(),
                size: orig_len,
                sha256: orig_sha.clone(),
                extra: Default::default(),
            });
        }
        append_photo_ingest_files(&stage, &receipt, req.submitter_cid, ingest_files)?;
        sync_directory(&stage)?;

        // Hold SegmentMutation across publish_durable_directory + atomic
        // record_photo_receipt so Sense cannot race pre-receipt and a race loser
        // cleans up its private directory before releasing the coordinate.
        let coordinate_lock = solstone_core_segment::output_attempt::SegmentMutation::acquire(
            &dir,
            LockOptions::default(),
        )
        .map_err(|e| PhotoCopyError::Retry(e.to_string()))?;
        if dir.try_exists().map_err(|e| e.to_string())? {
            let _ = fs::remove_dir_all(&stage);
            drop(coordinate_lock);
            continue;
        }
        solstone_core_journal_io::staged::publish_durable_directory(&stage, &dir)
            .map_err(|e| PhotoCopyError::Retry(e.to_string()))?;

        #[cfg(test)]
        AFTER_COLLECTION_PUBLISH.with(|hook| {
            if let Some(hook) = hook.borrow_mut().as_mut() {
                hook(&dir);
            }
        });

        if !suppression_parent_aliases.is_empty() {
            let parent_lookup = PhotoReceiptLookup {
                aliases: suppression_parent_aliases.clone(),
                original_digest: None,
                preview_sha256: None,
            };
            match store.lookup_photo_receipt(&parent_lookup, &pending_suppresses) {
                Ok(PhotoReceiptMatch::OwnerSuppressed { match_kind, record }) => {
                    let _ = fs::remove_dir_all(&dir);
                    drop(coordinate_lock);
                    return Ok(CollectionPhotoReceiptOutcome::SuppressedByOwner {
                        coordinate: record.coordinate(),
                        match_kind,
                        digests: record.digests.unwrap_or(digests),
                    });
                }
                Ok(_) => {}
                Err(err) => {
                    let _ = fs::remove_dir_all(&dir);
                    drop(coordinate_lock);
                    return Err(map_photo_receipt_error(err));
                }
            }
        }

        let receipt_req = PhotoReceiptRequest {
            source_ref: PhotoSourceRef {
                alias: primary_alias.clone(),
                collection: Some(req.collection.clone()),
                coordinate: coord.clone(),
                facet: req.facet.map(str::to_owned),
                folder_event: req.folder_event_link.clone(),
            },
            additional_aliases: additional_aliases.clone(),
            received_at: receipt.received_at.clone(),
            receipt_id: Some(receipt_id.clone()),
            rendition: req.rendition.clone(),
            digests: digests.clone(),
        };
        let recorded =
            corroboration::record(journal, store, &receipt_req, req.conditional_face_check);
        match recorded {
            Ok(PhotoReceiptOutcome::Recorded(_)) => {
                drop(coordinate_lock);
                sync_segment_ancestors(journal, &dir)?;
                return Ok(CollectionPhotoReceiptOutcome::Received {
                    coordinate: coord,
                    receipt_id,
                    digests,
                    rendition: req.rendition.clone(),
                    duplicate: false,
                    linked_existing: false,
                    written_filename: retained_original
                        .as_ref()
                        .map_or_else(|| LIBRARY_PHOTO_RAW.to_owned(), |(file, _, _)| file.clone()),
                });
            }
            Ok(PhotoReceiptOutcome::LinkedExisting { record, .. }) => {
                if record.coordinate() != coord {
                    let _ = fs::remove_dir_all(&dir);
                }
                drop(coordinate_lock);
                return Ok(CollectionPhotoReceiptOutcome::AlreadyReceived {
                    coordinate: record.coordinate(),
                    receipt_id: record.receipt_id,
                    digests: record.digests.unwrap_or(digests),
                    rendition: record.rendition.unwrap_or_else(|| req.rendition.clone()),
                    linked_existing: true,
                });
            }
            Ok(PhotoReceiptOutcome::SuppressedByOwner { match_kind, record }) => {
                let _ = fs::remove_dir_all(&dir);
                drop(coordinate_lock);
                return Ok(CollectionPhotoReceiptOutcome::SuppressedByOwner {
                    coordinate: record.coordinate(),
                    match_kind,
                    digests: record.digests.unwrap_or(digests),
                });
            }
            Ok(PhotoReceiptOutcome::AlreadySettledLeftOut(record)) => {
                let _ = fs::remove_dir_all(&dir);
                drop(coordinate_lock);
                return Ok(CollectionPhotoReceiptOutcome::AlreadyReceived {
                    coordinate: record.coordinate(),
                    receipt_id: record.receipt_id,
                    digests: record.digests.unwrap_or(digests),
                    rendition: record.rendition.unwrap_or_else(|| req.rendition.clone()),
                    linked_existing: false,
                });
            }
            Err(err) => {
                let _ = fs::remove_dir_all(&dir);
                drop(coordinate_lock);
                return Err(map_photo_receipt_error(err));
            }
        }
    }

    Err(PhotoCopyError::Retry(
        "could not allocate a free photo segment after retries".into(),
    ))
}

#[cfg(test)]
type CollectionPublishHook = Box<dyn FnMut(&Path)>;

#[cfg(test)]
thread_local! {
    /// Runs while `receive_collection_photo` holds `SegmentMutation` right after
    /// `publish_durable_directory` and before `store.record_photo_receipt`.
    pub(crate) static AFTER_COLLECTION_PUBLISH: std::cell::RefCell<Option<CollectionPublishHook>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
thread_local! {
    /// Runs on this thread after a receipt saves its reservation, before publication.
    pub(crate) static AFTER_RECEIPT_SAVED: std::cell::RefCell<Option<Box<dyn FnMut()>>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn settled_photo_copy(
    journal: &Path,
    day: &str,
    segment: &str,
) -> Result<Option<CopyIngestOutcome>, String> {
    let dir =
        SegmentDir::resolve(journal, day, segment, PHOTOS_SOURCE).map_err(|e| e.to_string())?;
    let Some(proof) = read_json::<serde_json::Value>(dir.path(), LIBRARY_PHOTO_RESULT)? else {
        return Ok(None);
    };
    Ok(
        match serde_json::from_value::<Disposition>(proof).map_err(|e| e.to_string())? {
            Disposition::Pending | Disposition::CopyUnavailable => None,
            Disposition::Kept { .. } => Some(CopyIngestOutcome::Landed {
                day: day.to_owned(),
                stream: PHOTOS_SOURCE.to_owned(),
                segment: segment.to_owned(),
            }),
            Disposition::LeftOut { reason } => Some(CopyIngestOutcome::LeftOut { reason }),
        },
    )
}
