// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Settings routes for official Plaud MCP OAuth sign-in, status, manual sync, and disconnect.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    Extension,
    body::Bytes,
    extract::Path as AxumPath,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value, json};
use solstone_core_callosum::{
    CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
};
use solstone_core_convey_http::{identity::AccessBasis, window_catalog::text};
use solstone_core_import::plaud::{
    self, PlaudAttemptLookupError, PlaudAttemptState, PlaudBeginError, PlaudSignInOutcome,
};

use crate::{
    SourceSyncDelegate,
    http::json_response,
    request_body::{JsonBody, json_body},
};

/// A Plaud sync this server requested via Callosum is still running.
static SYNCING: AtomicBool = AtomicBool::new(false);

/// Fast non-blocking attention check used by `/api/shell/badges`.
#[must_use]
pub fn needs_attention(root: &Path) -> bool {
    plaud::needs_attention(root)
}

/// Fast O(1) lock-free read-only catalog summary used by `/app/sources/api/catalog`.
#[must_use]
pub fn catalog_status(root: &Path) -> crate::CatalogSyncStatus {
    let (connected, enabled, attention_code) = plaud::catalog_summary(root);
    let state = if attention_code.is_some() {
        crate::CatalogSyncState::Attention
    } else if plaud::has_active_attempt(root) {
        crate::CatalogSyncState::SettingUp
    } else if connected && !enabled {
        crate::CatalogSyncState::Paused
    } else if connected {
        crate::CatalogSyncState::Connected
    } else {
        crate::CatalogSyncState::Available
    };
    crate::CatalogSyncStatus {
        state,
        attention_code,
    }
}

fn owner_for(basis: AccessBasis) -> Option<Option<String>> {
    match basis {
        AccessBasis::Localhost => Some(None),
        AccessBasis::LinkedDevice { cid, .. } => Some(Some(cid.as_str().to_owned())),
        AccessBasis::PairingPeer { .. } => None,
    }
}

fn owner_required_response(locale: &str) -> Response {
    error_response(
        StatusCode::FORBIDDEN,
        "owner_required",
        text(locale, "journal.window.settings.plaud.response.busy"),
    )
}

const LOOPBACK_SIGNIN_TIMEOUT: Duration = Duration::from_secs(plaud::ATTEMPT_EXPIRATION_SECS);
const PASTE_SIGNIN_TIMEOUT: Duration = Duration::from_secs(30);
const BUS_CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const SYNC_WATCH_MAX_DURATION: Duration = Duration::from_secs(35 * 60);

fn attention_text(locale: &str, code: &str) -> String {
    let id = match code {
        "sign_in_store_unavailable" => "journal.window.signin.store.unavailable",
        "auth" => "journal.window.settings.plaud.response.auth",
        "credentials_unreadable" => "journal.window.settings.plaud.response.credentials.unreadable",
        "audio_not_ready" => "journal.window.settings.plaud.response.audio.not.ready",
        "download" => "journal.window.settings.plaud.response.download",
        "storage" | "sync" => "journal.window.settings.plaud.response.storage",
        _ => "journal.window.settings.plaud.response.unavailable",
    };
    text(locale, id)
}

fn outcome_text(locale: &str, outcome: PlaudSignInOutcome) -> String {
    let id = match outcome {
        PlaudSignInOutcome::Denied => "journal.window.settings.plaud.response.signin.denied",
        PlaudSignInOutcome::CallbackInvalid => {
            "journal.window.settings.plaud.response.callback.invalid"
        }
        PlaudSignInOutcome::Expired => "journal.window.settings.plaud.response.attempt.expired",
        PlaudSignInOutcome::Cancelled => "journal.window.settings.plaud.signin.cancelled",
        PlaudSignInOutcome::Busy => "journal.window.settings.plaud.response.busy",
        PlaudSignInOutcome::KeyringLocked => "journal.window.signin.store.locked",
        PlaudSignInOutcome::StoreUnavailable => "journal.window.signin.store.unavailable",
        PlaudSignInOutcome::Storage => "journal.window.settings.plaud.response.storage",
        PlaudSignInOutcome::ExchangeFailed | PlaudSignInOutcome::SignedIn => {
            "journal.window.settings.plaud.signin.failed"
        }
    };
    text(locale, id)
}

fn error_response(status: StatusCode, code: &str, message: String) -> Response {
    (
        status,
        axum::Json(json!({ "error": message, "code": code })),
    )
        .into_response()
}

pub async fn get(locale: &str, root: PathBuf, basis: AccessBasis) -> Response {
    let Some(owner) = owner_for(basis) else {
        return owner_required_response(locale);
    };
    let syncing_in_process = SYNCING.load(Ordering::SeqCst);
    let pending_root = root.clone();
    let Ok((status, pending_setup)) = tokio::task::spawn_blocking(move || {
        let status = plaud::status(&root, syncing_in_process);
        let pending = plaud::active_pending_for(&pending_root, owner.as_deref());
        (status, pending)
    })
    .await
    else {
        return error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            text(locale, "journal.window.settings.plaud.load.failed"),
        );
    };
    let attention = status
        .attention_code
        .as_deref()
        .map(|code| attention_text(locale, code));
    let mut payload = json!({
        "connected": status.connected,
        "account_label": status.account_label,
        "enabled": status.enabled,
        "syncing": status.syncing,
        "recordings": status.recordings,
        "last_sync": status.last_sync,
        "last_added": status.last_added,
        "attention": attention,
        "attention_code": status.attention_code,
    });
    if let Some(pending) = pending_setup
        && let Some(obj) = payload.as_object_mut()
    {
        obj.insert("pending_setup".to_owned(), json!(pending));
    }
    json_response(payload)
}

pub async fn begin_sign_in(
    locale: &str,
    root: PathBuf,
    basis: AccessBasis,
    body: Bytes,
) -> Response {
    let Some(owner) = owner_for(basis) else {
        return owner_required_response(locale);
    };
    let redirect_uri = if body.is_empty() {
        None
    } else {
        match json_body(body) {
            JsonBody::Value(Value::Object(map)) => map
                .get("redirect_uri")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|uri| !uri.is_empty())
                .map(str::to_owned),
            JsonBody::Missing => None,
            _ => {
                return error_response(
                    StatusCode::BAD_REQUEST,
                    "invalid_redirect_uri",
                    text(
                        locale,
                        "journal.window.settings.plaud.response.callback.invalid",
                    ),
                );
            }
        }
    };

    let begin_root = root.clone();
    let attempt = match tokio::task::spawn_blocking(move || {
        plaud::begin_sign_in_for(&begin_root, owner.as_deref(), redirect_uri.as_deref())
    })
    .await
    {
        Ok(Ok(attempt)) => attempt,
        Ok(Err(PlaudBeginError::InvalidRedirectUri)) => {
            return error_response(
                StatusCode::BAD_REQUEST,
                "invalid_redirect_uri",
                text(
                    locale,
                    "journal.window.settings.plaud.response.callback.invalid",
                ),
            );
        }
        Ok(Err(PlaudBeginError::Busy)) => {
            return error_response(
                StatusCode::CONFLICT,
                "busy",
                text(locale, "journal.window.settings.plaud.response.busy"),
            );
        }
        Ok(Err(err)) => {
            log::warn!("Plaud sign-in begin failed: {err}");
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "signin_unavailable",
                text(
                    locale,
                    "journal.window.settings.plaud.response.signin.unavailable",
                ),
            );
        }
        Err(_) => {
            return error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "signin_unavailable",
                text(
                    locale,
                    "journal.window.settings.plaud.response.signin.unavailable",
                ),
            );
        }
    };

    if attempt.listener.is_some() {
        let bg_attempt = attempt.clone();
        let bg_root = root;
        let copy = plaud::CallbackCopy {
            success: text(locale, "journal.window.oauth.callback.success"),
            failure: text(locale, "journal.window.oauth.callback.failure"),
        };
        std::thread::spawn(move || {
            let _ = plaud::finish_sign_in_with_copy(
                &bg_root,
                &bg_attempt,
                None,
                LOOPBACK_SIGNIN_TIMEOUT,
                &copy,
            );
        });
    }

    json_response(json!({
        "attempt_id": attempt.attempt_id,
        "authorize_url": attempt.authorize_url,
        "expected_state": attempt.expected_state,
        "redirect_uri": attempt.redirect_uri,
    }))
}

pub async fn sign_in_status(
    locale: &str,
    root: PathBuf,
    basis: AccessBasis,
    AxumPath(attempt_id): AxumPath<String>,
) -> Response {
    let Some(owner) = owner_for(basis) else {
        return owner_required_response(locale);
    };
    let status = match plaud::attempt_status_for(&root, owner.as_deref(), &attempt_id) {
        Ok(status) => status,
        Err(PlaudAttemptLookupError::OwnerMismatch) => {
            return error_response(
                StatusCode::FORBIDDEN,
                "attempt_owner_mismatch",
                text(locale, "journal.window.settings.plaud.response.busy"),
            );
        }
        Err(PlaudAttemptLookupError::Outcome(outcome)) => {
            return error_response(
                StatusCode::GONE,
                outcome.as_str(),
                outcome_text(locale, outcome),
            );
        }
    };
    let error = match (status.state, status.reason) {
        (PlaudAttemptState::Failed | PlaudAttemptState::Expired, Some(outcome)) => {
            Some(outcome_text(locale, outcome))
        }
        _ => None,
    };
    json_response(json!({
        "state": status.state,
        "reason": status.reason,
        "account_label": status.account_label,
        "error": error,
    }))
}

pub async fn finish_sign_in(
    locale: &str,
    root: PathBuf,
    basis: AccessBasis,
    AxumPath(attempt_id): AxumPath<String>,
    body: Bytes,
) -> Response {
    let Some(owner) = owner_for(basis) else {
        return owner_required_response(locale);
    };
    let JsonBody::Value(Value::Object(map)) = json_body(body) else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "callback_invalid",
            text(
                locale,
                "journal.window.settings.plaud.response.callback.invalid",
            ),
        );
    };
    let Some(callback_url) = map
        .get("callback_url")
        .or_else(|| map.get("redirect_url"))
        .or_else(|| map.get("url"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|uri| !uri.is_empty())
        .map(str::to_owned)
    else {
        return error_response(
            StatusCode::BAD_REQUEST,
            "callback_invalid",
            text(
                locale,
                "journal.window.settings.plaud.response.callback.invalid",
            ),
        );
    };

    let attempt = match plaud::active_attempt_named_for(&root, owner.as_deref(), &attempt_id) {
        Ok(attempt) => attempt,
        Err(PlaudAttemptLookupError::OwnerMismatch) => {
            return error_response(
                StatusCode::FORBIDDEN,
                "attempt_owner_mismatch",
                text(locale, "journal.window.settings.plaud.response.busy"),
            );
        }
        Err(PlaudAttemptLookupError::Outcome(outcome)) => {
            let status = match outcome {
                PlaudSignInOutcome::Expired | PlaudSignInOutcome::Cancelled => StatusCode::GONE,
                _ => StatusCode::BAD_REQUEST,
            };
            return error_response(status, outcome.as_str(), outcome_text(locale, outcome));
        }
    };

    match tokio::task::spawn_blocking(move || {
        plaud::finish_sign_in(&root, &attempt, Some(&callback_url), PASTE_SIGNIN_TIMEOUT)
    })
    .await
    {
        Ok(Ok(finished)) => json_response(json!({
            "success": true,
            "reason": finished.outcome.as_str(),
            "account_label": finished.account_label,
        })),
        Ok(Err(outcome)) => {
            let status = match outcome {
                PlaudSignInOutcome::Expired | PlaudSignInOutcome::Cancelled => StatusCode::GONE,
                PlaudSignInOutcome::Busy => StatusCode::CONFLICT,
                PlaudSignInOutcome::Storage => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::BAD_REQUEST,
            };
            error_response(status, outcome.as_str(), outcome_text(locale, outcome))
        }
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            text(locale, "journal.window.settings.plaud.response.storage"),
        ),
    }
}

pub async fn cancel_sign_in(locale: &str, root: PathBuf, basis: AccessBasis) -> Response {
    let Some(owner) = owner_for(basis) else {
        return owner_required_response(locale);
    };
    match plaud::cancel_active_attempt_for(&root, owner.as_deref()) {
        Ok(_) => json_response(json!({ "success": true })),
        Err(PlaudAttemptLookupError::OwnerMismatch) => error_response(
            StatusCode::FORBIDDEN,
            "attempt_owner_mismatch",
            text(locale, "journal.window.settings.plaud.response.busy"),
        ),
        Err(PlaudAttemptLookupError::Outcome(outcome)) => error_response(
            StatusCode::GONE,
            outcome.as_str(),
            outcome_text(locale, outcome),
        ),
    }
}

pub async fn disconnect(locale: &str, root: PathBuf, basis: AccessBasis) -> Response {
    if owner_for(basis).is_none() {
        return owner_required_response(locale);
    }
    match tokio::task::spawn_blocking(move || plaud::disconnect(&root)).await {
        Ok(Ok(result)) => json_response(json!({
            "success": true,
            "revoked": result.revoked,
        })),
        Ok(Err(err)) => {
            log::warn!("Plaud disconnect failed: {err}");
            error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "storage",
                text(locale, "journal.window.settings.plaud.disconnect.failed"),
            )
        }
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            text(locale, "journal.window.settings.plaud.disconnect.failed"),
        ),
    }
}

pub async fn sync_now(
    locale: &str,
    root: PathBuf,
    basis: AccessBasis,
    delegate: Option<Extension<SourceSyncDelegate>>,
) -> Response {
    if owner_for(basis).is_none() {
        return owner_required_response(locale);
    }
    let check_root = root.clone();
    let Ok((connected, locked, store)) = tokio::task::spawn_blocking(move || {
        (
            plaud::is_connected(&check_root),
            plaud::is_sync_locked(&check_root),
            solstone_core_sign_in_custody::require_key_store(&check_root),
        )
    })
    .await
    else {
        return error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "storage",
            text(locale, "journal.window.settings.plaud.response.storage"),
        );
    };

    if !connected {
        return error_response(
            StatusCode::BAD_REQUEST,
            "not_connected",
            text(
                locale,
                "journal.window.settings.plaud.response.not.connected",
            ),
        );
    }
    if let Err(outage) = store {
        let code = match outage {
            solstone_core_sign_in_custody::StoreOutage::Locked => PlaudSignInOutcome::KeyringLocked,
            solstone_core_sign_in_custody::StoreOutage::Unavailable => {
                PlaudSignInOutcome::StoreUnavailable
            }
        };
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            code.as_str(),
            outcome_text(locale, code),
        );
    }
    if SYNCING.load(Ordering::SeqCst) || locked {
        return error_response(
            StatusCode::BAD_REQUEST,
            "busy",
            text(locale, "journal.window.settings.plaud.response.busy"),
        );
    }

    if let Some(Extension(delegate)) = delegate {
        return delegate.trigger_plaud_sync().await;
    }

    start_desktop_sync(locale, &root).await
}

struct SyncingGuard;

impl Drop for SyncingGuard {
    fn drop(&mut self) {
        SYNCING.store(false, Ordering::SeqCst);
    }
}

async fn start_desktop_sync(locale: &str, root: &Path) -> Response {
    let socket = root.join("health").join("callosum.sock");
    let mut connection = CallosumSocketConnection::new(socket, Map::new());
    connection.start();
    let connected = tokio::time::timeout(BUS_CONNECT_TIMEOUT, async {
        loop {
            match connection.next_event().await {
                Some(CallosumReceiveEvent::Continuity {
                    phase: CallosumConnectionPhase::Connected,
                    ..
                }) => return true,
                Some(CallosumReceiveEvent::Continuity {
                    phase:
                        CallosumConnectionPhase::Unavailable { .. }
                        | CallosumConnectionPhase::Stopped { .. },
                    ..
                })
                | None => return false,
                Some(_) => {}
            }
        }
    })
    .await;

    if !matches!(connected, Ok(true)) {
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            text(locale, "journal.window.settings.plaud.check.failed"),
        );
    }

    if SYNCING.swap(true, Ordering::SeqCst) {
        return error_response(
            StatusCode::BAD_REQUEST,
            "busy",
            text(locale, "journal.window.settings.plaud.response.busy"),
        );
    }
    let guard = SyncingGuard;

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let task_ref = format!("plaud-sync-{stamp}");
    let mut fields = Map::new();
    fields.insert("ref".to_owned(), Value::String(task_ref.clone()));
    fields.insert(
        "cmd".to_owned(),
        json!([
            "solstone", "journal", "importer", "--sync", "plaud", "--save"
        ]),
    );
    fields.insert("queue_if_active_cmd_differs".to_owned(), Value::Bool(true));

    if !connection.emit("supervisor", "request", fields) {
        drop(guard);
        return error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            text(locale, "journal.window.settings.plaud.check.failed"),
        );
    }

    tokio::spawn(async move {
        let _guard = guard;
        let _ = tokio::time::timeout(SYNC_WATCH_MAX_DURATION, async move {
            loop {
                match connection.next_event().await {
                    Some(CallosumReceiveEvent::Envelope { envelope, .. })
                        if envelope.tract == "supervisor"
                            && envelope.event == "stopped"
                            && envelope.extra.get("ref").and_then(Value::as_str)
                                == Some(task_ref.as_str()) =>
                    {
                        break;
                    }
                    Some(CallosumReceiveEvent::Continuity {
                        phase: CallosumConnectionPhase::Stopped { .. },
                        ..
                    })
                    | None => break,
                    _ => {}
                }
            }
        })
        .await;
    });

    json_response(json!({ "success": true }))
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use solstone_core_callosum::CallosumSocketServer;
    use solstone_core_oauth::store::{
        OAuthCredentialDoc, OAuthTokens, now_unix_secs, save_credential_file,
    };
    use tower::ServiceExt;

    fn seed_connected_plaud(root: &Path) {
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(root.join("config/journal.json"), "{}").unwrap();
        let mut doc = OAuthCredentialDoc::new(&plaud::service_id(), "https://mcp.plaud.ai/token");
        doc.account_label = Some("Alex Rivera".to_owned());
        doc.registration = Some(solstone_core_oauth::store::ClientRegistration {
            client_id: "plaud-test-client".to_owned(),
            client_secret: None,
            mode: solstone_core_oauth::registration::RegistrationMode::Dcr,
            client_refused: false,
        });
        doc.tokens = Some(OAuthTokens {
            access_token: "secret-access-token-must-not-leak".to_owned(),
            refresh_token: Some("secret-refresh-token-must-not-leak".to_owned()),
            token_type: "Bearer".to_owned(),
            expires_at: Some(now_unix_secs() + 3600),
            scopes: Vec::new(),
        });
        save_credential_file(root, &plaud::service_id(), &doc).unwrap();
    }

    #[tokio::test]
    async fn status_masks_tokens_disconnect_keeps_recordings_and_invalid_redirect_is_refused() {
        let root = tempfile::tempdir().unwrap();
        seed_connected_plaud(root.path());
        std::fs::create_dir_all(root.path().join("imports")).unwrap();
        std::fs::write(
            root.path().join("imports/plaud.json"),
            r#"{"backend":"plaud","last_sync":"2026-11-22T00:00:00Z","last_added":"2026-11-21T23:00:00Z","files":{"of_1":{"status":"imported"}}}"#,
        )
        .unwrap();
        std::fs::write(
            root.path().join("config/schedules.json"),
            r#"{"sync:plaud":{"cmd":["solstone","journal","importer","--sync","plaud","--save"],"every":"hourly","enabled":true}}"#,
        )
        .unwrap();

        let router =
            crate::routes(root.path().to_path_buf()).layer(Extension(AccessBasis::Localhost));
        let response = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/plaud")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let raw = String::from_utf8_lossy(&body);
        assert!(!raw.contains("secret-access-token-must-not-leak"));
        assert!(!raw.contains("secret-refresh-token-must-not-leak"));
        let status: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(status["connected"], true);
        assert_eq!(status["account_label"], "Alex Rivera");
        assert_eq!(status["enabled"], true);
        assert_eq!(status["recordings"], 1);
        assert_eq!(status["last_sync"], "2026-11-22T00:00:00Z");
        assert_eq!(status["last_added"], "2026-11-21T23:00:00Z");

        // Fail-closed broker redirect validation.
        let bad_redirect = router
            .clone()
            .oneshot(
                Request::post("/app/settings/api/plaud/sign-in")
                    .body(Body::from(r#"{"redirect_uri":"https://evil.example/cb"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_redirect.status(), StatusCode::BAD_REQUEST);

        // Unknown sign-in attempt returns expired.
        let unknown = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/plaud/sign-in/no-such-attempt")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unknown.status(), StatusCode::OK);
        let unknown_body: Value =
            serde_json::from_slice(&to_bytes(unknown.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(unknown_body["state"], "expired");

        // Disconnect clears tokens & schedule, keeps imported recordings.
        let disc = router
            .clone()
            .oneshot(
                Request::delete("/app/settings/api/plaud")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(disc.status(), StatusCode::OK);

        let after = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/plaud")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let after_body: Value =
            serde_json::from_slice(&to_bytes(after.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(after_body["connected"], false);
        assert_eq!(after_body["enabled"], false);
        assert_eq!(after_body["recordings"], 1);

        // Manual sync refused when disconnected.
        let sync_refused = router
            .clone()
            .oneshot(
                Request::post("/app/settings/api/plaud/sync")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(sync_refused.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn manual_sync_dispatches_via_callosum_and_tracks_syncing_until_stopped() {
        let root = tempfile::tempdir().unwrap();
        seed_connected_plaud(root.path());
        std::fs::create_dir_all(root.path().join("health")).unwrap();
        let sock = root.path().join("health").join("callosum.sock");
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(sock.clone());
        let server = CallosumSocketServer::bind(sock.clone()).await.unwrap();
        let mut supervisor = CallosumSocketConnection::new(sock, Map::new());
        supervisor.start();
        while !matches!(
            supervisor.next_event().await,
            Some(CallosumReceiveEvent::Continuity {
                phase: CallosumConnectionPhase::Connected,
                ..
            })
        ) {}

        let router =
            crate::routes(root.path().to_path_buf()).layer(Extension(AccessBasis::Localhost));
        let response = router
            .clone()
            .oneshot(
                Request::post("/app/settings/api/plaud/sync")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(SYNCING.load(Ordering::SeqCst));

        let request_env = loop {
            let msg = supervisor.next_message().await.unwrap();
            if msg.tract == "supervisor" && msg.event == "request" {
                break msg;
            }
        };
        assert_eq!(
            request_env.extra["cmd"],
            json!([
                "solstone", "journal", "importer", "--sync", "plaud", "--save"
            ])
        );
        let task_ref = request_env.extra["ref"].as_str().unwrap().to_owned();

        // Emit stopped so the background watcher clears SYNCING.
        let mut stopped = Map::new();
        stopped.insert("ref".to_owned(), Value::String(task_ref));
        stopped.insert("exit_code".to_owned(), Value::from(0));
        assert!(supervisor.emit("supervisor", "stopped", stopped));

        let cleared = tokio::time::timeout(Duration::from_secs(5), async {
            while SYNCING.load(Ordering::SeqCst) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
        assert!(cleared.is_ok(), "SYNCING cleared after supervisor/stopped");
        server.stop().await;
    }

    #[tokio::test]
    async fn plaud_routes_reject_pairing_peer_and_isolate_pending_setup_by_owner() {
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
        use solstone_core_oauth::ssrf::{
            HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError,
        };

        struct StubOAuthHttp;
        impl OAuthHttpClient for StubOAuthHttp {
            fn send(&self, req: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
                if req.url == plaud::PLAUD_MCP_URL {
                    return Ok(HttpResponse {
                        status: 401,
                        headers: vec![(
                            "www-authenticate".into(),
                            r#"Bearer resource_metadata="https://mcp.plaud.ai/.well-known/oauth-protected-resource""#.into(),
                        )],
                        body: Vec::new(),
                    });
                }
                if req
                    .url
                    .starts_with("https://mcp.plaud.ai/.well-known/oauth-protected-resource")
                {
                    return Ok(HttpResponse {
                        status: 200,
                        headers: vec![("content-type".into(), "application/json".into())],
                        body: json!({
                            "resource": plaud::PLAUD_MCP_URL,
                            "authorization_servers": ["https://auth.plaud.ai"]
                        })
                        .to_string()
                        .into_bytes(),
                    });
                }
                if req.url == "https://auth.plaud.ai/.well-known/oauth-authorization-server" {
                    return Ok(HttpResponse {
                        status: 200,
                        headers: vec![("content-type".into(), "application/json".into())],
                        body: json!({
                            "issuer": "https://auth.plaud.ai",
                            "authorization_endpoint": "https://auth.plaud.ai/authorize",
                            "token_endpoint": "https://auth.plaud.ai/token",
                            "registration_endpoint": "https://auth.plaud.ai/register",
                            "response_types_supported": ["code"],
                            "code_challenge_methods_supported": ["S256"]
                        })
                        .to_string()
                        .into_bytes(),
                    });
                }
                Ok(HttpResponse {
                    status: 201,
                    headers: vec![("content-type".into(), "application/json".into())],
                    body: json!({ "client_id": "plaud-web-test" })
                        .to_string()
                        .into_bytes(),
                })
            }
        }

        let root = tempfile::tempdir().unwrap();
        let router = crate::routes(root.path().to_path_buf());
        let pairing = AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        };
        let cid_a = format!("sha256:{}", "a".repeat(64));
        let cid_b = format!("sha256:{}", "b".repeat(64));
        let owner_a = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid_a.as_str()).unwrap(),
            leaf_spki: vec![],
        };
        let owner_b = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid_b.as_str()).unwrap(),
            leaf_spki: vec![],
        };

        // PairingPeer receives 403 Forbidden on all Plaud routes.
        for req in [
            Request::get("/app/settings/api/plaud")
                .extension(pairing.clone())
                .body(Body::empty())
                .unwrap(),
            Request::post("/app/settings/api/plaud/sign-in")
                .extension(pairing.clone())
                .body(Body::empty())
                .unwrap(),
            Request::delete("/app/settings/api/plaud/sign-in")
                .extension(pairing.clone())
                .body(Body::empty())
                .unwrap(),
            Request::get("/app/settings/api/plaud/sign-in/att-1")
                .extension(pairing.clone())
                .body(Body::empty())
                .unwrap(),
            Request::post("/app/settings/api/plaud/sign-in/att-1/finish")
                .extension(pairing.clone())
                .body(Body::from(
                    r#"{"callback_url":"solstone://oauth/callback?code=c&state=s"}"#,
                ))
                .unwrap(),
            Request::delete("/app/settings/api/plaud")
                .extension(pairing.clone())
                .body(Body::empty())
                .unwrap(),
            Request::post("/app/settings/api/plaud/sync")
                .extension(pairing)
                .body(Body::empty())
                .unwrap(),
        ] {
            let resp = router.clone().oneshot(req).await.unwrap();
            assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        }

        // Seed an in-memory attempt for Owner A; verify catalog SettingUp + owner isolation + zero secrets on disk/wire.
        let att = plaud::begin_sign_in_with_for(
            root.path(),
            Some(cid_a.as_str()),
            &StubOAuthHttp,
            plaud::PLAUD_MCP_URL,
            Some("solstone://oauth/callback"),
        )
        .unwrap();
        assert!(!root.path().join("config").exists());
        assert_eq!(
            catalog_status(root.path()).state,
            crate::CatalogSyncState::SettingUp
        );

        let resp_a = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/plaud")
                    .extension(owner_a.clone())
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp_a.status(), StatusCode::OK);
        let bytes_a = to_bytes(resp_a.into_body(), usize::MAX).await.unwrap();
        let raw_a = String::from_utf8_lossy(&bytes_a);
        assert!(!raw_a.contains(&att.code_verifier));
        let json_a: Value = serde_json::from_slice(&bytes_a).unwrap();
        assert_eq!(json_a["pending_setup"]["attempt_id"], att.attempt_id);
        assert_eq!(json_a["pending_setup"]["mode"], "paste");

        // Owner B does not see pending_setup and receives 403 on status, finish, and cancel.
        let resp_b = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/plaud")
                    .extension(owner_b.clone())
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let json_b: Value =
            serde_json::from_slice(&to_bytes(resp_b.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert!(json_b.get("pending_setup").is_none());

        let status_b = router
            .clone()
            .oneshot(
                Request::get(format!(
                    "/app/settings/api/plaud/sign-in/{}",
                    att.attempt_id
                ))
                .extension(owner_b.clone())
                .body(Body::empty())
                .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(status_b.status(), StatusCode::FORBIDDEN);

        let cancel_b = router
            .clone()
            .oneshot(
                Request::delete("/app/settings/api/plaud/sign-in")
                    .extension(owner_b)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cancel_b.status(), StatusCode::FORBIDDEN);
        assert_eq!(
            catalog_status(root.path()).state,
            crate::CatalogSyncState::SettingUp
        );

        // Owner A explicit cancel clears pending_setup and restores catalog to Available.
        let cancel_a = router
            .clone()
            .oneshot(
                Request::delete("/app/settings/api/plaud/sign-in")
                    .extension(owner_a)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cancel_a.status(), StatusCode::OK);
        assert_eq!(
            catalog_status(root.path()).state,
            crate::CatalogSyncState::Available
        );
    }
}
