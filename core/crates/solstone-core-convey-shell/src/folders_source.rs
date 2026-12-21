// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Dashboard summary route (`GET /app/sources/api/folders`) for watched folders.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use axum::extract::{Extension, Path as AxumPath, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_format::folder::is_valid_folder_id;
use solstone_core_format::photo_collection::{
    PhotoCollectionRef, PhotoCollectionState, PhotoCollectionStatus,
};
use solstone_core_ingest::folder::{FolderState, list_synced_folders};
use solstone_core_photos_library::{
    COLLECTION_CONFLICTING_RANGE, COLLECTION_NO_CHOSEN_RANGE, COLLECTION_NO_INTERPRETATION,
    COLLECTION_NOT_SET_UP, COLLECTION_SCAN_INCOMPLETE, COLLECTION_TURNED_OFF,
    COLLECTION_UNSUPPORTED_INITIAL_RANGE, FolderConfigureRequest, FolderPhotoDashboardDetails,
    default_photo_receipt_store, folder_collection_dashboard_snapshot, folder_configure,
    folder_photos_enabled, list_folder_collection_snapshots, list_folder_collection_statuses,
    list_folder_review_candidates, read_only_photo_receipt_store,
};
use solstone_core_segment::is_activity_only_folder_dir;

use crate::JournalRoot;

pub(crate) fn router() -> Router {
    Router::new()
        .route("/app/sources/api/folders", get(api_folders))
        .route(
            "/app/sources/api/folders/photos/collections",
            get(api_folder_photo_collections),
        )
        .route(
            "/app/sources/api/folders/{folder_id}/photos/status",
            get(api_folder_photo_status),
        )
        .route(
            "/app/sources/api/folders/{folder_id}/photos/review",
            get(api_folder_photo_review),
        )
        .route(
            "/app/sources/api/folders/{folder_id}/photos/configure",
            post(api_folder_photo_configure),
        )
}

#[derive(Debug, Serialize)]
struct FoldersResponse {
    folders: Vec<FolderSummaryRow>,
}

#[derive(Debug, Serialize)]
struct FolderSummaryRow {
    id: String,
    name: String,
    device_id: String,
    device_label: String,
    state: &'static str,
    facet: Option<FacetBadge>,
    kinds: Vec<String>,
    items_count: u64,
    segments_count: u64,
    last_added_at: Option<String>,
    backfill_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    photo_status: Option<PhotoCollectionStatus>,
}

#[derive(Debug, Serialize)]
struct FacetBadge {
    name: String,
    title: String,
    color: Option<String>,
    icon: Option<String>,
    emoji: Option<String>,
}

#[derive(Debug, Serialize)]
struct DashboardFolderPhotoStatus {
    #[serde(flatten)]
    status: PhotoCollectionStatus,
    dashboard: DashboardFolderPhotoPayload,
}

#[derive(Debug, Serialize)]
struct DashboardFolderPhotoPayload {
    #[serde(flatten)]
    details: FolderPhotoDashboardDetails,
    device_label: String,
    has_legacy_folder_activity: bool,
    is_mixed_file_folder: bool,
}

fn photo_collection_state_word(state: PhotoCollectionState) -> &'static str {
    match state {
        PhotoCollectionState::ReadyToSetUp => "ready_to_set_up",
        PhotoCollectionState::SettingUp => "setting_up",
        PhotoCollectionState::On => "on",
        PhotoCollectionState::Paused => "paused",
        PhotoCollectionState::NeedsAttention => "needs_attention",
        PhotoCollectionState::Off => "off",
        PhotoCollectionState::Unavailable => "unavailable",
    }
}

fn resolve_device_label(
    link_ctx: &DeviceLinkContext,
    device_cid: &str,
    status: &PhotoCollectionStatus,
) -> Option<String> {
    if let Some(label) = link_ctx.labels.get(device_cid) {
        let trimmed = label.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_owned());
        }
    }
    status
        .device_attention
        .iter()
        .find(|d| d.cid == device_cid)
        .or_else(|| status.device_attention.first())
        .map(|d| d.name.trim())
        .filter(|n| !n.is_empty() && *n != device_cid)
        .map(str::to_owned)
}

fn build_dashboard_folder_photo_status(
    journal: &Path,
    col: &PhotoCollectionRef,
    store: &dyn solstone_core_segment::photo_receipt::PhotoReceiptStore,
) -> Result<DashboardFolderPhotoStatus, String> {
    let (status, details) = folder_collection_dashboard_snapshot(journal, col, store)?;
    let link_ctx = read_device_link_context(journal);
    let (device_cid, folder_id) = match col {
        PhotoCollectionRef::Folder {
            device_cid,
            folder_id,
        } => (device_cid.as_str(), folder_id.as_str()),
        PhotoCollectionRef::Library { .. } => ("", ""),
    };
    let device_label = resolve_device_label(&link_ctx, device_cid, &status).unwrap_or_default();
    let is_mixed_file_folder = if folder_id.is_empty() {
        false
    } else {
        list_synced_folders(journal)
            .unwrap_or_default()
            .into_iter()
            .any(|folder| {
                folder.id == folder_id
                    && (folder.devices.is_empty() || folder.devices.contains_key(device_cid))
                    && folder.kinds.iter().any(|kind| kind != "photos")
            })
    };
    let has_legacy_folder_activity = details.upgraded_from_existing_folder;
    Ok(DashboardFolderPhotoStatus {
        status,
        dashboard: DashboardFolderPhotoPayload {
            details,
            device_label,
            has_legacy_folder_activity,
            is_mixed_file_folder,
        },
    })
}

async fn api_folders(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    match basis {
        AccessBasis::Localhost | AccessBasis::LinkedDevice { .. } => {}
        AccessBasis::PairingPeer { .. } => {
            return error_envelope(
                "owner_required",
                "Forbidden",
                "Open this from your journal or a paired device to view folders.",
                StatusCode::FORBIDDEN,
            )
            .into_response();
        }
    }
    match tokio::task::spawn_blocking(move || build_folders_response(&root.0)).await {
        Ok(Ok(payload)) => Json(payload).into_response(),
        Ok(Err(detail)) => error_envelope(
            "folders_read_failed",
            "Internal Server Error",
            detail,
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
        Err(_) => error_envelope(
            "folders_read_failed",
            "Internal Server Error",
            "folders read task failed",
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
    }
}

fn build_folders_response(journal: &Path) -> Result<FoldersResponse, String> {
    let states = list_synced_folders(journal).map_err(|error| error.to_string())?;
    let photos_enabled = folder_photos_enabled(journal);
    if !photos_enabled && states.is_empty() {
        return Ok(FoldersResponse {
            folders: Vec::new(),
        });
    }
    let link_ctx = read_device_link_context(journal);
    let mut photo_snapshots_by_key: BTreeMap<
        (String, String),
        (PhotoCollectionStatus, FolderPhotoDashboardDetails),
    > = if photos_enabled {
        let store = read_only_photo_receipt_store(journal);
        list_folder_collection_snapshots(journal, store.as_ref())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(status, details)| match &status.collection {
                PhotoCollectionRef::Folder {
                    device_cid,
                    folder_id,
                } if link_ctx.is_authorized(device_cid) => {
                    Some(((device_cid.clone(), folder_id.clone()), (status, details)))
                }
                _ => None,
            })
            .collect()
    } else {
        BTreeMap::new()
    };
    if states.is_empty() && photo_snapshots_by_key.is_empty() {
        return Ok(FoldersResponse {
            folders: Vec::new(),
        });
    }
    let (segments_by_id, backfill_by_id) = if states.is_empty() {
        (BTreeMap::new(), BTreeSet::new())
    } else {
        scan_folder_segments(journal)
    };
    let mut folders = Vec::with_capacity(states.len() + photo_snapshots_by_key.len());
    for state in states {
        let (device_id, last_added_at, folder_state) = resolve_device_and_state(&state, &link_ctx);
        let device_label = link_ctx
            .labels
            .get(&device_id)
            .cloned()
            .unwrap_or_else(|| "this device".to_owned());
        let facet = state
            .facet
            .as_deref()
            .and_then(|slug| read_facet_badge(journal, slug));
        let segments_count = segments_by_id.get(&state.id).copied().unwrap_or(0);
        let backfill_active = backfill_by_id.contains(&state.id);
        let photo_status = if device_id.is_empty() {
            None
        } else {
            photo_snapshots_by_key
                .remove(&(device_id.clone(), state.id.clone()))
                .map(|(status, _)| status)
        };
        folders.push(FolderSummaryRow {
            id: state.id,
            name: state.name,
            device_id,
            device_label,
            state: folder_state,
            facet,
            kinds: state.kinds,
            items_count: state.event_count,
            segments_count,
            last_added_at,
            backfill_active,
            photo_status,
        });
    }
    for ((device_cid, folder_id), (status, details)) in photo_snapshots_by_key {
        let device_label = resolve_device_label(&link_ctx, &device_cid, &status)
            .unwrap_or_else(|| "this device".to_owned());
        let facet = details
            .facet
            .as_deref()
            .and_then(|slug| read_facet_badge(journal, slug));
        let name = if status.display_name.trim().is_empty() {
            folder_id.clone()
        } else {
            status.display_name.clone()
        };
        let state = photo_collection_state_word(status.state);
        folders.push(FolderSummaryRow {
            id: folder_id,
            name,
            device_id: device_cid,
            device_label,
            state,
            facet,
            kinds: vec!["photos".to_owned()],
            items_count: 0,
            segments_count: 0,
            last_added_at: None,
            backfill_active: false,
            photo_status: Some(status),
        });
    }
    if photos_enabled {
        folders.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
                .then_with(|| a.id.cmp(&b.id))
                .then_with(|| {
                    a.device_label
                        .to_ascii_lowercase()
                        .cmp(&b.device_label.to_ascii_lowercase())
                })
                .then_with(|| a.device_id.cmp(&b.device_id))
        });
    }
    Ok(FoldersResponse { folders })
}

fn require_owner_or_device(basis: &AccessBasis) -> Result<(), Box<Response>> {
    match basis {
        AccessBasis::Localhost | AccessBasis::LinkedDevice { .. } => Ok(()),
        AccessBasis::PairingPeer { .. } => Err(Box::new(
            error_envelope(
                "owner_required",
                "Forbidden",
                "Open this from your journal or a paired device to manage folders.",
                StatusCode::FORBIDDEN,
            )
            .into_response(),
        )),
    }
}

fn folder_photos_disabled_response() -> Response {
    error_envelope(
        "folder_photos_disabled",
        "Not Found",
        "Watched-folder photo selection is not enabled on this journal.",
        StatusCode::NOT_FOUND,
    )
    .into_response()
}

fn resolve_dashboard_folder_collection(
    journal: &Path,
    folder_id: &str,
    device_cid: Option<&str>,
) -> Result<PhotoCollectionRef, Box<Response>> {
    if !is_valid_folder_id(folder_id) {
        return Err(Box::new(
            error_envelope(
                "invalid_request",
                "Bad Request",
                "invalid folder_id",
                StatusCode::BAD_REQUEST,
            )
            .into_response(),
        ));
    }
    if let Some(cid) = device_cid.map(str::trim).filter(|s| !s.is_empty()) {
        let col = PhotoCollectionRef::Folder {
            device_cid: cid.to_owned(),
            folder_id: folder_id.to_owned(),
        };
        if let Err(err) = col.validate() {
            return Err(Box::new(
                error_envelope(
                    "invalid_request",
                    "Bad Request",
                    err.0,
                    StatusCode::BAD_REQUEST,
                )
                .into_response(),
            ));
        }
        return Ok(col);
    }
    let link_ctx = read_device_link_context(journal);
    let store = read_only_photo_receipt_store(journal);
    let mut matching_cids: BTreeSet<String> =
        list_folder_collection_statuses(journal, store.as_ref())
            .map_err(|detail| {
                let (title, status) = if detail.contains("photo receipt ledger unavailable") {
                    ("Service Unavailable", StatusCode::SERVICE_UNAVAILABLE)
                } else {
                    ("Internal Server Error", StatusCode::INTERNAL_SERVER_ERROR)
                };
                Box::new(
                    error_envelope("folders_read_failed", title, detail, status).into_response(),
                )
            })?
            .into_iter()
            .filter_map(|status| match status.collection {
                PhotoCollectionRef::Folder {
                    device_cid,
                    folder_id: fid,
                } if fid == folder_id
                    && !device_cid.trim().is_empty()
                    && link_ctx.is_authorized(&device_cid) =>
                {
                    Some(device_cid)
                }
                _ => None,
            })
            .collect();
    let synced_folders = list_synced_folders(journal).map_err(|err| {
        Box::new(
            error_envelope(
                "folders_read_failed",
                "Internal Server Error",
                err.to_string(),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        )
    })?;
    for folder in synced_folders {
        if folder.id != folder_id {
            continue;
        }
        for cid in folder.devices.into_keys() {
            if !cid.trim().is_empty() && link_ctx.is_authorized(&cid) {
                matching_cids.insert(cid);
            }
        }
    }
    if matching_cids.len() > 1 {
        return Err(Box::new(
            error_envelope(
                "invalid_request",
                "Bad Request",
                "multiple devices own this folder_id; specify device_cid",
                StatusCode::BAD_REQUEST,
            )
            .into_response(),
        ));
    }
    if let Some(only_cid) = matching_cids.into_iter().next() {
        let col = PhotoCollectionRef::Folder {
            device_cid: only_cid,
            folder_id: folder_id.to_owned(),
        };
        if let Err(err) = col.validate() {
            return Err(Box::new(
                error_envelope(
                    "invalid_request",
                    "Bad Request",
                    err.0,
                    StatusCode::BAD_REQUEST,
                )
                .into_response(),
            ));
        }
        return Ok(col);
    }
    Err(Box::new(
        error_envelope(
            "invalid_request",
            "Bad Request",
            "device_cid is required for an unknown folder_id",
            StatusCode::BAD_REQUEST,
        )
        .into_response(),
    ))
}

#[derive(Deserialize)]
struct FolderPhotoStatusQuery {
    #[serde(default)]
    device_cid: Option<String>,
}

#[derive(Deserialize)]
struct FolderPhotoReviewQuery {
    #[serde(default)]
    device_cid: Option<String>,
    #[serde(default)]
    bucket: Option<String>,
}

#[derive(Deserialize)]
struct DashboardFolderConfigureBody {
    #[serde(default)]
    device_cid: Option<String>,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    interpretation: Option<solstone_core_format::photo_collection::FolderInterpretation>,
    #[serde(default)]
    keep_originals: Option<bool>,
    #[serde(default)]
    range: Option<solstone_core_photos_library::types::RangeSpec>,
    #[serde(default)]
    widen_range: Option<solstone_core_photos_library::types::RangeSpec>,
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

async fn api_folder_photo_collections(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    if let Err(resp) = require_owner_or_device(&basis) {
        return *resp;
    }
    match tokio::task::spawn_blocking(move || {
        if !folder_photos_enabled(&root.0) {
            return folder_photos_disabled_response();
        }
        let store = read_only_photo_receipt_store(&root.0);
        match list_folder_collection_statuses(&root.0, store.as_ref()) {
            Ok(collections) => Json(json!({ "collections": collections })).into_response(),
            Err(detail) if detail.contains("photo receipt ledger unavailable") => error_envelope(
                "folders_read_failed",
                "Service Unavailable",
                detail,
                StatusCode::SERVICE_UNAVAILABLE,
            )
            .into_response(),
            Err(detail) => error_envelope(
                "folders_read_failed",
                "Internal Server Error",
                detail,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => error_envelope(
            "folders_read_failed",
            "Internal Server Error",
            "folder photo collections task failed",
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
    }
}

async fn api_folder_photo_status(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    AxumPath(folder_id): AxumPath<String>,
    Query(query): Query<FolderPhotoStatusQuery>,
) -> Response {
    if let Err(resp) = require_owner_or_device(&basis) {
        return *resp;
    }
    match tokio::task::spawn_blocking(move || {
        if !folder_photos_enabled(&root.0) {
            return folder_photos_disabled_response();
        }
        let col = match resolve_dashboard_folder_collection(
            &root.0,
            &folder_id,
            query.device_cid.as_deref(),
        ) {
            Ok(c) => c,
            Err(resp) => return *resp,
        };
        let store = read_only_photo_receipt_store(&root.0);
        match build_dashboard_folder_photo_status(&root.0, &col, store.as_ref()) {
            Ok(status) => Json(status).into_response(),
            Err(detail) if detail.contains("photo receipt ledger unavailable") => error_envelope(
                "folders_read_failed",
                "Service Unavailable",
                detail,
                StatusCode::SERVICE_UNAVAILABLE,
            )
            .into_response(),
            Err(detail) => error_envelope(
                "folders_read_failed",
                "Internal Server Error",
                detail,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => error_envelope(
            "folders_read_failed",
            "Internal Server Error",
            "folder photo status task failed",
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
    }
}

async fn api_folder_photo_review(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    AxumPath(folder_id): AxumPath<String>,
    Query(query): Query<FolderPhotoReviewQuery>,
) -> Response {
    if let Err(resp) = require_owner_or_device(&basis) {
        return *resp;
    }
    match tokio::task::spawn_blocking(move || {
        if !folder_photos_enabled(&root.0) {
            return folder_photos_disabled_response();
        }
        let col = match resolve_dashboard_folder_collection(
            &root.0,
            &folder_id,
            query.device_cid.as_deref(),
        ) {
            Ok(c) => c,
            Err(resp) => return *resp,
        };
        match list_folder_review_candidates(&root.0, &col, query.bucket.as_deref()) {
            Ok(candidates) => Json(json!({
                "collection": col,
                "candidates": candidates,
            }))
            .into_response(),
            Err(detail) => error_envelope(
                "folders_read_failed",
                "Internal Server Error",
                detail,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => error_envelope(
            "folders_read_failed",
            "Internal Server Error",
            "folder photo review task failed",
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
    }
}

async fn api_folder_photo_configure(
    Extension(root): Extension<Arc<JournalRoot>>,
    work: solstone_core_ingest::DeviceJob,
    Extension(basis): Extension<AccessBasis>,
    AxumPath(folder_id): AxumPath<String>,
    Json(body): Json<DashboardFolderConfigureBody>,
) -> Response {
    if let Err(resp) = require_owner_or_device(&basis) {
        return *resp;
    }
    match tokio::task::spawn_blocking(move || {
        let _publication = match solstone_core_ingest::start_device_write(&work) {
            Ok(permit) => permit,
            Err(status) => return status.into_response(),
        };
        if !folder_photos_enabled(&root.0) {
            return folder_photos_disabled_response();
        }
        let _restore =
            match solstone_core_journal_io::whole_journal_restore::begin_target_use(&root.0) {
                Ok(guard) => guard,
                Err(_) => {
                    return error_envelope(
                        "journal_write_failed",
                        "Conflict",
                        "whole-journal restore is pending",
                        StatusCode::CONFLICT,
                    )
                    .into_response();
                }
            };
        let col = match resolve_dashboard_folder_collection(
            &root.0,
            &folder_id,
            body.device_cid.as_deref(),
        ) {
            Ok(c) => c,
            Err(resp) => return *resp,
        };
        let store = default_photo_receipt_store(&root.0);
        let configure = FolderConfigureRequest {
            display_name: body.display_name,
            interpretation: body.interpretation,
            keep_originals: body.keep_originals,
            range: body.range,
            widen_range: body.widen_range,
            initial_range: None,
            paused: body.paused,
            turn_off: body.turn_off,
            keep_candidate_ids: body.keep_candidate_ids,
            drop_candidate_ids: body.drop_candidate_ids,
            facet: body.facet.map(Some),
        };
        match folder_configure(&root.0, &col, configure, store.as_ref()) {
            Ok(_) => {
                let ro_store = read_only_photo_receipt_store(&root.0);
                match build_dashboard_folder_photo_status(&root.0, &col, ro_store.as_ref()) {
                    Ok(status) => Json(status).into_response(),
                    Err(detail) if detail.contains("photo receipt ledger unavailable") => {
                        error_envelope(
                            "folders_read_failed",
                            "Service Unavailable",
                            detail,
                            StatusCode::SERVICE_UNAVAILABLE,
                        )
                        .into_response()
                    }
                    Err(detail) => error_envelope(
                        "folders_read_failed",
                        "Internal Server Error",
                        detail,
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                    .into_response(),
                }
            }
            Err(detail)
                if matches!(
                    detail.as_str(),
                    COLLECTION_NOT_SET_UP
                        | COLLECTION_SCAN_INCOMPLETE
                        | COLLECTION_TURNED_OFF
                        | COLLECTION_NO_INTERPRETATION
                        | COLLECTION_NO_CHOSEN_RANGE
                        | COLLECTION_CONFLICTING_RANGE
                        | COLLECTION_UNSUPPORTED_INITIAL_RANGE
                ) || detail.starts_with("unsupported range")
                    || detail.starts_with("invalid range") =>
            {
                error_envelope(
                    "invalid_request",
                    "Bad Request",
                    detail,
                    StatusCode::BAD_REQUEST,
                )
                .into_response()
            }
            Err(detail) if detail.contains("photo receipt ledger unavailable") => error_envelope(
                "folders_write_failed",
                "Service Unavailable",
                detail,
                StatusCode::SERVICE_UNAVAILABLE,
            )
            .into_response(),
            Err(detail) => error_envelope(
                "folders_write_failed",
                "Internal Server Error",
                detail,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        }
    })
    .await
    {
        Ok(resp) => resp,
        Err(_) => error_envelope(
            "folders_write_failed",
            "Internal Server Error",
            "folder photo configure task failed",
            StatusCode::INTERNAL_SERVER_ERROR,
        )
        .into_response(),
    }
}

#[cfg(not(feature = "host"))]
fn primary_device_and_time(state: &FolderState) -> (String, Option<String>) {
    let best = state.devices.iter().max_by(|(cid_a, ts_a), (cid_b, ts_b)| {
        parse_ts(ts_a)
            .cmp(&parse_ts(ts_b))
            .then_with(|| ts_a.cmp(ts_b))
            .then_with(|| cid_a.cmp(cid_b))
    });
    match best {
        Some((cid, ts)) => (cid.clone(), Some(ts.clone())),
        None => (String::new(), state.last_synced_at.clone()),
    }
}

fn parse_ts(raw: &str) -> Option<jiff::Timestamp> {
    raw.parse::<jiff::Timestamp>().ok()
}

fn read_facet_badge(journal: &Path, slug: &str) -> Option<FacetBadge> {
    let declaration = solstone_core_facets::observe_facet_declaration(journal, slug)
        .ok()
        .flatten()?;
    let obj = declaration.value().as_object()?;
    if obj.contains_key("id")
        && !obj
            .get("id")
            .and_then(Value::as_str)
            .is_some_and(solstone_core_facets::is_well_formed_facet_id)
    {
        return None;
    }
    let title = obj
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| slug.to_owned());
    let color = obj.get("color").and_then(Value::as_str).map(str::to_owned);
    let icon = obj.get("icon").and_then(Value::as_str).map(str::to_owned);
    let emoji = obj.get("emoji").and_then(Value::as_str).map(str::to_owned);
    Some(FacetBadge {
        name: slug.to_owned(),
        title,
        color,
        icon,
        emoji,
    })
}

#[cfg(feature = "host")]
struct DeviceLinkContext {
    labels: BTreeMap<String, String>,
    authorized: Option<BTreeSet<String>>,
    declarations: BTreeMap<String, solstone_core_sol_link::source_declarations::Declaration>,
}

impl DeviceLinkContext {
    fn is_authorized(&self, cid: &str) -> bool {
        #[cfg(feature = "host")]
        {
            self.authorized.as_ref().is_none_or(|set| set.contains(cid))
        }
        #[cfg(not(feature = "host"))]
        {
            let _ = cid;
            true
        }
    }
}

#[cfg(feature = "host")]
fn read_device_link_context(journal: &Path) -> DeviceLinkContext {
    let mut labels = BTreeMap::new();
    let descriptions = solstone_core_sol_link::client_description_store::read_descriptions(journal)
        .unwrap_or_default();
    let authorized = match solstone_core_sol_link::ledger::read_authorized_clients(
        &journal.join("link/authorized_clients.json"),
    ) {
        solstone_core_sol_link::ledger::AuthorizedClientsRead::Present(clients) => {
            let canonical =
                solstone_core_sol_link::disambiguated_labels(&clients, &descriptions, "");
            let mut set = BTreeSet::new();
            for entry in clients {
                if let Some(label) = canonical.get(&entry.fingerprint).filter(|l| !l.is_empty()) {
                    labels.insert(entry.fingerprint.clone(), label.clone());
                }
                set.insert(entry.fingerprint);
            }
            Some(set)
        }
        _ => None,
    };
    for (cid, stored) in &descriptions {
        if labels.contains_key(cid) {
            continue;
        }
        let fallback = stored
            .owner_label
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .or_else(|| {
                stored
                    .reported
                    .as_ref()
                    .and_then(|r| r.name.as_deref())
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
            });
        if let Some(label) = fallback {
            labels.insert(cid.clone(), label.to_owned());
        }
    }
    let declarations =
        solstone_core_sol_link::source_declarations::read(journal).unwrap_or_default();
    DeviceLinkContext {
        labels,
        authorized,
        declarations,
    }
}

#[cfg(feature = "host")]
fn declared_state_word(state: &solstone_core_sol_link::source_declarations::State) -> &'static str {
    use solstone_core_sol_link::source_declarations::State;
    match state {
        State::On => "on",
        State::Paused => "paused",
        State::NeedsAttention => "needs_attention",
    }
}

#[cfg(feature = "host")]
fn find_declared_folder<'a>(
    decl: &'a solstone_core_sol_link::source_declarations::Declaration,
    folder_id: &str,
) -> Option<&'a solstone_core_sol_link::source_declarations::State> {
    decl.sources
        .iter()
        .find(|entry| entry.source == "folder" && entry.detail.as_deref() == Some(folder_id))
        .map(|entry| &entry.state)
}

#[cfg(feature = "host")]
fn resolve_device_and_state(
    folder: &FolderState,
    ctx: &DeviceLinkContext,
) -> (String, Option<String>, &'static str) {
    let is_authorized = |cid: &str| ctx.authorized.as_ref().is_none_or(|set| set.contains(cid));

    // 1a. Prefer an authorized device already recorded on this folder that declares it.
    let declared_from_synced = folder
        .devices
        .iter()
        .filter(|(cid, _)| is_authorized(cid))
        .filter_map(|(cid, ts)| {
            let decl = ctx.declarations.get(cid)?;
            let st = find_declared_folder(decl, &folder.id)?;
            Some((cid, ts, st))
        })
        .max_by(|(cid_a, ts_a, _), (cid_b, ts_b, _)| {
            parse_ts(ts_a)
                .cmp(&parse_ts(ts_b))
                .then_with(|| ts_a.cmp(ts_b))
                .then_with(|| cid_a.cmp(cid_b))
        });
    if let Some((cid, ts, st)) = declared_from_synced {
        return (cid.clone(), Some(ts.clone()), declared_state_word(st));
    }

    // 1b. Handle device rekey: another currently authorized device declares this folder_id.
    let declared_from_any_authorized = ctx
        .declarations
        .iter()
        .filter(|(cid, _)| is_authorized(cid))
        .filter_map(|(cid, decl)| {
            let st = find_declared_folder(decl, &folder.id)?;
            Some((cid, decl.declared_at.as_str(), st))
        })
        .max_by(|(cid_a, ts_a, _), (cid_b, ts_b, _)| {
            parse_ts(ts_a)
                .cmp(&parse_ts(ts_b))
                .then_with(|| ts_a.cmp(ts_b))
                .then_with(|| cid_a.cmp(cid_b))
        });
    if let Some((cid, _, st)) = declared_from_any_authorized {
        let last_added = folder
            .devices
            .get(cid)
            .cloned()
            .or_else(|| folder.last_synced_at.clone());
        return (cid.clone(), last_added, declared_state_word(st));
    }

    // 2. No authorized device explicitly declares this folder_id.
    let best_authorized = folder
        .devices
        .iter()
        .filter(|(cid, _)| is_authorized(cid))
        .max_by(|(cid_a, ts_a), (cid_b, ts_b)| {
            parse_ts(ts_a)
                .cmp(&parse_ts(ts_b))
                .then_with(|| ts_a.cmp(ts_b))
                .then_with(|| cid_a.cmp(cid_b))
        });
    let (device_id, last_added_at) = match best_authorized {
        Some((cid, ts)) => (cid.clone(), Some(ts.clone())),
        None => {
            let fallback = folder
                .devices
                .iter()
                .max_by(|(cid_a, ts_a), (cid_b, ts_b)| {
                    parse_ts(ts_a)
                        .cmp(&parse_ts(ts_b))
                        .then_with(|| ts_a.cmp(ts_b))
                        .then_with(|| cid_a.cmp(cid_b))
                })
                .map(|(cid, ts)| (cid.clone(), Some(ts.clone())))
                .unwrap_or_else(|| (String::new(), folder.last_synced_at.clone()));
            if ctx.authorized.is_some() {
                return (fallback.0, fallback.1, "off");
            }
            fallback
        }
    };

    let Some(decl) = ctx.declarations.get(&device_id) else {
        return (device_id, last_added_at, "on");
    };
    if decl.sources.len() >= solstone_core_sol_link::source_declarations::MAX_ENTRIES {
        return (device_id, last_added_at, "on");
    }
    let omitted_after_sync = match (
        parse_ts(&decl.declared_at),
        last_added_at.as_deref().and_then(parse_ts),
    ) {
        (Some(declared_ts), Some(synced_ts)) => declared_ts >= synced_ts,
        (Some(_), None) => true,
        (None, _) => false,
    };
    let resolved = if omitted_after_sync { "off" } else { "on" };
    (device_id, last_added_at, resolved)
}

#[cfg(feature = "host")]
pub(crate) fn non_photo_folders_needs_attention(journal: &Path) -> usize {
    let Ok(states) = list_synced_folders(journal) else {
        return 0;
    };
    if states.is_empty() {
        return 0;
    }
    let link_ctx = read_device_link_context(journal);
    let mut attention_folders = Vec::new();
    for state in states {
        let (device_id, last_added_at, folder_state) = resolve_device_and_state(&state, &link_ctx);
        if folder_state == "needs_attention" {
            attention_folders.push((device_id, last_added_at, state));
        }
    }
    if attention_folders.is_empty() {
        return 0;
    }
    let photo_keys = solstone_core_photos_library::folder_photos_attention_keys(journal);
    let photo_collections = solstone_core_photos_library::folder_photos_collection_keys(journal);
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for (device_id, last_added_at, state) in attention_folders {
        let key = (device_id, state.id);
        if photo_keys.contains(&key) {
            continue;
        }
        // Photo-only folders with a photo collection are governed solely by `photo_status`
        // (matching `paintFolders` and `collectWaitingItems` in `sources.js`).
        let is_photo_only = photo_collections.contains(&key)
            && state.event_count == 0
            && last_added_at.is_none()
            && (state.kinds.is_empty() || state.kinds.iter().all(|k| k == "photos"));
        if is_photo_only {
            continue;
        }
        seen.insert(key);
    }
    seen.len()
}

#[cfg(not(feature = "host"))]
pub(crate) fn non_photo_folders_needs_attention(_journal: &Path) -> usize {
    0
}

#[cfg(not(feature = "host"))]
struct DeviceLinkContext {
    labels: BTreeMap<String, String>,
}

#[cfg(not(feature = "host"))]
fn read_device_link_context(_journal: &Path) -> DeviceLinkContext {
    DeviceLinkContext {
        labels: BTreeMap::new(),
    }
}

#[cfg(not(feature = "host"))]
fn resolve_device_and_state(
    folder: &FolderState,
    _ctx: &DeviceLinkContext,
) -> (String, Option<String>, &'static str) {
    let (device_id, last_added_at) = primary_device_and_time(folder);
    (device_id, last_added_at, "on")
}

/// Count live folder segments per `folder_id` and report which folders still
/// have content-bearing past-day segments waiting on Band 4.
fn scan_folder_segments(journal: &Path) -> (BTreeMap<String, u64>, BTreeSet<String>) {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut backfill: BTreeSet<String> = BTreeSet::new();
    let today_key = solstone_core_journal_config::owner_day(journal, jiff::Timestamp::now());
    let Ok(day_entries) = std::fs::read_dir(journal.join("chronicle")) else {
        return (counts, backfill);
    };
    // Older journals may have no binding for a stream. Keep reading those,
    // but avoid walking every recording segment on each sources-page visit.
    let other_streams: BTreeSet<_> = solstone_core_segment::list_stream_bindings(journal)
        .unwrap_or_default()
        .into_iter()
        .filter(|record| !solstone_core_format::folder::is_folder_source_name(&record.source))
        .map(|record| record.name)
        .collect();
    for day_entry in day_entries.flatten() {
        let day_path = day_entry.path();
        if !day_path.is_dir() {
            continue;
        }
        let Some(day_name) = day_entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if day_name.len() != 8 || !day_name.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let is_past = day_name.as_str() < today_key.as_str();
        let Ok(entries) = std::fs::read_dir(&day_path) else {
            continue;
        };
        for stream_entry in entries.flatten() {
            let stream_path = stream_entry.path();
            let name = stream_entry.file_name();
            if !stream_path.is_dir()
                || name
                    .to_str()
                    .is_some_and(|s| s == "health" || other_streams.contains(s))
            {
                continue;
            }
            let Ok(segs) = std::fs::read_dir(&stream_path) else {
                continue;
            };
            for seg_entry in segs.flatten() {
                let seg_path = seg_entry.path();
                if !seg_path.is_dir() {
                    continue;
                }
                let activity_path = seg_path.join("talents/folder_activity.json");
                if !activity_path.is_file() {
                    continue;
                }
                let Ok(raw) = std::fs::read_to_string(&activity_path) else {
                    continue;
                };
                let Ok(value) = serde_json::from_str::<Value>(&raw) else {
                    continue;
                };
                let Some(folder_id) = value.get("folder_id").and_then(Value::as_str) else {
                    continue;
                };
                *counts.entry(folder_id.to_owned()).or_insert(0) += 1;
                if is_past
                    && !is_activity_only_folder_dir(&seg_path)
                    && !seg_path.join("talents/sense.json").is_file()
                    && !seg_path.join("talents/sense.md").is_file()
                {
                    backfill.insert(folder_id.to_owned());
                }
            }
        }
    }
    (counts, backfill)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn folders_api_lists_synced_folders_with_facet_counts_and_backfill_flag() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "#2E6F9E", "", None).unwrap();
        std::fs::create_dir_all(root.join("config/folders/0123456789abcdef0123456789abcdef"))
            .unwrap();
        std::fs::write(
            root.join("config/folders/0123456789abcdef0123456789abcdef/folder.json"),
            serde_json::json!({
                "v": 1,
                "id": "downloads-1",
                "name": "Downloads",
                "facet": "work",
                "kinds": ["notes", "documents", "other"],
                "devices": { "sha256:1111": "2026-11-27T17:42:00Z" },
                "last_synced_at": "2026-11-27T17:42:00Z",
                "event_count": 12
            })
            .to_string(),
        )
        .unwrap();
        let seg = root.join("chronicle/20200110/laptop_dl/140000_300");
        std::fs::create_dir_all(seg.join("talents")).unwrap();
        std::fs::write(seg.join("note_transcript.md"), "# note\n").unwrap();
        std::fs::write(
            seg.join("talents/folder_activity.json"),
            serde_json::json!({
                "v": 1,
                "folder_id": "downloads-1",
                "folder_name": "Downloads",
                "events": []
            })
            .to_string(),
        )
        .unwrap();

        let other = solstone_core_segment::bind_named_stream(
            root,
            "20200110",
            "140000_300",
            "another",
            "sha256:1111111111111111111111111111111111111111111111111111111111111111",
            "activity",
            &Default::default(),
        )
        .unwrap();
        let unrelated = root
            .join("chronicle/20200110")
            .join(other.stream)
            .join("140000_300/talents");
        std::fs::create_dir_all(&unrelated).unwrap();
        std::fs::copy(
            seg.join("talents/folder_activity.json"),
            unrelated.join("folder_activity.json"),
        )
        .unwrap();

        let app = router()
            .layer(Extension(Arc::new(JournalRoot(root.to_path_buf()))))
            .layer(Extension(AccessBasis::Localhost));
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/app/sources/api/folders")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["folders"].as_array().unwrap().len(), 1);
        let row = &body["folders"][0];
        assert_eq!(row["name"], "Downloads");
        assert_eq!(row["facet"]["name"], "work");
        assert_eq!(row["items_count"], 12);
        assert_eq!(row["segments_count"], 1);
        assert_eq!(row["backfill_active"], true);
        assert_eq!(row["state"], "on");
    }

    #[cfg(feature = "host")]
    fn write_folder_state(
        root: &Path,
        dir_key: &str,
        id: &str,
        name: &str,
        devices: &[(&str, &str)],
        last_synced_at: &str,
    ) {
        let dir = root.join("config/folders").join(dir_key);
        std::fs::create_dir_all(&dir).unwrap();
        let dev_map: serde_json::Map<String, Value> = devices
            .iter()
            .map(|(cid, ts)| ((*cid).to_owned(), Value::String((*ts).to_owned())))
            .collect();
        std::fs::write(
            dir.join("folder.json"),
            serde_json::json!({
                "v": 1,
                "id": id,
                "name": name,
                "facet": null,
                "kinds": ["notes", "documents"],
                "devices": dev_map,
                "last_synced_at": last_synced_at,
                "event_count": 3
            })
            .to_string(),
        )
        .unwrap();
    }

    #[cfg(feature = "host")]
    fn authorize_device(root: &Path, cid: &str, label: &str) {
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
        let entry = ClientEntry::new(
            cid,
            label,
            "2026-11-20T00:00:00Z",
            "instance",
            ClientRole::Roleless,
        );
        AuthorizationLedger::new(root).add(entry).unwrap();
    }

    #[cfg(feature = "host")]
    async fn fetch_folders_json(root: &Path) -> Value {
        let app = router()
            .layer(Extension(Arc::new(JournalRoot(root.to_path_buf()))))
            .layer(Extension(AccessBasis::Localhost));
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/app/sources/api/folders")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn folders_api_reflects_declared_states_same_name_ids_and_omitted_off() {
        use solstone_core_sol_link::source_declarations::{self, Source, State};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
        authorize_device(root, cid, "work laptop");

        // Two folders with identical display name ("Notes"), distinct IDs, plus paused/attention/off.
        write_folder_state(
            root,
            "f1",
            "notes-1111",
            "Notes",
            &[(cid, "2026-11-27T17:00:00Z")],
            "2026-11-27T17:00:00Z",
        );
        write_folder_state(
            root,
            "f2",
            "notes-2222",
            "Notes",
            &[(cid, "2026-11-27T17:00:00Z")],
            "2026-11-27T17:00:00Z",
        );
        write_folder_state(
            root,
            "f3",
            "downloads-3333",
            "Downloads",
            &[(cid, "2026-11-27T17:00:00Z")],
            "2026-11-27T17:00:00Z",
        );
        write_folder_state(
            root,
            "f4",
            "archive-4444",
            "Archive",
            &[(cid, "2026-11-27T17:00:00Z")],
            "2026-11-27T17:00:00Z",
        );

        source_declarations::replace(
            root,
            cid,
            vec![
                Source {
                    source: "folder".to_owned(),
                    state: State::On,
                    detail: Some("notes-1111".to_owned()),
                },
                Source {
                    source: "folder".to_owned(),
                    state: State::Paused,
                    detail: Some("notes-2222".to_owned()),
                },
                Source {
                    source: "folder".to_owned(),
                    state: State::NeedsAttention,
                    detail: Some("downloads-3333".to_owned()),
                },
            ],
            "2026-11-27T17:05:00Z".to_owned(),
        )
        .unwrap();

        let body = fetch_folders_json(root).await;
        let by_id = |id: &str| {
            body["folders"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == id)
                .unwrap_or_else(|| panic!("missing folder {id}"))
                .clone()
        };
        assert_eq!(by_id("notes-1111")["state"], "on");
        assert_eq!(by_id("notes-2222")["state"], "paused");
        assert_eq!(by_id("downloads-3333")["state"], "needs_attention");
        assert_eq!(by_id("archive-4444")["state"], "off");

        // Clearing all sources with [] moves every synced folder to off.
        source_declarations::replace(root, cid, vec![], "2026-11-27T17:10:00Z".to_owned()).unwrap();
        let cleared = fetch_folders_json(root).await;
        for row in cleared["folders"].as_array().unwrap() {
            assert_eq!(row["state"], "off", "{row}");
        }
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn folders_api_handles_64_cap_saturation_stale_vs_inflight_unpair_and_rekey() {
        use solstone_core_sol_link::source_declarations::{self, MAX_ENTRIES, Source, State};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
        let old_cid = "sha256:3333333333333333333333333333333333333333333333333333333333333333";
        let new_cid = "sha256:4444444444444444444444444444444444444444444444444444444444444444";
        let quiet_cid = "sha256:5555555555555555555555555555555555555555555555555555555555555555";
        authorize_device(root, cid, "saturated box");
        authorize_device(root, new_cid, "rekeyed laptop");
        authorize_device(root, quiet_cid, "dormant box");

        // 1. Saturated 64-entry snapshot omits folder-overflow: stays "on", not falsely "off".
        write_folder_state(
            root,
            "sat",
            "folder-overflow",
            "Overflow",
            &[(cid, "2026-11-27T17:00:00Z")],
            "2026-11-27T17:00:00Z",
        );
        let full_entries: Vec<Source> = (0..MAX_ENTRIES)
            .map(|idx| Source {
                source: "folder".to_owned(),
                state: State::On,
                detail: Some(format!("folder-{idx:03}")),
            })
            .collect();
        source_declarations::replace(root, cid, full_entries, "2026-11-27T17:05:00Z".to_owned())
            .unwrap();

        // 2. Unpaired device with no other authorized declarant resolves to "off".
        write_folder_state(
            root,
            "unpaired",
            "folder-unpaired",
            "OldDesk",
            &[(old_cid, "2026-11-27T17:00:00Z")],
            "2026-11-27T17:00:00Z",
        );

        // 3. Rekeyed device: recorded under old_cid, now declared paused by authorized new_cid.
        write_folder_state(
            root,
            "rekey",
            "folder-rekey",
            "RekeyDocs",
            &[(old_cid, "2026-11-27T16:00:00Z")],
            "2026-11-27T16:00:00Z",
        );
        source_declarations::replace(
            root,
            new_cid,
            vec![Source {
                source: "folder".to_owned(),
                state: State::Paused,
                detail: Some("folder-rekey".to_owned()),
            }],
            "2026-11-27T17:05:00Z".to_owned(),
        )
        .unwrap();

        // 4. In-flight race (folder synced after last declaration omitting it) stays "on";
        //    dormant old declaration (60 days ago) keeps declared state with no staleness timeout.
        write_folder_state(
            root,
            "inflight",
            "folder-inflight",
            "Fresh",
            &[(quiet_cid, "2026-11-27T17:00:00Z")],
            "2026-11-27T17:00:00Z",
        );
        write_folder_state(
            root,
            "dormant",
            "folder-dormant",
            "Dormant",
            &[(quiet_cid, "2026-09-20T12:00:00Z")],
            "2026-09-20T12:00:00Z",
        );
        source_declarations::replace(
            root,
            quiet_cid,
            vec![Source {
                source: "folder".to_owned(),
                state: State::Paused,
                detail: Some("folder-dormant".to_owned()),
            }],
            "2026-09-25T12:00:00Z".to_owned(),
        )
        .unwrap();

        let body = fetch_folders_json(root).await;
        let by_id = |id: &str| {
            body["folders"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == id)
                .unwrap_or_else(|| panic!("missing folder {id}"))
                .clone()
        };
        assert_eq!(by_id("folder-overflow")["state"], "on");
        assert_eq!(by_id("folder-unpaired")["state"], "off");
        assert_eq!(by_id("folder-rekey")["state"], "paused");
        assert_eq!(by_id("folder-rekey")["device_id"], new_cid);
        assert_eq!(by_id("folder-rekey")["device_label"], "rekeyed laptop");
        assert_eq!(by_id("folder-inflight")["state"], "on");
        assert_eq!(by_id("folder-dormant")["state"], "paused");
    }

    #[tokio::test]
    async fn ac1_dashboard_folder_photos_routes_ambiguity_and_restore_guard() {
        use solstone_core_format::photo_collection::{
            CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, CloudAvailability,
            FolderOriginSignal, FolderPhotoCandidate,
        };
        use solstone_core_photos_library::{
            FolderScanStartRequest, default_photo_receipt_store, folder_scan_batch,
            folder_scan_finish, folder_scan_start,
        };

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid_a = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
        let cid_b = "sha256:2222222222222222222222222222222222222222222222222222222222222222";

        let seed_scan = |cid: &str, folder_id: &str, cand_id: &str| {
            folder_scan_start(
                root,
                cid,
                FolderScanStartRequest {
                    folder_id: folder_id.to_owned(),
                    scan_id: Some(format!("s-{cand_id}")),
                    activate: true,
                    display_name: Some(format!("Photos ({cand_id})")),
                    device_name: Some("Linux".to_owned()),
                    device_kind: Some("linux".to_owned()),
                    access_state: "authorized".to_owned(),
                    total_items: 1,
                    interpretation: None,
                    keep_originals: None,
                    facet: None,
                    recognized_export: None,
                },
            )
            .unwrap();
            let cand = FolderPhotoCandidate {
                candidate_id: cand_id.to_owned(),
                item_id: cand_id.to_owned(),
                relative_path: format!("{cand_id}.jpg"),
                media_type: "photo".to_owned(),
                capture_time: CaptureTimeEvidence::ExactInstant {
                    instant: "2026-12-01T12:00:00Z".to_owned(),
                    recorded_offset_seconds: Some(0),
                    precision: CaptureTimePrecision::Second,
                    provenance: CaptureTimeProvenance::EmbeddedExif,
                },
                origin_signal: FolderOriginSignal::TrustedCameraFolder,
                availability: CloudAvailability::LocalAvailable,
                file_bytes: Some(1024),
                revision: Some("r1".to_owned()),
                ..FolderPhotoCandidate::default()
            };
            folder_scan_batch(
                root,
                cid,
                folder_id,
                Some(&format!("s-{cand_id}")),
                0,
                vec![cand],
                Some(1),
            )
            .unwrap();
            let store = default_photo_receipt_store(root);
            folder_scan_finish(
                root,
                cid,
                folder_id,
                Some(&format!("s-{cand_id}")),
                Some(1),
                None,
                Some("authorized"),
                Some(0),
                None,
                store.as_ref(),
            )
            .unwrap();
        };

        seed_scan(cid_a, "shared-fid", "cand-a");
        seed_scan(cid_b, "shared-fid", "cand-b");

        // Sync folder state so GET /app/sources/api/folders sees a row for cid_a + shared-fid.
        let folder_dir = root.join("config/folders/f1");
        std::fs::create_dir_all(&folder_dir).unwrap();
        std::fs::write(
            folder_dir.join("folder.json"),
            json!({
                "v": 1,
                "id": "shared-fid",
                "name": "Shared Photos",
                "facet": null,
                "kinds": ["photos"],
                "devices": { cid_a: "2026-12-07T12:00:00Z" },
                "last_synced_at": "2026-12-07T12:00:00Z",
                "event_count": 1
            })
            .to_string(),
        )
        .unwrap();

        let app = router()
            .layer(Extension(Arc::new(JournalRoot(root.to_path_buf()))))
            .layer(Extension(AccessBasis::Localhost));
        let call = |method: &str, uri: &str, body: Option<Value>| {
            let app = app.clone();
            let method = method.to_owned();
            let uri = uri.to_owned();
            async move {
                let mut builder = Request::builder().method(method.as_str()).uri(uri.as_str());
                let raw = if let Some(v) = body {
                    builder = builder.header("content-type", "application/json");
                    serde_json::to_vec(&v).unwrap()
                } else {
                    Vec::new()
                };
                let resp = app
                    .oneshot(builder.body(Body::from(raw)).unwrap())
                    .await
                    .unwrap();
                let st = resp.status();
                let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
                    .await
                    .unwrap();
                let parsed: Value = serde_json::from_slice(&bytes)
                    .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }));
                (st, parsed)
            }
        };

        // Explicit disable keeps ordinary folders available.
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"folder_photos":{"enabled":false}}"#,
        )
        .unwrap();
        let (st_f0, b_f0) = call("GET", "/app/sources/api/folders", None).await;
        assert_eq!(st_f0, StatusCode::OK, "{b_f0}");
        assert!(b_f0["folders"][0].get("photo_status").is_none());
        let (st_off, _) = call("GET", "/app/sources/api/folders/photos/collections", None).await;
        assert_eq!(st_off, StatusCode::NOT_FOUND);

        // With no override, the dashboard offers folder photo controls.
        std::fs::write(root.join("config/journal.json"), "{}").unwrap();

        let (st_f1, b_f1) = call("GET", "/app/sources/api/folders", None).await;
        assert_eq!(st_f1, StatusCode::OK, "{b_f1}");
        let rows_f1 = b_f1["folders"].as_array().unwrap();
        assert_eq!(
            rows_f1.len(),
            2,
            "multi-device union must expose both (cid_a, shared-fid) and (cid_b, shared-fid): {b_f1}"
        );
        let row_a = rows_f1
            .iter()
            .find(|r| r["device_id"] == cid_a)
            .expect("cid_a row");
        let row_b = rows_f1
            .iter()
            .find(|r| r["device_id"] == cid_b)
            .expect("cid_b row");
        assert_eq!(row_a["items_count"], 1);
        assert_eq!(row_a["photo_status"]["collection"]["device_cid"], cid_a);
        assert_eq!(
            row_b["items_count"], 0,
            "shared folder activity must not duplicate onto second device"
        );
        assert_eq!(row_b["segments_count"], 0);
        assert_eq!(row_b["backfill_active"], false);
        assert_eq!(row_b["photo_status"]["collection"]["device_cid"], cid_b);

        let (st_cols, b_cols) =
            call("GET", "/app/sources/api/folders/photos/collections", None).await;
        assert_eq!(st_cols, StatusCode::OK, "{b_cols}");
        assert_eq!(b_cols["collections"].as_array().unwrap().len(), 2);

        // Ambiguous {folder_id} without device_cid -> 400 on /status, /review, /configure.
        let (st_amb_s, _) = call(
            "GET",
            "/app/sources/api/folders/shared-fid/photos/status",
            None,
        )
        .await;
        assert_eq!(st_amb_s, StatusCode::BAD_REQUEST);
        let (st_amb_r, _) = call(
            "GET",
            "/app/sources/api/folders/shared-fid/photos/review",
            None,
        )
        .await;
        assert_eq!(st_amb_r, StatusCode::BAD_REQUEST);
        let (st_amb_c, _) = call(
            "POST",
            "/app/sources/api/folders/shared-fid/photos/configure",
            Some(json!({ "paused": true })),
        )
        .await;
        assert_eq!(st_amb_c, StatusCode::BAD_REQUEST);

        // Explicit device_cid targets only that device's collection and includes dashboard payload.
        let encoded_a = cid_a.replace(':', "%3A");
        let encoded_b = cid_b.replace(':', "%3A");
        let (st_ok_s, b_ok_s) = call(
            "GET",
            &format!("/app/sources/api/folders/shared-fid/photos/status?device_cid={encoded_a}"),
            None,
        )
        .await;
        assert_eq!(st_ok_s, StatusCode::OK, "{b_ok_s}");
        assert_eq!(b_ok_s["collection"]["device_cid"], cid_a);
        assert!(b_ok_s["dashboard"].is_object());

        let (st_ok_r, b_ok_r) = call(
            "GET",
            &format!("/app/sources/api/folders/shared-fid/photos/review?device_cid={encoded_a}"),
            None,
        )
        .await;
        assert_eq!(st_ok_r, StatusCode::OK, "{b_ok_r}");
        assert_eq!(b_ok_r["collection"]["device_cid"], cid_a);

        // Simultaneous range + widen_range -> 400 Bad Request.
        let (st_conflict_range, _) = call(
            "POST",
            "/app/sources/api/folders/shared-fid/photos/configure",
            Some(json!({
                "device_cid": cid_a,
                "interpretation": "personal_photo_collection",
                "range": "30d",
                "widen_range": "all",
            })),
        )
        .await;
        assert_eq!(st_conflict_range, StatusCode::BAD_REQUEST);

        // Mutating cid_a leaves cid_b untouched.
        let (st_ok_c, b_ok_c) = call(
            "POST",
            "/app/sources/api/folders/shared-fid/photos/configure",
            Some(json!({
                "device_cid": cid_a,
                "interpretation": "personal_photo_collection",
                "range": "all",
            })),
        )
        .await;
        assert_eq!(st_ok_c, StatusCode::OK, "{b_ok_c}");
        assert_eq!(b_ok_c["collection"]["device_cid"], cid_a);
        assert_eq!(b_ok_c["dashboard"]["chosen_range"], "all");

        let (st_b_s, b_b_s) = call(
            "GET",
            &format!("/app/sources/api/folders/shared-fid/photos/status?device_cid={encoded_b}"),
            None,
        )
        .await;
        assert_eq!(st_b_s, StatusCode::OK, "{b_b_s}");
        assert_eq!(b_b_s["state"], "setting_up");
        assert_eq!(b_b_s["substate"], "choose");
        assert!(b_b_s["dashboard"]["chosen_range"].is_null());

        // Pending whole-journal restore -> 409 Conflict on /configure.
        #[cfg(unix)]
        {
            let source =
                solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Byo {
                    repository: "repo".into(),
                    backend: "s3".into(),
                };
            solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore(
                root,
                &source,
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "/journal",
            )
            .unwrap();
            let (st_rest, _) = call(
                "POST",
                "/app/sources/api/folders/shared-fid/photos/configure",
                Some(json!({ "device_cid": cid_a, "paused": true })),
            )
            .await;
            assert_eq!(st_rest, StatusCode::CONFLICT);
        }
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn folders_api_exposes_scan_only_and_turned_off_rows_for_authorized_devices_only() {
        use solstone_core_format::photo_collection::{
            CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, CloudAvailability,
            FolderOriginSignal, FolderPhotoCandidate,
        };
        use solstone_core_photos_library::{
            FolderScanStartRequest, folder_scan_batch, folder_scan_finish, folder_scan_start,
        };

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config").join("journal.json"),
            r#"{"folder_photos":{"enabled":true}}"#,
        )
        .unwrap();

        let cid_ok = "sha256:6666666666666666666666666666666666666666666666666666666666666666";
        let cid_unpaired =
            "sha256:7777777777777777777777777777777777777777777777777777777777777777";
        authorize_device(root, cid_ok, "Studio Mac");
        solstone_core_facets::create_facet(root, "trips", "Trips", "", "#2E6F9E", "", None)
            .unwrap();

        let seed = |cid: &str, fid: &str, name: &str| {
            folder_scan_start(
                root,
                cid,
                FolderScanStartRequest {
                    folder_id: fid.to_owned(),
                    scan_id: Some("s1".to_owned()),
                    activate: true,
                    display_name: Some(name.to_owned()),
                    device_name: Some("Device".to_owned()),
                    device_kind: Some("mac".to_owned()),
                    access_state: "authorized".to_owned(),
                    total_items: 1,
                    interpretation: None,
                    keep_originals: None,
                    facet: Some("trips".to_owned()),
                    recognized_export: None,
                },
            )
            .unwrap();
            let cand = FolderPhotoCandidate {
                candidate_id: "c1".to_owned(),
                item_id: "c1".to_owned(),
                relative_path: "c1.jpg".to_owned(),
                media_type: "photo".to_owned(),
                capture_time: CaptureTimeEvidence::ExactInstant {
                    instant: "2026-12-01T12:00:00Z".to_owned(),
                    recorded_offset_seconds: Some(0),
                    precision: CaptureTimePrecision::Second,
                    provenance: CaptureTimeProvenance::EmbeddedExif,
                },
                origin_signal: FolderOriginSignal::TrustedCameraFolder,
                availability: CloudAvailability::LocalAvailable,
                file_bytes: Some(1024),
                revision: Some("r1".to_owned()),
                ..FolderPhotoCandidate::default()
            };
            folder_scan_batch(root, cid, fid, Some("s1"), 0, vec![cand], Some(1)).unwrap();
            let store = default_photo_receipt_store(root);
            folder_scan_finish(
                root,
                cid,
                fid,
                Some("s1"),
                Some(1),
                None,
                Some("authorized"),
                Some(0),
                None,
                store.as_ref(),
            )
            .unwrap();
        };

        // No config/folders/*/folder.json exists at all (scan-only).
        seed(cid_ok, "scan-only-1", "Camera Roll");
        seed(cid_unpaired, "unpaired-1", "Ghost Folder");

        let body = fetch_folders_json(root).await;
        let rows = body["folders"].as_array().unwrap();
        assert_eq!(
            rows.len(),
            1,
            "unpaired scan-only ghost must be filtered out: {body}"
        );
        assert_eq!(rows[0]["id"], "scan-only-1");
        assert_eq!(rows[0]["name"], "Camera Roll");
        assert_eq!(rows[0]["device_label"], "Studio Mac");
        assert_eq!(rows[0]["state"], "setting_up");
        assert_eq!(rows[0]["facet"]["name"], "trips");
        assert_eq!(rows[0]["kinds"], json!(["photos"]));
        assert_eq!(rows[0]["items_count"], 0);
        assert_eq!(rows[0]["photo_status"]["substate"], "choose");

        // Turn off scan-only folder -> remains calm `off` with preserved display_name.
        let store = default_photo_receipt_store(root);
        folder_configure(
            root,
            &PhotoCollectionRef::Folder {
                device_cid: cid_ok.to_owned(),
                folder_id: "scan-only-1".to_owned(),
            },
            FolderConfigureRequest {
                turn_off: true,
                ..Default::default()
            },
            store.as_ref(),
        )
        .unwrap();
        let after_off = fetch_folders_json(root).await;
        let off_rows = after_off["folders"].as_array().unwrap();
        assert_eq!(off_rows.len(), 1);
        assert_eq!(off_rows[0]["state"], "off");
        assert_eq!(off_rows[0]["name"], "Camera Roll");
        assert_eq!(off_rows[0]["photo_status"]["state"], "off");
    }

    #[cfg(feature = "host")]
    fn seed_completed_folder_photo_scan(root: &Path, cid: &str, folder_id: &str, cand_id: &str) {
        use solstone_core_format::photo_collection::{
            CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, CloudAvailability,
            FolderOriginSignal, FolderPhotoCandidate,
        };
        use solstone_core_photos_library::{
            FolderScanStartRequest, folder_scan_batch, folder_scan_finish, folder_scan_start,
        };

        folder_scan_start(
            root,
            cid,
            FolderScanStartRequest {
                folder_id: folder_id.to_owned(),
                scan_id: Some(format!("s-{cand_id}")),
                activate: true,
                display_name: Some(format!("Photos ({cand_id})")),
                device_name: Some("Device".to_owned()),
                device_kind: Some("linux".to_owned()),
                access_state: "authorized".to_owned(),
                total_items: 1,
                interpretation: None,
                keep_originals: None,
                facet: None,
                recognized_export: None,
            },
        )
        .unwrap();
        let cand = FolderPhotoCandidate {
            candidate_id: cand_id.to_owned(),
            item_id: cand_id.to_owned(),
            relative_path: format!("{cand_id}.jpg"),
            media_type: "photo".to_owned(),
            capture_time: CaptureTimeEvidence::ExactInstant {
                instant: "2026-12-01T12:00:00Z".to_owned(),
                recorded_offset_seconds: Some(0),
                precision: CaptureTimePrecision::Second,
                provenance: CaptureTimeProvenance::EmbeddedExif,
            },
            origin_signal: FolderOriginSignal::TrustedCameraFolder,
            availability: CloudAvailability::LocalAvailable,
            file_bytes: Some(1024),
            revision: Some("r1".to_owned()),
            ..FolderPhotoCandidate::default()
        };
        folder_scan_batch(
            root,
            cid,
            folder_id,
            Some(&format!("s-{cand_id}")),
            0,
            vec![cand],
            Some(1),
        )
        .unwrap();
        let store = default_photo_receipt_store(root);
        folder_scan_finish(
            root,
            cid,
            folder_id,
            Some(&format!("s-{cand_id}")),
            Some(1),
            None,
            Some("authorized"),
            Some(0),
            None,
            store.as_ref(),
        )
        .unwrap();
    }

    #[cfg(feature = "host")]
    async fn call_folders_route(
        root: &Path,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let app = router()
            .layer(Extension(Arc::new(JournalRoot(root.to_path_buf()))))
            .layer(Extension(AccessBasis::Localhost));
        let mut builder = Request::builder().method(method).uri(uri);
        let raw = if let Some(v) = body {
            builder = builder.header("content-type", "application/json");
            serde_json::to_vec(&v).unwrap()
        } else {
            Vec::new()
        };
        let resp = app
            .oneshot(builder.body(Body::from(raw)).unwrap())
            .await
            .unwrap();
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
            .await
            .unwrap();
        let parsed: Value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }));
        (status, parsed)
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn optional_device_resolver_rejects_synced_folder_plus_photo_scan_ambiguity() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"folder_photos":{"enabled":true}}"#,
        )
        .unwrap();

        let cid_a = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let cid_b = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        authorize_device(root, cid_a, "Laptop A");
        authorize_device(root, cid_b, "Desktop B");

        // Device A owns an ordinary synced folder; Device B owns the only photo scan.
        write_folder_state(
            root,
            "shared-mix",
            "shared-mix",
            "Family Archive",
            &[(cid_a, "2026-12-07T12:00:00Z")],
            "2026-12-07T12:00:00Z",
        );
        seed_completed_folder_photo_scan(root, cid_b, "shared-mix", "cand-b");

        let expected_ambiguous = "multiple devices own this folder_id; specify device_cid";
        let assert_ambiguous = |(st, body): (StatusCode, Value), label: &str| {
            assert_eq!(st, StatusCode::BAD_REQUEST, "{label}: {body}");
            assert_eq!(body["reason_code"], "invalid_request", "{label}: {body}");
            assert_eq!(body["detail"], expected_ambiguous, "{label}: {body}");
        };

        // Unqualified status, review, and configure must fail with ambiguity and mutate neither.
        assert_ambiguous(
            call_folders_route(
                root,
                "GET",
                "/app/sources/api/folders/shared-mix/photos/status",
                None,
            )
            .await,
            "active status",
        );
        assert_ambiguous(
            call_folders_route(
                root,
                "GET",
                "/app/sources/api/folders/shared-mix/photos/review",
                None,
            )
            .await,
            "active review",
        );
        assert_ambiguous(
            call_folders_route(
                root,
                "POST",
                "/app/sources/api/folders/shared-mix/photos/configure",
                Some(json!({ "paused": true })),
            )
            .await,
            "active configure paused",
        );
        assert_ambiguous(
            call_folders_route(
                root,
                "POST",
                "/app/sources/api/folders/shared-mix/photos/configure",
                Some(json!({
                    "interpretation": "personal_photo_collection",
                    "range": "all"
                })),
            )
            .await,
            "active configure choose",
        );

        // Explicit device_cid remains usable for both A and B, and neither was mutated.
        let enc_a = cid_a.replace(':', "%3A");
        let enc_b = cid_b.replace(':', "%3A");

        let (st_a, b_a) = call_folders_route(
            root,
            "GET",
            &format!("/app/sources/api/folders/shared-mix/photos/status?device_cid={enc_a}"),
            None,
        )
        .await;
        assert_eq!(st_a, StatusCode::OK, "{b_a}");
        assert_eq!(b_a["collection"]["device_cid"], cid_a);
        assert_eq!(b_a["state"], "ready_to_set_up");

        let (st_a_rev, b_a_rev) = call_folders_route(
            root,
            "GET",
            &format!("/app/sources/api/folders/shared-mix/photos/review?device_cid={enc_a}"),
            None,
        )
        .await;
        assert_eq!(st_a_rev, StatusCode::OK, "{b_a_rev}");
        assert_eq!(b_a_rev["collection"]["device_cid"], cid_a);
        assert_eq!(b_a_rev["candidates"].as_array().unwrap().len(), 0);

        let (st_a_pause, b_a_pause) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/shared-mix/photos/configure",
            Some(json!({ "device_cid": cid_a, "paused": true })),
        )
        .await;
        assert_eq!(st_a_pause, StatusCode::OK, "{b_a_pause}");
        assert_eq!(b_a_pause["state"], "ready_to_set_up");

        let (st_a_choose, b_a_choose) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/shared-mix/photos/configure",
            Some(json!({
                "device_cid": cid_a,
                "interpretation": "personal_photo_collection",
                "range": "all"
            })),
        )
        .await;
        assert_eq!(st_a_choose, StatusCode::BAD_REQUEST, "{b_a_choose}");
        assert_eq!(b_a_choose["detail"], COLLECTION_NOT_SET_UP);

        let (st_b, b_b) = call_folders_route(
            root,
            "GET",
            &format!("/app/sources/api/folders/shared-mix/photos/status?device_cid={enc_b}"),
            None,
        )
        .await;
        assert_eq!(st_b, StatusCode::OK, "{b_b}");
        assert_eq!(b_b["collection"]["device_cid"], cid_b);
        assert_eq!(b_b["state"], "setting_up");
        assert_eq!(b_b["substate"], "choose");
        assert!(b_b["dashboard"]["chosen_range"].is_null());

        let (st_b_rev, b_b_rev) = call_folders_route(
            root,
            "GET",
            &format!("/app/sources/api/folders/shared-mix/photos/review?device_cid={enc_b}"),
            None,
        )
        .await;
        assert_eq!(st_b_rev, StatusCode::OK, "{b_b_rev}");
        assert_eq!(b_b_rev["collection"]["device_cid"], cid_b);

        let (st_b_cfg, b_b_cfg) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/shared-mix/photos/configure",
            Some(json!({
                "device_cid": cid_b,
                "interpretation": "personal_photo_collection",
                "range": "all"
            })),
        )
        .await;
        assert_eq!(st_b_cfg, StatusCode::OK, "{b_b_cfg}");
        assert_eq!(b_b_cfg["collection"]["device_cid"], cid_b);
        assert_eq!(b_b_cfg["dashboard"]["chosen_range"], "all");

        // Turn off B's photo collection: ambiguity across A (synced folder) and B (turned off) must hold.
        let (st_b_off, b_b_off) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/shared-mix/photos/configure",
            Some(json!({ "device_cid": cid_b, "turn_off": true })),
        )
        .await;
        assert_eq!(st_b_off, StatusCode::OK, "{b_b_off}");
        assert_eq!(b_b_off["state"], "off");

        assert_ambiguous(
            call_folders_route(
                root,
                "GET",
                "/app/sources/api/folders/shared-mix/photos/status",
                None,
            )
            .await,
            "turned-off status",
        );
        assert_ambiguous(
            call_folders_route(
                root,
                "GET",
                "/app/sources/api/folders/shared-mix/photos/review",
                None,
            )
            .await,
            "turned-off review",
        );
        assert_ambiguous(
            call_folders_route(
                root,
                "POST",
                "/app/sources/api/folders/shared-mix/photos/configure",
                Some(json!({ "paused": true })),
            )
            .await,
            "turned-off configure paused",
        );
        assert_ambiguous(
            call_folders_route(
                root,
                "POST",
                "/app/sources/api/folders/shared-mix/photos/configure",
                Some(json!({ "turn_off": true })),
            )
            .await,
            "turned-off configure turn_off",
        );

        // Explicit links remain usable while B is turned off.
        let (st_a2, b_a2) = call_folders_route(
            root,
            "GET",
            &format!("/app/sources/api/folders/shared-mix/photos/status?device_cid={enc_a}"),
            None,
        )
        .await;
        assert_eq!(st_a2, StatusCode::OK, "{b_a2}");
        assert_eq!(b_a2["state"], "ready_to_set_up");

        let (st_b2, b_b2) = call_folders_route(
            root,
            "GET",
            &format!("/app/sources/api/folders/shared-mix/photos/status?device_cid={enc_b}"),
            None,
        )
        .await;
        assert_eq!(st_b2, StatusCode::OK, "{b_b2}");
        assert_eq!(b_b2["state"], "off");

        let (st_b2_rev, b_b2_rev) = call_folders_route(
            root,
            "GET",
            &format!("/app/sources/api/folders/shared-mix/photos/review?device_cid={enc_b}"),
            None,
        )
        .await;
        assert_eq!(st_b2_rev, StatusCode::OK, "{b_b2_rev}");
        assert_eq!(b_b2_rev["candidates"].as_array().unwrap().len(), 0);

        let (st_b2_idem, b_b2_idem) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/shared-mix/photos/configure",
            Some(json!({ "device_cid": cid_b, "turn_off": true })),
        )
        .await;
        assert_eq!(st_b2_idem, StatusCode::OK, "{b_b2_idem}");
        assert_eq!(b_b2_idem["state"], "off");

        let (st_b2_err, b_b2_err) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/shared-mix/photos/configure",
            Some(json!({ "device_cid": cid_b, "paused": true })),
        )
        .await;
        assert_eq!(st_b2_err, StatusCode::BAD_REQUEST, "{b_b2_err}");
        assert_eq!(b_b2_err["detail"], COLLECTION_TURNED_OFF);
    }

    #[cfg(feature = "host")]
    #[tokio::test]
    async fn optional_device_resolver_unique_turned_off_unpaired_and_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"folder_photos":{"enabled":true}}"#,
        )
        .unwrap();

        let cid_a = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
        let cid_b = "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
        let cid_unpaired =
            "sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
        authorize_device(root, cid_a, "Laptop A");
        authorize_device(root, cid_b, "Desktop B");

        // 1. Active photo scan alone -> resolves uniquely to cid_b.
        seed_completed_folder_photo_scan(root, cid_b, "only-scan", "cand-scan");
        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-scan/photos/status",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_b);

        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-scan/photos/review",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_b);

        let (st, body) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/only-scan/photos/configure",
            Some(json!({
                "interpretation": "personal_photo_collection",
                "range": "all"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_b);
        assert_eq!(body["dashboard"]["chosen_range"], "all");

        // 2. Synced folder + same device's photo scan -> resolves uniquely to cid_a.
        write_folder_state(
            root,
            "same-dev",
            "same-dev",
            "Same Device",
            &[(cid_a, "2026-12-07T12:00:00Z")],
            "2026-12-07T12:00:00Z",
        );
        seed_completed_folder_photo_scan(root, cid_a, "same-dev", "cand-same");
        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/same-dev/photos/status",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_a);

        let (st, body) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/same-dev/photos/configure",
            Some(json!({
                "interpretation": "personal_photo_collection",
                "range": "30d"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_a);
        assert_eq!(body["dashboard"]["chosen_range"], "30d");

        // 3. Ordinary synced folder alone -> resolves uniquely to cid_a.
        write_folder_state(
            root,
            "only-synced",
            "only-synced",
            "Docs Folder",
            &[(cid_a, "2026-12-07T12:00:00Z")],
            "2026-12-07T12:00:00Z",
        );
        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-synced/photos/status",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_a);
        assert_eq!(body["state"], "ready_to_set_up");

        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-synced/photos/review",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_a);

        let (st, body) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/only-synced/photos/configure",
            Some(json!({ "paused": true })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["state"], "ready_to_set_up");

        let (st, body) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/only-synced/photos/configure",
            Some(json!({
                "interpretation": "personal_photo_collection",
                "range": "all"
            })),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["detail"], COLLECTION_NOT_SET_UP);

        // 4. Turned-off photo collection alone -> resolves uniquely to cid_b across all three routes.
        seed_completed_folder_photo_scan(root, cid_b, "only-off", "cand-off");
        let (st, body) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/only-off/photos/configure",
            Some(json!({ "device_cid": cid_b, "turn_off": true })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["state"], "off");

        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-off/photos/status",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_b);
        assert_eq!(body["state"], "off");

        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-off/photos/review",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_b);

        let (st, body) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/only-off/photos/configure",
            Some(json!({ "turn_off": true })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["state"], "off");

        let (st, body) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/only-off/photos/configure",
            Some(json!({ "paused": true })),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["detail"], COLLECTION_TURNED_OFF);

        // 5. Unpaired historical key in folder.json + single paired photo scan -> resolves to paired cid_b.
        write_folder_state(
            root,
            "rekey-shared",
            "rekey-shared",
            "Rekeyed Folder",
            &[(cid_unpaired, "2026-11-01T12:00:00Z")],
            "2026-11-01T12:00:00Z",
        );
        seed_completed_folder_photo_scan(root, cid_b, "rekey-shared", "cand-rekey");
        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/rekey-shared/photos/status",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["collection"]["device_cid"], cid_b);

        // 6. Unknown folder_id -> 400 requesting explicit device_cid.
        let (st, body) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/does-not-exist/photos/status",
            None,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(
            body["detail"],
            "device_cid is required for an unknown folder_id"
        );

        // 7. Malformed folder.json fails closed with 500 instead of silently resolving/mutating cid_b.
        let corrupt_dir = root.join("config/folders/corrupt-entry");
        std::fs::create_dir_all(&corrupt_dir).unwrap();
        std::fs::write(corrupt_dir.join("folder.json"), "{not-valid-json").unwrap();

        let (st_c_s, b_c_s) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-scan/photos/status",
            None,
        )
        .await;
        assert_eq!(st_c_s, StatusCode::INTERNAL_SERVER_ERROR, "{b_c_s}");
        assert_eq!(b_c_s["reason_code"], "folders_read_failed");

        let (st_c_r, b_c_r) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-scan/photos/review",
            None,
        )
        .await;
        assert_eq!(st_c_r, StatusCode::INTERNAL_SERVER_ERROR, "{b_c_r}");
        assert_eq!(b_c_r["reason_code"], "folders_read_failed");

        let (st_c_cfg, b_c_cfg) = call_folders_route(
            root,
            "POST",
            "/app/sources/api/folders/only-scan/photos/configure",
            Some(json!({ "turn_off": true })),
        )
        .await;
        assert_eq!(st_c_cfg, StatusCode::INTERNAL_SERVER_ERROR, "{b_c_cfg}");
        assert_eq!(b_c_cfg["reason_code"], "folders_read_failed");

        std::fs::remove_dir_all(&corrupt_dir).unwrap();
        let (st_after, b_after) = call_folders_route(
            root,
            "GET",
            "/app/sources/api/folders/only-scan/photos/status",
            None,
        )
        .await;
        assert_eq!(st_after, StatusCode::OK, "{b_after}");
        assert_ne!(
            b_after["state"], "off",
            "fail-closed 500 must not have mutated only-scan"
        );
    }

    #[cfg(feature = "host")]
    #[test]
    fn device_link_context_disambiguates_colliding_paired_devices_and_keeps_unpaired_description_fallback()
     {
        use solstone_core_sol_link::client_description::{
            JournalIdentityMeta, PutSelfDescriptionRequest, ReportedDescription,
        };
        use solstone_core_sol_link::client_description_store::put_self_description;
        use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cid_a = "sha256:aaaa1111bbbb2222cccc3333dddd4444eeee5555ffff66667777888899990000";
        let cid_b = "sha256:bbbb2222cccc3333dddd4444eeee5555ffff66667777888899990000aaaa1111";
        let cid_old = "sha256:cccc3333dddd4444eeee5555ffff66667777888899990000aaaa1111bbbb2222";

        let mut ledger = AuthorizationLedger::new(root);
        for (cid, label) in [
            (cid_a, "Studio"),
            (cid_b, "studio"),
            (cid_old, "Archive Mac"),
        ] {
            ledger
                .add(ClientEntry::new(
                    cid,
                    label,
                    "2026-08-13T00:00:00Z",
                    "inst",
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        let meta = JournalIdentityMeta {
            name: None,
            version: "2.0.116".to_owned(),
        };
        let put = |cid: &str, name: &str| {
            put_self_description(
                root,
                cid,
                PutSelfDescriptionRequest {
                    protocol_version: 1,
                    expected_revision: 0,
                    reported: Some(ReportedDescription {
                        name: Some(name.to_owned()),
                        platform: Some("macos".to_owned()),
                        device_type: Some("desktop".to_owned()),
                        app_id: Some("solstone-macos".to_owned()),
                        app_version: Some("2.0.116".to_owned()),
                    }),
                },
                time::OffsetDateTime::UNIX_EPOCH,
                meta.clone(),
            )
            .unwrap();
        };
        put(cid_a, "Studio");
        put(cid_b, "studio");
        put(cid_old, "Archive Mac");
        // Drop cid_old from authorized_clients.json while keeping its historical
        // stored description on disk.
        let ledger_path = root.join("link/authorized_clients.json");
        let mut ledger_json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&ledger_path).unwrap()).unwrap();
        if let Some(arr) = ledger_json
            .get_mut("clients")
            .and_then(|v| v.as_array_mut())
        {
            arr.retain(|c| c["fingerprint"].as_str() != Some(cid_old));
        }
        std::fs::write(
            &ledger_path,
            serde_json::to_vec_pretty(&ledger_json).unwrap(),
        )
        .unwrap();

        let ctx = read_device_link_context(root);
        assert_eq!(
            ctx.labels.get(cid_a).map(String::as_str),
            Some("Studio (aaaa11)")
        );
        assert_eq!(
            ctx.labels.get(cid_b).map(String::as_str),
            Some("studio (bbbb22)")
        );
        assert_eq!(
            ctx.labels.get(cid_old).map(String::as_str),
            Some("Archive Mac"),
            "historical unpaired device keeps description fallback"
        );
    }
}
