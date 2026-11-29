// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The experiences sharing screens' routes, in development builds only.
//!
//! The screens' script, and every endpoint they call. Nothing behind sharing
//! is built yet, so each endpoint answers `501` with `{"built": false}` and
//! the screens say so plainly. The real handlers replace these, keeping each
//! path and shape.

use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{MethodRouter, get},
};
use serde_json::json;

const API: &str = "/app/experiences/api/social";

/// Every path the sharing screens call, with the methods each one answers.
pub(crate) const ENDPOINTS: &[(&str, &[&str])] = &[
    ("/status", &["GET"]),
    ("/signin", &["POST"]),
    ("/signout", &["POST"]),
    ("/links", &["GET"]),
    ("/links/person", &["POST"]),
    ("/links/group", &["POST"]),
    ("/links/{id}", &["DELETE"]),
    ("/links/{id}/members", &["POST"]),
    ("/links/{id}/members/{handle}", &["DELETE"]),
    ("/links/{id}/leave", &["POST"]),
    ("/experience/{anchor_day}/{exp_id}/shares", &["GET"]),
    (
        "/experience/{anchor_day}/{exp_id}/shares/{link_id}",
        &["PUT", "DELETE"],
    ),
    ("/received", &["GET"]),
    ("/received/{id}/hide", &["POST"]),
    ("/received/{id}/unhide", &["POST"]),
];

pub(crate) fn routes() -> Router {
    let mut router = Router::new().route(
        "/app/experiences/static/sharing.js",
        get(|| async { crate::assets::experiences_sharing_js() }),
    );
    for (path, methods) in ENDPOINTS {
        router = router.route(&format!("{API}{path}"), not_built_for(methods));
    }
    router
}

fn not_built_for(methods: &[&str]) -> MethodRouter {
    methods
        .iter()
        .fold(MethodRouter::new(), |route, method| match *method {
            "GET" => route.get(not_built),
            "POST" => route.post(not_built),
            "PUT" => route.put(not_built),
            "DELETE" => route.delete(not_built),
            other => unreachable!("sharing endpoint method {other}"),
        })
}

async fn not_built() -> Response {
    (StatusCode::NOT_IMPLEMENTED, Json(json!({ "built": false }))).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, header},
    };
    use tower::ServiceExt;

    fn app() -> (tempfile::TempDir, Router) {
        let dir = tempfile::TempDir::new().expect("journal");
        let router = crate::routes(dir.path().to_path_buf(), crate::Clock::owner(dir.path()));
        (dir, router)
    }

    async fn call(router: &Router, method: &str, uri: &str) -> (StatusCode, String, Vec<u8>) {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("x-solstone-actor", "owner")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(if method == "GET" { "" } else { "{}" }))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let body = to_bytes(response.into_body(), 4 * 1024 * 1024)
            .await
            .expect("body")
            .to_vec();
        (status, content_type, body)
    }

    fn concrete(path: &str) -> String {
        path.replace("{anchor_day}", "20260304")
            .replace("{exp_id}", "exp_20260304_a1b2c3d4")
            .replace("{link_id}", "link1")
            .replace("{handle}", "someone.example")
            .replace("{id}", "item1")
    }

    #[tokio::test]
    async fn every_sharing_endpoint_answers_that_it_is_not_built() {
        let (_dir, router) = app();
        let mut called = 0;
        for (path, methods) in ENDPOINTS {
            for method in *methods {
                let uri = format!("{API}{}?facet=personal", concrete(path));
                let (status, _, body) = call(&router, method, &uri).await;
                assert_eq!(status, StatusCode::NOT_IMPLEMENTED, "{method} {uri}");
                let value: serde_json::Value = serde_json::from_slice(&body).expect("JSON answer");
                assert_eq!(value, json!({ "built": false }), "{method} {uri}");
                called += 1;
            }
        }
        assert_eq!(called, 16);
    }

    #[tokio::test]
    async fn the_sharing_script_is_served_and_the_page_loads_it_first() {
        let (_dir, router) = app();
        let (status, content_type, script) =
            call(&router, "GET", "/app/experiences/static/sharing.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            content_type.starts_with("text/javascript"),
            "{content_type}"
        );
        assert!(!script.is_empty());

        let (status, _, page) = call(&router, "GET", "/app/experiences/workspace").await;
        assert_eq!(status, StatusCode::OK);
        let page = String::from_utf8(page).expect("page is UTF-8");
        let tag = page
            .find("<script src=\"/app/experiences/static/sharing.js\"></script>")
            .expect("the page loads the sharing script");
        let own = page.find("\n<script>\n").expect("the page's own script");
        assert!(tag < own, "the sharing script loads before the page's own");

        // The dashboard serves the same bytes it hashed.
        let record =
            solstone_core_convey_shell::assets::record("/app/experiences/static/sharing.js")
                .expect("the dashboard records the sharing script");
        assert!(record.hashed.is_some());
        let page_record = solstone_core_convey_shell::assets::record("/app/experiences/workspace")
            .expect("the dashboard records the page");
        assert_eq!(page_record.byte_len, page.len());
    }
}
