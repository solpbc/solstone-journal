// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! HTTP routes for the Photos Library source.
//!
//! Device routes (`/app/devices/photos-library/*`) and dashboard API routes
//! (`/app/sources/photos/api/*`) are gated by `photos_library.enabled` (ON by
//! default unless explicitly set `false`). Dashboard read routes stay available
//! on empty, folder-only, legacy-client, and unpaired journals without creating
//! holding state; mutation routes enforce lifecycle preconditions.
//!
//! - Device channel (`/app/devices/photos-library/*`): paired devices only
//!   (`AccessBasis::LinkedDevice`). Every connection is initiated by the app.
//! - Dashboard channel (`/app/sources/photos/api/*`): owner state, range choice,
//!   widen, pause/resume, turn-off (removes holding area only), landed photo
//!   listing, and chosen-set trash.

use std::path::Path;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Extension, Query};
use axum::http::{HeaderMap, StatusCode, header::USER_AGENT};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_format::photo_collection::{
    DeliveryMode, PhotoCollectionRef, RenditionIdentity, RenditionKind,
};
use solstone_core_photos_library::keep::{
    CopyIngestOutcome, CopyMetadataOverride, TrashSegmentRef, decode_copy_jpeg_base64,
    trash_chosen_photos,
};
use solstone_core_photos_library::types::{RangeSpec, ScanAssetRow, SmartAlbumCatalogEntry};
use solstone_core_photos_library::{
    CollectionPhotoCopyRequest, HIGHER_FIDELITY_SCAN_ACTIVE, PhotoCopyError, SCAN_BUSY,
    SCAN_RESTART, choose_range_with_live_seen, dashboard_state_with_live_seen,
    default_photo_receipt_store, is_default_apple_library, is_precondition_error,
    is_smart_album_contract_error, lease_library_collection_wanted, lease_wanted,
    library_collection_scan_batch, library_collection_scan_changes, library_collection_scan_finish,
    library_collection_scan_start, library_collection_update_status, list_landed_photos,
    mark_library_collection_non_copy, mark_wanted_non_copy_with_cloud, photos_library_enabled,
    receive_collection_photo_copy, scan_batch_for_attempt, scan_changes_with_client,
    scan_finish_for_attempt, scan_start_with_client, set_paused_with_live_seen,
    turn_off_with_live_seen, update_device_status, widen_range_with_live_seen,
};

use crate::JournalRoot;

const SCAN_BODY_LIMIT: usize = 8 * 1024 * 1024;
const COPY_BODY_LIMIT: usize = 4 * 1024 * 1024;

pub(crate) fn router() -> Router {
    let routes = Router::new();
    #[cfg(feature = "host")]
    let routes = routes.merge(takeout::routes());
    routes
        // Device channel (client-initiated; LinkedDevice only)
        .route(
            "/app/devices/photos-library/scan/start",
            post(device_scan_start).layer(DefaultBodyLimit::max(SCAN_BODY_LIMIT)),
        )
        .route(
            "/app/devices/photos-library/scan/batch",
            post(device_scan_batch).layer(DefaultBodyLimit::max(SCAN_BODY_LIMIT)),
        )
        .route(
            "/app/devices/photos-library/scan/finish",
            post(device_scan_finish).layer(DefaultBodyLimit::max(512 * 1024)),
        )
        .route(
            "/app/devices/photos-library/scan/changes",
            post(device_scan_changes).layer(DefaultBodyLimit::max(SCAN_BODY_LIMIT)),
        )
        .route(
            "/app/devices/photos-library/status",
            post(device_status).layer(DefaultBodyLimit::max(64 * 1024)),
        )
        .route("/app/devices/photos-library/wanted", get(device_wanted))
        .route(
            "/app/devices/photos-library/copy",
            post(device_copy).layer(DefaultBodyLimit::max(COPY_BODY_LIMIT)),
        )
        // Dashboard channel (locked contract with VPX)
        .route("/app/sources/photos/api/state", get(api_state))
        .route(
            "/app/sources/photos/api/choose-range",
            post(api_choose_range),
        )
        .route("/app/sources/photos/api/widen-range", post(api_widen_range))
        .route("/app/sources/photos/api/pause", post(api_pause))
        .route("/app/sources/photos/api/resume", post(api_resume))
        .route("/app/sources/photos/api/turn-off", post(api_turn_off))
        .route("/app/sources/photos/api/photos", get(api_photos))
        .route("/app/sources/photos/api/trash", post(api_trash))
}

#[cfg(feature = "host")]
mod takeout;

fn disabled_response() -> Response {
    error_envelope(
        "photos_library_disabled",
        "Not Found",
        "The photos library source is not enabled on this journal.",
        StatusCode::NOT_FOUND,
    )
    .into_response()
}

fn device_required() -> Response {
    error_envelope(
        "linked_device_required",
        "Forbidden",
        "Send photo library requests from a paired device.",
        StatusCode::FORBIDDEN,
    )
    .into_response()
}

fn owner_required() -> Response {
    error_envelope(
        "owner_required",
        "Forbidden",
        "Open this from your journal or a paired device to manage photos.",
        StatusCode::FORBIDDEN,
    )
    .into_response()
}

fn scan_failure(detail: String, check_catalog: bool) -> Response {
    let (code, title, status) = match detail.as_str() {
        SCAN_BUSY => ("photos_scan_busy", "Locked", StatusCode::LOCKED),
        SCAN_RESTART => ("photos_scan_restart", "Conflict", StatusCode::CONFLICT),
        HIGHER_FIDELITY_SCAN_ACTIVE => (
            "photos_higher_fidelity_peer_active",
            "Unprocessable Entity",
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        _ if check_catalog => (
            "smart_album_contract_failed",
            "Unprocessable Entity",
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        _ => return bad_request(detail),
    };
    error_envelope(code, title, detail, status).into_response()
}

fn bad_request(detail: impl Into<String>) -> Response {
    error_envelope(
        "invalid_request",
        "Bad Request",
        detail.into(),
        StatusCode::BAD_REQUEST,
    )
    .into_response()
}

fn internal_error(detail: impl Into<String>) -> Response {
    error_envelope(
        "photos_library_error",
        "Internal Server Error",
        detail.into(),
        StatusCode::INTERNAL_SERVER_ERROR,
    )
    .into_response()
}

fn mutation_error(detail: String) -> Response {
    if detail == solstone_core_photos_library::holding::CHOICE_ALREADY_SAVED {
        return error_envelope(
            solstone_core_photos_library::holding::CHOICE_ALREADY_SAVED,
            "Bad Request",
            detail,
            StatusCode::BAD_REQUEST,
        )
        .into_response();
    }
    if is_precondition_error(&detail)
        || detail.starts_with("unsupported range")
        || detail.starts_with("invalid range")
    {
        bad_request(detail)
    } else {
        internal_error(detail)
    }
}

fn require_device(basis: &AccessBasis) -> Result<String, Box<Response>> {
    match basis {
        AccessBasis::LinkedDevice { cid, .. } => Ok(cid.as_str().to_owned()),
        AccessBasis::Localhost | AccessBasis::PairingPeer { .. } => {
            Err(Box::new(device_required()))
        }
    }
}

fn require_owner_or_device(basis: &AccessBasis) -> Result<(), Box<Response>> {
    match basis {
        AccessBasis::Localhost | AccessBasis::LinkedDevice { .. } => Ok(()),
        AccessBasis::PairingPeer { .. } => Err(Box::new(owner_required())),
    }
}

fn resolve_library_collection(
    collection: Option<PhotoCollectionRef>,
) -> Result<Option<PhotoCollectionRef>, Box<Response>> {
    let Some(col) = collection else {
        return Ok(None);
    };
    if let Err(err) = col.validate() {
        return Err(Box::new(bad_request(err.0)));
    }
    if matches!(col, PhotoCollectionRef::Folder { .. }) {
        return Err(Box::new(bad_request(
            "folder collections use /app/devices/ingest/folder/photos/*",
        )));
    }
    if is_default_apple_library(&col) {
        Ok(None)
    } else {
        Ok(Some(col))
    }
}

#[derive(Deserialize)]
struct ScanStartBody {
    #[serde(default)]
    collection: Option<PhotoCollectionRef>,
    scan_id: Option<String>,
    activate: Option<bool>,
    #[serde(default)]
    device_name: String,
    #[serde(default)]
    device_kind: String,
    #[serde(default = "default_authorized")]
    access_state: String,
    #[serde(default)]
    total_items: usize,
    #[serde(default)]
    smart_albums: Vec<SmartAlbumCatalogEntry>,
    #[serde(default)]
    client_os_major: Option<u32>,
    #[serde(default)]
    client_platform: Option<String>,
}

fn default_authorized() -> String {
    "authorized".to_owned()
}

async fn device_scan_start(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    work: solstone_core_ingest::DeviceJob,
    Json(body): Json<ScanStartBody>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let Ok(_publication) = solstone_core_ingest::start_device_write(&work) else {
            return device_required();
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        let cid = match require_device(&basis) {
            Ok(c) => c,
            Err(r) => return *r,
        };
        let scoped = match resolve_library_collection(body.collection) {
            Ok(col) => col,
            Err(r) => return *r,
        };
        let name = if body.device_name.trim().is_empty() {
            cid.clone()
        } else {
            body.device_name
        };
        let res = match scoped {
            None => scan_start_with_client(
                &root.0,
                &cid,
                &name,
                &body.device_kind,
                &body.access_state,
                body.total_items,
                body.smart_albums,
                body.activate.unwrap_or(true),
                body.scan_id.as_deref(),
                body.client_os_major,
                body.client_platform.as_deref(),
            ),
            Some(col) => library_collection_scan_start(
                &root.0,
                &col,
                &cid,
                &name,
                &body.device_kind,
                &body.access_state,
                body.total_items,
                body.smart_albums,
                body.activate.unwrap_or(true),
                body.scan_id.as_deref(),
                body.client_os_major,
                body.client_platform.as_deref(),
            ),
        };
        match res {
            Ok(()) => Json(json!({ "ok": true })).into_response(),
            Err(e) => {
                let is_contract = is_smart_album_contract_error(&e);
                scan_failure(e, is_contract)
            }
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("scan start task failed"),
    }
}

#[derive(Deserialize)]
struct ScanBatchBody {
    #[serde(default)]
    collection: Option<PhotoCollectionRef>,
    scan_id: Option<String>,
    batch_index: u32,
    rows: Vec<ScanAssetRow>,
    #[serde(default)]
    items_checked: Option<usize>,
}

async fn device_scan_batch(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    work: solstone_core_ingest::DeviceJob,
    Json(body): Json<ScanBatchBody>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let Ok(_publication) = solstone_core_ingest::start_device_write(&work) else {
            return device_required();
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        let cid = match require_device(&basis) {
            Ok(c) => c,
            Err(r) => return *r,
        };
        let scoped = match resolve_library_collection(body.collection) {
            Ok(col) => col,
            Err(r) => return *r,
        };
        let res = match scoped {
            None => scan_batch_for_attempt(
                &root.0,
                &cid,
                body.batch_index,
                body.rows,
                body.items_checked,
                body.scan_id.as_deref(),
            ),
            Some(col) => library_collection_scan_batch(
                &root.0,
                &col,
                &cid,
                body.batch_index,
                body.rows,
                body.items_checked,
                body.scan_id.as_deref(),
            ),
        };
        match res {
            Ok(accepted) => Json(json!({ "ok": true, "accepted": accepted })).into_response(),
            Err(e) => scan_failure(e, false),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("scan batch task failed"),
    }
}

#[derive(Deserialize)]
struct ScanFinishBody {
    #[serde(default)]
    collection: Option<PhotoCollectionRef>,
    scan_id: Option<String>,
    #[serde(default)]
    items_checked: Option<usize>,
    #[serde(default)]
    earliest_item_at: Option<String>,
    #[serde(default)]
    access_state: Option<String>,
    #[serde(default)]
    icloud_waiting_count: Option<u64>,
}

async fn device_scan_finish(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    work: solstone_core_ingest::DeviceJob,
    Json(body): Json<ScanFinishBody>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let Ok(_publication) = solstone_core_ingest::start_device_write(&work) else {
            return device_required();
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        let cid = match require_device(&basis) {
            Ok(c) => c,
            Err(r) => return *r,
        };
        let scoped = match resolve_library_collection(body.collection) {
            Ok(col) => col,
            Err(r) => return *r,
        };
        let res = match scoped {
            None => scan_finish_for_attempt(
                &root.0,
                &cid,
                body.items_checked,
                body.earliest_item_at,
                body.access_state.as_deref(),
                body.icloud_waiting_count,
                body.scan_id.as_deref(),
            ),
            Some(col) => library_collection_scan_finish(
                &root.0,
                &col,
                &cid,
                body.items_checked,
                body.earliest_item_at,
                body.access_state.as_deref(),
                body.icloud_waiting_count,
                body.scan_id.as_deref(),
            ),
        };
        match res {
            Ok(summary) => Json(json!({ "ok": true, "summary": summary })).into_response(),
            Err(e) => {
                let is_contract = is_smart_album_contract_error(&e);
                scan_failure(e, is_contract)
            }
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("scan finish task failed"),
    }
}

#[derive(Deserialize)]
struct ScanChangesBody {
    #[serde(default)]
    collection: Option<PhotoCollectionRef>,
    #[serde(default)]
    added_or_updated: Vec<ScanAssetRow>,
    #[serde(default)]
    removed_ids: Vec<String>,
    #[serde(default)]
    smart_albums: Option<Vec<SmartAlbumCatalogEntry>>,
    #[serde(default)]
    access_state: Option<String>,
    #[serde(default)]
    icloud_waiting_count: Option<u64>,
    #[serde(default)]
    client_os_major: Option<u32>,
    #[serde(default)]
    client_platform: Option<String>,
}

async fn device_scan_changes(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    work: solstone_core_ingest::DeviceJob,
    Json(body): Json<ScanChangesBody>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let Ok(_publication) = solstone_core_ingest::start_device_write(&work) else {
            return device_required();
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        let cid = match require_device(&basis) {
            Ok(c) => c,
            Err(r) => return *r,
        };
        let scoped = match resolve_library_collection(body.collection) {
            Ok(col) => col,
            Err(r) => return *r,
        };
        let res = match scoped {
            None => scan_changes_with_client(
                &root.0,
                &cid,
                body.added_or_updated,
                body.removed_ids,
                body.smart_albums,
                body.access_state.as_deref(),
                body.icloud_waiting_count,
                body.client_os_major,
                body.client_platform.as_deref(),
            ),
            Some(col) => library_collection_scan_changes(
                &root.0,
                &col,
                &cid,
                body.added_or_updated,
                body.removed_ids,
                body.smart_albums,
                body.access_state.as_deref(),
                body.icloud_waiting_count,
                body.client_os_major,
                body.client_platform.as_deref(),
            ),
        };
        match res {
            Ok(summary) => Json(json!({ "ok": true, "summary": summary })).into_response(),
            Err(e) => {
                let is_contract = is_smart_album_contract_error(&e);
                scan_failure(e, is_contract)
            }
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("scan changes task failed"),
    }
}

#[derive(Deserialize)]
struct DeviceStatusBody {
    #[serde(default)]
    collection: Option<PhotoCollectionRef>,
    #[serde(default)]
    device_name: Option<String>,
    #[serde(default)]
    device_kind: Option<String>,
    #[serde(default)]
    access_state: Option<String>,
    #[serde(default)]
    icloud_waiting_count: Option<u64>,
    #[serde(default)]
    scan_paused: Option<bool>,
    #[serde(default)]
    source_enabled: Option<bool>,
}

#[cfg(all(
    test,
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos")
))]
type PauseSignals = (
    tokio::sync::oneshot::Sender<()>,
    std::sync::mpsc::Receiver<()>,
);
#[cfg(all(
    test,
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos")
))]
#[derive(Clone)]
pub(crate) struct StatusPause(pub Arc<std::sync::Mutex<Option<PauseSignals>>>);

async fn device_status(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    work: solstone_core_ingest::DeviceJob,
    #[cfg(all(
        test,
        feature = "full-tests",
        any(target_os = "linux", target_os = "macos")
    ))]
    pause: Option<Extension<StatusPause>>,
    Json(body): Json<DeviceStatusBody>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let Ok(_publication) = solstone_core_ingest::start_device_write(&work) else {
            return device_required();
        };
        #[cfg(all(
            test,
            feature = "full-tests",
            any(target_os = "linux", target_os = "macos")
        ))]
        if let Some(Extension(pause)) = pause
            && let Some((started, release)) = pause.0.lock().unwrap().take()
        {
            started.send(()).unwrap();
            release
                .recv_timeout(std::time::Duration::from_secs(8))
                .unwrap();
        }
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        let cid = match require_device(&basis) {
            Ok(c) => c,
            Err(r) => return *r,
        };
        let scoped = match resolve_library_collection(body.collection) {
            Ok(col) => col,
            Err(r) => return *r,
        };
        let res = match scoped {
            None => update_device_status(
                &root.0,
                &cid,
                body.device_name.as_deref(),
                body.device_kind.as_deref(),
                body.access_state.as_deref(),
                body.icloud_waiting_count,
                body.scan_paused,
                body.source_enabled,
            ),
            Some(col) => library_collection_update_status(
                &root.0,
                &col,
                &cid,
                body.device_name.as_deref(),
                body.device_kind.as_deref(),
                body.access_state.as_deref(),
                body.icloud_waiting_count,
                body.scan_paused,
            ),
        };
        match res {
            Ok(()) => Json(json!({ "ok": true })).into_response(),
            Err(e) => bad_request(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("device status task failed"),
    }
}

#[derive(Deserialize)]
struct WantedQuery {
    #[serde(default = "default_wanted_limit")]
    limit: usize,
    #[serde(default)]
    collection_id: Option<String>,
    #[serde(default)]
    provider: Option<String>,
}

const fn default_wanted_limit() -> usize {
    20
}

async fn device_wanted(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    work: solstone_core_ingest::DeviceJob,
    Query(query): Query<WantedQuery>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let Ok(_publication) = solstone_core_ingest::start_device_write(&work) else {
            return device_required();
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        let cid = match require_device(&basis) {
            Ok(c) => c,
            Err(r) => return *r,
        };
        let scoped = match (query.collection_id, query.provider) {
            (None, None) => None,
            (Some(_), None) | (None, Some(_)) => {
                return bad_request("both collection_id and provider must be specified together");
            }
            (Some(collection_id), Some(provider)) => {
                let col = PhotoCollectionRef::Library {
                    collection_id,
                    provider,
                };
                match resolve_library_collection(Some(col)) {
                    Ok(opt) => opt,
                    Err(r) => return *r,
                }
            }
        };
        let res = match scoped {
            None => lease_wanted(&root.0, &cid, query.limit, None),
            Some(col) => {
                let store = default_photo_receipt_store(&root.0);
                lease_library_collection_wanted(&root.0, &col, &cid, query.limit, store.as_ref())
            }
        };
        match res {
            Ok(resp) => Json(resp).into_response(),
            Err(e) => internal_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("wanted list task failed"),
    }
}

#[derive(Deserialize)]
struct CopyUploadBody {
    #[serde(default)]
    collection: Option<PhotoCollectionRef>,
    asset_id: String,
    #[serde(default)]
    cloud_id: Option<String>,
    /// `"ok"` (default when `jpeg_base64` is provided), `"gone"`, or `"icloud_waiting"`.
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    jpeg_base64: Option<String>,
    #[serde(default)]
    metadata: Option<CopyMetadataOverride>,
    #[serde(default)]
    receipt_mode: Option<String>,
    #[serde(default)]
    wanted_revision: Option<String>,
    #[serde(default)]
    submitter_local_id: Option<String>,
}

async fn device_copy(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    work: solstone_core_ingest::DeviceJob,
    Json(body): Json<CopyUploadBody>,
) -> Response {
    let raw_receipt = body.receipt_mode.as_deref() == Some("raw_segment");
    let upload_root = Arc::clone(&root);
    let received = tokio::task::spawn_blocking(move || {
        let _publication = solstone_core_ingest::start_device_write(&work)
            .map_err(|_| Box::new(device_required()))?;
        receive_device_copy(&upload_root.0, &basis, body)
    })
    .await;
    let (outcome, cid) = match received {
        Ok(Ok(CopyResponse::Upload { outcome, cid })) => (outcome, cid),
        Ok(Ok(CopyResponse::NonCopy(status))) => {
            return Json(json!({"ok": true, "status": status})).into_response();
        }
        Ok(Err(response)) => return *response,
        Err(_) => return internal_error("photo copy task failed"),
    };
    let (day, stream, segment, duplicate, receipt_id, settled) = match outcome {
        CopyIngestOutcome::Received {
            day,
            stream,
            segment,
            duplicate,
            receipt_id,
            settled,
        } => (day, stream, segment, duplicate, receipt_id, settled),
        outcome @ (CopyIngestOutcome::Landed { .. }
        | CopyIngestOutcome::AlreadyReceived { .. }
        | CopyIngestOutcome::LeftOut { .. }) => return Json(outcome).into_response(),
    };
    if settled.is_none() {
        // A missed or delayed notice is recoverable by ordinary Sense discovery.
        // Neither connecting to the bus nor processing a photo blocks custody.
        let signal_root = Arc::clone(&root);
        let signal_day = day.clone();
        let signal_stream = stream.clone();
        let signal_segment = segment.clone();
        tokio::task::spawn_blocking(move || {
            if let Err(error) = solstone_core_ingest::notify_ingested_files(
                &signal_root.0,
                &cid,
                solstone_core_segment::PHOTOS_SOURCE,
                &signal_day,
                &signal_stream,
                &signal_segment,
                &[solstone_core_format::content::LIBRARY_PHOTO_RAW.to_owned()],
            ) {
                log::warn!("could not signal a received Photos Library segment: {error}");
            }
        });
    }
    if raw_receipt {
        return Json(json!({
            "status": "received",
            "receipt_id": receipt_id,
            "day": day, "stream": stream, "segment": segment, "duplicate": duplicate,
        }))
        .into_response();
    }
    // Earlier clients understand only a final disposition. A settled duplicate
    // keeps its verdict; any other durable receipt answers `landed` at once,
    // whatever Sense later decides. The journal's own counts stay exact.
    match settled {
        Some(final_result) => Json(*final_result).into_response(),
        None => Json(CopyIngestOutcome::Landed {
            day,
            stream,
            segment,
        })
        .into_response(),
    }
}

fn copy_retry_response() -> Response {
    error_envelope(
        "photos_library_retry",
        "Photo copy pending",
        "Try again shortly.",
        StatusCode::SERVICE_UNAVAILABLE,
    )
    .into_response()
}

enum CopyResponse {
    Upload {
        outcome: CopyIngestOutcome,
        cid: String,
    },
    NonCopy(&'static str),
}

fn receive_device_copy(
    root: &Path,
    basis: &AccessBasis,
    body: CopyUploadBody,
) -> Result<CopyResponse, Box<Response>> {
    if !photos_library_enabled(root) {
        return Err(Box::new(disabled_response()));
    }
    let cid = require_device(basis)?;
    let scoped = resolve_library_collection(body.collection)?;
    match body.status.as_deref() {
        Some(status @ ("gone" | "icloud_waiting")) => {
            let result = match scoped {
                None => mark_wanted_non_copy_with_cloud(
                    root,
                    &cid,
                    &body.asset_id,
                    body.cloud_id.as_deref(),
                    status,
                ),
                Some(col) => {
                    mark_library_collection_non_copy(root, &col, &cid, &body.asset_id, status)
                }
            }
            .map_err(|e| Box::new(bad_request(e)))?;
            return Ok(CopyResponse::NonCopy(result));
        }
        None | Some("ok") => {}
        Some(other) => {
            return Err(Box::new(bad_request(format!(
                "unsupported copy status: {other}"
            ))));
        }
    }
    let encoded = body
        .jpeg_base64
        .ok_or_else(|| Box::new(bad_request("missing jpeg_base64 payload")))?;
    let bytes = decode_copy_jpeg_base64(&encoded).map_err(|e| Box::new(bad_request(e)))?;
    let outcome = match scoped {
        None => solstone_core_photos_library::receive_photo_copy(
            root,
            &cid,
            &body.asset_id,
            body.cloud_id.as_deref(),
            &bytes,
            body.metadata.as_ref(),
        ),
        Some(col) => {
            let store = default_photo_receipt_store(root);
            let owner_zone = solstone_core_journal_config::owner_zone(root);
            let req = CollectionPhotoCopyRequest {
                collection: &col,
                submitter_cid: &cid,
                device_name: None,
                candidate_id: &body.asset_id,
                submitter_local_id: body.submitter_local_id.as_deref(),
                cloud_id: body.cloud_id.as_deref(),
                wanted_revision: body.wanted_revision.as_deref(),
                delivery_mode: DeliveryMode::Preview512,
                rendition: RenditionIdentity {
                    rendition_kind: RenditionKind::Preview,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                sender_original_sha256: None,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes: &bytes,
                submitted_filename: solstone_core_format::content::LIBRARY_PHOTO_RAW,
                overrides: body.metadata.as_ref(),
                owner_zone: Some(&owner_zone),
                now_ms: None,
            };
            receive_collection_photo_copy(root, &req, store.as_ref()).map(|out| {
                CopyIngestOutcome::Received {
                    day: out.coordinate.day,
                    stream: out.coordinate.stream,
                    segment: out.coordinate.segment,
                    duplicate: out.duplicate,
                    receipt_id: out.receipt_id,
                    settled: None,
                }
            })
        }
    }
    .map_err(|error| {
        Box::new(match error {
            PhotoCopyError::Invalid(detail) | PhotoCopyError::NotWanted(detail) => {
                bad_request(detail)
            }
            PhotoCopyError::SelectionPending(_) => copy_retry_response(),
            PhotoCopyError::Retry(detail) => {
                log::warn!("Photos Library could not save a copy: {detail}");
                copy_retry_response()
            }
        })
    })?;
    Ok(CopyResponse::Upload { outcome, cid })
}

async fn api_state(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        let live_seen = solstone_core_sol_link::live_seen_for(&root.0);
        match dashboard_state_with_live_seen(&root.0, &live_seen) {
            Ok(state) => Json(overlay_canonical_device_labels(&root.0, state)).into_response(),
            Err(e) => internal_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("photos state task failed"),
    }
}

/// Overlay canonical server-side disambiguated device labels onto the Photos
/// dashboard payload while preserving scan-time `DeviceState.name` fallback
/// when a device is absent from the ledger or descriptions are unreadable.
fn overlay_canonical_device_labels(
    journal: &Path,
    state: impl serde::Serialize,
) -> serde_json::Value {
    let mut value = serde_json::to_value(state).unwrap_or_else(|_| json!({}));
    #[cfg(feature = "host")]
    {
        let canonical = match solstone_core_sol_link::ledger::read_authorized_clients(
            &journal.join("link/authorized_clients.json"),
        ) {
            solstone_core_sol_link::ledger::AuthorizedClientsRead::Present(clients) => {
                let descriptions =
                    solstone_core_sol_link::client_description_store::read_descriptions(journal)
                        .unwrap_or_default();
                solstone_core_sol_link::disambiguated_labels(&clients, &descriptions, "")
            }
            _ => std::collections::BTreeMap::new(),
        };
        if let Some(devices) = value.get_mut("devices").and_then(|v| v.as_array_mut()) {
            for dev in devices {
                if let Some(cid) = dev.get("cid").and_then(|v| v.as_str()).map(str::to_owned)
                    && let Some(label) = canonical.get(&cid).filter(|s| !s.is_empty())
                    && let Some(obj) = dev.as_object_mut()
                {
                    obj.insert("disambiguated_label".to_owned(), json!(label));
                    obj.insert(
                        "cid_short".to_owned(),
                        json!(solstone_core_sol_link::cid_short_16(&cid)),
                    );
                }
            }
        }
    }
    #[cfg(not(feature = "host"))]
    let _ = journal;
    value
}

#[derive(Deserialize)]
struct RangeBody {
    range: RangeSpec,
}

async fn api_choose_range(
    Extension(root): Extension<Arc<JournalRoot>>,
    work: solstone_core_ingest::DeviceJob,
    Extension(basis): Extension<AccessBasis>,
    Json(body): Json<RangeBody>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let _publication = match solstone_core_ingest::start_device_write(&work) {
            Ok(permit) => permit,
            Err(status) => return status.into_response(),
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        let live_seen = solstone_core_sol_link::live_seen_for(&root.0);
        match choose_range_with_live_seen(&root.0, &body.range, Some(&live_seen)) {
            Ok(state) => Json(overlay_canonical_device_labels(&root.0, state)).into_response(),
            Err(e) => mutation_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("choose range task failed"),
    }
}

async fn api_widen_range(
    Extension(root): Extension<Arc<JournalRoot>>,
    work: solstone_core_ingest::DeviceJob,
    Extension(basis): Extension<AccessBasis>,
    Json(body): Json<RangeBody>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let _publication = match solstone_core_ingest::start_device_write(&work) {
            Ok(permit) => permit,
            Err(status) => return status.into_response(),
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        let live_seen = solstone_core_sol_link::live_seen_for(&root.0);
        match widen_range_with_live_seen(&root.0, &body.range, Some(&live_seen)) {
            Ok(state) => Json(overlay_canonical_device_labels(&root.0, state)).into_response(),
            Err(e) => mutation_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("widen range task failed"),
    }
}

async fn api_pause(
    Extension(root): Extension<Arc<JournalRoot>>,
    work: solstone_core_ingest::DeviceJob,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let _publication = match solstone_core_ingest::start_device_write(&work) {
            Ok(permit) => permit,
            Err(status) => return status.into_response(),
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        let live_seen = solstone_core_sol_link::live_seen_for(&root.0);
        match set_paused_with_live_seen(&root.0, true, Some(&live_seen)) {
            Ok(state) => Json(overlay_canonical_device_labels(&root.0, state)).into_response(),
            Err(e) => mutation_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("pause task failed"),
    }
}

async fn api_resume(
    Extension(root): Extension<Arc<JournalRoot>>,
    work: solstone_core_ingest::DeviceJob,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        let _publication = match solstone_core_ingest::start_device_write(&work) {
            Ok(permit) => permit,
            Err(status) => return status.into_response(),
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        let live_seen = solstone_core_sol_link::live_seen_for(&root.0);
        match set_paused_with_live_seen(&root.0, false, Some(&live_seen)) {
            Ok(state) => Json(overlay_canonical_device_labels(&root.0, state)).into_response(),
            Err(e) => mutation_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("resume task failed"),
    }
}

#[cfg(all(
    test,
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos")
))]
#[derive(Clone)]
pub(crate) struct BeforeTurnOff(
    pub StatusPause,
    pub Arc<std::sync::Mutex<Option<tokio::sync::oneshot::Sender<()>>>>,
);

async fn api_turn_off(
    #[cfg(all(
        test,
        feature = "full-tests",
        any(target_os = "linux", target_os = "macos")
    ))]
    pause: Option<Extension<BeforeTurnOff>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    work: solstone_core_ingest::DeviceJob,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        #[cfg(all(
            test,
            feature = "full-tests",
            any(target_os = "linux", target_os = "macos")
        ))]
        let _done = pause.map(|Extension(BeforeTurnOff(status, done))| {
            let (started, release) = status.0.lock().unwrap().take().unwrap();
            started.send(()).unwrap();
            release
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
            done.lock().unwrap().take().unwrap()
        });
        let _publication = match solstone_core_ingest::start_device_write(&work) {
            Ok(permit) => permit,
            Err(status) => return status.into_response(),
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        let live_seen = solstone_core_sol_link::live_seen_for(&root.0);
        match turn_off_with_live_seen(&root.0, Some(&live_seen)) {
            Ok(state) => Json(overlay_canonical_device_labels(&root.0, state)).into_response(),
            Err(e) => mutation_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("turn off task failed"),
    }
}

#[derive(Deserialize)]
struct PhotosListQuery {
    #[serde(default)]
    month: Option<String>,
    #[serde(default)]
    cursor: Option<String>,
    #[serde(default)]
    limit: Option<usize>,
}

async fn api_photos(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    Query(query): Query<PhotosListQuery>,
) -> Response {
    match tokio::task::spawn_blocking(move || {
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        match list_landed_photos(
            &root.0,
            query.month.as_deref(),
            query.cursor.as_deref(),
            query.limit,
        ) {
            Ok(page) => Json(page).into_response(),
            Err(e) => internal_error(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("photos listing task failed"),
    }
}

#[derive(Deserialize)]
struct TrashBody {
    segments: Vec<TrashSegmentRef>,
}

async fn api_trash(
    Extension(root): Extension<Arc<JournalRoot>>,
    work: solstone_core_ingest::DeviceJob,
    Extension(basis): Extension<AccessBasis>,
    headers: HeaderMap,
    Json(body): Json<TrashBody>,
) -> Response {
    let ua = headers
        .get(USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    match tokio::task::spawn_blocking(move || {
        let _publication = match solstone_core_ingest::start_device_write(&work) {
            Ok(permit) => permit,
            Err(status) => return status.into_response(),
        };
        if !photos_library_enabled(&root.0) {
            return disabled_response();
        }
        if let Err(r) = require_owner_or_device(&basis) {
            return *r;
        }
        match trash_chosen_photos(&root.0, &body.segments, ua.as_deref()) {
            Ok(result) => Json(result).into_response(),
            Err(e) => bad_request(e),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => internal_error("photos trash task failed"),
    }
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
    use tower::ServiceExt;

    use super::*;

    #[cfg(all(feature = "host", any(target_os = "linux", target_os = "macos")))]
    #[test]
    fn queued_dashboard_cannot_turn_off_surviving_scanner() {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .max_blocking_threads(1)
            .build()
            .unwrap()
            .block_on(check_dashboard_removal());
    }

    #[cfg(all(feature = "host", any(target_os = "linux", target_os = "macos")))]
    async fn check_dashboard_removal() {
        use solstone_core_sol_link::generations::{
            Removal, carriers::Registry, publication::admission::Identity,
        };
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let survivor = format!("sha256:{}", "22".repeat(32));
        let cid = format!("sha256:{}", "11".repeat(32));
        update_device_status(
            journal,
            &survivor,
            Some("Phone"),
            Some("iphone"),
            Some("authorized"),
            None,
            None,
            None,
        )
        .unwrap();
        let devices = journal.join("config/photos-library/devices.json");
        let before = std::fs::read(&devices).unwrap();
        let live = Registry::default();
        let (lease, _rx) = live
            .generation(Identity {
                id: [5; 16],
                cid: [0x11; 32],
            })
            .unwrap();
        let basis = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
            leaf_spki: vec![],
        };
        let app = test_app(journal.to_owned(), basis)
            .layer(Extension(solstone_core_ingest::DeviceWrites(lease.work())));
        let endpoint = "/app/sources/photos/api/turn-off";
        let (release, wait) = std::sync::mpsc::channel::<()>();
        let (entered, ready) = tokio::sync::oneshot::channel();
        let held = tokio::task::spawn_blocking(move || {
            entered.send(()).unwrap();
            wait.recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
        });
        ready.await.unwrap();
        let mut pending = std::pin::pin!(send_json(&app, "POST", endpoint, None));
        tokio::select! {biased;
            result=&mut pending=>panic!("unexpected turn-off {result:?}"),
            _=tokio::task::yield_now()=>{}
        }
        drop(live.retire(&Removal {
            certificates: [[0x11; 32]].into(),
            generations: Default::default(),
        }));
        solstone_core_photos_library::revoke_device(journal, &cid).unwrap();
        release.send(()).unwrap();
        held.await.unwrap();
        assert_eq!(pending.await.0, StatusCode::FORBIDDEN);
        assert_eq!(std::fs::read(&devices).unwrap(), before);
        let owner = test_app(journal.to_owned(), AccessBasis::Localhost);
        let (status, body) = send_json(&owner, "POST", endpoint, None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(!devices.exists());
    }

    fn test_app(root: std::path::PathBuf, basis: AccessBasis) -> Router {
        router()
            .layer(Extension(Arc::new(JournalRoot(root))))
            .layer(Extension(basis))
    }

    async fn send_json(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<serde_json::Value>,
    ) -> (StatusCode, serde_json::Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        let req = if let Some(val) = body {
            builder = builder.header("content-type", "application/json");
            builder
                .body(Body::from(serde_json::to_vec(&val).unwrap()))
                .unwrap()
        } else {
            builder.body(Body::empty()).unwrap()
        };
        let resp = app.clone().oneshot(req).await.unwrap();
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
        let parsed = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (status, parsed)
    }

    #[cfg(feature = "host")]
    fn authorize_takeout(root: &Path, generation: &str) {
        std::fs::create_dir_all(root.join("link")).unwrap();
        let entries=["0123456789abcdef".repeat(4),"f".repeat(64)].map(|v|json!({
            "fingerprint":format!("sha256:{v}"),"device_label":"Computer","paired_at":"2026-08-13T00:00:00Z",
            "instance_id":generation,"role":"observer","kind":"cert"}));
        std::fs::write(
            root.join("link/authorized_clients.json"),
            json!(entries).to_string(),
        )
        .unwrap();
    }
    #[cfg(feature = "host")]
    fn takeout_start(total: usize) -> serde_json::Value {
        json!({"version":2,"action":{"op":"start","total":total,"fingerprint":"a".repeat(64),
            "local":{"input_kind":"archives","has_tgz":false,"duplicates":0,"unsupported":0,
            "unreadable":0,"metadata_errors":0,"trashed":0,"ambiguous":0}}})
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn takeout_is_paired_only_and_empty_selection_leaves_no_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_owned();
        let uri = "/app/devices/takeout-photos";
        let owner = test_app(path.clone(), AccessBasis::Localhost);
        let app = device_app(path.clone());
        authorize_takeout(&path, "one");
        let before = snapshot_tree(&path);
        let start = takeout_start(0);
        assert_eq!(
            send_json(&owner, "POST", uri, Some(start.clone())).await.0,
            StatusCode::FORBIDDEN
        );
        let mut invalid = start.clone();
        invalid["action"]["path"] = json!("unexpected");
        assert_eq!(
            send_json(&app, "POST", uri, Some(invalid)).await.0,
            StatusCode::BAD_REQUEST
        );
        let (status, body) = send_json(&app, "POST", uri, Some(start.clone())).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["run"].as_str().unwrap().len(), 64);
        assert_eq!(
            send_json(&app, "POST", uri, Some(start.clone())).await.0,
            StatusCode::CONFLICT
        );
        let seal = json!({"version":2,"review_id":body["review_id"],"run":body["run"],"action":{"op":"seal"}});
        let (status, body) = send_json(&app, "POST", uri, Some(seal)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["selected"], 0);
        assert_eq!(body["complete"], true);
        assert_eq!(
            send_json(&app, "POST", uri, Some(start)).await.0,
            StatusCode::OK
        );
        assert_eq!(snapshot_tree(&path), before);
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn takeout_dashboard_binds_the_origin_pair_and_a_single_review() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        authorize_takeout(path, "one");
        let base = router().layer(Extension(Arc::new(JournalRoot(path.to_owned()))));
        let owner = base.clone().layer(Extension(AccessBasis::Localhost));
        let peer = |id: &str| {
            base.clone().layer(Extension(AccessBasis::LinkedDevice {
                carrier: Carrier::Direct,
                cid: LinkedDeviceCid::try_from(format!("sha256:{id}").as_str()).unwrap(),
                leaf_spki: Vec::new(),
            }))
        };
        let app = peer(&"0123456789abcdef".repeat(4));
        let other = peer(&"f".repeat(64));
        let device = "/app/devices/takeout-photos";
        let dash = "/app/import/api/takeout-photos/review";
        for step in 0..3 {
            let (status, r) = send_json(&app, "POST", device, Some(takeout_start(1))).await;
            assert_eq!(status, StatusCode::OK);
            assert_ne!(r["run"], r["review_id"]);
            let uri = format!("{dash}?review_id={}", r["review_id"].as_str().unwrap());
            let command = |a: serde_json::Value| {
                Some(json!({"version":2,"run":r["run"],"review_id":r["review_id"],"action":a}))
            };
            let batch = json!({"op":"batch","offset":0,"rows":[{
                "capture_time":{"kind":"exact_instant","instant":"2024-01-02T12:00:00Z","provenance":"sidecar","recorded_offset_seconds":0},
                "shared":false,"edited":false,"favorite":true,"screenshot":false}]});
            assert_eq!(
                send_json(&app, "POST", device, command(batch)).await.0,
                StatusCode::OK
            );
            assert_eq!(
                send_json(&app, "POST", device, command(json!({"op":"seal"})))
                    .await
                    .1["selected"],
                1
            );
            assert_eq!(
                send_json(&other, "POST", device, Some(takeout_start(1)))
                    .await
                    .0,
                StatusCode::CONFLICT
            );
            assert_eq!(
                send_json(&other, "POST", device, command(json!({"op":"cancel"})))
                    .await
                    .0,
                StatusCode::GONE
            );
            assert_eq!(
                send_json(&other, "GET", &uri, None).await.1,
                json!({"kind":"idle"})
            );
            assert_eq!(
                send_json(&owner, "GET", dash, None).await.1,
                json!({"kind":"idle"})
            );
            let view = send_json(&owner, "GET", &uri, None).await.1;
            assert_eq!(view["kind"], "selection_ready");
            assert_eq!(view, send_json(&app, "GET", &uri, None).await.1);
            assert!(view["device_name"].is_string());
            assert!(view.get("run").is_none());
            assert_ne!(view["run_id"], r["run"]);
            let confirm = Some(json!({"action":"confirm_import","run_id":view["run_id"]}));
            assert_eq!(
                send_json(&other, "POST", dash, confirm.clone()).await.0,
                StatusCode::CONFLICT
            );
            assert_eq!(
                send_json(&app, "POST", device, command(json!({"op":"confirm"})))
                    .await
                    .0,
                StatusCode::BAD_REQUEST
            );
            assert_eq!(
                send_json(&app, "POST", device, command(json!({"op":"claim"})))
                    .await
                    .0,
                StatusCode::CONFLICT
            );
            if step == 0 {
                let cancel = json!({"action":"cancel_run","run_id":view["run_id"]});
                assert_eq!(
                    send_json(&app, "POST", dash, Some(cancel)).await.1["kind"],
                    "cancelled"
                );
                assert_eq!(
                    send_json(&app, "POST", device, command(json!({"op":"status"})))
                        .await
                        .1["review"],
                    "cancelled"
                );
            } else if step == 1 {
                authorize_takeout(path, "two");
            } else {
                assert_eq!(
                    send_json(&owner, "POST", dash, confirm.clone()).await.1["kind"],
                    "confirmed"
                );
                assert_eq!(
                    send_json(&app, "POST", device, command(json!({"op":"status"})))
                        .await
                        .1["review"],
                    "approved"
                );
                assert_eq!(
                    send_json(&app, "POST", device, command(json!({"op":"cancel"})))
                        .await
                        .0,
                    StatusCode::OK
                );
            }
            assert_eq!(
                send_json(&owner, "POST", dash, confirm).await.0,
                StatusCode::CONFLICT
            );
            assert_eq!(
                send_json(&app, "GET", &uri, None).await.1,
                json!({"kind":"idle"})
            );
            assert_eq!(
                send_json(&app, "POST", device, command(json!({"op":"claim"})))
                    .await
                    .0,
                StatusCode::GONE
            );
            assert!(!path.join("imports").exists());
        }
    }
    fn snapshot_tree(root: &Path) -> Vec<(std::path::PathBuf, Option<Vec<u8>>)> {
        fn walk(base: &Path, cur: &Path, out: &mut Vec<(std::path::PathBuf, Option<Vec<u8>>)>) {
            let mut entries: Vec<_> = std::fs::read_dir(cur)
                .unwrap()
                .map(|e| e.unwrap())
                .collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let path = entry.path();
                let rel = path.strip_prefix(base).unwrap().to_path_buf();
                if entry.file_type().unwrap().is_dir() {
                    out.push((rel, None));
                    walk(base, &path, out);
                } else {
                    out.push((rel, Some(std::fs::read(&path).unwrap())));
                }
            }
        }
        let mut out = Vec::new();
        walk(root, root, &mut out);
        out
    }

    #[tokio::test]
    async fn routes_keep_photos_open_across_empty_legacy_folder_and_disabled_states() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();

        // Seed a populated entities/<person>/ directory so any accidental face-index lock
        // acquisition on an unconfigured visit shows up in the recursive tree snapshot.
        std::fs::create_dir_all(root.join("entities/alice")).unwrap();
        std::fs::write(root.join("entities/alice/faceprints.npz"), b"synthetic").unwrap();

        // 1. Fresh empty journal: dashboard reads return 200 ready_to_set_up with zero disk writes;
        //    mutations refuse with 400 (no holding or lock created); device route rejects Localhost.
        let owner_app = test_app(root.clone(), AccessBasis::Localhost);
        let before_empty = snapshot_tree(&root);
        let (st, body) = send_json(&owner_app, "GET", "/app/sources/photos/api/state", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["source"], "photos");
        assert_eq!(body["state"], "ready_to_set_up");
        assert_eq!(body["substate"], "never_set_up");
        assert_eq!(body["capable_device_kinds"], json!([]));
        assert_eq!(body["devices"], json!([]));
        assert_eq!(body["progress"]["in_journal"], 0);
        assert_eq!(body["profile_pics_enabled"], false);
        let (st, photos_page) =
            send_json(&owner_app, "GET", "/app/sources/photos/api/photos", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(photos_page["items"], json!([]));
        assert_eq!(snapshot_tree(&root), before_empty);

        for (uri, payload) in [
            (
                "/app/sources/photos/api/choose-range",
                Some(json!({"range": "1y"})),
            ),
            (
                "/app/sources/photos/api/widen-range",
                Some(json!({"range": "all"})),
            ),
            ("/app/sources/photos/api/pause", None),
            ("/app/sources/photos/api/resume", None),
            ("/app/sources/photos/api/turn-off", None),
        ] {
            let (st, _) = send_json(&owner_app, "POST", uri, payload).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "empty journal {uri}");
        }
        assert_eq!(snapshot_tree(&root), before_empty);

        let (st, _) = send_json(
            &owner_app,
            "GET",
            "/app/devices/photos-library/wanted",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);

        // 2. Non-Apple watched folder + direct image import + paired legacy iOS client:
        //    /app/sources/api/folders sees the folder, Photos stays ready_to_set_up with empty
        //    capable_device_kinds, zero disk writes, and /trash refuses non-library streams.
        let old_cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let new_cid = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        std::fs::create_dir_all(root.join("link")).unwrap();
        std::fs::write(
            root.join("link/authorized_clients.json"),
            serde_json::to_vec(&json!([
                {"kind":"cert","fingerprint":old_cid,"device_label":"Old iPhone","paired_at":"2026-11-01T00:00:00Z","instance_id":"old-1"},
                {"kind":"cert","fingerprint":new_cid,"device_label":"Test Phone","paired_at":"2026-11-25T00:00:00Z","instance_id":"new-1"}
            ]))
            .unwrap(),
        )
        .unwrap();
        let folder_dir = root.join("config/folders/camera-roll-linux");
        std::fs::create_dir_all(&folder_dir).unwrap();
        std::fs::write(
            folder_dir.join("folder.json"),
            serde_json::to_vec(&json!({
                "v": 1,
                "id": "folder-photos-1",
                "name": "Pictures",
                "facet": null,
                "kinds": ["photos"],
                "devices": { old_cid: "2026-11-27T17:00:00Z" },
                "last_synced_at": "2026-11-27T17:00:00Z",
                "event_count": 2
            }))
            .unwrap(),
        )
        .unwrap();
        let import_seg = root.join("chronicle/20261120/import.image/120000");
        std::fs::create_dir_all(&import_seg).unwrap();
        std::fs::write(import_seg.join("original.jpg"), b"synthetic-import-jpeg").unwrap();

        let folders_app = crate::folders_source::router()
            .layer(Extension(Arc::new(JournalRoot(root.clone()))))
            .layer(Extension(AccessBasis::Localhost));
        let (st, folders_body) =
            send_json(&folders_app, "GET", "/app/sources/api/folders", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(folders_body["folders"].as_array().unwrap().len(), 1);
        assert_eq!(folders_body["folders"][0]["id"], "folder-photos-1");

        let before_folder_read = snapshot_tree(&root);
        let (st, body) = send_json(&owner_app, "GET", "/app/sources/photos/api/state", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["state"], "ready_to_set_up");
        assert_eq!(body["substate"], "never_set_up");
        assert_eq!(body["capable_device_kinds"], json!([]));
        assert_eq!(body["progress"]["in_journal"], 0);
        let (st, photos_page) =
            send_json(&owner_app, "GET", "/app/sources/photos/api/photos", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(photos_page["items"], json!([]));
        let (st, trash_res) = send_json(
            &owner_app,
            "POST",
            "/app/sources/photos/api/trash",
            Some(json!({
                "segments": [
                    {"day": "20261120", "stream": "import.image", "segment": "120000"},
                    {"day": "20261120", "stream": "folder", "segment": "120000"}
                ]
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(trash_res["moved"], 0);
        assert_eq!(trash_res["failed"], 2);
        assert_eq!(snapshot_tree(&root), before_folder_read);

        let dev_basis = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(new_cid).unwrap(),
            leaf_spki: Vec::new(),
        };
        let dev_app = test_app(root.clone(), dev_basis);

        // 3. Explicit `photos_library.enabled: false` returns 404 photos_library_disabled on
        //    device routes AND all dashboard API routes (read + mutations).
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"photos_library":{"enabled":false}}"#,
        )
        .unwrap();
        for (app, method, uri, payload) in [
            (&dev_app, "GET", "/app/devices/photos-library/wanted", None),
            (&owner_app, "GET", "/app/sources/photos/api/state", None),
            (&owner_app, "GET", "/app/sources/photos/api/photos", None),
            (
                &owner_app,
                "POST",
                "/app/sources/photos/api/choose-range",
                Some(json!({"range": "1y"})),
            ),
            (
                &owner_app,
                "POST",
                "/app/sources/photos/api/widen-range",
                Some(json!({"range": "all"})),
            ),
            (&owner_app, "POST", "/app/sources/photos/api/pause", None),
            (&owner_app, "POST", "/app/sources/photos/api/resume", None),
            (&owner_app, "POST", "/app/sources/photos/api/turn-off", None),
            (
                &owner_app,
                "POST",
                "/app/sources/photos/api/trash",
                Some(json!({"segments": []})),
            ),
        ] {
            let (st, body) = send_json(app, method, uri, payload).await;
            assert_eq!(st, StatusCode::NOT_FOUND, "disabled {method} {uri}");
            assert_eq!(
                body["reason_code"], "photos_library_disabled",
                "disabled reason_code {method} {uri}"
            );
        }

        // 4. Remove explicit false -> default ON; capable iPhone checks in with source_enabled=false.
        std::fs::write(root.join("config/journal.json"), r#"{}"#).unwrap();
        let (st, _) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/status",
            Some(json!({
                "device_name": "Test Phone",
                "device_kind": "iphone",
                "access_state": "not_determined",
                "icloud_waiting_count": 0,
                "scan_paused": false,
                "source_enabled": false
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(!root.join("config/photos-library").exists());

        let (st, body) = send_json(&owner_app, "GET", "/app/sources/photos/api/state", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["source"], "photos");
        assert_eq!(body["state"], "ready_to_set_up");
        assert_eq!(body["capable_device_kinds"], json!(["iphone"]));

        // LinkedDevice drives full scan -> choose-range -> wanted -> pause -> resume -> turn-off.
        let (st, _) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "scan_id": "attempt",
                "device_name": "Test Phone",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": [
                    {"id": "sa1", "subtype": 1000000220, "title": "Captured by Me", "count": 1},
                    {"id": "sa2", "subtype": 1000000218, "title": "Recently Saved", "count": 0}
                ]
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        // Mid-scan precondition checks: choose-range, widen-range, pause, resume refuse with 400.
        for (uri, payload) in [
            (
                "/app/sources/photos/api/choose-range",
                Some(json!({"range": "1y"})),
            ),
            (
                "/app/sources/photos/api/widen-range",
                Some(json!({"range": "all"})),
            ),
            ("/app/sources/photos/api/pause", None),
            ("/app/sources/photos/api/resume", None),
        ] {
            let (st, _) = send_json(&owner_app, "POST", uri, payload).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "mid-scan {uri}");
        }

        let (st, _) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/scan/changes",
            Some(json!({})),
        )
        .await;
        assert_eq!(st, StatusCode::LOCKED);
        let (st, _) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({"scan_id": "previous"})),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);
        let (st, _) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/scan/batch",
            Some(json!({
                "scan_id": "attempt",
                "batch_index": 0,
                "items_checked": 1,
                "rows": [{
                    "id": "photo-1",
                    "capturedAt": "2026-11-19T12:00:00Z",
                    "mediaType": "photo",
                    "albums": [{"id": "sa1", "kind": "smart", "subtype": 1000000220}]
                }]
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        let (st, _) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({
                "scan_id": "attempt",
                "items_checked": 1,
                "access_state": "authorized"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        // Before range choice -> wanted list is empty!
        let (st, wanted) =
            send_json(&dev_app, "GET", "/app/devices/photos-library/wanted", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(wanted["wanted"].as_array().unwrap().len(), 0);

        // Owner chooses "all" -> wanted list exposes photo-1.
        let (st, chosen) = send_json(
            &owner_app,
            "POST",
            "/app/sources/photos/api/choose-range",
            Some(json!({"range": "all"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(chosen["choice"]["range"], "all");
        let (same, replay) = send_json(
            &dev_app,
            "POST",
            "/app/sources/photos/api/choose-range",
            Some(json!({"range":"all"})),
        )
        .await;
        assert_eq!(same, StatusCode::OK);
        assert_eq!(replay["choice"], chosen["choice"]);
        let (stale, reply) = send_json(
            &owner_app,
            "POST",
            "/app/sources/photos/api/choose-range",
            Some(json!({"range":"none"})),
        )
        .await;
        assert_eq!(stale, StatusCode::BAD_REQUEST);
        assert_eq!(reply["reason_code"], "choice_already_saved");

        let (st, wanted) =
            send_json(&dev_app, "GET", "/app/devices/photos-library/wanted", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(wanted["wanted"].as_array().unwrap().len(), 1);
        assert_eq!(wanted["wanted"][0]["asset_id"], "photo-1");

        // Receipt stays available with Sense and the notification socket offline.
        let upload = json!({"asset_id":"photo-1","receipt_mode":"raw_segment","jpeg_base64":"/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACP/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AP7//2Q=="});
        let (st, receipt) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/copy",
            Some(upload.clone()),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{receipt}");
        assert_eq!(receipt["status"], "received");
        assert_eq!(receipt["duplicate"], false);
        let receipt_id = receipt["receipt_id"].as_str().unwrap();
        assert!(
            root.join("chronicle")
                .join(receipt["day"].as_str().unwrap())
                .join("photos")
                .join(receipt["segment"].as_str().unwrap())
                .join("library_photo.jpg")
                .is_file()
        );
        let (_, replay) = send_json(
            &dev_app,
            "POST",
            "/app/devices/photos-library/copy",
            Some(upload),
        )
        .await;
        assert_eq!(replay["receipt_id"], receipt_id);
        assert_eq!(replay["duplicate"], true);
        let (_, pending) =
            send_json(&owner_app, "GET", "/app/sources/photos/api/state", None).await;
        assert_eq!(pending["progress"]["transferred"], 1);
        assert_eq!(pending["progress"]["pending_analysis"], 1);
        assert_eq!(pending["progress"]["in_journal"], 0);

        // Pause stops wanted leases; resume restores them; turn-off removes holding area.
        let (st, paused) =
            send_json(&owner_app, "POST", "/app/sources/photos/api/pause", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(paused["state"], "paused");
        let (st, wanted) =
            send_json(&dev_app, "GET", "/app/devices/photos-library/wanted", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(wanted["paused"], true);
        assert_eq!(wanted["wanted"].as_array().unwrap().len(), 0);

        let (st, resumed) =
            send_json(&owner_app, "POST", "/app/sources/photos/api/resume", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(resumed["state"], "on");

        let (st, off) =
            send_json(&owner_app, "POST", "/app/sources/photos/api/turn-off", None).await;
        assert_eq!(st, StatusCode::OK);
        assert!(!root.join("config/photos-library").exists());
        assert_eq!(off["state"], "off");

        // After turn-off, unpairing the capable device keeps GET /api/state open with empty capable_device_kinds.
        std::fs::write(root.join("link/authorized_clients.json"), b"[]").unwrap();
        let (st, after_unpair) =
            send_json(&owner_app, "GET", "/app/sources/photos/api/state", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(after_unpair["state"], "off");
        assert_eq!(after_unpair["capable_device_kinds"], json!([]));
    }

    #[tokio::test]
    async fn corrupt_holding_state_still_returns_internal_server_error_on_mutations() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        selected_source(&root);
        std::fs::write(root.join("config/photos-library/state.json"), b"{corrupt").unwrap();
        let owner_app = test_app(root, AccessBasis::Localhost);
        for (uri, payload) in [
            (
                "/app/sources/photos/api/choose-range",
                Some(json!({"range": "1y"})),
            ),
            (
                "/app/sources/photos/api/widen-range",
                Some(json!({"range": "all"})),
            ),
            ("/app/sources/photos/api/pause", None),
            ("/app/sources/photos/api/resume", None),
        ] {
            let (st, _) = send_json(&owner_app, "POST", uri, payload).await;
            assert_eq!(
                st,
                StatusCode::INTERNAL_SERVER_ERROR,
                "corrupt state.json must stay 500 on {uri}"
            );
        }
    }
    const TINY_JPEG: &str = "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/wAALCAABAAEBAREA/8QAFAABAAAAAAAAAAAAAAAAAAAACP/EABQQAQAAAAAAAAAAAAAAAAAAAAD/2gAIAQEAAD8AP7//2Q==";

    fn device_app(root: std::path::PathBuf) -> Router {
        let cid = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        test_app(
            root,
            AccessBasis::LinkedDevice {
                carrier: Carrier::Direct,
                cid: LinkedDeviceCid::try_from(cid).unwrap(),
                leaf_spki: Vec::new(),
            },
        )
    }

    fn selected_source(root: &Path) {
        use solstone_core_photos_library::types::{
            AssetAlbumRef, SMART_CAPTURED_BY_ME, SMART_RECENTLY_SAVED,
        };
        let row = |id: &str, subtype: i64| ScanAssetRow {
            id: id.to_owned(),
            captured_at: Some("2026-11-19T18:00:00Z".to_owned()),
            media_type: "photo".to_owned(),
            favorite: subtype == SMART_CAPTURED_BY_ME,
            albums: vec![AssetAlbumRef {
                id: format!("sa-{subtype}"),
                kind: "smart".to_owned(),
                subtype,
                title: None,
            }],
            ..ScanAssetRow::default()
        };
        let catalog = [SMART_CAPTURED_BY_ME, SMART_RECENTLY_SAVED]
            .into_iter()
            .map(|subtype| SmartAlbumCatalogEntry {
                id: format!("sa-{subtype}"),
                subtype,
                title: None,
                count: 1,
            })
            .collect();
        let cid = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        solstone_core_photos_library::scan_start(
            root,
            cid,
            "Phone",
            "iphone",
            "authorized",
            2,
            catalog,
        )
        .unwrap();
        solstone_core_photos_library::scan_batch(
            root,
            cid,
            0,
            vec![
                row("own", SMART_CAPTURED_BY_ME),
                row("saved", SMART_RECENTLY_SAVED),
            ],
            Some(2),
        )
        .unwrap();
        solstone_core_photos_library::scan_finish(root, cid, Some(2), None, None, None).unwrap();
        solstone_core_photos_library::choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
    }

    #[tokio::test]
    async fn copy_route_types_refusals_and_answers_earlier_clients_without_waiting() {
        let copy = |asset: &str| json!({"asset_id": asset, "jpeg_base64": TINY_JPEG});

        // Nothing is set up yet: the copy is asked for again later.
        let fresh = tempfile::tempdir().unwrap();
        let app = device_app(fresh.path().to_path_buf());
        let (st, _) = send_json(
            &app,
            "POST",
            "/app/devices/photos-library/copy",
            Some(copy("own")),
        )
        .await;
        assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
        assert!(!fresh.path().join("chronicle").exists());

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        selected_source(&root);
        let app = device_app(root.clone());

        // A photo the selection does not hold is refused for good.
        let (st, _) = send_json(
            &app,
            "POST",
            "/app/devices/photos-library/copy",
            Some(copy("unknown")),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert!(!root.join("chronicle").exists());

        // An earlier client is answered `landed` at once, with Sense never run.
        let (st, landed) = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            send_json(
                &app,
                "POST",
                "/app/devices/photos-library/copy",
                Some(copy("own")),
            ),
        )
        .await
        .expect("an earlier client waited on Sense");
        assert_eq!(st, StatusCode::OK, "{landed}");
        assert_eq!(landed["status"], "landed");
        let raw = |body: &serde_json::Value| {
            root.join("chronicle")
                .join(body["day"].as_str().unwrap())
                .join(body["stream"].as_str().unwrap())
                .join(body["segment"].as_str().unwrap())
                .join(solstone_core_format::content::LIBRARY_PHOTO_RAW)
        };
        assert!(raw(&landed).is_file());

        // A resend of a photo already settled as left out keeps that verdict.
        let (st, saved) = send_json(
            &app,
            "POST",
            "/app/devices/photos-library/copy",
            Some(json!({"asset_id": "saved", "jpeg_base64": TINY_JPEG, "receipt_mode": "raw_segment"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{saved}");
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"faces":{"photo_match_enabled":false}}"#,
        )
        .unwrap();
        assert!(!solstone_core_photos_library::process_raw_photo(&root, &raw(&saved)).unwrap());
        let (st, verdict) = send_json(
            &app,
            "POST",
            "/app/devices/photos-library/copy",
            Some(copy("saved")),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{verdict}");
        assert_eq!(verdict["status"], "left_out");
        assert_eq!(verdict["reason"], "face_check_off");
    }

    #[tokio::test]
    async fn a_source_turned_off_in_config_answers_not_enabled_once_set_up() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        selected_source(&root);
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"photos_library":{"enabled":false}}"#,
        )
        .unwrap();
        let owner = test_app(root.clone(), AccessBasis::Localhost);
        let (st, body) = send_json(&owner, "GET", "/app/sources/photos/api/state", None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "photos_library_disabled");
        let (st, body) = send_json(
            &device_app(root.clone()),
            "GET",
            "/app/devices/photos-library/wanted",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "photos_library_disabled");
    }

    /// The reduced copy the ingest tests send, the same bytes as `TINY_JPEG`.
    const LIBRARY_PHOTO: &[u8] =
        include_bytes!("../../solstone-core-ingest/tests/fixtures/library_photo.jpg");

    #[derive(Debug, PartialEq)]
    enum Content {
        Json(serde_json::Value),
        Lines(Vec<serde_json::Value>),
        Bytes(Vec<u8>),
    }

    /// The fields that name when or from which connection a receipt came in.
    const MASKED: [&str; 5] = ["receipt_id", "received_at", "cid", "device", "ingest_cid"];

    fn masked(mut value: serde_json::Value) -> serde_json::Value {
        match &mut value {
            serde_json::Value::Object(fields) => {
                for (key, field) in fields.iter_mut() {
                    *field = if MASKED.contains(&key.as_str()) {
                        json!("masked")
                    } else {
                        masked(field.take())
                    };
                }
            }
            serde_json::Value::Array(items) => {
                for item in items.iter_mut() {
                    *item = masked(item.take());
                }
            }
            _ => {}
        }
        value
    }

    fn content(bytes: Vec<u8>) -> Content {
        if let Ok(value) = serde_json::from_slice(&bytes) {
            return Content::Json(masked(value));
        }
        let lines = std::str::from_utf8(&bytes).ok().and_then(|text| {
            text.lines()
                .map(|line| serde_json::from_str(line).ok().map(masked))
                .collect::<Option<Vec<_>>>()
        });
        match lines {
            Some(lines) if !lines.is_empty() => Content::Lines(lines),
            _ => Content::Bytes(bytes),
        }
    }

    /// Every file under `root/rel`, by its path below `root`.
    fn tree(root: &Path, rel: &str) -> std::collections::BTreeMap<String, Content> {
        fn walk(root: &Path, dir: &Path, out: &mut std::collections::BTreeMap<String, Content>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(root, &path, out);
                } else {
                    let name = path
                        .strip_prefix(root)
                        .unwrap()
                        .components()
                        .map(|part| part.as_os_str().to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                        .join("/");
                    out.insert(name, content(std::fs::read(&path).unwrap()));
                }
            }
        }
        let mut out = std::collections::BTreeMap::new();
        walk(root, &root.join(rel), &mut out);
        out
    }

    fn copy_tree(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap().flatten() {
            let target = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    #[tokio::test]
    async fn a_photo_through_the_upload_lands_as_the_copy_route_lands_it() {
        assert_eq!(decode_copy_jpeg_base64(TINY_JPEG).unwrap(), LIBRARY_PHOTO);
        let cid = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

        // Two journals set up as one: the selection records a fingerprint of
        // its own files, which a second set-up would not share.
        let copied = tempfile::tempdir().unwrap();
        selected_source(copied.path());
        let uploaded = tempfile::tempdir().unwrap();
        copy_tree(copied.path(), uploaded.path());

        // The same asset through the copy route.
        let (st, body) = send_json(
            &device_app(copied.path().to_path_buf()),
            "POST",
            "/app/devices/photos-library/copy",
            Some(
                json!({"asset_id": "own", "jpeg_base64": TINY_JPEG, "receipt_mode": "raw_segment"}),
            ),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");

        // And through the ordinary upload.
        let envelope = json!({
            "source": "photos",
            "day": "20200101",
            "segment": "000000_1",
            "files": [{"submitted": "library_photo.jpg"}],
            "meta": {"photo": {"v": 1, "asset_id": "own"}},
        });
        let boundary = "photos-boundary";
        let mut multipart = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"envelope\"\r\n\r\n{envelope}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"library_photo.jpg\"\r\nContent-Type: image/jpeg\r\n\r\n"
        )
        .into_bytes();
        multipart.extend_from_slice(LIBRARY_PHOTO);
        multipart.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let mut request = Request::builder()
            .method("POST")
            .uri("/app/devices/ingest")
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .header("X-Solstone-Protocol-Version", "3")
            .body(Body::from(multipart))
            .unwrap();
        request.extensions_mut().insert(AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid).unwrap(),
            leaf_spki: Vec::new(),
        });
        let response = solstone_core_ingest::api_router(uploaded.path())
            .oneshot(request)
            .await
            .unwrap();
        let st = response.status();
        let answer: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        assert_eq!(st, StatusCode::OK, "{answer}");
        assert_eq!(answer["status"], "ok");
        assert_eq!(
            (&answer["day"], &answer["segment"]),
            (&body["day"], &body["segment"])
        );

        // Compared: the segment, the source's wanted and received state, and
        // the stream registry. Not compared: `indexer/todo/`, which only the
        // ordinary upload's notifier writes at once, and the device ledger
        // `link/devices.json`, which only the ordinary upload records.
        let segment = format!(
            "chronicle/{}/photos/{}",
            body["day"].as_str().unwrap(),
            body["segment"].as_str().unwrap()
        );
        for rel in [
            segment.as_str(),
            "config/photos-library/wanted",
            "config/photos/received",
            "streams",
        ] {
            assert_eq!(
                tree(uploaded.path(), rel),
                tree(copied.path(), rel),
                "{rel}"
            );
        }
        assert!(!tree(uploaded.path(), &segment).is_empty());
        assert!(!tree(uploaded.path(), "config/photos-library/wanted").is_empty());
    }

    #[tokio::test]
    async fn refused_photos_through_the_upload_write_no_segment() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        selected_source(&root);
        let cid = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let send = |asset: &str, bytes: &'static [u8], v: u64| {
            let envelope = json!({
                "source": "photos",
                "day": "20200101",
                "segment": "000000_1",
                "files": [{"submitted": "library_photo.jpg"}],
                "meta": {"photo": {"v": v, "asset_id": asset}},
            });
            let boundary = "photos-boundary";
            let mut multipart = format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"envelope\"\r\n\r\n{envelope}\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"library_photo.jpg\"\r\n\r\n"
            )
            .into_bytes();
            multipart.extend_from_slice(bytes);
            multipart.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
            let mut request = Request::builder()
                .method("POST")
                .uri("/app/devices/ingest")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .header("X-Solstone-Protocol-Version", "3")
                .body(Body::from(multipart))
                .unwrap();
            request.extensions_mut().insert(AccessBasis::LinkedDevice {
                carrier: Carrier::Direct,
                cid: LinkedDeviceCid::try_from(cid).unwrap(),
                leaf_spki: Vec::new(),
            });
            solstone_core_ingest::api_router(&root).oneshot(request)
        };
        // Malformed, an unreadable copy, not wanted.
        for (asset, bytes, v, status) in [
            ("own", LIBRARY_PHOTO, 2, StatusCode::BAD_REQUEST),
            ("own", &b"not a jpeg"[..], 1, StatusCode::BAD_REQUEST),
            ("unknown", LIBRARY_PHOTO, 1, StatusCode::CONFLICT),
        ] {
            assert_eq!(
                send(asset, bytes, v).await.unwrap().status(),
                status,
                "{asset}"
            );
        }
        // Selection pending: the source is turned off in config.
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"photos_library":{"enabled":false}}"#,
        )
        .unwrap();
        assert_eq!(
            send("own", LIBRARY_PHOTO, 1).await.unwrap().status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert!(!root.join("chronicle").exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_scan_that_cannot_start_empty_asks_for_a_restart_and_then_recovers() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid = "sha256:2727272727272727272727272727272727272727272727272727272727272727";
        let app = test_app(
            root.to_owned(),
            AccessBasis::LinkedDevice {
                carrier: Carrier::Direct,
                cid: LinkedDeviceCid::try_from(cid).unwrap(),
                leaf_spki: Vec::new(),
            },
        );
        let post = async |step: &str, body: serde_json::Value| {
            let uri = format!("/app/devices/photos-library/scan/{step}");
            send_json(&app, "POST", &uri, Some(body)).await
        };
        let start = async |attempt: &str| {
            post(
                "start",
                json!({
                    "scan_id": attempt,
                    "device_name": "Phone",
                    "device_kind": "iphone",
                    "access_state": "authorized",
                    "total_items": 2,
                    "smart_albums": [
                        {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 2},
                        {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0}
                    ]
                }),
            )
            .await
        };
        let batch = async |attempt: &str, index: u32, id: &str| {
            post(
                "batch",
                json!({
                    "scan_id": attempt,
                    "batch_index": index,
                    "rows": [{
                        "id": id,
                        "captured_at": "2026-12-01T12:00:00Z",
                        "media_type": "photo",
                        "albums": [{"id": "sa-cbm", "kind": "smart", "subtype": 1000000220}]
                    }]
                }),
            )
            .await
        };
        assert_eq!(start("abandoned").await.0, StatusCode::OK);
        assert_eq!(batch("abandoned", 0, "old").await.0, StatusCode::OK);
        assert_eq!(batch("abandoned", 1, "old-tail").await.0, StatusCode::OK);

        let staging =
            solstone_core_photos_library::device_scan_dir(root, cid).with_extension("staging");
        let set_mode = |mode| {
            std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        set_mode(0o500);
        let refused = start("next").await;
        set_mode(0o700);
        assert_eq!(refused.0, StatusCode::CONFLICT);
        assert_eq!(refused.1["reason_code"], "photos_scan_restart");
        let body = refused.1.to_string();
        for private in [
            root.to_str().unwrap(),
            "photos-library",
            staging.file_name().unwrap().to_str().unwrap(),
            "ermission",
        ] {
            assert!(!body.contains(private), "{private}: {body}");
        }

        assert_eq!(start("next").await.0, StatusCode::OK);
        assert_eq!(batch("next", 0, "new").await.0, StatusCode::OK);
        let (status, body) = post("finish", json!({"scan_id": "next"})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["summary"]["total_assets"], 1);
    }

    #[tokio::test]
    async fn scan_start_contract_http_codes_and_mixed_device_isolation() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let cid26 = "sha256:2626262626262626262626262626262626262626262626262626262626262626";
        let cid27 = "sha256:2727272727272727272727272727272727272727272727272727272727272727";
        let device_app = |cid: &str| {
            test_app(
                root.clone(),
                AccessBasis::LinkedDevice {
                    carrier: Carrier::Direct,
                    cid: LinkedDeviceCid::try_from(cid).unwrap(),
                    leaf_spki: Vec::new(),
                },
            )
        };
        let local_app = test_app(root.clone(), AccessBasis::Localhost);

        // Sole device with bad smart-album catalog at scan/start returns HTTP 422.
        let (bad_status, bad_json) = send_json(
            &device_app(cid26),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone 26",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": [
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 1}
                ]
            })),
        )
        .await;
        assert_eq!(bad_status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(bad_json["reason_code"], "smart_album_contract_failed");

        // Mixed journal: a valid iOS 27 scan recovers and enters "on"; a subsequent iOS 26
        // scan/start returns HTTP 422 while leaving the iOS 27 device healthy and active.
        let (ok_start, _) = send_json(
            &device_app(cid27),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone 27",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": [
                    {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 1},
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0}
                ]
            })),
        )
        .await;
        assert_eq!(ok_start, StatusCode::OK);
        let (ok_batch, _) = send_json(
            &device_app(cid27),
            "POST",
            "/app/devices/photos-library/scan/batch",
            Some(json!({
                "batch_index": 0,
                "scanned_so_far": 1,
                "rows": [{
                    "id": "own-27",
                    "captured_at": "2026-12-01T12:00:00Z",
                    "media_type": "photo",
                    "albums": [
                        {"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}
                    ]
                }]
            })),
        )
        .await;
        assert_eq!(ok_batch, StatusCode::OK);
        let (ok_finish, _) = send_json(
            &device_app(cid27),
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({
                "total_items": 1,
                "earliest_item_at": "2026-12-01T12:00:00Z",
                "access_state": "authorized",
                "icloud_waiting_count": 0
            })),
        )
        .await;
        assert_eq!(ok_finish, StatusCode::OK);
        solstone_core_photos_library::choose_range(&root, &RangeSpec::Preset("all".into()))
            .unwrap();

        let (mixed_bad, mixed_json) = send_json(
            &device_app(cid26),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone 26",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 7,
                "smart_albums": [
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 2}
                ]
            })),
        )
        .await;
        assert_eq!(mixed_bad, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(mixed_json["reason_code"], "smart_album_contract_failed");

        let (state_status, state_json) =
            send_json(&local_app, "GET", "/app/sources/photos/api/state", None).await;
        assert_eq!(state_status, StatusCode::OK);
        assert_eq!(state_json["state"], "on");
        assert!(state_json.get("attention_reason").is_none());
        assert_eq!(state_json["devices"].as_array().unwrap().len(), 1);
        assert_eq!(state_json["devices"][0]["cid"], cid27);

        // Valid pre-OS-27 catalog ([209, 1000000218]) mixed with active iOS 27 returns HTTP 422
        // `photos_higher_fidelity_peer_active` without disturbing iOS 27.
        let (defer_status, defer_json) = send_json(
            &device_app(cid26),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone 26",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 2,
                "client_os_major": 26,
                "client_platform": "ios",
                "smart_albums": [
                    {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 2},
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 1}
                ]
            })),
        )
        .await;
        assert_eq!(defer_status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            defer_json["reason_code"],
            "photos_higher_fidelity_peer_active"
        );

        let (defer_changes, defer_changes_json) = send_json(
            &device_app(cid26),
            "POST",
            "/app/devices/photos-library/scan/changes",
            Some(json!({
                "added_or_updated": [],
                "removed_ids": [],
                "client_os_major": 26,
                "client_platform": "ios",
                "smart_albums": [
                    {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 2},
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 1}
                ]
            })),
        )
        .await;
        assert_eq!(defer_changes, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            defer_changes_json["reason_code"],
            "photos_higher_fidelity_peer_active"
        );

        // Non-contract scan/start error (activate: false after turn_off) stays HTTP 400.
        solstone_core_photos_library::turn_off(&root).unwrap();
        let (turned_off_status, _) = send_json(
            &device_app(cid27),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "activate": false,
                "device_name": "Phone 27",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": [
                    {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 1},
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0}
                ]
            })),
        )
        .await;
        assert_eq!(turned_off_status, StatusCode::BAD_REQUEST);

        // Sole iOS 26 device succeeds with RecentsMinusSaved, and mode upgrade via scan/changes returns HTTP 409.
        let dir26 = tempfile::tempdir().unwrap();
        let root26 = dir26.path().to_path_buf();
        let app26 = |cid: &str| {
            test_app(
                root26.clone(),
                AccessBasis::LinkedDevice {
                    carrier: Carrier::Direct,
                    cid: LinkedDeviceCid::try_from(cid).unwrap(),
                    leaf_spki: Vec::new(),
                },
            )
        };
        let (s26, _) = send_json(
            &app26(cid26),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone 26",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 2,
                "client_os_major": 26,
                "client_platform": "ios",
                "smart_albums": [
                    {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 2},
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 1}
                ]
            })),
        )
        .await;
        assert_eq!(s26, StatusCode::OK);
        let (b26, _) = send_json(
            &app26(cid26),
            "POST",
            "/app/devices/photos-library/scan/batch",
            Some(json!({
                "batch_index": 0,
                "items_checked": 2,
                "rows": [
                    {
                        "id": "cam-26",
                        "captured_at": "2026-12-01T12:00:00Z",
                        "media_type": "photo",
                        "sourceType": "user_library",
                        "albums": [{"id": "sa-recents", "kind": "smart", "subtype": 209, "title": "Recents"}]
                    },
                    {
                        "id": "saved-26",
                        "captured_at": "2026-12-02T12:00:00Z",
                        "media_type": "photo",
                        "sourceType": "user_library",
                        "albums": [
                            {"id": "sa-recents", "kind": "smart", "subtype": 209, "title": "Recents"},
                            {"id": "sa-saved", "kind": "smart", "subtype": 1000000218, "title": "Recently Saved"}
                        ]
                    }
                ]
            })),
        )
        .await;
        assert_eq!(b26, StatusCode::OK);
        let (f26, f26_json) = send_json(
            &app26(cid26),
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({
                "items_checked": 2,
                "earliest_item_at": "2026-12-01T12:00:00Z",
                "access_state": "authorized",
                "icloud_waiting_count": 0
            })),
        )
        .await;
        assert_eq!(f26, StatusCode::OK);
        assert_eq!(f26_json["summary"]["kept"], 1);
        assert_eq!(f26_json["summary"]["left_out"], 1);

        // Mode upgrade on scan/changes (iOS 26 -> iOS 27) returns HTTP 409 photos_scan_restart.
        let (up_status, up_json) = send_json(
            &app26(cid26),
            "POST",
            "/app/devices/photos-library/scan/changes",
            Some(json!({
                "added_or_updated": [{
                    "id": "new-27",
                    "captured_at": "2026-12-07T12:00:00Z",
                    "media_type": "photo",
                    "albums": [
                        {"id": "sa-recents", "kind": "smart", "subtype": 209, "title": "Recents"},
                        {"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}
                    ]
                }],
                "removed_ids": [],
                "client_os_major": 27,
                "client_platform": "ios",
                "smart_albums": [
                    {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 3},
                    {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 1},
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 1}
                ]
            })),
        )
        .await;
        assert_eq!(up_status, StatusCode::CONFLICT);
        assert_eq!(up_json["reason_code"], "photos_scan_restart");

        // Explicit OS 27 client omitting 1000000220 still fails loudly with HTTP 422 contract error.
        let dir27 = tempfile::tempdir().unwrap();
        let app27 = test_app(
            dir27.path().to_path_buf(),
            AccessBasis::LinkedDevice {
                carrier: Carrier::Direct,
                cid: LinkedDeviceCid::try_from(cid27).unwrap(),
                leaf_spki: Vec::new(),
            },
        );
        let (drift_status, drift_json) = send_json(
            &app27,
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone 27",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "client_os_major": 27,
                "client_platform": "ios",
                "smart_albums": [
                    {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 1},
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0}
                ]
            })),
        )
        .await;
        assert_eq!(drift_status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(drift_json["reason_code"], "smart_album_contract_failed");
    }

    #[tokio::test]
    async fn ac1_multi_library_routes_isolation_and_query_validation() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid_apple = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let cid_android = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

        let app_for = |cid: &str| {
            test_app(
                root.to_path_buf(),
                AccessBasis::LinkedDevice {
                    carrier: Carrier::Direct,
                    cid: LinkedDeviceCid::try_from(cid).unwrap(),
                    leaf_spki: Vec::new(),
                },
            )
        };
        let default_col = PhotoCollectionRef::default_apple_library();
        let android_col = PhotoCollectionRef::Library {
            collection_id: "android-cloud-b".to_owned(),
            provider: "android_media".to_owned(),
        };
        let folder_col = PhotoCollectionRef::Folder {
            device_cid: cid_apple.to_owned(),
            folder_id: "photos-1".to_owned(),
        };

        // 1. Folder collection rejected on /app/devices/photos-library/* -> 400.
        let (st_f, _) = send_json(
            &app_for(cid_apple),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "collection": folder_col,
                "device_name": "Phone",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": []
            })),
        )
        .await;
        assert_eq!(st_f, StatusCode::BAD_REQUEST);

        // 2. Default Apple library via explicit collection == omitted collection (same config/photos-library/).
        let smart_catalog = json!([
            {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 1},
            {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 1},
            {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0}
        ]);
        let (st_s, b_s) = send_json(
            &app_for(cid_apple),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "collection": default_col,
                "device_name": "iPhone",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "client_os_major": 27,
                "client_platform": "ios",
                "smart_albums": smart_catalog,
            })),
        )
        .await;
        assert_eq!(st_s, StatusCode::OK, "{b_s}");
        assert!(root.join("config/photos-library/state.json").is_file());
        assert!(!root.join("config/photos-collections").exists());

        let (st_b, b_b) = send_json(
            &app_for(cid_apple),
            "POST",
            "/app/devices/photos-library/scan/batch",
            Some(json!({
                "batch_index": 0,
                "items_checked": 1,
                "rows": [{
                    "id": "apple-1",
                    "captured_at": "2026-12-01T12:00:00Z",
                    "media_type": "photo",
                    "albums": [
                        {"id": "sa-recents", "kind": "smart", "subtype": 209},
                        {"id": "sa-cbm", "kind": "smart", "subtype": 1000000220}
                    ]
                }]
            })),
        )
        .await;
        assert_eq!(st_b, StatusCode::OK, "{b_b}");
        let (st_fin, b_fin) = send_json(
            &app_for(cid_apple),
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({
                "collection": default_col,
                "items_checked": 1,
                "access_state": "authorized"
            })),
        )
        .await;
        assert_eq!(st_fin, StatusCode::OK, "{b_fin}");
        solstone_core_photos_library::choose_range(root, &RangeSpec::Preset("all".into())).unwrap();

        // 3. Half-specified ?collection_id=... without provider (and vice versa) -> 400 without touching wanted/state.json.
        let wanted_path = root.join("config/photos-library/wanted/state.json");
        let before_exists = wanted_path.exists();
        let before_bytes = std::fs::read(&wanted_path).ok();
        for bad_uri in [
            "/app/devices/photos-library/wanted?collection_id=android-cloud-b",
            "/app/devices/photos-library/wanted?provider=android_media",
        ] {
            let (st_half, b_half) = send_json(&app_for(cid_apple), "GET", bad_uri, None).await;
            assert_eq!(st_half, StatusCode::BAD_REQUEST, "{bad_uri}: {b_half}");
            assert_eq!(b_half["reason_code"], "invalid_request");
        }
        assert_eq!(wanted_path.exists(), before_exists);
        assert_eq!(std::fs::read(&wanted_path).ok(), before_bytes);

        // 4. Explicit default_apple_library query params read the same legacy config/photos-library/ wanted list.
        let (st_def_w, b_def_w) = send_json(
            &app_for(cid_apple),
            "GET",
            "/app/devices/photos-library/wanted?collection_id=photos_library&provider=apple_photokit",
            None,
        )
        .await;
        assert_eq!(st_def_w, StatusCode::OK, "{b_def_w}");
        assert_eq!(b_def_w["wanted"].as_array().unwrap().len(), 1);
        assert_eq!(b_def_w["wanted"][0]["asset_id"], "apple-1");

        // 5. Non-primary Library collection (android-cloud-b) stores cleanly under config/photos-collections/lib-...
        let (st_as, b_as) = send_json(
            &app_for(cid_android),
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "collection": android_col,
                "device_name": "Pixel",
                "device_kind": "android",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": smart_catalog,
            })),
        )
        .await;
        assert_eq!(st_as, StatusCode::OK, "{b_as}");
        assert!(
            solstone_core_photos_library::collection_root(root, &android_col)
                .join("state.json")
                .is_file()
        );
        let (st_ab, b_ab) = send_json(
            &app_for(cid_android),
            "POST",
            "/app/devices/photos-library/scan/batch",
            Some(json!({
                "collection": android_col,
                "batch_index": 0,
                "items_checked": 1,
                "rows": [{
                    "id": "android-1",
                    "captured_at": "2026-12-02T12:00:00Z",
                    "media_type": "photo",
                    "albums": [
                        {"id": "sa-recents", "kind": "smart", "subtype": 209},
                        {"id": "sa-cbm", "kind": "smart", "subtype": 1000000220}
                    ]
                }]
            })),
        )
        .await;
        assert_eq!(st_ab, StatusCode::OK, "{b_ab}");
        let (st_af, b_af) = send_json(
            &app_for(cid_android),
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({
                "collection": android_col,
                "items_checked": 1,
                "access_state": "authorized"
            })),
        )
        .await;
        assert_eq!(st_af, StatusCode::OK, "{b_af}");
        solstone_core_photos_library::library_collection_choose_range(
            root,
            &android_col,
            &RangeSpec::Preset("all".into()),
        )
        .unwrap();
        let (st_aw, b_aw) = send_json(
            &app_for(cid_android),
            "GET",
            "/app/devices/photos-library/wanted?collection_id=android-cloud-b&provider=android_media",
            None,
        )
        .await;
        assert_eq!(st_aw, StatusCode::OK, "{b_aw}");
        assert_eq!(b_aw["wanted"].as_array().unwrap().len(), 1);
        assert_eq!(b_aw["wanted"][0]["asset_id"], "android-1");
    }

    #[tokio::test]
    async fn ac2_folder_only_journal_keeps_photos_row_ready_to_set_up_with_negative_twins() {
        use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW};
        use solstone_core_format::photo_collection::{
            DigestEvidence, DigestTrust, IdentityResolutionState, PhotoSegmentCoordinate,
            RenditionIdentity, RenditionKind, TypedDigest,
        };
        use solstone_core_photos_library::{
            PhotosCatalogState, default_photo_receipt_store, photos_catalog_status,
        };
        use solstone_core_segment::photo_receipt::{
            PHOTO_RECEIPT_SCHEMA_V2, PhotoReceiptRecord, PhotoReceiptRequest, PhotoSourceRef,
            ReceiptAliasKey, collection_ref_hash,
        };

        let folder_col = PhotoCollectionRef::Folder {
            device_cid: "sha256:1111111111111111111111111111111111111111111111111111111111111111"
                .to_owned(),
            folder_id: "photos-1".to_owned(),
        };
        let apple_col = PhotoCollectionRef::default_apple_library();

        let assert_row = |root: &Path, expect_ready: bool| {
            let root = root.to_path_buf();
            async move {
                let app = test_app(root.clone(), AccessBasis::Localhost);
                let (st, body) =
                    send_json(&app, "GET", "/app/sources/photos/api/state", None).await;
                assert_eq!(st, StatusCode::OK, "{body}");
                let cat = photos_catalog_status(&root);
                if expect_ready {
                    assert_eq!(body["state"], "ready_to_set_up", "{body}");
                    assert_eq!(body["substate"], "never_set_up", "{body}");
                    assert_eq!(body["progress"]["in_journal"], 0, "{body}");
                    assert_eq!(cat.state, PhotosCatalogState::Available);
                } else {
                    assert_eq!(body["state"], "off", "{body}");
                    assert_eq!(cat.state, PhotosCatalogState::Disconnected);
                }
            }
        };

        // Positive case: folder-only journal (no config/photos-library/) with BOTH staged AND settled
        // folder photos + v2 folder-only receipt + C-style idx/ dir stays ready_to_set_up / Available.
        let pos = tempfile::tempdir().unwrap();
        let proot = pos.path();
        // Staged folder photo segment
        let staged = proot.join("chronicle/20261201/photos/120000_0");
        std::fs::create_dir_all(&staged).unwrap();
        std::fs::write(staged.join(LIBRARY_PHOTO_RAW), b"jpg").unwrap();
        std::fs::write(
            staged.join(LIBRARY_PHOTO_INPUT),
            json!({
                "asset_id": "f-staged",
                "collection_source": { "collection": folder_col }
            })
            .to_string(),
        )
        .unwrap();
        // Settled folder photo segment (library_photo_input.json absent!)
        let settled = proot.join("chronicle/20261202/photos/130000_0");
        std::fs::create_dir_all(&settled).unwrap();
        std::fs::write(settled.join("original.jpg"), b"jpg").unwrap();
        std::fs::write(settled.join("photo_observation.json"), b"{}").unwrap();
        let store = default_photo_receipt_store(proot);
        let folder_alias = ReceiptAliasKey::FolderItem {
            device_cid: "sha256:1111111111111111111111111111111111111111111111111111111111111111"
                .to_owned(),
            folder_id: "photos-1".to_owned(),
            item_id: "f-settled".to_owned(),
        };
        store
            .record_photo_receipt(
                &PhotoReceiptRequest {
                    source_ref: PhotoSourceRef {
                        alias: folder_alias.clone(),
                        collection: Some(folder_col.clone()),
                        coordinate: PhotoSegmentCoordinate {
                            day: "20261202".to_owned(),
                            stream: "photos".to_owned(),
                            segment: "130000_0".to_owned(),
                        },
                        facet: None,
                        folder_event: None,
                    },
                    additional_aliases: Vec::new(),
                    received_at: "2026-12-02T13:00:00Z".to_owned(),
                    receipt_id: Some("rcpt-folder-1".to_owned()),
                    rendition: RenditionIdentity {
                        rendition_kind: RenditionKind::Preview,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                    digests: DigestEvidence {
                        original: None,
                        rendition: None,
                        preview: Some(TypedDigest {
                            sha256: "b".repeat(64),
                            bytes: Some(3),
                            trust: DigestTrust::JournalVerifiedPreview,
                        }),
                        resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                    },
                },
                &|_| true,
            )
            .unwrap();
        // C-style secondary index dir inside config/photos/received/idx/ must not trip Apple detection.
        let idx_dir = proot.join("config/photos/received/idx/orig/aa");
        std::fs::create_dir_all(&idx_dir).unwrap();
        std::fs::write(
            idx_dir.join("index.json"),
            b"{\"receipt\":\"rcpt-folder-1\"}",
        )
        .unwrap();
        assert_row(proot, true).await;

        // Negative twin 1: legacy v1 receipt (no "schema" field) -> off / Disconnected.
        let neg_v1 = tempfile::tempdir().unwrap();
        let v1_dir = neg_v1.path().join("config/photos/received/ab");
        std::fs::create_dir_all(&v1_dir).unwrap();
        std::fs::write(
            v1_dir.join("abcdef.json"),
            r#"{"day":"20261101","stream":"photos","segment":"120000_0","received_at":"2026-11-01T12:00:00Z"}"#,
        )
        .unwrap();
        assert_row(neg_v1.path(), false).await;

        // Negative twin 2: v2 default_apple_library() receipt -> off / Disconnected.
        let neg_apple = tempfile::tempdir().unwrap();
        let apple_store = default_photo_receipt_store(neg_apple.path());
        apple_store
            .record_photo_receipt(
                &PhotoReceiptRequest {
                    source_ref: PhotoSourceRef {
                        alias: ReceiptAliasKey::LegacyLibraryAsset {
                            local_id: "apple-own".to_owned(),
                        },
                        collection: Some(apple_col.clone()),
                        coordinate: PhotoSegmentCoordinate {
                            day: "20261102".to_owned(),
                            stream: "photos".to_owned(),
                            segment: "120000_0".to_owned(),
                        },
                        facet: None,
                        folder_event: None,
                    },
                    additional_aliases: Vec::new(),
                    received_at: "2026-11-02T12:00:00Z".to_owned(),
                    receipt_id: Some("rcpt-apple-1".to_owned()),
                    rendition: RenditionIdentity {
                        rendition_kind: RenditionKind::Preview,
                        revision: None,
                        edit_id: None,
                        parent_original_sha256: None,
                        transform_reason: None,
                    },
                    digests: DigestEvidence {
                        original: None,
                        rendition: None,
                        preview: Some(TypedDigest {
                            sha256: "c".repeat(64),
                            bytes: Some(3),
                            trust: DigestTrust::JournalVerifiedPreview,
                        }),
                        resolution_state: IdentityResolutionState::UnresolvedPreviewOnly,
                    },
                },
                &|_| true,
            )
            .unwrap();
        assert_row(neg_apple.path(), false).await;

        // Negative twin 3: folder-first receipt later joined with an Apple OpaqueSourceRef -> off / Disconnected.
        let neg_joined = tempfile::tempdir().unwrap();
        let joined_dir = neg_joined.path().join("config/photos/received/cd");
        std::fs::create_dir_all(&joined_dir).unwrap();
        let joined_rec = PhotoReceiptRecord {
            schema: PHOTO_RECEIPT_SCHEMA_V2,
            day: "20261202".to_owned(),
            stream: "photos".to_owned(),
            segment: "130000_0".to_owned(),
            received_at: "2026-12-02T13:00:00Z".to_owned(),
            receipt_id: Some("rcpt-joined".to_owned()),
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: false,
            collection_hash: Some(collection_ref_hash(&folder_col)),
            rendition: None,
            digests: None,
            source_refs: vec![
                PhotoSourceRef {
                    alias: folder_alias,
                    collection: Some(folder_col),
                    coordinate: PhotoSegmentCoordinate {
                        day: "20261202".to_owned(),
                        stream: "photos".to_owned(),
                        segment: "130000_0".to_owned(),
                    },
                    facet: None,
                    folder_event: None,
                }
                .to_opaque(),
                PhotoSourceRef {
                    alias: ReceiptAliasKey::LegacyLibraryAsset {
                        local_id: "apple-joined".to_owned(),
                    },
                    collection: Some(apple_col),
                    coordinate: PhotoSegmentCoordinate {
                        day: "20261202".to_owned(),
                        stream: "photos".to_owned(),
                        segment: "130000_0".to_owned(),
                    },
                    facet: None,
                    folder_event: None,
                }
                .to_opaque(),
            ],
        };
        std::fs::write(
            joined_dir.join("cdef01.json"),
            serde_json::to_vec(&joined_rec).unwrap(),
        )
        .unwrap();
        assert_row(neg_joined.path(), false).await;
    }

    #[tokio::test]
    async fn scan_finish_and_changes_after_turn_off_return_400_not_smart_album_422() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        let cid = "sha256:4444444444444444444444444444444444444444444444444444444444444444";
        let device_app = test_app(
            root.clone(),
            AccessBasis::LinkedDevice {
                carrier: Carrier::Direct,
                cid: LinkedDeviceCid::try_from(cid).unwrap(),
                leaf_spki: Vec::new(),
            },
        );

        let valid_albums = json!([
            {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 1},
            {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0}
        ]);

        // Start a scan, upload a batch, then turn off Photos via linked-device turn-off API.
        let (start_status, _) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": valid_albums
            })),
        )
        .await;
        assert_eq!(start_status, StatusCode::OK);

        let (batch_status, _) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/batch",
            Some(json!({
                "batch_index": 0,
                "items_checked": 1,
                "rows": [{
                    "id": "asset-1",
                    "captured_at": "2026-12-01T12:00:00Z",
                    "media_type": "photo",
                    "albums": [
                        {"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}
                    ]
                }]
            })),
        )
        .await;
        assert_eq!(batch_status, StatusCode::OK);

        let (off_status, off_json) = send_json(
            &device_app,
            "POST",
            "/app/sources/photos/api/turn-off",
            Some(json!({})),
        )
        .await;
        assert_eq!(off_status, StatusCode::OK);
        assert_eq!(off_json["state"], "off");

        // Late scan/finish after turn-off must return HTTP 400 invalid_request, not 422 album-check.
        let (finish_status, finish_json) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({
                "items_checked": 1,
                "earliest_item_at": "2026-12-01T12:00:00Z",
                "access_state": "authorized",
                "icloud_waiting_count": 0
            })),
        )
        .await;
        assert_eq!(finish_status, StatusCode::BAD_REQUEST);
        assert_eq!(finish_json["reason_code"], "invalid_request");

        // Late scan/changes after turn-off must also return HTTP 400 invalid_request.
        let (changes_status, changes_json) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/changes",
            Some(json!({
                "added_or_updated": [{
                    "id": "asset-2",
                    "captured_at": "2026-12-02T12:00:00Z",
                    "media_type": "photo",
                    "albums": [
                        {"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}
                    ]
                }],
                "removed_ids": [],
                "smart_albums": valid_albums,
                "access_state": "authorized",
                "icloud_waiting_count": 0
            })),
        )
        .await;
        assert_eq!(changes_status, StatusCode::BAD_REQUEST);
        assert_eq!(changes_json["reason_code"], "invalid_request");

        // Re-enable cleanly, complete a scan, and confirm genuine smart-album contract failure
        // on scan/changes still returns HTTP 422 smart_album_contract_failed.
        let (start2, _) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/start",
            Some(json!({
                "device_name": "Phone",
                "device_kind": "iphone",
                "access_state": "authorized",
                "total_items": 1,
                "smart_albums": valid_albums
            })),
        )
        .await;
        assert_eq!(start2, StatusCode::OK);
        let (batch2, _) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/batch",
            Some(json!({
                "batch_index": 0,
                "items_checked": 1,
                "rows": [{
                    "id": "asset-1",
                    "captured_at": "2026-12-01T12:00:00Z",
                    "media_type": "photo",
                    "albums": [
                        {"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}
                    ]
                }]
            })),
        )
        .await;
        assert_eq!(batch2, StatusCode::OK);
        let (finish2, _) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/finish",
            Some(json!({
                "items_checked": 1,
                "earliest_item_at": "2026-12-01T12:00:00Z",
                "access_state": "authorized",
                "icloud_waiting_count": 0
            })),
        )
        .await;
        assert_eq!(finish2, StatusCode::OK);

        let (bad_changes_status, bad_changes_json) = send_json(
            &device_app,
            "POST",
            "/app/devices/photos-library/scan/changes",
            Some(json!({
                "added_or_updated": [{
                    "id": "asset-3",
                    "captured_at": "2026-12-03T12:00:00Z",
                    "media_type": "photo",
                    "albums": []
                }],
                "removed_ids": [],
                "smart_albums": [
                    {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 1}
                ],
                "access_state": "authorized",
                "icloud_waiting_count": 0
            })),
        )
        .await;
        assert_eq!(bad_changes_status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            bad_changes_json["reason_code"],
            "smart_album_contract_failed"
        );
    }

    #[cfg(feature = "host")]
    #[test]
    fn overlay_canonical_device_labels_uses_disambiguated_names_and_keeps_scan_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid_a = "sha256:aaaa111111111111111111111111111111111111111111111111111111111111";
        let cid_b = "sha256:bbbb222222222222222222222222222222222222222222222222222222222222";
        let cid_gone = "sha256:cccc333333333333333333333333333333333333333333333333333333333333";

        let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root);
        for (cid, label) in [(cid_a, "iPhone"), (cid_b, "iPhone")] {
            ledger
                .add(solstone_core_sol_link::ledger::ClientEntry::new(
                    cid,
                    label,
                    "2026-08-13T00:00:00Z",
                    "inst",
                    solstone_core_sol_link::ledger::ClientRole::Roleless,
                ))
                .unwrap();
        }
        let meta = solstone_core_sol_link::client_description::JournalIdentityMeta {
            name: None,
            version: "2.0.116".to_owned(),
        };
        solstone_core_sol_link::client_description_store::patch_owner_label(
            root,
            cid_a,
            Some("My iPhone".to_owned()),
            time::OffsetDateTime::UNIX_EPOCH,
            meta.clone(),
        )
        .unwrap();
        solstone_core_sol_link::client_description_store::patch_owner_label(
            root,
            cid_b,
            Some("my iphone".to_owned()),
            time::OffsetDateTime::UNIX_EPOCH,
            meta,
        )
        .unwrap();

        let overlaid = overlay_canonical_device_labels(
            root,
            json!({
                "devices": [
                    { "cid": cid_a, "name": "Old Scan Name" },
                    { "cid": cid_b, "name": "Old Scan Name" },
                    { "cid": cid_gone, "name": "Retired Phone" }
                ]
            }),
        );
        let devices = overlaid["devices"].as_array().unwrap();
        assert_eq!(devices[0]["disambiguated_label"], "My iPhone (aaaa11)");
        assert_eq!(devices[0]["cid_short"], "aaaa111111111111");
        assert_eq!(devices[1]["disambiguated_label"], "my iphone (bbbb22)");
        assert_eq!(devices[2]["name"], "Retired Phone");
        assert!(devices[2].get("disambiguated_label").is_none());
    }
}
