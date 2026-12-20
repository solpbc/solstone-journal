// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Think-CLI scheduling adapter for the private daily Glow words talent.
//!
//! All context gathering, adaptive half-life decay, normalization, and private
//! persistence under `config/glow/` live in `solstone_core_talent_runtime::glow_words`.
//! This module coordinates ordering with `daily_lifecycle` and non-blocking
//! background execution after `WorkDiscovery` passes.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::Timestamp;
use solstone_core_journal_io::{
    DayMarkerPairStatus, HealthMarkerKind, HealthMarkerState, day_marker_pair_status,
    read_health_marker,
};
use solstone_core_segment::{day_holds_nothing_the_owner_did, list_segments};
use solstone_core_talent_runtime::glow_words::{
    PostDiscoveryAction, default_cancellable_executor, local_yesterday, plan_post_discovery_action,
    refresh_after_daily_with_executor, refresh_for_day_with_executor, run_quiet_tick,
};

#[cfg(test)]
type TestExecutor = Arc<dyn solstone_core_generate::GenerateExecutor>;

#[cfg(test)]
std::thread_local! {
    static TEST_EXECUTOR: std::cell::RefCell<Option<TestExecutor>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) struct TestExecutorGuard {
    prev: Option<TestExecutor>,
}

#[cfg(test)]
impl Drop for TestExecutorGuard {
    fn drop(&mut self) {
        let prev = self.prev.take();
        TEST_EXECUTOR.with(|slot| {
            *slot.borrow_mut() = prev;
        });
    }
}

#[cfg(test)]
pub(crate) fn install_test_executor(
    executor: Arc<dyn solstone_core_generate::GenerateExecutor>,
) -> TestExecutorGuard {
    let prev = TEST_EXECUTOR.with(|slot| slot.borrow_mut().replace(executor));
    TestExecutorGuard { prev }
}

#[cfg(test)]
fn current_test_executor() -> Option<TestExecutor> {
    TEST_EXECUTOR.with(|slot| slot.borrow().clone())
}

/// Whether `yesterday` has owner-created segments that still await daily
/// lifecycle completion before Glow words should run.
///
/// Returns `false` when `chronicle/<yesterday>` does not exist or has zero
/// segments, when the day holds only non-owner records (body/calendar/etc.),
/// or once a current `daily.updated` health marker is present.
pub(crate) fn yesterday_awaits_daily(journal: &Path, yesterday: &str) -> bool {
    let Ok(segments) = list_segments(journal, yesterday) else {
        // `list_segments` already returns `Ok(Vec::new())` when the day folder
        // does not exist; an `Err` means the directory was unreadable, so fail
        // closed rather than tending an unreadable day.
        log::warn!("glow words: chronicle segments unreadable");
        return true;
    };
    if segments.is_empty() || day_holds_nothing_the_owner_did(journal, yesterday) {
        return false;
    }
    let has_daily_marker = matches!(
        read_health_marker(journal, yesterday, HealthMarkerKind::Daily),
        Ok(HealthMarkerState::Versioned { .. } | HealthMarkerState::LegacyEmpty { .. })
    );
    let pair_complete = matches!(
        day_marker_pair_status(journal, yesterday),
        Ok(DayMarkerPairStatus::Complete)
    );
    !(has_daily_marker && pair_complete)
}

/// Tend Glow words after `daily_lifecycle` completes `completed_day`.
pub(crate) fn refresh_after_daily(
    journal: &Path,
    completed_day: &str,
    now: Timestamp,
    cancel_checkpoint: Arc<dyn Fn() -> bool + Send + Sync>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    if local_yesterday(journal, now).as_deref() != Some(completed_day) {
        return Ok(());
    }
    #[cfg(test)]
    if let Some(executor) = current_test_executor() {
        return refresh_after_daily_with_executor(
            journal,
            completed_day,
            now,
            executor.as_ref(),
            checkpoint,
        )
        .map(|_| ());
    }
    let executor = default_cancellable_executor(journal, move || cancel_checkpoint())?;
    refresh_after_daily_with_executor(journal, completed_day, now, &executor, checkpoint)
        .map(|_| ())
}

struct InflightGuard(Arc<AtomicBool>);

impl Drop for InflightGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Owned background worker slot for non-quiet post-discovery Glow words runs.
///
/// Held on the `journal-work-discovery` stack so dropping it on loop exit
/// cancels any in-flight `solstone-core generate --one-shot` child and joins
/// the worker thread before `WorkDiscovery::shutdown_checked()` drops its
/// `checkpoint` target-use guard.
#[derive(Default)]
pub(crate) struct GlowWordsWorker {
    inflight: Arc<AtomicBool>,
    local_stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl Drop for GlowWordsWorker {
    fn drop(&mut self) {
        self.local_stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl GlowWordsWorker {
    fn reap_finished(&mut self) {
        if self
            .handle
            .as_ref()
            .is_some_and(std::thread::JoinHandle::is_finished)
            && let Some(handle) = self.handle.take()
        {
            let _ = handle.join();
        }
    }

    /// Run after a `WorkDiscovery` pass (outside the measured `pass` duration).
    ///
    /// Quiet decay / crash-recovery ticks run inline (<5 ms, 0 model calls).
    /// Non-quiet inference runs on at most one non-overlapping owned thread
    /// whose child process is cancellable and joined when `WorkDiscovery`
    /// shuts down.
    pub(crate) fn after_discovery_pass(
        &mut self,
        journal: &Path,
        now: Timestamp,
        worker_stop: &Arc<AtomicBool>,
        checkpoint: &Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    ) {
        self.reap_finished();
        if self.inflight.load(Ordering::Acquire) {
            return;
        }
        let Some(yesterday) = local_yesterday(journal, now) else {
            return;
        };
        let awaits_daily = yesterday_awaits_daily(journal, &yesterday);
        match plan_post_discovery_action(journal, now, awaits_daily) {
            PostDiscoveryAction::None => {}
            PostDiscoveryAction::QuietTick => {
                let combined = || {
                    if worker_stop.load(Ordering::Acquire) {
                        Err("work discovery stopped".to_owned())
                    } else {
                        checkpoint()
                    }
                };
                if run_quiet_tick(journal, now, awaits_daily, &combined).is_err() {
                    log::warn!("daily glow words deferred");
                }
            }
            PostDiscoveryAction::NeedsInference => {
                if self
                    .inflight
                    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                    .is_err()
                {
                    return;
                }
                if let Some(previous) = self.handle.take() {
                    let _ = previous.join();
                }
                let journal_owned = journal.to_path_buf();
                let stop_flag = Arc::clone(worker_stop);
                let local_stop = Arc::clone(&self.local_stop);
                // Safe to hold a strong clone: `GlowWordsWorker::drop` cancels
                // the worker and joins this handle before `journal-work-discovery`
                // exits, keeping `checkpoint`'s target-use guard held across all
                // journal reads/writes and child execution.
                let cp = Arc::clone(checkpoint);
                let cp_cancel = Arc::clone(checkpoint);
                let stop_cancel = Arc::clone(worker_stop);
                let local_cancel = Arc::clone(&self.local_stop);
                let guard = InflightGuard(Arc::clone(&self.inflight));
                #[cfg(test)]
                let test_executor = current_test_executor();
                let spawned = std::thread::Builder::new()
                    .name("journal-glow-words".into())
                    .spawn(move || {
                        let _guard = guard;
                        let combined = || {
                            if local_stop.load(Ordering::Acquire)
                                || stop_flag.load(Ordering::Acquire)
                            {
                                Err("work discovery stopped".to_owned())
                            } else {
                                cp()
                            }
                        };
                        if combined().is_err() {
                            return;
                        }
                        #[cfg(test)]
                        if let Some(executor) = test_executor {
                            if refresh_for_day_with_executor(
                                &journal_owned,
                                &yesterday,
                                now,
                                executor.as_ref(),
                                &combined,
                            )
                            .is_err()
                            {
                                log::warn!("daily glow words deferred");
                            }
                            return;
                        }
                        let is_cancelled = move || {
                            local_cancel.load(Ordering::Acquire)
                                || stop_cancel.load(Ordering::Acquire)
                                || cp_cancel().is_err()
                        };
                        let Ok(executor) =
                            default_cancellable_executor(&journal_owned, is_cancelled)
                        else {
                            log::warn!("daily glow words deferred");
                            return;
                        };
                        if refresh_for_day_with_executor(
                            &journal_owned,
                            &yesterday,
                            now,
                            &executor,
                            &combined,
                        )
                        .is_err()
                        {
                            log::warn!("daily glow words deferred");
                        }
                    });
                match spawned {
                    Ok(handle) => self.handle = Some(handle),
                    Err(_) => log::warn!("daily glow words deferred"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fs;

    use axum::body::{Body, to_bytes};
    use axum::http::{Request, header};
    use serde_json::{Value, json};
    use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
    use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows};
    use solstone_core_generate::{
        ClientError, GenerateRequest, GenerateResponse, GeneratedResponse, RefusalReason,
        RefusedResponse,
    };
    use solstone_core_journal_io::{bump_stream_marker, publish_daily_marker_if_current};
    use solstone_core_sol_link::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
    use solstone_core_talent_runtime::glow_words::decay::{
        LedgerEntry, WordKind, WordsLedger, project_current_words,
    };
    use solstone_core_talent_runtime::glow_words::store::{
        WordsState, current_path, ledger_path, state_path, words_dir,
    };
    use tower::ServiceExt;

    fn generated_ok(text: String) -> Result<GenerateResponse, ClientError> {
        Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text,
            model: "test-model".to_owned(),
            usage: json!({}),
            finish_reason: "stop".to_owned(),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        })))
    }

    fn refused() -> Result<GenerateResponse, ClientError> {
        Ok(GenerateResponse::Refused(RefusedResponse {
            id: None,
            reason: RefusalReason::ProviderResponseInvalid,
            reason_code: None,
            retryable: true,
            blocking: false,
            reset_at_ms: None,
            provider: Some("test".to_owned()),
            detail: "unavailable".to_owned(),
        }))
    }

    #[test]
    fn yesterday_awaits_daily_handles_absent_body_only_pending_and_complete() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let day = "20261205";

        // Absent chronicle/<day> directory: does NOT wait for daily (quiet day).
        assert!(!yesterday_awaits_daily(root, day));

        // Body-only segment: holds nothing the owner did -> does NOT wait for daily.
        let body_seg = root.join(format!("chronicle/{day}/import.apple_health/080000_3600"));
        fs::create_dir_all(&body_seg).unwrap();
        let row = BodyRow::new(
            RowKind::Reading,
            "r1".into(),
            "apple_health",
            "sleep",
            "Sleep".into(),
        );
        fs::write(body_seg.join("body.jsonl"), encode_rows(&[row])).unwrap();
        assert!(!yesterday_awaits_daily(root, day));

        // Owner audio segment without daily marker -> awaits daily.
        let audio_seg = root.join(format!("chronicle/{day}/watch_audio/090000_300"));
        fs::create_dir_all(&audio_seg).unwrap();
        fs::write(audio_seg.join("transcript.jsonl"), "{\"text\":\"hello\"}\n").unwrap();
        let gen_num = bump_stream_marker(root, day).unwrap();
        assert!(yesterday_awaits_daily(root, day));

        // Publish matching daily marker -> no longer awaits daily.
        publish_daily_marker_if_current(root, day, gen_num, "fp-1", || Ok("fp-1".to_owned()))
            .unwrap();
        assert!(!yesterday_awaits_daily(root, day));
    }

    #[test]
    fn after_discovery_pass_runs_quiet_tick_inline_for_absent_yesterday_dir() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"name":"Samantha Lee","timezone":"America/Denver"}}"#,
        )
        .unwrap();
        fs::create_dir_all(words_dir(root)).unwrap();
        let seed = WordsLedger {
            version: 1,
            last_tended_day: Some("20261201".to_owned()),
            entries: vec![LedgerEntry {
                word: "maya".to_owned(),
                kind: WordKind::Person,
                importance: 0.88,
                first_seen: "20261120".to_owned(),
                last_seen: "20261201".to_owned(),
                days_seen: 7,
                history: vec![],
                entity_id: None,
                display: None,
            }],
        };
        fs::write(ledger_path(root), serde_json::to_vec(&seed).unwrap()).unwrap();
        fs::write(
            current_path(root),
            serde_json::to_vec(&project_current_words(&seed)).unwrap(),
        )
        .unwrap();
        fs::write(
            state_path(root),
            serde_json::to_vec(&WordsState {
                version: 1,
                last_tended_day: Some("20261201".to_owned()),
                ..WordsState::default()
            })
            .unwrap(),
        )
        .unwrap();

        let stop = Arc::new(AtomicBool::new(false));
        let cp: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(|| Ok(()));
        let mut worker = GlowWordsWorker::default();
        let now: Timestamp = "2026-12-09T15:00:00Z".parse().unwrap();

        worker.after_discovery_pass(root, now, &stop, &cp);
        assert!(!worker.inflight.load(Ordering::Acquire));
        let state: WordsState =
            serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
        assert_eq!(state.last_tended_day.as_deref(), Some("20261208"));
        let words: Vec<String> =
            serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
        assert_eq!(words, vec!["maya"]);
    }

    #[test]
    fn refresh_after_daily_short_circuits_historical_day_without_executor() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"name":"Samantha Lee","timezone":"America/Denver"}}"#,
        )
        .unwrap();
        let now: Timestamp = "2026-12-09T15:00:00Z".parse().unwrap();
        refresh_after_daily(root, "20261101", now, Arc::new(|| false), &|| Ok(())).unwrap();
        assert!(!state_path(root).exists());
        assert!(!words_dir(root).exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn glow_words_worker_holds_checkpoint_until_drop_cancels_and_joins() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"name":"Samantha Lee","timezone":"America/Denver"}}"#,
        )
        .unwrap();
        let facet = root.join("facets/personal");
        fs::create_dir_all(facet.join("experiences")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();
        fs::write(
            facet.join("experiences/20261208.jsonl"),
            format!(
                "{}\n",
                json!({
                    "id": "e_join",
                    "primary_facet": "personal",
                    "anchor_day": "20261208",
                    "started_at": "2026-12-08T10:00:00-07:00",
                    "ended_at": "2026-12-08T11:00:00-07:00",
                    "title": "Morning cedar walk",
                    "summary": "Walked under cedar pines with Maya."
                })
            ),
        )
        .unwrap();

        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let release_rx = std::sync::Mutex::new(release_rx);
        let _guard = install_test_executor(Arc::new(move |_: &GenerateRequest| {
            let _ = entered_tx.send(());
            let _ = release_rx.lock().unwrap().recv();
            generated_ok(
                json!({
                    "words": [{"word": "cedar pines", "importance": "medium", "kind": "moment"}],
                    "refine": [],
                    "drop": []
                })
                .to_string(),
            )
        }));

        let stop = Arc::new(AtomicBool::new(false));
        let cp: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(|| Ok(()));
        let mut worker = GlowWordsWorker::default();
        let inflight = Arc::clone(&worker.inflight);
        let now: Timestamp = "2026-12-09T15:00:00Z".parse().unwrap();

        worker.after_discovery_pass(root, now, &stop, &cp);
        entered_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("worker entered executor");

        // While the worker is running, checkpoint is strongly held across journal I/O.
        assert!(Arc::strong_count(&cp) > 1);
        let state_before_drop = fs::read(state_path(root)).unwrap();

        // Dropping the worker (as WorkDiscovery::shutdown_checked does on loop exit)
        // signals local_stop, joins the thread, releases checkpoint, and writes nothing.
        let local_stop_probe = Arc::clone(&worker.local_stop);
        let unblocker = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while !local_stop_probe.load(Ordering::Acquire) {
                assert!(
                    std::time::Instant::now() < deadline,
                    "GlowWordsWorker::drop did not set local_stop"
                );
                std::thread::yield_now();
            }
            let _ = release_tx.send(());
        });
        drop(worker);
        unblocker.join().unwrap();

        assert!(!inflight.load(Ordering::Acquire));
        assert_eq!(Arc::strong_count(&cp), 1);
        assert!(!words_dir(root).exists());
        assert_eq!(fs::read(state_path(root)).unwrap(), state_before_drop);
    }

    #[test]
    fn real_ingest_bundle_roundtrip_failed_first_run_and_256_cap_48_utf16() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"name":"Samantha Lee","timezone":"America/Denver"}}"#,
        )
        .unwrap();
        let facet = root.join("facets/personal");
        fs::create_dir_all(facet.join("experiences")).unwrap();
        fs::write(facet.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();

        let exact_48 = format!("a {}", "🌙".repeat(23));
        assert_eq!(exact_48.encode_utf16().count(), 48);

        let mut model_items = Vec::new();
        model_items.push(json!({"word": exact_48, "importance": "high", "kind": "moment"}));
        let mut exp_lines = Vec::new();
        exp_lines.push(
            json!({
                "id": "exp_bundle_0",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T09:00:00-07:00",
                "ended_at": "2026-12-05T09:30:00-07:00",
                "title": "Moonlit porch",
                "summary": format!("Under {exact_48} in the quiet garden.")
            })
            .to_string(),
        );
        for chunk_idx in 0..9 {
            let mut chunk_words = Vec::new();
            for offset in 0..30 {
                let i = chunk_idx * 30 + offset;
                let a = (b'a' + (i / 26) as u8) as char;
                let b = (b'a' + (i % 26) as u8) as char;
                let w = format!("{a}{b}meadow");
                chunk_words.push(w.clone());
                model_items.push(json!({"word": w, "importance": "medium", "kind": "moment"}));
            }
            exp_lines.push(
                json!({
                    "id": format!("exp_bundle_{}", chunk_idx + 1),
                    "primary_facet": "personal",
                    "anchor_day": "20261205",
                    "started_at": format!("2026-12-05T{:02}:00:00-07:00", 10 + chunk_idx),
                    "ended_at": format!("2026-12-05T{:02}:30:00-07:00", 10 + chunk_idx),
                    "title": format!("Garden walk {}", chunk_idx + 1),
                    "summary": chunk_words.join(" ")
                })
                .to_string(),
            );
        }
        fs::write(
            facet.join("experiences/20261205.jsonl"),
            format!("{}\n", exp_lines.join("\n")),
        )
        .unwrap();

        let cid = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        AuthorizationLedger::new(root)
            .add(ClientEntry::new(
                cid,
                "Test Phone",
                "2026-01-01T00:00:00Z",
                "test-instance",
                ClientRole::Roleless,
            ))
            .unwrap();
        let app = solstone_core_ingest::api_router(root);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();

        let fetch_bundle = || -> (u16, Value) {
            rt.block_on(async {
                let mut req = Request::builder()
                    .uri("/app/devices/ingest/glow/bundle")
                    .method("GET")
                    .header("X-Solstone-Protocol-Version", "3")
                    .body(Body::empty())
                    .unwrap();
                req.extensions_mut().insert(AccessBasis::LinkedDevice {
                    carrier: Carrier::Direct,
                    cid: LinkedDeviceCid::try_from(cid).unwrap(),
                    leaf_spki: vec![0x30, 0x00],
                });
                let resp = app.clone().oneshot(req).await.unwrap();
                let status = resp.status().as_u16();
                if status == 200 {
                    assert_eq!(resp.headers()[header::CACHE_CONTROL], "no-store");
                }
                let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
                (status, serde_json::from_slice(&bytes).unwrap())
            })
        };

        // 1. Failed first run leaves words/ absent and sibling words-state.json present:
        //    real /bundle MUST serve 200 [].
        let t0: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        assert!(
            refresh_for_day_with_executor(
                root,
                "20261205",
                t0,
                &|_: &GenerateRequest| refused(),
                &|| Ok(())
            )
            .is_err()
        );
        assert!(state_path(root).is_file());
        assert!(!words_dir(root).exists());
        let (status, body) = fetch_bundle();
        assert_eq!(status, 200);
        assert_eq!(body["words"], json!([]));

        // 2. Successful run after backoff publishes 256 words including the 48 UTF-16 entry:
        //    real /bundle MUST serve 200 with exact 256-word list.
        let t1 = Timestamp::from_millisecond(t0.as_millisecond() + 16 * 60 * 1000).unwrap();
        let payload = json!({"words": model_items, "refine": [], "drop": []}).to_string();
        refresh_for_day_with_executor(
            root,
            "20261205",
            t1,
            &move |_: &GenerateRequest| generated_ok(payload.clone()),
            &|| Ok(()),
        )
        .unwrap();

        let (status, body) = fetch_bundle();
        assert_eq!(status, 200);
        let words = body["words"].as_array().unwrap();
        assert_eq!(words.len(), 256);
        assert!(words.iter().any(|v| v.as_str() == Some(exact_48.as_str())));
    }
}
