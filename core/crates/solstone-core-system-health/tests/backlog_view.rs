// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_system_health::{
    BACKLOG_DEFAULT_WINDOW, BACKLOG_STATE_COMPLETE, BACKLOG_STATE_PENDING, BACKLOG_STATE_STUCK,
    BACKLOG_STATE_UNKNOWN, BacklogDay, BacklogError, BacklogUnit, BacklogView, BackoffSummary,
    CappedDailySummary, CappedDailyUnit, FilesystemHealthLogSource, FilesystemSegmentSource,
    HealthError, HealthLogSource, MODALITY_INPUT_AGED_MS, SegmentRepairSummary, SegmentSource,
    backlog_day_reason_copy, read_backlog_view, read_backoff_summary,
    read_segment_repair_attempted, read_segment_repair_summary,
};
use tempfile::TempDir;

const NOW_MS: i64 = 1_800_000_000_000;

fn now() -> Timestamp {
    Timestamp::from_millisecond(NOW_MS).unwrap()
}

fn health(root: &Path, day: &str, lines: &[&str]) {
    let directory = root.join("chronicle").join(day).join("health");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("001.jsonl"), lines.join("\n") + "\n").unwrap();
}

fn screen_segment(root: &Path, day: &str, segment: &str) -> PathBuf {
    let path = root.join("chronicle").join(day).join(segment);
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("screen.jsonl"), "{}\n{\"timestamp\":0}\n").unwrap();
    path
}

fn raw_audio_segment(root: &Path, day: &str, segment: &str, modified: SystemTime) -> PathBuf {
    let path = root.join("chronicle").join(day).join(segment);
    fs::create_dir_all(&path).unwrap();
    let audio = path.join("audio.wav");
    fs::write(&audio, b"fixture").unwrap();
    fs::File::open(&audio)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
    path
}

fn pending_audio_jsonl_segment(
    root: &Path,
    day: &str,
    segment: &str,
    modified: SystemTime,
) -> PathBuf {
    let path = root.join("chronicle").join(day).join(segment);
    fs::create_dir_all(&path).unwrap();
    let jsonl = path.join("audio.jsonl");
    // Without a recording, only a processing record that still owes speech
    // keeps the sidecar pending; a bare header has nothing to transcribe.
    fs::write(
        &jsonl,
        "{\"_solstone_processing\":{\"state\":\"analyzed\"}}\n",
    )
    .unwrap();
    fs::File::open(&jsonl)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
    path
}

fn ms_ago(ms_before_now: i64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_millis(u64::try_from(NOW_MS - ms_before_now).unwrap())
}

fn incomplete(root: &Path, day: &str, ms: i64) {
    incomplete_at(
        root,
        day,
        SystemTime::UNIX_EPOCH + Duration::from_millis(u64::try_from(ms).unwrap()),
    );
}

fn incomplete_at(root: &Path, day: &str, modified: SystemTime) {
    let path = root
        .join("chronicle")
        .join(day)
        .join("health/stream.updated");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "stream\n").unwrap();
    fs::File::open(path)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
}

/// Enable one daily output the day does not have yet, so a whole-day catch-up
/// still has work: the only time the planner queues one.
fn owe_a_daily_output(root: &Path, day: &str) {
    super::configure_daily_work(root, Some("morning_briefing"));
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    assert!(coverage.state.is_owed(), "{:?}", coverage.state);
}

fn view(root: &Path, window: usize) -> BacklogView {
    if !root.join("config/journal.json").exists() {
        super::configure_daily_work(root, None);
    }
    read_backlog_view(
        &FilesystemHealthLogSource::new(root),
        &FilesystemSegmentSource,
        root,
        window,
        now(),
    )
    .unwrap()
}

#[test]
fn complete_pending_and_stuck_days_keep_python_state_and_counts() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    fs::create_dir_all(root.join("chronicle/20990101")).unwrap();

    let pending_day = "20990102";
    screen_segment(root, pending_day, "120000_60");
    health(
        root,
        pending_day,
        &[
            r#"{"event":"sense.complete","ts":1,"mode":"segment","stream":"_default","segment":"120000_60","density":"active"}"#,
        ],
    );
    incomplete(root, pending_day, NOW_MS - 1_000);

    let stuck_day = "20990103";
    screen_segment(root, stuck_day, "120000_60");
    health(
        root,
        stuck_day,
        &[
            r#"{"event":"sense.complete","ts":1,"mode":"segment","stream":"_default","segment":"120000_60","density":"active"}"#,
            r#"{"event":"talent.fail","ts":2000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents","reason_code":"no_output"}"#,
            r#"{"event":"talent.fail","ts":3000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents","reason_code":"no_output"}"#,
            r#"{"event":"talent.fail","ts":4000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents","reason_code":"no_output"}"#,
        ],
    );
    incomplete(root, stuck_day, 4_000);

    let result = view(root, 30);
    assert_eq!(result.days.len(), 3);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK, "{result:?}");
    assert_eq!(result.days[1].state, BACKLOG_STATE_PENDING);
    assert_eq!(result.days[2].state, BACKLOG_STATE_COMPLETE);
    assert_eq!((result.pending_days, result.stuck_days), (1, 1));
    assert_eq!(result.oldest_pending_day.as_deref(), Some(pending_day));
    assert!(result.errors.is_empty());
    assert!(!result.degraded);
    assert_eq!(
        result.days[0],
        BacklogDay {
            daily_coverage: Some(solstone_core_system::daily_coverage::DailyCoverage {
                maintenance: None,
                day: stuck_day.to_owned(),
                as_of_ms: NOW_MS,
                state: solstone_core_system::daily_coverage::CoverageState::Current,
                units: Vec::new()
            }),
            day: stuck_day.to_owned(),
            state: BACKLOG_STATE_STUCK.to_owned(),
            segments: 1,
            units: 1,
            not_sensed: 0,
            why: vec![BacklogUnit {
                mode: "segment".to_owned(),
                name: "documents".to_owned(),
                facet: None,
                stream: Some("_default".to_owned()),
                segment: Some("120000_60".to_owned()),
                activity: None,
                why: "failed".to_owned(),
                reason_code: Some("no_output".to_owned()),
                provider: None,
                model: None,
                trailing_fail_count: 3,
                last_fail_ts: Some(4_000),
                stuck: true,
                owner_conflict_kind: None,
                lifecycle_state: None,
            }],
            reason: Some("failing_step".to_owned()),
            reason_code: Some("no_output".to_owned()),
            provider: None,
            model: None,
            error: None,
            backoff: None,
            segment_repair: None,
            capped_daily: None,
            unfinished_activities: None,
        }
    );
}

#[test]
fn repair_reader_honors_fingerprint_and_malformed_state_becomes_unknown_day() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    fs::create_dir_all(root.join("chronicle").join(day)).unwrap();
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        &state,
        json!({"version":1,"entries":{format!("{day}:segment-repair"):{
            "fingerprint":"wrong", "attempts":1, "consecutive_non_completion":1
        }}})
        .to_string(),
    )
    .unwrap();
    assert!(read_segment_repair_summary(root, day).is_none());
    assert!(read_segment_repair_attempted(root, day));

    fs::write(&state, "not json").unwrap();
    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_UNKNOWN);
    assert_eq!(
        result.days[0].error.as_ref().unwrap().stage,
        "segment_repair"
    );
    assert!(result.errors.is_empty());
    assert!(result.degraded);
}

#[test]
fn catchup_readers_project_backoff_and_progressing_repair() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    fs::create_dir_all(root.join("chronicle").join(day)).unwrap();
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version":1,"entries":{
            format!("{day}:daily-catchup"):{"entered_backoff_at":1,"attempts":3,"consecutive_non_completion":3,"last_outcome":"","next_retry_at":2.5},
            format!("{day}:segment-repair"):{"fingerprint":fingerprint,"attempts":2,"last_outcome":"progressing","cleared":false,"remaining":0,"exit_reason":"wall_clock_exceeded","next_retry_at":4.5}
        }})
        .to_string(),
    )
    .unwrap();
    let backoff = read_backoff_summary(root, day).unwrap();
    assert!(backoff.backoff_stuck);
    assert_eq!(backoff.last_outcome, "");
    assert!(read_segment_repair_attempted(root, day));
    let repair = read_segment_repair_summary(root, day).unwrap();
    assert_eq!(repair.status, "progressing");
    assert_eq!(repair.cleared, Some(Value::Bool(false)));
    assert_eq!(repair.remaining, Some(json!(0)));
    assert_eq!(
        repair.repair_reason_code.as_deref(),
        Some("wall_clock_exceeded")
    );
}

#[test]
fn progressing_repair_empty_exit_reason_falls_back_to_reason_code() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    fs::create_dir_all(root.join("chronicle").join(day)).unwrap();
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version":1,"entries":{format!("{day}:segment-repair"):{
            "fingerprint":fingerprint,"attempts":1,"last_outcome":"progressing",
            "exit_reason":"","reason_code":"wall_clock_exceeded"
        }}})
        .to_string(),
    )
    .unwrap();
    assert_eq!(
        read_segment_repair_summary(root, day)
            .unwrap()
            .repair_reason_code
            .as_deref(),
        Some("wall_clock_exceeded")
    );
}

struct FailingHealth;

impl HealthLogSource for FailingHealth {
    fn health_log_paths(&self, _day: &str) -> Result<Vec<PathBuf>, HealthError> {
        Err(HealthError::Source("injected health failure".to_owned()))
    }
}

struct FailingSegments;

impl SegmentSource for FailingSegments {
    fn segments(
        &self,
        _journal: &Path,
        _day: &str,
    ) -> Result<Vec<solstone_core_journal_io::Segment>, HealthError> {
        Err(HealthError::Source("injected segment failure".to_owned()))
    }
}

#[test]
fn terminal_and_segment_fold_errors_are_view_errors() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    incomplete(root, day, NOW_MS);
    let terminal =
        read_backlog_view(&FailingHealth, &FilesystemSegmentSource, root, 1, now()).unwrap();
    assert_eq!(
        terminal.days[0].error.as_ref().unwrap().stage,
        "terminal_states"
    );
    assert_eq!(terminal.errors.len(), 1);
    assert_eq!(terminal.days[0].state, BACKLOG_STATE_UNKNOWN);
    assert!(terminal.degraded);
    assert_eq!(terminal.oldest_pending_day, None);

    let segment = read_backlog_view(
        &FilesystemHealthLogSource::new(root),
        &FailingSegments,
        root,
        1,
        now(),
    )
    .unwrap();
    assert_eq!(
        segment.days[0].error.as_ref().unwrap().stage,
        "segment_completion"
    );
    assert_eq!(segment.errors.len(), 1);
    assert_eq!(segment.days[0].state, BACKLOG_STATE_UNKNOWN);
    assert!(segment.degraded);
    assert_eq!(segment.oldest_pending_day, None);
}

#[test]
fn malformed_lines_are_counted_for_each_successful_health_fold() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    screen_segment(root, day, "120000_60");
    health(
        root,
        day,
        &[
            "{malformed",
            r#"{"event":"sense.complete","ts":1,"mode":"segment","stream":"_default","segment":"120000_60","density":"active"}"#,
        ],
    );
    incomplete(root, day, NOW_MS);
    let result = view(root, 1);
    assert_eq!(result.malformed_line_count, 2);
}

#[test]
fn default_and_explicit_windows_are_bounded_and_echoed() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    for day in 1..=31 {
        fs::create_dir_all(root.join("chronicle").join(format!("209901{day:02}"))).unwrap();
    }
    let default = view(root, BACKLOG_DEFAULT_WINDOW);
    assert_eq!(default.window, BACKLOG_DEFAULT_WINDOW);
    assert_eq!(default.days.len(), BACKLOG_DEFAULT_WINDOW);
    let explicit = view(root, 2);
    assert_eq!(explicit.window, 2);
    assert_eq!(explicit.days.len(), 2);
}

#[test]
fn current_revision_caps_surface_alongside_repair_escalation() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    health(
        root,
        day,
        &[
            r#"{"event":"talent.fail","ts":1,"mode":"daily","name":"summary","reason_code":"provider_request_rejected"}"#,
        ],
    );
    super::configure_daily_work(root, Some("morning_briefing"));
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    let unit = coverage
        .units
        .iter()
        .find(|u| u.identity.name == "morning_briefing")
        .unwrap();
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        &unit.evidence_revision,
        &unit.contract_digest,
    );
    record.status = solstone_core_journal_io::DailyUnitStatus::Capped;
    record.reason_code = Some("provider_request_rejected".into());
    record.failure_count = 1;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version":1,"entries":{format!("{day}:segment-repair"):{
            "fingerprint":fingerprint,"attempts":1,"consecutive_non_completion":1,"entered_backoff_at":1
        }}})
        .to_string(),
    )
    .unwrap();
    let result = view(root, 1);
    let value = &result.days[0];
    assert_eq!(value.state, BACKLOG_STATE_STUCK);
    assert_eq!(value.reason.as_deref(), Some("segment_repair_stuck"));
    assert_eq!(value.capped_daily.as_ref().unwrap().count, 1);
    assert_eq!(
        value.capped_daily.as_ref().unwrap().unit.reason_code,
        "provider_request_rejected"
    );
}

#[test]
fn failed_terminal_read_is_a_local_unknown() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    fs::create_dir_all(root.join("chronicle/20990101")).unwrap();
    let result =
        read_backlog_view(&FailingHealth, &FilesystemSegmentSource, root, 1, now()).unwrap();
    assert_eq!(result.days[0].state, BACKLOG_STATE_UNKNOWN);
    assert_eq!(
        result.days[0].error.as_ref().unwrap().stage,
        "terminal_states"
    );
    assert_eq!(result.errors.len(), 1);
}

#[test]
fn backoff_keeps_an_otherwise_empty_incomplete_day_pending() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    incomplete(root, day, NOW_MS);
    owe_a_daily_output(root, day);
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version":1,"entries":{format!("{day}:daily-catchup"):{
            "entered_backoff_at":1,"attempts":3,"consecutive_non_completion":3,"last_outcome":"timeout","next_retry_at":2
        }}})
        .to_string(),
    )
    .unwrap();
    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_PENDING);
    assert_eq!(result.pending_days, 1);
    assert_eq!(result.stuck_days, 0);
    assert_eq!(result.days[0].reason.as_deref(), Some("catchup_backoff"));
    assert_eq!(
        result.days[0].reason_code.as_deref(),
        Some("catchup_backoff")
    );
    assert_eq!(
        result.days[0].backoff.as_ref().unwrap().last_outcome,
        "timeout"
    );
}

#[test]
fn a_backoff_left_from_before_the_days_outputs_were_made_is_not_stuck() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    incomplete(root, day, NOW_MS);
    owe_a_daily_output(root, day);
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version":1,"entries":{format!("{day}:daily-catchup"):{
            "entered_backoff_at":1,"attempts":9,"consecutive_non_completion":9,
            "last_outcome":"error","reason_code":"daily_catchup_failed","next_retry_at":2
        }}})
        .to_string(),
    )
    .unwrap();
    let initial = view(root, 1);
    assert_eq!(initial.days[0].state, BACKLOG_STATE_PENDING);
    assert_eq!(initial.pending_days, 1);
    assert_eq!(initial.stuck_days, 0);
    assert!(initial.days[0].backoff.is_some());
    assert_eq!(initial.days[0].reason.as_deref(), Some("catchup_backoff"));

    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    let unit = coverage
        .units
        .iter()
        .find(|u| u.identity.name == "morning_briefing")
        .unwrap();

    // Still owed, but only by a conflict whose retries are spent: the
    // automatic run leaves it to the owner, so no catch-up runs for it. (This
    // conflict kind settles without reading its attempt day, so the view's
    // fixed clock can't change the answer.)
    let mut conflict = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        &unit.evidence_revision,
        &unit.contract_digest,
    );
    conflict.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
    conflict.reason_code = Some("daily_owner_conflict".into());
    conflict.owner_conflict_kind = Some("promotion_owner_state".into());
    conflict.failure_count = 2;
    solstone_core_journal_io::save_daily_unit_record(root, &conflict).unwrap();
    let owed = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    assert!(owed.state.is_owed(), "{:?}", owed.state);
    assert!(
        !solstone_core_system::daily_coverage::automatic_run_owes(
            root,
            &owed,
            &solstone_core_system::daily_coverage::local_day(root, now()),
        )
        .unwrap()
    );
    // The day awaits the owner, and says so, not "waiting to retry".
    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
    assert!(result.days[0].backoff.is_none());
    assert_ne!(result.days[0].reason.as_deref(), Some("catchup_backoff"));
    assert_eq!(
        result.days[0].reason_code.as_deref(),
        Some("daily_owner_conflict")
    );

    // The output is then made outside a catch-up, as an owner's retry of
    // that one output does. Nothing is owed, so no catch-up runs again.
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        &unit.evidence_revision,
        &unit.contract_digest,
    );
    record.status = solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput;
    record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
        evidence_revision: unit.evidence_revision.clone(),
        contract_digest: unit.contract_digest.clone(),
        status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
        packet_digest: Some("a".repeat(64)),
        generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
        receipts: Vec::new(),
        committed_at_ms: 1,
    });
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    assert!(!coverage.state.is_owed(), "{:?}", coverage.state);

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_COMPLETE);
    assert!(result.days[0].backoff.is_none());
    assert_ne!(result.days[0].reason.as_deref(), Some("catchup_backoff"));
}

fn stuck_segment_day(root: &Path, day: &str, reason_code: Option<&str>) {
    screen_segment(root, day, "120000_60");
    let reason = reason_code
        .map(|reason_code| format!(",\"reason_code\":\"{reason_code}\""))
        .unwrap_or_default();
    health(
        root,
        day,
        &[
            r#"{"event":"sense.complete","ts":1,"mode":"segment","stream":"_default","segment":"120000_60","density":"active"}"#,
            &format!(
                r#"{{"event":"talent.fail","ts":2000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents"{reason}}}"#
            ),
            &format!(
                r#"{{"event":"talent.fail","ts":3000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents"{reason}}}"#
            ),
            &format!(
                r#"{{"event":"talent.fail","ts":4000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents"{reason}}}"#
            ),
        ],
    );
    incomplete(root, day, 4_000);
}

fn write_repair_record(root: &Path, day: &str, record: Value) {
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version": 1, "entries": {format!("{day}:segment-repair"): record}}).to_string(),
    )
    .unwrap();
}

#[test]
fn repair_escalation_never_downgrades_a_stuck_day() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    stuck_segment_day(root, day, Some("no_output"));
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
    write_repair_record(
        root,
        day,
        json!({
            "fingerprint": fingerprint, "attempts": 1,
            "consecutive_non_completion": 1
        }),
    );

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
    assert_eq!(result.days[0].reason.as_deref(), Some("failing_step"));
}

#[test]
fn repair_reason_replaces_only_an_absent_reason_code() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    stuck_segment_day(root, day, None);
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
    write_repair_record(
        root,
        day,
        json!({
            "fingerprint": fingerprint, "attempts": 1,
            "consecutive_non_completion": 1, "entered_backoff_at": 1
        }),
    );

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
    assert_eq!(
        result.days[0].reason.as_deref(),
        Some("segment_repair_stuck")
    );
    assert_eq!(
        result.days[0].reason_code.as_deref(),
        Some("segment_repair_stuck")
    );
}

#[test]
fn repair_reason_does_not_replace_catchup_backoff_reason_code() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    incomplete(root, day, NOW_MS);
    owe_a_daily_output(root, day);
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version":1,"entries":{
            format!("{day}:daily-catchup"):{"entered_backoff_at":1},
            format!("{day}:segment-repair"):{
                "fingerprint":fingerprint,"attempts":1,
                "consecutive_non_completion":1,"entered_backoff_at":1
            }
        }})
        .to_string(),
    )
    .unwrap();

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
    assert_eq!(result.days[0].reason.as_deref(), Some("catchup_backoff"));
    assert_eq!(
        result.days[0].reason_code.as_deref(),
        Some("catchup_backoff")
    );
}

#[test]
fn catchup_backoff_with_confidential_access_ended_preserves_reason_code() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    health(
        root,
        day,
        &[
            r#"{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"confidential_access_ended"}"#,
        ],
    );
    incomplete(root, day, NOW_MS);
    owe_a_daily_output(root, day);
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version":1,"entries":{format!("{day}:daily-catchup"):{
            "entered_backoff_at":1,"attempts":3,"consecutive_non_completion":3,"last_outcome":"timeout","next_retry_at":2
        }}})
        .to_string(),
    )
    .unwrap();

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
    assert_eq!(
        result.days[0].reason_code.as_deref(),
        Some("confidential_access_ended")
    );
    assert_ne!(
        result.days[0].reason_code.as_deref(),
        Some("catchup_backoff")
    );
    assert_ne!(
        result.days[0].reason_code.as_deref(),
        Some("segment_repair_stuck")
    );
    let day_value = serde_json::to_value(&result.days[0]).unwrap();
    let day_view = day_value.as_object().unwrap();
    assert_eq!(
        backlog_day_reason_copy(day_view),
        solstone_core_window_catalog::text(
            solstone_core_window_catalog::ENGLISH,
            "journal.window.system.health.backlog.day.confidential.processing.isn.t.active.for.this.journal.open.the.thinking"
        )
    );
}

fn write_daily_catchup_backoff(root: &Path, day: &str) {
    let state = root.join("health/catchup-state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(
        state,
        json!({"version": 1, "entries": {format!("{day}:daily-catchup"): {
            "entered_backoff_at": 1,
            "attempts": 3,
            "consecutive_non_completion": 3,
            "last_outcome": "error",
            "reason_code": "daily_catchup_failed",
            "next_retry_at": 2
        }}})
        .to_string(),
    )
    .unwrap();
}

fn two_daily_talent_roots(root: &Path, day: &str) -> (PathBuf, PathBuf) {
    let talent = root.join("test-talents");
    let apps = root.join("test-apps");
    fs::create_dir_all(&talent).unwrap();
    fs::create_dir_all(apps.join("entities/talent")).unwrap();
    fs::write(
        talent.join("morning_briefing.md"),
        "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":50,\"hook\":{\"pre\":\"morning_briefing\"}\n}\nBrief the morning.\n",
    )
    .unwrap();
    fs::write(
        apps.join("entities/talent/entity_suggest.md"),
        "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":57,\"multi_facet\":true,\"hook\":{\"pre\":\"entities:entity_suggest\",\"post\":\"entities:entity_suggest\"}\n}\nPropose durable facts.\n",
    )
    .unwrap();
    let work = root.join("facets/work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        serde_json::to_vec(&json!({"identity":{"timezone":"UTC"}})).unwrap(),
    )
    .unwrap();
    let talents_dir = root.join("chronicle").join(day).join("talents");
    fs::create_dir_all(&talents_dir).unwrap();
    fs::write(talents_dir.join("flow.md"), "# Flow\nMorning check-in.\n").unwrap();
    let seg_talents = root.join("chronicle").join(day).join("120000_60/talents");
    fs::create_dir_all(&seg_talents).unwrap();
    fs::write(seg_talents.join("facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage_with_roots(
        root, day, &talent, &apps,
    )
    .unwrap();
    assert_eq!(
        coverage.units.len(),
        2,
        "expected two synthetic daily units, got {}",
        coverage.units.len()
    );
    assert!(
        coverage.units.iter().all(|u| u.state.is_owed()),
        "expected both synthetic daily units to be owed: {:?}",
        coverage.units
    );
    (talent, apps)
}

fn view_with_roots(root: &Path, window: usize, talent: &Path, apps: &Path) -> BacklogView {
    solstone_core_system_health::read_backlog_view_with_roots(
        &FilesystemHealthLogSource::new(root),
        &FilesystemSegmentSource,
        root,
        window,
        now(),
        talent,
        apps,
    )
    .unwrap()
}

#[test]
fn non_actionable_backoff_reasons_stay_pending_across_loop1_and_loop2() {
    for code in [
        "provider_unavailable",
        "wall_clock_exceeded",
        "thinking_engine_not_chosen",
        "install_busy",
        "chatgpt_usage_limit",
        "provider_quota_exceeded",
    ] {
        // Loop 1: activity failure with a non-actionable reason under active backoff.
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20990101";
        health(
            root,
            day,
            &[&format!(
                r#"{{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"{code}","provider":"openai","model":"gpt-x"}}"#
            )],
        );
        incomplete(root, day, NOW_MS);
        owe_a_daily_output(root, day);
        write_daily_catchup_backoff(root, day);

        let result = view(root, 1);
        assert_eq!(result.days[0].state, BACKLOG_STATE_PENDING, "loop1 {code}");
        assert_eq!(result.pending_days, 1, "loop1 {code}");
        assert_eq!(result.stuck_days, 0, "loop1 {code}");
        assert_eq!(
            result.days[0].reason.as_deref(),
            Some("catchup_backoff"),
            "loop1 {code}"
        );
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("catchup_backoff"),
            "loop1 {code}"
        );
        assert!(result.days[0].provider.is_none(), "loop1 {code}");
        assert!(result.days[0].model.is_none(), "loop1 {code}");
        assert!(result.days[0].backoff.is_some(), "loop1 {code}");

        // Loop 2: daily-only Outstanding failure with a non-actionable reason under active backoff.
        let daily_tmp = TempDir::new().unwrap();
        let daily_root = daily_tmp.path();
        incomplete(daily_root, day, NOW_MS);
        owe_a_daily_output(daily_root, day);
        let coverage =
            solstone_core_system::daily_coverage::read_daily_coverage(daily_root, day).unwrap();
        let unit = coverage
            .units
            .iter()
            .find(|u| u.identity.name == "morning_briefing")
            .unwrap();
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Failed;
        record.reason_code = Some(code.to_owned());
        record.failure_count = 1;
        solstone_core_journal_io::save_daily_unit_record(daily_root, &record).unwrap();
        write_daily_catchup_backoff(daily_root, day);

        let daily_result = view(daily_root, 1);
        assert_eq!(
            daily_result.days[0].state, BACKLOG_STATE_PENDING,
            "loop2 {code}"
        );
        assert_eq!(daily_result.pending_days, 1, "loop2 {code}");
        assert_eq!(daily_result.stuck_days, 0, "loop2 {code}");
        assert_eq!(
            daily_result.days[0].reason.as_deref(),
            Some("catchup_backoff"),
            "loop2 {code}"
        );
        assert_eq!(
            daily_result.days[0].reason_code.as_deref(),
            Some("catchup_backoff"),
            "loop2 {code}"
        );
        assert!(daily_result.days[0].backoff.is_some(), "loop2 {code}");
    }
}

#[test]
fn owner_actionable_backoff_reasons_mark_day_stuck_in_loop1_and_loop2() {
    let backoff_copy = backlog_day_reason_copy(
        json!({"reason": "catchup_backoff", "reason_code": "catchup_backoff"})
            .as_object()
            .unwrap(),
    );

    // Loop 1: activity/flush failures carrying owner-actionable codes.
    for code in [
        "confidential_access_ended",
        "provider_key_invalid",
        "chatgpt_sign_in_required",
        "thinking_consumed_budget",
        "provider_request_rejected",
        "model_not_found",
    ] {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20990101";
        health(
            root,
            day,
            &[&format!(
                r#"{{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"{code}","provider":"openai","model":"gpt-x"}}"#
            )],
        );
        incomplete(root, day, NOW_MS);
        owe_a_daily_output(root, day);
        write_daily_catchup_backoff(root, day);

        let result = view(root, 1);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK, "loop1 {code}");
        assert_eq!(result.stuck_days, 1, "loop1 {code}");
        assert_eq!(result.pending_days, 0, "loop1 {code}");
        assert_ne!(
            result.days[0].reason.as_deref(),
            Some("catchup_backoff"),
            "loop1 {code}"
        );
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some(code),
            "loop1 {code}"
        );
        assert_eq!(result.days[0].provider.as_deref(), Some("openai"));
        assert_eq!(result.days[0].model.as_deref(), Some("gpt-x"));
        let day_value = serde_json::to_value(&result.days[0]).unwrap();
        assert_ne!(
            backlog_day_reason_copy(day_value.as_object().unwrap()),
            backoff_copy,
            "loop1 {code}"
        );
    }

    // Loop 2: daily-only Outstanding failures (non-1-capped owner-actionable codes).
    for code in [
        "confidential_access_ended",
        "provider_key_invalid",
        "chatgpt_sign_in_required",
        "thinking_consumed_budget",
    ] {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20990101";
        incomplete(root, day, NOW_MS);
        owe_a_daily_output(root, day);
        let coverage =
            solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
        let unit = coverage
            .units
            .iter()
            .find(|u| u.identity.name == "morning_briefing")
            .unwrap();
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Failed;
        record.reason_code = Some(code.to_owned());
        record.failure_count = 1;
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        write_daily_catchup_backoff(root, day);

        let result = view(root, 1);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK, "loop2 {code}");
        assert_eq!(result.stuck_days, 1, "loop2 {code}");
        assert_eq!(result.pending_days, 0, "loop2 {code}");
        assert_ne!(
            result.days[0].reason.as_deref(),
            Some("catchup_backoff"),
            "loop2 {code}"
        );
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some(code),
            "loop2 {code}"
        );
        let day_value = serde_json::to_value(&result.days[0]).unwrap();
        assert_ne!(
            backlog_day_reason_copy(day_value.as_object().unwrap()),
            backoff_copy,
            "loop2 {code}"
        );
    }
}

#[test]
fn owner_actionable_unit_beats_earlier_non_actionable_unit_and_confidential_wins() {
    // Alphabetically earlier non-actionable `activity` unit must not hide `flush/provider_key_invalid`.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20990101";
        health(
            root,
            day,
            &[
                r#"{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"provider_unavailable","provider":"local","model":"m1"}"#,
                r#"{"event":"talent.fail","ts":2100,"mode":"flush","name":"story","facet":"work","reason_code":"provider_key_invalid","provider":"openai","model":"gpt-x"}"#,
            ],
        );
        incomplete(root, day, NOW_MS);
        owe_a_daily_output(root, day);
        write_daily_catchup_backoff(root, day);

        let result = view(root, 1);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("provider_key_invalid")
        );
        assert_eq!(result.days[0].provider.as_deref(), Some("openai"));
        assert_eq!(result.days[0].model.as_deref(), Some("gpt-x"));
    }

    // Loop 1 non-actionable `activity` unit + Loop 2 daily `confidential_access_ended`.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20990101";
        health(
            root,
            day,
            &[
                r#"{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"provider_unavailable"}"#,
            ],
        );
        incomplete(root, day, NOW_MS);
        owe_a_daily_output(root, day);
        let coverage =
            solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
        let unit = coverage
            .units
            .iter()
            .find(|u| u.identity.name == "morning_briefing")
            .unwrap();
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Failed;
        record.reason_code = Some("confidential_access_ended".to_owned());
        record.failure_count = 1;
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        write_daily_catchup_backoff(root, day);

        let result = view(root, 1);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_eq!(
            result.days[0].reason.as_deref(),
            Some("confidential_access_ended")
        );
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("confidential_access_ended")
        );
    }

    // `confidential_access_ended` wins over an alphabetically earlier actionable code.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20990101";
        health(
            root,
            day,
            &[
                r#"{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"provider_key_invalid"}"#,
                r#"{"event":"talent.fail","ts":2100,"mode":"flush","name":"story","facet":"work","reason_code":"confidential_access_ended"}"#,
            ],
        );
        incomplete(root, day, NOW_MS);
        owe_a_daily_output(root, day);
        write_daily_catchup_backoff(root, day);

        let result = view(root, 1);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_eq!(
            result.days[0].reason.as_deref(),
            Some("confidential_access_ended")
        );
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("confidential_access_ended")
        );
    }

    // Cross-loop: Loop 1 `activity/provider_key_invalid` (with provider/model) yields to
    // Loop 2 `daily/confidential_access_ended`, clearing stale Loop 1 provider/model metadata.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let day = "20990101";
        health(
            root,
            day,
            &[
                r#"{"event":"talent.fail","ts":2000,"mode":"activity","name":"activity","facet":"work","activity":"a","reason_code":"provider_key_invalid","provider":"openai","model":"gpt-x"}"#,
            ],
        );
        incomplete(root, day, NOW_MS);
        owe_a_daily_output(root, day);
        let coverage =
            solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
        let unit = coverage
            .units
            .iter()
            .find(|u| u.identity.name == "morning_briefing")
            .unwrap();
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Failed;
        record.reason_code = Some("confidential_access_ended".to_owned());
        record.failure_count = 1;
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        write_daily_catchup_backoff(root, day);

        let result = view(root, 1);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_eq!(
            result.days[0].reason.as_deref(),
            Some("confidential_access_ended")
        );
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("confidential_access_ended")
        );
        assert!(result.days[0].provider.is_none());
        assert!(result.days[0].model.is_none());
    }
}

#[test]
fn loop2_conflict_and_ambiguous_started_clear_catchup_backoff_and_preserve_actionable_siblings() {
    let day = "20990101";

    // Case A: Conflicting unit alongside an owed sibling keeping live backoff.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        incomplete(root, day, NOW_MS);
        let (talent, apps) = two_daily_talent_roots(root, day);
        let coverage = solstone_core_system::daily_coverage::read_daily_coverage_with_roots(
            root, day, &talent, &apps,
        )
        .unwrap();
        let first = &coverage.units[0];
        let mut conflict = solstone_core_journal_io::DailyUnitRecord::new(
            first.identity.clone(),
            &first.evidence_revision,
            &first.contract_digest,
        );
        conflict.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
        conflict.reason_code = Some("daily_owner_conflict".into());
        conflict.owner_conflict_kind = Some("promotion_owner_state".into());
        conflict.failure_count = 2;
        solstone_core_journal_io::save_daily_unit_record(root, &conflict).unwrap();
        write_daily_catchup_backoff(root, day);

        let result = view_with_roots(root, 1, &talent, &apps);
        assert!(result.days[0].backoff.is_some());
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_ne!(result.days[0].reason.as_deref(), Some("catchup_backoff"));
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("daily_owner_conflict")
        );
    }

    // Case B: ambiguous_started with reason_code: None clears both reason and reason_code from catchup_backoff.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        incomplete(root, day, NOW_MS);
        let (talent, apps) = two_daily_talent_roots(root, day);
        let coverage = solstone_core_system::daily_coverage::read_daily_coverage_with_roots(
            root, day, &talent, &apps,
        )
        .unwrap();
        let first = &coverage.units[0];
        let mut started = solstone_core_journal_io::DailyUnitRecord::new(
            first.identity.clone(),
            &first.evidence_revision,
            &first.contract_digest,
        );
        started.receipts.push(json!({
            "kind": "owner_action",
            "action_id": "attempt-1",
            "state": "started"
        }));
        solstone_core_journal_io::save_daily_unit_record(root, &started).unwrap();
        write_daily_catchup_backoff(root, day);

        let result = view_with_roots(root, 1, &talent, &apps);
        assert!(result.days[0].backoff.is_some());
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_ne!(result.days[0].reason.as_deref(), Some("catchup_backoff"));
        assert_ne!(
            result.days[0].reason_code.as_deref(),
            Some("catchup_backoff")
        );
        assert!(result.days[0].reason_code.is_none());
    }

    // Case C: Conflicting unit + sibling confidential_access_ended keeps confidential_access_ended.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        incomplete(root, day, NOW_MS);
        let (talent, apps) = two_daily_talent_roots(root, day);
        let coverage = solstone_core_system::daily_coverage::read_daily_coverage_with_roots(
            root, day, &talent, &apps,
        )
        .unwrap();
        let first = &coverage.units[0];
        let second = &coverage.units[1];
        let mut conflict = solstone_core_journal_io::DailyUnitRecord::new(
            first.identity.clone(),
            &first.evidence_revision,
            &first.contract_digest,
        );
        conflict.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
        conflict.reason_code = Some("daily_owner_conflict".into());
        conflict.owner_conflict_kind = Some("promotion_owner_state".into());
        conflict.failure_count = 2;
        solstone_core_journal_io::save_daily_unit_record(root, &conflict).unwrap();

        let mut ended = solstone_core_journal_io::DailyUnitRecord::new(
            second.identity.clone(),
            &second.evidence_revision,
            &second.contract_digest,
        );
        ended.status = solstone_core_journal_io::DailyUnitStatus::Failed;
        ended.reason_code = Some("confidential_access_ended".into());
        ended.failure_count = 1;
        solstone_core_journal_io::save_daily_unit_record(root, &ended).unwrap();
        write_daily_catchup_backoff(root, day);

        let result = view_with_roots(root, 1, &talent, &apps);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_eq!(
            result.days[0].reason.as_deref(),
            Some("confidential_access_ended")
        );
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("confidential_access_ended")
        );
    }

    // Case D: ambiguous_started (reason_code: None) + sibling provider_key_invalid surfaces provider_key_invalid.
    {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        incomplete(root, day, NOW_MS);
        let (talent, apps) = two_daily_talent_roots(root, day);
        let coverage = solstone_core_system::daily_coverage::read_daily_coverage_with_roots(
            root, day, &talent, &apps,
        )
        .unwrap();
        let first = &coverage.units[0];
        let second = &coverage.units[1];
        let mut started = solstone_core_journal_io::DailyUnitRecord::new(
            first.identity.clone(),
            &first.evidence_revision,
            &first.contract_digest,
        );
        started.receipts.push(json!({
            "kind": "owner_action",
            "action_id": "attempt-2",
            "state": "started"
        }));
        solstone_core_journal_io::save_daily_unit_record(root, &started).unwrap();

        let mut bad_key = solstone_core_journal_io::DailyUnitRecord::new(
            second.identity.clone(),
            &second.evidence_revision,
            &second.contract_digest,
        );
        bad_key.status = solstone_core_journal_io::DailyUnitStatus::Failed;
        bad_key.reason_code = Some("provider_key_invalid".into());
        bad_key.failure_count = 1;
        solstone_core_journal_io::save_daily_unit_record(root, &bad_key).unwrap();
        write_daily_catchup_backoff(root, day);

        let result = view_with_roots(root, 1, &talent, &apps);
        assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
        assert_eq!(result.days[0].reason.as_deref(), Some("failing_step"));
        assert_eq!(
            result.days[0].reason_code.as_deref(),
            Some("provider_key_invalid")
        );
    }
}

#[test]
fn genuinely_stuck_unit_stays_stuck_even_with_transient_reason_and_backoff() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    let seg = root.join("chronicle").join(day).join("120000_60");
    fs::create_dir_all(&seg).unwrap();
    fs::write(seg.join("screen.jsonl"), "{\"timestamp\":0}\n").unwrap();
    health(
        root,
        day,
        &[
            r#"{"event":"sense.complete","ts":1,"mode":"segment","stream":"_default","segment":"120000_60","density":"active"}"#,
            r#"{"event":"talent.fail","ts":2000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents","reason_code":"provider_unavailable"}"#,
            r#"{"event":"talent.fail","ts":3000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents","reason_code":"provider_unavailable"}"#,
            r#"{"event":"talent.fail","ts":4000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents","reason_code":"provider_unavailable"}"#,
        ],
    );
    incomplete(root, day, 4_000);
    owe_a_daily_output(root, day);
    write_daily_catchup_backoff(root, day);

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
    assert_eq!(result.stuck_days, 1);
    assert_eq!(result.days[0].reason.as_deref(), Some("failing_step"));
    assert_eq!(
        result.days[0].reason_code.as_deref(),
        Some("provider_unavailable")
    );
}

#[test]
fn repair_stuck_with_confidential_access_ended_preserves_reason_code() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    stuck_segment_day(root, day, Some("confidential_access_ended"));
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();
    write_repair_record(
        root,
        day,
        json!({
            "fingerprint": fingerprint,
            "attempts": 1,
            "consecutive_non_completion": 1,
            "entered_backoff_at": 1,
        }),
    );

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
    assert_eq!(
        result.days[0].reason_code.as_deref(),
        Some("confidential_access_ended")
    );
    assert_ne!(
        result.days[0].reason_code.as_deref(),
        Some("segment_repair_stuck")
    );
    let day_value = serde_json::to_value(&result.days[0]).unwrap();
    let day_view = day_value.as_object().unwrap();
    assert_eq!(
        backlog_day_reason_copy(day_view),
        solstone_core_window_catalog::text(
            solstone_core_window_catalog::ENGLISH,
            "journal.window.system.health.backlog.day.confidential.processing.isn.t.active.for.this.journal.open.the.thinking"
        )
    );
}

#[test]
fn repair_reader_only_emits_the_validated_status_vocabulary() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    fs::create_dir_all(root.join("chronicle").join(day)).unwrap();
    let fingerprint = solstone_core_system::catchup::read_raw_input_fingerprint(root, day).unwrap();

    for (record, expected) in [
        (
            json!({"fingerprint": fingerprint, "attempts": 1, "last_outcome": "progressing"}),
            "progressing",
        ),
        (
            json!({"fingerprint": fingerprint, "attempts": 1, "consecutive_non_completion": 1}),
            "degraded",
        ),
        (
            json!({"fingerprint": fingerprint, "attempts": 1, "consecutive_non_completion": 1, "entered_backoff_at": 1}),
            "stuck",
        ),
    ] {
        write_repair_record(root, day, record);
        assert_eq!(
            read_segment_repair_summary(root, day).unwrap().status,
            expected
        );
    }
    fs::write(root.join("health/catchup-state.json"), "not json").unwrap();
    assert_eq!(
        read_segment_repair_summary(root, day).unwrap().status,
        "unknown"
    );
}

#[test]
fn two_trailing_failures_are_not_stuck() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    screen_segment(root, day, "120000_60");
    health(
        root,
        day,
        &[
            r#"{"event":"sense.complete","ts":1,"mode":"segment","stream":"_default","segment":"120000_60","density":"active"}"#,
            r#"{"event":"talent.fail","ts":2000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents"}"#,
            r#"{"event":"talent.fail","ts":3000,"mode":"segment","stream":"_default","segment":"120000_60","name":"documents"}"#,
        ],
    );
    incomplete(root, day, 3_000);

    let result = view(root, 1);
    assert_eq!(result.days[0].state, BACKLOG_STATE_PENDING);
    assert!(!result.days[0].why[0].stuck);
}

#[test]
fn stream_marker_mtime_is_truncated_to_whole_milliseconds() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    stuck_segment_day(root, day, None);
    incomplete_at(
        root,
        day,
        SystemTime::UNIX_EPOCH + Duration::from_nanos(4_000_999_999),
    );

    let result = view(root, 1);
    assert!(result.days[0].why[0].stuck);
    assert_eq!(result.days[0].state, BACKLOG_STATE_STUCK);
}

#[test]
fn corrupt_raw_unit_sets_the_day_reason() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    let segment = root.join("chronicle").join(day).join("120000_60");
    fs::create_dir_all(&segment).unwrap();
    fs::write(segment.join("screen.jsonl"), "{}\n").unwrap();
    fs::write(
        segment.join(".analyze_failed_screen"),
        r#"{"reason":"marker_corrupt","failed_at":"2026-01-01T00:00:00Z"}"#,
    )
    .unwrap();
    incomplete(root, day, 0);

    let result = view(root, 1);
    assert!(
        result.days[0]
            .why
            .iter()
            .any(|unit| unit.why == "corrupt_raw" && unit.stuck)
    );
    assert_eq!(result.days[0].reason.as_deref(), Some("corrupt_raw"));
}

#[test]
fn non_segment_order_uses_activity_before_stream() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    health(
        root,
        day,
        &[
            r#"{"event":"talent.fail","ts":1,"mode":"activity","name":"summary","facet":"work","stream":"a","activity":"z"}"#,
            r#"{"event":"talent.fail","ts":2,"mode":"activity","name":"summary","facet":"work","stream":"z","activity":"a"}"#,
        ],
    );
    incomplete(root, day, NOW_MS);
    let result = view(root, 1);
    assert_eq!(result.days[0].why[0].stream.as_deref(), Some("z"));
    assert_eq!(result.days[0].why[1].stream.as_deref(), Some("a"));
}

#[test]
fn custom_serialization_matches_maximal_and_minimal_documents() {
    let unit = BacklogUnit {
        mode: "daily".to_owned(),
        name: "summary".to_owned(),
        facet: None,
        stream: None,
        segment: None,
        activity: None,
        why: "failed".to_owned(),
        reason_code: Some("no_output".to_owned()),
        provider: Some("provider".to_owned()),
        model: Some("model".to_owned()),
        trailing_fail_count: 3,
        last_fail_ts: None,
        stuck: true,
        owner_conflict_kind: None,
        lifecycle_state: None,
    };
    let day = BacklogDay {
        daily_coverage: None,
        day: "20990101".to_owned(),
        state: "stuck".to_owned(),
        segments: 0,
        units: 1,
        not_sensed: 0,
        why: vec![unit],
        reason: Some("failing_step".to_owned()),
        reason_code: Some("no_output".to_owned()),
        provider: Some("provider".to_owned()),
        model: Some("model".to_owned()),
        error: Some(BacklogError {
            day: "20990101".to_owned(),
            stage: "terminal_states".to_owned(),
            message: "failed".to_owned(),
        }),
        backoff: Some(BackoffSummary {
            backoff_stuck: true,
            attempts: 1,
            consecutive_non_completion: 1,
            last_outcome: String::new(),
            next_retry_at: 0.0,
        }),
        segment_repair: Some(SegmentRepairSummary {
            status: "progressing".to_owned(),
            attempts: 1,
            consecutive_non_completion: 0,
            last_outcome: Some(String::new()),
            next_retry_at: Some(0.0),
            repair_reason_code: Some("wall_clock_exceeded".to_owned()),
            timeout_seconds: Some(60),
            bounded: Some(false),
            cleared: Some(Value::Bool(false)),
            remaining: Some(json!(0)),
        }),
        capped_daily: Some(CappedDailySummary {
            count: 2,
            unit: CappedDailyUnit {
                name: "summary".to_owned(),
                facet: Some("work".to_owned()),
                reason_code: "no_output".to_owned(),
                count: 2,
            },
        }),
        unfinished_activities: None,
    };
    let maximal = serde_json::to_value(BacklogView {
        window: 1,
        days: vec![day],
        pending_days: 0,
        stuck_days: 1,
        oldest_pending_day: Some("20990101".to_owned()),
        errors: vec![BacklogError {
            day: "20990101".to_owned(),
            stage: "terminal_states".to_owned(),
            message: "failed".to_owned(),
        }],
        degraded: true,
        malformed_line_count: 7,
        indexer_phase: None,
    })
    .unwrap();
    assert_eq!(
        maximal,
        json!({
            "window": 1,
            "days": [{
                "day": "20990101", "state": "stuck", "segments": 0, "units": 1,
                "not_sensed": 0, "reason": "failing_step",
                "why": [{
                    "mode": "daily", "name": "summary", "facet": null, "stream": null,
                    "segment": null, "why": "failed", "reason_code": "no_output",
                    "provider": "provider", "model": "model", "trailing_fail_count": 3,
                    "last_fail_ts": null, "stuck": true
                }],
                "error": {"day": "20990101", "stage": "terminal_states", "message": "failed"},
                "reason_code": "no_output", "provider": "provider", "model": "model",
                "backoff_stuck": true, "backoff_attempts": 1,
                "backoff_consecutive_non_completion": 1, "backoff_last_outcome": "",
                "backoff_next_retry_at": 0.0,
                "segment_repair_status": "progressing", "segment_repair_attempts": 1,
                "segment_repair_consecutive_non_completion": 0,
                "segment_repair_last_outcome": null, "segment_repair_next_retry_at": 0.0,
                "segment_repair_reason_code": "wall_clock_exceeded",
                "segment_repair_timeout_seconds": 60, "segment_repair_bounded": false,
                "segment_repair_cleared": false, "segment_repair_remaining": 0,
                "capped_daily_unit_count": 2,
                "capped_daily_unit": {
                    "name": "summary", "facet": "work", "reason_code": "no_output", "count": 2
                }
            }],
            "pending_days": 0, "stuck_days": 1, "oldest_pending_day": "20990101",
            "errors": [{"day": "20990101", "stage": "terminal_states", "message": "failed"}],
            "degraded": true, "malformed_line_count": 7
        })
    );

    let minimal = serde_json::to_value(BacklogView {
        window: 1,
        days: vec![BacklogDay {
            daily_coverage: None,
            day: "20990102".to_owned(),
            state: BACKLOG_STATE_COMPLETE.to_owned(),
            segments: 0,
            units: 0,
            not_sensed: 0,
            why: vec![],
            reason: None,
            reason_code: None,
            provider: None,
            model: None,
            error: None,
            backoff: None,
            segment_repair: None,
            capped_daily: None,
            unfinished_activities: None,
        }],
        pending_days: 0,
        stuck_days: 0,
        oldest_pending_day: None,
        errors: vec![],
        degraded: false,
        malformed_line_count: 0,
        indexer_phase: None,
    })
    .unwrap();
    assert_eq!(
        minimal,
        json!({
            "window": 1,
            "days": [{
                "day": "20990102", "state": "complete", "segments": 0, "units": 0,
                "not_sensed": 0, "reason": null, "why": [], "error": null
            }],
            "pending_days": 0, "stuck_days": 0, "oldest_pending_day": null,
            "errors": [], "degraded": false, "malformed_line_count": 0
        })
    );
}

#[test]
fn empty_strings_are_omitted_at_day_and_unit_levels() {
    let value = serde_json::to_value(BacklogDay {
        daily_coverage: None,
        day: "20990101".to_owned(),
        state: BACKLOG_STATE_PENDING.to_owned(),
        segments: 0,
        units: 1,
        not_sensed: 0,
        why: vec![BacklogUnit {
            mode: "daily".to_owned(),
            name: "summary".to_owned(),
            facet: None,
            stream: None,
            segment: None,
            activity: None,
            why: "failed".to_owned(),
            reason_code: Some(String::new()),
            provider: Some(String::new()),
            model: Some(String::new()),
            trailing_fail_count: 0,
            last_fail_ts: None,
            stuck: false,
            owner_conflict_kind: None,
            lifecycle_state: None,
        }],
        reason: None,
        reason_code: Some(String::new()),
        provider: Some(String::new()),
        model: Some(String::new()),
        error: None,
        backoff: None,
        segment_repair: None,
        capped_daily: None,
        unfinished_activities: None,
    })
    .unwrap();
    let day = value.as_object().unwrap();
    let unit = value["why"][0].as_object().unwrap();
    for key in ["reason_code", "provider", "model"] {
        assert!(!day.contains_key(key), "day unexpectedly contains {key}");
        assert!(!unit.contains_key(key), "unit unexpectedly contains {key}");
    }
}

#[test]
fn in_window_raw_audio_is_not_backlog() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    raw_audio_segment(root, day, "120000_60", ms_ago(1_000));
    incomplete(root, day, NOW_MS - 1_000);
    let result = view(root, 30);
    assert_eq!(result.days[0].state, BACKLOG_STATE_COMPLETE);
    assert_eq!(result.days[0].not_sensed, 0);
    assert_eq!(result.days[0].segments, 0);
    assert_eq!(result.pending_days, 0);
}

#[test]
fn aged_raw_audio_is_pending() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    raw_audio_segment(root, day, "120000_60", ms_ago(MODALITY_INPUT_AGED_MS));
    incomplete(root, day, NOW_MS - MODALITY_INPUT_AGED_MS);
    let result = view(root, 30);
    assert_eq!(result.days[0].state, BACKLOG_STATE_PENDING);
    assert_eq!(result.days[0].not_sensed, 1);
    assert_eq!(result.days[0].segments, 1);
    assert_eq!(result.pending_days, 1);
    assert_eq!(result.oldest_pending_day.as_deref(), Some(day));
}

#[test]
fn jsonl_only_pending_uses_file_mtime_not_directory() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let fresh_day = "20990102";
    pending_audio_jsonl_segment(root, fresh_day, "120000_60", ms_ago(1_000));
    incomplete(root, fresh_day, NOW_MS - 1_000);
    let aged_day = "20990101";
    pending_audio_jsonl_segment(root, aged_day, "120000_60", ms_ago(MODALITY_INPUT_AGED_MS));
    incomplete(root, aged_day, NOW_MS - MODALITY_INPUT_AGED_MS);
    let result = view(root, 30);
    let fresh = result
        .days
        .iter()
        .find(|day| day.day == fresh_day)
        .expect("fresh jsonl day");
    let aged = result
        .days
        .iter()
        .find(|day| day.day == aged_day)
        .expect("aged jsonl day");
    assert_eq!(fresh.state, BACKLOG_STATE_COMPLETE);
    assert_eq!(fresh.not_sensed, 0);
    assert_eq!(aged.state, BACKLOG_STATE_PENDING);
    assert_eq!(aged.not_sensed, 1);
}

#[test]
fn multi_modality_not_sensed_counts_once() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    let path = raw_audio_segment(root, day, "120000_60", ms_ago(MODALITY_INPUT_AGED_MS));
    let screen = path.join("screen.webm");
    fs::write(&screen, b"fixture").unwrap();
    fs::File::open(&screen)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(ms_ago(MODALITY_INPUT_AGED_MS)))
        .unwrap();
    incomplete(root, day, NOW_MS - MODALITY_INPUT_AGED_MS);
    let result = view(root, 30);
    assert_eq!(result.days[0].state, BACKLOG_STATE_PENDING);
    assert_eq!(result.days[0].not_sensed, 1);
}

#[test]
fn screen_marker_touch_does_not_mask_aged_audio() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20990101";
    let path = raw_audio_segment(root, day, "120000_60", ms_ago(MODALITY_INPUT_AGED_MS));
    screen_segment(root, day, "120000_60");
    // Directory mtime is not the age source; this pins that a recent
    // directory touch from screen processing cannot hide aged audio.
    fs::File::open(&path)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(ms_ago(1_000)))
        .unwrap();
    incomplete(root, day, NOW_MS - 1_000);
    let result = view(root, 30);
    assert_eq!(result.days[0].state, BACKLOG_STATE_PENDING);
    assert_eq!(result.days[0].not_sensed, 1);
}

// Unreadable-mtime integration coverage is omitted: making metadata
// Unreadable-mtime integration coverage is omitted: making metadata
// unreadable is not portable. `missing_input_mtime_counts_as_backlog`
// in backlog.rs proves the None → counts-as-backlog rule at
// `aged_not_sensed_count`, which is the layer that implements it.

#[test]
fn backlog_view_review_unit_lifecycle_states() {
    let temporary = TempDir::new().unwrap();
    let root = temporary.path();
    let day = "20260910";
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(
        root.join("facets/work/facet.json"),
        r#"{"id":"0191ebc2-0000-7000-8000-000000000001","name":"work"}"#,
    )
    .unwrap();
    super::configure_daily_work(root, Some("entities:entities_review"));
    incomplete(root, day, NOW_MS - MODALITY_INPUT_AGED_MS);
    let seg = root.join("chronicle/20260910/segments/090000_60");
    fs::create_dir_all(seg.join("talents")).unwrap();
    fs::write(seg.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();

    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    let unit = coverage
        .units
        .iter()
        .find(|u| u.identity.name == "entities:entities_review")
        .unwrap();

    // 1. Retrying review unit (failure_count == 1)
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        &unit.evidence_revision,
        &unit.contract_digest,
    );
    record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
    record.reason_code = Some("daily_owner_conflict".into());
    record.owner_conflict_kind = Some("alias_claimed".into());
    record.failure_count = 1;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();

    let result = view(root, 30);
    let day_entry = result.days.iter().find(|d| d.day == day).unwrap();
    let review_unit = day_entry
        .why
        .iter()
        .find(|u| u.name == "entities:entities_review")
        .unwrap();
    assert_eq!(review_unit.lifecycle_state.as_deref(), Some("retrying"));
    assert_eq!(
        review_unit.owner_conflict_kind.as_deref(),
        Some("alias_claimed")
    );

    // 2. Exhausted review unit (failure_count == 2)
    record.failure_count = 2;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();

    let result2 = view(root, 30);
    let day_entry2 = result2.days.iter().find(|d| d.day == day).unwrap();
    let review_unit2 = day_entry2
        .why
        .iter()
        .find(|u| u.name == "entities:entities_review")
        .unwrap();
    assert_eq!(review_unit2.lifecycle_state.as_deref(), Some("exhausted"));
    assert_eq!(
        review_unit2.owner_conflict_kind.as_deref(),
        Some("alias_claimed")
    );

    // 3. Authentic crash: Unfinished, no reason_code, uncommitted started receipt
    record.status = solstone_core_journal_io::DailyUnitStatus::Unfinished;
    record.reason_code = None;
    record.owner_conflict_kind = None;
    record.receipts.push(json!({
        "kind": "owner_action",
        "action_id": "0:test",
        "token": "tok",
        "state": "started"
    }));
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();

    let result3 = view(root, 30);
    let day_entry3 = result3.days.iter().find(|d| d.day == day).unwrap();
    let review_unit3 = day_entry3
        .why
        .iter()
        .find(|u| u.name == "entities:entities_review")
        .unwrap();
    assert_eq!(
        review_unit3.lifecycle_state.as_deref(),
        Some("ambiguous_started")
    );

    // 4. Failed + talent_stage_failed + uncommitted started is still ambiguous.
    record.status = solstone_core_journal_io::DailyUnitStatus::Failed;
    record.reason_code = Some("talent_stage_failed".into());
    record.owner_conflict_kind = None;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let result4 = view(root, 30);
    let day_entry4 = result4.days.iter().find(|d| d.day == day).unwrap();
    let review_unit4 = day_entry4
        .why
        .iter()
        .find(|u| u.name == "entities:entities_review")
        .unwrap();
    assert_eq!(
        review_unit4.lifecycle_state.as_deref(),
        Some("ambiguous_started")
    );
    assert_eq!(
        review_unit4.reason_code.as_deref(),
        Some("talent_stage_failed")
    );

    for (status, reason, count) in [
        (
            solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
            None,
            0u32,
        ),
        (
            solstone_core_journal_io::DailyUnitStatus::Capped,
            Some("schema_invalid"),
            3u32,
        ),
    ] {
        record.status = status;
        record.reason_code = reason.map(str::to_owned);
        record.failure_count = count;
        record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
            evidence_revision: unit.evidence_revision.clone(),
            contract_digest: unit.contract_digest.clone(),
            status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
            receipts: Vec::new(),
            committed_at_ms: 1,
        });
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        let result = view(root, 30);
        let day_entry = result.days.iter().find(|d| d.day == day).unwrap();
        let review_unit = day_entry
            .why
            .iter()
            .find(|u| u.name == "entities:entities_review")
            .unwrap();
        assert_eq!(
            review_unit.lifecycle_state.as_deref(),
            Some("ambiguous_started"),
            "{status:?}"
        );
        assert_eq!(day_entry.state, BACKLOG_STATE_STUCK, "{status:?}");
    }

    // A confirmed prefix cannot resume on different inputs. It needs
    // attention even though there is no uncertain write or current failure.
    super::configure_daily_work(root, Some("entities:entity_observer"));
    let mut observer = record;
    observer.status = solstone_core_journal_io::DailyUnitStatus::Failed;
    observer.accepted = None;
    observer.identity.name = "entities:entity_observer".into();
    observer.evidence_revision = "earlier".into();
    observer.receipts[0]["state"] = json!("committed");
    solstone_core_journal_io::save_daily_unit_record(root, &observer).unwrap();
    let blocked = view(root, 30);
    let partial = blocked
        .days
        .iter()
        .find(|d| d.day == day)
        .unwrap()
        .why
        .iter()
        .find(|u| u.name == "entities:entity_observer")
        .unwrap();
    assert!(partial.stuck);
    assert_eq!(partial.lifecycle_state.as_deref(), Some("exhausted"));
    observer.status = solstone_core_journal_io::DailyUnitStatus::Unfinished;
    observer.reason_code = Some("daily_publication_recovery".into());
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    observer.evidence_revision = coverage
        .units
        .iter()
        .find(|u| u.identity == observer.identity)
        .unwrap()
        .evidence_revision
        .clone();
    solstone_core_journal_io::save_daily_unit_record(root, &observer).unwrap();
    let between = view(root, 30);
    assert!(
        between
            .days
            .iter()
            .find(|d| d.day == day)
            .unwrap()
            .why
            .iter()
            .any(|u| u.name == "entities:entity_observer"
                && u.stuck
                && u.lifecycle_state.as_deref() == Some("exhausted"))
    );
}

const REVIEWED_DAY: &str = "20260910";

/// The entity review a day still owes, and nothing else.
fn owed_review(root: &Path) -> solstone_core_system::daily_coverage::UnitCoverage {
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(root.join("facets/work/facet.json"), r#"{"title":"Work"}"#).unwrap();
    super::configure_daily_work(root, Some("entities:entities_review"));
    incomplete(root, REVIEWED_DAY, NOW_MS - MODALITY_INPUT_AGED_MS);
    let talents = root.join(format!("chronicle/{REVIEWED_DAY}/090000_60/talents"));
    fs::create_dir_all(&talents).unwrap();
    fs::write(talents.join("facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    solstone_core_system::daily_coverage::read_daily_coverage(root, REVIEWED_DAY)
        .unwrap()
        .units
        .into_iter()
        .find(|unit| unit.identity.name == "entities:entities_review")
        .unwrap()
}

/// Hold the review until its own retry.
fn hold_review(root: &Path, review: &solstone_core_system::daily_coverage::UnitCoverage) {
    let unit = solstone_core_system::work_retry::Unit::Daily {
        day: REVIEWED_DAY.into(),
        talent: review.identity.name.clone(),
        facet: review.identity.facet.clone(),
    };
    solstone_core_system::work_retry::observe_held(root, &unit, "schema_invalid", "input").unwrap();
}

/// The day's own run leaves a step that waits for its own retry, so the day isn't
/// catching up. It needs a hand, and says with which step and why.
#[test]
fn a_step_that_waits_for_its_own_retry_needs_a_hand() {
    use solstone_core_journal_io::DailyUnitStatus;
    for status in [DailyUnitStatus::Capped, DailyUnitStatus::Failed] {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let review = owed_review(root);
        // Its retries were spent before an update changed how it is made.
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            review.identity.clone(),
            &review.evidence_revision,
            "earlier",
        );
        record.status = status;
        record.reason_code = Some("schema_invalid".into());
        record.failure_count = 3;
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        if status == DailyUnitStatus::Failed {
            hold_review(root, &review);
        }

        let result = view(root, 30);
        let day = result.days.iter().find(|d| d.day == REVIEWED_DAY).unwrap();
        assert_eq!(day.state, BACKLOG_STATE_STUCK, "{status:?}: {day:?}");
        assert_eq!((result.pending_days, result.stuck_days), (0, 1));
        assert_eq!(day.reason_code.as_deref(), Some("schema_invalid"));
        let shown = serde_json::to_value(day).unwrap();
        assert_eq!(
            solstone_core_system_health::backlog_day_reason_talent(shown.as_object().unwrap())
                .as_deref(),
            Some("entities:entities_review"),
            "{status:?}: {shown}"
        );
    }
}

/// A review the day's run takes up again by itself is still catching up. One put off
/// until tomorrow isn't.
#[test]
fn a_review_the_days_run_will_take_is_catching_up() {
    let today = |root: &Path| solstone_core_system::daily_coverage::local_day(root, now());
    let mut states = Vec::new();
    for (conflict, failures, put_off_today, held) in [
        ("alias_claimed", 1, true, false),
        ("merge_proposals_changed", 2, false, true),
        ("merge_proposals_changed", 2, true, true),
    ] {
        let temporary = TempDir::new().unwrap();
        let root = temporary.path();
        let review = owed_review(root);
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            review.identity.clone(),
            &review.evidence_revision,
            &review.contract_digest,
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
        record.reason_code = Some("daily_owner_conflict".into());
        record.owner_conflict_kind = Some(conflict.into());
        record.failure_count = failures;
        record.attempt_day = Some(if put_off_today {
            today(root)
        } else {
            REVIEWED_DAY.into()
        });
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        if held {
            hold_review(root, &review);
        }

        let result = view(root, 30);
        let day = result.days.iter().find(|d| d.day == REVIEWED_DAY).unwrap();
        // Either way the page says what became of it.
        let step = day.why.iter().find(|u| u.name == review.identity.name);
        assert_eq!(
            step.and_then(|step| step.reason_code.as_deref()),
            Some("daily_owner_conflict")
        );
        states.push(day.state.clone());
    }
    assert_eq!(
        states,
        [
            BACKLOG_STATE_PENDING,
            BACKLOG_STATE_PENDING,
            BACKLOG_STATE_STUCK
        ]
    );
}

#[test]
fn backlog_window_skips_ineligible_recent_days_and_keeps_empty_and_active_days() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();

    // Bind a calendar stream so calendar-only segments classify as ineligible.
    std::fs::create_dir_all(root.join("streams")).unwrap();
    std::fs::write(
        root.join("streams/phone_calendar.json"),
        serde_json::json!({
            "name": "phone_calendar",
            "kind": "observer",
            "host": null,
            "platform": null,
            "created_at": 0,
            "last_day": null,
            "last_segment": null,
            "seq": 1,
            "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "source": "calendar",
        })
        .to_string(),
    )
    .unwrap();

    // Plant more than BACKLOG_DEFAULT_WINDOW (30) days with recent ineligible days
    // (body-only, calendar-only, transactions-only), an empty recent day directory
    // (which remains eligible because it has no segments to mark ineligible), and
    // active capture days reaching past the 30th raw chronicle directory.
    // Filtering before truncating keeps 30 eligible days; truncating before
    // filtering would yield fewer than 30.
    let start = jiff::civil::Date::new(2026, 7, 1).unwrap();
    let mut expected_eligible = Vec::new();
    for offset in 0..40i64 {
        let day =
            solstone_core_time::day_key(start.checked_add(jiff::Span::new().days(offset)).unwrap());
        match offset {
            // Newest days include all three ineligible kinds plus an empty day dir.
            39 | 36 | 33 | 10 => {
                let seg = root
                    .join("chronicle")
                    .join(&day)
                    .join("import.apple_health/064000_300");
                std::fs::create_dir_all(&seg).unwrap();
                std::fs::write(seg.join("body.jsonl"), "{}\n").unwrap();
            }
            38 | 34 => {
                let seg = root
                    .join("chronicle")
                    .join(&day)
                    .join("phone_calendar/080000_300");
                std::fs::create_dir_all(&seg).unwrap();
                std::fs::write(seg.join("events.jsonl"), "{}\n").unwrap();
            }
            37 | 31 => {
                let seg = root
                    .join("chronicle")
                    .join(&day)
                    .join("import.transactions/090000_300");
                std::fs::create_dir_all(&seg).unwrap();
                std::fs::write(seg.join("transaction_transcript.md"), "coffee\n").unwrap();
            }
            35 => {
                // Empty day dir (no segments): day_holds_nothing_the_owner_did is false.
                std::fs::create_dir_all(root.join("chronicle").join(&day)).unwrap();
                expected_eligible.push(day);
            }
            _ => {
                let seg = root
                    .join("chronicle")
                    .join(&day)
                    .join("phone.audio/090000_60");
                std::fs::create_dir_all(&seg).unwrap();
                std::fs::write(seg.join("audio_transcript.md"), "hello\n").unwrap();
                expected_eligible.push(day);
            }
        }
    }
    expected_eligible.sort_by(|left, right| right.cmp(left));
    expected_eligible.truncate(BACKLOG_DEFAULT_WINDOW);

    let result = view(root, BACKLOG_DEFAULT_WINDOW);
    let days: Vec<String> = result.days.into_iter().map(|d| d.day).collect();
    assert_eq!(days.len(), BACKLOG_DEFAULT_WINDOW);
    assert_eq!(days, expected_eligible);
}
