// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::body::Body;
use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_journal_config::owner_zone;

use crate::JournalRoot;
use crate::asset_response;
use crate::assets;

pub async fn shell() -> Response {
    asset_response("/static/shell.html")
}

pub async fn shell_for_day(Path(day): Path<String>) -> Response {
    if day.len() == 8 && day.bytes().all(|byte| byte.is_ascii_digit()) {
        return shell().await;
    }
    empty_day_not_found_response()
}

/// Match Python's bare `return "", 404`, deliberately unlike the HTML fallback.
fn empty_day_not_found_response() -> Response {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::empty())
        .expect("empty speakers day response builds")
}

pub async fn workspace() -> Response {
    asset_response("/app/speakers/workspace")
}

pub async fn who_is_this() -> Response {
    asset_response("/app/speakers/static/who_is_this.js")
}

/// State does no journal work, so its speaker filter name is always null. The
/// segments response, which already reads the journal's entities, names the
/// filtered speaker instead.
pub async fn state(
    Extension(journal): Extension<Arc<JournalRoot>>,
    locale: Option<Extension<ResponseLocale>>,
    fixed_clock: Option<Extension<crate::FixedClock>>,
) -> Response {
    let copy = assets::copy_tables(crate::window_catalog::response_locale(locale));
    let speaker_copy: Value =
        serde_json::from_str(copy.speakers).expect("generated speaker copy parses");
    let zone = owner_zone(&journal.0);
    let now = fixed_clock
        .and_then(|Extension(clock)| clock.0)
        .unwrap_or_else(Timestamp::now);
    let today = solstone_core_time::day_key(now.to_zoned_datetime(zone).date());
    Json(json!({
        "today": today,
        "owner_min_statements": 30,
        "owner_status_routing_tokens": {"candidate": "candidate", "confirmed": "confirmed", "identity_needed": crate::speakers_owner::OWNER_IDENTITY_NEEDED_STATUS},
        "not_in_new_voices_copy": copy.not_in_new_voices,
        "speaker_copy": speaker_copy,
        "speaker_filter_name": Value::Null,
    }))
    .into_response()
}

/// Run synchronous Speakers journal work off Convey's two async worker threads.
///
/// Mirrors [`solstone_core_convey_http::owner_read::spawn_blocking_response`]
/// for write and maintenance routes: a panic or cancelled join task returns an
/// empty `500 Internal Server Error` without unwinding an async worker.
pub(crate) async fn run_blocking(work: impl FnOnce() -> Response + Send + 'static) -> Response {
    match tokio::task::spawn_blocking(work).await {
        Ok(response) => response,
        Err(_) => solstone_core_convey_http::owner_read::join_failed(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use axum::response::IntoResponse;
    use tower::ServiceExt;

    struct EstablishedJournal(tempfile::TempDir);

    impl EstablishedJournal {
        fn new() -> Self {
            let dir = tempfile::TempDir::new_in("/var/tmp").expect("temporary journal creates");
            fs::create_dir(dir.path().join("config")).expect("config directory creates");
            fs::write(
                dir.path().join("config/journal.json"),
                br#"{"setup":{"completed_at":1767225600}}"#,
            )
            .expect("journal config writes");
            Self(dir)
        }
    }

    async fn get(app: axum::Router, path: &str) -> axum::response::Response {
        app.oneshot(
            Request::get(path)
                .body(Body::empty())
                .expect("request builds"),
        )
        .await
        .expect("router responds")
    }

    #[tokio::test]
    async fn speakers_day_matches_python_empty_and_shell_responses() {
        let journal = EstablishedJournal::new();
        let app = crate::router(journal.0.path().to_path_buf());

        let invalid = get(app.clone(), "/app/speakers/notaday").await;
        assert_eq!(invalid.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            invalid.headers()["content-type"],
            "text/html; charset=utf-8"
        );
        assert!(
            to_bytes(invalid.into_body(), usize::MAX)
                .await
                .expect("invalid day body reads")
                .is_empty()
        );

        let valid = get(app.clone(), "/app/speakers/20260731").await;
        assert_eq!(valid.status(), StatusCode::OK);
        let valid_body = to_bytes(valid.into_body(), usize::MAX)
            .await
            .expect("valid day body reads");

        let shell = get(app, "/app/speakers/").await;
        assert_eq!(shell.status(), StatusCode::OK);
        let shell_body = to_bytes(shell.into_body(), usize::MAX)
            .await
            .expect("shell body reads");
        assert_eq!(valid_body, shell_body);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn run_blocking_keeps_two_async_workers_free() {
        struct HoldGate {
            state: Mutex<(usize, bool)>,
            cvar: Condvar,
        }
        struct ReleaseOnDrop(Arc<HoldGate>);
        impl Drop for ReleaseOnDrop {
            fn drop(&mut self) {
                let mut guard = self.0.state.lock().expect("gate lock");
                guard.1 = false;
                self.0.cvar.notify_all();
            }
        }

        let gate = Arc::new(HoldGate {
            state: Mutex::new((0, true)),
            cvar: Condvar::new(),
        });
        let release = ReleaseOnDrop(Arc::clone(&gate));

        let mut tasks = Vec::new();
        for _ in 0..2 {
            let g = Arc::clone(&gate);
            tasks.push(tokio::spawn(async move {
                super::run_blocking(move || {
                    let mut guard = g.state.lock().expect("gate lock");
                    guard.0 += 1;
                    g.cvar.notify_all();
                    while guard.1 {
                        guard = g.cvar.wait(guard).expect("gate wait");
                    }
                    StatusCode::OK.into_response()
                })
                .await
            }));
        }

        // Wait on a blocking thread so we never occupy one of the 2 async workers.
        let wait_gate = Arc::clone(&gate);
        tokio::task::spawn_blocking(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut guard = wait_gate.state.lock().expect("gate lock");
            while guard.0 < 2 {
                let remaining = deadline.saturating_duration_since(Instant::now());
                assert!(
                    !remaining.is_zero(),
                    "timed out waiting for 2 blocking tasks to enter (saw {})",
                    guard.0
                );
                let (next, _) = wait_gate
                    .cvar
                    .wait_timeout(guard, remaining)
                    .expect("wait_timeout");
                guard = next;
            }
        })
        .await
        .expect("wait task");

        // While both blocking closures stay parked, an async task on the 2-worker
        // runtime completes immediately.
        let async_ok = tokio::time::timeout(
            Duration::from_secs(2),
            tokio::spawn(async { StatusCode::OK }),
        )
        .await
        .expect("async worker must not be starved by run_blocking")
        .expect("async task joins");
        assert_eq!(async_ok, StatusCode::OK);

        drop(release);
        for task in tasks {
            let response = task.await.expect("blocking handler joins");
            assert_eq!(response.status(), StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn run_blocking_maps_panic_to_empty_500() {
        let response = super::run_blocking(|| -> axum::response::Response {
            panic!("intentional test panic inside run_blocking");
        })
        .await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("empty body reads");
        assert!(
            body.is_empty(),
            "expected empty 500 body from join_failed(), got {} bytes",
            body.len()
        );
    }
}
