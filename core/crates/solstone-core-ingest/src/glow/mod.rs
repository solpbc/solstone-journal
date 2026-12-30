// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authenticated device-only access. The generic ingest path never accepts these files.
mod opus;
mod store;
mod wire;
pub(crate) mod words;

use crate::router::IngestState;
use axum::{
    Json,
    extract::Request,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_sol_link::{device_migration::ingest_blocked, ledger::AuthorizationLedger};
use std::{collections::HashSet, fs, io, path::Path};

#[cfg(test)]
pub(crate) use store::pause;
pub use store::reap_staging;

#[derive(Debug, PartialEq)]
enum Failure {
    Invalid,
    Large,
    Conflict,
    Incomplete,
    Ahead,
    Unauthorized,
    Unavailable,
    /// A part's sound was not decoded before the lock was taken.
    Undecoded,
}
type Result<T> = std::result::Result<T, Failure>;
impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Self::Unavailable
    }
}
impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::Invalid => (StatusCode::BAD_REQUEST, "glow_invalid"),
            Self::Large => (StatusCode::PAYLOAD_TOO_LARGE, "glow_too_large"),
            Self::Conflict => (StatusCode::CONFLICT, "glow_conflict"),
            Self::Incomplete => (StatusCode::CONFLICT, "glow_incomplete"),
            Self::Ahead => (StatusCode::CONFLICT, "glow_ahead"),
            Self::Unauthorized => (StatusCode::FORBIDDEN, "linked_device_required"),
            Self::Unavailable | Self::Undecoded => {
                (StatusCode::SERVICE_UNAVAILABLE, "journal_unavailable")
            }
        };
        (
            status,
            Json(json!({"status":"failed","error":"Ingest request failed","reason_code":code})),
        )
            .into_response()
    }
}
fn admit(root: &Path, cid: &str) -> Result<()> {
    if !AuthorizationLedger::new(root).is_authorized(cid) {
        return Err(Failure::Unauthorized);
    }
    if ingest_blocked(root, cid).unwrap_or(true) {
        return Err(Failure::Unavailable);
    }
    Ok(())
}

pub(super) async fn handle(state: IngestState, cid: String, request: Request) -> Response {
    let path = request.uri().path();
    let finish = path.ends_with("/finish");
    let is_bundle = path.ends_with("/bundle");
    let is_words = path.ends_with("/words");
    let if_none_match = if is_words {
        request
            .headers()
            .get(header::IF_NONE_MATCH)
            .and_then(|h| h.to_str().ok())
            .map(str::to_owned)
    } else {
        None
    };
    let session = request
        .headers()
        .get("X-Solstone-Glow-Session")
        .and_then(|h| h.to_str().ok())
        .filter(|id| finish && wire::valid_id(id))
        .map(str::to_owned);
    let body = if is_bundle || is_words {
        None
    } else {
        if !request
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(';').next())
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/json"))
        {
            return Failure::Invalid.into_response();
        }
        match axum::body::to_bytes(request.into_body(), 4 * 1024 * 1024).await {
            Ok(bytes) => Some(bytes),
            Err(_) => return Failure::Large.into_response(),
        }
    };
    spawn_blocking_response(OwnerReadRole::DeviceIngestUpload, move || {
        let root = &state.journal_root;
        let result = admit(root, &cid).and_then(|()| {
            if is_bundle {
                bundle(root)
            } else if is_words {
                words::serve(root, if_none_match.as_deref())
            } else {
                store::accept(
                    &state,
                    &cid,
                    body.as_deref().unwrap_or_default(),
                    finish,
                    session,
                )
            }
        });
        result.unwrap_or_else(IntoResponse::into_response)
    })
    .await
}

const STARS: &[u8] = include_bytes!("stars.glow");
const GARDEN: &[u8] = include_bytes!("garden.glow");
fn bundle(root: &Path) -> Result<Response> {
    let dir = root.join("config/glow/words");
    let words: Vec<String> = if dir.try_exists()? {
        let bytes = fs::read(dir.join("current.json"))?;
        serde_json::from_slice(&bytes).map_err(|_| Failure::Unavailable)?
    } else {
        vec![]
    };
    let mut seen = HashSet::new();
    if words.len() > 256
        || words.iter().any(|w| {
            w.trim() != w
                || w.is_empty()
                || w.chars().any(char::is_control)
                || w.encode_utf16().count() > 48
                || w.to_lowercase() != *w
                || !seen.insert(w)
        })
    {
        return Err(Failure::Unavailable);
    }
    // The list was written when the words were picked. The owner may have
    // hidden something since.
    let words = words::keep_shown(root, words);
    Ok(([(header::CACHE_CONTROL,"no-store")],Json(json!({"v":1,"stars":STANDARD.encode(STARS),"garden":STANDARD.encode(GARDEN),"words":words}))).into_response())
}
