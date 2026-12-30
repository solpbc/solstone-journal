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
use solstone_core_talent_config::{TalentConfig, TalentFilter};
use solstone_core_talent_runtime::activity_media::{
    D2_ENABLED, DEFAULT_WINDOW_MIN, DayMediaPlan, POLICY_VERSION, TALENT,
    apply_deterministic_links, finalize_day_media, instruction_from_talent_config, plan_day_media,
    provenance::{read_provenance, update_provenance},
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
    max_concurrency: i64,
) -> Result<ModeResult, String> {
    let run_started_ms = context.event_now_ms();
    match run_inner(
        context,
        log,
        refresh,
        window_min,
        max_concurrency,
        run_started_ms,
    ) {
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

/// The installed matching talent, and the day's plan as that talent will make it:
/// it is asked for a cluster by name, so both must come to the same clusters.
fn plan(
    context: &ThinkContext,
    win: u32,
    now_iso: &str,
) -> Result<(TalentConfig, DayMediaPlan), String> {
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
    let installed_schema = config
        .metadata
        .get("schema")
        .and_then(Value::as_str)
        .map(|schema| {
            solstone_core_talent_cli::compose_talent_schema_in(
                context.locale(),
                &config.key,
                &context.talent_root,
                schema,
                &context.journal,
            )
        })
        .transpose()?;
    let plan = plan_day_media(
        &context.journal,
        &context.day,
        win,
        Some(installed_instruction),
        installed_schema,
        D2_ENABLED,
        now_iso,
    )?;
    Ok((config, plan))
}

fn run_inner(
    context: &ThinkContext,
    log: &mut RunLogWriter,
    refresh: bool,
    window_min: Option<u32>,
    max_concurrency: i64,
    run_started_ms: i64,
) -> Result<ModeResult, String> {
    let win = window_min.unwrap_or(DEFAULT_WINDOW_MIN).clamp(1, 240);
    let now_ts = jiff::Timestamp::now();
    let now_iso = solstone_core_time::utc_z(now_ts, solstone_core_time::Precision::Secs);
    let (config, plan) = plan(context, win, &now_iso)?;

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
    // What was already asked for is still waited for when a failure can't be
    // saved. The run then fails with the first such error.
    let mut unsaved: Option<String> = None;
    let mut record_failure = |cluster_key: &str, fingerprint: &str, reason: &str| {
        let saved = update_provenance(&context.journal, &context.day, |state| {
            state.record_cluster_failure(
                POLICY_VERSION,
                &plan.prompt_sha,
                win,
                cluster_key,
                fingerprint,
                reason,
                &now_iso,
            );
        });
        if let Err(error) = saved {
            unsaved.get_or_insert(error);
        }
    };

    if !due_clusters.is_empty() {
        if solstone_core_journal_config::no_thinking_engine_chosen(&context.journal) {
            return Ok(result);
        }
        let rt = runtime()?;
        let mut pending: Vec<PendingUse> = Vec::new();
        let mut use_to_cluster = BTreeMap::<String, (String, String)>::new();

        let mut due_clusters = due_clusters.into_iter().peekable();
        while let Some(cluster) = due_clusters.next() {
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
                    record_failure(&cluster.cluster_key, &cluster.fingerprint, &msg);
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
                    record_failure(&cluster.cluster_key, &cluster.fingerprint, &msg);
                    result.failed += 1;
                    result
                        .failed_names
                        .push(format!("{TALENT}:{}:send", context.day).into());
                }
            }
            let full = max_concurrency != 0 && pending.len() as i64 >= max_concurrency;
            if !full && due_clusters.peek().is_some() {
                continue;
            }
            let drained = drain_with_deadline_observed(
                context,
                &rt,
                std::mem::take(&mut pending),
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
                                record_failure(ck, fp, &reason_code);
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
    if let Some(error) = unsaved {
        return Err(error);
    }

    // 3. Finalize day: prune stale auto links ONLY if every cluster succeeded AND discovery was complete.
    let all_ok = !any_cluster_failed && result.failed == 0;
    finalize_day_media(&context.journal, &plan, all_ok, &now_iso)?;

    if all_ok && plan.discovery.incomplete().is_none() {
        clear_day_media_pending_if_not_newer(&context.journal, &context.day, run_started_ms)?;
    } else {
        let err = first_error
            .or_else(|| plan.discovery.incomplete().map(str::to_owned))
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
            write_kept_photo(
                root,
                day,
                "090500_1",
                b"cluster-photo-bytes",
                "2026-04-14T09:05:00",
            );
        }
    }

    /// A kept photo with a description, taken at `at` UTC.
    fn write_kept_photo(root: &Path, day: &str, segment: &str, bytes: &[u8], at: &str) {
        let dir = root
            .join("chronicle")
            .join(day)
            .join("photos")
            .join(segment);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("original.jpg"), bytes).unwrap();
        fs::write(dir.join("image_transcript.md"), "# photo\n").unwrap();
        fs::write(
            dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            serde_json::to_vec(&json!({ "status": "kept" })).unwrap(),
        )
        .unwrap();
        let obs = PhotoObservation {
            schema: PHOTO_OBSERVATION_SCHEMA,
            observation_revision: 1,
            source: PhotoObservationSource {
                day: day.to_owned(),
                stream: "photos".to_owned(),
                segment: segment.to_owned(),
                artifact_selector: "original.jpg".to_owned(),
                source_sha256: Some(format!("{:x}", Sha256::digest(bytes))),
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
                captured_at: Some(format!("{at}Z")),
                placed_at: at.to_owned(),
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
            updated_at: format!("{at}Z"),
        };
        write_photo_observation(&dir, &obs).unwrap();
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

        let err = super::run(&context, &mut log, false, None, 0)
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

    /// An engine that takes every request and ends each wait as `wait` says.
    struct Engine<F> {
        sent: AtomicI64,
        wait: F,
    }
    impl<F: Fn(&[String]) -> UseEndState + Send + Sync> CortexBoundary for Engine<F> {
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
            let id = format!("use-media-{}", self.sent.fetch_add(1, Ordering::SeqCst));
            prepare(&id).map_err(|_| DispatchFailure::Unavailable)?;
            Ok(id)
        }
        fn wait(
            &self,
            _: &tokio::runtime::Runtime,
            ids: &[String],
            _: Option<std::time::Duration>,
        ) -> Result<WaitForUsesReport, String> {
            let end_state = (self.wait)(ids);
            Ok(WaitForUsesReport {
                completed: ids
                    .iter()
                    .map(|id| {
                        (
                            id.clone(),
                            UseCompletion {
                                end_state,
                                finish_fields: Default::default(),
                            },
                        )
                    })
                    .collect(),
                timed_out: Vec::new(),
            })
        }
    }

    const DAY: &str = "20260414";

    fn media_context(
        root: &Path,
        clock: impl Fn() -> i64 + Send + Sync + 'static,
        wait: impl Fn(&[String]) -> UseEndState + Send + Sync + 'static,
    ) -> ThinkContext {
        let (talent_root, apps_root) = shipped_payload_roots();
        ThinkContext::new_with_roots(
            root,
            DAY.to_owned(),
            root.join("chronicle").join(DAY),
            1_796_800_000_000,
            Arc::new(clock),
            talent_root,
            apps_root,
        )
        .unwrap()
        .with_boundary(Arc::new(Engine {
            sent: AtomicI64::new(0),
            wait,
        }))
    }

    /// The matching talent works its groups out again and is told only which one to
    /// do, so the plan has to be made with the schema the talent is asked with.
    #[test]
    fn the_plan_uses_the_schema_the_talent_is_asked_with() {
        use solstone_core_talent_runtime::{ExecutionContext, prepare};
        let tmp = tempfile::tempdir().unwrap();
        seed_media_journal(tmp.path(), DAY, true);
        let context = media_context(tmp.path(), || 0, |_| UseEndState::Finish);
        let (_, plan) = super::plan(&context, 30, "2026-04-14T10:00:00Z").unwrap();
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let prepared = prepare::prepare(
            serde_json::Map::from_iter([
                ("name".to_owned(), json!(super::TALENT)),
                ("day".to_owned(), json!(DAY)),
            ]),
            &prepare::RuntimePaths {
                talent_root: base.join("talent"),
                apps_root: base.join("apps"),
                templates_dir: base.join("think/templates"),
            },
            &ExecutionContext {
                journal: tmp.path().to_path_buf(),
            },
            prepare::PrepareMode::Preview,
        )
        .unwrap();
        assert_eq!(plan.schema, prepared.config["json_schema"]);
    }

    /// `--jobs` is how many groups may be matched at once, and zero is no limit.
    #[test]
    fn no_more_groups_are_asked_for_at_once_than_jobs_allows() {
        for (jobs, waits) in [("0", vec![3]), ("1", vec![1, 1, 1]), ("2", vec![2, 1])] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            seed_media_journal(root, DAY, false);
            let fid = solstone_core_facets::admit_activity_destination(root, "work").unwrap();
            let rows = ["09", "13", "17"].map(|hour| {
                write_kept_photo(
                    root,
                    DAY,
                    &format!("{hour}0500_1"),
                    hour.as_bytes(),
                    &format!("2026-04-14T{hour}:05:00"),
                );
                format!(
                    "{}\n",
                    json!({"id": format!("w{hour}"), "destination_id": fid, "title": "Design review",
                        "stream": "watch", "activity": "meeting", "segments": [format!("{hour}0000_1800")]})
                )
            });
            fs::write(
                root.join(format!("facets/work/activities/{DAY}.jsonl")),
                rows.concat(),
            )
            .unwrap();
            let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
            let waited = Arc::clone(&seen);
            let context = media_context(
                root,
                || 1_796_800_000_000,
                move |ids| {
                    waited.lock().unwrap().push(ids.len());
                    UseEndState::Finish
                },
            );
            let crate::args::ParseOutcome::Args(args) = crate::args::parse(
                &["--activity-media", "--day", DAY, "--jobs", jobs].map(str::to_owned),
            )
            .unwrap() else {
                panic!("think args")
            };
            let run = crate::execute_parsed_command(
                &context,
                &args,
                1,
                &solstone_core_system::process::ChildLaunchContext::default(),
            )
            .unwrap();
            assert_eq!(run.exit_code, 0, "{}", run.stderr);
            assert_eq!(*seen.lock().unwrap(), waits, "--jobs {jobs}");
        }
    }

    /// A group failed and that couldn't be saved, so nothing counts the attempt. The
    /// run says so, though everything after it could be saved again.
    #[test]
    fn a_failure_that_cant_be_saved_fails_the_run() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        seed_media_journal(&root, DAY, true);
        let saved = provenance_path(&root, DAY).unwrap();
        let unblocked = saved.clone();
        let context = media_context(
            &root,
            // The clock is next read once the failure should have been saved.
            move || {
                let _ = fs::remove_dir(&unblocked);
                1_796_800_000_000
            },
            move |_| {
                let _ = fs::remove_file(&saved);
                fs::create_dir_all(&saved).unwrap();
                UseEndState::Error
            },
        );
        let mut log = RunLogWriter::open(&root, DAY, "media");
        super::run(&context, &mut log, false, None, 0)
            .expect_err("a failure that couldn't be saved is shown");
        assert_eq!(read_pending_media_day(&root, DAY).unwrap().attempts, 1);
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

            let err = super::run(&context, &mut log, false, None, 0).expect_err(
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

        let outcome = super::run(&context, &mut log, false, None, 0).unwrap();
        assert_eq!(outcome.success, 1);
        assert_eq!(outcome.failed, 0);
        let prov = read_provenance(tmp.path(), day).expect("settled provenance written");
        assert!(prov.settled);
        let kept = read_pending_media_day(tmp.path(), day)
            .expect("mid-run newer arrival marker must be preserved");
        assert_eq!(kept.updated_ms, run_started_ms + 1_000);
        assert_eq!(kept.reason.as_deref(), Some("late_photo_arrival"));
    }

    #[test]
    fn legacy_capped_day_and_cluster_unlock_on_upgrade_and_recap_at_current_revision() {
        use std::sync::atomic::AtomicUsize;

        use solstone_core_segment::visual_still::{
            CURRENT_MEDIA_FAILURE_REVISION, DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
        };
        use solstone_core_talent_config::TalentFilter;
        use solstone_core_talent_runtime::activity_media::provenance::MAX_CLUSTER_ATTEMPTS;
        use solstone_core_talent_runtime::activity_media::{
            D2_ENABLED, DEFAULT_WINDOW_MIN, POLICY_VERSION, TALENT, installed_prompt_sha256,
            instruction_from_talent_config, plan_day_media,
        };

        struct CountingCortex {
            dispatches: Arc<AtomicUsize>,
            succeed: bool,
        }
        impl CortexBoundary for CountingCortex {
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
                let n = self.dispatches.fetch_add(1, Ordering::SeqCst) + 1;
                let id = format!("use-media-unlock-{n}");
                prepare(&id).map_err(|_| DispatchFailure::Unavailable)?;
                Ok(id)
            }
            fn wait(
                &self,
                _: &tokio::runtime::Runtime,
                ids: &[String],
                _: Option<std::time::Duration>,
            ) -> Result<WaitForUsesReport, String> {
                let end_state = if self.succeed {
                    UseEndState::Finish
                } else {
                    UseEndState::Error
                };
                Ok(WaitForUsesReport {
                    completed: ids
                        .iter()
                        .map(|id| {
                            (
                                id.clone(),
                                UseCompletion {
                                    end_state,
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
        let installed_sha = installed_prompt_sha256(&talent_root, &apps_root).unwrap();
        let day = "20260414";
        let now_ms = 1_796_865_000_000_i64;

        // Helper to seed a journal with a pre-fix capped PendingMediaDay (rev 1, attempts 8)
        // and a failed cluster at the requested failure_revision (None omits the field = rev 0).
        let seed_capped = |cluster_rev: Option<u32>, pending_rev: u32| {
            let tmp = tempfile::tempdir().unwrap();
            seed_media_journal(tmp.path(), day, true);
            let configs = solstone_core_talent_config::load_talent_configs(
                &talent_root,
                &apps_root,
                None,
                TalentFilter {
                    r#type: None,
                    schedule: None,
                    include_disabled: false,
                },
            )
            .unwrap();
            let cfg = configs.into_iter().find(|c| c.key == TALENT).unwrap();
            let inst = instruction_from_talent_config(&cfg).unwrap();
            let plan = plan_day_media(
                tmp.path(),
                day,
                DEFAULT_WINDOW_MIN,
                Some(inst),
                None,
                D2_ENABLED,
                "2026-04-14T10:00:00Z",
            )
            .unwrap();
            assert_eq!(plan.clusters.len(), 1);
            let cluster = &plan.clusters[0];

            let pending_dir = tmp.path().join("health/activity-media-pending");
            fs::create_dir_all(&pending_dir).unwrap();
            fs::write(
                pending_dir.join(format!("{day}.json")),
                serde_json::to_vec_pretty(&json!({
                    "day": day,
                    "updated_ms": now_ms - 60_000,
                    "live_arrival": true,
                    "attempts": DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
                    "failure_revision": pending_rev,
                    "reason": "photo_observation_updated",
                    "last_error": "incomplete_json_length"
                }))
                .unwrap(),
            )
            .unwrap();

            let mut fc_entry = json!({
                "fingerprint": cluster.fingerprint,
                "attempts": MAX_CLUSTER_ATTEMPTS,
                "last_error": "incomplete_json_length",
                "updated_at": "2026-12-19T00:00:00Z"
            });
            if let Some(rev) = cluster_rev {
                fc_entry["failure_revision"] = json!(rev);
            }
            let prov_file = provenance_path(tmp.path(), day).unwrap();
            fs::create_dir_all(prov_file.parent().unwrap()).unwrap();
            fs::write(
                &prov_file,
                serde_json::to_vec_pretty(&json!({
                    "policy_version": POLICY_VERSION,
                    "prompt_sha256": installed_sha,
                    "window_min": DEFAULT_WINDOW_MIN,
                    "fts_complete": true,
                    "failed_clusters": { &cluster.cluster_key: fc_entry },
                    "settled": false
                }))
                .unwrap(),
            )
            .unwrap();
            (tmp, cluster.cluster_key.clone())
        };

        // (a) Legacy capped day (rev 1) + legacy capped cluster (rev 0 omitted): unlocks, dispatches, clears.
        {
            let (tmp, _ckey) = seed_capped(None, 1);
            let pending_before = read_pending_media_day(tmp.path(), day).unwrap();
            assert!(pending_before.is_due(
                "20261220",
                now_ms,
                DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
            ));
            let dispatches = Arc::new(AtomicUsize::new(0));
            let context = ThinkContext::new_with_roots(
                tmp.path(),
                day.to_owned(),
                tmp.path().join("chronicle").join(day),
                now_ms,
                Arc::new(move || now_ms),
                talent_root.clone(),
                apps_root.clone(),
            )
            .unwrap()
            .with_boundary(Arc::new(CountingCortex {
                dispatches: Arc::clone(&dispatches),
                succeed: true,
            }));
            let mut log = RunLogWriter::open(tmp.path(), day, "media");
            let outcome = super::run(&context, &mut log, false, None, 0).unwrap();
            assert_eq!(dispatches.load(Ordering::SeqCst), 1);
            assert_eq!(outcome.success, 1);
            assert_eq!(outcome.failed, 0);
            let prov = read_provenance(tmp.path(), day).unwrap();
            assert!(prov.failed_clusters.is_empty());
            assert!(read_pending_media_day(tmp.path(), day).is_none());
        }

        // (b) Legacy capped day + cluster that fails again resets BOTH to attempts=1, failure_revision=2.
        {
            let (tmp, ckey) = seed_capped(None, 1);
            let dispatches = Arc::new(AtomicUsize::new(0));
            let context = ThinkContext::new_with_roots(
                tmp.path(),
                day.to_owned(),
                tmp.path().join("chronicle").join(day),
                now_ms,
                Arc::new(move || now_ms),
                talent_root.clone(),
                apps_root.clone(),
            )
            .unwrap()
            .with_boundary(Arc::new(CountingCortex {
                dispatches: Arc::clone(&dispatches),
                succeed: false,
            }));
            let mut log = RunLogWriter::open(tmp.path(), day, "media");
            let outcome = super::run(&context, &mut log, false, None, 0).unwrap();
            assert_eq!(dispatches.load(Ordering::SeqCst), 1);
            assert_eq!(outcome.failed, 1);
            let prov = read_provenance(tmp.path(), day).unwrap();
            let fc = prov
                .failed_clusters
                .get(&ckey)
                .expect("cluster failure recorded");
            assert_eq!(fc.attempts, 1);
            assert_eq!(fc.failure_revision, CURRENT_MEDIA_FAILURE_REVISION);
            let pending =
                read_pending_media_day(tmp.path(), day).expect("pending failure recorded");
            assert_eq!(pending.attempts, 1);
            assert_eq!(pending.failure_revision, CURRENT_MEDIA_FAILURE_REVISION);
        }

        // (c) Fixture already capped at current revision (rev 2, attempts 8): skips with 0 dispatches.
        {
            let (tmp, _ckey) = seed_capped(
                Some(CURRENT_MEDIA_FAILURE_REVISION),
                CURRENT_MEDIA_FAILURE_REVISION,
            );
            let pending_before = read_pending_media_day(tmp.path(), day).unwrap();
            assert!(!pending_before.is_due(
                "20261220",
                now_ms + 86_400_000,
                DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS
            ));
            let dispatches = Arc::new(AtomicUsize::new(0));
            let context = ThinkContext::new_with_roots(
                tmp.path(),
                day.to_owned(),
                tmp.path().join("chronicle").join(day),
                now_ms,
                Arc::new(move || now_ms),
                talent_root,
                apps_root,
            )
            .unwrap()
            .with_boundary(Arc::new(CountingCortex {
                dispatches: Arc::clone(&dispatches),
                succeed: true,
            }));
            let mut log = RunLogWriter::open(tmp.path(), day, "media");
            let outcome = super::run(&context, &mut log, false, None, 0).unwrap();
            assert_eq!(dispatches.load(Ordering::SeqCst), 0);
            assert_eq!(outcome.success, 0);
        }
    }

    /// A day whose neighbour can't be read is not a day with fewer pictures.
    #[cfg(unix)]
    mod unreadable_folder {
        use std::collections::{BTreeMap, BTreeSet};
        use std::os::unix::fs::PermissionsExt;
        use std::path::PathBuf;

        use solstone_core_facets::{
            ActivityCoord, ActivityMediaLink, ActivityMediaOrigin, ActivityMediaRelation,
            apply_activity_media_cluster_checked, get_activity_record, read_activity_media_links,
            remove_activity_media_link, restore_activity_media_link,
        };
        use solstone_core_segment::visual_still::{
            VisualStillKey, VisualStillKind, VisualStillRef,
        };
        use solstone_core_talent_runtime::activity_media::{
            D2_ENABLED, DEFAULT_WINDOW_MIN, POLICY_VERSION, plan_day_media,
        };

        use super::*;

        const DAY: &str = "20260414";
        const NEXT: &str = "20260415";
        const NOW_MS: i64 = 1_796_800_000_000;

        /// Unreadable until dropped.
        struct Locked(PathBuf);
        impl Locked {
            fn new(path: PathBuf) -> Self {
                fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
                assert!(fs::read_dir(&path).is_err(), "run without root");
                Self(path)
            }
        }
        impl Drop for Locked {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
            }
        }

        type DuringRun = dyn Fn() -> UseEndState + Send + Sync;
        /// Ends every use with what `0` returns, called while the run waits.
        struct Cortex(Box<DuringRun>);
        impl CortexBoundary for Cortex {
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
                let id = "use-media-unreadable";
                prepare(id).map_err(|_| DispatchFailure::Unavailable)?;
                Ok(id.to_owned())
            }
            fn wait(
                &self,
                _: &tokio::runtime::Runtime,
                ids: &[String],
                _: Option<std::time::Duration>,
            ) -> Result<WaitForUsesReport, String> {
                let end_state = (self.0)();
                let completed = ids.iter().map(|id| {
                    let completion = UseCompletion {
                        end_state,
                        finish_fields: Default::default(),
                    };
                    (id.clone(), completion)
                });
                Ok(WaitForUsesReport {
                    completed: completed.collect(),
                    timed_out: Vec::new(),
                })
            }
        }

        fn run(
            root: &Path,
            during: impl Fn() -> UseEndState + Send + Sync + 'static,
        ) -> Result<crate::dispatch::ModeResult, String> {
            let (talent_root, apps_root) = shipped_payload_roots();
            let context = ThinkContext::new_with_roots(
                root,
                DAY.to_owned(),
                root.join("chronicle").join(DAY),
                NOW_MS,
                Arc::new(|| NOW_MS),
                talent_root,
                apps_root,
            )
            .unwrap()
            .with_boundary(Arc::new(Cortex(Box::new(during))));
            super::super::run(
                &context,
                &mut RunLogWriter::open(root, DAY, "media"),
                false,
                None,
                0,
            )
        }

        fn key(day: &str, segment: &str) -> VisualStillKey {
            VisualStillKey {
                day: day.to_owned(),
                stream: "photos".to_owned(),
                segment: segment.to_owned(),
                artifact_selector: "original.jpg".to_owned(),
            }
        }

        fn activity() -> ActivityCoord {
            ActivityCoord {
                facet: "work".to_owned(),
                day: DAY.to_owned(),
                id: "w1".to_owned(),
            }
        }

        /// Which pictures the activity has, and whether the owner put each there.
        fn links(root: &Path) -> BTreeMap<VisualStillKey, ActivityMediaOrigin> {
            let row = get_activity_record(root, "work", DAY, "w1")
                .unwrap()
                .unwrap();
            (read_activity_media_links(&row).iter())
                .map(|link| (link.r#ref.key(), link.origin))
                .collect()
        }

        fn activity_file(root: &Path) -> Vec<u8> {
            fs::read(root.join(format!("facets/work/activities/{DAY}.jsonl"))).unwrap()
        }

        fn state_file(root: &Path) -> Vec<u8> {
            fs::read(provenance_path(root, DAY).unwrap()).unwrap()
        }

        const MIDNIGHT: &str = "000500_1";
        const PINNED: &str = "120000_1";
        const REMOVED: &str = "110000_1";
        const MEMBER: &str = "235000_300";

        /// One activity late on `DAY`, settled, with an automatic link to a picture
        /// just past midnight. The owner put one picture back and took one off.
        fn settled() -> tempfile::TempDir {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            seed_media_journal(root, DAY, false);
            let rows = String::from_utf8(activity_file(root)).unwrap();
            let mut row: serde_json::Value = serde_json::from_str(rows.trim()).unwrap();
            row["stream"] = json!("photos");
            row["segments"] = json!(["234000_600", MEMBER]);
            fs::write(
                root.join(format!("facets/work/activities/{DAY}.jsonl")),
                format!("{row}\n"),
            )
            .unwrap();
            write_kept_photo(root, NEXT, MIDNIGHT, b"midnight", "2026-04-15T00:05:00");
            write_kept_photo(root, DAY, PINNED, b"pinned", "2026-04-14T12:00:00");
            write_kept_photo(root, DAY, REMOVED, b"removed", "2026-04-14T11:00:00");
            for (day, segment) in [(NEXT, MIDNIGHT), (DAY, PINNED), (DAY, REMOVED)] {
                link(root, day, segment);
            }
            for segment in [PINNED, REMOVED] {
                remove_activity_media_link(
                    root,
                    &activity(),
                    &key(DAY, segment),
                    "2026-04-15T08:00:00Z",
                )
                .unwrap();
            }
            restore_activity_media_link(
                root,
                &activity(),
                &key(DAY, PINNED),
                "2026-04-15T08:01:00Z",
            )
            .unwrap();
            assert_eq!(run(root, || UseEndState::Finish).unwrap().failed, 0);
            assert!(read_provenance(root, DAY).unwrap().settled);
            assert_eq!(links(root), kept());
            tmp
        }

        fn kept() -> BTreeMap<VisualStillKey, ActivityMediaOrigin> {
            BTreeMap::from([
                (key(NEXT, MIDNIGHT), ActivityMediaOrigin::AutoTalent),
                (key(DAY, PINNED), ActivityMediaOrigin::Owner),
            ])
        }

        /// Link a picture as the matching talent does.
        fn link(root: &Path, day: &str, segment: &str) {
            let link = ActivityMediaLink {
                r#ref: VisualStillRef {
                    day: day.to_owned(),
                    stream: "photos".to_owned(),
                    segment: segment.to_owned(),
                    kind: VisualStillKind::Photo,
                    artifact_selector: "original.jpg".to_owned(),
                    source_sha256: None,
                    observation_revision: 1,
                },
                relation: ActivityMediaRelation::SceneOfActivity,
                origin: ActivityMediaOrigin::AutoTalent,
                evidence: vec!["still.description".to_owned()],
                rank: 1,
                policy_version: POLICY_VERSION.to_owned(),
                packet_fingerprint: "earlier".to_owned(),
                partial_input: false,
                linked_at: "2026-04-15T07:00:00Z".to_owned(),
            };
            let report = apply_activity_media_cluster_checked(
                root,
                DAY,
                &BTreeSet::from(["work".to_owned()]),
                &BTreeSet::new(),
                &BTreeSet::new(),
                false,
                &BTreeMap::from([(("work".to_owned(), "w1".to_owned()), vec![link])]),
            )
            .unwrap();
            assert_eq!(report.links_added, 1);
        }

        #[test]
        fn an_unreadable_folder_changes_nothing_and_the_retry_links_what_is_there() {
            for shut in [
                PathBuf::from(NEXT),
                Path::new(NEXT).join("photos"),
                Path::new(NEXT).join("photos").join(MIDNIGHT),
            ] {
                let tmp = settled();
                let root = tmp.path();
                write_kept_photo(root, DAY, MEMBER, b"member", "2026-04-14T23:50:00");
                mark_day_media_pending(root, DAY, NOW_MS - 1, true, "new_photo").unwrap();
                let before = (activity_file(root), state_file(root));

                let lock = Locked::new(root.join("chronicle").join(&shut));
                let failed = run(root, || panic!("nothing is sent from part of a day"));
                drop(lock);
                assert!(failed.is_err(), "{shut:?}: {failed:?}");
                assert!(
                    before == (activity_file(root), state_file(root)),
                    "{shut:?}"
                );
                let waiting = read_pending_media_day(root, DAY).expect("the day still waits");
                assert_eq!(waiting.attempts, 1);
                assert!(waiting.live_arrival && waiting.next_retry_ms > Some(NOW_MS));

                assert_eq!(run(root, || UseEndState::Finish).unwrap().failed, 0);
                let mut linked = kept();
                linked.insert(key(DAY, MEMBER), ActivityMediaOrigin::AutoRule);
                assert_eq!(links(root), linked, "{shut:?}");
                assert!(read_provenance(root, DAY).unwrap().settled);
                assert!(read_pending_media_day(root, DAY).is_none());

                // Pictures that are really gone: the automatic link goes, the owner's stays.
                fs::remove_dir_all(root.join("chronicle").join(NEXT)).unwrap();
                fs::remove_dir_all(root.join("chronicle").join(DAY).join("photos").join(PINNED))
                    .unwrap();
                run(root, || UseEndState::Finish).unwrap();
                linked.remove(&key(NEXT, MIDNIGHT));
                assert_eq!(links(root), linked, "{shut:?}");
            }
        }

        #[test]
        fn a_folder_that_shuts_during_the_run_stops_the_cleanup_and_keeps_the_day_waiting() {
            let tmp = settled();
            let root = tmp.path().to_path_buf();
            write_kept_photo(&root, DAY, MEMBER, b"member", "2026-04-14T23:50:00");
            // One picture went, so a clean run would take its link off.
            write_kept_photo(&root, DAY, "233000_1", b"gone", "2026-04-14T23:30:00");
            link(&root, DAY, "233000_1");
            fs::remove_dir_all(root.join(format!("chronicle/{DAY}/photos/233000_1"))).unwrap();
            mark_day_media_pending(&root, DAY, NOW_MS - 1, true, "new_photo").unwrap();

            let journal = root.clone();
            let outcome = run(&root, move || {
                let _lock = Locked::new(journal.join("chronicle").join(NEXT));
                // What the matching talent does first with each group of pictures.
                let again = plan_day_media(
                    &journal,
                    DAY,
                    DEFAULT_WINDOW_MIN,
                    None,
                    None,
                    D2_ENABLED,
                    "2026-04-15T09:00:00Z",
                );
                match again {
                    Ok(_) => UseEndState::Finish,
                    Err(_) => UseEndState::Error,
                }
            })
            .unwrap();
            assert_eq!(outcome.failed, 1);
            // The rule link came from a complete plan, so it stays. Nothing is taken off.
            let mut linked = kept();
            linked.insert(key(DAY, MEMBER), ActivityMediaOrigin::AutoRule);
            linked.insert(key(DAY, "233000_1"), ActivityMediaOrigin::AutoTalent);
            assert_eq!(links(&root), linked);
            assert!(!read_provenance(&root, DAY).unwrap().settled);
            assert_eq!(read_pending_media_day(&root, DAY).unwrap().attempts, 1);

            assert_eq!(run(&root, || UseEndState::Finish).unwrap().failed, 0);
            linked.remove(&key(DAY, "233000_1"));
            assert_eq!(links(&root), linked);
            assert!(read_provenance(&root, DAY).unwrap().settled);
            assert!(read_pending_media_day(&root, DAY).is_none());
        }
    }
}
