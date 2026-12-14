// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only journal-data routes behind `solstone call health`.

use std::path::PathBuf;

use axum::{
    Json, Router,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_convey_http::window_catalog::{ENGLISH, text};

mod pipeline;
pub(crate) mod report;

pub(crate) use report::{HealthError, build_health_report, resolve_day, resolve_range};

#[derive(Debug, Deserialize)]
struct DayQuery {
    day: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RangeQuery {
    day_from: Option<String>,
    day_to: Option<String>,
}

pub(crate) fn api_router(journal_root: PathBuf) -> Router {
    let summary_root = journal_root.clone();
    let full_root = journal_root.clone();
    let range_root = journal_root.clone();
    Router::new()
        .route(
            "/api/health/summary",
            get(move |query| summary(summary_root.clone(), query)),
        )
        .route(
            "/api/health/full",
            get(move |query| full(full_root.clone(), query)),
        )
        .route(
            "/api/health/range",
            get(move |query| for_range(range_root.clone(), query)),
        )
        .route(
            "/api/health/pipeline",
            get(move |query| pipeline_route(journal_root.clone(), query)),
        )
}

async fn summary(root: PathBuf, Query(query): Query<DayQuery>) -> Response {
    let now = owner_now(&root);
    let day_res = query.day.as_deref().map(resolve_day).transpose();
    let day_opt = match day_res {
        Ok(day) => day,
        Err(err) => return error_response(err),
    };
    spawn_blocking_response(OwnerReadRole::HealthSummary, move || {
        let day = day_opt.unwrap_or_else(|| now.date());
        let result = build_health_report(&root, (day, day), &now);
        report_response(result)
    })
    .await
}

const MEDIA_BACKLOG_CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(60);

struct CachedMediaBacklog {
    inserted: std::time::Instant,
    clock_now: jiff::Timestamp,
    backlog: report::SegmentBacklogHealth,
}

#[derive(Default)]
pub(crate) struct MediaBacklogCache {
    entry: std::sync::Mutex<Option<CachedMediaBacklog>>,
}

impl MediaBacklogCache {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn invalidate(&self) {
        if let Ok(mut guard) = self.entry.lock() {
            *guard = None;
        }
    }

    fn get(&self, now: jiff::Timestamp) -> Option<report::SegmentBacklogHealth> {
        let guard = self.entry.lock().ok()?;
        let cached = guard.as_ref()?;
        let wall_fresh = cached.inserted.elapsed() < MEDIA_BACKLOG_CACHE_TTL;
        let clock_fresh = (now.as_second() - cached.clock_now.as_second()).abs()
            < MEDIA_BACKLOG_CACHE_TTL.as_secs() as i64;
        if wall_fresh && clock_fresh {
            Some(cached.backlog.clone())
        } else {
            None
        }
    }

    fn put(&self, now: jiff::Timestamp, backlog: report::SegmentBacklogHealth) {
        if let Ok(mut guard) = self.entry.lock() {
            *guard = Some(CachedMediaBacklog {
                inserted: std::time::Instant::now(),
                clock_now: now,
                backlog,
            });
        }
    }
}

pub(crate) async fn media_backlog(
    root: PathBuf,
    now: jiff::Timestamp,
    locale: &'static str,
    cache: std::sync::Arc<MediaBacklogCache>,
) -> Response {
    if let Some(backlog) = cache.get(now) {
        return Json(serde_json::json!({"segment_backlog": backlog})).into_response();
    }
    spawn_blocking_response(OwnerReadRole::HealthMediaBacklog, move || {
        match report::read_segment_backlog_health(&root, now) {
            Ok(backlog) => {
                cache.put(now, backlog.clone());
                Json(serde_json::json!({"segment_backlog": backlog})).into_response()
            }
            Err(error) => error_response_in(error, locale),
        }
    })
    .await
}

async fn full(root: PathBuf, Query(query): Query<DayQuery>) -> Response {
    summary(root, Query(query)).await
}

async fn for_range(root: PathBuf, Query(query): Query<RangeQuery>) -> Response {
    let now = owner_now(&root);
    let range = match resolve_range(query.day_from.as_deref(), query.day_to.as_deref(), &now) {
        Ok(range) => range,
        Err(err) => return error_response(err),
    };
    spawn_blocking_response(OwnerReadRole::HealthRange, move || {
        let result = build_health_report(&root, range, &now);
        report_response(result)
    })
    .await
}

async fn pipeline_route(root: PathBuf, Query(query): Query<DayQuery>) -> Response {
    let now = owner_now(&root);
    let day_str = match query.day.as_deref() {
        None | Some("") => {
            return error_response(HealthError::MissingRequiredField(
                "day is required".to_owned(),
            ));
        }
        Some(day) => day,
    };
    let day = match pipeline::resolve_pipeline_day(day_str) {
        Ok(day) => day,
        Err(err) => return error_response(err),
    };
    spawn_blocking_response(OwnerReadRole::HealthPipeline, move || {
        let result = pipeline::summarize_pipeline_day(&root, day, &now);
        match result {
            Ok(report) => Json(report).into_response(),
            Err(error) => error_response(error),
        }
    })
    .await
}

/// The current instant in the journal owner's zone.
fn owner_now(root: &std::path::Path) -> jiff::ZonedDateTime {
    jiff::Timestamp::now().to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
}

fn report_response(result: Result<report::HealthReport, HealthError>) -> Response {
    match result {
        Ok(report) => Json(report).into_response(),
        Err(error) => error_response(error),
    }
}

fn error_response(error: HealthError) -> Response {
    error_response_in(error, ENGLISH)
}

fn error_response_in(error: HealthError, locale: &str) -> Response {
    match error {
        HealthError::InvalidRequest(detail) => error_envelope(
            "invalid_request_value",
            text(locale, "journal.window.health.report.invalid"),
            detail,
            StatusCode::BAD_REQUEST,
        )
        .into_response(),
        HealthError::MissingRequiredField(detail) => error_envelope(
            "missing_required_field",
            text(locale, "journal.window.health.report.missing"),
            detail,
            StatusCode::BAD_REQUEST,
        )
        .into_response(),
        HealthError::Internal { context } => {
            log::warn!("native health journal-data report failed: {context}");
            error_envelope(
                "health_report_failed",
                text(locale, "journal.window.status.report.failed"),
                text(locale, "journal.window.status.report.unavailable"),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_backlog(not_thought: u64) -> report::SegmentBacklogHealth {
        report::SegmentBacklogHealth {
            not_thought,
            days_with_backlog: 1,
            errors: Vec::new(),
            not_sensed: 0,
            awaiting_analysis_text: None,
            last_drained_at: None,
            drain_state: "live".to_owned(),
            display_powersave_detectable: false,
        }
    }

    #[test]
    fn media_backlog_cache_reuses_within_ttl_and_expires_on_clock_shift_or_invalidate() {
        let cache = MediaBacklogCache::new();
        let t0 = jiff::Timestamp::from_second(1_760_000_000).unwrap();
        assert!(cache.get(t0).is_none());

        cache.put(t0, sample_backlog(4));
        let t1 = jiff::Timestamp::from_second(1_760_000_030).unwrap();
        assert_eq!(cache.get(t1).map(|b| b.not_thought), Some(4));

        let t_later = jiff::Timestamp::from_second(1_760_000_120).unwrap();
        assert!(cache.get(t_later).is_none());

        cache.invalidate();
        assert!(cache.get(t0).is_none());
    }
}
