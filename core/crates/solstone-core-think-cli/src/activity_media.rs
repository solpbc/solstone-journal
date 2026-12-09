// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Independent automatic activity media matching runner
//! (`solstone journal think --activity-media [--day YYYYMMDD] [--refresh] [--window-min N]`).
//!
//! Runs on dedicated queue partition `"media"` and never gates activity publication,
//! day close, briefings, or week pages.

use std::collections::BTreeMap;

use serde_json::{Map, Value};
use solstone_core_segment::visual_still::{
    DEFAULT_MAX_MEDIA_DAY_ATTEMPTS, clear_day_media_pending_if_not_newer, record_media_day_failure,
};
use solstone_core_talent_config::TalentFilter;
use solstone_core_talent_runtime::activity_media::{
    D2_ENABLED, DEFAULT_WINDOW_MIN, POLICY_VERSION, TALENT, apply_deterministic_links,
    finalize_day_media, instruction_from_talent_config, plan_day_media,
    provenance::{read_provenance, write_provenance},
};

use crate::context::{DispatchFailure, ThinkContext};
use crate::dispatch::{
    DEFAULT_THINK_TIMEOUT, DrainOutcome, ModeResult, PendingUse, dispatch,
    drain_with_deadline_observed, runtime, use_log_failure_detail,
};
use crate::run_log::RunLogWriter;

pub(crate) fn run(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    refresh: bool,
    window_min: Option<u32>,
) -> Result<ModeResult, String> {
    let run_started_ms = context.event_now_ms();
    match run_inner(context, log, refresh, window_min, run_started_ms) {
        Ok(result) => Ok(result),
        Err(err) => {
            if let Err(record_err) = record_media_day_failure(
                &context.journal,
                &context.day,
                context.event_now_ms(),
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
                &err,
            ) {
                log::warn!(
                    "failed to record activity_media failure for {}: {record_err}",
                    context.day
                );
            }
            Err(err)
        }
    }
}

fn run_inner(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    refresh: bool,
    window_min: Option<u32>,
    run_started_ms: i64,
) -> Result<ModeResult, String> {
    let win = window_min.unwrap_or(DEFAULT_WINDOW_MIN).clamp(1, 240);
    let now_ts = jiff::Timestamp::now();
    let now_iso = solstone_core_time::utc_z(now_ts, solstone_core_time::Precision::Secs);

    let configs = solstone_core_talent_config::load_talent_configs_in(
        context.locale(),
        &context.talent_root,
        &context.apps_root,
        None,
        TalentFilter {
            r#type: None,
            schedule: None,
            include_disabled: false,
        },
    )?;
    let config = configs
        .into_iter()
        .find(|c| c.key == TALENT)
        .ok_or_else(|| "activity_media talent is not installed".to_owned())?;
    let installed_instruction = instruction_from_talent_config(&config)?;

    let plan = plan_day_media(
        &context.journal,
        &context.day,
        win,
        Some(installed_instruction),
        None,
        D2_ENABLED,
        &now_iso,
    )?;

    // 1. Apply conservative zero-thought deterministic rules (D1, and D2 if enabled).
    apply_deterministic_links(&context.journal, &plan, refresh, &now_iso)?;

    // 2. Partition clusters into fresh / terminal-failed vs due for Cortex dispatch.
    let prov = read_provenance(&context.journal, &context.day).unwrap_or_default();
    let mut due_clusters = Vec::new();
    let mut had_terminal_failure = false;
    for cluster in &plan.clusters {
        if !refresh
            && prov.cluster_is_fresh(
                POLICY_VERSION,
                &plan.prompt_sha,
                win,
                &cluster.cluster_key,
                &cluster.fingerprint,
            )
        {
            continue;
        }
        if !refresh
            && prov.cluster_is_terminal_failure(
                POLICY_VERSION,
                &plan.prompt_sha,
                win,
                &cluster.cluster_key,
                &cluster.fingerprint,
            )
        {
            had_terminal_failure = true;
            continue;
        }
        due_clusters.push(cluster);
    }

    let mut result = ModeResult::default();
    let mut any_cluster_failed = had_terminal_failure;
    let mut first_error: Option<String> = None;

    if !due_clusters.is_empty() {
        if solstone_core_journal_config::no_thinking_engine_chosen(&context.journal) {
            return Ok(result);
        }
        let rt = runtime()?;
        let mut pending: Vec<PendingUse> = Vec::new();
        let mut use_to_cluster = BTreeMap::<String, (String, String)>::new();

        for cluster in due_clusters {
            let mut extra = Map::new();
            extra.insert(
                "cluster_key".to_owned(),
                Value::String(cluster.cluster_key.clone()),
            );
            extra.insert("window_min".to_owned(), Value::from(u64::from(win)));
            match dispatch(context, &rt, &config, "media", None, refresh, extra) {
                Ok(item) => {
                    let mut fields = Map::new();
                    fields.insert("mode".to_owned(), Value::String("media".to_owned()));
                    fields.insert("day".to_owned(), Value::String(context.day.clone()));
                    fields.insert("name".to_owned(), Value::String(config.key.clone()));
                    fields.insert("use_id".to_owned(), Value::String(item.use_id.clone()));
                    fields.insert(
                        "stills".to_owned(),
                        Value::from(u64::try_from(cluster.stills.len()).unwrap_or(0)),
                    );
                    fields.insert(
                        "activities".to_owned(),
                        Value::from(u64::try_from(cluster.activities.len()).unwrap_or(0)),
                    );
                    log.log("talent.dispatch", context.event_now_ms(), fields);
                    use_to_cluster.insert(
                        item.use_id.clone(),
                        (cluster.cluster_key.clone(), cluster.fingerprint.clone()),
                    );
                    pending.push(item);
                }
                Err(DispatchFailure::NotClaimed { use_id }) => {
                    any_cluster_failed = true;
                    let msg = "request_lost".to_owned();
                    if first_error.is_none() {
                        first_error = Some(msg.clone());
                    }
                    let mut updated =
                        read_provenance(&context.journal, &context.day).unwrap_or_default();
                    updated.record_cluster_failure(
                        POLICY_VERSION,
                        &plan.prompt_sha,
                        win,
                        &cluster.cluster_key,
                        &cluster.fingerprint,
                        &msg,
                        &now_iso,
                    );
                    let _ = write_provenance(&context.journal, &context.day, &updated);
                    let mut fields = Map::new();
                    fields.insert("mode".to_owned(), Value::String("media".to_owned()));
                    fields.insert("day".to_owned(), Value::String(context.day.clone()));
                    fields.insert("name".to_owned(), Value::String(config.key.clone()));
                    fields.insert("use_id".to_owned(), Value::String(use_id));
                    fields.insert("state".to_owned(), Value::String(msg));
                    log.log("talent.fail", context.event_now_ms(), fields);
                    result.failed += 1;
                    result
                        .failed_names
                        .push(format!("{TALENT}:{}:request_lost", context.day).into());
                }
                Err(DispatchFailure::Unavailable) => {
                    any_cluster_failed = true;
                    let msg = "cortex_unavailable".to_owned();
                    if first_error.is_none() {
                        first_error = Some(msg.clone());
                    }
                    let mut updated =
                        read_provenance(&context.journal, &context.day).unwrap_or_default();
                    updated.record_cluster_failure(
                        POLICY_VERSION,
                        &plan.prompt_sha,
                        win,
                        &cluster.cluster_key,
                        &cluster.fingerprint,
                        &msg,
                        &now_iso,
                    );
                    let _ = write_provenance(&context.journal, &context.day, &updated);
                    result.failed += 1;
                    result
                        .failed_names
                        .push(format!("{TALENT}:{}:send", context.day).into());
                }
            }
        }

        if !pending.is_empty() {
            let drained = drain_with_deadline_observed(
                context,
                &rt,
                pending,
                Some(DEFAULT_THINK_TIMEOUT),
                &mut |item, outcome| {
                    let mut fields = Map::from_iter([
                        ("mode".to_owned(), Value::String("media".to_owned())),
                        ("day".to_owned(), Value::String(context.day.clone())),
                        ("name".to_owned(), Value::String(item.name.clone())),
                        ("use_id".to_owned(), Value::String(item.use_id.clone())),
                    ]);
                    match outcome {
                        DrainOutcome::Finish => {
                            log.log("talent.complete", context.event_now_ms(), fields);
                        }
                        DrainOutcome::Fail { state, cause } => {
                            any_cluster_failed = true;
                            let reason_code = cause.unwrap_or_else(|| state.to_owned());
                            if first_error.is_none() {
                                first_error = Some(reason_code.clone());
                            }
                            if let Some((ck, fp)) = use_to_cluster.get(&item.use_id) {
                                let mut updated = read_provenance(&context.journal, &context.day)
                                    .unwrap_or_default();
                                updated.record_cluster_failure(
                                    POLICY_VERSION,
                                    &plan.prompt_sha,
                                    win,
                                    ck,
                                    fp,
                                    &reason_code,
                                    &now_iso,
                                );
                                let _ = write_provenance(&context.journal, &context.day, &updated);
                            }
                            fields.insert("state".to_owned(), Value::String(state.to_owned()));
                            if let Some(detail) =
                                use_log_failure_detail(&context.journal, &item.use_id)
                            {
                                fields.insert("detail".to_owned(), detail);
                            }
                            fields.insert("reason_code".to_owned(), Value::String(reason_code));
                            log.log("talent.fail", context.event_now_ms(), fields);
                        }
                    }
                },
            );
            result.success += drained.success;
            result.success_names.extend(drained.success_names);
            result.failed += drained.failed;
            result.failed_names.extend(drained.failed_names);
            result.timed_out |= drained.timed_out;
        }
    }

    // 3. Finalize day: prune stale auto links ONLY if every cluster succeeded AND FTS5 was complete.
    let all_ok = !any_cluster_failed && result.failed == 0;
    finalize_day_media(&context.journal, &plan, all_ok, &now_iso)?;

    if all_ok && plan.discovery.fts_complete {
        clear_day_media_pending_if_not_newer(&context.journal, &context.day, run_started_ms)?;
    } else {
        let err = first_error
            .or_else(|| plan.discovery.fts_error.clone())
            .unwrap_or_else(|| "activity_media_incomplete".to_owned());
        if let Err(record_err) = record_media_day_failure(
            &context.journal,
            &context.day,
            context.event_now_ms(),
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            &err,
        ) {
            log::warn!(
                "failed to record activity_media incomplete failure for {}: {record_err}",
                context.day
            );
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI64, Ordering};

    use serde_json::json;
    use sha2::{Digest, Sha256};
    use solstone_core_cortex_client::{
        CortexRequest, UseCompletion, UseEndState, WaitForUsesReport,
    };
    use solstone_core_segment::photo_observation::{
        AttributedText, BelongingClass, PHOTO_OBSERVATION_SCHEMA, PhotoObservation,
        PhotoObservationSource, PhotoObservationState, PhotoObservationTime, PhotoTimePrecision,
        PhotoTimeProvenance, write_photo_observation,
    };
    use solstone_core_segment::visual_still::{mark_day_media_pending, read_pending_media_day};
    use solstone_core_talent_runtime::activity_media::provenance::{
        provenance_path, read_provenance,
    };

    use crate::context::{CortexBoundary, DispatchFailure, ThinkContext};
    use crate::run_log::RunLogWriter;

    fn seed_media_journal(root: &Path, day: &str, with_cluster_photo: bool) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec_pretty(&json!({
                "identity": { "timezone": "UTC" },
                "providers": { "active": { "provider": "local" } },
                "facets": { "work": { "title": "Work" } }
            }))
            .unwrap(),
        )
        .unwrap();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let fid = solstone_core_facets::admit_activity_destination(root, "work").unwrap();
        let act_dir = root.join("facets/work/activities");
        fs::create_dir_all(&act_dir).unwrap();
        fs::write(
            act_dir.join(format!("{day}.jsonl")),
            format!(
                "{}\n",
                json!({
                    "id": "w1",
                    "destination_id": fid,
                    "title": "Design review",
                    "stream": "watch",
                    "activity": "meeting",
                    "segments": ["090000_1800"]
                })
            ),
        )
        .unwrap();
        fs::create_dir_all(root.join("chronicle").join(day)).unwrap();
        if with_cluster_photo {
            let dir = root.join("chronicle").join(day).join("photos/090500_1");
            fs::create_dir_all(&dir).unwrap();
            let bytes = b"cluster-photo-bytes";
            fs::write(dir.join("original.jpg"), bytes).unwrap();
            fs::write(dir.join("image_transcript.md"), "# photo\n").unwrap();
            fs::write(
                dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
                serde_json::to_vec(&json!({ "status": "kept" })).unwrap(),
            )
            .unwrap();
            let sha = format!("{:x}", Sha256::digest(bytes));
            let obs = PhotoObservation {
                schema: PHOTO_OBSERVATION_SCHEMA,
                observation_revision: 1,
                source: PhotoObservationSource {
                    day: day.to_owned(),
                    stream: "photos".to_owned(),
                    segment: "090500_1".to_owned(),
                    artifact_selector: "original.jpg".to_owned(),
                    source_sha256: Some(sha),
                    asset_id: None,
                    import_id: None,
                    original_filename: Some("IMG_1.jpg".to_owned()),
                    retained_original_selector: None,
                    retained_original_sha256: None,
                },
                width: Some(100),
                height: Some(100),
                format: Some("jpeg".to_owned()),
                time: PhotoObservationTime {
                    captured_at: Some("2026-04-14T09:05:00Z".to_owned()),
                    placed_at: "2026-04-14T09:05:00".to_owned(),
                    utc_offset_seconds: Some(0),
                    tz: None,
                    precision: PhotoTimePrecision::Second,
                    provenance: PhotoTimeProvenance::LibraryMetadata,
                    time_source: "capture".to_owned(),
                },
                state: PhotoObservationState::Ready,
                state_reason: None,
                retry_count: 0,
                owner_caption: None,
                description: Some(AttributedText::model("Whiteboard architecture notes")),
                visible_text: None,
                belonging_class: Some(BelongingClass::ReferenceToRemember),
                faces: Vec::new(),
                faces_checked: true,
                updated_at: "2026-04-14T09:05:05Z".to_owned(),
            };
            write_photo_observation(&dir, &obs).unwrap();
        }
    }

    fn shipped_payload_roots() -> (std::path::PathBuf, std::path::PathBuf) {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        (base.join("talent"), base.join("apps"))
    }

    #[test]
    fn mid_run_finalization_failure_is_not_swallowed_and_uses_failure_clock() {
        let tmp = tempfile::tempdir().unwrap();
        let day = "20260414";
        seed_media_journal(tmp.path(), day, true);
        let run_started_ms = 1_796_800_000_000_i64;
        mark_day_media_pending(
            tmp.path(),
            day,
            run_started_ms - 5_000,
            true,
            "photo_observation_updated",
        )
        .unwrap();

        let clock = Arc::new(AtomicI64::new(run_started_ms));
        let journal_for_mock = tmp.path().to_path_buf();
        let clock_for_mock = Arc::clone(&clock);
        struct FaultyFinalizeCortex {
            journal: std::path::PathBuf,
            clock: Arc<AtomicI64>,
        }
        impl CortexBoundary for FaultyFinalizeCortex {
            fn dispatch(
                &self,
                _: &tokio::runtime::Runtime,
                _: &CortexRequest,
            ) -> Result<String, DispatchFailure> {
                panic!("expected dispatch_prepared")
            }
            fn dispatch_prepared(
                &self,
                _: &tokio::runtime::Runtime,
                _: &CortexRequest,
                _: Option<&str>,
                prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
            ) -> Result<String, DispatchFailure> {
                let id = "use-media-fault-1";
                prepare(id).map_err(|_| DispatchFailure::Unavailable)?;
                Ok(id.to_owned())
            }
            fn wait(
                &self,
                _: &tokio::runtime::Runtime,
                ids: &[String],
                _: Option<std::time::Duration>,
            ) -> Result<WaitForUsesReport, String> {
                // Advance clock by +300s mid-run, then replace provenance `state.json`
                // with a directory so `finalize_day_media` fails cleanly on every OS.
                self.clock.fetch_add(300_000, Ordering::SeqCst);
                let prov_file = provenance_path(&self.journal, "20260414").unwrap();
                let _ = fs::remove_file(&prov_file);
                fs::create_dir_all(&prov_file).unwrap();
                Ok(WaitForUsesReport {
                    completed: ids
                        .iter()
                        .map(|id| {
                            (
                                id.clone(),
                                UseCompletion {
                                    end_state: UseEndState::Finish,
                                    finish_fields: Default::default(),
                                },
                            )
                        })
                        .collect(),
                    timed_out: Vec::new(),
                })
            }
        }

        let (talent_root, apps_root) = shipped_payload_roots();
        let clock_reader = Arc::clone(&clock);
        let context = ThinkContext::new_with_roots(
            tmp.path(),
            day.to_owned(),
            tmp.path().join("chronicle").join(day),
            run_started_ms,
            Arc::new(move || clock_reader.load(Ordering::SeqCst)),
            talent_root,
            apps_root,
        )
        .unwrap()
        .with_boundary(Arc::new(FaultyFinalizeCortex {
            journal: journal_for_mock,
            clock: clock_for_mock,
        }));
        let mut log = RunLogWriter::open(tmp.path(), day, "media");

        let err = super::run(&context, &mut log, false, None)
            .expect_err("finalize_day_media error must propagate loudly");
        assert!(!err.is_empty());
        let pending = read_pending_media_day(tmp.path(), day)
            .expect("pending marker must remain on disk after finalization failure");
        assert_eq!(pending.attempts, 1, "failure must be recorded exactly once");
        let fail_time_ms = run_started_ms + 300_000;
        assert!(
            pending
                .next_retry_ms
                .is_some_and(|ts| ts >= fail_time_ms + 120_000),
            "retry backoff must use failure-time clock ({fail_time_ms}), got {:?}",
            pending.next_retry_ms
        );
    }

    #[test]
    fn missing_activity_media_talent_config_fails_before_zero_cluster_provenance() {
        for (case_name, write_empty_body) in [("missing", false), ("empty_body", true)] {
            let tmp = tempfile::tempdir().unwrap();
            let day = "20260414";
            seed_media_journal(tmp.path(), day, false);
            let talent_dir = tmp.path().join("custom_talent");
            let apps_dir = tmp.path().join("custom_apps");
            fs::create_dir_all(&talent_dir).unwrap();
            fs::create_dir_all(&apps_dir).unwrap();
            if write_empty_body {
                fs::write(
                    talent_dir.join("activity_media.md"),
                    "{\n  \"type\": \"generate\",\n  \"output\": \"json\"\n}\n   \n",
                )
                .unwrap();
            }

            let context = ThinkContext::new_with_roots(
                tmp.path(),
                day.to_owned(),
                tmp.path().join("chronicle").join(day),
                1_796_800_000_000,
                Arc::new(|| 1_796_800_000_000),
                talent_dir,
                apps_dir,
            )
            .unwrap();
            let mut log = RunLogWriter::open(tmp.path(), day, "media");

            let err = super::run(&context, &mut log, false, None).expect_err(
                "missing/empty activity_media talent must fail even on a 0-cluster day",
            );
            assert!(err.contains("activity_media"), "case={case_name} err={err}");
            assert!(
                read_provenance(tmp.path(), day).is_none(),
                "case={case_name}: missing/empty config must not stamp fallback provenance"
            );
            let pending = read_pending_media_day(tmp.path(), day)
                .expect("early config error must record pending failure");
            assert_eq!(pending.attempts, 1, "case={case_name}");
        }
    }

    #[test]
    fn mid_run_arrival_is_preserved_after_clean_finalization() {
        let tmp = tempfile::tempdir().unwrap();
        let day = "20260414";
        seed_media_journal(tmp.path(), day, true);
        let run_started_ms = 1_796_800_000_000_i64;
        mark_day_media_pending(
            tmp.path(),
            day,
            run_started_ms - 5_000,
            false,
            "initial_trigger",
        )
        .unwrap();

        struct ArrivalDuringRunCortex {
            journal: std::path::PathBuf,
            arrival_ms: i64,
        }
        impl CortexBoundary for ArrivalDuringRunCortex {
            fn dispatch(
                &self,
                _: &tokio::runtime::Runtime,
                _: &CortexRequest,
            ) -> Result<String, DispatchFailure> {
                panic!("expected dispatch_prepared")
            }
            fn dispatch_prepared(
                &self,
                _: &tokio::runtime::Runtime,
                _: &CortexRequest,
                _: Option<&str>,
                prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
            ) -> Result<String, DispatchFailure> {
                let id = "use-media-arrival-1";
                prepare(id).map_err(|_| DispatchFailure::Unavailable)?;
                Ok(id.to_owned())
            }
            fn wait(
                &self,
                _: &tokio::runtime::Runtime,
                ids: &[String],
                _: Option<std::time::Duration>,
            ) -> Result<WaitForUsesReport, String> {
                // Simulate a concurrent arrival landing after `run_started_ms`.
                mark_day_media_pending(
                    &self.journal,
                    "20260414",
                    self.arrival_ms,
                    true,
                    "late_photo_arrival",
                )
                .unwrap();
                Ok(WaitForUsesReport {
                    completed: ids
                        .iter()
                        .map(|id| {
                            (
                                id.clone(),
                                UseCompletion {
                                    end_state: UseEndState::Finish,
                                    finish_fields: Default::default(),
                                },
                            )
                        })
                        .collect(),
                    timed_out: Vec::new(),
                })
            }
        }

        let (talent_root, apps_root) = shipped_payload_roots();
        let context = ThinkContext::new_with_roots(
            tmp.path(),
            day.to_owned(),
            tmp.path().join("chronicle").join(day),
            run_started_ms,
            Arc::new(move || run_started_ms),
            talent_root,
            apps_root,
        )
        .unwrap()
        .with_boundary(Arc::new(ArrivalDuringRunCortex {
            journal: tmp.path().to_path_buf(),
            arrival_ms: run_started_ms + 1_000,
        }));
        let mut log = RunLogWriter::open(tmp.path(), day, "media");

        let outcome = super::run(&context, &mut log, false, None).unwrap();
        assert_eq!(outcome.success, 1);
        assert_eq!(outcome.failed, 0);
        let prov = read_provenance(tmp.path(), day).expect("settled provenance written");
        assert!(prov.settled);
        let kept = read_pending_media_day(tmp.path(), day)
            .expect("mid-run newer arrival marker must be preserved");
        assert_eq!(kept.updated_ms, run_started_ms + 1_000);
        assert_eq!(kept.reason.as_deref(), Some("late_photo_arrival"));
    }
}
