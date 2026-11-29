// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    body::Body,
    http::{Response, header},
    response::IntoResponse,
};

// Read the canonical Convey shell asset directly, like the sibling web crates.
const SHELL: &[u8] = include_bytes!("../../solstone-core-convey-shell/assets/static/shell.html");
const CURATION_WORKSPACE: &[u8] = include_bytes!("../assets/curation/workspace.html");
const CURATION_EVIDENCE_JS: &[u8] = include_bytes!("../assets/curation/curation_evidence.js");
const CURATION_AGENT_SUGGESTIONS_JS: &[u8] =
    include_bytes!("../assets/curation/agent_suggestions.js");
const ACTIVITIES_WORKSPACE: &[u8] = include_bytes!("../assets/activities/workspace.html");
#[cfg(not(feature = "social-memory-dev"))]
const EXPERIENCES_WORKSPACE: &[u8] = include_bytes!("../assets/experiences/workspace.html");
// The same page with the sharing script's tag, as this crate's build script wrote it.
#[cfg(feature = "social-memory-dev")]
const EXPERIENCES_WORKSPACE: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/experiences-workspace.html"));
#[cfg(feature = "social-memory-dev")]
const EXPERIENCES_SHARING_JS: &[u8] = include_bytes!("../assets/experiences/sharing.js");

pub fn shell() -> axum::response::Response {
    asset(SHELL, "text/html; charset=utf-8")
}

pub fn activities_workspace() -> axum::response::Response {
    asset(ACTIVITIES_WORKSPACE, "text/html; charset=utf-8")
}

pub fn experiences_workspace() -> axum::response::Response {
    asset(EXPERIENCES_WORKSPACE, "text/html; charset=utf-8")
}

#[cfg(feature = "social-memory-dev")]
pub fn experiences_sharing_js() -> axum::response::Response {
    asset(EXPERIENCES_SHARING_JS, "text/javascript; charset=utf-8")
}

pub fn curation_workspace() -> axum::response::Response {
    asset(CURATION_WORKSPACE, "text/html; charset=utf-8")
}

pub fn curation_evidence_js() -> axum::response::Response {
    asset(CURATION_EVIDENCE_JS, "text/javascript; charset=utf-8")
}

pub fn curation_agent_suggestions_js() -> axum::response::Response {
    asset(
        CURATION_AGENT_SUGGESTIONS_JS,
        "text/javascript; charset=utf-8",
    )
}

fn asset(bytes: &'static [u8], content_type: &'static str) -> axum::response::Response {
    Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(bytes))
        .expect("embedded asset response builds")
        .into_response()
}
