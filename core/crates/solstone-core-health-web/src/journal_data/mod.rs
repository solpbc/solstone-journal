// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only journal-data routes behind `solstone call health`.

use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::{
    Json, Router,
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{
    OwnerReadRole, spawn_blocking_response, spawn_blocking_work,
};
use solstone_core_convey_http::window_catalog::{ENGLISH, text};

mod pipeline;
pub(crate) mod report;

#[cfg(all(test, feature = "full-tests"))]
pub(crate) use report::build_health_report;
pub(crate) use report::{HealthError, resolve_day, resolve_range};

#[derive(Debug, Deserialize)]
struct DayQuery {
    day: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RangeQuery {
    day_from: Option<String>,
    day_to: Option<String>,
}

pub(crate) fn api_router(journal_root: PathBuf, cache: Arc<MediaBacklogCache>) -> Router {
    let summary_cache = Arc::clone(&cache);
    let full_cache = Arc::clone(&cache);
    let summary_root = journal_root.clone();
    let full_root = journal_root.clone();
    let range_root = journal_root.clone();
    Router::new()
        .route(
            "/api/health/summary",
            get(move |query| summary(summary_root.clone(), query, summary_cache.clone())),
        )
        .route(
            "/api/health/full",
            get(move |query| summary(full_root.clone(), query, full_cache.clone())),
        )
        .route(
            "/api/health/range",
            get(move |query| for_range(range_root.clone(), query, cache.clone())),
        )
        .route(
            "/api/health/pipeline",
            get(move |query| pipeline_route(journal_root.clone(), query)),
        )
}

async fn summary(
    root: PathBuf,
    Query(query): Query<DayQuery>,
    cache: Arc<MediaBacklogCache>,
) -> Response {
    let now = owner_now(&root);
    let day_res = query.day.as_deref().map(resolve_day).transpose();
    let day_opt = match day_res {
        Ok(day) => day,
        Err(err) => return error_response(err),
    };
    let day = day_opt.unwrap_or_else(|| now.date());
    report_for(root, (day, day), now, cache, OwnerReadRole::HealthSummary).await
}

const MEDIA_BACKLOG_CACHE_TTL: Duration = Duration::from_secs(60);

#[derive(Debug, serde::Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum BacklogReading {
    Checking,
    #[serde(untagged)]
    Ready(report::SegmentBacklogHealth),
}

#[derive(Clone)]
struct CachedMediaBacklog {
    inserted: Instant,
    scan_seconds: u64,
    clock_now: jiff::Timestamp,
    backlog: report::SegmentBacklogHealth,
}

type BacklogResult = Result<CachedMediaBacklog, HealthError>;
type BacklogWaiter = tokio::sync::watch::Receiver<Option<BacklogResult>>;

#[derive(Default)]
struct MediaBacklogState {
    generation: u64,
    cached: Option<CachedMediaBacklog>,
    in_flight: Option<BacklogWaiter>,
}

enum CacheLookup {
    Ready(report::SegmentBacklogHealth),
    Waiting(BacklogWaiter),
}

#[derive(Default)]
pub(crate) struct MediaBacklogCache {
    state: Mutex<MediaBacklogState>,
}

impl MediaBacklogCache {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn invalidate(&self) {
        *self.state.lock().unwrap() = MediaBacklogState::default();
    }

    // Retain the receiver until someone reads the result, even if the first
    // caller left. Invalidation drops the receiver, including late failures.
    fn lookup(
        &self,
        root: &std::path::Path,
        now: jiff::Timestamp,
    ) -> Result<CacheLookup, HealthError> {
        let mut state = self.state.lock().unwrap();
        let generation = whole_journal_restore_generation(root);
        if state.generation != generation {
            *state = MediaBacklogState {
                generation,
                ..Default::default()
            };
        }
        if let Some(rx) = &state.in_flight {
            let result = rx.borrow().clone();
            if let Some(result) = result {
                state.in_flight = None;
                state.cached = None;
                state.cached = Some(result?);
            } else if rx.has_changed().is_err() && rx.borrow().is_none() {
                state.in_flight = None;
                state.cached = None;
                return Err(HealthError::JoinFailed);
            }
        }
        if let Some(cached) = &state.cached
            && cached.inserted.elapsed() < MEDIA_BACKLOG_CACHE_TTL
            && now.as_second().abs_diff(cached.clock_now.as_second())
                < MEDIA_BACKLOG_CACHE_TTL.as_secs() + cached.scan_seconds
        {
            return Ok(CacheLookup::Ready(cached.backlog.clone()));
        }
        let rx = state
            .in_flight
            .get_or_insert_with(|| {
                let (tx, rx) = tokio::sync::watch::channel(None);
                let root = root.to_owned();
                spawn_blocking_work(OwnerReadRole::HealthMediaBacklog, move || {
                    let started = Instant::now();
                    let result = report::read_segment_backlog_health(&root, now).map(|backlog| {
                        CachedMediaBacklog {
                            inserted: Instant::now(),
                            scan_seconds: started.elapsed().as_secs(),
                            clock_now: now,
                            backlog,
                        }
                    });
                    let _ = tx.send(Some(result));
                });
                rx
            })
            .clone();
        if let Some(cached) = &state.cached {
            let mut backlog = cached.backlog.clone();
            backlog.refreshing_age_seconds =
                Some(now.as_second().abs_diff(cached.clock_now.as_second()));
            return Ok(CacheLookup::Ready(backlog));
        }
        Ok(CacheLookup::Waiting(rx))
    }

    async fn read(
        &self,
        root: &std::path::Path,
        now: jiff::Timestamp,
    ) -> Result<BacklogReading, HealthError> {
        let mut rx = match self.lookup(root, now)? {
            CacheLookup::Ready(backlog) => return Ok(BacklogReading::Ready(backlog)),
            CacheLookup::Waiting(rx) => rx,
        };
        if tokio::time::timeout(Duration::from_millis(250), rx.changed())
            .await
            .is_err()
        {
            return Ok(BacklogReading::Checking);
        }
        // Recheck the generation and the active channel before serving anything.
        Ok(match self.lookup(root, now)? {
            CacheLookup::Ready(backlog) => BacklogReading::Ready(backlog),
            CacheLookup::Waiting(_) => BacklogReading::Checking,
        })
    }
}

pub(crate) async fn media_backlog(
    root: PathBuf,
    now: jiff::Timestamp,
    locale: &'static str,
    cache: Arc<MediaBacklogCache>,
) -> Response {
    match cache.read(&root, now).await {
        Ok(backlog) => Json(serde_json::json!({"segment_backlog": backlog})).into_response(),
        Err(error) => error_response_in(error, locale),
    }
}

async fn report_for(
    root: PathBuf,
    range: (jiff::civil::Date, jiff::civil::Date),
    now: jiff::ZonedDateTime,
    cache: Arc<MediaBacklogCache>,
    role: OwnerReadRole,
) -> Response {
    // Finish the foreground log reads before a cold media walk competes for I/O.
    let started = now.timestamp();
    let journal = root.clone();
    let mut report = match spawn_blocking_work(role, move || {
        report::report_with_backlog(&journal, range, &now, BacklogReading::Checking)
    })
    .await
    {
        Ok(Ok(report)) => report,
        Ok(Err(error)) => return error_response(error),
        Err(_) => return solstone_core_convey_http::owner_read::join_failed(),
    };
    report.segment_backlog = match cache.read(&root, started).await {
        Ok(reading) => reading,
        Err(error) => return error_response(error),
    };
    Json(report).into_response()
}

async fn for_range(
    root: PathBuf,
    Query(query): Query<RangeQuery>,
    cache: Arc<MediaBacklogCache>,
) -> Response {
    let now = owner_now(&root);
    let range = match resolve_range(query.day_from.as_deref(), query.day_to.as_deref(), &now) {
        Ok(range) => range,
        Err(err) => return error_response(err),
    };
    report_for(root, range, now, cache, OwnerReadRole::HealthRange).await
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

fn error_response(error: HealthError) -> Response {
    error_response_in(error, ENGLISH)
}

fn error_response_in(error: HealthError, locale: &str) -> Response {
    match error {
        HealthError::JoinFailed => solstone_core_convey_http::owner_read::join_failed(),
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
            refreshing_age_seconds: None,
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
    fn concurrent_misses_and_stale_readers_share_the_scan_then_retry_a_closed_channel() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(1)
            .enable_time()
            .build()
            .unwrap();
        runtime.block_on(async {
            let root = tempfile::tempdir().unwrap();
            let cache = MediaBacklogCache::new();
            let now = jiff::Timestamp::now();
            let (tx, rx) = tokio::sync::watch::channel(None);
            cache.state.lock().unwrap().in_flight = Some(rx);
            drop(tx);
            assert!(cache.read(root.path(), now).await.is_err());
            for stale in [false, true] {
                // Keep the scan queued while two callers ask.
                let (release, wait) = std::sync::mpsc::channel();
                let blocker =
                    tokio::task::spawn_blocking(move || wait.recv_timeout(Duration::from_secs(5)));
                if stale {
                    cache.state.lock().unwrap().cached = Some(CachedMediaBacklog {
                        clock_now: now
                            .checked_sub(jiff::SignedDuration::from_hours(24))
                            .unwrap(),
                        inserted: Instant::now(),
                        scan_seconds: 0,
                        backlog: sample_backlog(42),
                    });
                }
                let lookup = || {
                    let answer = cache.lookup(root.path(), now).unwrap();
                    if stale {
                        let CacheLookup::Ready(last) = answer else {
                            panic!("missing stale reading")
                        };
                        assert_eq!(last.refreshing_age_seconds, Some(86400));
                    } else {
                        assert!(matches!(answer, CacheLookup::Waiting(_)));
                    }
                    cache.state.lock().unwrap().in_flight.clone().unwrap()
                };
                let mut first = lookup();
                assert!(first.same_channel(&lookup()));
                release.send(()).unwrap();
                blocker.await.unwrap().unwrap();
                first.changed().await.unwrap();
                let BacklogReading::Ready(answer) = cache.read(root.path(), now).await.unwrap()
                else {
                    panic!("no result")
                };
                assert_eq!(answer.not_thought, 0);
                assert_eq!(answer.refreshing_age_seconds, None);
                assert!(cache.state.lock().unwrap().in_flight.is_none());
            }
        });
    }

    #[tokio::test]
    async fn daily_reader_sees_last_zero_then_a_new_result_or_a_failure() {
        let root = tempfile::tempdir().unwrap();
        let cache = MediaBacklogCache::new();
        let now = jiff::Timestamp::from_second(1_760_000_000).unwrap();
        let old = now
            .checked_sub(jiff::SignedDuration::from_hours(24))
            .unwrap();
        let (tx, rx) = tokio::sync::watch::channel(None);
        let reading = |not_thought| CachedMediaBacklog {
            backlog: sample_backlog(not_thought),
            clock_now: now,
            inserted: Instant::now(),
            scan_seconds: 0,
        };
        *cache.state.lock().unwrap() = MediaBacklogState {
            cached: Some(CachedMediaBacklog {
                clock_now: old,
                ..reading(0)
            }),
            in_flight: Some(rx),
            generation: whole_journal_restore_generation(root.path()),
        };
        let BacklogReading::Ready(last) = cache.read(root.path(), now).await.unwrap() else {
            panic!("lost previous answer")
        };
        assert_eq!(last.refreshing_age_seconds, Some(86400));
        assert_eq!(last.not_thought, 0);
        tx.send(Some(Ok(reading(4)))).unwrap();
        let BacklogReading::Ready(next) = cache.read(root.path(), now).await.unwrap() else {
            panic!("lost completed answer")
        };
        assert_eq!(next.not_thought, 4);
        assert_eq!(next.refreshing_age_seconds, None);
        let (tx, rx) = tokio::sync::watch::channel(None);
        cache.state.lock().unwrap().in_flight = Some(rx);
        tx.send(Some(Err(HealthError::internal("unreadable"))))
            .unwrap();
        assert!(cache.read(root.path(), now).await.is_err());
        assert!(cache.state.lock().unwrap().cached.is_none());
    }

    #[tokio::test]
    async fn cold_result_survives_timeout_but_not_restore() {
        let root = tempfile::tempdir().unwrap();
        let cache = MediaBacklogCache::new();
        let now = jiff::Timestamp::now();
        let (tx, rx) = tokio::sync::watch::channel(None);
        let generation = whole_journal_restore_generation(root.path());
        *cache.state.lock().unwrap() = MediaBacklogState {
            generation,
            cached: None,
            in_flight: Some(rx),
        };
        assert!(matches!(
            cache.read(root.path(), now).await.unwrap(),
            BacklogReading::Checking
        ));
        tx.send(Some(Ok(CachedMediaBacklog {
            inserted: Instant::now(),
            scan_seconds: 0,
            clock_now: now,
            backlog: sample_backlog(42),
        })))
        .unwrap();
        drop(tx);
        let BacklogReading::Ready(delivered) = cache.read(root.path(), now).await.unwrap() else {
            panic!("lost the slow answer")
        };
        assert_eq!(delivered.not_thought, 42);
        cache.state.lock().unwrap().generation += 1;
        assert!(matches!(
            cache.lookup(root.path(), now).unwrap(),
            CacheLookup::Waiting(_)
        ));
        assert!(cache.state.lock().unwrap().cached.is_none());
    }

    #[tokio::test]
    async fn invalidation_discards_a_running_scan_and_pending_has_no_counts() {
        let cache = MediaBacklogCache::new();
        let (tx, rx) = tokio::sync::watch::channel(None);
        cache.state.lock().unwrap().in_flight = Some(rx);
        cache.invalidate();
        assert!(tx.is_closed());
        assert_eq!(
            serde_json::to_value(BacklogReading::Checking).unwrap(),
            serde_json::json!({"state":"checking"})
        );
    }
}
