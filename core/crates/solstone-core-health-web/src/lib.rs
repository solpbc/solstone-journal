// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native routes for the Health Convey surface.

use axum::{
    Json, Router,
    extract::Extension,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::json;
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_convey_http::window_catalog::{response_locale, text};
use std::path::PathBuf;
use std::sync::Arc;

use jiff::Timestamp;

mod actions;
mod assets;
mod backlog;
mod brain;
mod brain_action;
mod host;
mod integrity;
mod journal_data;
mod logs;
pub mod search_index;
#[cfg(any(unix, windows))]
mod storage_privacy;
mod talent_failures;
mod work_view;

#[derive(Clone)]
pub struct Clock(Arc<dyn Fn() -> Timestamp + Send + Sync>);

impl Clock {
    pub fn real() -> Self {
        Self(Arc::new(Timestamp::now))
    }
    pub fn fixed(dt: Timestamp) -> Self {
        Self(Arc::new(move || dt))
    }
    pub fn new(now: impl Fn() -> Timestamp + Send + Sync + 'static) -> Self {
        Self(Arc::new(now))
    }
    pub fn now(&self) -> Timestamp {
        (self.0)()
    }
}

pub fn routes(journal_root: PathBuf) -> Router {
    routes_with_clock(journal_root, Clock::real())
}

pub fn routes_with_clock(journal_root: PathBuf, clock: Clock) -> Router {
    routes_with_clock_and_speech(
        journal_root,
        clock,
        solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
        Arc::new(solstone_core_system::speech_routing::DarkHostSpeechReadiness),
    )
}

pub fn routes_with_clock_and_speech(
    journal_root: PathBuf,
    clock: Clock,
    speech_catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    speech_readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
) -> Router {
    routes_with_clock_speech_and_ocr(
        journal_root,
        clock,
        speech_catalog,
        speech_readiness,
        Arc::new(solstone_core_system::ocr_packs::DarkHostOcrPackBackend { read_only: false }),
    )
}

pub fn routes_with_clock_speech_and_ocr(
    journal_root: PathBuf,
    clock: Clock,
    speech_catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    speech_readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
    ocr_backend: Arc<dyn solstone_core_system::ocr_packs::HostOcrPackBackend>,
) -> Router {
    let state_root = journal_root.clone();
    let state_clock = clock.clone();
    let media_root = journal_root.clone();
    let media_clock = clock.clone();
    let media_backlog_cache = Arc::new(journal_data::MediaBacklogCache::new());
    let report_cache = Arc::clone(&media_backlog_cache);
    let reprocess_cache = Arc::clone(&media_backlog_cache);
    let retry_work_cache = Arc::clone(&media_backlog_cache);
    let pause_backfill_cache = Arc::clone(&media_backlog_cache);
    let log_root = journal_root.clone();
    let info_root = journal_root.clone();
    let info_clock = clock.clone();
    let brain_root = journal_root.clone();
    let retry_root = journal_root.clone();
    let work_retry_root = journal_root.clone();
    let pause_backfill_root = journal_root.clone();
    let speech_root = journal_root.clone();
    let speech_clock = clock.clone();
    let speech_packs_root = journal_root.clone();
    let speech_packs_catalog = speech_catalog;
    let speech_packs_readiness = speech_readiness;
    let ocr_packs_root = journal_root.clone();
    let ocr_packs_backend = ocr_backend;
    let router = Router::new();
    #[cfg(any(unix, windows))]
    let router = router.merge(storage_privacy::routes(journal_root.clone()));
    router
        .route("/app/health/", get(assets::shell))
        .route("/app/health/workspace", get(assets::workspace))
        .route("/app/health/static/{*name}", get(assets::static_asset))
        .route(
            "/app/health/api/state",
            get(move |locale| {
                state(
                    state_root.clone(),
                    state_clock.clone(),
                    response_locale(locale),
                )
            })
            .layer(solstone_core_convey_http::coalesce::layer()),
        )
        .route(
            "/app/health/api/media-backlog",
            get(move |locale| {
                journal_data::media_backlog(
                    media_root.clone(),
                    media_clock.now(),
                    response_locale(locale),
                    Arc::clone(&media_backlog_cache),
                )
            })
            .layer(solstone_core_convey_http::coalesce::layer()),
        )
        .route(
            "/app/health/api/log",
            get(move |locale, query| logs::get(log_root.clone(), query, response_locale(locale))),
        )
        .route(
            "/app/health/api/info",
            get(move |basis, locale| info(info_root.clone(), info_clock.clone(), basis, locale)),
        )
        .route(
            "/app/health/api/speech-setup",
            get(move || speech_setup(speech_root.clone(), speech_clock.clone())),
        )
        .route(
            "/app/health/api/speech-packs",
            get(move || {
                speech_packs(
                    speech_packs_root.clone(),
                    speech_packs_catalog.clone(),
                    Arc::clone(&speech_packs_readiness),
                )
            }),
        )
        .route(
            "/app/health/api/ocr-packs",
            get(move || ocr_packs(ocr_packs_root.clone(), Arc::clone(&ocr_packs_backend))),
        )
        .route(
            "/app/health/api/brain/check",
            post(move |locale| actions::check_brain(brain_root.clone(), response_locale(locale))),
        )
        .route(
            "/app/health/api/retry-import",
            post(|locale, body| actions::retry_import(body, response_locale(locale))),
        )
        .route(
            "/app/health/api/reprocess",
            post(move |locale, body| {
                let cache = Arc::clone(&reprocess_cache);
                let root = retry_root.clone();
                async move {
                    let resp = actions::reprocess(root, body, response_locale(locale)).await;
                    cache.invalidate();
                    resp
                }
            }),
        )
        .route(
            "/app/health/api/retry-work",
            post(move |locale, body| {
                let cache = Arc::clone(&retry_work_cache);
                let root = work_retry_root.clone();
                async move {
                    let resp = actions::retry_work(root, body, response_locale(locale)).await;
                    cache.invalidate();
                    resp
                }
            }),
        )
        .route(
            "/app/health/api/work/pause-backfill",
            post(move |locale, body| {
                let cache = Arc::clone(&pause_backfill_cache);
                let root = pause_backfill_root.clone();
                async move {
                    let resp = actions::pause_backfill(root, body, response_locale(locale)).await;
                    cache.invalidate();
                    resp
                }
            }),
        )
        .merge(integrity::routes(journal_root.clone()))
        .merge(journal_data::api_router(journal_root, report_cache))
}

async fn speech_setup(root: PathBuf, clock: Clock) -> Response {
    spawn_blocking_response(OwnerReadRole::HealthSpeechSetup, move || {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        let presentation = solstone_core_system::speech_setup::read_speech_setup(
            &root,
            std::env::consts::OS,
            std::env::consts::ARCH,
            home.as_deref(),
            clock.now(),
        );
        Json(presentation).into_response()
    })
    .await
}

async fn speech_packs(
    root: PathBuf,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: Arc<dyn solstone_core_system::speech_routing::HostSpeechReadiness>,
) -> Response {
    spawn_blocking_response(OwnerReadRole::HealthSpeechPacks, move || {
        let config = solstone_core_journal_config::read_journal_config(&root)
            .ok()
            .and_then(|read| read.config);
        let payload = solstone_core_system::speech_routing::read_speech_packs_projection(
            &root,
            config.as_ref(),
            &catalog,
            readiness.as_ref(),
            &solstone_core_system::speech_routing::HostedSpeechCapabilities::production_default(),
            std::env::consts::OS,
            std::env::consts::ARCH,
        );
        Json(payload).into_response()
    })
    .await
}

async fn ocr_packs(
    root: PathBuf,
    backend: Arc<dyn solstone_core_system::ocr_packs::HostOcrPackBackend>,
) -> Response {
    spawn_blocking_response(OwnerReadRole::HealthOcrPacks, move || {
        let config = solstone_core_journal_config::read_journal_config(&root)
            .ok()
            .and_then(|read| read.config);
        let payload = backend.probe_health(&root, config.as_ref());
        Json(payload).into_response()
    })
    .await
}

/// Read-only journal-data health routes used by `solstone call health`.
pub fn api_router(journal_root: PathBuf) -> Router {
    journal_data::api_router(journal_root, Arc::default())
}

async fn state(root: PathBuf, clock: Clock, locale: &'static str) -> Response {
    spawn_blocking_response(OwnerReadRole::HealthState, move || {
        let now = clock.now();
        let (generated_at, backlog) = backlog::load(&root);
        // One rule with home and stats: before the nightly run's first chance,
        // a summary that doesn't exist yet is calm, not unclear.
        let owner_local = now
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(&root))
            .datetime();
        let not_yet = solstone_core_system_health::summary_not_yet(&root, owner_local);
        let eval = match not_yet {
            Some(not_yet) => solstone_core_system_health::not_yet_evaluation_in(not_yet, locale),
            None => solstone_core_system_health::evaluate_backlog_status_in(
                backlog.as_ref(),
                generated_at.as_deref(),
                now,
                owner_local,
                locale,
            ),
        };
        let mut search_index =
            search_index::evaluate_search_index_in(&root, &search_index::FsIndexMetadata, now, locale);
        // Before the first night, search makes no claim unless it is failing.
        if !matches!(search_index.state.as_str(), "failing" | "checking") {
            match not_yet {
                Some(solstone_core_system_health::NotYet::FirstNight) => {
                    search_index.text = text(locale, solstone_core_system_health::NOT_YET_SEARCH_ID);
                }
                // Nothing catches search up until processing is set up; the
                // verdict above already says so.
                Some(solstone_core_system_health::NotYet::AwaitingEngine(_)) => {
                    search_index.text = String::new();
                }
                None => {}
            }
        }
        let work = solstone_core_system::work_inventory::read(&root);
        let policy = solstone_core_system::work_policy::WorkPolicy::read(&root);
        let model_missing = policy.as_ref().is_ok_and(|policy| {
            matches!(policy.lane, solstone_core_system::work_policy::ThinkingLane::Unavailable)
        });
        let work_error = work.as_ref().err().cloned();
        // The page shows a held record only beside the inventory hold that
        // names it, so it reads retryable records only, skipping unretryable
        // and paused holds that render as day-level rows or stay hidden.
        let (retry_records, retry_errors) = solstone_core_system::work_retry::list_named(
            &root,
            work.as_ref()
                .ok()
                .and_then(Option::as_ref)
                .into_iter()
                .flat_map(|inventory| &inventory.holds)
                .filter(|hold| work_view::needs_retry_record(hold))
                .filter_map(|hold| hold.retry_unit.as_deref()),
        );
        let (history_confirmed, confirmation_available, backfill_paused, thinking_available) =
            policy
                .map(|p| {
                    (
                        p.history_confirmed,
                        matches!(
                            p.lane,
                            solstone_core_system::work_policy::ThinkingLane::OwnKeys
                        ),
                        p.backfill_paused,
                        !matches!(
                            p.lane,
                            solstone_core_system::work_policy::ThinkingLane::Unavailable
                        ),
                    )
                })
                .unwrap_or((false, false, false, false));
        let work_ok = work.ok().flatten();
        let index_pending = search_index.index.pending as u64;
        let mut backfill_view =
            work_view::backfill_summary(work_ok.as_ref(), backfill_paused, index_pending);
        backfill_view["model_missing"] = json!(model_missing);
        if !backfill_paused && let Some(inv) = work_ok.as_ref() {
            backfill_view["processing_wait"] = json!(work_view::processing_wait(&root, inv, now));
        }
        match solstone_core_system::backfill_span_state::read_failure(&root) {
            Ok(Some(err)) => {
                backfill_view["consolidation_error"] = json!(err);
                backfill_view["consolidation_error_kind"] = json!("failed");
            }
            Err(err) => {
                backfill_view["consolidation_error"] = json!(err);
                backfill_view["consolidation_error_kind"] = json!("unreadable");
            }
            Ok(None) => {}
        }
        if let Ok(Some(email)) = solstone_core_email::store::read_state_optional(&root)
            && email.phase != "disconnected"
        {
            backfill_view["email_needs_owner"] =
                json!(solstone_core_email::sync::file_history_needs_owner(&root, &email));
            backfill_view["email_exchanges_done"] = json!(email.file_history_done);
            backfill_view["email_exchanges_total"] = json!(email.file_history_total);
        }
        let (items, ok) = talent_failures::today(&root);
        let count = items.len();
        #[cfg(any(unix, windows))]
        let storage_privacy = storage_privacy::snapshot(&root, locale);
        #[cfg(not(any(unix, windows)))]
        let storage_privacy = serde_json::Value::Null;
        let integrity = solstone_core_system_health::read_integrity_receipt(&root);
        let journal_disk = integrity
            .journal_disk
            .clone()
            .or_else(|| solstone_core_system_health::read_journal_disk_status(&root));
        let mut payload = json!({
            "work": {
                "inventory": work_ok.map(work_view::summarize),
                "error": work_error,
                "retry_records": retry_records.into_iter().filter_map(|record| record.unit.id().ok().map(|id| json!({"id": id, "unit": record.unit, "reason": record.reason, "attempt": record.attempt}))).collect::<Vec<_>>(),
                "retry_errors": retry_errors,
                "history_confirmed": history_confirmed,
                "confirmation_available": confirmation_available,
                "thinking_available": thinking_available,
                "backfill": backfill_view,
            },
            "backlog": {
                "verdict": eval.verdict,
                "scope": text(locale, "journal.window.health.backlog.scope"),
                "not_yet": not_yet.map(solstone_core_system_health::NotYet::as_str),
                "degraded": not_yet.is_none() && backlog::is_degraded(backlog.as_ref()),
                "pending_days": eval.pending_days,
                "oldest_pending_day": eval.oldest_pending_day,
                "freshness": {
                    "state": eval.freshness.as_str(),
                    "generated_at": generated_at,
                },
                "unfinished_activities": eval.unfinished_activities,
                "stuck_rows": backlog::stuck_rows(backlog.as_ref(), locale),
                "copy": backlog::copy(locale),
            },
            "search_index": {
                "state": search_index.state,
                "text": search_index.text,
                "coverage": search_index.coverage,
                "observed_failure": search_index.observed_failure,
                "index_activity_at_ms": search_index.index_activity_at_ms,
                "index": search_index.index,
                "classification": search_index.classification,
            },
            "agent_errors": {
                "items": items,
                "ok": ok,
                "count": count,
                "label": errors_today_label(count, ok, locale),
            },
            "integrity": integrity,
            "journal_disk": journal_disk,
        });
        if !storage_privacy.is_null() { payload["storage_privacy"] = storage_privacy; }
        Json(payload).into_response()
    })
    .await
}

fn errors_today_label(count: usize, ok: bool, locale: &str) -> String {
    if ok && count == 1 {
        text(locale, "journal.window.health.agent.errors.one")
    } else {
        text(locale, "journal.window.health.agent.errors.many")
    }
}
async fn info(
    root: PathBuf,
    clock: Clock,
    basis: Option<Extension<solstone_core_convey_http::identity::AccessBasis>>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    let locale = response_locale(locale);
    spawn_blocking_response(OwnerReadRole::HealthInfo, move || {
        Json(
            json!({"hostname":host::hostname(),"brain":brain::snapshot_at(&root, locale, clock.now()),
            "local_tcp_programs": cfg!(any(target_os = "linux", target_os = "macos"))
                && matches!(basis, Some(Extension(solstone_core_convey_http::identity::AccessBasis::Localhost))),
            "host_capabilities": solstone_core_system::owner_host::capabilities()}),
        )
        .into_response()
    })
    .await
}

#[cfg(test)]
mod acceptance_tests;
#[cfg(test)]
mod corpus;
#[cfg(test)]
mod test_support;
