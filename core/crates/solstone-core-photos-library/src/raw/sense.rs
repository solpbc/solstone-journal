// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Common media Sense handler for received library stills.
use super::{
    CustodyMode, Disposition, Input, RebuildError, RebuildOutcome, SavedRead,
    cancel_collection_revision, cancel_revision, eligible_directory, finished_keep_matches,
    has_explicit_import_attachment, matching_ingest_cid, read_image_meta_optional, read_json,
    rebuild_kept_result_if_absent, record_kept_receipt_atomic, retire_missing_result_keep,
    rollback_publication, segment_dir, sync_directory, unlink, unlink_pending_originals,
    write_json, write_result,
};
use crate::holding::{
    WantedAssetStatus, load_holding_state, load_wanted_state, lock_holding,
    lookup_asset_for_copy_with_alias, save_wanted_state,
};
use crate::keep::{enrich_image_meta, photo_options};
use crate::received::{PhotoReceipt, id_hash};
use crate::types::DecisionKind;
use jiff::{Timestamp, tz::TimeZone};
use sha2::{Digest, Sha256};
use solstone_core_entity::TrustLockError;
use solstone_core_entity::faceprints::{
    photo_faces_active,
    photo_match::{
        IndexLoadError, MeetingFaceIndex, load_meeting_face_index, try_load_meeting_face_index,
    },
};
use solstone_core_format::content::{
    LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_READ as READING, LIBRARY_PHOTO_RESULT,
};
use solstone_core_format::photo_collection::PhotoSegmentCoordinate;
use solstone_core_import::publish::{NativePublicationOperations, PublicationOperations};
use solstone_core_import_sources::image::{
    ImageImportError, SystemWireClient, WireClient, finish_library_photo, prepare_library_photo,
};
use solstone_core_import_sources::photo_faces::{
    DetectedPhotoFaces, PhotoFaceDetector, PhotoFaceError, SystemPhotoFaceDetector,
    match_detected_photo_faces,
};
use solstone_core_journal_io::locking::{LockOptions, hold_lock};
use solstone_core_journal_io::{contained_path, create_directory_with_mode, same_directory};
use solstone_core_segment::photo_observation::{
    BelongingClass, MAX_PHOTO_OBSERVATION_RETRIES, PhotoObservationResolution,
    PhotoObservationState, THINKING_OFF_RETRY_DELAY_SECS, has_retryable_pixel_file,
    is_library_photo_original_filename, is_safe_photo_selector,
    library_photo_processing_files_absent, photo_observation_needs_retry_at,
    photo_observation_retry_delay_secs, resolve_photo_observation,
};
use solstone_core_segment::photo_receipt::{
    JournalPhotoReceiptStore, PhotoReceiptOutcome, ReceiptAliasKey,
};
use solstone_core_segment::{PHOTOS_SOURCE, SegmentDir};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

/// Collection-level pause gate checked by Sense for collection-scoped photos.
/// Isolates watched-folder and scoped-library work from Apple Photos holding pause.
pub(crate) fn collection_photo_paused(
    journal: &Path,
    collection_hash: Option<&str>,
) -> Result<bool, String> {
    crate::collections::is_collection_paused_by_hash(journal, collection_hash)
}

/// Collection-level settlement hook invoked after Sense finishes a collection
/// photo revision (`Kept` or `LeftOut`), strictly outside `SegmentMutation`.
pub(crate) fn collection_photo_settled(
    journal: &Path,
    collection_hash: &str,
    _primary_alias: &ReceiptAliasKey,
    receipt_id: Option<&str>,
    result: &Disposition,
) -> Result<(), String> {
    let (kept, left_out_reason) = match result {
        Disposition::Kept { .. } => (true, None),
        Disposition::LeftOut { reason } => (false, Some(reason.as_str())),
        Disposition::Pending | Disposition::CopyUnavailable => return Ok(()),
    };
    crate::collections::record_collection_photo_settled(
        journal,
        collection_hash,
        receipt_id,
        kept,
        left_out_reason,
    )
}

/// Longest wait for the entity trust lock while holding the Photos lock, which
/// receipts and leases also take. A longer hold defers the photo to a later pass.
const TRUST_WAIT_UNDER_HOLDING: Duration = Duration::from_millis(250);

fn kept(
    observation: &solstone_core_segment::photo_observation::PhotoObservation,
    failed_faces: bool,
) -> Disposition {
    let retry_vision = match observation.state {
        PhotoObservationState::ThinkingOff => true,
        PhotoObservationState::Pending | PhotoObservationState::TransientFailure => {
            observation.retry_count < MAX_PHOTO_OBSERVATION_RETRIES
        }
        PhotoObservationState::Ready | PhotoObservationState::AnalysisUnavailable => false,
    };
    let retry_faces = failed_faces && observation.retry_count < MAX_PHOTO_OBSERVATION_RETRIES;
    let retry = retry_vision || retry_faces;
    let delay = if observation.state == PhotoObservationState::ThinkingOff && !retry_faces {
        THINKING_OFF_RETRY_DELAY_SECS
    } else if observation.state == PhotoObservationState::ThinkingOff {
        60i64.saturating_mul(1i64 << observation.retry_count.min(6))
    } else {
        photo_observation_retry_delay_secs(observation.state, observation.retry_count)
    };
    Disposition::Kept {
        retry_after: retry.then(|| Timestamp::now().as_second().saturating_add(delay)),
        retry_faces,
    }
}

pub fn process_raw_photo(journal: &Path, path: &Path) -> Result<bool, String> {
    process_raw_photo_with(
        journal,
        path,
        &SystemWireClient,
        &SystemPhotoFaceDetector,
        &|| false,
    )
}

pub fn process_raw_photo_with(
    journal: &Path,
    path: &Path,
    wire: &dyn WireClient,
    detector: &dyn PhotoFaceDetector,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<bool, String> {
    process_with(
        journal,
        path,
        wire,
        detector,
        &NativePublicationOperations,
        cancelled,
    )
}

/// Process only images already admitted by the same media Sense worker.
/// Bounded groups amortize the face helper's model loads; each image still
/// has its own permission, revision, publication and failure boundary.
pub fn process_raw_photo_batch(journal: &Path, paths: &[PathBuf]) -> Vec<Result<bool, String>> {
    process_raw_photo_batch_with(
        journal,
        paths,
        &SystemWireClient,
        &SystemPhotoFaceDetector,
        &|| false,
    )
}

pub fn process_raw_photo_batch_with(
    journal: &Path,
    paths: &[PathBuf],
    wire: &dyn WireClient,
    detector: &dyn PhotoFaceDetector,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Vec<Result<bool, String>> {
    process_raw_photo_batch_with_admission(journal, paths, wire, detector, cancelled, &|| true)
}

/// The parent can take the shared worker back for a higher-priority arrival.
/// Observe its grant between revisions, preserving any completed reading.
pub fn process_raw_photo_batch_with_admission(
    journal: &Path,
    paths: &[PathBuf],
    wire: &dyn WireClient,
    detector: &dyn PhotoFaceDetector,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
    admitted: &dyn Fn() -> bool,
) -> Vec<Result<bool, String>> {
    let mut results = Vec::with_capacity(paths.len());
    for group in paths.chunks(solstone_core_format::content::LIBRARY_PHOTO_BATCH_MAX) {
        if cancelled() || !admitted() {
            results.resize(results.len() + group.len(), Ok(false));
            continue;
        }
        let batch_index = if group.len() > 1 {
            current_face_index(journal).ok().flatten()
        } else {
            None
        };
        let Some(index) = batch_index else {
            results.extend(group.iter().map(|path| {
                if admitted() {
                    process_raw_photo_with(journal, path, wire, detector, cancelled)
                } else {
                    Ok(false)
                }
            }));
            continue;
        };
        let mut candidates = Vec::new();
        let mut revisions = HashMap::new();
        let mut failures = HashMap::new();
        for path in group {
            if cancelled() || !admitted() {
                break;
            }
            match should_batch_faces(journal, path, wire, cancelled) {
                Ok(Some((pixel_source, revision))) => {
                    revisions.insert(pixel_source.clone(), revision);
                    candidates.push(pixel_source);
                }
                Ok(None) => {}
                Err(e) => {
                    failures.insert(path.clone(), e);
                }
            }
        }
        let mut batch = HashMap::new();
        if !candidates.is_empty()
            && !cancelled()
            && admitted()
            && photo_faces_active(journal).unwrap_or(false)
        {
            match detector.detect_photos_batch(&candidates, Some(journal), true) {
                Ok(entries) => batch.extend(entries),
                Err(err) => batch.extend(candidates.iter().map(|p| (p.clone(), Err(err.clone())))),
            }
        }
        let cached = BatchDetector {
            results: batch,
            revisions,
            inner: detector,
        };
        results.extend(group.iter().map(|p| match failures.remove(p) {
            Some(e) => Err(e),
            None if !admitted() => Ok(false),
            None => process_with_index(
                journal,
                p,
                wire,
                &cached,
                &NativePublicationOperations,
                cancelled,
                Some(&index),
            ),
        }));
    }
    results
}

struct BatchDetector<'a> {
    results: HashMap<PathBuf, Result<DetectedPhotoFaces, PhotoFaceError>>,
    revisions: HashMap<PathBuf, String>,
    inner: &'a dyn PhotoFaceDetector,
}
impl PhotoFaceDetector for BatchDetector<'_> {
    fn detect_photo(
        &self,
        path: &Path,
        journal: Option<&Path>,
        with_crops: bool,
    ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
        if let (Some(result), Some(revision)) = (self.results.get(path), self.revisions.get(path)) {
            let bytes = fs::read(path).map_err(|e| e.to_string())?;
            if *revision != format!("{:x}", Sha256::digest(bytes)) {
                return Err("photo input revision changed during batch".into());
            }
            return result.clone();
        }
        self.inner.detect_photo(path, journal, with_crops)
    }
}

// Ordinary library stills that vision rejects need no face work. Persist the
// accepted reading before the batch so the normal per-item worker reuses it.
fn should_batch_faces(
    journal: &Path,
    path: &Path,
    wire: &dyn WireClient,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<Option<(PathBuf, String)>, String> {
    let dir = path.parent().ok_or("missing raw photo directory")?;
    let Some(input) = read_json::<Input>(dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(None);
    };
    if !same_directory(&segment_dir(journal, &input.receipt)?, dir).map_err(|e| e.to_string())?
        || path.file_name().and_then(|n| n.to_str()) != Some(LIBRARY_PHOTO_RAW)
    {
        return Err("photo segment identity changed".into());
    }
    let is_collection = input.collection_source.is_some();
    let job_key = match &input.collection_source {
        Some(cs) => cs.primary_alias.alias_key_hash(),
        None => input.asset_id.clone(),
    };
    let _job = job_lock(journal, &job_key)?;
    {
        let _holding = if is_collection {
            None
        } else {
            Some(lock_holding(journal)?)
        };
        if cancelled()
            || !input_authorized(journal, dir, &input)?
            || !eligible_directory(dir)
            || !path.is_file()
        {
            return Ok(None);
        }
    }
    verify_or_request_replacement(journal, path, &input)?;
    let pixel_source = input.pixel_source_path(dir);
    let expected_sha = input.expected_kept_sha256().to_owned();
    if input.metadata.decision == Some(DecisionKind::StageOthersFaceCheck) {
        return Ok(Some((pixel_source, expected_sha)));
    }
    if let Some(SavedRead { reading, .. }) = read_json::<SavedRead>(dir, READING)? {
        let keep = reading.reading().and_then(|r| r.belonging_class)
            != Some(BelongingClass::NoiseOrAccidental)
            || has_explicit_import_attachment(journal, &input.receipt)?;
        return Ok(keep.then_some((pixel_source, expected_sha)));
    }
    let (zone, opts) = photo_options(
        input
            .is_default_apple_library()
            .then_some(input.asset_id.as_str()),
        &Some(input.metadata.clone()),
        input.overrides.as_ref(),
        input
            .collection_source
            .as_ref()
            .and_then(|c| c.time_provenance),
    );
    let p = prepare_library_photo(
        &pixel_source,
        wire,
        &zone,
        &fallback_stamp(&input),
        opts,
        None,
    )
    .map_err(|e| e.to_string())?;
    let _holding = if is_collection {
        None
    } else {
        Some(lock_holding(journal)?)
    };
    if cancelled()
        || !input_authorized(journal, dir, &input)?
        || !eligible_directory(dir)
        || !path.is_file()
    {
        return Ok(None);
    }
    verify_revision(path, &input)?;
    let keep = p.vision.reading().and_then(|r| r.belonging_class)
        != Some(BelongingClass::NoiseOrAccidental)
        || has_explicit_import_attachment(journal, &input.receipt)?;
    write_json(
        dir,
        READING,
        &SavedRead {
            reading: p.vision,
            publishing: false,
        },
    )?;
    Ok(keep.then_some((pixel_source, expected_sha)))
}

fn revision_matches(path: &Path, input: &Input) -> Result<bool, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.to_string()),
    };
    if input.bytes != bytes.len() as u64 || input.sha256 != format!("{:x}", Sha256::digest(bytes)) {
        return Ok(false);
    }
    if let Some(retained_name) = input.retained_source_file.as_deref() {
        if !is_safe_photo_selector(retained_name)
            || !is_library_photo_original_filename(retained_name)
        {
            return Ok(false);
        }
        let (Some(expected_sha), Some(expected_bytes)) = (
            input.retained_source_sha256.as_deref(),
            input.retained_source_bytes,
        ) else {
            return Ok(false);
        };
        let Some(dir) = path.parent() else {
            return Ok(false);
        };
        let retained_bytes = match fs::read(dir.join(retained_name)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e.to_string()),
        };
        if expected_bytes != retained_bytes.len() as u64
            || expected_sha != format!("{:x}", Sha256::digest(retained_bytes))
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(super) fn verify_revision(path: &Path, input: &Input) -> Result<(), String> {
    if revision_matches(path, input)? {
        Ok(())
    } else {
        Err("photo input revision mismatch".into())
    }
}

// A direct upload may have released its staging copy. Rebuild only the
// derived preview, using the original and both digests from this revision.
pub(crate) fn restore_direct_preview(
    journal: &Path,
    path: &Path,
    input: &Input,
) -> Result<(), String> {
    let dir = segment_dir(journal, &input.receipt)?;
    let name = input
        .retained_source_file
        .as_deref()
        .filter(|s| is_safe_photo_selector(s) && is_library_photo_original_filename(s))
        .ok_or("missing retained original")?;
    let original = dir.join(name);
    let meta = fs::symlink_metadata(&original).map_err(|e| e.to_string())?;
    if !meta.is_file()
        || meta.len() > super::ORIGINAL_MAX_BYTES
        || Some(meta.len()) != input.retained_source_bytes
    {
        return Err("invalid retained original".into());
    }
    let bytes = fs::read(original).map_err(|e| e.to_string())?;
    if Some(bytes.len() as u64) != input.retained_source_bytes
        || Some(format!("{:x}", Sha256::digest(&bytes))) != input.retained_source_sha256
    {
        return Err("retained original changed".into());
    }
    let format = image::guess_format(&bytes).map_err(|e| e.to_string())?;
    let preview = super::preview_from_original(&bytes, format).map_err(|e| e.to_string())?;
    if preview.len() as u64 != input.bytes
        || format!("{:x}", Sha256::digest(&preview)) != input.sha256
    {
        return Err("preview revision changed".into());
    }
    let _lock = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        &dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    let parent = path.parent().ok_or("missing photo segment")?;
    if path.file_name().and_then(|n| n.to_str()) != Some(LIBRARY_PHOTO_RAW)
        || !same_directory(&dir, parent).map_err(|e| e.to_string())?
        || !eligible_directory(&dir)
        || !read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)?.is_some_and(|live| {
            live.receipt.same_receipt(&input.receipt)
                && live.sha256 == input.sha256
                && live.retained_source_sha256 == input.retained_source_sha256
        })
        || !has_explicit_import_attachment(journal, &input.receipt)?
    {
        return Err("photo input changed during preview repair".into());
    }
    let expected = dir.join(LIBRARY_PHOTO_RAW);
    super::atomic_replace(&expected, &preview, super::FILE_MODE).map_err(|e| e.to_string())?;
    sync_directory(&dir)?;
    verify_revision(&expected, input)
}

fn verify_or_request_replacement(journal: &Path, path: &Path, input: &Input) -> Result<(), String> {
    if revision_matches(path, input)? {
        return Ok(());
    }
    if let Some(cs) = &input.collection_source {
        if has_explicit_import_attachment(journal, &input.receipt)? {
            let repair = restore_direct_preview(journal, path, input);
            if repair.is_err() {
                let dir = segment_dir(journal, &input.receipt)?;
                let _lock = solstone_core_segment::output_attempt::SegmentMutation::acquire(
                    &dir,
                    LockOptions::default(),
                )
                .map_err(|e| e.to_string())?;
                if eligible_directory(&dir)
                    && let Some(mut live) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)?
                    && live.receipt.same_receipt(&input.receipt)
                    && let Some(proof) = read_json::<serde_json::Value>(&dir, LIBRARY_PHOTO_RESULT)?
                    && proof["status"] == "pending"
                    && !revision_matches(path, input)?
                {
                    live.needs_original = true;
                    write_json(&dir, LIBRARY_PHOTO_INPUT, &live)?;
                }
            }
            return repair;
        }
        if !revision_matches(path, input)?
            && !super::removed_by_owner(journal, &input.receipt)
            && let Some(receipt_id) = input.receipt.receipt_id.as_deref()
        {
            let coord = PhotoSegmentCoordinate {
                day: input.receipt.day.clone(),
                stream: input.receipt.stream.clone(),
                segment: input.receipt.segment.clone(),
            };
            cancel_collection_revision(
                journal,
                &coord,
                receipt_id,
                &cs.primary_alias,
                "copy_corrupt",
            )?;
        }
        return Err("photo copy is unavailable; another copy is needed".into());
    }
    let _holding = lock_holding(journal)?;
    let mut wanted = load_wanted_state(journal)?;
    if matches!(wanted.assets.get(&input.asset_id),Some(WantedAssetStatus::Received{receipt,..}) if receipt.same_receipt(&input.receipt))
        && !revision_matches(path, input)?
        && !super::removed_by_owner(journal, &input.receipt)
    {
        cancel_revision(journal, &input.asset_id, &input.receipt, "copy_corrupt")?;
        wanted.remove(&input.asset_id);
        save_wanted_state(journal, &wanted)?;
    }
    Err("photo copy is unavailable; another copy is needed".into())
}

fn fallback_stamp(input: &Input) -> String {
    // Placement may step past another photo; preserve the original fallback
    // instant in source metadata instead of teaching it the allocated clock.
    input
        .receipt
        .received_at
        .parse::<Timestamp>()
        .map(|stamp| {
            stamp
                .to_zoned_datetime(
                    input
                        .metadata
                        .timezone
                        .as_deref()
                        .and_then(|s| TimeZone::get(s).ok())
                        .unwrap_or(TimeZone::UTC),
                )
                .strftime("%Y%m%d_%H%M%S")
                .to_string()
        })
        .unwrap_or_default()
}

// A conditional admission and subsequent profile suggestion use the same
// detections. Re-check the current meeting index at each decision boundary.
struct Detection<'a> {
    detector: &'a dyn PhotoFaceDetector,
    path: &'a Path,
    result: OnceLock<Result<DetectedPhotoFaces, PhotoFaceError>>,
}
impl PhotoFaceDetector for Detection<'_> {
    fn detect_photo(
        &self,
        image: &Path,
        journal: Option<&Path>,
        _crops: bool,
    ) -> Result<DetectedPhotoFaces, PhotoFaceError> {
        self.result
            .get_or_init(|| {
                let target = if self.path.is_file() {
                    self.path
                } else {
                    image
                };
                self.detector.detect_photo(target, journal, true)
            })
            .clone()
    }
}

fn input_authorized(journal: &Path, dir: &Path, input: &Input) -> Result<bool, String> {
    if input.collection_source.is_some() {
        collection_photo_authorized(journal, dir, input)
    } else {
        authorized(journal, input)
    }
}

fn collection_photo_authorized(journal: &Path, dir: &Path, input: &Input) -> Result<bool, String> {
    let Some(cs) = input.collection_source.as_ref() else {
        return Ok(false);
    };
    if collection_photo_paused(journal, Some(&cs.collection_hash))?
        && !has_explicit_import_attachment(journal, &input.receipt)?
    {
        return Ok(false);
    }
    let Some(live) = read_json::<Input>(dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(false);
    };
    if !live.receipt.same_receipt(&input.receipt)
        || live.metadata != input.metadata
        || live.cloud_id != input.cloud_id
        || live.collection_source != input.collection_source
        || live.retained_source_file != input.retained_source_file
        || live.retained_source_sha256 != input.retained_source_sha256
        || live.retained_source_bytes != input.retained_source_bytes
    {
        return Ok(false);
    }
    let coord = PhotoSegmentCoordinate {
        day: input.receipt.day.clone(),
        stream: input.receipt.stream.clone(),
        segment: input.receipt.segment.clone(),
    };
    let store = JournalPhotoReceiptStore::new(journal);
    let rec = match store
        .lookup_raw_alias(&cs.primary_alias)
        .map_err(|e| e.to_string())?
    {
        Some(rec) => Some(rec),
        None => {
            // Re-check inside SegmentMutation so a concurrent in-flight
            // receive_collection_photo that just published the directory and is
            // writing its receipt is never retired as an orphan.
            let _coord_guard = solstone_core_segment::output_attempt::SegmentMutation::acquire(
                dir,
                LockOptions::default(),
            )
            .map_err(|e| e.to_string())?;
            if !eligible_directory(dir) || !dir.join(LIBRARY_PHOTO_INPUT).is_file() {
                return Ok(false);
            }
            match store
                .lookup_raw_alias(&cs.primary_alias)
                .map_err(|e| e.to_string())?
            {
                Some(rec) => Some(rec),
                None => {
                    if read_json::<SavedRead>(dir, READING)?.is_some_and(|r| r.publishing) {
                        rollback_publication(journal, dir, &input.receipt)?;
                    }
                    write_result(dir, input, &Disposition::CopyUnavailable)?;
                    super::cleanup_raw(dir)?;
                    return Ok(false);
                }
            }
        }
    };
    let Some(rec) = rec else {
        return Ok(false);
    };
    if rec.owner_suppressed {
        if let Some(receipt_id) = input.receipt.receipt_id.as_deref() {
            cancel_collection_revision(
                journal,
                &coord,
                receipt_id,
                &cs.primary_alias,
                "owner_suppressed",
            )?;
        }
        return Ok(false);
    }
    if rec.coordinate() != coord {
        if let Some(receipt_id) = input.receipt.receipt_id.as_deref() {
            cancel_collection_revision(
                journal,
                &coord,
                receipt_id,
                &cs.primary_alias,
                "duplicate",
            )?;
        }
        return Ok(false);
    }
    if rec.receipt_id.is_some() && rec.receipt_id != input.receipt.receipt_id {
        return Ok(false);
    }
    if input.metadata.decision == Some(DecisionKind::StageOthersFaceCheck)
        && !photo_faces_active(journal)?
        && !has_explicit_import_attachment(journal, &input.receipt)?
    {
        if let Some(receipt_id) = input.receipt.receipt_id.as_deref() {
            cancel_collection_revision(
                journal,
                &coord,
                receipt_id,
                &cs.primary_alias,
                "face_check_off",
            )?;
        }
        return Ok(false);
    }
    Ok(!held_as_older_history(journal, &input.receipt.day))
}

/// Whether the owner paused work on older days and `day` is one. A policy that
/// can't be read holds nothing here; the scheduler holds on its own.
fn held_as_older_history(journal: &Path, day: &str) -> bool {
    crate::holding::read_thinking_and_band4(journal).1
        && solstone_core_system::daily_coverage::is_past_day(journal, day, Timestamp::now())
}

fn authorized(journal: &Path, input: &Input) -> Result<bool, String> {
    let state = load_holding_state(journal)?;
    let unpaired_submitter =
        crate::holding::is_unpaired_receipt_submitter(journal, &state, &input.cid);
    let mut authority = input.cid.clone();
    if !unpaired_submitter
        && crate::holding::device_attention_blocks_for_journal(journal, &state, Some(&input.cid))
    {
        let Some((canonical, _)) = lookup_asset_for_copy_with_alias(
            journal,
            Some(&input.cid),
            &input.asset_id,
            input.cloud_id.as_deref(),
        )?
        else {
            return Ok(false);
        };
        let Some(peer) = crate::holding::authorized_cloud_peer(
            journal,
            &state,
            &input.cid,
            &canonical,
            input.cloud_id.as_deref(),
        ) else {
            return Ok(false);
        };
        authority = peer;
    }
    if state.paused
        || !crate::photos_library_enabled(journal)
        || (!unpaired_submitter && crate::holding::scan_blocks_device(&state, Some(&authority)))
        || (unpaired_submitter && state.chosen_range.is_none())
    {
        return Ok(false);
    }
    let mut wanted = load_wanted_state(journal)?;
    crate::holding::reconcile_selection(journal, &mut wanted)?;
    if !matches!(wanted.assets.get(&input.asset_id),Some(WantedAssetStatus::Received{receipt,..}) if receipt.same_receipt(&input.receipt))
    {
        return Ok(false);
    }
    if input.metadata.decision == Some(DecisionKind::StageOthersFaceCheck)
        && !photo_faces_active(journal)?
    {
        cancel_revision(journal, &input.asset_id, &input.receipt, "face_check_off")?;
        super::record_face_withdrawal(&mut wanted, &input.asset_id);
        save_wanted_state(journal, &wanted)?;
        return Ok(false);
    }
    let dir = segment_dir(journal, &input.receipt)?;
    let Some(live) = read_json::<Input>(&dir, LIBRARY_PHOTO_INPUT)? else {
        return Ok(false);
    };
    if !live.receipt.same_receipt(&input.receipt)
        || live.metadata != input.metadata
        || live.cloud_id != input.cloud_id
    {
        return Ok(false);
    }
    if let Some(other) = crate::received::lookup_received_for_device(
        journal,
        &input.cid,
        &input.asset_id,
        input.submitter_local_id.as_deref(),
        input.cloud_id.as_deref(),
        state.had_unpaired_scanner,
    )
    .map_err(|e| e.to_string())?
        && !other.same_receipt(&input.receipt)
    {
        cancel_revision(journal, &input.asset_id, &input.receipt, "duplicate")?;
        wanted.remove(&input.asset_id);
        save_wanted_state(journal, &wanted)?;
        return Ok(false);
    }
    let current = lookup_asset_for_copy_with_alias(
        journal,
        Some(&input.cid),
        &input.asset_id,
        input.cloud_id.as_deref(),
    )?;
    let permitted = match current.as_ref() {
        Some((canonical, m)) => {
            // An unpaired submitter has no device record. An unrelated
            // device's attention must not turn that into deselection.
            if unpaired_submitter
                && crate::holding::device_attention_blocks_for_journal(
                    journal,
                    &state,
                    Some(&input.cid),
                )
            {
                let Some(peer) = crate::holding::authorized_cloud_peer(
                    journal,
                    &state,
                    &input.cid,
                    canonical,
                    input.cloud_id.as_deref(),
                ) else {
                    return Ok(false);
                };
                authority = peer;
            }
            m.decision == input.metadata.decision
                && crate::holding::copy_allowed_for_device(journal, &state, Some(&authority), m)
        }
        None => unpaired_submitter && crate::holding::copy_in_active_range(&state, &input.metadata),
    };
    if !permitted {
        cancel_revision(
            journal,
            &input.asset_id,
            &input.receipt,
            "selection_changed",
        )?;
        wanted.remove(&input.asset_id);
        save_wanted_state(journal, &wanted)?;
        return Ok(false);
    }
    Ok(!held_as_older_history(journal, &input.receipt.day))
}

fn finish(journal: &Path, dir: &Path, input: &Input, result: &Disposition) -> Result<(), String> {
    if input.collection_source.is_some() {
        match result {
            Disposition::Pending | Disposition::CopyUnavailable => {
                return Err("photo decision incomplete".into());
            }
            Disposition::Kept { .. } => {
                let _ = record_kept_receipt_atomic(journal, input)?;
                let now_ms = jiff::Timestamp::now().as_millisecond();
                for target_day in solstone_core_segment::visual_still::affected_days_for_segment(
                    &input.receipt.day,
                    &input.receipt.segment,
                ) {
                    let _ = solstone_core_segment::visual_still::mark_day_media_pending(
                        journal,
                        &target_day,
                        now_ms,
                        true,
                        "photo_kept",
                    );
                }
            }
            Disposition::LeftOut { .. } => {}
        }
        unlink_pending_originals(dir)?;
        for name in [READING, LIBRARY_PHOTO_RAW] {
            unlink(dir, name)?;
        }
        sync_directory(dir)?;
        unlink(dir, LIBRARY_PHOTO_INPUT)?;
        sync_directory(dir)?;
        solstone_core_journal_io::bump_stream_marker(journal, &input.receipt.day)
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    let mut wanted = load_wanted_state(journal)?;
    let status = match result {
        Disposition::Pending | Disposition::CopyUnavailable => {
            return Err("photo decision incomplete".into());
        }
        Disposition::Kept { .. } => {
            let _ = record_kept_receipt_atomic(journal, input)?;
            let now_ms = jiff::Timestamp::now().as_millisecond();
            for target_day in solstone_core_segment::visual_still::affected_days_for_segment(
                &input.receipt.day,
                &input.receipt.segment,
            ) {
                let _ = solstone_core_segment::visual_still::mark_day_media_pending(
                    journal,
                    &target_day,
                    now_ms,
                    true,
                    "photo_kept",
                );
            }
            WantedAssetStatus::Landed {
                day: input.receipt.day.clone(),
                stream: PHOTOS_SOURCE.to_owned(),
                segment: input.receipt.segment.clone(),
                at: input.receipt.received_at.clone(),
            }
        }
        Disposition::LeftOut { reason } if reason == "noise" => WantedAssetStatus::NoiseDropped {
            at: input.receipt.received_at.clone(),
            receipt: Some(input.receipt.clone()),
            cloud_id: input.cloud_id.clone(),
        },
        Disposition::LeftOut { reason } => WantedAssetStatus::OthersNoFaceMatch {
            reason: (reason != "others_no_face_match").then(|| reason.clone()),
            at: input.receipt.received_at.clone(),
            receipt: Some(input.receipt.clone()),
            cloud_id: input.cloud_id.clone(),
        },
    };
    // Keep the intent until raw cleanup is durable. A crash or a concurrent
    // source-off must never strand pixels under an already terminal wanted row.
    unlink_pending_originals(dir)?;
    for name in [READING, LIBRARY_PHOTO_RAW] {
        unlink(dir, name)?;
    }
    sync_directory(dir)?;
    if matches!(wanted.assets.get(&input.asset_id), Some(WantedAssetStatus::Received { receipt, .. }) if receipt.same_receipt(&input.receipt))
    {
        wanted.set(input.asset_id.clone(), status);
        if matches!(result,Disposition::LeftOut{reason} if reason=="others_no_face_match")
            && let Some((id, current)) = lookup_asset_for_copy_with_alias(
                journal,
                Some(&input.cid),
                &input.asset_id,
                input.cloud_id.as_deref(),
            )?
            && (id == input.asset_id
                || (input.cloud_id.is_some() && current.cloud_id == input.cloud_id))
            && current.decision == Some(DecisionKind::Keep)
        {
            super::reopen_face_check(journal, &mut wanted, &id, current.cloud_id.as_deref())?;
        }
        save_wanted_state(journal, &wanted)?;
    }
    unlink(dir, LIBRARY_PHOTO_INPUT)?;
    sync_directory(dir)?;
    solstone_core_journal_io::bump_stream_marker(journal, &input.receipt.day)
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn job_lock(
    journal: &Path,
    key: &str,
) -> Result<solstone_core_journal_io::locking::FileLock, String> {
    let lock_dir = contained_path(journal, "health/photo-processing").map_err(|e| e.to_string())?;
    create_directory_with_mode(&lock_dir, 0o700).map_err(|e| e.to_string())?;
    hold_lock(
        lock_dir.join(format!("{}.lock", &id_hash("asset", key)[..2])),
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())
}

// Entity archives are outside the segment's archive/visibility boundary. Only
// materialize crops and embeddings after a durable kept proof. A crash between
// these commits leaves retry_faces set. The first attempt reuses detections.
fn complete_kept_faces(
    journal: &Path,
    dir: &Path,
    input: &Input,
    detector: &dyn PhotoFaceDetector,
    cancelled: &(dyn Fn() -> bool + Sync + Send),
) -> Result<(), String> {
    let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    if cancelled()
        || !eligible_directory(dir)
        || !super::custody_present(journal, &input.receipt, CustodyMode::CachedStrict)?
    {
        return Ok(());
    }
    let Some(mut obs) = solstone_core_segment::photo_observation::read_photo_observation(dir)
    else {
        return Ok(());
    };
    if obs.faces_checked || !photo_faces_active(journal)? {
        return Ok(());
    }
    let face = solstone_core_import_sources::photo_faces::apply_photo_face_pass(
        journal,
        dir,
        &input.receipt.day,
        PHOTOS_SOURCE,
        &input.receipt.segment,
        &obs.source.artifact_selector,
        detector,
    )?;
    if !face.checked {
        return Ok(());
    }
    obs.faces = face.links;
    obs.faces_checked = true;
    obs.observation_revision = obs.observation_revision.saturating_add(1);
    obs.updated_at = solstone_core_time::utc_rfc3339(Timestamp::now());
    solstone_core_segment::photo_observation::write_photo_observation(dir, &obs)
        .map_err(|e| e.to_string())?;
    write_result(dir, input, &kept(&obs, false))?;
    solstone_core_journal_io::bump_stream_marker(journal, &input.receipt.day)
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn write_kept_result_checked(
    dir: &Path,
    disposition: &Disposition,
    expected_revision: Option<u64>,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<bool, String> {
    // Under the same segment deletion fence used for publishing observation
    // files, so a torn-down or concurrently retired segment can never acquire a
    // fresh kept verdict or retry marker.
    let guard = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    if !eligible_directory(dir) || cancelled() {
        return Ok(false);
    }
    let Some(previous) = read_json::<serde_json::Value>(dir, LIBRARY_PHOTO_RESULT)? else {
        return Ok(false);
    };
    if previous["status"] != "kept" {
        return Ok(false);
    }
    if let Some(expected) = expected_revision
        && !solstone_core_segment::photo_observation::read_photo_observation(dir)
            .is_some_and(|live| live.observation_revision == expected)
    {
        return Ok(false);
    }
    let mut result = serde_json::to_value(disposition).map_err(|e| e.to_string())?;
    result["receipt_id"] = previous["receipt_id"].clone();
    result["ingest_cid"] = previous["ingest_cid"].clone();
    if previous["cloud_peer_supply"] == true {
        result["cloud_peer_supply"] = previous["cloud_peer_supply"].clone();
    }
    result["original_file"] = previous["original_file"].clone();
    if !previous["artifact_selector"].is_null() {
        result["artifact_selector"] = previous["artifact_selector"].clone();
    }
    result["input_received_at"] = previous["input_received_at"].clone();
    write_json(dir, LIBRARY_PHOTO_RESULT, &result)?;
    drop(guard);
    Ok(true)
}

fn collection_hash_for_repair(
    journal: &Path,
    dir: &Path,
    obs: &solstone_core_segment::photo_observation::PhotoObservation,
) -> Result<Option<String>, String> {
    match read_image_meta_optional(dir) {
        Ok(Some(meta)) => {
            if let Some(chash) = meta
                .get("collection_hash")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                return Ok(Some(chash.to_owned()));
            }
        }
        Ok(None) | Err(RebuildError::Provenance(_)) => {}
        Err(RebuildError::Transient(detail)) => return Err(detail),
    }
    if obs.source.asset_id.is_none() {
        let coord = PhotoSegmentCoordinate {
            day: obs.source.day.clone(),
            stream: PHOTOS_SOURCE.to_owned(),
            segment: obs.source.segment.clone(),
        };
        let receipts = JournalPhotoReceiptStore::new(journal)
            .lookup_segment_receipts(&coord)
            .map_err(|e| e.to_string())?;
        if let Some(chash) = receipts.iter().find_map(|r| r.collection_hash.clone()) {
            return Ok(Some(chash));
        }
    }
    Ok(None)
}

fn repair_paused(
    journal: &Path,
    dir: &Path,
    obs: &solstone_core_segment::photo_observation::PhotoObservation,
    collection_hash: Option<&str>,
) -> Result<bool, String> {
    if let Some(chash) = collection_hash {
        if !collection_photo_paused(journal, Some(chash))? {
            return Ok(false);
        }
        let coord = PhotoSegmentCoordinate {
            day: obs.source.day.clone(),
            stream: PHOTOS_SOURCE.into(),
            segment: obs.source.segment.clone(),
        };
        let result = read_json::<serde_json::Value>(dir, LIBRARY_PHOTO_RESULT)?;
        let id = result.as_ref().and_then(|v| v["receipt_id"].as_str());
        Ok(!eligible_directory(dir) || !super::direct_import_at(journal, &coord, id)?)
    } else {
        Ok(load_holding_state(journal)?.paused)
    }
}

fn repair_legacy_photo(
    journal: &Path,
    dir: &Path,
    collection_hash: Option<&str>,
    wire: &dyn WireClient,
    detector: &dyn PhotoFaceDetector,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<bool, String> {
    let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(dir) else {
        return Ok(false);
    };
    if !obs.state.is_retryable() {
        return Ok(true);
    }
    if matches!(
        obs.state,
        PhotoObservationState::Pending | PhotoObservationState::TransientFailure
    ) && obs.retry_count >= MAX_PHOTO_OBSERVATION_RETRIES
    {
        if cancelled() || repair_paused(journal, dir, &obs, collection_hash)? {
            return Ok(false);
        }
        let settled = solstone_core_import_sources::image::settle_exhausted_photo_observation(
            journal,
            &obs.source.day,
            PHOTOS_SOURCE,
            &obs.source.segment,
            obs.observation_revision,
            &obs.source,
            cancelled,
        )
        .map_err(|e| e.to_string())?;
        return Ok(settled.is_some());
    }
    if !has_retryable_pixel_file(dir, &obs)
        || !photo_observation_needs_retry_at(&obs, Timestamp::now().as_second())
    {
        return Ok(true);
    }
    if cancelled() || repair_paused(journal, dir, &obs, collection_hash)? {
        return Ok(false);
    }
    match solstone_core_import_sources::image::retry_photo_observation_checked(
        journal,
        &obs.source.day,
        PHOTOS_SOURCE,
        &obs.source.segment,
        wire,
        detector,
        false,
        cancelled,
    ) {
        Ok(Some(_)) => Ok(true),
        Ok(None) => {
            if !cancelled()
                && matches!(
                    resolve_photo_observation(journal, &obs.reference()),
                    PhotoObservationResolution::Replaced
                )
            {
                let settled =
                    solstone_core_import_sources::image::settle_damaged_photo_observation(
                        journal,
                        &obs.source.day,
                        PHOTOS_SOURCE,
                        &obs.source.segment,
                        obs.observation_revision,
                        &obs.source,
                        "source image replaced",
                        cancelled,
                    )
                    .map_err(|e| e.to_string())?;
                return Ok(settled.is_some());
            }
            Ok(false)
        }
        Err(ImageImportError::UndecodableSource { detail, .. }) => {
            if cancelled() {
                return Ok(false);
            }
            let reason = format!("undecodable source image: {detail}");
            let settled = solstone_core_import_sources::image::settle_damaged_photo_observation(
                journal,
                &obs.source.day,
                PHOTOS_SOURCE,
                &obs.source.segment,
                obs.observation_revision,
                &obs.source,
                &reason,
                cancelled,
            )
            .map_err(|e| e.to_string())?;
            Ok(settled.is_some())
        }
        Err(error) => Err(error.to_string()),
    }
}

fn settle_provenance_failure_if_retryable(
    journal: &Path,
    dir: &Path,
    detail: &str,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) {
    if cancelled() {
        return;
    }
    if let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(dir)
        && obs.state.is_retryable()
        && let Err(error) = solstone_core_import_sources::image::settle_damaged_photo_observation(
            journal,
            &obs.source.day,
            PHOTOS_SOURCE,
            &obs.source.segment,
            obs.observation_revision,
            &obs.source,
            detail,
            cancelled,
        )
    {
        log::warn!(
            "failed settling photo observation after custody provenance error: day={} segment={} error={error}",
            obs.source.day,
            obs.source.segment
        );
    }
}

fn repair_kept(
    journal: &Path,
    dir: &Path,
    wire: &dyn WireClient,
    detector: &dyn PhotoFaceDetector,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<bool, String> {
    if !eligible_directory(dir) {
        return Ok(false);
    }
    let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(dir) else {
        return Ok(matches!(
            read_json::<Disposition>(dir, LIBRARY_PHOTO_RESULT)?,
            Some(Disposition::LeftOut { .. })
        ));
    };
    let segment = SegmentDir::resolve(journal, &obs.source.day, &obs.source.segment, PHOTOS_SOURCE)
        .map_err(|e| e.to_string())?;
    if !same_directory(segment.path(), dir).map_err(|e| e.to_string())? {
        return Err("photo repair identity changed".into());
    }
    let col_hash = collection_hash_for_repair(journal, dir, &obs)?;
    let initial_result = read_json::<Disposition>(dir, LIBRARY_PHOTO_RESULT)?;
    let lock_key = match (&obs.source.asset_id, &col_hash, &initial_result) {
        (Some(id), None, _) => id.clone(),
        (_, Some(_), _) | (None, None, None) => format!(
            "coord:{}:{}:{}",
            obs.source.day, PHOTOS_SOURCE, obs.source.segment
        ),
        (None, None, Some(_)) => return Err("missing library photo id".into()),
    };
    let _job = job_lock(journal, &lock_key)?;
    let mut disposition = read_json::<Disposition>(dir, LIBRARY_PHOTO_RESULT)?;
    if disposition.is_none() {
        if !library_photo_processing_files_absent(dir) {
            return Ok(false);
        }
        let Some(live_obs) = solstone_core_segment::photo_observation::read_photo_observation(dir)
        else {
            return Ok(false);
        };
        let same_coord = |rec: &PhotoReceipt| {
            rec.day == live_obs.source.day
                && rec.stream == PHOTOS_SOURCE
                && rec.segment == live_obs.source.segment
        };
        let matched_receipt = if col_hash.is_some() {
            let coord = PhotoSegmentCoordinate {
                day: live_obs.source.day.clone(),
                stream: PHOTOS_SOURCE.to_owned(),
                segment: live_obs.source.segment.clone(),
            };
            let records = JournalPhotoReceiptStore::new(journal)
                .lookup_segment_receipts(&coord)
                .map_err(|e| e.to_string())?;
            records
                .into_iter()
                .map(PhotoReceipt::from)
                .find(|r| r.receipt_id.is_some())
        } else {
            let (asset_rec, cloud_rec) = if let Some(asset_id) = live_obs.source.asset_id.as_deref()
            {
                let cloud_id = match read_image_meta_optional(dir) {
                    Ok(Some(meta)) => meta
                        .get("cloud_id")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToOwned::to_owned),
                    Ok(None) => None,
                    Err(RebuildError::Provenance(detail)) => {
                        log::warn!(
                            "ignoring malformed image_meta.json during cloud alias lookup: day={} segment={} detail={detail}",
                            live_obs.source.day,
                            live_obs.source.segment
                        );
                        None
                    }
                    Err(RebuildError::Transient(detail)) => return Err(detail),
                };
                crate::received::lookup_raw_receipts(journal, asset_id, cloud_id.as_deref())
                    .map_err(|e| e.to_string())?
            } else {
                (None, None)
            };
            let cloud_superseded = cloud_rec.as_ref().is_some_and(|cloud| {
                cloud.receipt_id.is_some()
                    && !same_coord(cloud)
                    && asset_rec
                        .as_ref()
                        .is_none_or(|a| a.receipt_id.is_some() && a.receipt_id != cloud.receipt_id)
                    && (cloud.owner_suppressed
                        || super::custody_present(journal, cloud, CustodyMode::CachedLedgerKeep)
                            .unwrap_or(false)
                        || asset_rec
                            .as_ref()
                            .is_none_or(|a| a.received_at <= cloud.received_at))
            });
            if cloud_superseded {
                if cancelled() || repair_paused(journal, dir, &obs, col_hash.as_deref())? {
                    return Ok(false);
                }
                retire_missing_result_keep(dir, None)?;
                return Ok(false);
            }
            asset_rec.or(cloud_rec).filter(|r| r.receipt_id.is_some())
        };
        match matched_receipt {
            Some(rec) => {
                if cancelled() || repair_paused(journal, dir, &obs, col_hash.as_deref())? {
                    return Ok(false);
                }
                if !same_coord(&rec) {
                    retire_missing_result_keep(dir, None)?;
                    return Ok(false);
                }
                match rebuild_kept_result_if_absent(journal, dir, &rec, cancelled) {
                    Ok(RebuildOutcome::Rebuilt | RebuildOutcome::AlreadyPresent(_)) => {
                        disposition = read_json::<Disposition>(dir, LIBRARY_PHOTO_RESULT)?;
                    }
                    Ok(RebuildOutcome::NotFinished) => {
                        if cancelled() {
                            return Ok(false);
                        }
                        if let Some(existing) = read_json::<Disposition>(dir, LIBRARY_PHOTO_RESULT)?
                        {
                            disposition = Some(existing);
                        } else {
                            match matching_ingest_cid(dir, &rec) {
                                Err(RebuildError::Transient(detail)) => return Err(detail),
                                Err(RebuildError::Provenance(detail)) => {
                                    settle_provenance_failure_if_retryable(
                                        journal, dir, &detail, cancelled,
                                    );
                                    return Err(detail);
                                }
                                Ok(_) => {
                                    if !finished_keep_matches(dir, &rec, true)? {
                                        retire_missing_result_keep(dir, rec.receipt_id.as_deref())?;
                                    }
                                    return Ok(false);
                                }
                            }
                        }
                    }
                    Err(RebuildError::Provenance(detail)) => {
                        settle_provenance_failure_if_retryable(journal, dir, &detail, cancelled);
                        return Err(detail);
                    }
                    Err(RebuildError::Transient(detail)) => return Err(detail),
                }
            }
            None => {
                return repair_legacy_photo(
                    journal,
                    dir,
                    col_hash.as_deref(),
                    wire,
                    detector,
                    cancelled,
                );
            }
        }
    }
    let (at, retry_faces) = match disposition {
        Some(Disposition::Kept {
            retry_after: Some(at),
            retry_faces,
        }) => (at, retry_faces),
        Some(Disposition::Kept {
            retry_after: None, ..
        }) => {
            if let Some(live_obs) =
                solstone_core_segment::photo_observation::read_photo_observation(dir)
                && matches!(
                    live_obs.state,
                    PhotoObservationState::Pending | PhotoObservationState::TransientFailure
                )
                && live_obs.retry_count >= MAX_PHOTO_OBSERVATION_RETRIES
            {
                if cancelled() || repair_paused(journal, dir, &obs, col_hash.as_deref())? {
                    return Ok(false);
                }
                let settled =
                    solstone_core_import_sources::image::settle_exhausted_photo_observation(
                        journal,
                        &live_obs.source.day,
                        PHOTOS_SOURCE,
                        &live_obs.source.segment,
                        live_obs.observation_revision,
                        &live_obs.source,
                        cancelled,
                    )
                    .map_err(|e| e.to_string())?;
                return Ok(settled.is_some());
            }
            return Ok(true);
        }
        Some(Disposition::LeftOut { .. }) => return Ok(true),
        Some(Disposition::Pending | Disposition::CopyUnavailable) | None => return Ok(false),
    };
    if Timestamp::now().as_second() < at {
        return Ok(true);
    }
    if cancelled() || repair_paused(journal, dir, &obs, col_hash.as_deref())? {
        return Ok(false);
    }
    let Some(obs) = solstone_core_segment::photo_observation::read_photo_observation(dir) else {
        return Ok(false);
    };
    let cleared = Disposition::Kept {
        retry_after: None,
        retry_faces: false,
    };
    if obs.state != PhotoObservationState::ThinkingOff
        && obs.retry_count >= MAX_PHOTO_OBSERVATION_RETRIES
    {
        let expected_rev = if matches!(
            obs.state,
            PhotoObservationState::Pending | PhotoObservationState::TransientFailure
        ) {
            let Some(settled) =
                solstone_core_import_sources::image::settle_exhausted_photo_observation(
                    journal,
                    &obs.source.day,
                    PHOTOS_SOURCE,
                    &obs.source.segment,
                    obs.observation_revision,
                    &obs.source,
                    cancelled,
                )
                .map_err(|e| e.to_string())?
            else {
                return Ok(false);
            };
            settled.observation_revision
        } else {
            obs.observation_revision
        };
        let updated = write_kept_result_checked(dir, &cleared, Some(expected_rev), cancelled)?;
        if updated {
            log::warn!(
                "library photo automatic retry limit already reached: day={} segment={} state={:?} retries={}",
                obs.source.day,
                obs.source.segment,
                obs.state,
                obs.retry_count
            );
        }
        return Ok(updated);
    }
    if obs.state == PhotoObservationState::AnalysisUnavailable
        && (!retry_faces || obs.faces_checked)
    {
        return write_kept_result_checked(dir, &cleared, Some(obs.observation_revision), cancelled);
    }
    let retry_faces = retry_faces
        && obs.retry_count < MAX_PHOTO_OBSERVATION_RETRIES
        && photo_faces_active(journal)?;
    let outcome = match solstone_core_import_sources::image::retry_photo_observation_checked(
        journal,
        &obs.source.day,
        PHOTOS_SOURCE,
        &obs.source.segment,
        wire,
        detector,
        retry_faces,
        cancelled,
    ) {
        Ok(Some(outcome)) => outcome,
        Ok(None) => {
            if !cancelled()
                && matches!(
                    resolve_photo_observation(journal, &obs.reference()),
                    PhotoObservationResolution::Replaced
                )
            {
                let updated = write_kept_result_checked(
                    dir,
                    &cleared,
                    Some(obs.observation_revision),
                    cancelled,
                )?;
                if updated {
                    log::warn!(
                        "library photo automatic retry stopped after pixel replacement: day={} segment={} state={:?} retries={}",
                        obs.source.day,
                        obs.source.segment,
                        obs.state,
                        obs.retry_count
                    );
                }
                return Ok(updated);
            }
            return Ok(false);
        }
        Err(ImageImportError::UndecodableSource { .. }) => {
            let updated = write_kept_result_checked(
                dir,
                &cleared,
                Some(obs.observation_revision),
                cancelled,
            )?;
            if updated {
                log::warn!(
                    "library photo automatic retry stopped on undecodable pixels: day={} segment={} state={:?} retries={}",
                    obs.source.day,
                    obs.source.segment,
                    obs.state,
                    obs.retry_count
                );
            }
            return Ok(updated);
        }
        Err(error) => return Err(error.to_string()),
    };
    let (next, stop_reason) = if !outcome.retried {
        let stop_reason = (outcome.observation.state.is_retryable()
            || (retry_faces && !outcome.observation.faces_checked))
            .then_some("without retryable pixels");
        (cleared, stop_reason)
    } else {
        let next = kept(
            &outcome.observation,
            retry_faces && !outcome.observation.faces_checked,
        );
        let stop_reason = (matches!(
            next,
            Disposition::Kept {
                retry_after: None,
                ..
            }
        ) && (outcome.observation.state.is_retryable()
            || (retry_faces && !outcome.observation.faces_checked)))
            .then_some("at retry limit");
        (next, stop_reason)
    };
    let updated = write_kept_result_checked(
        dir,
        &next,
        Some(outcome.observation.observation_revision),
        cancelled,
    )?;
    if updated
        && outcome.observation.state
            == solstone_core_segment::photo_observation::PhotoObservationState::Ready
    {
        let now_ms = jiff::Timestamp::now().as_millisecond();
        for target_day in solstone_core_segment::visual_still::affected_days_for_segment(
            &outcome.observation.source.day,
            &outcome.observation.source.segment,
        ) {
            let _ = solstone_core_segment::visual_still::mark_day_media_pending(
                journal,
                &target_day,
                now_ms,
                true,
                "photo_retry_ready",
            );
        }
    }
    if updated && let Some(reason) = stop_reason {
        log::warn!(
            "library photo automatic retry stopped ({reason}): day={} segment={} state={:?} retries={}",
            outcome.observation.source.day,
            outcome.observation.source.segment,
            outcome.observation.state,
            outcome.observation.retry_count
        );
    }
    Ok(updated)
}

pub(crate) fn process_with(
    journal: &Path,
    path: &Path,
    wire: &dyn WireClient,
    detector: &dyn PhotoFaceDetector,
    publication: &dyn PublicationOperations,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<bool, String> {
    process_with_index(journal, path, wire, detector, publication, cancelled, None)
}

fn current_face_index(journal: &Path) -> Result<Option<MeetingFaceIndex>, String> {
    if !photo_faces_active(journal)? {
        return Ok(None);
    }
    let index = load_meeting_face_index(journal)?;
    Ok((!index.is_empty()).then_some(index))
}

enum FaceDecision {
    Same,
    Changed,
    TrustBusy,
}

fn same_face_decision(
    journal: &Path,
    path: &Path,
    detector: &Detection,
    matched: bool,
) -> Result<FaceDecision, String> {
    if !photo_faces_active(journal)? {
        return Ok(FaceDecision::Changed);
    }
    let index = match try_load_meeting_face_index(journal, TRUST_WAIT_UNDER_HOLDING) {
        Ok(index) => index,
        Err(IndexLoadError::Busy) => return Ok(FaceDecision::TrustBusy),
        Err(IndexLoadError::Failed(detail)) => return Err(detail),
    };
    if index.is_empty() {
        return Ok(FaceDecision::Changed);
    }
    let faces = detector.detect_photo(path, Some(journal), false)?;
    Ok(
        if matched != match_detected_photo_faces(&index, &faces)?.is_empty() {
            FaceDecision::Same
        } else {
            FaceDecision::Changed
        },
    )
}

// The photo stays pending and owes no retry; the next pass decides it.
fn defer_for_trust(input: &Input, boundary: &str) -> Result<bool, String> {
    log::warn!(
        "library_photo_trust_busy: library photo deferred while entity trust is busy: asset={} day={} segment={} boundary={boundary}",
        input.asset_id,
        input.receipt.day,
        input.receipt.segment
    );
    Ok(false)
}

fn process_with_index(
    journal: &Path,
    path: &Path,
    wire: &dyn WireClient,
    detector: &dyn PhotoFaceDetector,
    publication: &dyn PublicationOperations,
    cancelled: &(dyn Fn() -> bool + Send + Sync),
    batch_index: Option<&MeetingFaceIndex>,
) -> Result<bool, String> {
    let dir = path.parent().ok_or("missing photo segment")?;
    if path.file_name().and_then(|n| n.to_str()) != Some(LIBRARY_PHOTO_RAW) {
        return Err("unexpected photo input".into());
    }
    let Some(input) = read_json::<Input>(dir, LIBRARY_PHOTO_INPUT)? else {
        return repair_kept(journal, dir, wire, detector, cancelled);
    };
    if !same_directory(&segment_dir(journal, &input.receipt)?, dir).map_err(|e| e.to_string())? {
        return Err("photo segment identity changed".into());
    }
    // The job lock lives outside the segment so resuming after an owner removal
    // cannot create directories or write anything to the removed coordinate.
    let is_collection = input.collection_source.is_some();
    let job_key = match &input.collection_source {
        Some(cs) => cs.primary_alias.alias_key_hash(),
        None => input.asset_id.clone(),
    };
    let _job = job_lock(journal, &job_key)?;
    {
        let _holding = if is_collection {
            None
        } else {
            Some(lock_holding(journal)?)
        };
        if !eligible_directory(dir) || !dir.join(LIBRARY_PHOTO_INPUT).is_file() {
            return Ok(false);
        }
        if let Some(result @ (Disposition::Kept { .. } | Disposition::LeftOut { .. })) =
            read_json::<Disposition>(dir, LIBRARY_PHOTO_RESULT)?
        {
            let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
                dir,
                LockOptions::default(),
            )
            .map_err(|e| e.to_string())?;
            if !eligible_directory(dir) || !dir.join(LIBRARY_PHOTO_INPUT).is_file() {
                return Ok(false);
            }
            if !super::custody_present(journal, &input.receipt, CustodyMode::CachedStrict)? {
                return Err("incomplete or replaced photo verdict".into());
            }
            finish(journal, dir, &input, &result)?;
            drop(_coordinate);
            drop(_holding);
            if let Some(cs) = &input.collection_source {
                collection_photo_settled(
                    journal,
                    &cs.collection_hash,
                    &cs.primary_alias,
                    input.receipt.receipt_id.as_deref(),
                    &result,
                )?;
            }
            return Ok(true);
        }
        if cancelled() || !input_authorized(journal, dir, &input)? {
            return Ok(false);
        }
    }
    verify_or_request_replacement(journal, path, &input)?;
    let pixel_source = input.pixel_source_path(dir);
    let detector = Detection {
        detector,
        path: &pixel_source,
        result: OnceLock::new(),
    };
    let explicit_import_attached = has_explicit_import_attachment(journal, &input.receipt)?;
    let conditional = !explicit_import_attached
        && input.metadata.decision == Some(DecisionKind::StageOthersFaceCheck);
    let single_index;
    let index = if batch_index.is_some() {
        batch_index
    } else {
        single_index = if conditional {
            current_face_index(journal)?
        } else {
            current_face_index(journal).unwrap_or(None)
        };
        single_index.as_ref()
    };
    let matched = if conditional {
        let Some(index) = index else {
            return Ok(false);
        };
        if !photo_faces_active(journal)? {
            return Ok(false);
        }
        let faces = detector.detect_photo(&pixel_source, Some(journal), false)?;
        !match_detected_photo_faces(index, &faces)?.is_empty()
    } else {
        true
    };
    let (zone, options) = photo_options(
        input
            .is_default_apple_library()
            .then_some(input.asset_id.as_str()),
        &Some(input.metadata.clone()),
        input.overrides.as_ref(),
        input
            .collection_source
            .as_ref()
            .and_then(|c| c.time_provenance),
    );
    let fallback = fallback_stamp(&input);
    let prepared = if matched {
        let reading = read_json::<SavedRead>(dir, READING)?.map(|r| r.reading);
        Some(
            prepare_library_photo(&pixel_source, wire, &zone, &fallback, options, reading)
                .map_err(|e| e.to_string())?,
        )
    } else {
        None
    };
    // Warm the optional detections outside the Photos lock as well. Errors for
    // the optional pass do not discard an otherwise accepted photo.
    if prepared.as_ref().is_some_and(|p| {
        explicit_import_attached
            || p.vision.reading().and_then(|r| r.belonging_class)
                != Some(BelongingClass::NoiseOrAccidental)
    }) && index.is_some()
        && photo_faces_active(journal)?
    {
        let _ = detector.detect_photo(&pixel_source, Some(journal), true);
    } else {
        let _ = detector
            .result
            .set(Err("photo face analysis inactive".into()));
    }
    let holding = if is_collection {
        None
    } else {
        Some(lock_holding(journal)?)
    };
    if cancelled()
        || !eligible_directory(dir)
        || !dir.join(LIBRARY_PHOTO_INPUT).is_file()
        || !input_authorized(journal, dir, &input)?
    {
        return Ok(false);
    }
    verify_revision(path, &input)?;
    let explicit_import_now =
        explicit_import_attached || has_explicit_import_attachment(journal, &input.receipt)?;
    if conditional && !explicit_import_now {
        match same_face_decision(journal, &pixel_source, &detector, matched)? {
            FaceDecision::Same => {}
            FaceDecision::Changed => return Ok(false),
            FaceDecision::TrustBusy => {
                // Keep a paid vision read for the next pass, which reuses it.
                if let Some(p) = prepared.as_ref() {
                    write_json(
                        dir,
                        READING,
                        &SavedRead {
                            reading: p.vision.clone(),
                            publishing: false,
                        },
                    )?;
                }
                drop(holding);
                return defer_for_trust(&input, "re-check");
            }
        }
    }
    let result = match prepared {
        None if explicit_import_now => {
            // An explicit direct import attached while we skipped vision on a
            // conditional photo; defer so the next pass reads and keeps it.
            drop(holding);
            return Ok(false);
        }
        None => {
            drop(holding);
            Disposition::LeftOut {
                reason: "others_no_face_match".into(),
            }
        }
        Some(p)
            if !explicit_import_now
                && p.vision.reading().and_then(|r| r.belonging_class)
                    == Some(BelongingClass::NoiseOrAccidental) =>
        {
            drop(holding);
            Disposition::LeftOut {
                reason: "noise".into(),
            }
        }
        Some(p) => {
            // Persist positive evidence before any public derivative; an
            // interrupted installation reuses this read at the same coordinate.
            write_json(
                dir,
                READING,
                &SavedRead {
                    reading: p.vision.clone(),
                    publishing: true,
                },
            )?;
            drop(holding);
            // Source-off and scan revisions invalidate these files under the
            // segment mutation lock. Check them inside each importer commit.
            let may_publish = || {
                !cancelled()
                    && eligible_directory(dir)
                    && read_json::<Input>(dir, LIBRARY_PHOTO_INPUT)
                        .ok()
                        .flatten()
                        .is_some_and(|live| {
                            live.receipt.same_receipt(&input.receipt)
                                && live.metadata == input.metadata
                                && live.cloud_id == input.cloud_id
                                && live.collection_source == input.collection_source
                                && live.retained_source_file == input.retained_source_file
                                && live.retained_source_sha256 == input.retained_source_sha256
                        })
                    && read_json::<SavedRead>(dir, READING)
                        .ok()
                        .flatten()
                        .is_some_and(|r| r.publishing)
            };
            let installed = finish_library_photo(
                &p,
                journal,
                &input.receipt.day,
                &input.receipt.segment,
                publication,
                &detector,
                &may_publish,
            )
            .map_err(|e| e.to_string())?;
            let obs = installed
                .observation
                .ok_or("missing installed photo observation")?;
            kept(
                &obs,
                !obs.faces_checked && photo_faces_active(journal).unwrap_or(true),
            )
        }
    };
    let _holding = if is_collection {
        None
    } else {
        Some(lock_holding(journal)?)
    };
    if cancelled() || !input_authorized(journal, dir, &input)? {
        return Ok(false);
    }
    let _coordinate = solstone_core_segment::output_attempt::SegmentMutation::acquire(
        dir,
        LockOptions::default(),
    )
    .map_err(|e| e.to_string())?;
    if !eligible_directory(dir) || cancelled() || !dir.join(LIBRARY_PHOTO_INPUT).is_file() {
        return Ok(false);
    }
    verify_revision(path, &input)?;
    let explicit_import_final =
        explicit_import_now || has_explicit_import_attachment(journal, &input.receipt)?;
    if matches!(result, Disposition::LeftOut { .. }) && explicit_import_final {
        return Ok(false);
    }
    // Entity changes synchronize on this guard. A conditional photo cannot
    // cross the final publication boundary on an earlier meeting match.
    // A busy trust lock leaves an installed photo private (its result is
    // still pending) for the next pass to resume.
    let _trust = if conditional && !explicit_import_final {
        match solstone_core_entity::try_hold_entity_trust_lock(journal, TRUST_WAIT_UNDER_HOLDING) {
            Ok(trust) => Some(trust),
            Err(TrustLockError::Busy) => {
                drop(_coordinate);
                drop(_holding);
                return defer_for_trust(&input, "publish");
            }
            Err(TrustLockError::Failed(detail)) => return Err(detail),
        }
    } else {
        None
    };
    if conditional && !explicit_import_final {
        match same_face_decision(journal, &pixel_source, &detector, matched)? {
            FaceDecision::Same => {}
            FaceDecision::Changed => {
                if read_json::<SavedRead>(dir, READING)?.is_some_and(|r| r.publishing) {
                    rollback_publication(journal, dir, &input.receipt)?;
                }
                return Ok(false);
            }
            // Unreachable while this thread holds trust (the load re-enters);
            // kept so a change there cannot publish on a stale match.
            FaceDecision::TrustBusy => {
                drop(_trust);
                drop(_coordinate);
                drop(_holding);
                return defer_for_trust(&input, "publish");
            }
        }
    }
    let mut result = result;
    if matches!(result, Disposition::Kept { .. }) {
        let this_coord = PhotoSegmentCoordinate {
            day: input.receipt.day.clone(),
            stream: input.receipt.stream.clone(),
            segment: input.receipt.segment.clone(),
        };
        match record_kept_receipt_atomic(journal, &input)? {
            PhotoReceiptOutcome::Recorded(_) => {}
            PhotoReceiptOutcome::LinkedExisting { record, .. }
                if record.coordinate() == this_coord => {}
            PhotoReceiptOutcome::LinkedExisting { .. } => {
                rollback_publication(journal, dir, &input.receipt)?;
                result = Disposition::LeftOut {
                    reason: "duplicate".into(),
                };
            }
            PhotoReceiptOutcome::SuppressedByOwner { .. } => {
                rollback_publication(journal, dir, &input.receipt)?;
                result = Disposition::LeftOut {
                    reason: "owner_suppressed".into(),
                };
            }
            PhotoReceiptOutcome::AlreadySettledLeftOut(_) => {
                rollback_publication(journal, dir, &input.receipt)?;
                result = Disposition::LeftOut {
                    reason: "left_out".into(),
                };
            }
        }
    }
    if matches!(result, Disposition::LeftOut { .. })
        && read_json::<SavedRead>(dir, READING)?.is_some_and(|r| r.publishing)
    {
        rollback_publication(journal, dir, &input.receipt)?;
    }
    if matches!(result, Disposition::Kept { .. }) {
        enrich_image_meta(
            dir,
            input
                .is_default_apple_library()
                .then_some(input.asset_id.as_str()),
            input.cloud_id.as_deref(),
            input
                .collection_source
                .as_ref()
                .map(|c| c.collection_hash.as_str()),
            &input.cid,
            input.device.as_deref(),
        )?;
    }
    #[cfg(test)]
    if STOP_BEFORE_RESULT.replace(false) {
        return Err("interrupted before photo result".into());
    }
    write_result(dir, &input, &result)?;
    #[cfg(test)]
    if STOP_AFTER_RESULT.replace(false) {
        return Err("interrupted after photo result".into());
    }
    finish(journal, dir, &input, &result)?;
    drop(_trust);
    drop(_coordinate);
    drop(_holding);
    if let Some(cs) = &input.collection_source {
        collection_photo_settled(
            journal,
            &cs.collection_hash,
            &cs.primary_alias,
            input.receipt.receipt_id.as_deref(),
            &result,
        )?;
    }
    if matches!(
        result,
        Disposition::Kept {
            retry_faces: true,
            ..
        }
    ) {
        // Deferred retry remains durable on both a model failure and an
        // interrupted update of the accepted observation.
        if let Err(error) = complete_kept_faces(journal, dir, &input, &detector, cancelled) {
            log::warn!("accepted library photo face pass deferred: {error}");
        }
    }

    Ok(true)
}

#[cfg(test)]
thread_local! {
    pub(crate) static STOP_AFTER_RESULT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static STOP_BEFORE_RESULT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
