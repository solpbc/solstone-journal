// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Library and watched-folder photos from a linked device, through the
//! ordinary upload (`POST /app/devices/ingest`, `source: "photos"`).
//!
//! Legacy Apple library clients omit `meta.photo.collection` and receive
//! byte-identical responses across every status code (zero `pixel_receipt_ack`).
//! Scoped clients supply `meta.photo.collection` + `wanted_revision` (and
//! optional `delivery_mode`, `rendition_kind`, `rendition`,
//! `sender_original_sha256`, `submitter_local_id`), receiving the ordinary
//! ingest body plus a validated `pixel_receipt_ack`.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_format::photo_collection::{
    DeliveryMode, DigestEvidence, PIXEL_RECEIPT_ACK_KIND, PhotoCollectionRef,
    PhotoSegmentCoordinate, PixelReceiptAck, PixelReceiptClientClass, RenditionIdentity,
    RenditionKind, is_sha256_hex,
};
use solstone_core_ingest_resolve::IngestNotice;
use solstone_core_photos_library::{
    CollectionPhotoCopyRequest, CopyIngestOutcome, PhotoCopyError, is_default_apple_library,
    persisted_default_apple_photo_digests, photos_library_enabled, receive_collection_photo_copy,
    receive_photo_copy_with_advisory_original,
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
    /// The wanted item's asset/candidate id, as the device sent it.
    pub(crate) asset_id: String,
    pub(crate) cloud_id: Option<String>,
    pub(crate) collection: Option<PhotoCollectionRef>,
    pub(crate) wanted_revision: Option<String>,
    pub(crate) delivery_mode: Option<DeliveryMode>,
    pub(crate) rendition: Option<RenditionIdentity>,
    pub(crate) sender_original_sha256: Option<String>,
    pub(crate) submitter_local_id: Option<String>,
    pub(crate) submitted_filename: String,
}

impl CheckedPhoto {
    fn effective_delivery_mode(&self) -> DeliveryMode {
        self.delivery_mode.unwrap_or(DeliveryMode::Preview512)
    }

    fn effective_rendition(&self) -> RenditionIdentity {
        if let Some(ref r) = self.rendition {
            return r.clone();
        }
        let kind = match self.effective_delivery_mode() {
            DeliveryMode::Preview512 => RenditionKind::Preview,
            DeliveryMode::Original => RenditionKind::Original,
        };
        RenditionIdentity {
            rendition_kind: kind,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        }
    }
}

fn invalid(detail: &str) -> (ReasonCode, String) {
    (ReasonCode::EnvelopeInvalid, detail.to_owned())
}

fn is_valid_original_filename(name: &str) -> bool {
    matches!(
        name.strip_prefix("photo_original."),
        Some("jpg" | "jpeg" | "png" | "webp" | "gif")
    )
}

fn is_reserved_photo_filename(name: &str) -> bool {
    name == LIBRARY_PHOTO_RAW || name.starts_with("photo_original.")
}

/// Reserve `library_photo.jpg` and `photo_original.*` strictly for the
/// `"photos"` source. Runs before other sources' checks so the answer names
/// the reserved part.
pub(crate) fn reserve_library_photo(
    source: &str,
    files: &[IncomingFile],
) -> Result<(), (ReasonCode, String)> {
    if source != PHOTOS_SOURCE
        && files
            .iter()
            .any(|file| is_reserved_photo_filename(&file.submitted))
    {
        return Err(invalid(
            "library_photo.jpg and photo_original.* are accepted only from the photos source",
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

    let collection = match photo.get("collection") {
        None | Some(Value::Null) => None,
        Some(val) => {
            let parsed: PhotoCollectionRef = serde_json::from_value(val.clone())
                .map_err(|e| invalid(&format!("invalid meta.photo.collection: {e}")))?;
            parsed.validate().map_err(|e| invalid(&e.0))?;
            Some(parsed)
        }
    };
    let wanted_revision = match photo.get("wanted_revision") {
        None | Some(Value::Null) => None,
        Some(Value::String(w)) if !w.trim().is_empty() => Some(w.clone()),
        Some(_) => {
            return Err(invalid(
                "meta.photo.wanted_revision must be a non-empty string",
            ));
        }
    };
    if collection.is_some() && wanted_revision.is_none() {
        return Err(invalid(
            "meta.photo.wanted_revision is required when meta.photo.collection is set",
        ));
    }

    let delivery_mode = match photo.get("delivery_mode") {
        None | Some(Value::Null) => None,
        Some(val) => {
            let parsed: DeliveryMode = serde_json::from_value(val.clone())
                .map_err(|e| invalid(&format!("invalid meta.photo.delivery_mode: {e}")))?;
            Some(parsed)
        }
    };

    let rendition_kind = match photo.get("rendition_kind") {
        None | Some(Value::Null) => None,
        Some(val) => {
            let parsed: RenditionKind = serde_json::from_value(val.clone())
                .map_err(|e| invalid(&format!("invalid meta.photo.rendition_kind: {e}")))?;
            Some(parsed)
        }
    };
    let rendition = match photo.get("rendition") {
        None | Some(Value::Null) => rendition_kind.map(|kind| RenditionIdentity {
            rendition_kind: kind,
            revision: None,
            edit_id: None,
            parent_original_sha256: None,
            transform_reason: None,
        }),
        Some(val) => {
            let parsed: RenditionIdentity = serde_json::from_value(val.clone())
                .map_err(|e| invalid(&format!("invalid meta.photo.rendition: {e}")))?;
            parsed.validate().map_err(|e| invalid(&e.0))?;
            if let Some(rk) = rendition_kind
                && parsed.rendition_kind != rk
            {
                return Err(invalid(
                    "meta.photo.rendition_kind conflicts with meta.photo.rendition.rendition_kind",
                ));
            }
            Some(parsed)
        }
    };

    let sender_original_sha256 = match photo.get("sender_original_sha256") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if is_sha256_hex(s) => Some(s.clone()),
        Some(_) => {
            return Err(invalid(
                "meta.photo.sender_original_sha256 must be 64 lowercase hexadecimal characters",
            ));
        }
    };

    let submitter_local_id = match photo.get("submitter_local_id") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        Some(_) => {
            return Err(invalid(
                "meta.photo.submitter_local_id must be a non-empty string",
            ));
        }
    };

    match delivery_mode.unwrap_or(DeliveryMode::Preview512) {
        DeliveryMode::Preview512 => {
            if file.submitted != LIBRARY_PHOTO_RAW {
                return Err(invalid("the photos source carries only library_photo.jpg"));
            }
        }
        DeliveryMode::Original => {
            if collection.is_none() {
                return Err(invalid(
                    "original photo delivery requires meta.photo.collection",
                ));
            }
            if !is_valid_original_filename(&file.submitted) {
                return Err(invalid(
                    "original photo delivery requires photo_original.<ext> (jpg, jpeg, png, webp, or gif)",
                ));
            }
        }
    }

    Ok(Some(CheckedPhoto {
        asset_id,
        cloud_id,
        collection,
        wanted_revision,
        delivery_mode,
        rendition,
        sender_original_sha256,
        submitter_local_id,
        submitted_filename: file.submitted.clone(),
    }))
}

/// The contract's answer rows a receipt result maps to, with the coordinate
/// a row names.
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

fn uncustodied(row: PhotosRow, device_activity: DeviceActivity, detail: String) -> PhotosAnswer {
    PhotosAnswer {
        row,
        device_activity,
        notify: false,
        detail,
    }
}

/// Map a receipt result to its contract row, the device activity it records
/// and whether it is announced.
pub(crate) fn photos_answer(result: Result<CopyIngestOutcome, PhotoCopyError>) -> PhotosAnswer {
    match result {
        Ok(CopyIngestOutcome::Received {
            duplicate: false,
            day,
            segment: name,
            ..
        }) => custody(PhotosRow::Ok, segment(day, name), true),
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
        Ok(CopyIngestOutcome::Landed {
            day, segment: name, ..
        }) => custody(PhotosRow::DuplicateExisting, segment(day, name), false),
        Ok(CopyIngestOutcome::AlreadyReceived {
            day, segment: name, ..
        }) => custody(PhotosRow::DuplicateExisting, segment(day, name), false),
        Ok(CopyIngestOutcome::LeftOut { reason }) => {
            uncustodied(PhotosRow::DuplicateNone, DeviceActivity::Unrecorded, reason)
        }
        Err(PhotoCopyError::NotWanted(detail)) => {
            uncustodied(PhotosRow::NotWanted, DeviceActivity::Unrecorded, detail)
        }
        Err(PhotoCopyError::SelectionPending(detail)) => uncustodied(
            PhotosRow::SelectionPending,
            DeviceActivity::Unrecorded,
            detail,
        ),
        Err(PhotoCopyError::Invalid(detail)) => uncustodied(
            PhotosRow::Invalid,
            DeviceActivity::Rejected(ReasonCode::EnvelopeInvalid),
            detail,
        ),
        Err(PhotoCopyError::Retry(detail)) => uncustodied(
            PhotosRow::Retry,
            DeviceActivity::Rejected(ReasonCode::JournalWriteFailed),
            detail,
        ),
    }
}

fn build_pixel_ack(
    photo: &CheckedPhoto,
    collection: &PhotoCollectionRef,
    client_class: PixelReceiptClientClass,
    receipt_id: Option<String>,
    coordinate: Option<PhotoSegmentCoordinate>,
    rendition: Option<RenditionIdentity>,
    digests: Option<DigestEvidence>,
) -> PixelReceiptAck {
    PixelReceiptAck {
        ack_kind: PIXEL_RECEIPT_ACK_KIND.to_owned(),
        collection: collection.clone(),
        candidate_id: photo.asset_id.clone(),
        wanted_revision: photo
            .wanted_revision
            .clone()
            .unwrap_or_else(|| "legacy".to_owned()),
        rendition: rendition.unwrap_or_else(|| photo.effective_rendition()),
        receipt_id,
        coordinate,
        digests,
        client_class,
    }
}

/// Build the `409 Conflict` whole-journal restore-pending answer for a photos
/// upload. Legacy uploads omit `pixel_receipt_ack`; scoped collection uploads
/// attach a validated `PixelReceiptAck { client_class: Hold }`.
pub(crate) fn restore_pending_response(photo: &CheckedPhoto) -> Response {
    let Some(collection) = photo.collection.as_ref() else {
        return refusal(
            ReasonCode::JournalWriteFailed,
            StatusCode::CONFLICT,
            "whole-journal restore is pending",
        );
    };
    let ack = build_pixel_ack(
        photo,
        collection,
        PixelReceiptClientClass::Hold,
        None,
        None,
        None,
        None,
    );
    let body = json!({
        "error": "Ingest request refused",
        "reason_code": ReasonCode::JournalWriteFailed.as_str(),
        "detail": "whole-journal restore is pending",
        "pixel_receipt_ack": ack,
    });
    (StatusCode::CONFLICT, Json(body)).into_response()
}

/// Take one photo in through the receipt and answer it. The caller holds the
/// whole-journal restore guard and no source lock.
pub(crate) fn write_photo(
    state: &IngestState,
    cid: &str,
    photo: &CheckedPhoto,
    bytes: &[u8],
) -> Response {
    let Some(collection) = photo.collection.as_ref() else {
        return write_legacy_photo(state, cid, photo, bytes);
    };

    if let PhotoCollectionRef::Folder { device_cid, .. } = collection
        && device_cid != cid
    {
        let ack = build_pixel_ack(
            photo,
            collection,
            PixelReceiptClientClass::Attention,
            None,
            None,
            None,
            None,
        );
        let body = json!({
            "error": "Ingest request refused",
            "reason_code": ReasonCode::LinkedDeviceRequired.as_str(),
            "detail": "collection device_cid does not match authenticated device",
            "pixel_receipt_ack": ack,
        });
        return (StatusCode::FORBIDDEN, Json(body)).into_response();
    }

    if is_default_apple_library(collection) {
        return write_scoped_default_apple_photo(state, cid, photo, collection, bytes);
    }

    write_scoped_collection_photo(state, cid, photo, collection, bytes)
}

fn write_legacy_photo(
    state: &IngestState,
    cid: &str,
    photo: &CheckedPhoto,
    jpeg: &[u8],
) -> Response {
    let result = if photos_library_enabled(&state.journal_root) {
        receive_photo_copy_with_advisory_original(
            &state.journal_root,
            cid,
            &photo.asset_id,
            photo.cloud_id.as_deref(),
            jpeg,
            None,
            photo.sender_original_sha256.as_deref(),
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
    finish_photo_activity(state, cid, answer.device_activity, response)
}

fn write_scoped_default_apple_photo(
    state: &IngestState,
    cid: &str,
    photo: &CheckedPhoto,
    collection: &PhotoCollectionRef,
    bytes: &[u8],
) -> Response {
    let result = if photo.effective_delivery_mode() != DeliveryMode::Preview512 {
        Err(PhotoCopyError::Invalid(
            "default Apple library currently accepts preview_512 delivery only".to_owned(),
        ))
    } else if photos_library_enabled(&state.journal_root) {
        receive_photo_copy_with_advisory_original(
            &state.journal_root,
            cid,
            &photo.asset_id,
            photo.cloud_id.as_deref(),
            bytes,
            None,
            photo.sender_original_sha256.as_deref(),
        )
    } else {
        Err(PhotoCopyError::SelectionPending(
            "photos library source is not enabled".to_owned(),
        ))
    };
    let receipt_id = match &result {
        Ok(CopyIngestOutcome::Received { receipt_id, .. }) => Some(receipt_id.clone()),
        _ => None,
    };
    let persisted_digests = match &result {
        Ok(CopyIngestOutcome::Received {
            settled: Some(settled),
            ..
        }) if matches!(settled.as_ref(), CopyIngestOutcome::LeftOut { .. }) => None,
        Ok(
            CopyIngestOutcome::Received {
                day,
                stream,
                segment,
                ..
            }
            | CopyIngestOutcome::Landed {
                day,
                stream,
                segment,
            }
            | CopyIngestOutcome::AlreadyReceived {
                day,
                stream,
                segment,
            },
        ) => persisted_default_apple_photo_digests(
            &state.journal_root,
            cid,
            day,
            stream,
            segment,
            &photo.asset_id,
            photo.cloud_id.as_deref(),
        ),
        Ok(CopyIngestOutcome::LeftOut { .. }) | Err(_) => None,
    };
    let answer = photos_answer(result);
    if answer.notify
        && let PhotosRow::Ok(at) | PhotosRow::DuplicateExisting(at) = &answer.row
    {
        notify(state, cid, at);
    }
    let response = respond_scoped(
        photo,
        collection,
        &answer,
        bytes,
        None,
        receipt_id,
        Some(photo.effective_rendition()),
        persisted_digests,
    );
    finish_photo_activity(state, cid, answer.device_activity, response)
}

fn write_scoped_collection_photo(
    state: &IngestState,
    cid: &str,
    photo: &CheckedPhoto,
    collection: &PhotoCollectionRef,
    bytes: &[u8],
) -> Response {
    let owner_zone = solstone_core_journal_config::owner_zone(&state.journal_root);
    let req = CollectionPhotoCopyRequest {
        collection,
        submitter_cid: cid,
        device_name: None,
        candidate_id: &photo.asset_id,
        submitter_local_id: photo.submitter_local_id.as_deref(),
        cloud_id: photo.cloud_id.as_deref(),
        wanted_revision: photo.wanted_revision.as_deref(),
        delivery_mode: photo.effective_delivery_mode(),
        rendition: photo.effective_rendition(),
        sender_original_sha256: photo.sender_original_sha256.as_deref(),
        facet: None,
        folder_event_link: None,
        conditional_face_check: false,
        bytes,
        submitted_filename: &photo.submitted_filename,
        overrides: None,
        owner_zone: Some(&owner_zone),
        now_ms: {
            let ms = (state.now_ms)();
            (ms > 0).then_some(ms)
        },
    };
    let res =
        receive_collection_photo_copy(&state.journal_root, &req, state.photo_receipts.as_ref());
    let (answer, receipt_id, rendition, digests, written) = match res {
        Ok(outcome) => {
            let at = segment(outcome.coordinate.day, outcome.coordinate.segment);
            let answer = if outcome.duplicate {
                custody(PhotosRow::DuplicateExisting, at, !outcome.settled)
            } else {
                custody(PhotosRow::Ok, at, true)
            };
            (
                answer,
                Some(outcome.receipt_id),
                Some(outcome.rendition),
                Some(outcome.digests),
                Some((outcome.written_filename, outcome.payload_sha256)),
            )
        }
        Err(err) => (photos_answer(Err(err)), None, None, None, None),
    };
    if answer.notify
        && let PhotosRow::Ok(at) | PhotosRow::DuplicateExisting(at) = &answer.row
    {
        notify(state, cid, at);
    }
    let response = respond_scoped(
        photo, collection, &answer, bytes, written, receipt_id, rendition, digests,
    );
    finish_photo_activity(state, cid, answer.device_activity, response)
}

fn finish_photo_activity(
    state: &IngestState,
    cid: &str,
    device_activity: DeviceActivity,
    response: Response,
) -> Response {
    let source = Some(PHOTOS_SOURCE.to_owned());
    match device_activity {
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

/// Announce a received photo at the receipt's own coordinate.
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

#[allow(clippy::too_many_arguments)]
fn respond_scoped(
    photo: &CheckedPhoto,
    collection: &PhotoCollectionRef,
    answer: &PhotosAnswer,
    bytes: &[u8],
    written: Option<(String, String)>,
    receipt_id: Option<String>,
    rendition: Option<RenditionIdentity>,
    digests: Option<DigestEvidence>,
) -> Response {
    let coord_from = |at: &AcceptedSegment| PhotoSegmentCoordinate {
        day: at.day.clone(),
        stream: PHOTOS_SOURCE.to_owned(),
        segment: at.name.clone(),
    };
    match &answer.row {
        PhotosRow::Ok(at) => {
            let ack = build_pixel_ack(
                photo,
                collection,
                PixelReceiptClientClass::Delivered,
                receipt_id,
                Some(coord_from(at)),
                rendition,
                digests,
            );
            let (written_name, sha256) = written.unwrap_or_else(|| {
                (
                    photo.submitted_filename.clone(),
                    format!("{:x}", Sha256::digest(bytes)),
                )
            });
            Json(json!({
                "status": "ok",
                "day": at.day,
                "segment": at.name,
                "file_descriptors": [{
                    "submitted": photo.submitted_filename,
                    "written": written_name,
                    "disposition": "written",
                    "size": bytes.len() as u64,
                    "sha256": sha256,
                }],
                "pixel_receipt_ack": ack,
            }))
            .into_response()
        }
        PhotosRow::DuplicateExisting(at) => {
            let ack = build_pixel_ack(
                photo,
                collection,
                PixelReceiptClientClass::Delivered,
                receipt_id,
                Some(coord_from(at)),
                rendition,
                digests,
            );
            Json(json!({
                "status": "duplicate",
                "existing_day": at.day,
                "existing_segment": at.name,
                "file_descriptors": [],
                "pixel_receipt_ack": ack,
            }))
            .into_response()
        }
        PhotosRow::DuplicateNone => {
            let ack = build_pixel_ack(
                photo,
                collection,
                PixelReceiptClientClass::Delivered,
                receipt_id,
                None,
                rendition,
                digests,
            );
            Json(json!({
                "status": "duplicate",
                "file_descriptors": [],
                "pixel_receipt_ack": ack,
            }))
            .into_response()
        }
        PhotosRow::NotWanted => {
            let ack = build_pixel_ack(
                photo,
                collection,
                PixelReceiptClientClass::NotWanted,
                None,
                None,
                rendition,
                None,
            );
            (
                StatusCode::CONFLICT,
                Json(json!({
                    "error": "Ingest request refused",
                    "reason_code": ReasonCode::PhotoNotWanted.as_str(),
                    "detail": answer.detail,
                    "pixel_receipt_ack": ack,
                })),
            )
                .into_response()
        }
        PhotosRow::SelectionPending => {
            let ack = build_pixel_ack(
                photo,
                collection,
                PixelReceiptClientClass::Hold,
                None,
                None,
                rendition,
                None,
            );
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "retryable",
                    "error": "Ingest request failed",
                    "reason_code": ReasonCode::PhotoSelectionPending.as_str(),
                    "detail": answer.detail,
                    "pixel_receipt_ack": ack,
                })),
            )
                .into_response()
        }
        PhotosRow::Invalid => {
            let ack = build_pixel_ack(
                photo,
                collection,
                PixelReceiptClientClass::Attention,
                None,
                None,
                rendition,
                None,
            );
            (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": "Ingest request refused",
                    "reason_code": ReasonCode::EnvelopeInvalid.as_str(),
                    "detail": answer.detail,
                    "pixel_receipt_ack": ack,
                })),
            )
                .into_response()
        }
        PhotosRow::Retry => {
            log::warn!("photos ingest could not save a copy: {}", answer.detail);
            let ack = build_pixel_ack(
                photo,
                collection,
                PixelReceiptClientClass::Hold,
                None,
                None,
                rendition,
                None,
            );
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({
                    "status": "retryable",
                    "error": "Ingest request failed",
                    "reason_code": ReasonCode::JournalWriteFailed.as_str(),
                    "detail": "cannot save this photo now; try again",
                    "pixel_receipt_ack": ack,
                })),
            )
                .into_response()
        }
    }
}

#[cfg(test)]
#[path = "photos_tests.rs"]
mod tests;
