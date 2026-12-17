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
use solstone_core_convey_http::owner_read::{OwnerReadRole, join_failed, spawn_blocking_response};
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
const MEDIA_BACKLOG_MAX_STALE: std::time::Duration = std::time::Duration::from_secs(300);

struct CachedMediaBacklog {
    inserted: std::time::Instant,
    clock_now: jiff::Timestamp,
    backlog: report::SegmentBacklogHealth,
}

#[derive(Clone)]
enum BacklogOutcome {
    Ready(report::SegmentBacklogHealth),
    Error(HealthError),
    JoinFailed,
}

type BacklogSender = tokio::sync::watch::Sender<Option<BacklogOutcome>>;
type BacklogWaiter = tokio::sync::watch::Receiver<Option<BacklogOutcome>>;

#[derive(Default)]
struct MediaBacklogState {
    cached: Option<CachedMediaBacklog>,
    in_flight: Option<BacklogWaiter>,
    generation: u64,
}

enum CacheLookup {
    Fresh(report::SegmentBacklogHealth),
    StaleRefresh {
        backlog: report::SegmentBacklogHealth,
        generation: u64,
        tx: BacklogSender,
    },
    StalePending(report::SegmentBacklogHealth),
    Join(BacklogWaiter),
    MissRefresh {
        generation: u64,
        tx: BacklogSender,
        rx: BacklogWaiter,
    },
}

#[derive(Default)]
pub(crate) struct MediaBacklogCache {
    state: std::sync::Mutex<MediaBacklogState>,
}

impl MediaBacklogCache {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn invalidate(&self) {
        if let Ok(mut guard) = self.state.lock() {
            guard.cached = None;
            guard.in_flight = None;
            guard.generation = guard.generation.wrapping_add(1);
        }
    }

    fn within_window(
        cached: &CachedMediaBacklog,
        now: jiff::Timestamp,
        window: std::time::Duration,
    ) -> bool {
        let wall_ok = cached.inserted.elapsed() < window;
        let clock_ok =
            (now.as_second() - cached.clock_now.as_second()).abs() < window.as_secs() as i64;
        wall_ok && clock_ok
    }

    fn is_fresh(cached: &CachedMediaBacklog, now: jiff::Timestamp) -> bool {
        Self::within_window(cached, now, MEDIA_BACKLOG_CACHE_TTL)
    }

    fn is_stale_usable(cached: &CachedMediaBacklog, now: jiff::Timestamp) -> bool {
        Self::within_window(cached, now, MEDIA_BACKLOG_MAX_STALE)
    }

    #[cfg(test)]
    fn get(&self, now: jiff::Timestamp) -> Option<report::SegmentBacklogHealth> {
        let guard = self.state.lock().ok()?;
        let cached = guard.cached.as_ref()?;
        Self::is_fresh(cached, now).then(|| cached.backlog.clone())
    }

    #[cfg(test)]
    fn put(&self, now: jiff::Timestamp, backlog: report::SegmentBacklogHealth) {
        if let Ok(mut guard) = self.state.lock() {
            guard.cached = Some(CachedMediaBacklog {
                inserted: std::time::Instant::now(),
                clock_now: now,
                backlog,
            });
        }
    }

    fn lookup(&self, now: jiff::Timestamp) -> CacheLookup {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(cached) = guard.cached.as_ref() {
            if Self::is_fresh(cached, now) {
                return CacheLookup::Fresh(cached.backlog.clone());
            }
            if Self::is_stale_usable(cached, now) {
                let backlog = cached.backlog.clone();
                if guard.in_flight.is_some() {
                    return CacheLookup::StalePending(backlog);
                }
                let (tx, rx) = tokio::sync::watch::channel(None);
                guard.in_flight = Some(rx);
                return CacheLookup::StaleRefresh {
                    backlog,
                    generation: guard.generation,
                    tx,
                };
            }
            guard.cached = None;
        }
        if let Some(rx) = guard.in_flight.as_ref() {
            return CacheLookup::Join(rx.clone());
        }
        let (tx, rx) = tokio::sync::watch::channel(None);
        guard.in_flight = Some(rx.clone());
        CacheLookup::MissRefresh {
            generation: guard.generation,
            tx,
            rx,
        }
    }

    fn finish(&self, generation: u64, now: jiff::Timestamp, result: &BacklogOutcome) {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if guard.generation != generation {
            return;
        }
        match result {
            BacklogOutcome::Ready(backlog) => {
                guard.cached = Some(CachedMediaBacklog {
                    inserted: std::time::Instant::now(),
                    clock_now: now,
                    backlog: backlog.clone(),
                });
            }
            BacklogOutcome::Error(_) | BacklogOutcome::JoinFailed => {
                guard.cached = None;
            }
        }
        guard.in_flight = None;
    }

    fn clear_in_flight(&self, generation: u64) {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if guard.generation == generation {
            guard.in_flight = None;
            guard.cached = None;
        }
    }
}

struct RefreshSlot {
    cache: std::sync::Arc<MediaBacklogCache>,
    generation: u64,
    finished: bool,
}

impl Drop for RefreshSlot {
    fn drop(&mut self) {
        if !self.finished {
            self.cache.clear_in_flight(self.generation);
        }
    }
}

fn spawn_media_backlog_refresh(
    root: PathBuf,
    now: jiff::Timestamp,
    cache: std::sync::Arc<MediaBacklogCache>,
    generation: u64,
    tx: BacklogSender,
) {
    tokio::spawn(async move {
        let mut slot = RefreshSlot {
            cache: std::sync::Arc::clone(&cache),
            generation,
            finished: false,
        };
        let cell = std::sync::Arc::new(std::sync::Mutex::new(None));
        let cell_writer = std::sync::Arc::clone(&cell);
        let _ = spawn_blocking_response(OwnerReadRole::HealthMediaBacklog, move || {
            let result = report::read_segment_backlog_health(&root, now);
            if let Ok(mut guard) = cell_writer.lock() {
                *guard = Some(result);
            }
            StatusCode::NO_CONTENT.into_response()
        })
        .await;
        let result = cell.lock().ok().and_then(|mut guard| guard.take()).map_or(
            BacklogOutcome::JoinFailed,
            |res| match res {
                Ok(backlog) => BacklogOutcome::Ready(backlog),
                Err(error) => BacklogOutcome::Error(error),
            },
        );
        cache.finish(generation, now, &result);
        slot.finished = true;
        if let Err(tokio::sync::watch::error::SendError(Some(result))) = tx.send(Some(result)) {
            match result {
                BacklogOutcome::Error(error) => {
                    log::warn!("background media backlog refresh failed: {error:?}");
                }
                BacklogOutcome::JoinFailed => {
                    log::warn!("background media backlog refresh task failed or panicked");
                }
                BacklogOutcome::Ready(_) => {}
            }
        }
    });
}

fn backlog_response(result: BacklogOutcome, locale: &'static str) -> Response {
    match result {
        BacklogOutcome::Ready(backlog) => {
            Json(serde_json::json!({"segment_backlog": backlog})).into_response()
        }
        BacklogOutcome::Error(error) => error_response_in(error, locale),
        BacklogOutcome::JoinFailed => join_failed(),
    }
}

async fn await_backlog_refresh(mut rx: BacklogWaiter, locale: &'static str) -> Response {
    loop {
        if let Some(result) = rx.borrow_and_update().clone() {
            return backlog_response(result, locale);
        }
        if rx.changed().await.is_err() {
            return join_failed();
        }
    }
}

pub(crate) async fn media_backlog(
    root: PathBuf,
    now: jiff::Timestamp,
    locale: &'static str,
    cache: std::sync::Arc<MediaBacklogCache>,
) -> Response {
    match cache.lookup(now) {
        CacheLookup::Fresh(backlog) | CacheLookup::StalePending(backlog) => {
            Json(serde_json::json!({"segment_backlog": backlog})).into_response()
        }
        CacheLookup::StaleRefresh {
            backlog,
            generation,
            tx,
        } => {
            spawn_media_backlog_refresh(root, now, cache, generation, tx);
            Json(serde_json::json!({"segment_backlog": backlog})).into_response()
        }
        CacheLookup::Join(rx) => await_backlog_refresh(rx, locale).await,
        CacheLookup::MissRefresh { generation, tx, rx } => {
            spawn_media_backlog_refresh(root, now, cache, generation, tx);
            await_backlog_refresh(rx, locale).await
        }
    }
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

    #[test]
    fn media_backlog_cache_coalesces_concurrent_misses_and_serves_stale_while_refreshing() {
        let cache = MediaBacklogCache::new();
        let t0 = jiff::Timestamp::from_second(1_760_000_000).unwrap();
        let (gen0, tx0, _rx0) = match cache.lookup(t0) {
            CacheLookup::MissRefresh { generation, tx, rx } => (generation, tx, rx),
            _ => panic!("expected initial cold miss to own refresh"),
        };
        let rx = match cache.lookup(t0) {
            CacheLookup::Join(rx) => rx,
            _ => panic!("expected concurrent cold miss to join in-flight refresh"),
        };
        let first = sample_backlog(4);
        cache.finish(gen0, t0, &BacklogOutcome::Ready(first.clone()));
        let _ = tx0.send(Some(BacklogOutcome::Ready(first)));
        match rx.borrow().as_ref() {
            Some(BacklogOutcome::Ready(backlog)) => assert_eq!(backlog.not_thought, 4),
            _ => panic!("expected joined waiter to receive ready backlog"),
        }

        let t_later = jiff::Timestamp::from_second(1_760_000_120).unwrap();
        let (gen1, _tx1) = match cache.lookup(t_later) {
            CacheLookup::StaleRefresh {
                backlog,
                generation,
                tx,
            } => {
                assert_eq!(backlog.not_thought, 4);
                (generation, tx)
            }
            _ => panic!("expected stale entry to return stale value and spawn one refresh"),
        };
        match cache.lookup(t_later) {
            CacheLookup::StalePending(backlog) => assert_eq!(backlog.not_thought, 4),
            _ => panic!("expected second stale caller to reuse stale value without second scan"),
        }
        cache.invalidate();
        cache.finish(gen1, t_later, &BacklogOutcome::Ready(sample_backlog(9)));
        assert!(
            cache.get(t_later).is_none(),
            "stale generation finishing after invalidate must not repopulate cache"
        );
    }

    #[test]
    fn media_backlog_cache_evicts_on_failure_and_bounds_stale_window() {
        let cache = std::sync::Arc::new(MediaBacklogCache::new());
        let t0 = jiff::Timestamp::from_second(1_760_000_000).unwrap();
        cache.put(t0, sample_backlog(2));

        let t_stale = jiff::Timestamp::from_second(1_760_000_120).unwrap();
        let (gen_err, _tx_err) = match cache.lookup(t_stale) {
            CacheLookup::StaleRefresh { generation, tx, .. } => (generation, tx),
            _ => panic!("expected stale refresh within max-stale window"),
        };
        cache.finish(
            gen_err,
            t_stale,
            &BacklogOutcome::Error(HealthError::internal("disk unreadable")),
        );
        assert!(
            matches!(cache.lookup(t_stale), CacheLookup::MissRefresh { .. }),
            "refresh error must evict stale entry so next caller surfaces the failure"
        );
        cache.invalidate();

        cache.put(t0, sample_backlog(3));
        let (gen_panic, _tx_panic) = match cache.lookup(t_stale) {
            CacheLookup::StaleRefresh { generation, tx, .. } => (generation, tx),
            _ => panic!("expected stale refresh before panic"),
        };
        cache.finish(gen_panic, t_stale, &BacklogOutcome::JoinFailed);
        assert!(
            matches!(cache.lookup(t_stale), CacheLookup::MissRefresh { .. }),
            "join failure/panic must evict stale entry"
        );
        cache.invalidate();

        cache.put(t0, sample_backlog(5));
        let (gen_drop, _tx_drop) = match cache.lookup(t_stale) {
            CacheLookup::StaleRefresh { generation, tx, .. } => (generation, tx),
            _ => panic!("expected stale refresh before drop"),
        };
        {
            let _slot = RefreshSlot {
                cache: std::sync::Arc::clone(&cache),
                generation: gen_drop,
                finished: false,
            };
        }
        assert!(
            matches!(cache.lookup(t_stale), CacheLookup::MissRefresh { .. }),
            "dropping an unfinished RefreshSlot must release in_flight and clear stale cache"
        );
        cache.invalidate();

        cache.put(t0, sample_backlog(6));
        let t_too_old = jiff::Timestamp::from_second(1_760_000_400).unwrap();
        assert!(
            matches!(cache.lookup(t_too_old), CacheLookup::MissRefresh { .. }),
            "entry beyond max-stale window must not be served stale"
        );
    }
}
