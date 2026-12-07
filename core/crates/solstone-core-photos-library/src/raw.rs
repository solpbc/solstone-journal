// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Receipt of library stills and the matching media Sense operation.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::holding::{
    CopyAssetLookup, WantedAssetStatus, WantedStateFile, load_wanted_state, lock_holding,
    lookup_asset_for_copy, receipt_allowed, save_wanted_state,
};
use crate::keep::{
    CopyIngestOutcome, CopyMetadataOverride, read_device_name, update_device_last_upload,
    validate_jpeg,
};
use crate::received::{PhotoReceipt, id_hash, lookup_received, record_received};
use jiff::{SignedDuration, Timestamp, civil::DateTime, tz::TimeZone};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use solstone_core_callosum::{
    DeviceIngestEvent, DurableEvent, FileDescriptor, append_durable_event,
};
use solstone_core_format::content::{
    LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ as READING, LIBRARY_PHOTO_RESULT,
};
use solstone_core_import_sources::image::PhotoVisionOutcome;
use solstone_core_journal_io::locking::LockOptions;
use solstone_core_journal_io::{
    AtomicWriteOptions, atomic_replace, create_directory_with_mode, entry,
};
use solstone_core_segment::photo_observation::library_photo_is_private;
use solstone_core_segment::{PHOTOS_SOURCE, SegmentDir};

mod sense;
#[cfg(test)]
pub(crate) use sense::process_with;
pub use sense::{
    process_raw_photo, process_raw_photo_batch, process_raw_photo_batch_with,
    process_raw_photo_batch_with_admission, process_raw_photo_with,
};

const FILE_MODE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };
const MAX_JPEG_BYTES: u64 = 2 * 1024 * 1024;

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

#[derive(Serialize, Deserialize)]
struct Input {
    asset_id: String,
    cloud_id: Option<String>,
    cid: String,
    device: Option<String>,
    sha256: String,
    bytes: u64,
    receipt: PhotoReceipt,
    metadata: CopyAssetLookup,
    overrides: Option<CopyMetadataOverride>,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Disposition {
    Pending,
    CopyUnavailable,
    Kept {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        retry_after: Option<i64>,
        #[serde(default)]
        retry_faces: bool,
    },
    LeftOut {
        reason: String,
    },
}

fn write_json<T: Serialize>(dir: &Path, name: &str, value: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    atomic_replace(dir.join(name), &bytes, FILE_MODE).map_err(|e| e.to_string())
}

fn write_result(dir: &Path, input: &Input, result: &Disposition) -> Result<(), String> {
    let mut proof = serde_json::to_value(result).map_err(|e| e.to_string())?;
    // The standard device_ingest contains the fingerprint. Its receipt instant
    // plus the segment binds even a negative verdict without retaining metadata.
    proof["receipt_id"] = serde_json::json!(input.receipt.receipt_id);
    // An archive can omit the event while the raw input is still being cleaned
    // up. Its original sending-device identity is needed to repair that event.
    proof["ingest_cid"] = serde_json::Value::String(input.cid.clone());
    if matches!(result, Disposition::Kept { .. }) {
        let stamp = crate::holding::file_fingerprint(&dir.join("original.jpg"))
            .map_err(|e| e.to_string())?
            .ok_or("missing kept pixels")?;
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
        && (dir.join("original.jpg").is_file() || dir.join("photo_observation.json").is_file())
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
        files: vec![FileDescriptor {
            submitted: LIBRARY_PHOTO_RAW.into(),
            written: LIBRARY_PHOTO_RAW.into(),
            size: bytes,
            sha256: sha256.to_owned(),
            extra: Default::default(),
        }],
    };
    append_durable_event(dir, &DurableEvent::DeviceIngest(ingest)).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum CustodyMode {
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
        for f in &e.files {
            if f.written != LIBRARY_PHOTO_RAW {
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
        || obs.source.artifact_selector != "original.jpg"
        || obs.source.source_sha256 != receipt.source_sha256
    {
        return Ok(false);
    }
    kept_pixels_match(
        &dir.join("original.jpg"),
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
    let Some(stamp) = crate::holding::file_fingerprint(&dir.join("original.jpg"))
        .map_err(|e| RebuildError::Transient(e.to_string()))?
    else {
        return Ok(RebuildOutcome::NotFinished);
    };
    let disposition = rebuilt_kept_disposition(&obs);
    let mut proof =
        serde_json::to_value(&disposition).map_err(|e| RebuildError::Transient(e.to_string()))?;
    proof["receipt_id"] = serde_json::json!(receipt.receipt_id);
    proof["ingest_cid"] = serde_json::Value::String(cid.clone());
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

pub(super) fn custody_present(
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
            if input.receipt != *receipt
                || receipt.source_sha256.as_ref() != Some(&input.sha256)
                || !pixel.is_file()
            {
                return Ok(false);
            }
            if verify_bytes {
                sense::verify_revision(&pixel, &input)?;
            }
        }
        Some("kept" | "left_out")
            if proof["receipt_id"].as_str() == receipt.receipt_id.as_deref()
                && receipt.receipt_id.is_some() =>
        {
            if proof["status"] == "kept" {
                let pixel = dir.join("original.jpg");
                let Some(obs) =
                    solstone_core_segment::photo_observation::read_photo_observation(&dir)
                else {
                    return Ok(false);
                };
                if obs.source.source_sha256 != receipt.source_sha256
                    || !kept_pixels_match(&pixel, &proof, receipt, verify_bytes)?
                {
                    return Ok(false);
                }
            }
        }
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
            }
        }
        Ok(None) => {
            if !eligible_directory(&dir)
                || !solstone_core_segment::photo_observation::library_photo_processing_files_absent(
                    &dir,
                )
                || !(dir.join("original.jpg").is_file()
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
            }
        }
        Err(_) => {}
    }
    Ok(())
}
pub(crate) fn ledger_suppresses(journal: &Path, receipt: &PhotoReceipt) -> bool {
    receipt.receipt_id.is_none()
        || receipt.owner_suppressed
        || removed_by_owner(journal, receipt)
        || custody_present(journal, receipt, CustodyMode::CachedLedgerKeep).unwrap_or(false)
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

/// Only release artifacts owned by this unresolved photo.
fn cleanup_raw(dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Ok(());
    }
    for name in [READING, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_INPUT] {
        unlink(dir, name)?;
    }
    sync_directory(dir)
}

fn rollback_publication(journal: &Path, dir: &Path, receipt: &PhotoReceipt) -> Result<(), String> {
    // This branch is possible only after the importer began materializing a
    // positive read in this newly allocated segment. Leave independent media.
    for name in [
        "original.jpg",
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
    let crops = dir.join(format!(
        "{}-crops",
        solstone_core_entity::faceprints::accumulation::source_prefix("original.jpg")
    ));
    if crops.try_exists().map_err(|e| e.to_string())? {
        fs::remove_dir_all(crops).map_err(|e| e.to_string())?;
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
    if input.receipt != *receipt || input.asset_id != asset {
        return Ok(());
    }
    match read_json::<Disposition>(&dir, LIBRARY_PHOTO_RESULT)? {
        Some(Disposition::Kept { .. })
            if custody_present(journal, receipt, CustodyMode::CachedStrict)? =>
        {
            record_received(journal, asset, input.cloud_id.as_deref(), receipt)
                .map_err(|e| e.to_string())?;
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
    if input.receipt != receipt {
        // The previous reservation no longer owns this coordinate.
        wanted.remove(asset);
        return Ok(());
    }
    let current = lookup_asset_for_copy(journal, asset)?;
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
                    record_received(journal, asset, input.cloud_id.as_deref(), &receipt)
                        .map_err(|e| e.to_string())?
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
    if !permitted
        || matches!(
            state.attention_reason.as_deref(),
            Some("access_limited" | "access_off")
        )
    {
        cancel_revision(journal, asset, &receipt, "selection_changed")?;
        wanted.remove(asset);
        return Ok(());
    }
    let current = current.expect("selected asset has metadata");
    let cloud = current.cloud_id.clone().or_else(|| input.cloud_id.clone());
    if let Some(ref cloud) = cloud {
        let already = lookup_received(journal, asset, Some(cloud))
            .map_err(|e| e.to_string())?
            .is_some()
            || matches!(wanted.status(asset,Some(cloud)),Some(WantedAssetStatus::Received{receipt:owner,..}) if *owner!=receipt && owner.received_at<=receipt.received_at);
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

fn received_before(
    journal: &Path,
    asset: &str,
    cloud: Option<&str>,
    wanted: &WantedStateFile,
) -> Result<Option<CopyIngestOutcome>, String> {
    if let Some(receipt) = lookup_received(journal, asset, cloud).map_err(|e| e.to_string())? {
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
        return Ok(Some(prior));
    }
    if let Some(status) = wanted.status(asset, cloud) {
        match status {
            WantedAssetStatus::Received { receipt, .. }
                if custody_present(journal, receipt, CustodyMode::VerifyStrict)? =>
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
            } => {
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
            WantedAssetStatus::NoiseDropped { .. }
            | WantedAssetStatus::OthersNoFaceMatch { .. } => {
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
    let metadata = lookup_asset_for_copy(journal, asset)?;
    let cloud = metadata
        .as_ref()
        .and_then(|m| m.cloud_id.as_deref())
        .or(cloud_id)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    // The receipt touches only its own asset. Selection changes reach other
    // pending photos through the lease and through Sense before it decides.
    let mut wanted = load_wanted_state(journal)?;
    if let Some(prior) = received_before(journal, asset, cloud.as_deref(), &wanted)? {
        return Ok(prior);
    }
    receipt_allowed(journal, metadata.as_ref())?;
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
            asset, receipt.day, receipt.stream, receipt.segment, receipt.received_at, sha256
        ),
    ));
    let input = Input {
        asset_id: asset.to_owned(),
        cloud_id: cloud,
        cid: cid.to_owned(),
        device: read_device_name(journal, cid),
        sha256,
        bytes: jpeg.len() as u64,
        receipt: receipt.clone(),
        metadata,
        overrides: overrides.cloned(),
    };
    let parent = dir.parent().ok_or("missing photo stream")?;
    create_directory_with_mode(parent, 0o700).map_err(|e| e.to_string())?;
    let stage = stage_path(&dir, asset);
    // An unacknowledged partial attempt can be abandoned by this same lease.
    if stage.try_exists().map_err(|e| e.to_string())? {
        fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
    }
    wanted.set(
        asset.to_owned(),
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
