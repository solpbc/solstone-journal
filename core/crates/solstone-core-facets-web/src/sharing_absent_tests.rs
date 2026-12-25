// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A default build carries none of the experiences sharing screens: no
//! script, no route, and nothing on the page that loads them.

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

const SCRIPT: &str = "/app/experiences/static/sharing.js";

#[tokio::test]
async fn a_default_build_serves_no_sharing_script_or_route() {
    let dir = tempfile::TempDir::new().expect("journal");
    let router = crate::routes(dir.path().to_path_buf(), crate::Clock::owner(dir.path()));
    for (method, uri) in [
        ("GET", SCRIPT),
        ("GET", "/app/experiences/api/social/status"),
        ("GET", "/app/experiences/api/social/links"),
        ("GET", "/app/experiences/api/social/received"),
        (
            "PUT",
            "/app/experiences/api/social/experience/20260304/exp_20260304_a1b2c3d4/shares/link1?facet=personal",
        ),
        (
            "POST",
            "/app/experiences/api/social/experience/20260304/exp_20260304_a1b2c3d4/record?facet=personal",
        ),
    ] {
        let response = router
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
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{method} {uri}");
    }

    let response = router
        .oneshot(
            Request::builder()
                .uri("/app/experiences/workspace")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let page = to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .expect("body");
    let page = std::str::from_utf8(&page).expect("page is UTF-8");
    assert!(!page.contains(SCRIPT), "the page loads no sharing script");
    assert_eq!(
        page.as_bytes(),
        include_bytes!("../assets/experiences/workspace.html"),
        "the page is served exactly as checked in"
    );
    assert!(
        solstone_core_convey_shell::assets::record(SCRIPT).is_none(),
        "the dashboard records no sharing script"
    );
}
