// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Library photos from a linked device, through the ordinary upload.
//!
//! An upload under the `photos` source carries one reduced copy of a photo the
//! journal chose from the owner's library, named `library_photo.jpg`, and the
//! asset id the journal leased it under. It is taken in by the same receipt the
//! photos library's own copy route uses: the receipt places the photo at its
//! capture second from the library's metadata, so the envelope's `day` and
//! `segment` are present only for envelope validity and are ignored.
//!
//! Photos take no source lock: the receipt holds the photos holding lock across
//! the whole receipt, which already serializes every photo, from this route and
//! the copy route alike. Lock order is restore guard, then the holding lock,
//! then the segment coordinate the receipt publishes to.
//!
//! The answers are the ordinary upload's shapes, with the differences the
//! contract states: `ok` names the coordinate the receipt allocated and only a
//! custody descriptor, `duplicate` names the existing day beside the existing
//! segment, `collision` is never answered, and a failed notice after a durable
//! receipt keeps the answer.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_ingest_resolve::IngestNotice;
use solstone_core_photos_library::{
    CopyIngestOutcome, PhotoCopyError, photos_library_enabled, receive_photo_copy,
};
use solstone_core_segment::PHOTOS_SOURCE;
use solstone_core_sol_link::ledger::AcceptedSegment;

use crate::model::{IncomingFile, ReasonCode};
use crate::router::{
    IngestCompletion, IngestState, finish_ingest_completion, outcome_error, refusal,
};

/// The one version of `meta.photo` this journal reads.
const PHOTO_META_VERSION: u64 = 1;

/// A photos upload that passed every envelope rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CheckedPhoto {
    /// The wanted item's asset id, as the device sent it.
    pub(crate) asset_id: String,
    pub(crate) cloud_id: Option<String>,
}

fn invalid(detail: &str) -> (ReasonCode, String) {
    (ReasonCode::EnvelopeInvalid, detail.to_owned())
}

/// A library photo arrives only under the photos source, one to an upload with
/// the asset id it was leased under, and that source carries nothing else.
///
/// Refuses `library_photo.jpg` from any other source. Runs before the other
/// sources' own checks, so the answer names the reserved part.
pub(crate) fn reserve_library_photo(
    source: &str,
    files: &[IncomingFile],
) -> Result<(), (ReasonCode, String)> {
    if source != PHOTOS_SOURCE && files.iter().any(|file| file.submitted == LIBRARY_PHOTO_RAW) {
        return Err(invalid(
            "library_photo.jpg is accepted only from the photos source",
        ));
    }
    Ok(())
}

/// Runs after the other sources' reserved part names are checked, so a photos
/// upload carrying another source's file is refused with that source's code.
pub(crate) fn validate_photos_upload(
    source: &str,
    meta: &Map<String, Value>,
    files: &[IncomingFile],
) -> Result<Option<CheckedPhoto>, (ReasonCode, String)> {
    if source != PHOTOS_SOURCE {
        return Ok(None);
    }
    if meta.contains_key("screenshot") || meta.contains_key("folder") {
        return Err(invalid(
            "a photos upload carries meta.photo and no other source's meta",
        ));
    }
    let [file] = files else {
        return Err(invalid("the photos source carries one photo per upload"));
    };
    if file.submitted != LIBRARY_PHOTO_RAW {
        return Err(invalid("the photos source carries only library_photo.jpg"));
    }
    let Some(Value::Object(photo)) = meta.get("photo") else {
        return Err(invalid("meta.photo is required and must be an object"));
    };
    if photo.get("v").and_then(Value::as_u64) != Some(PHOTO_META_VERSION) {
        return Err(invalid("meta.photo.v must be 1"));
    }
    let asset_id = match photo.get("asset_id") {
        Some(Value::String(asset_id)) if !asset_id.trim().is_empty() => asset_id.clone(),
        _ => return Err(invalid("meta.photo.asset_id is required")),
    };
    let cloud_id = match photo.get("cloud_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(cloud_id)) => Some(cloud_id.clone()),
        Some(_) => return Err(invalid("meta.photo.cloud_id must be a string")),
    };
    Ok(Some(CheckedPhoto { asset_id, cloud_id }))
}

/// The contract's answer rows a receipt result maps to, with the coordinate
/// a row names. The shared restore-pending answer is given before the receipt
/// runs, and a malformed photos envelope is refused by the envelope parser as
/// `invalid`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PhotosRow {
    /// Taken in now, at the coordinate the receipt allocated.
    Ok(AcceptedSegment),
    /// Already in custody at this coordinate.
    DuplicateExisting(AcceptedSegment),
    /// Already settled, with no segment to name.
    DuplicateNone,
    NotWanted,
    SelectionPending,
    Invalid,
    Retry,
}

/// What an answer records on the sending device's activity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum DeviceActivity {
    /// An accepted photos ingest naming this segment.
    Accepted(AcceptedSegment),
    /// One photos rejection with this code.
    Rejected(ReasonCode),
    /// Nothing at all.
    Unrecorded,
}

/// How one receipt result is answered.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PhotosAnswer {
    pub(crate) row: PhotosRow,
    pub(crate) device_activity: DeviceActivity,
    /// Whether the photo is announced for processing.
    pub(crate) notify: bool,
    /// What the receipt said, for a refusal's detail.
    pub(crate) detail: String,
}

fn segment(day: String, name: String) -> AcceptedSegment {
    AcceptedSegment { day, name }
}

/// An answer that names a segment and records it as accepted.
fn custody(
    row: fn(AcceptedSegment) -> PhotosRow,
    at: AcceptedSegment,
    notify: bool,
) -> PhotosAnswer {
    PhotosAnswer {
        row: row(at.clone()),
        device_activity: DeviceActivity::Accepted(at),
        notify,
        detail: String::new(),
    }
}

/// An answer that names no segment and is never announced.
fn uncustodied(row: PhotosRow, device_activity: DeviceActivity, detail: String) -> PhotosAnswer {
    PhotosAnswer {
        row,
        device_activity,
        notify: false,
        detail,
    }
}

/// Map a receipt result to its contract row, the device activity it records
/// and whether it is announced. Every outcome and refusal is named, so a new
/// one cannot reach the wire without a row.
pub(crate) fn photos_answer(result: Result<CopyIngestOutcome, PhotoCopyError>) -> PhotosAnswer {
    match result {
        // Row `ok`: a new receipt, announced so Sense takes it up.
        Ok(CopyIngestOutcome::Received {
            duplicate: false,
            day,
            segment: name,
            ..
        }) => custody(PhotosRow::Ok, segment(day, name), true),
        // Row `duplicate_existing`: already received. One Sense has not
        // settled yet is announced again, as a resend of held bytes is; a
        // settled one never is.
        Ok(CopyIngestOutcome::Received {
            duplicate: true,
            day,
            segment: name,
            settled,
            ..
        }) => custody(
            PhotosRow::DuplicateExisting,
            segment(day, name),
            settled.is_none(),
        ),
        // Row `duplicate_existing`: built only for the copy route's earlier
        // clients and never returned by the receipt. It names a segment the
        // journal already holds.
        Ok(CopyIngestOutcome::Landed {
            day, segment: name, ..
        }) => custody(PhotosRow::DuplicateExisting, segment(day, name), false),
        // Row `duplicate_existing`: a receipt from before receipt ids,
        // recorded with its segment.
        Ok(CopyIngestOutcome::AlreadyReceived {
            day, segment: name, ..
        }) => custody(PhotosRow::DuplicateExisting, segment(day, name), false),
        // Row `duplicate_none`: settled as left out, with no segment to name.
        Ok(CopyIngestOutcome::LeftOut { reason }) => {
            uncustodied(PhotosRow::DuplicateNone, DeviceActivity::Unrecorded, reason)
        }
        // Row `not_wanted`.
        Err(PhotoCopyError::NotWanted(detail)) => {
            uncustodied(PhotosRow::NotWanted, DeviceActivity::Unrecorded, detail)
        }
        // Row `selection_pending`: waiting on the owner's selection is not
        // the device's fault, so nothing is recorded against it.
        Err(PhotoCopyError::SelectionPending(detail)) => uncustodied(
            PhotosRow::SelectionPending,
            DeviceActivity::Unrecorded,
            detail,
        ),
        // Row `invalid`.
        Err(PhotoCopyError::Invalid(detail)) => uncustodied(
            PhotosRow::Invalid,
            DeviceActivity::Rejected(ReasonCode::EnvelopeInvalid),
            detail,
        ),
        // Row `retry`, including the holding-lock timeout.
        Err(PhotoCopyError::Retry(detail)) => uncustodied(
            PhotosRow::Retry,
            DeviceActivity::Rejected(ReasonCode::JournalWriteFailed),
            detail,
        ),
    }
}

/// Take one library photo in through the receipt and answer it. The caller
/// holds the whole-journal restore guard and no source lock.
pub(crate) fn write_photo(
    state: &IngestState,
    cid: &str,
    photo: &CheckedPhoto,
    jpeg: &[u8],
) -> Response {
    // A source switched off waits without running the receipt, as the copy
    // route does: a fault in its holding area is not the phone's problem, and
    // a journal that never set photos up gains no holding lock.
    let result = if photos_library_enabled(&state.journal_root) {
        receive_photo_copy(
            &state.journal_root,
            cid,
            &photo.asset_id,
            photo.cloud_id.as_deref(),
            jpeg,
            None,
        )
    } else {
        Err(PhotoCopyError::SelectionPending(
            "photos library source is not enabled".to_owned(),
        ))
    };
    let answer = photos_answer(result);
    if answer.notify
        && let PhotosRow::Ok(at) | PhotosRow::DuplicateExisting(at) = &answer.row
    {
        notify(state, cid, at);
    }
    let response = respond(&answer, jpeg);
    let source = Some(PHOTOS_SOURCE.to_owned());
    match answer.device_activity {
        DeviceActivity::Accepted(at) => finish_ingest_completion(
            state,
            cid,
            IngestCompletion::accepted(at.day, at.name, response).with_source(source),
        ),
        DeviceActivity::Rejected(code) => finish_ingest_completion(
            state,
            cid,
            IngestCompletion::rejected(code, response).with_source(source),
        ),
        DeviceActivity::Unrecorded => response,
    }
}

/// Announce a received photo at the receipt's own coordinate. A missed notice
/// is recovered by ordinary Sense discovery, so a failure never changes the
/// answer for a photo already in custody.
fn notify(state: &IngestState, cid: &str, at: &AcceptedSegment) {
    let files = [LIBRARY_PHOTO_RAW.to_owned()];
    let notice = IngestNotice {
        cid,
        source: PHOTOS_SOURCE,
        day: &at.day,
        stream: PHOTOS_SOURCE,
        segment: &at.name,
        files: &files,
        meta: &Map::new(),
    };
    if let Err(error) = state.notifier.notify(&notice) {
        log::warn!("photos ingest notification failed: {error}");
    }
}

fn respond(answer: &PhotosAnswer, jpeg: &[u8]) -> Response {
    match &answer.row {
        PhotosRow::Ok(at) => Json(json!({
            "status": "ok",
            "day": at.day,
            "segment": at.name,
            "file_descriptors": [{
                "submitted": LIBRARY_PHOTO_RAW,
                "written": LIBRARY_PHOTO_RAW,
                "disposition": "written",
                "size": jpeg.len() as u64,
                "sha256": format!("{:x}", Sha256::digest(jpeg)),
            }],
        }))
        .into_response(),
        PhotosRow::DuplicateExisting(at) => Json(json!({
            "status": "duplicate",
            "existing_day": at.day,
            "existing_segment": at.name,
            "file_descriptors": [],
        }))
        .into_response(),
        PhotosRow::DuplicateNone => Json(json!({
            "status": "duplicate",
            "file_descriptors": [],
        }))
        .into_response(),
        PhotosRow::NotWanted => refusal(
            ReasonCode::PhotoNotWanted,
            StatusCode::CONFLICT,
            answer.detail.clone(),
        ),
        PhotosRow::SelectionPending => outcome_error(
            "retryable",
            ReasonCode::PhotoSelectionPending,
            StatusCode::SERVICE_UNAVAILABLE,
            &answer.detail,
        ),
        PhotosRow::Invalid => refusal(
            ReasonCode::EnvelopeInvalid,
            StatusCode::BAD_REQUEST,
            answer.detail.clone(),
        ),
        PhotosRow::Retry => {
            log::warn!("photos ingest could not save a copy: {}", answer.detail);
            outcome_error(
                "retryable",
                ReasonCode::JournalWriteFailed,
                StatusCode::SERVICE_UNAVAILABLE,
                "cannot save this photo now; try again",
            )
        }
    }
}

#[cfg(test)]
#[path = "photos_tests.rs"]
mod tests;
