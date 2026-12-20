// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The segment key is a filing slot. Only the source knows the time of a purchase.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Json;
use axum::extract::{Path as RoutePath, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde_json::{Value, json};

use crate::AppState;
use solstone_core_segment::{OwnerDeletionState, owner_deletion_state};

pub(crate) fn is_source(stream: &str) -> bool {
    stream.strip_prefix("lunchmoney.").is_some_and(|id| {
        id.split('.').count() <= 2
            && id
                .split('.')
                .all(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
    })
}

fn regular(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

pub(crate) fn live_dir(root: &Path, day: &str, stream: &str, key: &str) -> Option<PathBuf> {
    if !is_source(stream)
        || !crate::browser::valid_calendar_day(day)
        || !crate::browser::valid_clock_key(key)
    {
        return None;
    }
    let mut dir = root.to_path_buf();
    for component in ["chronicle", day, stream, key] {
        dir.push(component);
        if !fs::symlink_metadata(&dir).ok()?.is_dir() {
            return None;
        }
    }
    (regular(&dir.join("transaction_rows.jsonl"))
        && matches!(owner_deletion_state(&dir), Ok(OwnerDeletionState::Live)))
    .then_some(dir)
}

// Fail closed for older sources, a damaged sidecar, or an edit in progress.
// Day inventories never need to load a bank record to decide placement.
pub(crate) fn timing(dir: &Path) -> &'static str {
    let path = dir.join("transaction_timing.json");
    if regular(&path)
        && fs::metadata(&path).is_ok_and(|m| m.len() <= 1024)
        && let Ok(bytes) = fs::read(&path)
        && let Ok(value) = serde_json::from_slice::<Value>(&bytes)
    {
        match value["timing"].as_str() {
            Some("timed") => return "timed",
            Some("mixed") => return "mixed",
            _ => {}
        }
    }
    "date_only"
}

pub(crate) fn summary(dir: &Path) -> Option<PathBuf> {
    let path = dir.join("transaction_summary.md");
    let rows = dir.join("transaction_rows.jsonl");
    if !regular(&path)
        || !regular(&rows)
        || path.metadata().ok()?.modified().ok()? < rows.metadata().ok()?.modified().ok()?
    {
        return None;
    }
    Some(path)
}

pub(super) fn detail(
    root: &Path,
    day: &str,
    stream: &str,
    key: &str,
    now: Timestamp,
) -> Option<Value> {
    let dir = live_dir(root, day, stream, key)?;
    let states =
        solstone_core_system_health::read_segment_data_state(root, day, key, Some(stream), now);
    let state = states.0.get("transaction")?;
    let text = if state == "analyzed" {
        summary(&dir)
            .and_then(|path| fs::read_to_string(path).ok())
            .filter(|s| !s.trim().is_empty())
    } else {
        None
    };
    let state = if state == "analyzed" && text.is_none() {
        "failed"
    } else {
        state
    };
    let timing = timing(&dir);
    live_dir(root, day, stream, key)?;
    Some(json!({
        "segment_key":key, "chunks":[], "md_files":[], "video_files":{}, "image_files":{},
        "data_state":{"transaction":state},
        "transaction":{"summary":text, "timing":timing}
    }))
}

pub(crate) async fn rows(
    State(state): State<Arc<AppState>>,
    RoutePath((day, stream, key)): RoutePath<(String, String, String)>,
) -> Response {
    solstone_core_convey_http::owner_read::spawn_blocking_response(
        solstone_core_convey_http::owner_read::OwnerReadRole::TranscriptsSegment,
        move || match read_rows(&state.journal_root, &day, &stream, &key) {
            Some(rows) => {
                ([(header::CACHE_CONTROL, "private, no-store")], Json(rows)).into_response()
            }
            None => StatusCode::NOT_FOUND.into_response(),
        },
    )
    .await
}

fn read_rows(root: &Path, day: &str, stream: &str, key: &str) -> Option<Vec<Value>> {
    let dir = live_dir(root, day, stream, key)?;
    let path = dir.join("transaction_rows.jsonl");
    let file = fs::File::open(&path).ok()?;
    let before = file.metadata().ok()?.modified().ok()?;
    let mut rows = Vec::new();
    for line in BufReader::new(file).lines() {
        let mut row: serde_json::Map<String, Value> = serde_json::from_str(&line.ok()?).ok()?;
        row.retain(|field, _| {
            matches!(
                field.as_str(),
                "date"
                    | "time"
                    | "payee"
                    | "amount"
                    | "currency"
                    | "is_pending"
                    | "category"
                    | "notes"
                    | "original_name"
                    | "tags"
                    | "location"
            )
        });
        rows.push(Value::Object(row));
    }
    live_dir(root, day, stream, key)?;
    (before == path.metadata().ok()?.modified().ok()?).then_some(rows)
}
