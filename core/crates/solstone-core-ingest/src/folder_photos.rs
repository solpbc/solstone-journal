// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Linked-device HTTP routes for watched-folder photo selection, status,
//! configuration, wanted-item leasing, and non-copy reports
//! (`/app/devices/ingest/folder/photos/*`).
//!
//! All routes require:
//! - `AccessBasis::LinkedDevice` (`403 linked_device_required` otherwise)
//! - `X-Solstone-Protocol-Version: 3` (`400 protocol_version_required` / `426`)
//! - `X-Solstone-Folder-Photos: 2` and enabled folder photos (`404 folder_photos_disabled`)
//! - mTLS-bound `device_cid` (never trusted from an unverified request body).

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Extension, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_format::folder::is_valid_folder_id;
use solstone_core_format::photo_collection::{
    FolderInterpretation, FolderPhotoCandidate, PhotoCollectionRef, RecognizedExportHint,
    WantedNonCopyReport,
};
use solstone_core_photos_library::types::RangeSpec;
use solstone_core_photos_library::{
    COLLECTION_CONFLICTING_RANGE, COLLECTION_NO_CHOSEN_RANGE, COLLECTION_NO_INTERPRETATION,
    COLLECTION_NOT_SET_UP, COLLECTION_SCAN_INCOMPLETE, COLLECTION_TURNED_OFF,
    COLLECTION_UNSUPPORTED_INITIAL_RANGE, FolderConfigureRequest, FolderScanStartRequest,
    FolderStatusUpdateRequest, SCAN_BUSY, SCAN_RESTART, folder_configure, folder_photos_enabled,
    folder_scan_batch, folder_scan_changes, folder_scan_finish, folder_scan_start,
    folder_update_status, lease_folder_wanted, mark_folder_non_copy,
};

use crate::model::ReasonCode;
use crate::router::{IngestState, outcome_error, refusal};
use crate::validation::{validate_access, validate_protocol};

pub(crate) const FOLDER_PHOTOS_HEADER: &str = "x-solstone-folder-photos";

pub(crate) const SCAN_BODY_LIMIT: usize = 8 * 1024 * 1024;
pub(crate) const FINISH_BODY_LIMIT: usize = 512 * 1024;
pub(crate) const SMALL_BODY_LIMIT: usize = 64 * 1024;

fn check_gate(basis: &AccessBasis, headers: &HeaderMap) -> Result<String, Box<Response>> {
    let cid = validate_access(basis)
        .map_err(|(code, status, detail)| Box::new(refusal(code, status, detail)))?;
    validate_protocol(headers)
        .map_err(|(code, status, detail)| Box::new(refusal(code, status, detail)))?;
    // A running older device can retain an earlier positive capability check.
    if headers
        .get(FOLDER_PHOTOS_HEADER)
        .map(|value| value.as_bytes())
        != Some(b"2")
    {
        return Err(Box::new(disabled_refusal()));
    }
    Ok(cid)
}

fn disabled_refusal() -> Response {
    refusal(
        ReasonCode::FolderPhotosDisabled,
        StatusCode::NOT_FOUND,
        "watched-folder photo selection is not enabled on this journal",
    )
}

fn bad_request(detail: impl Into<String>) -> Response {
    refusal(ReasonCode::InvalidRequest, StatusCode::BAD_REQUEST, detail)
}

fn parse_json_body<T: DeserializeOwned>(body: &[u8]) -> Result<T, Box<Response>> {
    serde_json::from_slice(body)
        .map_err(|err| Box::new(bad_request(format!("invalid JSON body: {err}"))))
}

fn acquire_restore_guard(
    state: &IngestState,
) -> Result<solstone_core_journal_io::whole_journal_restore::TargetUse, Box<Response>> {
    solstone_core_journal_io::whole_journal_restore::begin_target_use(&state.journal_root).map_err(
        |_| {
            Box::new(refusal(
                ReasonCode::JournalWriteFailed,
                StatusCode::CONFLICT,
                "whole-journal restore is pending",
            ))
        },
    )
}

fn map_collection_error(detail: String) -> Response {
    match detail.as_str() {
        SCAN_BUSY => refusal(ReasonCode::PhotosScanBusy, StatusCode::LOCKED, detail),
        SCAN_RESTART => refusal(ReasonCode::PhotosScanRestart, StatusCode::CONFLICT, detail),
        COLLECTION_NOT_SET_UP
        | COLLECTION_SCAN_INCOMPLETE
        | COLLECTION_TURNED_OFF
        | COLLECTION_NO_INTERPRETATION
        | COLLECTION_NO_CHOSEN_RANGE
        | COLLECTION_CONFLICTING_RANGE
        | COLLECTION_UNSUPPORTED_INITIAL_RANGE => bad_request(detail),
        _ if detail.contains("photo receipt ledger unavailable") => outcome_error(
            "retryable",
            ReasonCode::JournalReadFailed,
            StatusCode::SERVICE_UNAVAILABLE,
            &detail,
        ),
        _ if detail.starts_with("corrupt ") || detail.starts_with("read ") => outcome_error(
            "failed",
            ReasonCode::JournalWriteFailed,
            StatusCode::INTERNAL_SERVER_ERROR,
            &detail,
        ),
        _ if detail.starts_with("scan batch exceeds ")
            || detail.starts_with("removed_ids requires ")
            || detail.starts_with("unsupported range")
            || detail.starts_with("invalid range")
            || detail.starts_with("invalid ")
            || detail.contains("must not be empty")
            || detail.contains("must be 64 ")
            || detail.contains("must be finite")
            || detail.contains("WGS84 bounds") =>
        {
            bad_request(detail)
        }
        _ => outcome_error(
            "failed",
            ReasonCode::JournalWriteFailed,
            StatusCode::INTERNAL_SERVER_ERROR,
            &detail,
        ),
    }
}

fn default_true() -> bool {
    true
}

fn default_authorized() -> String {
    "authorized".to_owned()
}

#[derive(Deserialize)]
struct ScanStartBody {
    folder_id: String,
    #[serde(default)]
    scan_id: Option<String>,
    #[serde(default = "default_true")]
    activate: bool,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    device_name: Option<String>,
    #[serde(default)]
    device_kind: Option<String>,
    #[serde(default = "default_authorized")]
    access_state: String,
    #[serde(default)]
    total_items: usize,
    #[serde(default)]
    interpretation: Option<FolderInterpretation>,
    #[serde(default)]
    keep_originals: Option<bool>,
    #[serde(default)]
    facet: Option<String>,
    #[serde(default)]
    recognized_export: Option<RecognizedExportHint>,
}

pub(crate) async fn scan_start(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    let req: ScanStartBody = match parse_json_body(&body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if !is_valid_folder_id(&req.folder_id) {
            return bad_request("invalid folder_id");
        }
        let _restore = match acquire_restore_guard(&state) {
            Ok(g) => g,
            Err(resp) => return *resp,
        };
        let start_req = FolderScanStartRequest {
            folder_id: req.folder_id,
            scan_id: req.scan_id,
            activate: req.activate,
            display_name: req.display_name,
            device_name: req.device_name,
            device_kind: req.device_kind,
            access_state: req.access_state,
            total_items: req.total_items,
            interpretation: req.interpretation,
            keep_originals: req.keep_originals,
            facet: req.facet,
            recognized_export: req.recognized_export,
        };
        match folder_scan_start(&state.journal_root, &cid, start_req) {
            Ok(collection) => Json(json!({ "ok": true, "collection": collection })).into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

#[derive(Deserialize)]
struct ScanBatchBody {
    folder_id: String,
    #[serde(default)]
    scan_id: Option<String>,
    batch_index: u32,
    #[serde(default)]
    candidates: Vec<FolderPhotoCandidate>,
    #[serde(default)]
    items_checked: Option<usize>,
}

pub(crate) async fn scan_batch(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    let req: ScanBatchBody = match parse_json_body(&body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if !is_valid_folder_id(&req.folder_id) {
            return bad_request("invalid folder_id");
        }
        for cand in &req.candidates {
            if let Err(err) = cand.validate() {
                return bad_request(err.0);
            }
        }
        let _restore = match acquire_restore_guard(&state) {
            Ok(g) => g,
            Err(resp) => return *resp,
        };
        match folder_scan_batch(
            &state.journal_root,
            &cid,
            &req.folder_id,
            req.scan_id.as_deref(),
            req.batch_index,
            req.candidates,
            req.items_checked,
        ) {
            Ok(accepted) => Json(json!({ "ok": true, "accepted": accepted })).into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

#[derive(Deserialize)]
struct ScanFinishBody {
    folder_id: String,
    #[serde(default)]
    scan_id: Option<String>,
    #[serde(default)]
    items_checked: Option<usize>,
    #[serde(default)]
    earliest_item_at: Option<String>,
    #[serde(default)]
    access_state: Option<String>,
    #[serde(default)]
    waiting_count: Option<u64>,
    #[serde(default)]
    recognized_export: Option<RecognizedExportHint>,
}

pub(crate) async fn scan_finish(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    let req: ScanFinishBody = match parse_json_body(&body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if !is_valid_folder_id(&req.folder_id) {
            return bad_request("invalid folder_id");
        }
        let _restore = match acquire_restore_guard(&state) {
            Ok(g) => g,
            Err(resp) => return *resp,
        };
        match folder_scan_finish(
            &state.journal_root,
            &cid,
            &req.folder_id,
            req.scan_id.as_deref(),
            req.items_checked,
            req.earliest_item_at,
            req.access_state.as_deref(),
            req.waiting_count,
            req.recognized_export,
            state.photo_receipts.as_ref(),
        ) {
            Ok((selection_revision, status)) => Json(json!({
                "ok": true,
                "selection_revision": selection_revision,
                "status": status,
            }))
            .into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

#[derive(Deserialize)]
struct ScanChangesBody {
    folder_id: String,
    #[serde(default)]
    added_or_updated: Vec<FolderPhotoCandidate>,
    #[serde(default)]
    removed_ids: Vec<String>,
    #[serde(default)]
    complete_listing: Option<bool>,
    #[serde(default)]
    access_state: Option<String>,
    #[serde(default)]
    waiting_count: Option<u64>,
    #[serde(default)]
    recognized_export: Option<RecognizedExportHint>,
}

pub(crate) async fn scan_changes(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    let req: ScanChangesBody = match parse_json_body(&body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if !is_valid_folder_id(&req.folder_id) {
            return bad_request("invalid folder_id");
        }
        for cand in &req.added_or_updated {
            if let Err(err) = cand.validate() {
                return bad_request(err.0);
            }
        }
        let _restore = match acquire_restore_guard(&state) {
            Ok(g) => g,
            Err(resp) => return *resp,
        };
        match folder_scan_changes(
            &state.journal_root,
            &cid,
            &req.folder_id,
            req.added_or_updated,
            req.removed_ids,
            req.complete_listing,
            req.access_state.as_deref(),
            req.waiting_count,
            req.recognized_export,
            state.photo_receipts.as_ref(),
        ) {
            Ok((selection_revision, status)) => Json(json!({
                "ok": true,
                "selection_revision": selection_revision,
                "status": status,
            }))
            .into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

#[derive(Deserialize)]
struct StatusBody {
    folder_id: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    device_name: Option<String>,
    #[serde(default)]
    device_kind: Option<String>,
    #[serde(default)]
    access_state: Option<String>,
    #[serde(default)]
    attention_code: Option<String>,
    #[serde(default)]
    attention_detail: Option<String>,
    #[serde(default)]
    waiting_count: Option<u64>,
    #[serde(default)]
    scan_paused: Option<bool>,
    #[serde(default)]
    source_enabled: Option<bool>,
    #[serde(default)]
    recognized_export: Option<RecognizedExportHint>,
}

pub(crate) async fn status(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    let req: StatusBody = match parse_json_body(&body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if !is_valid_folder_id(&req.folder_id) {
            return bad_request("invalid folder_id");
        }
        let _restore = match acquire_restore_guard(&state) {
            Ok(g) => g,
            Err(resp) => return *resp,
        };
        let update = FolderStatusUpdateRequest {
            folder_id: req.folder_id,
            display_name: req.display_name,
            device_name: req.device_name,
            device_kind: req.device_kind,
            access_state: req.access_state,
            attention_code: req.attention_code,
            attention_detail: req.attention_detail,
            waiting_count: req.waiting_count,
            scan_paused: req.scan_paused,
            source_enabled: req.source_enabled,
            recognized_export: req.recognized_export,
        };
        match folder_update_status(
            &state.journal_root,
            &cid,
            update,
            state.photo_receipts.as_ref(),
        ) {
            Ok(status) => Json(json!({ "ok": true, "status": status })).into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

#[derive(Deserialize)]
struct ConfigureBody {
    folder_id: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    interpretation: Option<FolderInterpretation>,
    #[serde(default)]
    keep_originals: Option<bool>,
    #[serde(default)]
    range: Option<RangeSpec>,
    #[serde(default)]
    widen_range: Option<RangeSpec>,
    #[serde(default)]
    initial_range: Option<RangeSpec>,
    #[serde(default)]
    paused: Option<bool>,
    #[serde(default)]
    turn_off: bool,
    #[serde(default)]
    keep_candidate_ids: Vec<String>,
    #[serde(default)]
    drop_candidate_ids: Vec<String>,
    #[serde(default)]
    facet: Option<String>,
}

pub(crate) async fn configure(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    let req: ConfigureBody = match parse_json_body(&body) {
        Ok(req) => req,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if !is_valid_folder_id(&req.folder_id) {
            return bad_request("invalid folder_id");
        }
        let _restore = match acquire_restore_guard(&state) {
            Ok(g) => g,
            Err(resp) => return *resp,
        };
        let collection = PhotoCollectionRef::Folder {
            device_cid: cid,
            folder_id: req.folder_id,
        };
        let cfg = FolderConfigureRequest {
            display_name: req.display_name,
            interpretation: req.interpretation,
            keep_originals: req.keep_originals,
            range: req.range,
            widen_range: req.widen_range,
            initial_range: req.initial_range,
            paused: req.paused,
            turn_off: req.turn_off,
            keep_candidate_ids: req.keep_candidate_ids,
            drop_candidate_ids: req.drop_candidate_ids,
            facet: req.facet,
        };
        // Returns bare `<PhotoCollectionStatus>` (aligned with Dispatch D).
        match folder_configure(
            &state.journal_root,
            &collection,
            cfg,
            state.photo_receipts.as_ref(),
        ) {
            Ok(status) => Json(status).into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

#[derive(Deserialize)]
pub(crate) struct WantedQuery {
    folder_id: String,
    #[serde(default = "default_wanted_limit")]
    limit: usize,
}

const fn default_wanted_limit() -> usize {
    20
}

pub(crate) async fn wanted(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    Query(query): Query<WantedQuery>,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if !is_valid_folder_id(&query.folder_id) {
            return bad_request("invalid folder_id");
        }
        match lease_folder_wanted(
            &state.journal_root,
            &cid,
            &query.folder_id,
            query.limit,
            None,
            state.photo_receipts.as_ref(),
        ) {
            Ok(resp) => Json(resp).into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

pub(crate) async fn non_copy(
    Extension(basis): Extension<AccessBasis>,
    State(state): State<IngestState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let cid = match check_gate(&basis, &headers) {
        Ok(cid) => cid,
        Err(resp) => return *resp,
    };
    let report: WantedNonCopyReport = match parse_json_body(&body) {
        Ok(report) => report,
        Err(resp) => return *resp,
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        if !folder_photos_enabled(&state.journal_root) {
            return disabled_refusal();
        }
        if let Err(err) = report.validate() {
            return bad_request(err.0);
        }
        match &report.collection {
            PhotoCollectionRef::Folder {
                device_cid,
                folder_id,
            } => {
                if !is_valid_folder_id(folder_id) {
                    return bad_request("invalid folder_id");
                }
                if device_cid != &cid {
                    return refusal(
                        ReasonCode::LinkedDeviceRequired,
                        StatusCode::FORBIDDEN,
                        "collection device_cid does not match authenticated device",
                    );
                }
            }
            PhotoCollectionRef::Library { .. } => {
                return bad_request("folder non-copy route requires a folder collection");
            }
        }
        let _restore = match acquire_restore_guard(&state) {
            Ok(g) => g,
            Err(resp) => return *resp,
        };
        match mark_folder_non_copy(&state.journal_root, &cid, &report) {
            Ok(ack) => Json(json!({
                "ok": true,
                "status": ack,
                "candidate_id": report.candidate_id,
                "wanted_revision": report.wanted_revision,
            }))
            .into_response(),
            Err(err) => map_collection_error(err),
        }
    })
    .await
}

#[cfg(test)]
#[path = "folder_photos_tests.rs"]
mod tests;
