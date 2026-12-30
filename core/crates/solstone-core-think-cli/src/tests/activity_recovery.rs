// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
use super::*;
use crate::activity_work::{due_activity_retries, seed_activity_retries};
fn fixture() -> (
    tempfile::TempDir,
    tempfile::TempDir,
    context::ThinkContext,
    Arc<Recorder>,
) {
    let journal = tempdir().unwrap();
    let roots = tempdir().unwrap();
    let (talent_root, apps_root) = talent_roots(
        roots.path(),
        &[(
            "participation",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"json\",\"activities\":[\"work\"]\n}",
        )],
    );
    let (context, recorder) = recorder_context(journal.path(), "20260813", 1_786_615_200_000);
    solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None).unwrap();
    let context = context.with_talent_roots(talent_root, apps_root);
    for (key, sense) in [
        (
            "090000_300",
            serde_json::json!({"density":"active","content_type":"work","activity_summary":"test work","facets":[{"facet":"work","level":"high","activity":"work"}]}),
        ),
        (
            "090500_300",
            serde_json::json!({"density":"idle","content_type":"idle","facets":[]}),
        ),
        (
            "091000_300",
            serde_json::json!({"density":"idle","content_type":"idle","facets":[]}),
        ),
    ] {
        let path = segment_dir(journal.path(), "20260813", key).join("talents");
        fs::create_dir_all(&path).unwrap();
        let output = path.join("sense.json");
        let bytes = serde_json::to_vec(&sense).unwrap();
        fs::write(&output, &bytes).unwrap();
    }
    (journal, roots, context, recorder)
}

fn replay(context: &context::ThinkContext, keys: &[&str], hydrate: bool) -> Result<(), String> {
    let mut log = test_log(context, "activity-investigation");
    let segments = keys
        .iter()
        .map(|key| ((*key).to_owned(), Some("default".to_owned())))
        .collect::<Vec<_>>();
    segment::replay_activity_state(context, &mut log, &segments, false, 1, false, hydrate)
}

#[test]
fn subset_batch_replay_preserves_the_published_activity_identity() {
    assert_subset_replay_keeps_record(false, Some("default"), false);
}

#[test]
fn subset_batch_replay_of_newly_sensed_middle_preserves_the_published_activity_identity() {
    assert_subset_replay_keeps_record(true, Some("default"), false);
}

#[test]
fn subset_batch_replay_resolves_an_omitted_stream_before_selecting_context() {
    assert_subset_replay_keeps_record(false, None, false);
}

#[test]
fn subset_batch_replay_resolves_the_direct_layout_before_selecting_context() {
    assert_subset_replay_keeps_record(false, Some("_default"), true);
}

fn assert_subset_replay_keeps_record(
    missing_during_live: bool,
    requested_stream: Option<&str>,
    direct: bool,
) {
    let (_journal, _roots, context, recorder) = fixture();
    let active = fs::read(
        segment_dir(&context.journal, &context.day, "090000_300").join("talents/sense.json"),
    )
    .unwrap();
    for key in ["090500_300", "091000_300"] {
        fs::write(
            segment_dir(&context.journal, &context.day, key).join("talents/sense.json"),
            &active,
        )
        .unwrap();
    }
    let idle = segment_dir(&context.journal, &context.day, "091500_300").join("talents");
    fs::create_dir_all(&idle).unwrap();
    fs::write(
        idle.join("sense.json"),
        br#"{"density":"idle","content_type":"idle","facets":[]}"#,
    )
    .unwrap();
    let live_keys = if missing_during_live {
        vec!["090000_300", "091000_300", "091500_300"]
    } else {
        vec!["090000_300", "090500_300", "091000_300", "091500_300"]
    };
    if direct {
        for entry in fs::read_dir(context.day_dir.join("default")).unwrap() {
            let entry = entry.unwrap();
            fs::rename(entry.path(), context.day_dir.join(entry.file_name())).unwrap();
        }
        fs::remove_dir(context.day_dir.join("default")).unwrap();
    }
    let live_segments = live_keys
        .into_iter()
        .map(|key| (key.to_owned(), (!direct).then(|| "default".to_owned())))
        .collect::<Vec<_>>();
    let mut live_log = test_log(&context, "live-before-repair");
    segment::replay_activity_state(
        &context,
        &mut live_log,
        &live_segments,
        false,
        1,
        false,
        true,
    )
    .unwrap();
    let snapshot = solstone_core_system::activity_state::activity_state_path(
        &context.journal,
        (!direct).then_some("default"),
    );
    let snapshot_before = fs::read(&snapshot).unwrap();
    let calls_before = recorder.requests.lock().unwrap().len();
    if direct {
        write_health_event(
            &context.journal,
            &context.day,
            &serde_json::json!({"event":"facet.routing_pending", "ts":context.now_ms,
                "mode":"segment", "day":context.day,
                "stream":"_default", "segment":"090500_300"})
            .to_string(),
        );
    }
    let records = context
        .journal
        .join("facets/work/activities/20260813.jsonl");
    let before = fs::read(&records).unwrap();
    assert_eq!(String::from_utf8_lossy(&before).lines().count(), 1);
    let past = later(&context, 2 * 86_400_000);
    let mut log = test_log(&past, "subset-repair");
    let result = segment::run_repair_batch_with_activity(
        &past,
        &mut log,
        vec![("090500_300".to_owned(), requested_stream.map(str::to_owned))],
        false,
        1,
        1,
        None,
        vec![],
        false,
        segment::CurrentSegment::Skip,
    )
    .unwrap();
    assert_eq!(result.failed, 0, "{result:?}");
    let after = fs::read(&records).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&after).lines().count(),
        1,
        "missing during live: {missing_during_live}; {}",
        String::from_utf8_lossy(&after)
    );
    assert_eq!(before, after, "published records must remain unchanged");
    assert_eq!(fs::read(snapshot).unwrap(), snapshot_before);
    assert_eq!(recorder.requests.lock().unwrap().len(), calls_before);
    let pending = solstone_core_system_health::read_pending_facet_routing(
        &solstone_core_system_health::FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .unwrap();
    assert!(pending.value.is_empty(), "{pending:?}");
}

#[test]
fn subset_batch_replay_uses_its_streams_boundaries_and_writes_only_that_streams_activities() {
    let (_journal, _roots, context, recorder) = fixture();
    let active = fs::read(
        segment_dir(&context.journal, &context.day, "090000_300").join("talents/sense.json"),
    )
    .unwrap();
    for (stream, key) in [("default", "100000_300"), ("other", "110000_300")] {
        let dir = context.day_dir.join(stream).join(key).join("talents");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("sense.json"), &active).unwrap();
    }
    let past = later(&context, 2 * 86_400_000);
    let mut log = test_log(&past, "selected-activity");
    let result = segment::run_repair_batch_with_activity(
        &past,
        &mut log,
        vec![("090000_300".to_owned(), Some("default".to_owned()))],
        false,
        1,
        1,
        None,
        vec![],
        false,
        segment::CurrentSegment::Skip,
    )
    .unwrap();
    assert_eq!(result.failed, 0, "{result:?}");
    let rows = fs::read_to_string(
        context
            .journal
            .join("facets/work/activities/20260813.jsonl"),
    )
    .unwrap();
    let rows = rows
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    // Everything settled on the repaired stream's finished day is written,
    // including an activity no repaired segment is in; another stream's is not.
    let ids = rows
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["work_090000_300", "work_100000_300"]);
    assert!(rows.iter().all(|row| row["stream"] == "default"));
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
}

fn fail_first(context: &context::ThinkContext, recorder: &Recorder) {
    recorder.end_states.lock().unwrap().insert(
        "use-1".to_owned(),
        solstone_core_cortex_client::UseEndState::Error,
    );
    let path = context.journal.join("talents/participation/use-1.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, concat!(
            "{\"event\":\"start\",\"use_id\":\"use-1\"}\n",
            "{\"event\":\"error\",\"terminal\":true,\"use_id\":\"use-1\",\"reason_code\":\"local_endpoint_unreachable\",\"retryable\":true,\"blocking\":true}\n"
        )).unwrap();
}

fn provenance(context: &context::ThinkContext) -> std::path::PathBuf {
    context
        .day_dir
        .join("health/talent-provenance/activity-inputs/work/work_090000_300.json")
}

fn later(context: &context::ThinkContext, delay: i64) -> context::ThinkContext {
    let mut next = context.clone();
    next.now_ms += delay;
    let now = next.now_ms;
    next.with_event_clock(Arc::new(move || now))
}

#[test]
fn failed_activity_is_reported_and_retried_without_replaying_segments() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    assert!(
        due_activity_retries(&context.journal, context.now_ms)
            .unwrap()
            .is_empty()
    );
    assert!(!provenance(&context).exists());
    recorder.end_states.lock().unwrap().clear();
    let next = later(&context, 60_001);
    let due = due_activity_retries(&next.journal, next.now_ms).unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(
        (&due[0].day, &due[0].facet, &due[0].activity),
        (
            &context.day,
            &"work".to_owned(),
            &"work_090000_300".to_owned()
        )
    );
    let mut log = test_log(&next, "activity-retry");
    let result = activity::run(
        &next,
        &mut log,
        &due[0].activity,
        &due[0].facet,
        false,
        false,
        1,
    )
    .unwrap();
    assert_eq!((result.success, result.failed), (1, 0));
    assert!(provenance(&next).exists());
    assert!(
        due_activity_retries(&next.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );
    let states = solstone_core_system_health::read_terminal_states(
        &solstone_core_system_health::FilesystemHealthLogSource::new(&next.journal),
        &next.day,
        true,
    )
    .unwrap();
    let participation = states
        .value
        .iter()
        .find(|(unit, _)| unit.name == "participation")
        .unwrap()
        .1;
    assert_eq!(
        participation.latest_event,
        solstone_core_system_health::TerminalEvent::Complete
    );
    assert_eq!(participation.trailing_fail_count, 0);
    replay(&next, &["090000_300", "090500_300"], false).unwrap();
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
}

#[test]
fn partial_success_survives_reload_and_does_not_repeat_a_sibling() {
    let (_journal, roots, context, recorder) = fixture();
    let config = "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"json\",\"activities\":[\"work\"]\n}";
    let (talent_root, apps_root) = talent_roots(
        roots.path(),
        &[("participation", config), ("sibling", config)],
    );
    let context = context.with_talent_roots(talent_root, apps_root);
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    recorder.end_states.lock().unwrap().clear();
    let next = later(&context, 120_001);
    let mut log = test_log(&next, "retry");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!((result.success, result.failed), (1, 0));
    let names = recorder
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|r| r.name.clone())
        .collect::<Vec<_>>();
    assert_eq!(names, ["participation", "sibling", "participation"]);
}

#[test]
fn interrupted_wait_reattaches_the_running_use_instead_of_dispatching_again() {
    let (_journal, _roots, context, recorder) = fixture();
    *recorder.wait_error.lock().unwrap() = Some("connection lost".to_owned());
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    let running = context
        .journal
        .join("talents/participation/use-1_active.jsonl");
    fs::create_dir_all(running.parent().unwrap()).unwrap();
    fs::write(&running, "{\"event\":\"start\",\"use_id\":\"use-1\"}\n").unwrap();
    assert_eq!(
        solstone_core_cortex_client::use_file_status(&context.journal.join("talents"), "use-1")
            .unwrap(),
        solstone_core_cortex_client::UseFileStatus::Running
    );
    *recorder.wait_error.lock().unwrap() = None;
    let next = later(&context, 60_001);
    let mut log = test_log(&next, "retry");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!(result.failed, 0);
    assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    assert_eq!(
        recorder.waits.lock().unwrap().as_slice(),
        &[vec!["use-1".to_owned()], vec!["use-1".to_owned()]]
    );
}

#[test]
fn changed_inputs_start_new_work_and_claim_blocks_a_concurrent_retry() {
    let (_journal, _roots, context, recorder) = fixture();
    replay(&context, &["090000_300", "090500_300"], true).unwrap();
    let sense =
        segment_dir(&context.journal, &context.day, "090000_300").join("talents/sense.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&sense).unwrap()).unwrap();
    value["activity_summary"] = serde_json::json!("changed input");
    fs::write(sense, serde_json::to_vec(&value).unwrap()).unwrap();
    replay(&context, &["090000_300", "090500_300"], false).unwrap();
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    let record = solstone_core_facets::get_activity_record(
        &context.journal,
        "work",
        &context.day,
        "work_090000_300",
    )
    .unwrap()
    .unwrap();
    let hash = segment::compute_activity_input_hash(&context, &context.day, &record).unwrap();
    let _claim = crate::activity_work::ActivityWork::begin(
        &context,
        "work",
        "work_090000_300",
        (hash, Ok(None)),
        BTreeSet::from(["participation".to_owned()]),
        true,
    )
    .unwrap();
    let mut log = test_log(&context, "concurrent");
    assert!(
        activity::run(
            &context,
            &mut log,
            "work_090000_300",
            "work",
            true,
            false,
            1
        )
        .is_err()
    );
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
}

#[test]
fn earlier_connection_failures_are_adopted_by_source_day_without_resetting_backoff() {
    let (_journal, _roots, context, recorder) = fixture();
    write_activity_record(
        &context.journal,
        "work",
        &context.day,
        serde_json::json!({"id":"old_activity","activity":"work","segments":["090000_300"]}),
    );
    write_health_event(
        &context.journal,
        &context.day,
        r#"{"event":"talent.fail","ts":1786615200000,"day":"20260813","mode":"activity","facet":"work","activity":"old_activity","name":"participation","use_id":"old-use","reason_code":"local_endpoint_unreachable"}"#,
    );
    seed_activity_retries(&context.journal, &context.day, context.now_ms).unwrap();
    let due = due_activity_retries(&context.journal, context.now_ms).unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].activity, "old_activity");
    fail_first(&context, &recorder);
    let mut log = test_log(&context, "retry");
    assert_eq!(
        activity::run(&context, &mut log, "old_activity", "work", false, false, 1)
            .unwrap()
            .failed,
        1
    );
    seed_activity_retries(&context.journal, &context.day, context.now_ms).unwrap();
    assert!(
        due_activity_retries(&context.journal, context.now_ms)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        due_activity_retries(&context.journal, context.now_ms + 60_001)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn durable_finish_after_lost_wait_is_folded_without_another_model_call() {
    let (_journal, _roots, context, recorder) = fixture();
    *recorder.wait_error.lock().unwrap() = Some("connection lost".to_owned());
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    let path = context.journal.join("talents/participation/use-1.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        "{\"use_id\":\"use-1\"}\n{\"event\":\"finish\",\"terminal\":true}\n",
    )
    .unwrap();
    let next = later(&context, 86_400_001);
    assert_eq!(
        due_activity_retries(&context.journal, next.now_ms).unwrap()[0].day,
        context.day
    );
    let mut log = test_log(&next, "retry");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!((result.success, result.failed), (1, 0));
    assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    assert_eq!(recorder.waits.lock().unwrap().len(), 1); // Durable finish needs no new wait.
    assert!(
        due_activity_retries(&context.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn explicit_nonretryable_failure_parks_but_connection_failure_never_exhausts() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    let path = context.journal.join("talents/participation/use-1.jsonl");
    fs::write(&path, "{\"use_id\":\"use-1\"}\n{\"event\":\"error\",\"terminal\":true,\"reason_code\":\"invalid_config\",\"retryable\":false}\n").unwrap();
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    assert!(
        due_activity_retries(&context.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );
    let next = later(&context, 86_400_001);
    recorder.end_states.lock().unwrap().clear();
    let mut log = test_log(&next, "explicit-repair");
    assert_eq!(
        activity::run(&next, &mut log, "work_090000_300", "work", true, false, 1)
            .unwrap()
            .failed,
        0
    );
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
}

#[test]
fn a_story_that_keeps_failing_validation_parks_until_its_input_changes() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    // The runtime's own terminal event for a run whose schema retry is spent.
    let mut use_log = b"{\"event\":\"start\",\"use_id\":\"use-1\"}\n".to_vec();
    solstone_core_talent_runtime::emit_outcome_for_test(
        &mut use_log,
        solstone_core_talent_runtime::RuntimeOutcome::SchemaValidationFailed {
            talent: "participation".to_owned(),
            validation: serde_json::json!({"valid": false}),
        },
    );
    fs::write(
        context.journal.join("talents/participation/use-1.jsonl"),
        use_log,
    )
    .unwrap();
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    assert!(
        due_activity_retries(&context.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );
}

fn fail_retryable_activity_use(
    context: &context::ThinkContext,
    recorder: &Recorder,
    talent: &str,
    use_id: &str,
    reason: &str,
    terminal: bool,
) {
    use solstone_core_generate::{ReasonCode, ReasonCodeValue, RefusalReason, RefusedResponse};
    let policy = solstone_core_generate::contract()["reason_codes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["code"] == reason)
        .unwrap();
    assert_eq!(policy["retryable"], true);
    let mut bytes = format!("{{\"event\":\"start\",\"use_id\":\"{use_id}\"}}\n").into_bytes();
    let mut error = Vec::new();
    solstone_core_talent_runtime::emit_outcome_for_test(
        &mut error,
        solstone_core_talent_runtime::RuntimeOutcome::GenerateRefused {
            error: solstone_core_talent_runtime::StageError::new(
                "generate",
                "runtime",
                talent,
                "request refused",
            ),
            response: Box::new(RefusedResponse {
                id: None,
                reason: RefusalReason::ProviderResponseInvalid,
                reason_code: Some(ReasonCodeValue::Known(ReasonCode::new(reason).unwrap())),
                retryable: policy["retryable"].as_bool().unwrap(),
                blocking: policy["blocking"].as_bool().unwrap(),
                reset_at_ms: None,
                provider: Some("test".into()),
                detail: "request refused".into(),
            }),
        },
    );
    let mut event: Value = serde_json::from_slice(&error).unwrap();
    event["terminal"] = Value::Bool(terminal);
    bytes.extend(serde_json::to_vec(&event).unwrap());
    bytes.push(b'\n');
    let path = context
        .journal
        .join("talents")
        .join(talent)
        .join(format!("{use_id}.jsonl"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    recorder.end_states.lock().unwrap().insert(
        use_id.into(),
        solstone_core_cortex_client::UseEndState::Error,
    );
}

#[test]
fn context_refusal_stays_held_until_an_explicit_retry_and_can_recover() {
    use solstone_core_system::work_retry::{self, Unit};
    for recover in [false, true] {
        let (_journal, _roots, context, recorder) = fixture();
        fail_retryable_activity_use(
            &context,
            &recorder,
            "participation",
            "use-1",
            "context_window_exceeded",
            true,
        );
        assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
        assert!(
            due_activity_retries(&context.journal, i64::MAX)
                .unwrap()
                .is_empty()
        );
        assert!(!provenance(&context).exists());
        let unit = Unit::Activity {
            day: context.day.clone(),
            facet: "work".into(),
            activity: "work_090000_300".into(),
            talent: "participation".into(),
        };
        let input = work_retry::input::current(&context.journal, &unit).unwrap();
        seed_activity_retries(&context.journal, &context.day, context.now_ms).unwrap();
        fs::create_dir_all(context.journal.join("config")).unwrap();
        fs::write(
            context.journal.join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"local","model":"fixture-model"}}}"#,
        )
        .unwrap();
        assert_eq!(
            work_retry::input::current(&context.journal, &unit).unwrap(),
            input
        );
        assert!(
            due_activity_retries(&context.journal, i64::MAX)
                .unwrap()
                .is_empty()
        );
        assert!(
            work_retry::read(&context.journal, &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .permission(&input, work_retry::DECLARED_FIXES)
                .is_none()
        );
        work_retry::request(&context.journal, &unit).unwrap();
        let grant = work_retry::read(&context.journal, &unit.id().unwrap())
            .unwrap()
            .unwrap()
            .permission(&input, work_retry::DECLARED_FIXES)
            .unwrap();
        // The fake Cortex does not run a worker; consume the worker's normal
        // permission before it reports the next terminal outcome.
        {
            let _claim = work_retry::execution_claim(&context.journal, &unit).unwrap();
            work_retry::consume(
                &context.journal,
                &unit,
                &grant,
                "context_window_exceeded",
                &input,
                work_retry::DECLARED_FIXES,
            )
            .unwrap();
        }
        if recover {
            recorder.end_states.lock().unwrap().clear();
        } else {
            fail_retryable_activity_use(
                &context,
                &recorder,
                "participation",
                "use-2",
                "context_window_exceeded",
                true,
            );
        }
        let mut retry = later(&context, 3_600_001);
        retry.retry = Some((unit.clone(), grant.clone()));
        let mut log = test_log(&retry, "explicit-retry");
        let result =
            activity::run(&retry, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
        assert_eq!(result.success, usize::from(recover));
        assert_eq!(result.failed, usize::from(!recover));
        if !recover {
            let _claim = work_retry::execution_claim(&context.journal, &unit).unwrap();
            work_retry::finish(
                &context.journal,
                &unit,
                &grant,
                Some("context_window_exceeded"),
            )
            .unwrap();
        }
        assert_eq!(recorder.requests.lock().unwrap().len(), 2);
        assert_eq!(provenance(&context).exists(), recover);
        assert!(
            due_activity_retries(&context.journal, i64::MAX)
                .unwrap()
                .is_empty()
        );
        assert!(
            work_retry::read(&context.journal, &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .permission(&input, work_retry::DECLARED_FIXES)
                .is_none()
        );
    }
}

#[test]
fn context_holding_requires_that_exact_terminal_reason() {
    for (reason, terminal) in [("no_output", true), ("context_window_exceeded", false)] {
        let (_journal, _roots, context, recorder) = fixture();
        fail_retryable_activity_use(
            &context,
            &recorder,
            "participation",
            "use-1",
            reason,
            terminal,
        );
        assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
        assert_eq!(
            due_activity_retries(&context.journal, i64::MAX)
                .unwrap()
                .len(),
            1
        );
        assert!(
            crate::activity_work::discover_held_activities(&context.journal)
                .0
                .is_empty()
        );
    }
}

#[test]
fn context_holding_preserves_retryable_sibling_work() {
    let (_journal, roots, context, recorder) = fixture();
    fs::write(roots.path().join("talent/work_extra.md"), "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":2,\"output\":\"md\",\"activities\":[\"work\"]\n}\nWrite the activity.").unwrap();
    fail_retryable_activity_use(
        &context,
        &recorder,
        "participation",
        "use-1",
        "context_window_exceeded",
        true,
    );
    fail_retryable_activity_use(
        &context,
        &recorder,
        "work_extra",
        "use-2",
        "local_endpoint_unreachable",
        true,
    );
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    let next = later(&context, 3_600_001);
    assert_eq!(
        due_activity_retries(&context.journal, next.now_ms)
            .unwrap()
            .len(),
        1
    );
    recorder.end_states.lock().unwrap().clear();
    let mut log = test_log(&next, "sibling-retry");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!((result.success, result.failed), (1, 1));
    let requests = recorder.requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[2].name, "work_extra");
    assert!(!provenance(&context).exists());
    assert!(
        due_activity_retries(&context.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );
    let (held, errors) = crate::activity_work::discover_held_activities(&context.journal);
    assert!(errors.is_empty());
    assert!(
        matches!(held.as_slice(), [solstone_core_system::work_retry::Unit::Activity { talent, .. }] if talent == "participation")
    );
}

#[test]
fn changed_source_allows_one_context_retry_then_returns_to_held() {
    use solstone_core_system::work_retry::{self, Unit};
    let (_journal, _roots, context, recorder) = fixture();
    fail_retryable_activity_use(
        &context,
        &recorder,
        "participation",
        "use-1",
        "context_window_exceeded",
        true,
    );
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    let unit = Unit::Activity {
        day: context.day.clone(),
        facet: "work".into(),
        activity: "work_090000_300".into(),
        talent: "participation".into(),
    };
    let original = crate::activity_work::activity_held_input(&context.journal, &unit)
        .unwrap()
        .unwrap();
    let path = segment_dir(&context.journal, &context.day, "090000_300").join("talents/sense.json");
    let mut source: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    source["activity_summary"] = serde_json::json!("new relevant source");
    fs::write(path, serde_json::to_vec(&source).unwrap()).unwrap();
    let input = crate::activity_work::activity_held_input(&context.journal, &unit)
        .unwrap()
        .unwrap();
    assert_ne!(input, original);
    let grant = work_retry::read(&context.journal, &unit.id().unwrap())
        .unwrap()
        .unwrap()
        .permission(&input, work_retry::DECLARED_FIXES)
        .unwrap();
    {
        let _claim = work_retry::execution_claim(&context.journal, &unit).unwrap();
        work_retry::consume(
            &context.journal,
            &unit,
            &grant,
            "context_window_exceeded",
            &input,
            work_retry::DECLARED_FIXES,
        )
        .unwrap();
    }
    fail_retryable_activity_use(
        &context,
        &recorder,
        "participation",
        "use-2",
        "context_window_exceeded",
        true,
    );
    let mut retry = later(&context, 3_600_001);
    retry.retry = Some((unit.clone(), grant.clone()));
    let mut log = test_log(&retry, "changed-source-retry");
    assert_eq!(
        activity::run(&retry, &mut log, "work_090000_300", "work", false, false, 1)
            .unwrap()
            .failed,
        1
    );
    {
        let _claim = work_retry::execution_claim(&context.journal, &unit).unwrap();
        work_retry::finish(
            &context.journal,
            &unit,
            &grant,
            Some("context_window_exceeded"),
        )
        .unwrap();
    }
    for _ in 0..2 {
        assert_eq!(
            crate::activity_work::activity_held_input(&context.journal, &unit)
                .unwrap()
                .as_deref(),
            Some(input.as_str())
        );
        assert!(
            work_retry::read(&context.journal, &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .permission(&input, work_retry::DECLARED_FIXES)
                .is_none()
        );
    }
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
    assert!(
        due_activity_retries(&context.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );
    assert!(!provenance(&context).exists());
}

#[test]
fn repeated_connection_interruptions_remain_due_after_many_attempts() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    for attempt in 2..=12 {
        let next = later(&context, (attempt - 1) * 3_600_001);
        assert_eq!(
            due_activity_retries(&next.journal, next.now_ms)
                .unwrap()
                .len(),
            1
        );
        let id = format!("use-{attempt}");
        recorder
            .end_states
            .lock()
            .unwrap()
            .insert(id.clone(), solstone_core_cortex_client::UseEndState::Error);
        fs::write(context.journal.join("talents/participation").join(format!("{id}.jsonl")),
            format!("{{\"use_id\":\"{id}\"}}\n{{\"event\":\"error\",\"terminal\":true,\"reason_code\":\"local_endpoint_unreachable\",\"retryable\":true}}\n")).unwrap();
        let mut log = test_log(&next, "retry");
        assert_eq!(
            activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1)
                .unwrap()
                .failed,
            1
        );
        assert!(
            due_activity_retries(&next.journal, next.now_ms)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            due_activity_retries(&next.journal, next.now_ms + 3_600_000)
                .unwrap()
                .len(),
            1
        );
    }
    assert!(!provenance(&context).exists());
}

#[test]
fn replaced_destination_blocks_activity_work_and_reactivate_refuses_replacement() {
    let (_journal, _roots, context, recorder) = fixture();
    let original_decl = fs::read_to_string(context.journal.join("facets/work/facet.json")).unwrap();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());

    // Replace the facet declaration's identity on disk
    let facet_file = context.journal.join("facets/work/facet.json");
    fs::write(
        &facet_file,
        r#"{"id":"00000000-0000-4000-8000-000000000002","title":"Work Replacement"}"#,
    )
    .unwrap();

    let next = later(&context, 60_001);
    let mut log = test_log(&next, "retry");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    // Failed due to replaced destination identity blocking the work
    assert_eq!(result.failed, 1);
    assert_eq!(
        result.failed_names,
        vec![
            "the destination facet was replaced. reclassify the source segment; an old result cannot be applied to the replacement."
        ]
    );

    // Blocked work is not due for retries
    assert!(
        due_activity_retries(&next.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );

    // Reactivating while replaced STILL refuses with the exact error and stays blocked
    let mut reactivate_log = test_log(&next, "reactivate");
    let reactivate_result = activity::run(
        &next,
        &mut reactivate_log,
        "work_090000_300",
        "work",
        false,
        true,
        1,
    )
    .unwrap();
    assert_eq!(reactivate_result.failed, 1);
    assert_eq!(
        reactivate_result.failed_names,
        vec![
            "the destination facet was replaced. reclassify the source segment; an old result cannot be applied to the replacement."
        ]
    );

    // Restore original facet identity on disk
    fs::write(&facet_file, original_decl).unwrap();

    // Now reactivating succeeds!
    recorder.end_states.lock().unwrap().clear();
    let mut restore_log = test_log(&next, "restore");
    let restore_result = activity::run(
        &next,
        &mut restore_log,
        "work_090000_300",
        "work",
        false,
        true,
        1,
    )
    .unwrap();
    assert_eq!((restore_result.success, restore_result.failed), (1, 0));
    assert!(provenance(&next).exists());
}

#[test]
fn muted_destination_pauses_activity_work_and_unmuting_resumes_without_replaying_segment() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());

    // Mute destination facet
    // A journal keeps one enabled facet; the sibling lets "work" go.
    let _ = solstone_core_facets::create_facet(
        &context.journal,
        "personal",
        "Personal",
        "",
        "",
        "",
        None,
    );
    solstone_core_facets::set_facet_muted(&context.journal, "work", true).unwrap();

    let next = later(&context, 60_001);
    let mut log = test_log(&next, "retry");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!((result.success, result.failed), (0, 1));

    // Muted work is paused and not due
    assert!(
        due_activity_retries(&next.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );

    // Unmute destination facet
    solstone_core_facets::set_facet_muted(&context.journal, "work", false).unwrap();

    // Now due again without replaying segment
    let due = due_activity_retries(&next.journal, next.now_ms).unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].activity, "work_090000_300");

    recorder.end_states.lock().unwrap().clear();
    let mut resume_log = test_log(&next, "resume");
    let resume_result = activity::run(
        &next,
        &mut resume_log,
        "work_090000_300",
        "work",
        false,
        false,
        1,
    )
    .unwrap();
    assert_eq!((resume_result.success, resume_result.failed), (1, 0));
}

#[test]
fn activity_run_without_record_returns_exact_correction_error() {
    let (_journal, _roots, context, _recorder) = fixture();
    let mut log = test_log(&context, "test");
    let result = activity::run(
        &context,
        &mut log,
        "nonexistent_activity",
        "work",
        false,
        false,
        1,
    )
    .unwrap();
    assert_eq!(result.failed, 1);
    assert_eq!(
        result.failed_names,
        vec![
            "no activity record exists for this classification. after correcting the declaration, reprocess the source segment."
        ]
    );
}

#[test]
fn raw_output_refuses_replaced_or_muted_destination_without_writing() {
    let journal = tempdir().unwrap();
    solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None).unwrap();
    let original_id =
        solstone_core_facets::observe_facet_write_identity(journal.path(), "work").unwrap();

    let output_path = journal
        .path()
        .join("facets/work/activities/20260813/act_1/participation.json");
    let mut config = Map::new();
    config.insert(
        "output_path".to_owned(),
        Value::String(output_path.display().to_string()),
    );
    config.insert("facet".to_owned(), Value::String("work".to_owned()));
    config.insert("destination_id".to_owned(), Value::String(original_id));

    let prepared = solstone_core_talent_runtime::PreparedTalent::new(
        "participation".to_owned(),
        config.clone(),
    );

    // Valid output writes
    let wrote = solstone_core_talent_runtime::writers::write_output_if_configured(
        &prepared,
        &solstone_core_talent_runtime::ExecutionContext {
            journal: journal.path().to_path_buf(),
        },
        "{\"result\":1}",
    )
    .unwrap();
    assert!(wrote);
    assert!(output_path.exists());

    // Replace facet id
    let facet_file = journal.path().join("facets/work/facet.json");
    fs::write(
        &facet_file,
        r#"{"id":"00000000-0000-4000-8000-000000000099","title":"Replaced"}"#,
    )
    .unwrap();

    let output_path2 = journal
        .path()
        .join("facets/work/activities/20260813/act_2/participation.json");
    let mut config2 = config.clone();
    config2.insert(
        "output_path".to_owned(),
        Value::String(output_path2.display().to_string()),
    );
    let prepared2 =
        solstone_core_talent_runtime::PreparedTalent::new("participation".to_owned(), config2);

    let err = solstone_core_talent_runtime::writers::write_output_if_configured(
        &prepared2,
        &solstone_core_talent_runtime::ExecutionContext {
            journal: journal.path().to_path_buf(),
        },
        "{\"result\":2}",
    )
    .unwrap_err();
    assert!(err.contains("replaced"));
    assert!(!output_path2.exists());
}

#[test]
fn reactivate_with_missing_activity_row_returns_projection_only_even_if_facet_missing() {
    let (_journal, _roots, context, _recorder) = fixture();
    let mut log = test_log(&context, "test");
    let result = activity::run(
        &context,
        &mut log,
        "nonexistent_activity",
        "missing_facet",
        false,
        true,
        1,
    )
    .unwrap();
    assert_eq!(result.failed, 1);
    assert_eq!(
        result.failed_names,
        vec![
            "no activity record exists for this classification. after correcting the declaration, reprocess the source segment."
        ]
    );
}

#[test]
fn mixed_persist_ended_activities_batch_with_undeclared_and_muted_siblings() {
    let journal = tempdir().unwrap();
    let roots = tempdir().unwrap();
    let (talent_root, apps_root) = talent_roots(
        roots.path(),
        &[(
            "participation",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"json\",\"activities\":[\"work\",\"personal\"]\n}",
        )],
    );
    let (context, _recorder) = recorder_context(journal.path(), "20260813", 1_786_615_200_000);
    solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None).unwrap();
    solstone_core_facets::create_facet(journal.path(), "personal", "Personal", "", "", "", None)
        .unwrap();
    solstone_core_facets::set_facet_muted(journal.path(), "personal", true).unwrap();

    let context = context.with_talent_roots(talent_root, apps_root);

    // Segment 1: sense has undeclared "Work", declared "work", muted "personal", and undeclared "extra"
    let sense_active = serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": "mixed test",
        "facets": [
            {"facet": "Work", "level": "high", "activity": "work"},
            {"facet": "work", "level": "high", "activity": "work"},
            {"facet": "personal", "level": "high", "activity": "personal"},
            {"facet": "extra", "level": "high", "activity": "extra"}
        ]
    });
    let sense_idle = serde_json::json!({
        "density": "idle",
        "content_type": "idle",
        "facets": []
    });

    for (key, sense) in [("090000_300", &sense_active), ("090500_300", &sense_idle)] {
        let path = segment_dir(journal.path(), "20260813", key).join("talents");
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("sense.json"), serde_json::to_vec(sense).unwrap()).unwrap();
    }

    // Persist batch succeeds without failing solely because muted personal paused
    let outcome = replay(&context, &["090000_300", "090500_300"], true);
    assert!(outcome.is_ok(), "replay failed: {:?}", outcome);

    // Valid declared sibling "work" gets an activity record
    let work_activities = journal.path().join("facets/work/activities/20260813.jsonl");
    assert!(work_activities.exists());
    let work_content = fs::read_to_string(&work_activities).unwrap();
    assert!(work_content.contains("\"facet\":\"work\""));

    // Muted declared sibling "personal" gets an activity record
    let personal_activities = journal
        .path()
        .join("facets/personal/activities/20260813.jsonl");
    assert!(personal_activities.exists());
    let personal_content = fs::read_to_string(&personal_activities).unwrap();
    assert!(personal_content.contains("\"facet\":\"personal\""));

    // Undeclared / case-variant siblings do NOT create facet directories
    // A case-insensitive filesystem resolves facets/Work to facets/work, so
    // inspect the directory entries rather than testing that spelling as a path.
    assert!(
        !fs::read_dir(journal.path().join("facets"))
            .unwrap()
            .any(|entry| entry.unwrap().file_name() == "Work")
    );
    assert!(!journal.path().join("facets/extra").exists());
}

#[test]
fn write_sense_and_change_keeps_undeclared_in_sense_and_filters_facets() {
    let (journal, _roots, context, _recorder) = fixture();
    solstone_core_facets::create_facet(journal.path(), "personal", "Personal", "", "", "", None)
        .unwrap();
    solstone_core_facets::set_facet_muted(journal.path(), "personal", true).unwrap();

    let segment_path = segment_dir(journal.path(), "20260813", "100000_300");
    let sense_obj = serde_json::json!({
        "density": "active",
        "content_type": "mixed",
        "activity_summary": "summary test",
        "facets": [
            {"facet": "Work", "level": "high"},
            {"facet": "work", "level": "high"},
            {"facet": "personal", "level": "medium"},
            {"facet": "other_undeclared", "level": "low"}
        ]
    });
    let sense_map = sense_obj.as_object().unwrap();

    let mut log = test_log(&context, "projection");
    crate::segment::write_sense_and_change(
        &context,
        &mut log,
        "100000_300",
        Some("default"),
        &segment_path,
        sense_map,
    )
    .unwrap();

    let talents = segment_path.join("talents");

    // talents/sense.json retains all original entries (including undeclared and case variant)
    let written_sense: serde_json::Value =
        serde_json::from_slice(&fs::read(talents.join("sense.json")).unwrap()).unwrap();
    let sense_facets = written_sense["facets"].as_array().unwrap();
    let sense_slugs: Vec<&str> = sense_facets
        .iter()
        .filter_map(|f| f["facet"].as_str())
        .collect();
    assert_eq!(
        sense_slugs,
        vec!["Work", "work", "personal", "other_undeclared"]
    );

    // talents/facets.json contains only exact declared slugs (work and muted personal)
    let written_facets: serde_json::Value =
        serde_json::from_slice(&fs::read(talents.join("facets.json")).unwrap()).unwrap();
    let facets_arr = written_facets.as_array().unwrap();
    let declared_slugs: Vec<&str> = facets_arr
        .iter()
        .filter_map(|f| f["facet"].as_str())
        .collect();
    assert_eq!(declared_slugs, vec!["work", "personal"]);
}

#[test]
fn destination_failures_park_first_admission_and_preserve_source() {
    for malformed in [false, true] {
        let (_journal, _roots, context, recorder) = fixture();
        let row = serde_json::json!({"id":"orphan","activity":"work","facet":"work","segments":["090000_300"]});
        let path = context
            .journal
            .join("facets/work/activities/20260813.jsonl");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!("{row}\n")).unwrap();
        let declaration = context.journal.join("facets/work/facet.json");
        if malformed {
            fs::write(&declaration, b"not json").unwrap();
        } else {
            fs::remove_file(&declaration).unwrap();
        }
        let before = fs::read(&path).unwrap();
        let mut log = test_log(&context, "bad-destination");
        assert_eq!(
            activity::run(&context, &mut log, "orphan", "work", false, false, 1)
                .unwrap()
                .failed,
            1
        );
        assert!(
            crate::activity_work::has_persisted_disposition(
                &context.journal,
                &context.day,
                "work",
                "orphan"
            )
            .unwrap()
        );
        assert!(
            due_activity_retries(&context.journal, i64::MAX)
                .unwrap()
                .is_empty()
        );
        assert!(recorder.requests.lock().unwrap().is_empty());
        assert_eq!(fs::read(&path).unwrap(), before);
        if malformed {
            assert_eq!(fs::read(declaration).unwrap(), b"not json");
        }
    }
}

#[test]
fn paused_work_reclassifies_missing_destination_then_folds_late_finish() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    // A journal keeps one enabled facet; the sibling lets "work" go.
    let _ = solstone_core_facets::create_facet(
        &context.journal,
        "personal",
        "Personal",
        "",
        "",
        "",
        None,
    );
    solstone_core_facets::set_facet_muted(&context.journal, "work", true).unwrap();
    let next = later(&context, 60_001);
    let mut log = test_log(&next, "mute");
    activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    // A journal keeps one enabled facet; the sibling lets "work" go.
    let _ = solstone_core_facets::create_facet(
        &context.journal,
        "personal",
        "Personal",
        "",
        "",
        "",
        None,
    );
    solstone_core_facets::delete_facet(
        &solstone_core_removals::Removal::begin(
            &context.journal,
            solstone_core_removals::Action::FacetDelete,
            solstone_core_removals::Surface::Cli,
        ),
        "work",
    )
    .unwrap();
    assert_eq!(
        due_activity_retries(&context.journal, next.now_ms)
            .unwrap()
            .len(),
        1
    );
    let mut log = test_log(&next, "deleted");
    assert_eq!(
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1)
            .unwrap()
            .failed,
        1
    );
    assert!(
        due_activity_retries(&context.journal, i64::MAX)
            .unwrap()
            .is_empty()
    );
    fs::write(
        context.journal.join("talents/participation/use-1.jsonl"),
        "{\"use_id\":\"use-1\"}\n{\"event\":\"finish\",\"terminal\":true}\n",
    )
    .unwrap();
    assert_eq!(
        due_activity_retries(&context.journal, next.now_ms)
            .unwrap()
            .len(),
        1
    );
    let mut log = test_log(&next, "late-finish");
    assert_eq!(
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1)
            .unwrap()
            .success,
        1
    );
    assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    assert!(!context.journal.join("facets/work").exists());
}

#[test]
fn corrupted_work_is_not_silently_replaced_and_legacy_declaration_adopts_once() {
    let (_journal, _roots, context, recorder) = fixture();
    let decl = context.journal.join("facets/work/facet.json");
    fs::write(&decl, r#"{"title":"Historical","extra":"preserve"}"#).unwrap();
    let row =
        serde_json::json!({"id":"old","activity":"work","facet":"work","segments":["090000_300"]});
    let path = context
        .journal
        .join("facets/work/activities/20260813.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("{row}\n")).unwrap();
    fail_first(&context, &recorder);
    let mut log = test_log(&context, "historical");
    activity::run(&context, &mut log, "old", "work", false, false, 1).unwrap();
    let declaration: Value = serde_json::from_slice(&fs::read(&decl).unwrap()).unwrap();
    assert_eq!(declaration["extra"], "preserve");
    let bound = recorder.requests.lock().unwrap()[0].config["destination_id"].clone();
    assert_eq!(declaration["id"], bound);
    let work = fs::read_dir(context.journal.join("health/activity-work"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|x| x == "json"))
        .unwrap();
    fs::write(&work, b"corrupted").unwrap();
    let next = later(&context, 60_001);
    let mut log = test_log(&next, "corrupt");
    assert!(
        activity::run(&next, &mut log, "old", "work", false, false, 1)
            .unwrap_err()
            .contains("malformed activity work")
    );
    assert_eq!(fs::read(work).unwrap(), b"corrupted");
    assert_eq!(recorder.requests.lock().unwrap().len(), 1);
}

#[test]
fn unreadable_projection_retries_retained_source_and_keeps_valid_siblings() {
    use solstone_core_system_health::{
        FilesystemHealthLogSource, ThoughtVerdict, lookup_segment_progress, read_segment_progress,
        segment_fully_thought,
    };
    let (_journal, _roots, context, recorder) = fixture();
    solstone_core_facets::create_facet(&context.journal, "second", "Second", "", "", "", None)
        .unwrap();
    let declaration = context.journal.join("facets/second/facet.json");
    let saved = fs::read(&declaration).unwrap();
    fs::remove_file(&declaration).unwrap();
    fs::create_dir(&declaration).unwrap();
    // Retained context outside the selected repair must never acquire new activity work.
    for (key, value) in [
        (
            "120000_300",
            serde_json::json!({"density":"active","content_type":"work","facets":[{"facet":"work","level":"high","activity":"work"}]}),
        ),
        (
            "120500_300",
            serde_json::json!({"density":"idle","content_type":"idle","facets":[]}),
        ),
    ] {
        let path = segment_dir(&context.journal, &context.day, key).join("talents");
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("sense.json"), serde_json::to_vec(&value).unwrap()).unwrap();
    }
    let source =
        segment_dir(&context.journal, &context.day, "090000_300").join("talents/sense.json");
    let bytes = serde_json::to_vec(
        &serde_json::json!({"density":"active","content_type":"work","facets":[
            {"facet":"second","level":"high","activity":"work"},
            {"facet":"work","level":"high","activity":"work"}
        ]}),
    )
    .unwrap();
    fs::write(&source, &bytes).unwrap();
    assert!(
        replay(&context, &["090000_300", "090500_300"], false)
            .unwrap_err()
            .contains("routing remains pending")
    );
    assert!(
        context
            .journal
            .join("facets/work/activities/20260813.jsonl")
            .exists()
    );
    assert!(
        !context
            .journal
            .join("facets/second/activities/20260813.jsonl")
            .exists()
    );
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let generation =
        solstone_core_journal_io::bump_stream_marker(&context.journal, &context.day).unwrap();
    let fingerprint =
        solstone_core_system::catchup::read_raw_input_fingerprint(&context.journal, &context.day)
            .unwrap();
    solstone_core_journal_io::publish_daily_marker_if_current(
        &context.journal,
        &context.day,
        generation,
        &fingerprint,
        || Ok(fingerprint.clone()),
    )
    .unwrap();
    let coverage = solstone_core_system::daily_coverage::DailyCoverage {
        maintenance: None,
        day: context.day.clone(),
        as_of_ms: context.now_ms,
        state: solstone_core_system::daily_coverage::CoverageState::Current,
        units: vec![],
    };
    assert!(
        !solstone_core_system_health::day_is_complete_with(
            &context.journal,
            &context.day,
            Ok(&coverage)
        )
        .unwrap()
    );
    assert!(
        solstone_core_system::catchup::days_with_expired_retry(
            &context.journal,
            &std::collections::BTreeSet::new(),
            std::time::UNIX_EPOCH + std::time::Duration::from_millis(context.now_ms as u64)
        )
        .unwrap()
        .is_empty()
    );
    assert_eq!(
        solstone_core_system::catchup::days_with_expired_retry(
            &context.journal,
            &std::collections::BTreeSet::new(),
            std::time::UNIX_EPOCH
                + std::time::Duration::from_millis(context.now_ms as u64 + 600_001)
        )
        .unwrap(),
        vec![context.day.clone()]
    );
    let progress = read_segment_progress(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .unwrap();
    let mut state = lookup_segment_progress(&progress.value, "default", "090000_300")
        .unwrap()
        .clone();
    state.sensed = true;
    state.density = Some("idle".to_owned());
    assert_eq!(
        segment_fully_thought(Some(&state)),
        ThoughtVerdict::Dispatched("facet_routing".to_owned())
    );
    let before = recorder.requests.lock().unwrap().len();
    let mut other_log = test_log(&context, "unselected-pending");
    other_log.log(
        "facet.routing_pending",
        context.now_ms + 1,
        serde_json::json!({"day":context.day,"segment":"120000_300","stream":"default"})
            .as_object()
            .unwrap()
            .clone(),
    );
    other_log.finish().unwrap();
    fs::remove_dir(&declaration).unwrap();
    fs::write(&declaration, saved).unwrap();
    fs::write(context.talent_root.join("sense.md"), "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}\nfixture").unwrap();
    let pending = solstone_core_system_health::read_pending_facet_routing(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .unwrap();
    let expected =
        solstone_core_system::catchup::read_raw_input_fingerprint(&context.journal, &context.day)
            .unwrap();
    assert_eq!(
        pending.value.values().next().unwrap().as_deref(),
        Some(expected.as_str()),
        "{pending:?}"
    );
    let next = later(&context, 600_001);
    let mut log = test_log(&next, "routing-retry");
    let result = segment::run_repair_batch_with_activity(
        &next,
        &mut log,
        vec![("090000_300".to_owned(), Some("default".to_owned()))],
        false,
        1,
        1,
        None,
        vec![],
        false,
        // The day's repair mode: a pending routing retry is not current work.
        segment::CurrentSegment::Skip,
    )
    .unwrap();
    assert_eq!(result.failed, 0, "{result:?}");
    assert!(
        context
            .journal
            .join("facets/second/activities/20260813.jsonl")
            .exists(),
        "source after repair: {}; pending: {pending:?}",
        String::from_utf8_lossy(&fs::read(&source).unwrap())
    );
    let requests = recorder.requests.lock().unwrap();
    assert_eq!(requests.len(), before + 1); // Only the newly eligible activity, never Sense or the completed sibling.
    assert!(requests.iter().all(|request| request.name != "sense"));
    let still_pending = solstone_core_system_health::read_pending_facet_routing(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .unwrap();
    assert_eq!(still_pending.value.len(), 1);
    assert_eq!(
        still_pending.value.keys().next().unwrap().segment,
        "120000_300"
    );
    let progress = read_segment_progress(
        &FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .unwrap();
    assert!(
        lookup_segment_progress(&progress.value, "default", "090000_300")
            .unwrap()
            .completed
            .contains("facet_routing")
    );
    assert_eq!(fs::read(&source).unwrap(), bytes);
}

#[test]
fn streamless_replay_uses_the_resolved_routing_coordinate_and_changed_source_regenerates() {
    let (_journal, _roots, context, recorder) = fixture();
    let declaration = context.journal.join("facets/work/facet.json");
    let saved = fs::read(&declaration).unwrap();
    fs::remove_file(&declaration).unwrap();
    fs::create_dir(&declaration).unwrap();
    let mut log = test_log(&context, "without-stream");
    assert!(
        segment::replay_activity_state(
            &context,
            &mut log,
            &[("090000_300".to_owned(), None)],
            false,
            1,
            false,
            true
        )
        .is_err()
    );
    let pending = solstone_core_system_health::read_pending_facet_routing(
        &solstone_core_system_health::FilesystemHealthLogSource::new(&context.journal),
        &context.day,
    )
    .unwrap();
    assert_eq!(pending.value.len(), 1);
    assert_eq!(
        pending.value.keys().next().unwrap().stream.as_deref(),
        Some("default")
    );
    fs::remove_dir(&declaration).unwrap();
    fs::write(&declaration, saved).unwrap();
    fs::write(
        segment_dir(&context.journal, &context.day, "090000_300").join("chat.jsonl"),
        b"{\"text\":\"changed source\"}\n",
    )
    .unwrap();
    fs::write(context.talent_root.join("sense.md"), "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"segment\",\"priority\":1,\"output\":\"json\"\n}\nfixture").unwrap();
    let next = later(&context, 600_001);
    let mut log = test_log(&next, "changed-source");
    segment::run(
        &next,
        &mut log,
        "090000_300",
        false,
        None,
        1,
        None,
        false,
        &[],
    )
    .unwrap();
    assert!(
        recorder
            .requests
            .lock()
            .unwrap()
            .iter()
            .any(|request| request.name == "sense")
    );
}

#[test]
fn unreadable_activity_declaration_retries_with_backoff_and_same_identity() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    let declaration = context.journal.join("facets/work/facet.json");
    let saved = fs::read(&declaration).unwrap();
    fs::remove_file(&declaration).unwrap();
    fs::create_dir(&declaration).unwrap();
    let next = later(&context, 60_001);
    let mut log = test_log(&next, "unreadable");
    assert_eq!(
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1)
            .unwrap()
            .failed,
        1
    );
    assert!(
        due_activity_retries(&context.journal, next.now_ms)
            .unwrap()
            .is_empty()
    );
    assert_eq!(recorder.requests.lock().unwrap().len(), 1);
    fs::remove_dir(&declaration).unwrap();
    fs::write(&declaration, saved).unwrap();
    recorder.end_states.lock().unwrap().clear();
    let next = later(&next, 120_001);
    assert_eq!(
        due_activity_retries(&context.journal, next.now_ms)
            .unwrap()
            .len(),
        1
    );
    let mut log = test_log(&next, "restored");
    assert_eq!(
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1)
            .unwrap()
            .success,
        1
    );
    assert_eq!(recorder.requests.lock().unwrap().len(), 2);
}

#[test]
fn an_activity_row_moved_here_by_a_facet_merge_runs_and_is_adopted() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    let work =
        solstone_core_facets::observe_facet_write_identity(&context.journal, "work").unwrap();

    // As a facet merge leaves it: the row still names the merged facet's id.
    let merged = "77777777-7777-4777-8777-777777777777";
    fs::write(
        context.journal.join("facets/retired.json"),
        serde_json::json!({"names": {"old": {"state": "merged", "id": merged, "successor": work}}})
            .to_string(),
    )
    .unwrap();
    let day = context
        .journal
        .join("facets/work/activities/20260813.jsonl");
    let rows = fs::read_to_string(&day).unwrap();
    assert!(rows.contains(&work));
    fs::write(&day, rows.replace(&work, merged)).unwrap();

    recorder.end_states.lock().unwrap().clear();
    let next = later(&context, 60_001);
    let mut log = test_log(&next, "retry");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!((result.success, result.failed), (1, 0));
    assert!(provenance(&next).exists());
    let record = solstone_core_facets::get_activity_record(
        &context.journal,
        "work",
        "20260813",
        "work_090000_300",
    )
    .unwrap()
    .unwrap();
    assert_eq!(record["destination_id"], work.as_str());
}

/// The replayed day's row, pointed at a merged-away facet as a facet merge
/// leaves it. With `record`, the merge is in `facets/retired.json`.
fn move_row_to_merged_facet(context: &context::ThinkContext, record: bool) -> String {
    let work =
        solstone_core_facets::observe_facet_write_identity(&context.journal, "work").unwrap();
    let merged = "77777777-7777-4777-8777-777777777777";
    if record {
        fs::write(
            context.journal.join("facets/retired.json"),
            serde_json::json!({"names": {"old": {"state": "merged", "id": merged, "successor": work}}})
                .to_string(),
        )
        .unwrap();
    }
    let day = context
        .journal
        .join("facets/work/activities/20260813.jsonl");
    let rows = fs::read_to_string(&day).unwrap();
    fs::write(&day, rows.replace(&work, merged)).unwrap();
    work
}

#[test]
fn a_moved_activity_row_with_no_earlier_work_runs_under_the_facet_it_joined() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    // No earlier work: the row's own id is the one every check sees.
    fs::remove_dir_all(context.journal.join("health/activity-work")).unwrap();
    let work = move_row_to_merged_facet(&context, true);

    recorder.end_states.lock().unwrap().clear();
    let next = later(&context, 60_001);
    let mut log = test_log(&next, "fresh");
    let result =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!((result.success, result.failed), (1, 0));
    let requests = recorder.requests.lock().unwrap();
    let request = &requests.last().unwrap().config;
    assert_eq!(request["destination_id"], work.as_str());
    assert_eq!(request["activity"]["destination_id"], work.as_str());
}

#[test]
fn work_an_earlier_version_blocked_for_a_merged_facet_runs_once_the_row_is_adopted() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    fs::remove_dir_all(context.journal.join("health/activity-work")).unwrap();
    // Before the merge is on record, the row blocks as it always did.
    move_row_to_merged_facet(&context, false);
    recorder.end_states.lock().unwrap().clear();
    let next = later(&context, 60_001);
    let mut log = test_log(&next, "blocked");
    let blocked =
        activity::run(&next, &mut log, "work_090000_300", "work", false, false, 1).unwrap();
    assert_eq!(blocked.failed, 1);

    // With the merge on record, the next ordinary run adopts and proceeds.
    move_row_to_merged_facet(&context, true);
    let later_run = later(&next, 60_001);
    let mut log = test_log(&later_run, "adopted");
    let result = activity::run(
        &later_run,
        &mut log,
        "work_090000_300",
        "work",
        false,
        false,
        1,
    )
    .unwrap();
    assert_eq!((result.success, result.failed), (1, 0));
}

#[test]
fn malformed_activity_sibling_does_not_hide_a_valid_due_retry() {
    let (_journal, _roots, context, recorder) = fixture();
    fail_first(&context, &recorder);
    assert!(replay(&context, &["090000_300", "090500_300"], true).is_err());
    fs::write(
        context.journal.join("health/activity-work/broken.json"),
        "{",
    )
    .unwrap();
    let (due, gaps) =
        crate::activity_work::discover_activity_retries(&context.journal, context.now_ms + 60_001);
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].activity, "work_090000_300");
    assert_eq!(gaps.len(), 1);
    assert!(gaps[0].contains("broken.json"));
}

#[test]
fn changed_input_readmission_preserves_completed_and_unresolved_siblings() {
    use crate::activity_work::ActivityWork;
    use solstone_core_system::work_retry::{Attempt, Unit};
    let (_journal, _roots, context, _recorder) = fixture();
    let names = ["participation", "completed", "unresolved"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut work = ActivityWork::begin_held(
        &context,
        "work",
        "work_090000_300",
        ("old".into(), Ok(None)),
        names,
        false,
        None,
    )
    .unwrap();
    work.complete("completed").unwrap();
    work.park("participation", "schema_invalid", &context)
        .unwrap();
    work.dispatched("unresolved", "owner-action-in-doubt")
        .unwrap();
    drop(work);
    let mut retry = context.clone();
    retry.retry = Some((
        Unit::Activity {
            day: context.day.clone(),
            facet: "work".into(),
            activity: "work_090000_300".into(),
            talent: "participation".into(),
        },
        Attempt {
            cause: "input:new".into(),
            input: "new".into(),
            reason: "schema_invalid".into(),
        },
    ));
    let names = ["participation", "completed", "unresolved"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut work = ActivityWork::begin_held(
        &retry,
        "work",
        "work_090000_300",
        ("new".into(), Ok(None)),
        names,
        false,
        None,
    )
    .unwrap();
    assert!(!work.contains("completed"));
    assert_eq!(work.use_id("unresolved"), Some("owner-action-in-doubt"));
    work.complete("participation").unwrap();
    assert!(!work.is_complete());
    // Only a later accepted receipt permits finishing the unresolved sibling.
    work.complete("unresolved").unwrap();
    work.finish(&retry).unwrap();
    drop(work);
    let names = ["participation", "completed", "unresolved"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let work = ActivityWork::begin_held(
        &context,
        "work",
        "work_090000_300",
        ("new".into(), Ok(None)),
        names,
        false,
        None,
    )
    .unwrap();
    assert!(
        work.is_complete(),
        "new provenance must prevent an ordinary enqueue from replaying any sibling"
    );
}

#[test]
fn parked_success_after_thinker_crash_is_due_for_receipt_reconciliation() {
    use crate::activity_work::ActivityWork;
    let (_journal, _roots, context, _recorder) = fixture();
    let mut work = ActivityWork::begin_held(
        &context,
        "work",
        "work_090000_300",
        ("input".into(), Ok(None)),
        ["participation".into()].into_iter().collect(),
        false,
        None,
    )
    .unwrap();
    work.park("participation", "schema_invalid", &context)
        .unwrap();
    work.dispatched("participation", "finished-retry").unwrap();
    work.start_attempt(i64::MAX - 1000).unwrap();
    drop(work);
    let use_path = context
        .journal
        .join("talents/participation/finished-retry.jsonl");
    fs::create_dir_all(use_path.parent().unwrap()).unwrap();
    fs::write(&use_path, "{\"event\":\"start\",\"use_id\":\"finished-retry\"}\n{\"event\":\"finish\",\"use_id\":\"finished-retry\"}\n").unwrap();
    assert_eq!(due_activity_retries(&context.journal, 0).unwrap().len(), 1);
    assert!(
        crate::activity_work::discover_held_activities(&context.journal)
            .0
            .is_empty()
    );
}

#[test]
fn work_held_for_a_missing_record_is_closed_by_the_run_that_holds_it() {
    let (_journal, _roots, context, recorder) = fixture();
    replay(&context, &["090000_300", "090500_300", "091000_300"], false).unwrap();
    let asked = recorder.requests.lock().unwrap().len();
    fs::remove_file(provenance(&context)).unwrap();
    let claim = activity::enqueue(&context, "work_090000_300", "work", true)
        .unwrap()
        .expect("recorded work");
    fs::remove_file(
        context
            .journal
            .join("facets/work/activities/20260813.jsonl"),
    )
    .unwrap();
    let mut log = test_log(&context, "test");
    let result = activity::run_held(
        &context,
        &mut log,
        "work_090000_300",
        "work",
        false,
        false,
        1,
        Some(claim),
    )
    .unwrap();
    assert_eq!(result.failed, 1, "{result:?}");
    assert_eq!(recorder.requests.lock().unwrap().len(), asked);
    assert!(
        crate::activity_work::has_persisted_disposition(
            &context.journal,
            &context.day,
            "work",
            "work_090000_300"
        )
        .unwrap()
    );
}
