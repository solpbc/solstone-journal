// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::CatalogSyncState;
use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_import::lunchmoney::{self as lm, Error, Result};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Default)]
struct Request {
    action: String,
    id: Option<i64>,
    token: Option<String>,
    #[serde(default)]
    selected: BTreeSet<String>,
}
fn act(root: &Path, r: Request) -> Result<Value> {
    let id = || r.id.ok_or(Error::Selection);
    let token = r.token.as_deref().unwrap_or_default().trim();
    match r.action.as_str() {
        "status" => (),
        "preview" => return lm::preview(token),
        "estimate" => return lm::estimate(root, token, id()?, &r.selected),
        "connect" => {
            lm::connect(root, token, id()?, &r.selected)?;
            // A failed first check leaves the connection visible for recovery.
            lm::sync(root, Some(id()?))?;
        }
        "sync" => lm::sync(root, Some(id()?))?,
        "pause" | "resume" | "disconnect" => lm::configure(root, id()?, &r.action)?,
        _ => return Err(Error::Selection),
    }
    lm::status(root)
}

async fn execute(root: PathBuf, basis: AccessBasis, r: Request) -> Response {
    let result = match basis {
        AccessBasis::Localhost | AccessBasis::LinkedDevice { .. } => {
            tokio::task::spawn_blocking(move || act(&root, r))
                .await
                .unwrap_or(Err(Error::Storage))
        }
        AccessBasis::PairingPeer { .. } => return StatusCode::FORBIDDEN.into_response(),
    };
    let (status, data) = match result {
        Ok(data) => (StatusCode::OK, data),
        Err(e) => {
            let code = match e {
                Error::Token | Error::Selection => StatusCode::BAD_REQUEST,
                Error::Busy | Error::Changed => StatusCode::CONFLICT,
                _ => StatusCode::SERVICE_UNAVAILABLE,
            };
            (code, json!({"reason_code":e.code()}))
        }
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(data)).into_response()
}

pub(super) fn routes(root: PathBuf) -> Router {
    Router::new()
        .route(
            "/app/settings/api/lunchmoney",
            get(|State(root), Extension(b)| {
                execute(
                    root,
                    b,
                    Request {
                        action: "status".into(),
                        ..Default::default()
                    },
                )
            })
            .post(
                |State(root),
                 Extension(b),
                 body: std::result::Result<
                    Json<Request>,
                    axum::extract::rejection::JsonRejection,
                >| async move {
                    // Framework rejection details may contain submitted text.
                    match body {
                        Ok(Json(r)) => execute(root, b, r).await,
                        Err(_) => StatusCode::BAD_REQUEST.into_response(),
                    }
                },
            ),
        )
        .layer(DefaultBodyLimit::max(32 * 1024))
        .with_state(root)
}

pub fn catalog_summary(root: &Path) -> (CatalogSyncState, Option<String>, bool) {
    let Ok(status) = lm::status(root) else {
        return (CatalogSyncState::Attention, Some("storage".into()), true);
    };
    let mut state = CatalogSyncState::Available;
    for a in status["budgets"].as_array().into_iter().flatten() {
        if a["connected"] == false {
            if state == CatalogSyncState::Available {
                state = CatalogSyncState::Disconnected
            }
        } else if a["paused"] == true {
            if state != CatalogSyncState::Connected {
                state = CatalogSyncState::Paused
            }
        } else if let Some(error) = a["error"].as_str() {
            return (CatalogSyncState::Attention, Some(error.into()), true);
        } else {
            state = CatalogSyncState::Connected
        }
    }
    (state, None, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use solstone_core_convey_http::identity::Carrier;
    use tower::ServiceExt;

    #[tokio::test]
    async fn rejects_peers_and_never_echoes_bad_credentials_or_parse_details() {
        let temp = tempfile::tempdir().unwrap();
        for (basis, body, expected) in [
            (
                AccessBasis::PairingPeer {
                    carrier: Carrier::Direct,
                },
                json!({"action":"status"}),
                StatusCode::FORBIDDEN,
            ),
            (
                AccessBasis::Localhost,
                json!({"action":"preview","token":"synthetic secret"}),
                StatusCode::BAD_REQUEST,
            ),
            (
                AccessBasis::Localhost,
                json!({"action":"preview","id":"synthetic-secret"}),
                StatusCode::BAD_REQUEST,
            ),
            (
                AccessBasis::Localhost,
                json!({"action":"status"}),
                StatusCode::OK,
            ),
        ] {
            let response = routes(temp.path().to_owned())
                .layer(Extension(basis))
                .oneshot(
                    axum::http::Request::post("/app/settings/api/lunchmoney")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
            let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
            assert!(!std::str::from_utf8(&bytes).unwrap().contains("synthetic"));
        }
        assert!(!temp.path().join("imports").exists());
    }
}
