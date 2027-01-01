// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Convey HTTP API for DASL Web Tiles (`/app/tiles/api/*`, `#[cfg(feature = "tiles-dev")]`).
//!
//! - Every route requires `AccessBasis::Localhost | AccessBasis::LinkedDevice`
//!   (`PairingPeer` and missing basis return `403`).
//! - Blocking disk, DRISL/CAR cryptographic verification, and outbound SSRF-safe
//!   ATProto fetches run on `tokio::task::spawn_blocking` (returning
//!   `owner_read::join_failed()` on panic) so Convey's two-worker async runtime
//!   never stalls SPL keepalives.
//! - ATProto network fetches complete BEFORE acquiring `tiles/registry.json.lock`.
//! - `GET /app/tiles/api/blobs/{cid}` always responds with
//!   `Content-Type: application/octet-stream`, `X-Content-Type-Options: nosniff`,
//!   and `Content-Disposition: attachment` — never `text/html` or `image/svg+xml`.
//! - `host.openRecord` delegates live validation and route resolution directly to
//!   [`crate::open_link::resolve_place_location`].

use solstone_core_convey_http::serve::matching_validator;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Extension, Path as RoutePath, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::owner_read::join_failed;
use solstone_core_journal_link::Place;
use solstone_core_tiles::atproto::{FetchedAtprotoTile, fetch_public_tile};
use solstone_core_tiles::envelope::{
    EnvelopeErrorCode, RecordOpenResolver, TileOpContext, dispatch_raw_message, ready_payload,
};
use solstone_core_tiles::handles::{TileHandleCodec, TileRecordTarget};
use solstone_core_tiles::kv::{KvError, TileKvStore};
use solstone_core_tiles::manifest::validate_car_package;
use solstone_core_tiles::model::{TileOrigin, TileRecord, sanitize_filename_hint};
use solstone_core_tiles::pins::PinRevisionCache;
use solstone_core_tiles::session::TileSessionTable;
use solstone_core_tiles::store::{OwnerChange, OwnerUpdateOutcome, RegistryStore};
use solstone_core_tiles::{
    MAX_CAR_UPLOAD_BYTES, MAX_MESSAGE_BYTES, MAX_TOTAL_BYTES, TileError, TileReasonCode,
};

use crate::window_catalog::{response_locale, text};

use solstone_core_tiles::envelope::TileOpHandler;

// The host supplies a stateless reader before constructing Convey. Enabling
// the viewer alone must never enable the optional agent endpoint.
static READER: std::sync::OnceLock<(Arc<dyn TileOpHandler>, bool)> = std::sync::OnceLock::new();

pub fn register_tile_reader(reader: impl TileOpHandler + 'static, authoring: bool) {
    READER.get_or_init(|| (Arc::new(reader), authoring));
}

fn reader() -> Arc<dyn TileOpHandler> {
    READER.get().map_or_else(
        || Arc::new(solstone_core_tiles::envelope::EmptyOpHandler) as Arc<dyn TileOpHandler>,
        |r| r.0.clone(),
    )
}

const JSON_BODY_LIMIT: usize = 64 * 1024;

#[derive(Clone)]
pub(crate) struct TilesAppState {
    journal_root: PathBuf,
    pins_cache: Arc<Mutex<PinRevisionCache>>,
    sessions: Arc<tokio::sync::Mutex<TileSessionTable>>,
    codec: Arc<TileHandleCodec>,
    read_only: bool,
    #[cfg(test)]
    pin_invalidations: Arc<std::sync::atomic::AtomicUsize>,
}

impl TilesAppState {
    pub(crate) fn new(journal_root: PathBuf, pins_cache: Arc<Mutex<PinRevisionCache>>) -> Self {
        let codec = TileHandleCodec::ephemeral().expect("tile handle CSPRNG initializes");
        Self {
            journal_root,
            pins_cache,
            sessions: Arc::new(tokio::sync::Mutex::new(TileSessionTable::new())),
            codec: Arc::new(codec),
            read_only: false,
            #[cfg(test)]
            pin_invalidations: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        }
    }

    fn invalidate_pins(&self) {
        #[cfg(test)]
        self.pin_invalidations
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut guard) = self.pins_cache.lock() {
            guard.invalidate();
        }
    }

    fn invalidate_tile_sessions(&self, tile_id: &str) {
        self.sessions.blocking_lock().invalidate_tile(tile_id);
    }
}

/// Production `host.openRecord` resolver delegating to `open_link.rs`.
struct ConveyRecordOpenResolver;

impl RecordOpenResolver for ConveyRecordOpenResolver {
    fn resolve_live(
        &self,
        journal_root: &Path,
        target: &TileRecordTarget,
        now: Timestamp,
    ) -> Result<Option<String>, String> {
        let (place, moment) = match target {
            TileRecordTarget::Day { day } => (Place::Day { day: day.clone() }, None),
            TileRecordTarget::Recording {
                day,
                stream,
                segment,
                moment,
            } => (
                Place::Recording {
                    day: day.clone(),
                    stream: stream.clone(),
                    segment: segment.clone(),
                },
                moment.as_deref(),
            ),
            TileRecordTarget::Activity { facet, day, id } => (
                Place::Activity {
                    facet: facet.clone(),
                    day: day.clone(),
                    id: id.clone(),
                },
                None,
            ),
            TileRecordTarget::Person { id } => (Place::Person { id: id.clone() }, None),
        };
        crate::open_link::resolve_place_location(journal_root, &place, moment, now)
    }
}

/// Mount all `/app/tiles/api/*` endpoints.
pub(crate) fn router(
    journal_root: PathBuf,
    pins_cache: Arc<Mutex<PinRevisionCache>>,
    read_only: bool,
) -> Router {
    let mut state = TilesAppState::new(journal_root, pins_cache);
    state.read_only = read_only;
    let upload_routes = Router::new()
        .route("/app/tiles/api/import/file", post(import_file))
        .route("/app/tiles/api/tiles/{id}/update/file", post(update_file))
        .layer(DefaultBodyLimit::max(MAX_CAR_UPLOAD_BYTES));

    let data_routes = Router::new()
        .route("/app/tiles/api/sessions/{sid}/data", post(session_data))
        .layer(DefaultBodyLimit::max(MAX_MESSAGE_BYTES));

    let standard_routes = Router::new()
        .route("/app/tiles/", get(shell))
        .route("/app/tiles/workspace", get(workspace))
        .route("/app/tiles/static/{*rest}", get(static_file))
        .route("/app/tiles/api/list", get(list_tiles))
        .route("/app/tiles/api/pins", get(list_pins))
        .route(
            "/app/tiles/api/tiles/{id}",
            get(get_tile).delete(delete_tile),
        )
        .route("/app/tiles/api/import/atproto", post(import_atproto))
        .route("/app/tiles/api/offers/{id}", post(choose_offer))
        .route("/app/tiles/api/tiles/{id}/approve", post(approve_tile))
        .route("/app/tiles/api/tiles/{id}/dismiss", post(dismiss_tile))
        .route("/app/tiles/api/tiles/{id}/pin", put(set_pin))
        .route("/app/tiles/api/tiles/{id}/update/check", post(update_check))
        .route(
            "/app/tiles/api/tiles/{id}/update/approve",
            post(update_approve),
        )
        .route(
            "/app/tiles/api/tiles/{id}/update/dismiss",
            post(update_dismiss),
        )
        .route("/app/tiles/api/tiles/{id}/package", get(get_package))
        .route("/app/tiles/api/manifests/{cid}", get(get_manifest))
        .route("/app/tiles/api/blobs/{cid}", get(get_blob))
        .route("/app/tiles/api/sessions/open", post(session_open))
        .route("/app/tiles/api/sessions/{sid}/close", post(session_close))
        .route(
            "/app/tiles/api/sessions/{sid}/store",
            get(store_get_or_list)
                .put(store_put_query)
                .delete(store_delete_query),
        )
        .route(
            "/app/tiles/api/sessions/{sid}/store/{key}",
            get(store_get_path)
                .put(store_put_path)
                .delete(store_delete_path),
        )
        .layer(DefaultBodyLimit::max(JSON_BODY_LIMIT));

    Router::new()
        .merge(upload_routes)
        .merge(data_routes)
        .merge(standard_routes)
        .with_state(state)
}

async fn shell() -> Response {
    crate::asset_response("/static/shell.html")
}

async fn workspace() -> Response {
    crate::asset_response("/app/tiles/workspace")
}

async fn static_file(RoutePath(rest): RoutePath<String>) -> Response {
    crate::asset_response(&format!("/app/tiles/static/{rest}"))
}

fn check_basis(basis: Option<Extension<AccessBasis>>) -> Result<(), Box<Response>> {
    let Some(Extension(basis)) = basis else {
        return Err(Box::new(error_json(
            StatusCode::FORBIDDEN,
            "forbidden",
            "access basis required",
            "",
            None,
        )));
    };
    if !require_access(&basis) {
        return Err(Box::new(error_json(
            StatusCode::FORBIDDEN,
            "forbidden",
            "owner access is required",
            "",
            None,
        )));
    }
    Ok(())
}

fn error_json(
    status: StatusCode,
    reason_code: &str,
    message: &str,
    detail: &str,
    meta: Option<Value>,
) -> Response {
    let mut body = json!({
        "error": message,
        "reason_code": reason_code,
        "detail": detail,
    });
    if let Some(meta) = meta {
        body["meta"] = meta;
    }
    (status, axum::Json(body)).into_response()
}

fn tile_error_response(locale: &str, err: TileError) -> Response {
    let status = StatusCode::from_u16(err.code.http_status_code())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let message = text(locale, err.code.i18n_key());
    error_json(status, err.code.as_wire(), &message, &err.detail, err.meta)
}

async fn run_blocking<F>(f: F) -> Response
where
    F: FnOnce() -> Response + Send + 'static,
{
    match tokio::task::spawn_blocking(f).await {
        Ok(resp) => resp,
        Err(_) => join_failed(),
    }
}

async fn list_tiles(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let mut reg = match store.read_registry_strict() {
            Ok(r) => r,
            Err(err) => return tile_error_response(&locale, err),
        };
        if !state.read_only && !reg.diagnostic_initialized {
            reg = match store
                .ensure_diagnostic(Timestamp::now().as_millisecond())
                .and_then(|()| store.read_registry_strict())
            {
                Ok(r) => r,
                Err(err) => return tile_error_response(&locale, err),
            };
        }
        let snap = solstone_core_tiles::pins::snapshot_from_registry(&reg);
        // A problem with dismissals must not hide the owner's library.
        let (offers, dismissed) = match store.list_offers(&reg) {
            Ok((offers, dismissed)) => (Some(offers), Some(dismissed)),
            Err(err) => {
                log::warn!("could not load tile offers: {err}");
                (None, None)
            }
        };
        let mut suggested = Vec::new();
        let mut installed = Vec::new();
        for tile in reg.tiles {
            if tile.is_suggested() {
                suggested.push(tile);
            } else {
                installed.push(tile);
            }
        }
        axum::Json(json!({
            "pins_rev": snap.pins_rev,
            "authoring": READER.get().is_some_and(|r|r.1),
            "suggested": suggested,
            "offers": offers,
            "dismissed_offers": dismissed,
            "installed": installed,
        }))
        .into_response()
    })
    .await
}

async fn list_pins(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    headers: HeaderMap,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let snap = {
            let Ok(mut guard) = state.pins_cache.lock() else {
                return tile_error_response(
                    &locale,
                    TileError::new(TileReasonCode::StoreUnavailable, "pins cache lock poisoned"),
                );
            };
            match guard.snapshot(&state.journal_root) {
                Ok(s) => s,
                Err(err) => return tile_error_response(&locale, err),
            }
        };
        let etag = format!("\"{}\"", snap.pins_rev);
        if let Some(held) = headers
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| matching_validator(v, &etag, true))
        {
            return Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::ETAG, held)
                .header(header::VARY, "accept-encoding")
                .header(header::CACHE_CONTROL, "private, no-cache")
                .body(Body::empty())
                .expect("304 response builds");
        }
        let mut resp = axum::Json(snap).into_response();
        if let Ok(val) = HeaderValue::from_str(&etag) {
            resp.headers_mut().insert(header::ETAG, val);
        }
        resp.headers_mut().insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("private, no-cache"),
        );
        resp
    })
    .await
}

async fn get_tile(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let tile = match store.get_tile(&id) {
            Ok(t) => t,
            Err(err) => return tile_error_response(&locale, err),
        };
        let kv_stats = match TileKvStore::new(&state.journal_root).stats(&id) {
            Ok(s) => s,
            Err(err) => return tile_error_response(&locale, err.into_tile_error()),
        };
        axum::Json(json!({
            "tile": tile,
            "store": kv_stats,
        }))
        .into_response()
    })
    .await
}

#[derive(Debug, Default, Deserialize)]
struct ImportFileQuery {
    #[serde(default)]
    pin: bool,
    #[serde(default)]
    stage: Option<String>,
}

async fn import_file(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    Query(query): Query<ImportFileQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let stage_only = matches!(query.stage.as_deref(), Some("1" | "true"));
    let filename_hint = headers
        .get("x-tile-filename")
        .and_then(|v| v.to_str().ok())
        .and_then(sanitize_filename_hint);
    run_blocking(move || {
        let pkg = match validate_car_package(&body, MAX_TOTAL_BYTES) {
            Ok(p) => p,
            Err(err) => return tile_error_response(&locale, err),
        };
        let now_ms = Timestamp::now().as_millisecond();
        let store = RegistryStore::new(&state.journal_root);
        let res = match store.import_owner_package(
            pkg,
            TileOrigin::OwnerFile { filename_hint },
            stage_only,
            query.pin && !stage_only,
            now_ms,
        ) {
            Ok(r) => r,
            Err(err) => return tile_error_response(&locale, err),
        };
        state.invalidate_pins();
        (
            StatusCode::CREATED,
            axum::Json(json!({ "tile": res.record })),
        )
            .into_response()
    })
    .await
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportAtprotoBody {
    uri: String,
    #[serde(default)]
    pin: bool,
    #[serde(default)]
    stage: bool,
}

async fn import_atproto(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let parsed: ImportAtprotoBody = match serde_json::from_slice(&body) {
        Ok(b) => b,
        Err(err) => {
            return tile_error_response(
                &locale,
                TileError::new(
                    TileReasonCode::InvalidAtUri,
                    format!("invalid JSON body: {err}"),
                ),
            );
        }
    };
    run_blocking(move || {
        // Complete all DNS/HTTP fetches strictly BEFORE acquiring tiles/registry.json.lock.
        let fetched = match fetch_public_tile(&parsed.uri) {
            Ok(f) => f,
            Err(err) => return tile_error_response(&locale, err),
        };
        let now_ms = Timestamp::now().as_millisecond();
        let origin = TileOrigin::AtprotoRecord {
            uri: fetched.canonical_uri,
            did: fetched.did,
            handle_hint: fetched.handle_hint,
            rkey: fetched.rkey,
            record_cid: fetched.record_cid,
            fetched_at_ms: now_ms,
        };
        let store = RegistryStore::new(&state.journal_root);
        let res = match store.import_owner_package(
            fetched.package,
            origin,
            parsed.stage,
            parsed.pin && !parsed.stage,
            now_ms,
        ) {
            Ok(r) => r,
            Err(err) => return tile_error_response(&locale, err),
        };
        state.invalidate_pins();
        (
            StatusCode::CREATED,
            axum::Json(json!({ "tile": res.record })),
        )
            .into_response()
    })
    .await
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum OfferAction {
    Add { manifest_cid: String, pin: bool },
    Dismiss { manifest_cid: String },
    Restore { manifest_cid: String },
}

async fn choose_offer(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let action = match serde_json::from_slice(&body) {
        Ok(action) => action,
        Err(err) => {
            return tile_error_response(
                &locale,
                TileError::new(TileReasonCode::InvalidState, err.to_string()),
            );
        }
    };
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        match action {
            OfferAction::Dismiss { manifest_cid } => {
                match store.dismiss_offer(&id, &manifest_cid) {
                    Ok(()) => axum::Json(json!({"ok": true})).into_response(),
                    Err(err) => tile_error_response(&locale, err),
                }
            }
            OfferAction::Restore { manifest_cid } => {
                match store.restore_offer(&id, &manifest_cid) {
                    Ok(()) => axum::Json(json!({"ok": true})).into_response(),
                    Err(err) => tile_error_response(&locale, err),
                }
            }
            OfferAction::Add { manifest_cid, pin } => {
                match store.add_offer(&id, &manifest_cid, pin, Timestamp::now().as_millisecond()) {
                    Ok(import) => {
                        state.invalidate_pins();
                        (
                            StatusCode::CREATED,
                            axum::Json(json!({"tile": import.record})),
                        )
                            .into_response()
                    }
                    Err(err) => tile_error_response(&locale, err),
                }
            }
        }
    })
    .await
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ApproveBody {
    manifest_cid: String,
    #[serde(default)]
    pin: bool,
}

async fn approve_tile(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let parsed: ApproveBody = if body.trim_ascii().is_empty() {
        ApproveBody::default()
    } else {
        match serde_json::from_slice(&body) {
            Ok(b) => b,
            Err(err) => {
                return tile_error_response(
                    &locale,
                    TileError::new(
                        TileReasonCode::InvalidState,
                        format!("invalid JSON body: {err}"),
                    ),
                );
            }
        }
    };
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let rec = match store.approve_suggested(
            &id,
            parsed.pin,
            &parsed.manifest_cid,
            Timestamp::now().as_millisecond(),
        ) {
            Ok(r) => r,
            Err(err) => return tile_error_response(&locale, err),
        };
        state.invalidate_pins();
        axum::Json(json!({ "tile": rec })).into_response()
    })
    .await
}

fn candidate_cid(body: &[u8]) -> Result<Option<String>, TileError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Candidate {
        manifest_cid: String,
    }
    if body.trim_ascii().is_empty() {
        return Ok(None);
    }
    serde_json::from_slice::<Candidate>(body)
        .map(|b| Some(b.manifest_cid))
        .map_err(|_| TileError::new(TileReasonCode::InvalidState, "invalid candidate"))
}

async fn dismiss_tile(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let expected = match candidate_cid(&body) {
        Ok(value) => value,
        Err(error) => return tile_error_response(&locale, error),
    };
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let change = match store.dismiss_suggested(&id, expected.as_deref().unwrap_or_default()) {
            Ok(change) => change,
            Err(err) => return tile_error_response(&locale, err),
        };
        state.invalidate_pins();
        axum::Json(json!({ "ok": true, "tile_id": id,"cleanup_pending":change.cleanup_pending }))
            .into_response()
    })
    .await
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PinBody {
    pinned: bool,
}

async fn set_pin(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let parsed: PinBody = match serde_json::from_slice(&body) {
        Ok(b) => b,
        Err(err) => {
            return tile_error_response(
                &locale,
                TileError::new(
                    TileReasonCode::InvalidState,
                    format!("invalid JSON body: {err}"),
                ),
            );
        }
    };
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let rec = match store.set_pinned(&id, parsed.pinned, Timestamp::now().as_millisecond()) {
            Ok(r) => r,
            Err(err) => return tile_error_response(&locale, err),
        };
        state.invalidate_pins();
        let pins_rev = state
            .pins_cache
            .lock()
            .ok()
            .and_then(|mut c| c.revision(&state.journal_root));
        axum::Json(json!({
            "tile_id": rec.tile_id,
            "pinned": rec.is_pinned(),
            "pins_rev": pins_rev,
        }))
        .into_response()
    })
    .await
}

fn owner_update_response(
    state: &TilesAppState,
    locale: &str,
    include_updated: bool,
    outcome: Result<OwnerChange<OwnerUpdateOutcome>, TileError>,
    unchanged: impl FnOnce(TileRecord) -> Value,
) -> Response {
    let change = match outcome {
        Ok(change) => change,
        Err(err) => return tile_error_response(locale, err),
    };
    let (status, record) = match change.value {
        OwnerUpdateOutcome::Unchanged { record } => {
            return axum::Json(unchanged(record)).into_response();
        }
        OwnerUpdateOutcome::Staged { record } => ("pending", record),
        OwnerUpdateOutcome::ReplacedSuggested { record } => ("suggested", record),
    };
    state.invalidate_pins();
    let mut body = serde_json::Map::new();
    if include_updated {
        body.insert("updated".into(), json!(true));
    }
    body.insert("status".into(), json!(status));
    body.insert("tile".into(), json!(record));
    body.insert("cleanup_pending".into(), json!(change.cleanup_pending));
    axum::Json(Value::Object(body)).into_response()
}

async fn update_check(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    update_check_with(state, basis, locale, id, fetch_public_tile).await
}

async fn update_check_with<F>(
    state: TilesAppState,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    id: String,
    fetch: F,
) -> Response
where
    F: FnOnce(&str) -> Result<FetchedAtprotoTile, TileError> + Send + 'static,
{
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let tile = match store.get_tile(&id) {
            Ok(t) => t,
            Err(err) => return tile_error_response(&locale, err),
        };
        let uri = match &tile.origin {
            TileOrigin::AtprotoRecord { did, rkey, .. } => {
                format!("at://{did}/ing.dasl.masl/{rkey}")
            }
            _ => {
                return tile_error_response(
                    &locale,
                    TileError::new(
                        TileReasonCode::InvalidState,
                        "only tiles added by public tile address can check for remote updates",
                    ),
                );
            }
        };
        // Fetch strictly outside tiles/registry.json.lock.
        let fetched = match fetch(&uri) {
            Ok(f) => f,
            Err(err) => return tile_error_response(&locale, err),
        };
        let outcome = store.stage_owner_update(
            &id,
            fetched.package,
            Some(fetched.record_cid),
            fetched.handle_hint,
            Timestamp::now().as_millisecond(),
        );
        owner_update_response(&state, &locale, true, outcome, |record| {
            json!({
                "updated": false,
                "already_current": true,
                "active_manifest_cid": record.active.manifest_cid,
                "tile": record,
            })
        })
    })
    .await
}

async fn update_file(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let pkg = match validate_car_package(&body, MAX_TOTAL_BYTES) {
            Ok(p) => p,
            Err(err) => return tile_error_response(&locale, err),
        };
        let store = RegistryStore::new(&state.journal_root);
        let outcome =
            store.stage_owner_update(&id, pkg, None, None, Timestamp::now().as_millisecond());
        owner_update_response(&state, &locale, false, outcome, |record| {
            json!({
                "status": "unchanged",
                "tile_id": record.tile_id,
                "manifest_cid": record.active.manifest_cid,
                "tile": record,
            })
        })
    })
    .await
}

async fn update_approve(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let expected = match candidate_cid(&body) {
        Ok(value) => value,
        Err(error) => return tile_error_response(&locale, error),
    };
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let rec =
            match store.approve_update(&id, expected.as_deref(), Timestamp::now().as_millisecond())
            {
                Ok(r) => r,
                Err(err) => return tile_error_response(&locale, err),
            };
        state.invalidate_tile_sessions(&id);
        state.invalidate_pins();
        axum::Json(json!({ "tile": rec.value, "cleanup_pending": rec.cleanup_pending }))
            .into_response()
    })
    .await
}

async fn update_dismiss(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let expected = match candidate_cid(&body) {
        Ok(value) => value,
        Err(error) => return tile_error_response(&locale, error),
    };
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let rec =
            match store.dismiss_update(&id, expected.as_deref(), Timestamp::now().as_millisecond())
            {
                Ok(r) => r,
                Err(err) => return tile_error_response(&locale, err),
            };
        state.invalidate_pins();
        axum::Json(json!({ "tile": rec.value, "cleanup_pending": rec.cleanup_pending }))
            .into_response()
    })
    .await
}

async fn delete_tile(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let change = match store.remove_tile(&id) {
            Ok(change) => change,
            Err(err) => return tile_error_response(&locale, err),
        };
        state.invalidate_tile_sessions(&id);
        state.invalidate_pins();
        axum::Json(json!({ "ok": true, "tile_id": id,"cleanup_pending":change.cleanup_pending }))
            .into_response()
    })
    .await
}

async fn get_package(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let tile = match store.get_tile(&id) {
            Ok(t) => t,
            Err(err) => return tile_error_response(&locale, err),
        };
        if !tile.is_installed() {
            return tile_error_response(
                &locale,
                TileError::new(
                    TileReasonCode::InvalidState,
                    "suggested tiles have no active runtime package",
                ),
            );
        }
        axum::Json(json!({
            "tile_id": tile.tile_id,
            "manifest_cid": tile.active.manifest_cid,
            "manifest_url": format!("/app/tiles/api/manifests/{}", tile.active.manifest_cid),
            "name": tile.active.name,
            "short_name": tile.active.short_name,
            "sizing": tile.active.sizing,
            "theme_color": tile.active.theme_color,
            "background_color": tile.active.background_color,
            "icons": tile.active.icons,
            "has_wasm_asset": tile.active.has_wasm_asset,
            "resources": tile.active.resources,
            // The same attribution the pin list carries, so an app's bar can
            // show where an unpinned tile came from.
            "origin": solstone_core_tiles::pins::PinOriginSummary::from(&tile.origin),
        }))
        .into_response()
    })
    .await
}

async fn get_manifest(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(cid): RoutePath<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let bytes = match store.read_manifest_bytes(&cid) {
            Ok(b) => b,
            Err(err) => return tile_error_response(&locale, err),
        };
        let etag = format!("\"{cid}\"");
        if headers
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| matching_validator(v, &etag, false).is_some())
        {
            return Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::ETAG, etag)
                .header(
                    header::CACHE_CONTROL,
                    "private, max-age=31536000, immutable",
                )
                .body(Body::empty())
                .expect("304 builds");
        }
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/cbor")
            .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
            .header(
                header::CACHE_CONTROL,
                "private, max-age=31536000, immutable",
            )
            .header(header::ETAG, etag)
            .body(Body::from(bytes))
            .expect("manifest response builds")
    })
    .await
}

async fn get_blob(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(cid): RoutePath<String>,
    headers: HeaderMap,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    run_blocking(move || {
        let store = RegistryStore::new(&state.journal_root);
        let bytes = match store.read_blob_bytes(&cid) {
            Ok(b) => b,
            Err(err) => return tile_error_response(&locale, err),
        };
        let etag = format!("\"{cid}\"");
        if headers
            .get(header::IF_NONE_MATCH)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| matching_validator(v, &etag, false).is_some())
        {
            return Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::ETAG, etag)
                .header(
                    header::CACHE_CONTROL,
                    "private, max-age=31536000, immutable",
                )
                .body(Body::empty())
                .expect("304 builds");
        }
        // Always serve raw blobs as non-rendered attachments (never text/html or image/svg+xml).
        let disposition = format!("attachment; filename=\"{cid}.bin\"");
        Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
            .header(header::CONTENT_DISPOSITION, disposition)
            .header(
                header::CACHE_CONTROL,
                "private, max-age=31536000, immutable",
            )
            .header(header::ETAG, etag)
            .body(Body::from(bytes))
            .expect("blob response builds")
    })
    .await
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenSessionBody {
    tile_id: String,
}

async fn session_open(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let parsed: OpenSessionBody = match serde_json::from_slice(&body) {
        Ok(b) => b,
        Err(err) => {
            return tile_error_response(
                &locale,
                TileError::new(
                    TileReasonCode::InvalidState,
                    format!("invalid JSON body: {err}"),
                ),
            );
        }
    };
    run_blocking(move || {
        let now = Timestamp::now();
        let sess = {
            let mut guard = state.sessions.blocking_lock();
            match guard.open(&state.journal_root, &parsed.tile_id, now.as_millisecond()) {
                Ok(s) => s,
                Err(err) => return tile_error_response(&locale, err),
            }
        };
        let ready = ready_payload(&state.journal_root, now, reader().ops());
        axum::Json(json!({
            "session_id": sess.session_id,
            "tile_id": sess.tile_id,
            "manifest_cid": sess.manifest_cid,
            "ready": ready,
        }))
        .into_response()
    })
    .await
}

async fn session_close(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    RoutePath(sid): RoutePath<String>,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let closed = state.sessions.lock().await.close(&sid);
    axum::Json(json!({ "ok": true, "closed": closed })).into_response()
}

fn release(state: &TilesAppState, sid: &str, locale: &str, response: Response) -> Response {
    match verify_session_live(state, sid, Timestamp::now().as_millisecond()) {
        Ok(_) => response,
        Err(err) => tile_error_response(locale, err),
    }
}

async fn session_data(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(sid): RoutePath<String>,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    if body.len() > MAX_MESSAGE_BYTES {
        return tile_error_response(
            &locale,
            TileError::new(
                TileReasonCode::PayloadTooLarge,
                format!("message exceeds {MAX_MESSAGE_BYTES} bytes"),
            ),
        );
    }
    data_job(
        state,
        sid,
        locale,
        body,
        reader(),
        tokio::time::Instant::now() + std::time::Duration::from_secs(12),
    )
    .await
}

// Acquire on the async side. Waiting for a registry check must never occupy
// an unbounded number of workers for a single tile.
async fn reserve(
    state: &TilesAppState,
    sid: &str,
    locale: &str,
) -> Result<solstone_core_tiles::session::ReadPermit, Response> {
    state
        .sessions
        .lock()
        .await
        .reserve(sid)
        .map_err(|err| tile_error_response(locale, err))
}

async fn data_job(
    state: TilesAppState,
    sid: String,
    locale: String,
    body: Bytes,
    handler: Arc<dyn TileOpHandler>,
    deadline: tokio::time::Instant,
) -> Response {
    let permit = match tokio::time::timeout_at(deadline, reserve(&state, &sid, &locale)).await {
        Ok(Ok(permit)) => permit,
        Ok(Err(response)) => return response,
        Err(_) => return StatusCode::GATEWAY_TIMEOUT.into_response(),
    };
    // Dropping the request future (including timeout) closes the receiver.
    // A queued job then does no work. Running readers yield between batches.
    let (cancel, _guard) = tokio::sync::oneshot::channel::<()>();

    let job = run_blocking(move || {
        let cancelled =
            Arc::new(move || cancel.is_closed() || tokio::time::Instant::now() >= deadline);
        if cancelled() {
            return StatusCode::GATEWAY_TIMEOUT.into_response();
        }
        let now = Timestamp::now();
        let sess = match verify_session_live(&state, &sid, now.as_millisecond()) {
            Ok(s) => s,
            Err(err) => return tile_error_response(&locale, err),
        };
        let ctx = TileOpContext {
            journal_root: &state.journal_root,
            session: &sess,
            codec: &state.codec,
            cancelled: cancelled.clone(),
            now,
        };
        if cancelled() {
            return StatusCode::GATEWAY_TIMEOUT.into_response();
        }
        match dispatch_raw_message(&body, &ctx, handler.as_ref(), &ConveyRecordOpenResolver) {
            Ok(result) => {
                let name =
                    serde_json::from_slice::<solstone_core_tiles::envelope::TileRequest>(&body)
                        .ok()
                        .and_then(|r| {
                            solstone_core_tiles::envelope::BUILTIN_OPS
                                .iter()
                                .chain(handler.ops())
                                .copied()
                                .find(|n| *n == r.op)
                        })
                        .unwrap_or("other");
                let bytes = serde_json::to_vec(&result.tile_reply).map_or(0, |v| v.len());
                let error = result.tile_reply["error"]["code"]
                    .as_str()
                    .map(str::to_owned);
                let response = release(&state, &sid, &locale, axum::Json(result).into_response());
                if response.status().is_success() {
                    permit.record(name, bytes, error.as_deref());
                }
                response
            }
            Err(err) => {
                let code = if err.code == EnvelopeErrorCode::Invalid {
                    StatusCode::BAD_REQUEST
                } else {
                    StatusCode::INTERNAL_SERVER_ERROR
                };
                error_json(code, err.code.as_wire(), &err.message, "", None)
            }
        }
    });
    tokio::time::timeout_at(deadline, job)
        .await
        .unwrap_or_else(|_| StatusCode::GATEWAY_TIMEOUT.into_response())
}

#[derive(Debug, Default, Deserialize)]
struct StoreQuery {
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    prefix: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StorePutBody {
    value: String,
}

async fn store_get_or_list(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(sid): RoutePath<String>,
    Query(query): Query<StoreQuery>,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let permit = match reserve(&state, &sid, &locale).await {
        Ok(permit) => permit,
        Err(response) => return response,
    };
    run_blocking(move || {
        let _permit = permit;
        let now_ms = Timestamp::now().as_millisecond();
        let sess = match verify_session_live(&state, &sid, now_ms) {
            Ok(s) => s,
            Err(err) => return tile_error_response(&locale, err),
        };
        let response = (|| {
            let kv = TileKvStore::new(&state.journal_root);
            if let Some(key) = query.key {
                return match kv.get(&sess.tile_id, Some(&sess.manifest_cid), &key) {
                    Ok(value) => axum::Json(json!({ "key": key, "value": value })).into_response(),
                    Err(err) => kv_http_error(&state, &sid, &locale, err),
                };
            }
            match kv.list(
                &sess.tile_id,
                Some(&sess.manifest_cid),
                query.prefix.as_deref(),
            ) {
                Ok((keys, stats)) => axum::Json(json!({
                    "keys": keys,
                    "used_keys": stats.used_keys,
                    "used_bytes": stats.used_bytes,
                }))
                .into_response(),
                Err(err) => kv_http_error(&state, &sid, &locale, err),
            }
        })();
        release(&state, &sid, &locale, response)
    })
    .await
}

async fn store_get_path(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath((sid, key)): RoutePath<(String, String)>,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let permit = match reserve(&state, &sid, &locale).await {
        Ok(permit) => permit,
        Err(response) => return response,
    };
    run_blocking(move || {
        let _permit = permit;
        let sess = match verify_session_live(&state, &sid, Timestamp::now().as_millisecond()) {
            Ok(s) => s,
            Err(err) => return tile_error_response(&locale, err),
        };
        let response = {
            let kv = TileKvStore::new(&state.journal_root);
            match kv.get(&sess.tile_id, Some(&sess.manifest_cid), &key) {
                Ok(value) => axum::Json(json!({ "key": key, "value": value })).into_response(),
                Err(err) => kv_http_error(&state, &sid, &locale, err),
            }
        };
        release(&state, &sid, &locale, response)
    })
    .await
}

async fn store_put_query(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(sid): RoutePath<String>,
    Query(query): Query<StoreQuery>,
    body: Bytes,
) -> Response {
    let Some(key) = query.key else {
        return error_json(
            StatusCode::BAD_REQUEST,
            "invalid",
            "missing query parameter 'key'",
            "",
            None,
        );
    };
    store_put_inner(state, basis, locale, sid, key, body).await
}

async fn store_put_path(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath((sid, key)): RoutePath<(String, String)>,
    body: Bytes,
) -> Response {
    store_put_inner(state, basis, locale, sid, key, body).await
}

async fn store_put_inner(
    state: TilesAppState,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    sid: String,
    key: String,
    body: Bytes,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let parsed: StorePutBody = match serde_json::from_slice(&body) {
        Ok(b) => b,
        Err(err) => {
            return error_json(
                StatusCode::BAD_REQUEST,
                "invalid",
                &format!("invalid store put JSON: {err}"),
                "",
                None,
            );
        }
    };
    let permit = match reserve(&state, &sid, &locale).await {
        Ok(permit) => permit,
        Err(response) => return response,
    };
    run_blocking(move || {
        let _permit = permit;
        let sess = match verify_session_live(&state, &sid, Timestamp::now().as_millisecond()) {
            Ok(s) => s,
            Err(err) => return tile_error_response(&locale, err),
        };
        let response = {
            let kv = TileKvStore::new(&state.journal_root);
            match kv.put(&sess.tile_id, Some(&sess.manifest_cid), &key, &parsed.value) {
                Ok(stats) => axum::Json(json!({
                    "ok": true,
                    "used_keys": stats.used_keys,
                    "used_bytes": stats.used_bytes,
                }))
                .into_response(),
                Err(err) => kv_http_error(&state, &sid, &locale, err),
            }
        };
        release(&state, &sid, &locale, response)
    })
    .await
}

async fn store_delete_query(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath(sid): RoutePath<String>,
    Query(query): Query<StoreQuery>,
) -> Response {
    let Some(key) = query.key else {
        return error_json(
            StatusCode::BAD_REQUEST,
            "invalid",
            "missing query parameter 'key'",
            "",
            None,
        );
    };
    store_delete_inner(state, basis, locale, sid, key).await
}

async fn store_delete_path(
    State(state): State<TilesAppState>,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    RoutePath((sid, key)): RoutePath<(String, String)>,
) -> Response {
    store_delete_inner(state, basis, locale, sid, key).await
}

async fn store_delete_inner(
    state: TilesAppState,
    basis: Option<Extension<AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
    sid: String,
    key: String,
) -> Response {
    if let Err(resp) = check_basis(basis) {
        return *resp;
    }
    let locale = response_locale(locale).to_owned();
    let permit = match reserve(&state, &sid, &locale).await {
        Ok(permit) => permit,
        Err(response) => return response,
    };
    run_blocking(move || {
        let _permit = permit;
        let sess = match verify_session_live(&state, &sid, Timestamp::now().as_millisecond()) {
            Ok(s) => s,
            Err(err) => return tile_error_response(&locale, err),
        };
        let response = {
            let kv = TileKvStore::new(&state.journal_root);
            match kv.delete(&sess.tile_id, Some(&sess.manifest_cid), &key) {
                Ok((deleted, stats)) => axum::Json(json!({
                    "deleted": deleted,
                    "used_keys": stats.used_keys,
                    "used_bytes": stats.used_bytes,
                }))
                .into_response(),
                Err(err) => kv_http_error(&state, &sid, &locale, err),
            }
        };
        release(&state, &sid, &locale, response)
    })
    .await
}

fn verify_session_live(
    state: &TilesAppState,
    sid: &str,
    now_ms: i64,
) -> Result<solstone_core_tiles::TileSession, TileError> {
    let mut guard = state.sessions.blocking_lock();
    guard.verify_live(&state.journal_root, sid, now_ms)
}

fn kv_http_error(state: &TilesAppState, sid: &str, locale: &str, err: KvError) -> Response {
    match err {
        KvError::Invalid(msg) => error_json(StatusCode::BAD_REQUEST, "invalid", &msg, "", None),
        KvError::Quota(msg) => error_json(StatusCode::PAYLOAD_TOO_LARGE, "quota", &msg, "", None),
        KvError::SessionStale => {
            state.sessions.blocking_lock().close(sid);
            tile_error_response(locale, KvError::SessionStale.into_tile_error())
        }
        other => tile_error_response(locale, other.into_tile_error()),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex};

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use serde_json::{Value, json};
    use solstone_core_convey_http::identity::{AccessBasis, Carrier};
    use solstone_core_tiles::manifest::{
        InlineManifestInput, InlineResourceInput, encode_car_v1_from_inline,
    };
    use solstone_core_tiles::pins::PinRevisionCache;
    use tower::ServiceExt;

    fn test_state() -> (tempfile::TempDir, super::TilesAppState, String) {
        super::register_tile_reader(solstone_core_mcp_endpoint::tile_reads::Journal, false);
        let tmp = setup_journal();
        let (bytes, _) = make_car("Control", b"<div></div>");
        let pkg = solstone_core_tiles::manifest::validate_car_package(&bytes, 1024 * 1024).unwrap();
        let id = solstone_core_tiles::RegistryStore::new(tmp.path())
            .import_owner_package(
                pkg,
                solstone_core_tiles::TileOrigin::OwnerFile {
                    filename_hint: None,
                },
                false,
                false,
                1,
            )
            .unwrap()
            .record
            .tile_id;
        let state = super::TilesAppState::new(
            tmp.path().to_owned(),
            Arc::new(Mutex::new(PinRevisionCache::new())),
        );
        (tmp, state, id)
    }

    fn data(op: &str, params: Value) -> axum::body::Bytes {
        serde_json::to_vec(
            &json!({"proto":"solstone.journal.tile","v":1,"id":"a","op":op,"params":params}),
        )
        .unwrap()
        .into()
    }

    #[tokio::test]
    async fn real_activity_handle_opens_and_expires_on_hide() {
        let (tmp, state, id) = test_state();
        let dir = tmp.path().join("facets/work");
        std::fs::create_dir_all(dir.join("activities")).unwrap();
        let fid = "223e4567-e89b-42d3-a456-426614174000";
        std::fs::write(
            dir.join("facet.json"),
            json!({"id":fid,"title":"Work"}).to_string(),
        )
        .unwrap();
        let write = |hidden| {
            std::fs::write(dir.join("activities/20261010.jsonl"),format!("{}\n",json!({"id":"meeting_1","activity":"meeting","title":"Standup","created_at":1,"hidden":hidden}))).unwrap()
        };
        write(false);
        let sid = state
            .sessions
            .lock()
            .await
            .open(tmp.path(), &id, jiff::Timestamp::now().as_millisecond())
            .unwrap()
            .session_id;
        let read = |body| {
            super::session_data(
                axum::extract::State(state.clone()),
                Some(axum::Extension(AccessBasis::Localhost)),
                None,
                axum::extract::Path(sid.clone()),
                body,
            )
        };
        async fn body(r: axum::response::Response) -> Value {
            assert_eq!(r.status(), StatusCode::OK);
            serde_json::from_slice(&to_bytes(r.into_body(), 65536).await.unwrap()).unwrap()
        }
        let reply = body(
            read(data(
                "journal.v1.activities",
                json!({"from":"2026-10-10","to":"2026-10-10"}),
            ))
            .await,
        )
        .await;
        let row = &reply["tile_reply"]["result"]["items"][0];
        assert_eq!(row["facet"], fid, "{reply}");
        let request = data("host.openRecord", json!({"handle":row["open_handle"]}));
        let opened = body(read(request.clone()).await).await;
        assert_eq!(
            opened["tile_reply"]["result"],
            json!({"opened":true}),
            "{opened}"
        );
        assert!(!opened["tile_reply"].to_string().contains("/app/"));
        assert!(
            opened["host_action"]["dashboard_path"]
                .as_str()
                .unwrap()
                .contains("facet=work")
        );
        write(true);
        let gone = body(read(request).await).await;
        assert_eq!(gone["tile_reply"]["error"]["code"], "not_available");
        assert!(gone["host_action"].is_null());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn busy_tile_never_queues_behind_an_occupied_worker() {
        use std::time::Duration;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .max_blocking_threads(1)
            .build()
            .unwrap();
        runtime.block_on(async {
            let (tmp, state, id) = test_state();
            let session = state
                .sessions
                .lock()
                .await
                .open(tmp.path(), &id, jiff::Timestamp::now().as_millisecond())
                .unwrap();
            let _held: Vec<_> = (0..4).map(|_| session.begin_read().unwrap()).collect();
            let (tx, rx) = std::sync::mpsc::channel();
            let (entered, ready) = tokio::sync::oneshot::channel();
            let worker = tokio::task::spawn_blocking(move || {
                entered.send(()).unwrap();
                let _ = rx.recv_timeout(Duration::from_secs(5));
            });
            ready.await.unwrap();
            let response = tokio::time::timeout(
                Duration::from_secs(1),
                super::session_data(
                    axum::extract::State(state),
                    Some(axum::Extension(AccessBasis::Localhost)),
                    None,
                    axum::extract::Path(session.session_id),
                    data("sys.discover", json!({})),
                ),
            )
            .await;
            tx.send(()).unwrap();
            worker.await.unwrap();
            assert_eq!(response.unwrap().status(), StatusCode::TOO_MANY_REQUESTS);
        });
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn blocked_session_release_and_cancellation() {
        use solstone_core_tiles::envelope::{EnvelopeError, TileOpContext, TileOpHandler};
        use std::time::Duration;
        struct Pause {
            entered: tokio::sync::mpsc::UnboundedSender<()>,
            resume: Mutex<std::sync::mpsc::Receiver<()>>,
            done: tokio::sync::mpsc::UnboundedSender<bool>,
        }
        impl TileOpHandler for Pause {
            fn ops(&self) -> &[&'static str] {
                &["test.pause"]
            }
            fn handle(
                &self,
                ctx: &TileOpContext<'_>,
                _: &str,
                _: &serde_json::Map<String, Value>,
            ) -> Result<Value, EnvelopeError> {
                self.entered.send(()).unwrap();
                self.resume
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(10))
                    .unwrap();
                self.done.send((ctx.cancelled)()).unwrap();
                Ok(json!({"hidden":"do not release"}))
            }
        }
        let (tmp, state, id) = test_state();
        let open = || async {
            state
                .sessions
                .lock()
                .await
                .open(tmp.path(), &id, jiff::Timestamp::now().as_millisecond())
                .unwrap()
        };
        for expire in [false, true] {
            let session = open().await;
            let (entered, mut ready) = tokio::sync::mpsc::unbounded_channel();
            let (done, mut cancelled) = tokio::sync::mpsc::unbounded_channel();
            let (tx, rx) = std::sync::mpsc::channel();
            let handler = Pause {
                entered,
                done,
                resume: Mutex::new(rx),
            };
            let held: Vec<_> = (0..3).map(|_| session.begin_read().unwrap()).collect();
            let deadline = tokio::time::Instant::now()
                + if expire {
                    Duration::from_secs(1)
                } else {
                    Duration::from_secs(15)
                };
            let mut task = tokio::spawn(super::data_job(
                state.clone(),
                session.session_id.clone(),
                "en-US".into(),
                data("test.pause", json!({})),
                Arc::new(handler),
                deadline,
            ));
            ready.recv().await.unwrap();
            assert!(session.begin_read().is_none());
            let busy = super::session_data(
                axum::extract::State(state.clone()),
                Some(axum::Extension(AccessBasis::Localhost)),
                None,
                axum::extract::Path(session.session_id.clone()),
                data("sys.discover", json!({})),
            )
            .await;
            assert_eq!(busy.status(), StatusCode::TOO_MANY_REQUESTS);
            let other = open().await;
            let control = super::session_data(
                axum::extract::State(state.clone()),
                Some(axum::Extension(AccessBasis::Localhost)),
                None,
                axum::extract::Path(other.session_id),
                data("sys.discover", json!({})),
            )
            .await;
            assert_eq!(control.status(), StatusCode::OK);
            if expire {
                assert_eq!(
                    (&mut task).await.unwrap().status(),
                    StatusCode::GATEWAY_TIMEOUT
                );
                assert!(session.begin_read().is_none());
            } else {
                state.sessions.lock().await.close(&session.session_id);
            }
            tx.send(()).unwrap();
            assert_eq!(cancelled.recv().await, Some(expire));
            if !expire {
                let response = task.await.unwrap();
                assert_eq!(response.status(), StatusCode::NOT_FOUND);
                assert!(
                    !String::from_utf8_lossy(&to_bytes(response.into_body(), 65536).await.unwrap())
                        .contains("do not release")
                );
            }
            drop(held);
            assert!(session.begin_read().is_some());
        }
    }

    fn make_car(name: &str, html: &[u8]) -> (Vec<u8>, String) {
        let (car, pkg) = encode_car_v1_from_inline(
            InlineManifestInput {
                name: name.into(),
                ..Default::default()
            },
            vec![InlineResourceInput {
                path: "/".into(),
                content_type: "text/html; charset=utf-8".into(),
                headers: BTreeMap::new(),
                bytes: html.to_vec(),
            }],
        )
        .unwrap();
        let html_cid = pkg.meta.resources[0].cid.clone();
        (car, html_cid)
    }

    fn setup_journal() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("config")).unwrap();
        std::fs::create_dir_all(tmp.path().join("chronicle/20261206")).unwrap();
        std::fs::write(
            tmp.path().join("config/journal.json"),
            json!({
                "setup": { "completed_at": 1 },
                "identity": { "name": "Test", "timezone": "UTC" },
                "providers": { "active": { "provider": "test" } }
            })
            .to_string(),
        )
        .unwrap();
        tmp
    }

    fn with_localhost(mut req: Request<Body>) -> Request<Body> {
        req.extensions_mut().insert(AccessBasis::Localhost);
        req
    }

    #[tokio::test]
    async fn offers_are_distinct_owner_choices() {
        let tmp = setup_journal();
        let app = crate::router(tmp.path().to_path_buf());
        let list = || async {
            let res = app
                .clone()
                .oneshot(with_localhost(
                    Request::get("/app/tiles/api/list")
                        .body(Body::empty())
                        .unwrap(),
                ))
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            serde_json::from_slice::<Value>(&to_bytes(res.into_body(), 1024 * 1024).await.unwrap())
                .unwrap()
        };
        let first = list().await;
        assert_eq!(first["suggested"], json!([]));
        let offers = first["offers"].as_array().unwrap();
        let gib = offers.iter().find(|o| o["id"] == "gib").unwrap();
        let game = offers.iter().find(|o| o["id"] == "minesweeper").unwrap();
        assert!(
            offers
                .iter()
                .all(|o| o.get("tile_id").is_none() && o.get("package").is_none())
        );
        let post = |offer: &Value, action: &str| {
            let mut body = json!({"action":action, "manifest_cid":offer["manifest_cid"]});
            if action == "add" {
                body["pin"] = json!(true);
            }
            Request::post(format!(
                "/app/tiles/api/offers/{}",
                offer["id"].as_str().unwrap()
            ))
            .header(header::HOST, "localhost")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
        };
        let ro = crate::read_only_router(tmp.path().to_path_buf(), None, Vec::new());
        for action in ["dismiss", "restore", "add"] {
            assert_eq!(
                ro.clone()
                    .oneshot(with_localhost(post(gib, action)))
                    .await
                    .unwrap()
                    .status(),
                StatusCode::METHOD_NOT_ALLOWED
            );
            let mut req = post(gib, action);
            req.extensions_mut().insert(AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            });
            assert_eq!(
                app.clone().oneshot(req).await.unwrap().status(),
                StatusCode::FORBIDDEN
            );
        }
        assert_eq!(
            app.clone()
                .oneshot(with_localhost(post(game, "dismiss")))
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        let after = list().await;
        assert_eq!(after["installed"], first["installed"]);
        assert_eq!(after["pins_rev"], first["pins_rev"]);
        assert!(!after["offers"].as_array().unwrap().contains(game));
        assert_eq!(after["dismissed_offers"], json!([game]));
        assert_eq!(
            app.clone()
                .oneshot(with_localhost(post(game, "restore")))
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        assert_eq!(list().await, first);

        let added = app
            .clone()
            .oneshot(with_localhost(post(gib, "add")))
            .await
            .unwrap();
        assert_eq!(added.status(), StatusCode::CREATED);
        let after = list().await;
        assert_ne!(first["pins_rev"], after["pins_rev"]);
        assert!(!after["offers"].as_array().unwrap().contains(gib));
        let added = after["installed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["active"]["manifest_cid"] == gib["manifest_cid"])
            .unwrap();
        assert_eq!(added["state"]["pinned"], true);
        assert_eq!(added["origin"]["kind"], "bundled");

        std::fs::write(tmp.path().join("tiles/dismissed.json"), b"{").unwrap();
        let degraded = list().await;
        assert!(degraded["offers"].is_null() && degraded["dismissed_offers"].is_null());
        assert_eq!(degraded["installed"], after["installed"]);
    }

    #[tokio::test]
    async fn agent_review_routes_require_the_displayed_version() {
        use solstone_core_tiles::store::{AgentCaller, AgentEdit, AgentTarget, RegistryStore};
        let tmp = setup_journal();
        let store = RegistryStore::new(tmp.path());
        let app = crate::router(tmp.path().to_path_buf());
        let save = |op: &str, target| {
            let (car, _) = make_car(op, op.as_bytes());
            store
                .edit_agent_tile(
                    &AgentCaller {
                        authority_id: "oauth:alice",
                        source_key: "sk_alice",
                        label: "Alice",
                    },
                    AgentEdit {
                        operation_id: Some(op),
                        target,
                        request_digest: &"a".repeat(64),
                        dry_run: false,
                    },
                    "2026-12-06T12:00:00Z".parse().unwrap(),
                    |_| solstone_core_tiles::manifest::validate_car_package(&car, 4096),
                )
                .unwrap()
        };
        let draft = save("draft", AgentTarget::Create);
        let id = &draft.tile_id;
        let post = |action: &str, body: String| {
            app.clone().oneshot(with_localhost(
                Request::post(format!("/app/tiles/api/tiles/{id}/{action}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            ))
        };
        let stale = json!({"manifest_cid":"stale"}).to_string();
        for action in ["approve", "dismiss"] {
            for body in [String::new(), stale.clone()] {
                let response = post(action, body).await.unwrap();
                assert_eq!(response.status(), StatusCode::CONFLICT);
                let error: Value =
                    serde_json::from_slice(&to_bytes(response.into_body(), 65536).await.unwrap())
                        .unwrap();
                assert_eq!(error["reason_code"], "invalid_state");
            }
        }
        assert_eq!(
            post(
                "approve",
                json!({"manifest_cid":draft.manifest_cid}).to_string()
            )
            .await
            .unwrap()
            .status(),
            StatusCode::OK
        );
        let pending = save(
            "update",
            AgentTarget::Edit {
                tile_id: id,
                base_manifest_cid: &draft.manifest_cid,
            },
        );
        for action in ["update/approve", "update/dismiss"] {
            for body in [String::new(), stale.clone()] {
                let response = post(action, body).await.unwrap();
                assert_eq!(response.status(), StatusCode::CONFLICT);
                let error: Value =
                    serde_json::from_slice(&to_bytes(response.into_body(), 65536).await.unwrap())
                        .unwrap();
                assert_eq!(error["reason_code"], "invalid_state");
            }
        }
        assert_eq!(
            post(
                "update/dismiss",
                json!({"manifest_cid":pending.manifest_cid}).to_string()
            )
            .await
            .unwrap()
            .status(),
            StatusCode::OK
        );
        let current = store.get_tile(id).unwrap();
        assert!(current.pending.is_none());
        assert_eq!(current.active.manifest_cid, draft.manifest_cid);
    }

    #[tokio::test]
    async fn tiles_http_lifecycle_blob_xss_headers_etag_pairing_403_and_status_rev() {
        let tmp = setup_journal();
        let app = crate::router(tmp.path().to_path_buf());

        // Missing AccessBasis fails closed with 403.
        let nobasis = app
            .clone()
            .oneshot(
                Request::get("/app/tiles/api/list")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(nobasis.status(), StatusCode::FORBIDDEN);

        // PairingPeer is refused with 403 on every tile route.
        let mut pair_req = Request::get("/app/tiles/api/list")
            .body(Body::empty())
            .unwrap();
        pair_req.extensions_mut().insert(AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        });
        let pair_resp = app.clone().oneshot(pair_req).await.unwrap();
        assert_eq!(pair_resp.status(), StatusCode::FORBIDDEN);

        // Status carries "tiles" capability and non-null tiles_pins_rev.
        let status_resp = app
            .clone()
            .oneshot(
                Request::get("/api/system/status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(status_resp.status(), StatusCode::OK);
        let status_body: Value = serde_json::from_slice(
            &to_bytes(status_resp.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert!(
            status_body["capabilities"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c == "tiles")
        );
        let rev0 = status_body["tiles_pins_rev"].as_str().unwrap().to_owned();
        // With no dashboard lock, status says so for native apps.
        assert_eq!(status_body["dashboard_lock_revision"], "off");

        // Import HTML .tile package pinned.
        let (car, html_cid) = make_car("XSS Check", b"<!doctype html><script>alert(1)</script>");
        let imp = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/import/file?pin=true")
                    .header(header::CONTENT_TYPE, "application/vnd.ipld.car")
                    .header("x-tile-filename", "../../evil/demo.tile")
                    .body(Body::from(car.clone()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(imp.status(), StatusCode::CREATED);
        let imp_json: Value =
            serde_json::from_slice(&to_bytes(imp.into_body(), 1024 * 1024).await.unwrap()).unwrap();
        let tile_id = imp_json["tile"]["tile_id"].as_str().unwrap().to_owned();
        let manifest_cid = imp_json["tile"]["active"]["manifest_cid"]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(imp_json["tile"]["origin"]["filename_hint"], "demo.tile");

        // Duplicate import -> 409 duplicate_tile with localized error + meta.existing_tile_id.
        let dup = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/import/file")
                    .header(header::CONTENT_TYPE, "application/octet-stream")
                    .body(Body::from(car))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(dup.status(), StatusCode::CONFLICT);
        let dup_json: Value =
            serde_json::from_slice(&to_bytes(dup.into_body(), 1024 * 1024).await.unwrap()).unwrap();
        assert_eq!(dup_json["reason_code"], "duplicate_tile");
        assert!(!dup_json["error"].as_str().unwrap().is_empty());
        assert_eq!(dup_json["meta"]["existing_tile_id"], tile_id);

        // /blobs/{html_cid} MUST serve application/octet-stream + nosniff + attachment!
        let blob_resp = app
            .clone()
            .oneshot(with_localhost(
                Request::get(format!("/app/tiles/api/blobs/{html_cid}"))
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(blob_resp.status(), StatusCode::OK);
        assert_eq!(
            blob_resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/octet-stream"
        );
        assert_eq!(
            blob_resp
                .headers()
                .get(header::X_CONTENT_TYPE_OPTIONS)
                .unwrap(),
            "nosniff"
        );
        assert!(
            blob_resp
                .headers()
                .get(header::CONTENT_DISPOSITION)
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("attachment;")
        );
        let blob_etag = blob_resp
            .headers()
            .get(header::ETAG)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let blob_304 = app
            .clone()
            .oneshot(with_localhost(
                Request::get(format!("/app/tiles/api/blobs/{html_cid}"))
                    .header(header::IF_NONE_MATCH, blob_etag)
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(blob_304.status(), StatusCode::NOT_MODIFIED);

        // /manifests/{cid} + 304.
        let m_resp = app
            .clone()
            .oneshot(with_localhost(
                Request::get(format!("/app/tiles/api/manifests/{manifest_cid}"))
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(m_resp.status(), StatusCode::OK);
        assert_eq!(
            m_resp.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/cbor"
        );

        // /pins ETag -> 304, and revision changed from rev0.
        let pins = app
            .clone()
            .oneshot(with_localhost(
                Request::get("/app/tiles/api/pins")
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(pins.status(), StatusCode::OK);
        let pins_etag = pins
            .headers()
            .get(header::ETAG)
            .unwrap()
            .to_str()
            .unwrap()
            .to_owned();
        let pins_json: Value =
            serde_json::from_slice(&to_bytes(pins.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        assert_ne!(pins_json["pins_rev"].as_str().unwrap(), rev0);
        let gzip = format!("\"{}-gzip\"", pins_etag.trim_matches('"'));
        for validator in [&pins_etag, &gzip, &format!("\"other\", W/{gzip}")] {
            let pins_304 = app
                .clone()
                .oneshot(with_localhost(
                    Request::get("/app/tiles/api/pins")
                        .header(header::IF_NONE_MATCH, validator.as_str())
                        .body(Body::empty())
                        .unwrap(),
                ))
                .await
                .unwrap();
            assert_eq!(pins_304.status(), StatusCode::NOT_MODIFIED);
        }

        // Open session, use store key with '/' via ?key=, verify update preserves store & kills old session.
        let open = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/sessions/open")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"tile_id": tile_id}).to_string()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(open.status(), StatusCode::OK);
        let open_json: Value =
            serde_json::from_slice(&to_bytes(open.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        let sid = open_json["session_id"].as_str().unwrap().to_owned();

        let put_slash = app
            .clone()
            .oneshot(with_localhost(
                Request::put(format!(
                    "/app/tiles/api/sessions/{sid}/store?key=prefs%2Fgoal"
                ))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"value": "10000"}).to_string()))
                .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(put_slash.status(), StatusCode::OK);

        // Stage & approve v2 -> old session invalidated, store preserved!
        let (car_v2, _) = make_car("XSS Check v2", b"<!doctype html><h1>v2</h1>");
        let up = app
            .clone()
            .oneshot(with_localhost(
                Request::post(format!("/app/tiles/api/tiles/{tile_id}/update/file"))
                    .header(header::CONTENT_TYPE, "application/vnd.ipld.car")
                    .body(Body::from(car_v2))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(up.status(), StatusCode::OK);
        // Force the post-commit sweep to fail. The approved version must
        // still take over and invalidate the preceding live session.
        let stores = tmp.path().join("tiles/stores");
        let backup = tmp.path().join("saved-stores");
        std::fs::rename(&stores, &backup).unwrap();
        std::fs::write(&stores, b"blocked").unwrap();
        let app_up = app
            .clone()
            .oneshot(with_localhost(
                Request::post(format!("/app/tiles/api/tiles/{tile_id}/update/approve"))
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        std::fs::remove_file(&stores).unwrap();
        std::fs::rename(&backup, &stores).unwrap();
        assert_eq!(app_up.status(), StatusCode::OK);
        let committed: Value =
            serde_json::from_slice(&to_bytes(app_up.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        assert_eq!(committed["cleanup_pending"], true);
        let current = solstone_core_tiles::RegistryStore::new(tmp.path())
            .get_tile(&tile_id)
            .unwrap();
        assert_eq!(current.active.name, "XSS Check v2");
        assert!(current.pending.is_none());
        let stale_get = app
            .clone()
            .oneshot(with_localhost(
                Request::get(format!(
                    "/app/tiles/api/sessions/{sid}/store?key=prefs%2Fgoal"
                ))
                .body(Body::empty())
                .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(stale_get.status(), StatusCode::NOT_FOUND);

        let open2 = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/sessions/open")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"tile_id": tile_id}).to_string()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        let sid2 = serde_json::from_slice::<Value>(
            &to_bytes(open2.into_body(), 1024 * 1024).await.unwrap(),
        )
        .unwrap()["session_id"]
            .as_str()
            .unwrap()
            .to_owned();
        let got_after_update = app
            .clone()
            .oneshot(with_localhost(
                Request::get(format!(
                    "/app/tiles/api/sessions/{sid2}/store?key=prefs%2Fgoal"
                ))
                .body(Body::empty())
                .unwrap(),
            ))
            .await
            .unwrap();
        let got_json: Value = serde_json::from_slice(
            &to_bytes(got_after_update.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(got_json["value"], "10000");

        // Corrupt registry makes /api/system/status return 200 with tiles_pins_rev: null,
        // and session /data return 503 registry_corrupt WITHOUT evicting sid2.
        let reg_path = tmp.path().join("tiles/registry.json");
        let saved_reg = std::fs::read(&reg_path).unwrap();
        std::fs::write(&reg_path, b"").unwrap();
        let st_corrupt = app
            .clone()
            .oneshot(
                Request::get("/api/system/status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(st_corrupt.status(), StatusCode::OK);
        let st_c_json: Value =
            serde_json::from_slice(&to_bytes(st_corrupt.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        assert!(st_c_json["tiles_pins_rev"].is_null());

        let data_corrupt = app
            .clone()
            .oneshot(with_localhost(
                Request::post(format!("/app/tiles/api/sessions/{sid2}/data"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({"proto":"solstone.journal.tile","v":1,"id":"1","op":"sys.discover"})
                            .to_string(),
                    ))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(data_corrupt.status(), StatusCode::SERVICE_UNAVAILABLE);

        // Restore and delete tile -> store unlinked and pre-remove sid2 PUT fails without resurrecting.
        std::fs::write(&reg_path, saved_reg).unwrap();
        let del = app
            .clone()
            .oneshot(with_localhost(
                Request::delete(format!("/app/tiles/api/tiles/{tile_id}"))
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(del.status(), StatusCode::OK);
        let store_file = tmp.path().join(format!("tiles/stores/{tile_id}.json"));
        assert!(!store_file.exists());
        let post_del_put = app
            .clone()
            .oneshot(with_localhost(
                Request::put(format!("/app/tiles/api/sessions/{sid2}/store/after"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"value": "bad"}).to_string()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(post_del_put.status(), StatusCode::NOT_FOUND);
        assert!(!store_file.exists());

        // Read-only router allows GET /list and returns 405 read_only on POST.
        let ro = crate::read_only_router(tmp.path().to_path_buf(), None, Vec::new());
        let ro_get = ro
            .clone()
            .oneshot(with_localhost(
                Request::get("/app/tiles/api/list")
                    .header(header::HOST, "localhost")
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(ro_get.status(), StatusCode::OK);
        let ro_post = ro
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/sessions/open")
                    .header(header::HOST, "localhost")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"tile_id": tile_id}).to_string()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(ro_post.status(), StatusCode::METHOD_NOT_ALLOWED);

        // Production openRecord resolver routes a live day to a real non-404 Convey page.
        let resolver = super::ConveyRecordOpenResolver;
        let loc = solstone_core_tiles::envelope::RecordOpenResolver::resolve_live(
            &resolver,
            tmp.path(),
            &solstone_core_tiles::TileRecordTarget::Day {
                day: "20261206".into(),
            },
            jiff::Timestamp::now(),
        )
        .unwrap()
        .expect("20261206 resolves");
        let page = app
            .oneshot(Request::get(&loc).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_ne!(
            page.status(),
            StatusCode::NOT_FOUND,
            "resolved path {loc} must not 404"
        );

        // Absent day and missing person return None.
        let missing = solstone_core_tiles::envelope::RecordOpenResolver::resolve_live(
            &resolver,
            tmp.path(),
            &solstone_core_tiles::TileRecordTarget::Day {
                day: "19990101".into(),
            },
            jiff::Timestamp::now(),
        )
        .unwrap();
        assert_eq!(missing, None);
        let _ = super::TilesAppState::new(
            tmp.path().to_path_buf(),
            Arc::new(Mutex::new(PinRevisionCache::new())),
        );
    }

    #[tokio::test]
    async fn tiles_dev_serves_dashboard_assets_shell_entry_and_badges() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("config")).unwrap();
        std::fs::write(
            tmp.path().join("config/journal.json"),
            json!({
                "setup": { "completed_at": 1 },
                "identity": { "name": "Owner", "timezone": "UTC" },
                "providers": { "active": { "provider": "test" } }
            })
            .to_string(),
        )
        .unwrap();
        let app = crate::router(tmp.path().to_path_buf());

        let bare = app
            .clone()
            .oneshot(Request::get("/app/tiles").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert!(
            bare.status().is_redirection(),
            "bare /app/tiles redirects, got {}",
            bare.status()
        );

        let page = app
            .clone()
            .oneshot(Request::get("/app/tiles/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(page.status(), StatusCode::OK);

        let ws = app
            .clone()
            .oneshot(
                Request::get("/app/tiles/workspace")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ws.status(), StatusCode::OK);
        let ws_bytes = to_bytes(ws.into_body(), 1024 * 1024).await.unwrap();
        let ws_html = std::str::from_utf8(&ws_bytes).unwrap();
        assert!(ws_html.contains("<!-- view-contract -->"));
        assert!(ws_html.contains("id=\"tiles-root\""));

        let js = app
            .clone()
            .oneshot(
                Request::get("/app/tiles/static/tiles.js")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(js.status(), StatusCode::OK);

        let shell = app
            .clone()
            .oneshot(Request::get("/api/shell").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(shell.status(), StatusCode::OK);
        let shell_body: Value =
            serde_json::from_slice(&to_bytes(shell.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        let has_tiles = shell_body
            .get("app_names")
            .and_then(Value::as_array)
            .is_some_and(|names| names.iter().any(|n| n == "tiles"))
            || shell_body
                .get("apps")
                .and_then(Value::as_array)
                .is_some_and(|apps| apps.iter().any(|a| a["name"] == "tiles"));
        assert!(has_tiles, "shell payload advertises tiles: {shell_body}");
        assert!(crate::registry::known_app("tiles").is_some());

        let badges = app
            .clone()
            .oneshot(
                Request::get("/api/shell/badges")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(badges.status(), StatusCode::OK);
        let badges_body: Value =
            serde_json::from_slice(&to_bytes(badges.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        assert_eq!(badges_body["tiles"], json!(0));
        let baseline_issues = badges_body["home"]["issues"].clone();

        // Corrupt registry reports 0 without bumping home.issues.
        std::fs::create_dir_all(tmp.path().join("tiles")).unwrap();
        std::fs::write(tmp.path().join("tiles/registry.json"), b"{not json").unwrap();
        let badges_corrupt = app
            .clone()
            .oneshot(
                Request::get("/api/shell/badges")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(badges_corrupt.status(), StatusCode::OK);
        let corrupt_body: Value = serde_json::from_slice(
            &to_bytes(badges_corrupt.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(corrupt_body["tiles"], json!(0));
        assert_eq!(corrupt_body["home"]["issues"], baseline_issues);

        // /app/home/ still serves cleanly.
        let home = app
            .oneshot(Request::get("/app/home/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(home.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn dashboard_lock_change_closes_sessions_and_shows_in_status() {
        let tmp = setup_journal();
        let app = crate::router(tmp.path().to_path_buf());
        let get_json = |uri: String| {
            let app = app.clone();
            async move {
                let resp = app
                    .oneshot(with_localhost(
                        Request::get(uri).body(Body::empty()).unwrap(),
                    ))
                    .await
                    .unwrap();
                let status = resp.status();
                let body: Value =
                    serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap())
                        .unwrap();
                (status, body)
            }
        };

        let (car, _) = make_car("Lock Check", b"<!doctype html><h1>lock</h1>");
        let imp = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/import/file")
                    .header(header::CONTENT_TYPE, "application/vnd.ipld.car")
                    .body(Body::from(car))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(imp.status(), StatusCode::CREATED);
        let imp_json: Value =
            serde_json::from_slice(&to_bytes(imp.into_body(), 1024 * 1024).await.unwrap()).unwrap();
        let tile_id = imp_json["tile"]["tile_id"].as_str().unwrap().to_owned();

        // The descriptor names the origin for the native bar, pinned or not.
        let (code, package) = get_json(format!("/app/tiles/api/tiles/{tile_id}/package")).await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(package["origin"]["kind"], "owner_file");

        let open = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/sessions/open")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({ "tile_id": tile_id }).to_string()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(open.status(), StatusCode::OK);
        let open_json: Value =
            serde_json::from_slice(&to_bytes(open.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        let sid = open_json["session_id"].as_str().unwrap().to_owned();
        let store_uri = format!("/app/tiles/api/sessions/{sid}/store?key=k");

        // Positive control: unlocked, the session reads and status says "off".
        let (code, _) = get_json(store_uri.clone()).await;
        assert_eq!(code, StatusCode::OK);
        let (_, status) = get_json("/api/system/status".into()).await;
        assert_eq!(status["dashboard_lock_revision"], "off");

        // Turn the lock on the way a host CLI would: straight into the config file.
        let revision = "0123456789abcdef0123456789abcdef";
        let config_path = tmp.path().join("config/journal.json");
        let mut config: Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        config["dashboard_lock"] = json!({
            "revision": revision,
            "timeout_seconds": 300,
            "verifier": format!(
                "$argon2id$v=19$m=19456,t=2,p=1${}${}",
                "A".repeat(22),
                "A".repeat(43)
            ),
        });
        std::fs::write(&config_path, config.to_string()).unwrap();

        let (_, status) = get_json("/api/system/status".into()).await;
        assert_eq!(status["dashboard_lock_revision"], revision);
        let (code, body) = get_json(store_uri).await;
        assert_eq!(code, StatusCode::NOT_FOUND);
        assert_eq!(body["reason_code"], "session_not_found");

        // A malformed policy reads as null, never "off": apps treat it as locked.
        config["dashboard_lock"] = Value::Null;
        std::fs::write(&config_path, config.to_string()).unwrap();
        let (_, status) = get_json("/api/system/status".into()).await;
        assert!(status["dashboard_lock_revision"].is_null());
        assert!(
            status["capabilities"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c == "tiles")
        );
    }

    #[tokio::test]
    async fn upload_routes_enforce_six_mib_limit_and_internal_handles_only() {
        use solstone_core_tiles::manifest::{
            InlineManifestInput, InlineResourceInput, encode_car_v1_from_inline,
        };

        const ONE_MIB: usize = 1024 * 1024;
        const FOUR_MIB: u64 = 4 * 1024 * 1024;
        const SIX_MIB: usize = 6 * 1024 * 1024;

        let tmp = setup_journal();
        let app = crate::router(tmp.path().to_path_buf());

        // 6 MiB + 1 B body rejected by DefaultBodyLimit on /import/file.
        let over_import = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/import/file")
                    .header(header::CONTENT_TYPE, "application/vnd.ipld.car")
                    .body(Body::from(vec![0u8; SIX_MIB + 1]))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(over_import.status(), StatusCode::PAYLOAD_TOO_LARGE);

        // Positive twin: valid 4 MiB CAR (4 x 1 MiB distinct blobs) passes /import/file
        // with a hostile upload filename and hostile manifest name.
        let build_4m_car = |name: &str, seed: u8| {
            let mut resources = Vec::new();
            for i in 0..4u8 {
                let path = if i == 0 {
                    "/".to_owned()
                } else {
                    format!("/p{i}.bin")
                };
                let ct = if i == 0 {
                    "text/html"
                } else {
                    "application/octet-stream"
                };
                resources.push(InlineResourceInput {
                    path,
                    content_type: ct.to_owned(),
                    headers: std::collections::BTreeMap::new(),
                    bytes: vec![seed.wrapping_add(i); ONE_MIB],
                });
            }
            encode_car_v1_from_inline(
                InlineManifestInput {
                    name: name.to_owned(),
                    ..Default::default()
                },
                resources,
            )
            .unwrap()
        };

        let (car_v1, pkg_v1) = build_4m_car("../evil %20 name", 0x41);
        assert!(car_v1.len() <= SIX_MIB);
        assert_eq!(pkg_v1.meta.total_bytes, FOUR_MIB);
        let imp = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/import/file?pin=true")
                    .header(header::CONTENT_TYPE, "application/vnd.ipld.car")
                    .header("x-tile-filename", "../../my tile %20 file.tile")
                    .body(Body::from(car_v1))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(imp.status(), StatusCode::CREATED);
        let imp_json: Value =
            serde_json::from_slice(&to_bytes(imp.into_body(), 1024 * 1024).await.unwrap()).unwrap();
        let tile_id = imp_json["tile"]["tile_id"].as_str().unwrap().to_owned();
        let manifest_cid = imp_json["tile"]["active"]["manifest_cid"]
            .as_str()
            .unwrap()
            .to_owned();
        let blob_cid = imp_json["tile"]["active"]["resources"][0]["cid"]
            .as_str()
            .unwrap()
            .to_owned();

        // Write a per-tile store entry so tiles/stores/<tile_id>.json exists on disk too.
        let open = app
            .clone()
            .oneshot(with_localhost(
                Request::post("/app/tiles/api/sessions/open")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({ "tile_id": tile_id }).to_string()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(open.status(), StatusCode::OK);
        let open_json: Value =
            serde_json::from_slice(&to_bytes(open.into_body(), 1024 * 1024).await.unwrap())
                .unwrap();
        let sid = open_json["session_id"].as_str().unwrap();
        let put = app
            .clone()
            .oneshot(with_localhost(
                Request::put(format!("/app/tiles/api/sessions/{sid}/store?key=k"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({ "value": "v" }).to_string()))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(put.status(), StatusCode::OK);

        // Verify on-disk tree under tiles/ contains only internal handles (no user filename/name).
        let mut rel_files = Vec::new();
        let mut stack = vec![tmp.path().join("tiles")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    rel_files.push(
                        path.strip_prefix(tmp.path().join("tiles"))
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        assert!(rel_files.iter().any(|p| p == "registry.json"));
        assert!(
            rel_files
                .iter()
                .any(|p| p == &format!("manifests/{manifest_cid}.cbor"))
        );
        assert!(rel_files.iter().any(|p| p == &format!("blobs/{blob_cid}")));
        assert!(
            rel_files
                .iter()
                .any(|p| p == &format!("stores/{tile_id}.json"))
        );
        for rel in &rel_files {
            assert!(
                !rel.contains("evil") && !rel.contains("my tile") && !rel.contains(".tile"),
                "unexpected user-derived path on disk: {rel}"
            );
        }

        // Synced pins & package descriptors omit filename_hint; blob download uses <cid>.bin.
        let pins = app
            .clone()
            .oneshot(with_localhost(
                Request::get("/app/tiles/api/pins")
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(pins.status(), StatusCode::OK);
        let pins_text = String::from_utf8(
            to_bytes(pins.into_body(), 1024 * 1024)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(!pins_text.contains("filename_hint"));
        assert!(!pins_text.contains("my tile"));

        let pkg_resp = app
            .clone()
            .oneshot(with_localhost(
                Request::get(format!("/app/tiles/api/tiles/{tile_id}/package"))
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(pkg_resp.status(), StatusCode::OK);
        let pkg_text = String::from_utf8(
            to_bytes(pkg_resp.into_body(), 1024 * 1024)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(!pkg_text.contains("filename_hint"));

        let blob_resp = app
            .clone()
            .oneshot(with_localhost(
                Request::get(format!("/app/tiles/api/blobs/{blob_cid}"))
                    .body(Body::empty())
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(blob_resp.status(), StatusCode::OK);
        assert_eq!(
            blob_resp
                .headers()
                .get(header::CONTENT_DISPOSITION)
                .and_then(|v| v.to_str().ok()),
            Some(format!("attachment; filename=\"{blob_cid}.bin\"").as_str())
        );

        // /update/file enforces the exact same 6 MiB body cap and accepts a valid 4 MiB update.
        let over_update = app
            .clone()
            .oneshot(with_localhost(
                Request::post(format!("/app/tiles/api/tiles/{tile_id}/update/file"))
                    .header(header::CONTENT_TYPE, "application/vnd.ipld.car")
                    .body(Body::from(vec![0u8; SIX_MIB + 1]))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(over_update.status(), StatusCode::PAYLOAD_TOO_LARGE);

        let (car_v2, _) = build_4m_car("Updated 4M", 0x51);
        let ok_update = app
            .oneshot(with_localhost(
                Request::post(format!("/app/tiles/api/tiles/{tile_id}/update/file"))
                    .header(header::CONTENT_TYPE, "application/vnd.ipld.car")
                    .body(Body::from(car_v2))
                    .unwrap(),
            ))
            .await
            .unwrap();
        assert_eq!(ok_update.status(), StatusCode::OK);
    }

    async fn response_json(resp: axum::response::Response, expected: StatusCode) -> Value {
        assert_eq!(resp.status(), expected);
        serde_json::from_slice(&to_bytes(resp.into_body(), 1024 * 1024).await.unwrap()).unwrap()
    }

    fn json_keys(value: &Value) -> std::collections::BTreeSet<&str> {
        value
            .as_object()
            .expect("JSON object")
            .keys()
            .map(String::as_str)
            .collect()
    }

    fn synthetic_fetched(
        did: &str,
        rkey: &str,
        handle: &str,
        name: &str,
        html: &[u8],
    ) -> solstone_core_tiles::atproto::FetchedAtprotoTile {
        let (car, _) = make_car(name, html);
        let pkg = solstone_core_tiles::manifest::validate_car_package(&car, 1024 * 1024).unwrap();
        let record_cid = pkg.meta.manifest_cid.clone();
        solstone_core_tiles::atproto::FetchedAtprotoTile {
            canonical_uri: format!("at://{did}/ing.dasl.masl/{rkey}"),
            did: did.to_owned(),
            handle_hint: Some(handle.to_owned()),
            rkey: rkey.to_owned(),
            record_cid,
            package: pkg,
        }
    }

    #[tokio::test]
    async fn owner_update_check_and_file_share_changed_results_and_keep_unchanged_separate() {
        use std::collections::BTreeSet;
        use std::sync::atomic::Ordering;

        let tmp = setup_journal();
        let store = solstone_core_tiles::RegistryStore::new(tmp.path());
        let state = super::TilesAppState::new(
            tmp.path().to_owned(),
            Arc::new(Mutex::new(PinRevisionCache::new())),
        );
        let invalidations = || state.pin_invalidations.load(Ordering::SeqCst);
        let did = "did:plc:abcdefghijklmnopqrstuvwx";
        let localhost = || Some(axum::Extension(AccessBasis::Localhost));

        let seed_online = |rkey: &str, name: &str, html: &[u8], stage: bool| {
            let f = synthetic_fetched(did, rkey, "old.example", name, html);
            let cid = f.package.meta.manifest_cid.clone();
            let origin = solstone_core_tiles::TileOrigin::AtprotoRecord {
                uri: f.canonical_uri,
                did: f.did,
                handle_hint: f.handle_hint,
                rkey: f.rkey,
                record_cid: f.record_cid,
                fetched_at_ms: 1,
            };
            let id = store
                .import_owner_package(f.package, origin, stage, !stage, 1)
                .unwrap()
                .record
                .tile_id;
            (id, cid)
        };
        let seed_file = |name: &str, html: &[u8], stage: bool| {
            let (car, _) = make_car(name, html);
            let pkg =
                solstone_core_tiles::manifest::validate_car_package(&car, 1024 * 1024).unwrap();
            let cid = pkg.meta.manifest_cid.clone();
            let id = store
                .import_owner_package(
                    pkg,
                    solstone_core_tiles::TileOrigin::OwnerFile {
                        filename_hint: Some("f.tile".into()),
                    },
                    stage,
                    !stage,
                    2,
                )
                .unwrap()
                .record
                .tile_id;
            (id, cid, car)
        };

        let (at_installed, at_v1_cid) = seed_online("r1", "Online v1", b"<p>o1</p>", false);
        let (at_suggested, mut at_sug_cid) =
            seed_online("r2", "Sug Online v1", b"<p>os1</p>", true);
        let (file_installed, file_v1_cid, file_v1_car) = seed_file("File v1", b"<p>f1</p>", false);
        let (file_suggested, mut file_sug_cid, _) = seed_file("Sug File v1", b"<p>fs1</p>", true);

        // Access checks (403), read-only guard (405), and non-ATProto guard (409) on real routes.
        let app = crate::router(tmp.path().to_path_buf());
        let ro = crate::read_only_router(tmp.path().to_path_buf(), None, Vec::new());
        for path in [
            format!("/app/tiles/api/tiles/{at_installed}/update/check"),
            format!("/app/tiles/api/tiles/{file_installed}/update/file"),
        ] {
            let no_basis = response_json(
                app.clone()
                    .oneshot(Request::post(&path).body(Body::empty()).unwrap())
                    .await
                    .unwrap(),
                StatusCode::FORBIDDEN,
            )
            .await;
            assert_eq!(no_basis["reason_code"], "forbidden");
            let mut peer = Request::post(&path).body(Body::empty()).unwrap();
            peer.extensions_mut().insert(AccessBasis::PairingPeer {
                carrier: solstone_core_convey_http::identity::Carrier::Direct,
            });
            let peer_resp = response_json(
                app.clone().oneshot(peer).await.unwrap(),
                StatusCode::FORBIDDEN,
            )
            .await;
            assert_eq!(peer_resp["reason_code"], "forbidden");
            let ro_resp = response_json(
                ro.clone()
                    .oneshot(with_localhost(
                        Request::post(&path)
                            .header(header::HOST, "localhost")
                            .body(Body::empty())
                            .unwrap(),
                    ))
                    .await
                    .unwrap(),
                StatusCode::METHOD_NOT_ALLOWED,
            )
            .await;
            assert_eq!(ro_resp["reason_code"], "read_only");
        }
        let wrong_origin = response_json(
            app.oneshot(with_localhost(
                Request::post(format!(
                    "/app/tiles/api/tiles/{file_installed}/update/check"
                ))
                .body(Body::empty())
                .unwrap(),
            ))
            .await
            .unwrap(),
            StatusCode::CONFLICT,
        )
        .await;
        assert_eq!(wrong_origin["reason_code"], "invalid_state");

        type OnlineFetch = Box<
            dyn FnOnce(
                    &str,
                ) -> Result<
                    solstone_core_tiles::atproto::FetchedAtprotoTile,
                    solstone_core_tiles::TileError,
                > + Send,
        >;
        let check_online = |id: &str, status: StatusCode, fetch: OnlineFetch| {
            let state = state.clone();
            let id = id.to_owned();
            async move {
                response_json(
                    super::update_check_with(state, localhost(), None, id, fetch).await,
                    status,
                )
                .await
            }
        };
        let check_file = |id: &str, status: StatusCode, car: Vec<u8>| {
            let state = state.clone();
            let id = id.to_owned();
            async move {
                response_json(
                    super::update_file(
                        axum::extract::State(state),
                        localhost(),
                        None,
                        axum::extract::Path(id),
                        axum::body::Bytes::from(car),
                    )
                    .await,
                    status,
                )
                .await
            }
        };

        // Online unchanged with metadata update: exact URI, pre-lock fetch, no pin invalidation.
        let root_for_lock = tmp.path().to_path_buf();
        let tile_for_lock = at_installed.clone();
        let unchanged_online = check_online(
            &at_installed,
            StatusCode::OK,
            Box::new(move |uri| {
                assert_eq!(uri, format!("at://{did}/ing.dasl.masl/r1"));
                solstone_core_tiles::RegistryStore::new(&root_for_lock)
                    .set_pinned(&tile_for_lock, true, 10)
                    .expect("registry lock must not be held during fetch");
                Ok(synthetic_fetched(
                    did,
                    "r1",
                    "new.example",
                    "Online v1",
                    b"<p>o1</p>",
                ))
            }),
        )
        .await;
        assert_eq!(
            json_keys(&unchanged_online),
            BTreeSet::from(["updated", "already_current", "active_manifest_cid", "tile"])
        );
        assert_eq!(unchanged_online["updated"], false);
        assert_eq!(unchanged_online["already_current"], true);
        assert_eq!(unchanged_online["active_manifest_cid"], at_v1_cid);
        assert_eq!(
            unchanged_online["tile"]["origin"]["handle_hint"],
            "new.example"
        );
        assert_eq!(invalidations(), 0);

        // File unchanged: distinct envelope, no pin invalidation.
        let unchanged_file = check_file(&file_installed, StatusCode::OK, file_v1_car).await;
        assert_eq!(
            json_keys(&unchanged_file),
            BTreeSet::from(["status", "tile_id", "manifest_cid", "tile"])
        );
        assert_eq!(unchanged_file["status"], "unchanged");
        assert_eq!(unchanged_file["tile_id"], file_installed);
        assert_eq!(unchanged_file["manifest_cid"], file_v1_cid);
        assert_eq!(invalidations(), 0);

        // Changed outcomes (Staged + ReplacedSuggested) with cleanup_pending false and true.
        let online_keys = BTreeSet::from(["updated", "status", "tile", "cleanup_pending"]);
        let file_keys = BTreeSet::from(["status", "tile", "cleanup_pending"]);
        let stores_path = tmp.path().join("tiles/stores");
        let mut expected_inv = 0;

        for (block_cleanup, label) in [(false, "v2"), (true, "v3")] {
            if block_cleanup {
                std::fs::write(&stores_path, b"blocked").unwrap();
            }
            for (tile_id, rkey, expected_status, name, html) in [
                (
                    &at_installed,
                    "r1",
                    "pending",
                    format!("Online {label}"),
                    format!("<p>o-{label}</p>"),
                ),
                (
                    &at_suggested,
                    "r2",
                    "suggested",
                    format!("Sug Online {label}"),
                    format!("<p>os-{label}</p>"),
                ),
            ] {
                let next_fetched =
                    synthetic_fetched(did, rkey, "new.example", &name, html.as_bytes());
                let next_cid = next_fetched.package.meta.manifest_cid.clone();
                let body =
                    check_online(tile_id, StatusCode::OK, Box::new(move |_| Ok(next_fetched)))
                        .await;
                expected_inv += 1;
                assert_eq!(json_keys(&body), online_keys);
                assert_eq!(body["updated"], true);
                assert_eq!(body["status"], expected_status);
                assert_eq!(body["cleanup_pending"], block_cleanup);
                if expected_status == "pending" {
                    assert_eq!(body["tile"]["pending"]["package"]["manifest_cid"], next_cid);
                } else {
                    assert!(body["tile"].get("pending").is_none());
                    assert_ne!(next_cid, at_sug_cid);
                    assert_eq!(body["tile"]["active"]["manifest_cid"], next_cid);
                    at_sug_cid = next_cid;
                }
                assert_eq!(invalidations(), expected_inv);
            }
            for (tile_id, expected_status, name, html) in [
                (
                    &file_installed,
                    "pending",
                    format!("File {label}"),
                    format!("<p>f-{label}</p>"),
                ),
                (
                    &file_suggested,
                    "suggested",
                    format!("Sug File {label}"),
                    format!("<p>fs-{label}</p>"),
                ),
            ] {
                let (car, _) = make_car(&name, html.as_bytes());
                let next_cid =
                    solstone_core_tiles::manifest::validate_car_package(&car, 1024 * 1024)
                        .unwrap()
                        .meta
                        .manifest_cid;
                let body = check_file(tile_id, StatusCode::OK, car).await;
                expected_inv += 1;
                assert_eq!(json_keys(&body), file_keys);
                assert_eq!(body["status"], expected_status);
                assert_eq!(body["cleanup_pending"], block_cleanup);
                if expected_status == "pending" {
                    assert_eq!(body["tile"]["pending"]["package"]["manifest_cid"], next_cid);
                } else {
                    assert!(body["tile"].get("pending").is_none());
                    assert_ne!(next_cid, file_sug_cid);
                    assert_eq!(body["tile"]["active"]["manifest_cid"], next_cid);
                    file_sug_cid = next_cid;
                }
                assert_eq!(invalidations(), expected_inv);
            }
            if block_cleanup {
                std::fs::remove_file(&stores_path).unwrap();
            }
        }

        // Error mapping and registry lock refusal leave pin invalidation untouched.
        let fetch_err = check_online(
            &at_installed,
            StatusCode::BAD_GATEWAY,
            Box::new(|_| {
                Err(solstone_core_tiles::TileError::new(
                    solstone_core_tiles::TileReasonCode::PdsFetchFailed,
                    "upstream offline",
                ))
            }),
        )
        .await;
        assert_eq!(fetch_err["reason_code"], "pds_fetch_failed");

        let dup_online = check_online(
            &at_installed,
            StatusCode::CONFLICT,
            Box::new(move |_| {
                Ok(synthetic_fetched(
                    did,
                    "r1",
                    "new.example",
                    "File v1",
                    b"<p>f1</p>",
                ))
            }),
        )
        .await;
        assert_eq!(dup_online["reason_code"], "duplicate_tile");
        assert_eq!(dup_online["meta"]["existing_tile_id"], file_installed);

        let bad_car = check_file(&file_installed, StatusCode::BAD_REQUEST, b"bad".to_vec()).await;
        assert_eq!(bad_car["reason_code"], "invalid_car");

        let (dup_car, _) = make_car("Online v1", b"<p>o1</p>");
        let dup_file = check_file(&file_installed, StatusCode::CONFLICT, dup_car).await;
        assert_eq!(dup_file["reason_code"], "duplicate_tile");
        assert_eq!(dup_file["meta"]["existing_tile_id"], at_installed);

        let lock_path = tmp.path().join("tiles/registry.json.lock");
        let _ = std::fs::remove_file(&lock_path);
        std::fs::create_dir(&lock_path).unwrap();
        let locked_online = check_online(
            &at_installed,
            StatusCode::SERVICE_UNAVAILABLE,
            Box::new(move |_| {
                Ok(synthetic_fetched(
                    did,
                    "r1",
                    "new.example",
                    "Lock",
                    b"<p>l1</p>",
                ))
            }),
        )
        .await;
        assert_eq!(locked_online["reason_code"], "store_unavailable");
        let (lock_car, _) = make_car("Lock File", b"<p>l2</p>");
        let locked_file =
            check_file(&file_installed, StatusCode::SERVICE_UNAVAILABLE, lock_car).await;
        assert_eq!(locked_file["reason_code"], "store_unavailable");
        std::fs::remove_dir(&lock_path).unwrap();
        assert_eq!(invalidations(), expected_inv);
    }

    #[tokio::test]
    async fn owner_update_session_survives_staging_and_dismissal_until_matching_approval() {
        let did = "did:plc:abcdefghijklmnopqrstuvwx";
        let localhost = || Some(axum::Extension(AccessBasis::Localhost));
        for is_online in [true, false] {
            let tmp = setup_journal();
            let store = solstone_core_tiles::RegistryStore::new(tmp.path());
            let state = super::TilesAppState::new(
                tmp.path().to_owned(),
                Arc::new(Mutex::new(PinRevisionCache::new())),
            );
            let (v1_car, _) = make_car("Sess v1", b"<p>s1</p>");
            let v1_pkg =
                solstone_core_tiles::manifest::validate_car_package(&v1_car, 1024 * 1024).unwrap();
            let v1_cid = v1_pkg.meta.manifest_cid.clone();
            let origin = if is_online {
                solstone_core_tiles::TileOrigin::AtprotoRecord {
                    uri: format!("at://{did}/ing.dasl.masl/s1"),
                    did: did.to_owned(),
                    handle_hint: Some("sess.example".into()),
                    rkey: "s1".into(),
                    record_cid: v1_cid.clone(),
                    fetched_at_ms: 1,
                }
            } else {
                solstone_core_tiles::TileOrigin::OwnerFile {
                    filename_hint: None,
                }
            };
            let tile_id = store
                .import_owner_package(v1_pkg, origin, false, true, 1)
                .unwrap()
                .record
                .tile_id;

            let open_session = || {
                let state = state.clone();
                let tile_id = tile_id.clone();
                async move {
                    response_json(
                        super::session_open(
                            axum::extract::State(state),
                            localhost(),
                            None,
                            axum::body::Bytes::from(json!({ "tile_id": tile_id }).to_string()),
                        )
                        .await,
                        StatusCode::OK,
                    )
                    .await["session_id"]
                        .as_str()
                        .unwrap()
                        .to_owned()
                }
            };
            let read_key = |sid: String, expected: StatusCode| {
                let state = state.clone();
                async move {
                    response_json(
                        super::store_get_or_list(
                            axum::extract::State(state),
                            localhost(),
                            None,
                            axum::extract::Path(sid),
                            axum::extract::Query(super::StoreQuery {
                                key: Some("prefs/k".into()),
                                prefix: None,
                            }),
                        )
                        .await,
                        expected,
                    )
                    .await
                }
            };
            let stage_v2 = || {
                let state = state.clone();
                let tile_id = tile_id.clone();
                async move {
                    let resp = if is_online {
                        super::update_check_with(state, localhost(), None, tile_id, move |_| {
                            Ok(synthetic_fetched(
                                did,
                                "s1",
                                "sess.example",
                                "Sess v2",
                                b"<p>s2</p>",
                            ))
                        })
                        .await
                    } else {
                        let (v2_car, _) = make_car("Sess v2", b"<p>s2</p>");
                        super::update_file(
                            axum::extract::State(state),
                            localhost(),
                            None,
                            axum::extract::Path(tile_id),
                            axum::body::Bytes::from(v2_car),
                        )
                        .await
                    };
                    response_json(resp, StatusCode::OK).await
                }
            };

            let sid = open_session().await;
            let _ = response_json(
                super::store_put_query(
                    axum::extract::State(state.clone()),
                    localhost(),
                    None,
                    axum::extract::Path(sid.clone()),
                    axum::extract::Query(super::StoreQuery {
                        key: Some("prefs/k".into()),
                        prefix: None,
                    }),
                    axum::body::Bytes::from(json!({ "value": "kept" }).to_string()),
                )
                .await,
                StatusCode::OK,
            )
            .await;

            // Stage v2 -> active session survives.
            let v2_cid = stage_v2().await["tile"]["pending"]["package"]["manifest_cid"]
                .as_str()
                .unwrap()
                .to_owned();
            assert_eq!(read_key(sid.clone(), StatusCode::OK).await["value"], "kept");

            // Dismiss v2 -> active session still survives.
            let _ = response_json(
                super::update_dismiss(
                    axum::extract::State(state.clone()),
                    localhost(),
                    None,
                    axum::extract::Path(tile_id.clone()),
                    axum::body::Bytes::from(json!({ "manifest_cid": v2_cid }).to_string()),
                )
                .await,
                StatusCode::OK,
            )
            .await;
            assert!(store.get_tile(&tile_id).unwrap().pending.is_none());
            assert_eq!(read_key(sid.clone(), StatusCode::OK).await["value"], "kept");

            // Re-stage v2 -> stale approval fails and active session survives.
            let _ = stage_v2().await;
            let stale = response_json(
                super::update_approve(
                    axum::extract::State(state.clone()),
                    localhost(),
                    None,
                    axum::extract::Path(tile_id.clone()),
                    axum::body::Bytes::from(json!({ "manifest_cid": v1_cid }).to_string()),
                )
                .await,
                StatusCode::CONFLICT,
            )
            .await;
            assert_eq!(stale["reason_code"], "invalid_state");
            assert_eq!(read_key(sid.clone(), StatusCode::OK).await["value"], "kept");

            // Matching approval activates v2, revokes old session, and preserves KV.
            let approved = response_json(
                super::update_approve(
                    axum::extract::State(state.clone()),
                    localhost(),
                    None,
                    axum::extract::Path(tile_id.clone()),
                    axum::body::Bytes::from(json!({ "manifest_cid": v2_cid }).to_string()),
                )
                .await,
                StatusCode::OK,
            )
            .await;
            assert_eq!(approved["tile"]["active"]["manifest_cid"], v2_cid);
            assert_eq!(
                read_key(sid, StatusCode::NOT_FOUND).await["reason_code"],
                "session_not_found"
            );
            assert_eq!(
                read_key(open_session().await, StatusCode::OK).await["value"],
                "kept"
            );
        }
    }
}
