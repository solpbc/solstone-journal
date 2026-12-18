// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Default-build dark-switch proof: without `tiles-dev`, Convey mounts zero
//! `/app/tiles/api/*` routes (`404`) and omits `"tiles"`, `"tiles_pins_rev"` and
//! `"dashboard_lock_revision"` from `GET /api/system/status`.

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn default_build_serves_no_tile_routes_or_status_fields() {
    let dir = tempfile::tempdir().expect("journal");
    std::fs::create_dir_all(dir.path().join("config")).unwrap();
    std::fs::write(
        dir.path().join("config/journal.json"),
        json!({
            "setup": { "completed_at": 1 },
            "identity": { "name": "Owner", "timezone": "UTC" },
            "providers": { "active": { "provider": "test" } }
        })
        .to_string(),
    )
    .unwrap();
    let app = crate::router(dir.path().to_path_buf());

    for (method, uri) in [
        ("GET", "/app/tiles"),
        ("GET", "/app/tiles/"),
        ("GET", "/app/tiles/workspace"),
        ("GET", "/app/tiles/static/tiles.js"),
        ("GET", "/app/tiles/api/list"),
        ("GET", "/app/tiles/api/pins"),
        ("GET", "/app/tiles/api/tiles/tl_000000000000000000000001"),
        ("POST", "/app/tiles/api/import/file"),
        ("POST", "/app/tiles/api/import/atproto"),
        ("POST", "/app/tiles/api/offers/gib"),
        (
            "POST",
            "/app/tiles/api/tiles/tl_000000000000000000000001/approve",
        ),
        (
            "POST",
            "/app/tiles/api/tiles/tl_000000000000000000000001/dismiss",
        ),
        (
            "PUT",
            "/app/tiles/api/tiles/tl_000000000000000000000001/pin",
        ),
        (
            "POST",
            "/app/tiles/api/tiles/tl_000000000000000000000001/update/check",
        ),
        (
            "POST",
            "/app/tiles/api/tiles/tl_000000000000000000000001/update/file",
        ),
        (
            "POST",
            "/app/tiles/api/tiles/tl_000000000000000000000001/update/approve",
        ),
        (
            "POST",
            "/app/tiles/api/tiles/tl_000000000000000000000001/update/dismiss",
        ),
        ("DELETE", "/app/tiles/api/tiles/tl_000000000000000000000001"),
        (
            "GET",
            "/app/tiles/api/tiles/tl_000000000000000000000001/package",
        ),
        (
            "GET",
            "/app/tiles/api/manifests/bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4",
        ),
        (
            "GET",
            "/app/tiles/api/blobs/bafkreie2grvv6epokcwlxyj3dexqf2hkhuwxop2pg4p7koagzmg3frn4xi",
        ),
        ("POST", "/app/tiles/api/sessions/open"),
        (
            "POST",
            "/app/tiles/api/sessions/ts_0123456789abcdef0123456789abcdef/close",
        ),
        (
            "POST",
            "/app/tiles/api/sessions/ts_0123456789abcdef0123456789abcdef/data",
        ),
        (
            "GET",
            "/app/tiles/api/sessions/ts_0123456789abcdef0123456789abcdef/store",
        ),
        (
            "PUT",
            "/app/tiles/api/sessions/ts_0123456789abcdef0123456789abcdef/store/k",
        ),
    ] {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{method} {uri}");
    }

    let status = app
        .clone()
        .oneshot(
            Request::get("/api/system/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("status");
    assert_eq!(status.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(status.into_body(), 1024 * 1024).await.unwrap()).unwrap();
    assert!(
        !body["capabilities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "tiles")
    );
    assert!(body.get("tiles_pins_rev").is_none());
    assert!(body.get("dashboard_lock_revision").is_none());

    let shell = app
        .clone()
        .oneshot(Request::get("/api/shell").body(Body::empty()).unwrap())
        .await
        .expect("shell");
    assert_eq!(shell.status(), StatusCode::OK);
    let shell_body: Value =
        serde_json::from_slice(&to_bytes(shell.into_body(), 1024 * 1024).await.unwrap()).unwrap();
    if let Some(apps) = shell_body.get("apps").and_then(Value::as_array) {
        assert!(!apps.iter().any(|entry| entry["name"] == "tiles"));
    }
    if let Some(names) = shell_body.get("app_names").and_then(Value::as_array) {
        assert!(!names.iter().any(|entry| entry == "tiles"));
    }
    assert!(crate::registry::known_app("tiles").is_none());

    let badges = app
        .oneshot(
            Request::get("/api/shell/badges")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("badges");
    assert_eq!(badges.status(), StatusCode::OK);
    let badges_body: Value =
        serde_json::from_slice(&to_bytes(badges.into_body(), 1024 * 1024).await.unwrap()).unwrap();
    assert!(badges_body.get("tiles").is_none());
}
