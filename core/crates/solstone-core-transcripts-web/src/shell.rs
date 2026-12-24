// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::body::HttpBody;
use axum::extract::{Path as RoutePath, Query, RawQuery, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Redirect, Response};
use jiff::Timestamp;
use serde_json::json;
use solstone_core_convey_http::{coalesce::ResponseLocale, window_catalog::response_locale};

use crate::day::{invalid_day, prepare_day, valid_day};
use crate::{AppState, script_response, workspace_response};

/// The transcripts root opens at once; its first read picks the day.
pub(crate) async fn root(State(state): State<Arc<AppState>>) -> Response {
    page(&state)
}

/// The day an undated page opens on: the newest with segments, or else today
/// on the journal's clock.
pub(crate) async fn open_day(
    Query(query): Query<std::collections::BTreeMap<String, String>>,
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
) -> Response {
    let locale = response_locale(selected_locale);
    let now = state.clock.now();
    let memories = query.get("view").is_some_and(|view| view == "memories");
    let journal_root = state.journal_root.clone();
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsRoot,
        move || match open_day_from_journal(&journal_root, now, memories) {
            Ok(day) => Json(json!({ "day": day })).into_response(),
            Err(error) => error.response(locale),
        },
    )
    .await
}

pub(crate) fn open_day_from_journal(
    journal_root: &std::path::Path,
    now: Timestamp,
    memories: bool,
) -> Result<String, crate::TranscriptError> {
    let mut days = solstone_core_journal_io::day_dirs(journal_root)
        .map_err(crate::TranscriptError::display)?
        .into_keys()
        .collect::<Vec<_>>();
    days.sort();
    for day in days.into_iter().rev() {
        // Use the same visibility checks as the destination. A day of just
        // location readings can be the newest day in Memories.
        let present = if memories {
            !crate::browser::build_or_get_day_overview(journal_root, &day, now)?
                .segments
                .is_empty()
        } else {
            !prepare_day(journal_root, &day, now)?.segments.is_empty()
        };
        if present {
            return Ok(day);
        }
    }
    Ok(solstone_core_journal_config::owner_day(journal_root, now))
}

fn page(state: &AppState) -> Response {
    let mut response = (state.shared_shell)();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=300"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("inline; filename=shell.html"),
    );
    if let Some(length) = response.body().size_hint().exact() {
        response.headers_mut().insert(
            header::CONTENT_LENGTH,
            HeaderValue::from_str(&length.to_string()).expect("body length header"),
        );
    }
    response
}

pub(crate) async fn day(
    selected_locale: Option<Extension<ResponseLocale>>,
    State(state): State<Arc<AppState>>,
    RoutePath(day): RoutePath<String>,
) -> Response {
    let locale = response_locale(selected_locale);
    if !valid_day(&day) {
        invalid_day(locale)
    } else {
        page(&state)
    }
}

/// Memories took the place of Transcripts. A saved link names the same day and
/// entry there. The answer isn't permanent, so no browser keeps it for good.
pub(crate) async fn transcripts_root(RawQuery(query): RawQuery) -> Response {
    to_memories("", query)
}

pub(crate) async fn transcripts_day(
    selected_locale: Option<Extension<ResponseLocale>>,
    RoutePath(day): RoutePath<String>,
    RawQuery(query): RawQuery,
) -> Response {
    if !valid_day(&day) {
        return invalid_day(response_locale(selected_locale));
    }
    to_memories(&day, query)
}

fn to_memories(day: &str, query: Option<String>) -> Response {
    let query = query.filter(|query| !query.is_empty());
    let query = query.map(|query| format!("?{query}")).unwrap_or_default();
    Redirect::temporary(&format!("/app/memories/{day}{query}")).into_response()
}

pub(crate) async fn memories_workspace() -> Response {
    workspace_response(include_bytes!(concat!(env!("OUT_DIR"), "/memories.html")))
}

pub(crate) async fn script() -> Response {
    script_response()
}
