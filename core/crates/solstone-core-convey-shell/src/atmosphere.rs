// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, Request},
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_journal_cli::Atmosphere;
use solstone_core_journal_io::JournalRoot;
use solstone_core_thinking::confidential::OperationRegistry;
use std::{
    path::Path,
    sync::{Arc, Mutex},
};

type Control = Arc<Mutex<Atmosphere>>;

pub(super) fn router(root: &Path, read_only: bool, operations: Arc<OperationRegistry>) -> Router {
    let owner = Arc::new(Mutex::new(Atmosphere::default()));
    let hooks = if !read_only && let Ok(bound) = JournalRoot::open(root) {
        let bound = Arc::new(bound);
        let pause = Arc::downgrade(&owner);
        let resume = pause.clone();
        let resume_root = bound.clone();
        let hooks = crate::recovery_drain::register_recovery_hooks(
            &format!("atmosphere-{:p}", Arc::as_ptr(&owner)),
            bound.clone(),
            move |_| {
                if let Some(c) = pause.upgrade() {
                    c.lock()
                        .map_err(|_| "PDS control unavailable")?
                        .drain()
                        .map_err(|_| "PDS drain failed")?;
                }
                Ok(())
            },
            move |_| {
                if let Some(c) = resume.upgrade() {
                    c.lock()
                        .map_err(|_| "PDS control unavailable")?
                        .resume(resume_root.clone())
                        .map_err(|_| "PDS resume failed")?;
                }
                Ok(())
            },
        );
        if root.join("pds/instance.json").is_file()
            && let Ok(mut control) = owner.lock()
            && control.resume(bound).is_err()
        {
            log::warn!("Atmosphere resume failed");
        }
        Some(Arc::new(hooks))
    } else {
        None
    };
    let read_only = read_only || hooks.is_none();
    let controls = if read_only {
        Router::new()
    } else {
        Router::new()
            .route("/app/atmosphere/api/action", post(action))
            .route_layer(middleware::from_fn(host_only))
            .merge(crate::agents_enable::router("/app/atmosphere", operations))
            .layer(Extension(hooks))
            .layer(Extension(owner))
            .layer(DefaultBodyLimit::max(16384))
    };
    Router::new()
        .route(
            "/app/atmosphere/",
            get(|| async { crate::asset_response("/static/shell.html") }),
        )
        .route(
            "/app/atmosphere/workspace",
            get(|| async { crate::asset_response("/app/atmosphere/workspace") }),
        )
        .route("/app/atmosphere/api/state", get(state))
        .route("/app/atmosphere/api/dns", get(dns))
        .layer(Extension(ReadOnly(read_only)))
        .merge(controls)
        .layer(middleware::map_response(no_store))
}

#[derive(Clone, Copy)]
struct ReadOnly(bool);

async fn no_store(mut response: Response) -> Response {
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("private, no-store"),
    );
    response
}

pub(super) fn protect_backup_routes(routes: Router) -> Router {
    routes.route_layer(middleware::from_fn(|req: Request, next: Next| async move {
        match req.uri().path() {
            "/app/backup/keys/generate"
            | "/app/backup/recovery-key/reveal"
            | "/app/backup/confirm"
            | "/app/backup/recovery-key/rotate"
            | "/app/backup/restore-hosted/key" => host_only(req, next).await,
            _ => next.run(req).await,
        }
    }))
}

pub(super) async fn host_only(req: Request, next: Next) -> Response {
    if !matches!(
        req.extensions().get::<AccessBasis>(),
        Some(AccessBasis::Localhost)
    ) {
        return refused(StatusCode::FORBIDDEN, "host_required");
    }
    next.run(req).await
}

fn refused(status: StatusCode, code: &str) -> Response {
    (status, Json(json!({"reason_code":code,"success":false}))).into_response()
}

fn result(answer: Result<std::io::Result<Value>, tokio::task::JoinError>) -> Response {
    match answer {
        Ok(Ok(value)) => Json(value).into_response(),
        Ok(Err(e)) => {
            let message = e.to_string();
            let code = match message.as_str() {
                "taken" | "reserved" | "declined_by_policy" | "policy_declined" | "retired"
                | "parked" | "unavailable" => "unavailable",
                "needs_subscription"
                | "review_unavailable"
                | "review_unconfirmed"
                | "invalid_name"
                | "invalid_domain"
                | "dns_conflict"
                | "dns_pending"
                | "dns_unavailable"
                | "outside_wrong_listener"
                | "outside_wrong_certificate"
                | "outside_unreachable"
                | "invalid_tunnel_host"
                | "invalid_port"
                | "identity_pending"
                | "different_pds"
                | "confirm_journal_recovery_key"
                | "rate_limited"
                | "attempt_expired"
                | "stale"
                | "invalid_email"
                | "invalid_token"
                | "address_mismatch"
                | "endpoint_pending"
                | "endpoint_unavailable"
                | "password_required"
                | "start_pending"
                | "services_unreachable"
                | "identity_unavailable"
                | "stop_pds_first"
                | "pause_first"
                | "busy" => message.as_str(),
                _ => "action_failed",
            };
            refused(StatusCode::CONFLICT, code)
        }
        Err(_) => refused(StatusCode::INTERNAL_SERVER_ERROR, "action_failed"),
    }
}

async fn state(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(ReadOnly(read_only)): Extension<ReadOnly>,
    basis: Option<Extension<AccessBasis>>,
) -> Response {
    let host = match basis {
        Some(Extension(AccessBasis::Localhost)) => !read_only,
        Some(Extension(AccessBasis::LinkedDevice { .. })) => false,
        _ => return refused(StatusCode::FORBIDDEN, "host_required"),
    };
    result(
        tokio::task::spawn_blocking(move || {
            let mut state = Atmosphere::state(&root, host)?;
            if host {
                let config = crate::service_handoffs::ServiceHandoffs::new(root, None)
                    .config()
                    .map_err(|_| std::io::Error::other("invalid_config"))?;
                state["shared"] = config
                    .config
                    .as_ref()
                    .is_some_and(|c| {
                        c.get("solstone_me").is_some_and(|s| s["approved"] == true)
                            || c.get("mcp_endpoint").is_some_and(|s| s["enabled"] == true)
                    })
                    .into();
            }
            Ok(state)
        })
        .await,
    )
}

async fn dns(
    Extension(root): Extension<Arc<JournalRoot>>,
    basis: Option<Extension<AccessBasis>>,
) -> Response {
    if !matches!(
        basis,
        Some(Extension(
            AccessBasis::Localhost | AccessBasis::LinkedDevice { .. }
        ))
    ) {
        return refused(StatusCode::FORBIDDEN, "host_required");
    }
    result(tokio::task::spawn_blocking(move || Atmosphere::verify_dns(&root)).await)
}

async fn action(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(owner): Extension<Control>,
    Json(request): Json<Value>,
) -> Response {
    result(
        tokio::task::spawn_blocking(move || {
            owner
                .try_lock()
                .map_err(|_| std::io::Error::other("busy"))?
                .submit(root, &request)
        })
        .await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
    use tower::ServiceExt;

    #[tokio::test]
    async fn localhost_can_see_setup_without_revealing_key_material() {
        let dir = tempfile::tempdir().unwrap();
        let root = Arc::new(JournalRoot::open(dir.path()).unwrap());
        let cfg = dir.path().join("config");
        std::fs::create_dir_all(&cfg).unwrap();
        let key = "A".repeat(64);
        std::fs::write(cfg.join("journal.json"),json!({"backup":{"enabled":false,"confirmed_recovery_key":true,"recovery_key":key},"solstone_me":{"approved":true}}).to_string()).unwrap();
        let routes = router(dir.path(), false, Arc::new(OperationRegistry::default()))
            .layer(Extension(root))
            .layer(Extension(AccessBasis::Localhost));
        let response = routes
            .oneshot(
                Request::builder()
                    .uri("/app/atmosphere/api/state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(body["viewer_host"], true);
        assert_eq!(body["confirmed"], true);
        assert_eq!(body["shared"], true);
        assert!(!body.to_string().contains(&key));
        assert!(!dir.path().join("pds").exists());
    }

    #[tokio::test]
    async fn linked_devices_get_status_without_controls() {
        let dir = tempfile::tempdir().unwrap();
        let root = Arc::new(JournalRoot::open(dir.path()).unwrap());
        let linked = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(format!("sha256:{}", "a".repeat(64)).as_str()).unwrap(),
            leaf_spki: vec![],
        };
        let operations = Arc::new(OperationRegistry::default());
        let (id, _) = operations
            .start_operation("sme", "sme_enable", None)
            .unwrap();
        operations
            .publish_portal_url("sme", id, "https://example.org/?nonce=secret".into())
            .unwrap();
        let routes = router(dir.path(), false, operations.clone())
            .merge(crate::agents_enable::router("/app/agents", operations))
            .merge(protect_backup_routes(solstone_core_backup_web::routes(
                dir.path().to_owned(),
            )))
            .layer(Extension(root))
            .layer(Extension(linked));
        for path in [
            "keys/generate",
            "recovery-key/reveal",
            "confirm",
            "recovery-key/rotate",
            "restore-hosted/key",
        ] {
            let r = Request::builder()
                .method("POST")
                .uri(format!("/app/backup/{path}"))
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                routes.clone().oneshot(r).await.unwrap().status(),
                StatusCode::FORBIDDEN,
                "{path}"
            );
        }
        for method in ["GET", "POST"] {
            let r = Request::builder()
                .method(method)
                .uri("/app/agents/api/enable")
                .body(Body::empty())
                .unwrap();
            assert_eq!(
                routes.clone().oneshot(r).await.unwrap().status(),
                StatusCode::FORBIDDEN
            );
        }
        for (method, path) in [
            ("POST", "action"),
            ("POST", "enable"),
            ("GET", "enable"),
            ("GET", "state"),
        ] {
            let req = Request::builder()
                .method(method)
                .uri(format!("/app/atmosphere/api/{path}"))
                .body(Body::empty())
                .unwrap();
            let res = routes.clone().oneshot(req).await.unwrap();
            if path == "state" {
                assert_eq!(res.status(), StatusCode::OK);
                let body: Value = serde_json::from_slice(
                    &axum::body::to_bytes(res.into_body(), 4096).await.unwrap(),
                )
                .unwrap();
                assert_eq!(body["viewer_host"], false);
                assert!(body.get("confirmed").is_none());
            } else {
                assert_eq!(res.status(), StatusCode::FORBIDDEN);
            }
        }
    }
}
