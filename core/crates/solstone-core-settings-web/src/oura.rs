// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, Weak};
use std::time::{Duration, Instant};

use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_import::{
    oura_connect::{OuraApp, OuraAuthorization, disconnect_oura},
    oura_http::{connection_status, read_sync_attention},
};

pub const OURA_AVAILABLE: bool = !cfg!(any(target_os = "ios", target_os = "android"));

const TTL: Duration = Duration::from_secs(300);

struct Pending {
    owner: Option<String>,
    redirect_uri: String,
    started: Instant,
    authorization: OuraAuthorization,
    _lifetime: tokio::sync::oneshot::Sender<()>,
}

type PendingSlot = Arc<Mutex<Option<Pending>>>;
type WeakPendingSlot = Weak<Mutex<Option<Pending>>>;
type PendingRegistry = Mutex<HashMap<PathBuf, Vec<WeakPendingSlot>>>;
static LIVE_SLOTS: LazyLock<PendingRegistry> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn register_slot(root: &std::path::Path, slot: &PendingSlot) {
    let key = crate::root_key(root);
    if let Ok(mut map) = LIVE_SLOTS.lock() {
        let entry = map.entry(key).or_default();
        entry.retain(|w| w.strong_count() > 0);
        entry.push(Arc::downgrade(slot));
    }
}

fn has_live_pending(root: &std::path::Path) -> bool {
    let key = crate::root_key(root);
    let slots: Vec<PendingSlot> = {
        let Ok(mut map) = LIVE_SLOTS.lock() else {
            return false;
        };
        let Some(list) = map.get_mut(&key) else {
            return false;
        };
        list.retain(|w| w.strong_count() > 0);
        list.iter().filter_map(Weak::upgrade).collect()
    };
    for slot in slots {
        if let Ok(guard) = slot.lock()
            && guard
                .as_ref()
                .is_some_and(|pending| pending.started.elapsed() < TTL)
        {
            return true;
        }
    }
    false
}

#[derive(Clone)]
struct Service {
    root: PathBuf,
    pending: PendingSlot,
}

pub fn needs_attention(root: &std::path::Path) -> bool {
    OURA_AVAILABLE && disk_catalog_status(root).state == crate::CatalogSyncState::Attention
}

fn disk_catalog_status(root: &std::path::Path) -> crate::CatalogSyncStatus {
    match connection_status(root) {
        Ok((_, true)) => match read_sync_attention(root) {
            Ok(Some(code)) => crate::CatalogSyncStatus {
                state: crate::CatalogSyncState::Attention,
                attention_code: Some(code),
            },
            Ok(None) => crate::CatalogSyncStatus {
                state: crate::CatalogSyncState::Connected,
                attention_code: None,
            },
            Err(_) => crate::CatalogSyncStatus {
                state: crate::CatalogSyncState::Attention,
                attention_code: Some("storage".to_owned()),
            },
        },
        Ok(_) => crate::CatalogSyncStatus {
            state: crate::CatalogSyncState::Available,
            attention_code: None,
        },
        // A temporarily locked OS key store is transient (matching email sign-in handling).
        Err(error) if error.stage() == "sign_in_unavailable" => crate::CatalogSyncStatus {
            state: crate::CatalogSyncState::Connected,
            attention_code: None,
        },
        Err(error) if error.stage() == "sign_in_storage" => crate::CatalogSyncStatus {
            state: crate::CatalogSyncState::Attention,
            attention_code: Some("storage".to_owned()),
        },
        Err(_) => crate::CatalogSyncStatus {
            state: crate::CatalogSyncState::Available,
            attention_code: None,
        },
    }
}

pub fn catalog_status(root: &std::path::Path) -> crate::CatalogSyncStatus {
    let base = disk_catalog_status(root);
    if base.state != crate::CatalogSyncState::Attention && has_live_pending(root) {
        return crate::CatalogSyncStatus {
            state: crate::CatalogSyncState::SettingUp,
            attention_code: None,
        };
    }
    base
}

pub(super) fn routes(root: PathBuf) -> Router {
    if !OURA_AVAILABLE {
        return Router::new();
    }
    let pending: PendingSlot = Arc::default();
    register_slot(&root, &pending);
    Router::new()
        .route("/app/settings/api/oura", get(status).delete(disconnect))
        .route("/app/settings/api/oura/sign-in", post(start))
        .route(
            "/app/settings/api/oura/sign-in/{id}",
            post(finish).delete(cancel),
        )
        .layer(DefaultBodyLimit::max(16 * 1024))
        .with_state(Service { root, pending })
}

type Error = (StatusCode, &'static str);
type ResultBody = Result<Value, Error>;

fn owner(basis: AccessBasis) -> Result<Option<String>, Error> {
    match basis {
        AccessBasis::Localhost => Ok(None),
        AccessBasis::LinkedDevice { cid, .. } => Ok(Some(cid.as_str().to_owned())),
        AccessBasis::PairingPeer { .. } => Err((StatusCode::FORBIDDEN, "owner_required")),
    }
}

async fn run(work: impl FnOnce() -> ResultBody + Send + 'static) -> Response {
    let result = tokio::task::spawn_blocking(work)
        .await
        .unwrap_or(Err(storage()));
    let (status, body) = match result {
        Ok(value) => (StatusCode::OK, value),
        Err((status, code)) => (status, json!({"error":code})),
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}

fn storage() -> Error {
    (StatusCode::SERVICE_UNAVAILABLE, "storage")
}

async fn status(
    State(service): State<Service>,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    run(move || {
        let caller = owner(basis)?;
        let pending_setup = {
            let slot = service.pending.lock().map_err(|_| storage())?;
            slot.as_ref()
                .filter(|p| p.started.elapsed() < TTL && p.owner == caller)
                .map(|p| {
                    json!({
                        "attemptId": p.authorization.id(),
                        "authorizeUrl": p.authorization.authorize_url(),
                        "expectedState": p.authorization.expected_state(),
                        "redirectUri": p.redirect_uri,
                    })
                })
        };
        let mut body = match connection_status(&service.root) {
            Ok((has_app, connected)) => {
                let attention_code = if connected {
                    read_sync_attention(&service.root).map_err(|_| storage())?
                } else {
                    None
                };
                json!({
                    "has_app": has_app,
                    "connected": connected,
                    "attention_code": attention_code,
                })
            }
            Err(error) if error.stage() == "sign_in_unavailable" => json!({
                "has_app": true,
                "connected": true,
                "attention_code": Value::Null,
            }),
            Err(_) => return Err(storage()),
        };
        if let Some(pending) = pending_setup
            && let Some(obj) = body.as_object_mut()
        {
            obj.insert("pending_setup".into(), pending);
        }
        Ok(body)
    })
    .await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    redirect_uri: String,
    app: Option<App>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct App {
    client_id: String,
    client_secret: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Finish {
    callback_url: String,
}

async fn start(
    State(service): State<Service>,
    Extension(basis): Extension<AccessBasis>,
    Json(input): Json<Start>,
) -> Response {
    run(move || {
        let owner = owner(basis)?;
        let mut slot = service.pending.lock().map_err(|_| storage())?;
        if slot
            .as_ref()
            .is_some_and(|pending| pending.started.elapsed() < TTL && pending.owner != owner)
        {
            return Err((StatusCode::CONFLICT, "busy"));
        }
        let app = input.app.map(|app| OuraApp {
            client_id: app.client_id,
            client_secret: app.client_secret,
        });
        let authorization = OuraAuthorization::begin(&service.root, app, &input.redirect_uri)
            .map_err(|error| (StatusCode::BAD_REQUEST, error.stage()))?;
        let response = json!({
            "attemptId": authorization.id(),
            "authorizeUrl": authorization.authorize_url(),
            "expectedState": authorization.expected_state(),
            "redirectUri": input.redirect_uri,
            "timeoutSeconds": TTL.as_secs(),
        });
        let cleanup = Arc::downgrade(&service.pending);
        let (lifetime, ended) = tokio::sync::oneshot::channel();
        *slot = Some(Pending {
            owner,
            redirect_uri: input.redirect_uri,
            started: Instant::now(),
            authorization,
            _lifetime: lifetime,
        });
        // Start expiry in the same operation that publishes the attempt, including
        // when the owner disconnects before receiving the start response.
        tokio::spawn(async move {
            if tokio::time::timeout(TTL, ended).await.is_ok() {
                return;
            }
            if let Some(cleanup) = cleanup.upgrade() {
                let _ = tokio::task::spawn_blocking(move || {
                    if let Ok(mut slot) = cleanup.lock()
                        && slot
                            .as_ref()
                            .is_some_and(|pending| pending.started.elapsed() >= TTL)
                    {
                        *slot = None;
                    }
                })
                .await;
            }
        });
        Ok(response)
    })
    .await
}

fn current<'a>(
    slot: &'a Option<Pending>,
    basis: AccessBasis,
    id: &str,
) -> Result<&'a Pending, Error> {
    let owner = owner(basis)?;
    slot.as_ref()
        .filter(|p| p.started.elapsed() < TTL && p.owner == owner && p.authorization.id() == id)
        .ok_or((StatusCode::NOT_FOUND, "attempt_gone"))
}

async fn finish(
    State(service): State<Service>,
    Extension(basis): Extension<AccessBasis>,
    Path(id): Path<String>,
    Json(input): Json<Finish>,
) -> Response {
    run(move || {
        let (pending, result) = {
            let mut slot = service.pending.lock().map_err(|_| storage())?;
            let pending = current(&slot, basis, &id)?;
            let result = pending
                .authorization
                .callback_code(&input.callback_url)
                .ok_or((StatusCode::BAD_REQUEST, "invalid_callback"))?;
            let pending = slot.take().ok_or((StatusCode::NOT_FOUND, "attempt_gone"))?;
            (pending, result)
        };
        let code = result.map_err(|e| (StatusCode::BAD_REQUEST, e.stage()))?;
        pending
            .authorization
            .finish(code)
            .map_err(|e| (StatusCode::BAD_GATEWAY, e.stage()))?;
        Ok(json!({"connected":true}))
    })
    .await
}

async fn cancel(
    State(service): State<Service>,
    Extension(basis): Extension<AccessBasis>,
    Path(id): Path<String>,
) -> Response {
    run(move || {
        let mut slot = service.pending.lock().map_err(|_| storage())?;
        current(&slot, basis, &id)?;
        *slot = None;
        Ok(json!({}))
    })
    .await
}

async fn disconnect(
    State(service): State<Service>,
    Extension(basis): Extension<AccessBasis>,
) -> Response {
    run(move || {
        owner(basis)?;
        {
            let mut slot = service.pending.lock().map_err(|_| storage())?;
            *slot = None;
        }
        disconnect_oura(&service.root).map_err(|_| storage())?;
        Ok(json!({"connected":false}))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Method, Request},
    };
    use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
    use solstone_core_import::oura_connect::CALLBACK_URL;
    use tower::ServiceExt;

    fn device(letter: &str) -> AccessBasis {
        let cid = format!("sha256:{}", letter.repeat(64));
        AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
            leaf_spki: vec![],
        }
    }

    async fn call(
        router: &Router,
        who: AccessBasis,
        method: Method,
        path: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .extension(who)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = router.clone().oneshot(req).await.unwrap();
        let status = response.status();
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let body = to_bytes(response.into_body(), 32 * 1024).await.unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }

    #[tokio::test]
    async fn only_the_initiating_device_can_consume_an_attempt() {
        let tmp = tempfile::tempdir().unwrap();
        let router = routes(tmp.path().to_owned());
        let base = "/app/settings/api/oura/sign-in";
        let start = json!({"redirect_uri":CALLBACK_URL, "app":{"client_id":"sample", "client_secret":"sample-secret"}});
        let (status, attempt) = call(&router, device("a"), Method::POST, base, start.clone()).await;
        assert_eq!(status, StatusCode::OK);
        assert!(!attempt.to_string().contains("sample-secret"));
        let id = attempt["attemptId"].as_str().unwrap();
        let path = format!("{base}/{id}");
        let denied = json!({"callback_url":format!("{CALLBACK_URL}?error=access_denied&state={}", attempt["expectedState"].as_str().unwrap())});
        assert_eq!(
            call(&router, device("b"), Method::POST, base, start.clone())
                .await
                .0,
            StatusCode::CONFLICT
        );
        assert_eq!(
            call(&router, device("b"), Method::DELETE, &path, Value::Null)
                .await
                .0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            call(&router, device("b"), Method::POST, &path, denied.clone())
                .await
                .0,
            StatusCode::NOT_FOUND
        );
        let stray = json!({"callback_url":format!("{CALLBACK_URL}?code=sample&state=wrong")});
        assert_eq!(
            call(&router, device("a"), Method::POST, &path, stray)
                .await
                .1["error"],
            "invalid_callback"
        );
        assert_eq!(
            call(&router, device("a"), Method::POST, &path, denied.clone())
                .await
                .1["error"],
            "authorization_declined"
        );
        assert_eq!(
            call(&router, device("a"), Method::POST, &path, denied)
                .await
                .0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            call(&router, device("b"), Method::POST, base, start)
                .await
                .0,
            StatusCode::OK
        );
        assert!(
            !tmp.path()
                .join(solstone_core_import::oura_http::SIGN_IN)
                .exists()
        );
    }

    #[tokio::test]
    async fn fresh_journal_stays_available_and_persisted_sync_attention_surfaces_and_clears() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();

        // Fresh journal with no config/journal.json stays calm Available (never alarms).
        assert_eq!(
            catalog_status(root).state,
            crate::CatalogSyncState::Available
        );
        assert!(!needs_attention(root));

        // Connected Oura with persisted `auth` attention surfaces in catalog, badges, and API.
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&json!({
                "oura": {
                    "client_id": "sample",
                    "tokens": {
                        "access_token": "tok-a",
                        "refresh_token": "tok-r"
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            catalog_status(root).state,
            crate::CatalogSyncState::Connected
        );
        assert!(!needs_attention(root));

        solstone_core_import::oura_http::record_sync_attention(root, "auth");
        let attn = catalog_status(root);
        assert_eq!(attn.state, crate::CatalogSyncState::Attention);
        assert_eq!(attn.attention_code.as_deref(), Some("auth"));
        assert_eq!(needs_attention(root), OURA_AVAILABLE);

        let router = routes(root.to_owned());
        let (code, body) = call(
            &router,
            AccessBasis::Localhost,
            Method::GET,
            "/app/settings/api/oura",
            Value::Null,
        )
        .await;
        if OURA_AVAILABLE {
            assert_eq!(code, StatusCode::OK);
            assert_eq!(body["connected"], true);
            assert_eq!(body["attention_code"], "auth");
        }

        // Clearing attention (as on successful sync or reconnect) restores calm Connected.
        solstone_core_import::oura_http::clear_sync_attention(root);
        assert_eq!(
            catalog_status(root).state,
            crate::CatalogSyncState::Connected
        );
        assert!(!needs_attention(root));

        // Corrupt `.oura-sync-state.json` surfaces storage attention instead of silent green.
        std::fs::create_dir_all(root.join("imports")).unwrap();
        std::fs::write(
            root.join(solstone_core_import::oura_http::SYNC_STATE),
            b"{corrupt",
        )
        .unwrap();
        let corrupt = catalog_status(root);
        assert_eq!(corrupt.state, crate::CatalogSyncState::Attention);
        assert_eq!(corrupt.attention_code.as_deref(), Some("storage"));

        // Unreadable `config/oura-sign-in.json` (I/O error -> `sign_in_storage`) surfaces storage attention + 503.
        let bad_signin = tempfile::tempdir().unwrap();
        let bad_root = bad_signin.path();
        std::fs::create_dir_all(bad_root.join("config")).unwrap();
        std::fs::write(
            bad_root.join("config/journal.json"),
            serde_json::to_vec(&json!({ "oura": { "client_id": "sample" } })).unwrap(),
        )
        .unwrap();
        std::fs::create_dir_all(bad_root.join(solstone_core_import::oura_http::SIGN_IN)).unwrap();
        let bad_cat = catalog_status(bad_root);
        assert_eq!(bad_cat.state, crate::CatalogSyncState::Attention);
        assert_eq!(bad_cat.attention_code.as_deref(), Some("storage"));
        let bad_router = routes(bad_root.to_owned());
        let (bad_code, bad_body) = call(
            &bad_router,
            AccessBasis::Localhost,
            Method::GET,
            "/app/settings/api/oura",
            Value::Null,
        )
        .await;
        if OURA_AVAILABLE {
            assert_eq!(bad_code, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(bad_body["error"], "storage");
        }
    }

    #[tokio::test]
    async fn same_owner_restart_avoids_self_lockout_and_pending_setup_is_owner_scoped_and_secret_free()
     {
        if !OURA_AVAILABLE {
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let router = routes(tmp.path().to_owned());
        let base = "/app/settings/api/oura/sign-in";
        let start = json!({
            "redirect_uri": CALLBACK_URL,
            "app": { "client_id": "oura-client-1", "client_secret": "oura-secret-never-echo" }
        });

        let (st1, att1) = call(&router, device("a"), Method::POST, base, start.clone()).await;
        assert_eq!(st1, StatusCode::OK);
        let id1 = att1["attemptId"].as_str().unwrap().to_owned();

        // Zero credential files written before finish; catalog surfaces SettingUp.
        assert!(
            !tmp.path()
                .join(solstone_core_import::oura_http::SIGN_IN)
                .exists()
        );
        assert_eq!(
            catalog_status(tmp.path()).state,
            crate::CatalogSyncState::SettingUp
        );

        // Owner A sees secret-free pending_setup; Owner B does not and still gets 409 busy on start.
        let (st_get_a, body_a) = call(
            &router,
            device("a"),
            Method::GET,
            "/app/settings/api/oura",
            Value::Null,
        )
        .await;
        assert_eq!(st_get_a, StatusCode::OK);
        assert!(!body_a.to_string().contains("oura-secret-never-echo"));
        assert_eq!(body_a["pending_setup"]["attemptId"], id1);
        assert_eq!(body_a["pending_setup"]["redirectUri"], CALLBACK_URL);

        let (st_get_b, body_b) = call(
            &router,
            device("b"),
            Method::GET,
            "/app/settings/api/oura",
            Value::Null,
        )
        .await;
        assert_eq!(st_get_b, StatusCode::OK);
        assert!(body_b.get("pending_setup").is_none());

        assert_eq!(
            call(&router, device("b"), Method::POST, base, start.clone())
                .await
                .0,
            StatusCode::CONFLICT
        );

        // Same owner restarting replaces their own attempt cleanly with 200 OK (no 5-minute 409 self-lockout).
        let (st2, att2) = call(&router, device("a"), Method::POST, base, start).await;
        assert_eq!(st2, StatusCode::OK);
        let id2 = att2["attemptId"].as_str().unwrap().to_owned();
        assert_ne!(id2, id1);

        // Explicit cancel clears pending_setup and restores catalog to Available.
        let (st_del, _) = call(
            &router,
            device("a"),
            Method::DELETE,
            &format!("{base}/{id2}"),
            Value::Null,
        )
        .await;
        assert_eq!(st_del, StatusCode::OK);
        assert_eq!(
            catalog_status(tmp.path()).state,
            crate::CatalogSyncState::Available
        );
    }
}
