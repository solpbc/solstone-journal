// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The notices page. History itself lives on `/api/notifications`. This router
//! only serves the page and the support probe.

use axum::Router;
use axum::body::Body;
use axum::extract::Path;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

use crate::asset_response;

/// Pages for the notices workspace. No history API.
pub fn router() -> Router {
    Router::new()
        .route("/app/notifications/", get(shell))
        .route("/app/notifications/workspace", get(workspace))
        .route("/app/notifications/static/{*rest}", get(static_file))
        .route("/app/notifications/ready.json", get(ready))
        .route("/app/notifications/{id}", get(detail))
}

async fn shell() -> Response {
    asset_response("/static/shell.html")
}

async fn workspace() -> Response {
    asset_response("/app/notifications/workspace")
}

async fn static_file(Path(rest): Path<String>) -> Response {
    asset_response(&format!("/app/notifications/static/{rest}"))
}

async fn ready() -> Response {
    let mut response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"protocol_version":1}"#))
        .expect("ready probe builds");
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

fn notice_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

async fn detail(Path(id): Path<String>) -> Response {
    if notice_id(&id) {
        asset_response("/static/shell.html")
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn get(uri: &str) -> (StatusCode, String, Option<String>) {
        let response = router()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let cache = response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned(), cache)
    }

    #[tokio::test]
    async fn the_page_its_workspace_its_script_and_the_probe_are_served() {
        for path in [
            "/app/notifications/",
            "/app/notifications/workspace",
            "/app/notifications/static/notifications.js",
            "/app/notifications/0123456789abcdef0123456789abcdef",
        ] {
            let (status, body, _) = get(path).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            if path.ends_with("workspace") {
                assert!(body.contains("id=\"notices-root\""), "{path}");
            }
            if path.ends_with(".js") {
                assert!(body.contains("SolViews"), "{path}");
            }
        }
        let (status, body, cache) = get("/app/notifications/ready.json").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, r#"{"protocol_version":1}"#);
        assert_eq!(cache.as_deref(), Some("no-store"));
        let (status, _, _) = get("/app/notifications/not-a-notice").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _, _) = get("/app/notifications/0123456789ABCDEF0123456789ABCDEF").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
