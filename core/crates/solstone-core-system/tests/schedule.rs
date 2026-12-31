// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::tz::TimeZone;
use serde_json::{Value, json};
use solstone_core_system::cap::{CapResolver, DefaultCapResolver};
use solstone_core_system::partition::partition_for;
use solstone_core_system::request::{
    BusTaskRequest, ExecutionRequest, ScheduledArgv, ScheduledRequest, WireTaskRequest,
};
use solstone_core_system::schedule::{
    ScheduleConfig, ScheduleEngine, ScheduleEntry, ScheduleMutation, ScheduleNow,
    ScheduleSubmissionSink, add_missing_schedule_entries, baseline_cap_contributions, daily_mark,
    hour_mark, initialize_schedule_config, is_due, mutate_schedule_entries, remove_schedule_entry,
    weekly_mark,
};

struct Bed {
    root: PathBuf,
}

impl Bed {
    fn new(name: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("solstone-schedule-{name}-{stamp}"));
        fs::create_dir_all(root.join("config")).expect("config");
        fs::create_dir_all(root.join("health")).expect("health");
        Self { root }
    }

    fn config(&self) -> PathBuf {
        self.root.join("config/schedules.json")
    }

    fn state(&self) -> PathBuf {
        self.root.join("health/scheduler.json")
    }

    fn write_config(&self, value: Value) {
        fs::write(self.config(), serde_json::to_vec(&value).expect("json")).expect("config");
    }
}

impl Drop for Bed {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[derive(Default)]
struct Sink {
    requests: Mutex<Vec<ScheduledRequest>>,
    accepted: bool,
}

impl Sink {
    fn names(&self) -> Vec<String> {
        self.requests
            .lock()
            .expect("sink")
            .iter()
            .map(|request| request.scheduler_name.clone().expect("clock schedule name"))
            .collect()
    }
}

impl ScheduleSubmissionSink for Sink {
    fn submit(&self, request: ScheduledRequest) -> bool {
        self.requests.lock().expect("sink").push(request);
        self.accepted
    }
}

/// Every schedule fixture reads its wall times in one fixed zone.
fn zone() -> TimeZone {
    solstone_core_time::zone("America/Denver").expect("fixture zone")
}

fn now(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> ScheduleNow {
    let local = jiff::civil::date(year, month, day).at(hour, minute, 0, 0);
    let zone = zone();
    let unix_millis = solstone_core_time::from_local(&zone, local)
        .earliest()
        .expect("representable local time")
        .timestamp()
        .as_millisecond();
    ScheduleNow {
        local,
        unix_millis,
        zone,
    }
}

fn state(last_run: f64) -> Value {
    json!({"last_run": last_run})
}

fn local_epoch(value: &ScheduleNow) -> f64 {
    value.unix_millis as f64 / 1_000.0
}

fn entry(every: &str) -> ScheduleEntry {
    ScheduleEntry {
        registered_at_ms: None,
        cmd: vec!["journal".to_owned(), "heartbeat".to_owned()],
        every: every.to_owned(),
        max_runtime: None,
    }
}

#[test]
fn schedule_entry_mutations_are_idempotent_and_preserve_raw_values() {
    let bed = Bed::new("entry-mutations");
    bed.write_config(json!({
        "maintenance_time": "04:00",
        "unrelated": {"cmd": ["journal", "other"], "every": "daily", "custom": [1, 2]},
        "retired": {"cmd": ["journal", "old"], "every": "weekly"}
    }));
    let additions = std::collections::BTreeMap::from([(
        "maintenance:backup:run".to_owned(),
        json!({"cmd": ["journal", "maintenance", "run", "backup:run"], "every": "hourly"}),
    )]);

    assert_eq!(
        add_missing_schedule_entries(&bed.config(), &additions).expect("add"),
        vec!["maintenance:backup:run"]
    );
    let after_add = fs::read(bed.config()).expect("after add");
    assert!(
        add_missing_schedule_entries(&bed.config(), &additions)
            .expect("idempotent add")
            .is_empty()
    );
    assert_eq!(fs::read(bed.config()).expect("no rewrite"), after_add);

    assert!(remove_schedule_entry(&bed.config(), "retired").expect("remove"));
    let after_remove = fs::read(bed.config()).expect("after remove");
    assert!(!remove_schedule_entry(&bed.config(), "retired").expect("idempotent remove"));
    assert_eq!(fs::read(bed.config()).expect("no rewrite"), after_remove);

    let raw: Value = serde_json::from_slice(&after_remove).expect("raw json");
    assert_eq!(raw["maintenance_time"], "04:00");
    assert_eq!(raw["unrelated"]["custom"], json!([1, 2]));
    assert!(raw.get("maintenance:backup:run").is_some());
}

#[test]
fn arbitrary_schedule_mutation_is_locked_and_skips_noop_rewrites() {
    let bed = Bed::new("arbitrary-mutation");
    bed.write_config(json!({
        "maintenance_time":"04:00",
        "legacy":{"cmd":["sol","dream","daily"],"every":"daily"},
        "unrelated":{"keep":true}
    }));
    let rewritten = mutate_schedule_entries(&bed.config(), |raw| {
        raw["legacy"]["cmd"][0] = json!("journal");
        raw["legacy"]["cmd"][1] = json!("think");
        ScheduleMutation {
            changed: true,
            value: "legacy",
        }
    })
    .unwrap();
    assert_eq!(rewritten, "legacy");
    let before = fs::read(bed.config()).unwrap();
    let changed = mutate_schedule_entries(&bed.config(), |_raw| ScheduleMutation {
        changed: false,
        value: false,
    })
    .unwrap();
    assert!(!changed);
    assert_eq!(fs::read(bed.config()).unwrap(), before);
    let raw: Value = serde_json::from_slice(&before).unwrap();
    assert_eq!(raw["legacy"]["cmd"], json!(["journal", "think", "daily"]));
    assert_eq!(raw["unrelated"], json!({"keep":true}));
}

#[test]
fn schedule_entry_mutations_reject_malformed_json_with_path() {
    let bed = Bed::new("entry-mutations-malformed");
    fs::write(bed.config(), b"{").expect("malformed");
    let additions = std::collections::BTreeMap::new();

    let error = add_missing_schedule_entries(&bed.config(), &additions).expect_err("malformed");
    assert!(
        error
            .to_string()
            .contains(&bed.config().display().to_string())
    );
    assert!(error.to_string().contains("malformed"));
}

#[test]
fn schedule_entry_mutations_wait_for_the_existing_schedule_lock() {
    let bed = Bed::new("entry-mutations-contention");
    let lock =
        solstone_core_journal_io::hold_lock(bed.config(), Default::default()).expect("hold lock");
    let path = bed.config();
    let entries = std::collections::BTreeMap::from([(
        "maintenance:backup:run".to_owned(),
        json!({"cmd": ["journal", "maintenance", "run", "backup:run"], "every": "hourly"}),
    )]);
    let (sent, received) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        sent.send(add_missing_schedule_entries(&path, &entries))
            .expect("send result");
    });

    assert!(received.recv_timeout(Duration::from_millis(100)).is_err());
    drop(lock);
    let added = received
        .recv_timeout(Duration::from_secs(1))
        .expect("released")
        .expect("add after lock release");
    assert_eq!(added, vec!["maintenance:backup:run"]);
    worker.join().expect("worker");
}

#[test]
fn ac1_ac6_schedule_submission_is_explicitly_separate_from_bus_decode() {
    let bus = BusTaskRequest::decode(
        WireTaskRequest {
            cmd: Some(vec![
                "solstone".to_owned(),
                "call".to_owned(),
                "x".to_owned(),
            ]),
            ..WireTaskRequest::default()
        },
        "bus-ref",
    )
    .expect("bus decode");
    let _: BusTaskRequest = bus;
    let scheduled = ScheduledRequest::new(
        ScheduledArgv::from_wire(vec![
            "solstone".to_owned(),
            "call".to_owned(),
            "x".to_owned(),
        ])
        .expect("scheduled argv"),
        "sched:x:1",
        "x",
    );
    assert!(matches!(
        ExecutionRequest::Scheduled(scheduled),
        ExecutionRequest::Scheduled(_)
    ));
}

#[test]
fn ac7_ac10_mark_intervals_are_strict_and_minute_interval_is_inclusive() {
    let current = now(2026, 3, 22, 10, 0);
    let config = ScheduleConfig {
        daily_time: Some("03:00".to_owned()),
        weekly_day: Some("sunday".to_owned()),
        weekly_time: Some("03:00".to_owned()),
        ..ScheduleConfig::default()
    };
    assert!(is_due(
        &entry("hourly"),
        Some(&state(local_epoch(&now(2026, 3, 22, 9, 59)))),
        &config,
        &current
    ));
    assert!(!is_due(
        &entry("hourly"),
        Some(&state(local_epoch(&now(2026, 3, 22, 10, 0)))),
        &config,
        &current
    ));
    assert!(is_due(
        &entry("daily"),
        Some(&state(local_epoch(&now(2026, 3, 21, 2, 59)))),
        &config,
        &current
    ));
    assert!(!is_due(
        &entry("daily"),
        Some(&state(local_epoch(&now(2026, 3, 22, 3, 0)))),
        &config,
        &current
    ));
    assert!(is_due(
        &entry("weekly"),
        Some(&state(local_epoch(&now(2026, 3, 15, 2, 59)))),
        &config,
        &current
    ));
    assert!(!is_due(
        &entry("weekly"),
        Some(&state(local_epoch(&now(2026, 3, 22, 3, 0)))),
        &config,
        &current
    ));
    assert!(is_due(
        &entry("5m"),
        Some(&state(local_epoch(&now(2026, 3, 22, 9, 55)))),
        &config,
        &current
    ));
    assert!(!is_due(
        &entry("5m"),
        Some(&state(local_epoch(&now(2026, 3, 22, 9, 56)))),
        &config,
        &current
    ));
}

#[test]
fn ac11_ac12_missing_and_corrupt_last_run_follow_python_due_fallback() {
    let current = now(2026, 3, 22, 10, 0);
    let config = ScheduleConfig::default();
    // Python `_is_due` makes an absent last_run immediately due.
    assert!(is_due(&entry("hourly"), None, &config, &current));
    // Python's OSError/ValueError from datetime.fromtimestamp also makes it due.
    assert!(is_due(
        &entry("hourly"),
        Some(&state(f64::MAX)),
        &config,
        &current
    ));
    let unknown = entry("nonsense");
    assert!(!is_due(
        &unknown,
        Some(&state(local_epoch(&current))),
        &config,
        &current
    ));
}

#[test]
fn ac12_dst_marks_are_recomputed_from_naive_local_fields() {
    // The invariant is field-wise local comparison: repeated wall-clock hours
    // are not made DST-safe by a monotonic or UTC scheduler. A zone-less
    // date-time cannot encode which DST occurrence a wall-clock time belongs to.
    let first_occurrence = jiff::civil::date(2026, 11, 1).at(1, 15, 0, 0);
    let second_occurrence = jiff::civil::date(2026, 11, 1).at(1, 45, 0, 0);
    assert_eq!(hour_mark(first_occurrence), hour_mark(second_occurrence));
    assert_eq!(
        daily_mark(first_occurrence, None),
        daily_mark(second_occurrence, None)
    );
    assert_eq!(
        weekly_mark(first_occurrence, 6, None),
        weekly_mark(second_occurrence, 6, None)
    );
}

#[test]
fn ac13_ac16_defaults_are_idempotent_and_preserve_disabled_raw_entries() {
    let bed = Bed::new("defaults");
    bed.write_config(json!({
        "brain": {"cmd": ["journal", "brain", "refresh"], "every": "daily", "enabled": false},
        "maintenance_time": "04:00", "weekly_day": "monday", "weekly_time": "05:00"
    }));
    let (mut engine, diagnostics) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    assert!(diagnostics.is_empty());
    let added = engine.register_defaults().expect("defaults");
    assert_eq!(added.len(), 6, "brain is preserved disabled: {added:?}");
    assert!(added.iter().any(|name| name == "search-catch-all"));
    assert!(!added.iter().any(|name| name == "brain"));
    assert!(engine.register_defaults().expect("idempotent").is_empty());
    let raw: Value =
        serde_json::from_slice(&fs::read(bed.config()).expect("config")).expect("json");
    assert_eq!(raw["brain"]["enabled"], false);
    assert_eq!(
        raw["heartbeat"]["cmd"],
        json!(["solstone", "journal", "heartbeat"])
    );
    let status = engine.collect_status(now(2026, 3, 22, 10, 0));
    assert!(status.iter().all(|item| item.name != "brain"));
    assert!(status.iter().any(|item| item.name == "heartbeat"));
}

#[test]
fn fresh_schedule_defaults_are_staggered_without_backfilling_existing_configs() {
    let fresh = Bed::new("fresh-staggered-defaults");
    assert!(initialize_schedule_config(&fresh.config()).expect("fresh defaults"));
    let fresh_raw: Value =
        serde_json::from_slice(&fs::read(fresh.config()).expect("fresh config")).expect("json");
    assert_eq!(fresh_raw.as_object().expect("schedule object").len(), 1);
    assert!(fresh_raw.get("maintenance_time").is_none());
    assert_eq!(fresh_raw["weekly_time"], "03:15");

    let existing = Bed::new("existing-defaults-without-metadata");
    let mut legacy_raw = fresh_raw;
    let legacy_object = legacy_raw.as_object_mut().expect("schedule object");
    legacy_object.remove("maintenance_time");
    legacy_object.remove("weekly_time");
    existing.write_config(legacy_raw);
    let before = fs::read(existing.config()).expect("legacy config");
    assert!(!initialize_schedule_config(&existing.config()).expect("legacy defaults"));
    assert_eq!(
        fs::read(existing.config()).expect("unchanged legacy config"),
        before
    );
}

#[test]
fn ac15_malformed_runtime_config_is_reported_set_aside_and_rebuilt() {
    let bed = Bed::new("malformed");
    let (_, diagnostics) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("missing");
    assert!(diagnostics.is_empty());
    fs::write(bed.config(), b"{").expect("malformed");
    let (mut engine, diagnostics) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0))
            .expect("runtime degrade");
    assert_eq!(diagnostics.len(), 1);
    assert!(!bed.config().exists(), "damaged config was set aside");
    assert!(
        fs::read_dir(bed.config().parent().unwrap())
            .unwrap()
            .flatten()
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with("schedules.wedged-")),
        "damaged config remains discoverable by journal doctor"
    );
    assert!(engine.register_defaults().is_ok());
    assert!(bed.config().exists(), "defaults rebuilt a valid config");
}

#[test]
fn ac16_non_ascii_max_runtime_is_a_diagnostic_not_a_panic() {
    let bed = Bed::new("non-ascii-cap");
    bed.write_config(json!({
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily", "max_runtime": "5m🎉"}
    }));
    let (engine, diagnostics) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].message.contains("invalid max_runtime"));
    assert!(
        engine
            .collect_status(now(2026, 3, 22, 10, 0))
            .iter()
            .any(|item| item.name == "heartbeat")
    );
}

#[test]
fn ac17_ac19_edge_checks_retry_coarse_only_and_catch_up_is_bounded() {
    let bed = Bed::new("triggers");
    bed.write_config(json!({
        "hour": {"cmd": ["journal", "heartbeat"], "every": "hourly"},
        "minute": {"cmd": ["journal", "heartbeat"], "every": "2m"}
    }));
    fs::write(
        bed.state(),
        serde_json::to_vec(&json!({
            "hour": state(local_epoch(&now(2026, 3, 22, 9, 0))),
            "minute": state(local_epoch(&now(2026, 3, 22, 9, 55)))
        }))
        .expect("state"),
    )
    .expect("state write");
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    let sink = Sink {
        accepted: false,
        ..Sink::default()
    };
    let report = engine.check(now(2026, 3, 22, 10, 1), &sink).expect("check");
    assert!(report.submitted.is_empty());
    assert_eq!(sink.names(), vec!["minute"]);
    let report = engine
        .check(now(2026, 3, 22, 11, 0), &sink)
        .expect("hour boundary");
    assert!(report.submitted.is_empty());
    assert!(sink.names().contains(&"hour".to_owned()));
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let caught = engine.catch_up(now(2026, 3, 22, 11, 0), &sink, &BTreeSet::new());
    assert!(caught.submitted.len() <= 2);
}

#[test]
fn catch_up_leaves_fresh_entries_to_their_next_mark() {
    // A never-run entry is due, so catch-up would submit it at boot. An entry
    // that did not exist before this boot was not missed: named as fresh, it
    // waits for its cadence boundary like an entry added to a running scheduler.
    let bed = Bed::new("fresh");
    bed.write_config(json!({
        "missed": {"cmd": ["journal", "heartbeat"], "every": "daily"},
        "maintenance:new": {"cmd": ["journal", "maintenance", "run", "new"], "every": "daily"}
    }));
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let fresh = BTreeSet::from(["maintenance:new".to_owned()]);
    let caught = engine.catch_up(now(2026, 3, 22, 10, 0), &sink, &fresh);
    assert_eq!(caught.submitted, vec!["missed".to_owned()]);
    assert_eq!(sink.names(), vec!["missed"]);

    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    engine
        .check(now(2026, 3, 23, 2, 0), &sink)
        .expect("daily boundary");
    assert!(
        sink.names().contains(&"maintenance:new".to_owned()),
        "a fresh entry runs at its first daily mark: {:?}",
        sink.names()
    );
}

#[test]
fn ac19_coarse_boundary_gate_prevents_duplicate_without_completion() {
    let bed = Bed::new("boundary");
    bed.write_config(json!({"hour": {"cmd": ["journal", "heartbeat"], "every": "hourly"}}));
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    engine.check(now(2026, 3, 22, 11, 0), &sink).expect("first");
    engine
        .check(now(2026, 3, 22, 11, 1), &sink)
        .expect("second");
    assert_eq!(sink.names(), vec!["hour"]);
}

#[test]
fn ac20_ac23_completion_recovers_and_is_mutex_serialized() {
    let bed = Bed::new("completion");
    fs::write(bed.state(), b"{").expect("corrupt state");
    let (engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    // A failed run writes last_run exactly as a successful run does.
    engine
        .record_completion("failed", 100.0, "error", "ref-failed")
        .expect("failed write");
    let engine = Arc::new(engine);
    let mut workers = Vec::new();
    for index in 0..8 {
        let engine = Arc::clone(&engine);
        workers.push(std::thread::spawn(move || {
            engine
                .record_completion(&format!("n{index}"), index as f64, "ok", "ref")
                .expect("write");
        }));
    }
    for worker in workers {
        worker.join().expect("join");
    }
    let state: Value =
        serde_json::from_slice(&fs::read(bed.state()).expect("state")).expect("json");
    assert_eq!(state["failed"]["last_run"], 100.0);
    assert_eq!(state.as_object().expect("object").len(), 9);
}

#[test]
fn ac20_completion_preserves_other_state_and_recovers_missing_file() {
    let bed = Bed::new("completion-existing");
    let untouched = json!({
        "last_run": 42.0,
        "last_status": "old-status",
        "last_ref": "old-ref",
        "other": "preserved"
    });
    fs::write(
        bed.state(),
        serde_json::to_vec(&json!({
            "target": {"last_run": 1.0, "last_status": "old", "last_ref": "old-ref"},
            "untouched": untouched
        }))
        .expect("state"),
    )
    .expect("state write");
    let (engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    engine
        .record_completion("target", 100.0, "ok", "target-ref")
        .expect("target write");
    let state: Value =
        serde_json::from_slice(&fs::read(bed.state()).expect("state")).expect("json");
    assert_eq!(state["untouched"], untouched);
    assert_eq!(state["target"]["last_run"], 100.0);

    let missing = Bed::new("completion-missing");
    let (engine, _) =
        ScheduleEngine::init(missing.config(), missing.state(), now(2026, 3, 22, 10, 0))
            .expect("init");
    engine
        .record_completion("fresh", 200.0, "ok", "fresh-ref")
        .expect("missing-state write");
    let state: Value =
        serde_json::from_slice(&fs::read(missing.state()).expect("state")).expect("json");
    assert_eq!(
        state,
        json!({
            "fresh": {"last_run": 200.0, "last_status": "ok", "last_ref": "fresh-ref"}
        })
    );
}

#[test]
fn ac20_non_object_runtime_state_is_set_aside_from_init_and_check() {
    let bed = Bed::new("state-shape");
    fs::write(bed.state(), b"[]").expect("state shape");
    ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0))
        .expect("invalid state degrades to an empty runtime state");
    assert!(!bed.state().exists(), "invalid state was set aside");

    fs::write(bed.state(), b"{}").expect("valid state");
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    fs::write(bed.state(), b"[]").expect("state shape");
    engine
        .check(
            now(2026, 3, 22, 10, 1),
            &Sink {
                accepted: true,
                ..Sink::default()
            },
        )
        .expect("invalid state degrades during a runtime check");
    assert!(
        !bed.state().exists(),
        "runtime check set invalid state aside"
    );
    assert!(
        fs::read_dir(bed.state().parent().unwrap())
            .unwrap()
            .flatten()
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with("scheduler.wedged-")),
        "invalid state remains discoverable by journal doctor"
    );
}

#[test]
fn ac24_status_matches_metadata_shape_and_floors_every_on_demand() {
    let bed = Bed::new("status");
    bed.write_config(json!({
        "maintenance_time": "04:00", "weekly_day": "monday", "weekly_time": "05:00",
        "daily": {"cmd": ["journal", "heartbeat"], "every": "daily"},
        "weekly": {"cmd": ["journal", "heartbeat"], "every": "weekly"},
        "minute": {"cmd": ["journal", "heartbeat"], "every": "2m"}
    }));
    let (engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    let status = engine.collect_status(now(2026, 3, 22, 10, 0));
    let daily = status
        .iter()
        .find(|item| item.name == "daily")
        .expect("daily");
    assert_eq!(daily.daily_time.as_deref(), Some("04:00"));
    assert!(daily.weekly_day.is_none());
    let weekly = status
        .iter()
        .find(|item| item.name == "weekly")
        .expect("weekly");
    assert_eq!(weekly.weekly_day.as_deref(), Some("monday"));
    assert_eq!(weekly.weekly_time.as_deref(), Some("05:00"));
    assert_eq!(
        status
            .iter()
            .find(|item| item.name == "minute")
            .expect("minute")
            .every,
        "5m"
    );
}

#[test]
fn ac24_status_omits_empty_time_metadata() {
    let bed = Bed::new("empty-status-time");
    bed.write_config(json!({
        "maintenance_time": "", "weekly_day": "monday", "weekly_time": "",
        "daily": {"cmd": ["journal", "heartbeat"], "every": "daily"},
        "weekly": {"cmd": ["journal", "heartbeat"], "every": "weekly"}
    }));
    let (engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    let status = engine.collect_status(now(2026, 3, 22, 10, 0));
    assert!(
        status
            .iter()
            .find(|item| item.name == "daily")
            .expect("daily")
            .daily_time
            .as_deref()
            == Some("02:00")
    );
    let weekly = status
        .iter()
        .find(|item| item.name == "weekly")
        .expect("weekly");
    assert_eq!(weekly.weekly_day.as_deref(), Some("monday"));
    assert!(weekly.weekly_time.is_none());
}

#[test]
fn scheduled_caps_follow_each_loaded_entry_without_changing_partition_baselines() {
    let bed = Bed::new("caps");
    bed.write_config(json!({
        "edges": {"cmd": ["journal", "indexer", "--rebuild-edges"], "every": "hourly", "max_runtime": "10m"},
        "rescan": {"cmd": ["journal", "indexer", "--rescan"], "every": "hourly", "max_runtime": "20m"}
    }));
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 10, 0)).expect("init");
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    engine
        .check(now(2026, 3, 22, 11, 0), &sink)
        .expect("first tick");
    let first = sink.requests.lock().expect("sink").clone();
    assert_eq!(first.len(), 2);
    assert_eq!(first[0].max_runtime, Some(Duration::from_secs(600)));
    assert_eq!(first[1].max_runtime, Some(Duration::from_secs(1200)));
    assert_eq!(first[0].cmd.partition(), first[1].cmd.partition());

    bed.write_config(json!({
        "edges": {"cmd": ["journal", "indexer", "--rebuild-edges"], "every": "hourly", "max_runtime": "25m"},
        "rescan": {"cmd": ["journal", "indexer", "--rescan"], "every": "hourly"}
    }));
    engine
        .check(now(2026, 3, 22, 12, 0), &sink)
        .expect("reload tick");
    let requests = sink.requests.lock().expect("sink");
    assert_eq!(requests.len(), 4);
    assert_eq!(requests[0].max_runtime, Some(Duration::from_secs(600)));
    assert_eq!(requests[2].max_runtime, Some(Duration::from_secs(1500)));
    assert_eq!(requests[3].max_runtime, None);

    let mut resolver = DefaultCapResolver::default();
    for (partition, cap) in baseline_cap_contributions() {
        resolver.set_override(partition, cap);
    }
    let indexer = partition_for(&["journal".to_owned(), "indexer".to_owned()]);
    assert_eq!(resolver.cap_for(&indexer), Duration::from_secs(7200));
}

#[test]
fn a_failed_weekly_run_is_retried_once_an_hour_later_and_then_waits_for_its_mark() {
    // Sunday 2026-03-22 is a weekly mark day; the default weekly time is 03:15.
    let bed = Bed::new("failed-weekly");
    set_country(&bed, "US");
    bed.write_config(json!({
        "weekly_time": "03:15",
        "weekly-agents": {"cmd": ["journal", "think", "--weekly"], "every": "weekly"},
        "ok-weekly": {"cmd": ["journal", "heartbeat"], "every": "weekly"},
        "empty-weekly": {"cmd": ["journal", "facet-candidates"], "every": "weekly"}
    }));
    let (engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 3, 30)).expect("init");
    engine
        .record_completion(
            "weekly-agents",
            local_epoch(&now(2026, 3, 22, 3, 20)),
            "error",
            "first",
        )
        .expect("failed run");
    engine
        .record_completion(
            "ok-weekly",
            local_epoch(&now(2026, 3, 22, 3, 20)),
            "ok",
            "ok",
        )
        .expect("ok run");
    engine
        .record_completion(
            "empty-weekly",
            local_epoch(&now(2026, 3, 22, 3, 20)),
            "empty",
            "nothing to do",
        )
        .expect("empty run");

    // A start-up inside the hour leaves the failure alone; one after it retries.
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 4, 0)).expect("init");
    assert!(
        engine
            .catch_up(now(2026, 3, 22, 4, 0), &sink, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 4, 20)).expect("init");
    let caught = engine.catch_up(now(2026, 3, 22, 4, 20), &sink, &BTreeSet::new());
    assert_eq!(caught.submitted, vec!["weekly-agents".to_owned()]);

    // The running scheduler retries on the minute once the hour has passed,
    // and does not submit the retry again while it is still running.
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 4, 0)).expect("init");
    engine
        .check(now(2026, 3, 22, 4, 19), &sink)
        .expect("inside the hour");
    assert!(sink.names().is_empty());
    let report = engine.check(now(2026, 3, 22, 4, 20), &sink).expect("retry");
    assert_eq!(report.retried, vec!["weekly-agents".to_owned()]);
    engine
        .check(now(2026, 3, 22, 4, 21), &sink)
        .expect("in flight");
    assert_eq!(sink.names(), vec!["weekly-agents"]);

    // The retry fails too: the entry now waits for next week's mark.
    engine
        .record_completion(
            "weekly-agents",
            local_epoch(&now(2026, 3, 22, 4, 25)),
            "error",
            "retry",
        )
        .expect("failed retry");
    for minute in [(5, 26), (6, 0), (23, 59)] {
        engine
            .check(now(2026, 3, 22, minute.0, minute.1), &sink)
            .expect("same week");
    }
    let (mut restarted, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 25, 9, 0)).expect("init");
    assert!(
        restarted
            .catch_up(now(2026, 3, 25, 9, 0), &sink, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    assert_eq!(sink.names(), vec!["weekly-agents"]);

    // Next week's first run fails as well, and earns its own single retry.
    engine
        .check(now(2026, 3, 29, 3, 15), &sink)
        .expect("next mark");
    assert_eq!(
        sink.names(),
        vec![
            "weekly-agents",
            "empty-weekly",
            "ok-weekly",
            "weekly-agents"
        ]
    );
    engine
        .record_completion(
            "weekly-agents",
            local_epoch(&now(2026, 3, 29, 3, 20)),
            "timeout",
            "next",
        )
        .expect("next failure");
    let report = engine
        .check(now(2026, 3, 29, 4, 20), &sink)
        .expect("next retry");
    assert_eq!(report.retried, vec!["weekly-agents".to_owned()]);
}

#[test]
fn a_failed_daily_run_shows_its_retry_as_the_next_run() {
    let bed = Bed::new("failed-daily");
    bed.write_config(json!({
        "maintenance_time": "00:15",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"}
    }));
    let (engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 0, 30)).expect("init");
    engine
        .record_completion(
            "heartbeat",
            local_epoch(&now(2026, 3, 22, 0, 20)),
            "shutdown",
            "r",
        )
        .expect("failed run");
    let (engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 0, 30)).expect("init");
    let status = engine.collect_status(now(2026, 3, 22, 0, 30));
    assert!(!status[0].due);
    assert_eq!(status[0].next_run, now(2026, 3, 22, 1, 20).unix_millis);
    let status = engine.collect_status(now(2026, 3, 22, 1, 20));
    assert!(status[0].due);
}

#[test]
fn changing_daily_time_does_not_burst_daily_entries_live_or_on_restart() {
    let bed = Bed::new("daily-time-shift");
    bed.write_config(json!({
        "maintenance_time": "00:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"},
        "brain": {"cmd": ["journal", "brain", "refresh"], "every": "daily"}
    }));
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 0, 1)).expect("init");
    for name in ["heartbeat", "brain"] {
        engine
            .record_completion(name, local_epoch(&now(2026, 3, 22, 0, 1)), "ok", "midnight")
            .expect("midnight completion");
    }

    // Mid-afternoon shift from 00:00 -> 02:00 must not fire any daily entry on
    // the live tick, even though the old 00:00 run is earlier than 02:00.
    bed.write_config(json!({
        "maintenance_time": "02:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"},
        "brain": {"cmd": ["journal", "brain", "refresh"], "every": "daily"}
    }));
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let report = engine
        .check(now(2026, 3, 22, 15, 21), &sink)
        .expect("check after daily_time change");
    assert!(
        report.submitted.is_empty() && sink.names().is_empty(),
        "daily_time change must not fire dailies immediately: {:?}",
        sink.names()
    );

    // Restarting later the same day must not burst them via catch_up either,
    // and status must schedule the next run for tomorrow at the new 02:00 mark.
    let (mut restarted, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 15, 25)).expect("init");
    let caught = restarted.catch_up(now(2026, 3, 22, 15, 25), &sink, &BTreeSet::new());
    assert!(
        caught.submitted.is_empty(),
        "restart after daily_time change must not burst dailies: {:?}",
        caught.submitted
    );
    let status = restarted.collect_status(now(2026, 3, 22, 15, 25));
    assert!(status.iter().all(|item| !item.due));
    assert!(
        status
            .iter()
            .all(|item| item.next_run == now(2026, 3, 23, 2, 0).unix_millis),
        "next run must target tomorrow at 02:00: {status:?}"
    );

    // At the next day's 02:00 window, both entries fire on schedule.
    let next_day = restarted
        .check(now(2026, 3, 23, 2, 0), &sink)
        .expect("next daily mark");
    assert_eq!(next_day.submitted, vec!["brain", "heartbeat"]);
}

#[test]
fn changing_daily_time_without_recorded_period_still_does_not_burst_live() {
    // Legacy state files written before `last_period` existed still must not
    // burst on a live `daily_time` change.
    let bed = Bed::new("daily-time-shift-legacy-state");
    bed.write_config(json!({
        "maintenance_time": "00:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"}
    }));
    fs::write(
        bed.state(),
        serde_json::to_vec(&json!({
            "heartbeat": state(local_epoch(&now(2026, 3, 22, 0, 1)))
        }))
        .expect("state"),
    )
    .expect("write state");
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 15, 20)).expect("init");
    bed.write_config(json!({
        "maintenance_time": "02:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"}
    }));
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let report = engine
        .check(now(2026, 3, 22, 15, 21), &sink)
        .expect("check");
    assert!(report.submitted.is_empty());
    assert!(sink.names().is_empty());

    let (mut restarted, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 15, 21)).unwrap();
    assert!(
        restarted
            .catch_up(now(2026, 3, 22, 15, 21), &sink, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    assert_eq!(
        restarted.collect_status(now(2026, 3, 22, 15, 21))[0].next_run,
        now(2026, 3, 23, 2, 0).unix_millis
    );

    // Moving daily_time later in the same day (02:00 -> 22:00) also waits.
    bed.write_config(json!({
        "maintenance_time": "22:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"}
    }));
    let report = engine
        .check(now(2026, 3, 22, 15, 22), &sink)
        .expect("check backward");
    assert!(report.submitted.is_empty());
    assert!(sink.names().is_empty());
}

#[test]
fn changing_weekly_window_does_not_burst_weekly_entries() {
    let bed = Bed::new("weekly-time-shift");
    bed.write_config(json!({
        "weekly_day": "sunday",
        "weekly_time": "03:00",
        "weekly-agents": {"cmd": ["journal", "think", "--weekly"], "every": "weekly"}
    }));
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 3, 5)).expect("init");
    engine
        .record_completion(
            "weekly-agents",
            local_epoch(&now(2026, 3, 22, 3, 5)),
            "ok",
            "sunday",
        )
        .expect("record");

    bed.write_config(json!({
        "weekly_day": "sunday",
        "weekly_time": "05:00",
        "weekly-agents": {"cmd": ["journal", "think", "--weekly"], "every": "weekly"}
    }));
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let report = engine.check(now(2026, 3, 22, 15, 0), &sink).expect("check");
    assert!(report.submitted.is_empty());

    let (mut restarted, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 15, 5)).expect("init");
    assert!(
        restarted
            .catch_up(now(2026, 3, 22, 15, 5), &sink, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    let next_week = restarted
        .check(now(2026, 3, 29, 5, 0), &sink)
        .expect("next week");
    assert_eq!(next_week.submitted, vec!["weekly-agents"]);
}

#[test]
fn missed_yesterday_catchup_before_today_mark_still_runs_today() {
    // Control: catching up yesterday's missed 03:00 run at today 01:00 records
    // yesterday's period, so today's 03:00 mark is still due.
    let bed = Bed::new("missed-catchup-control");
    bed.write_config(json!({
        "maintenance_time": "03:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"}
    }));
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 1, 0)).expect("init");
    engine
        .record_completion(
            "heartbeat",
            local_epoch(&now(2026, 3, 22, 1, 0)),
            "ok",
            "catchup",
        )
        .expect("catchup completion");

    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let report = engine
        .check(now(2026, 3, 22, 3, 0), &sink)
        .expect("today's mark");
    assert_eq!(report.submitted, vec!["heartbeat"]);
}

#[test]
fn daily_schedule_shifting_daily_time_mid_batch_does_not_double_run_at_new_time() {
    // At 00:00, daily_time is 00:00 and the daily batch launches. At 00:01,
    // daily_schedule shifts daily_time to 02:00 while sibling daily tasks are
    // still running. Those tasks must still record today's period when they
    // finish at 00:02, so 02:00 on the same day does not run them a second time.
    let bed = Bed::new("daily-time-shift-mid-batch");
    bed.write_config(json!({
        "maintenance_time": "00:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"},
        "think-daily": {"cmd": ["journal", "think", "--daily"], "every": "daily"}
    }));
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 21, 23, 59)).expect("init");
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    let midnight = engine
        .check(now(2026, 3, 22, 0, 0), &sink)
        .expect("midnight batch");
    assert_eq!(midnight.submitted, vec!["heartbeat", "think-daily"]);
    let submitted_refs: Vec<(String, String)> = sink
        .requests
        .lock()
        .expect("sink")
        .iter()
        .map(|req| {
            (
                req.scheduler_name.clone().expect("scheduler name"),
                req.reference.clone(),
            )
        })
        .collect();
    sink.requests.lock().expect("sink").clear();

    // daily_schedule updates daily_time from 00:00 to 02:00 while the batch runs.
    bed.write_config(json!({
        "maintenance_time": "02:00",
        "heartbeat": {"cmd": ["journal", "heartbeat"], "every": "daily"},
        "think-daily": {"cmd": ["journal", "think", "--daily"], "every": "daily"}
    }));
    let on_edit = engine
        .check(now(2026, 3, 22, 0, 1), &sink)
        .expect("reload after edit");
    assert!(on_edit.submitted.is_empty());

    // Now the in-flight midnight tasks finish at 00:02 (before the new 02:00 mark).
    for (name, reference) in &submitted_refs {
        engine
            .record_completion(name, local_epoch(&now(2026, 3, 22, 0, 2)), "ok", reference)
            .expect("record mid-batch completion");
    }

    // Status at 00:05 must target tomorrow's 02:00, not today's 02:00.
    let (reloaded, _) =
        ScheduleEngine::init(bed.config(), bed.state(), now(2026, 3, 22, 0, 5)).expect("reload");
    let status = reloaded.collect_status(now(2026, 3, 22, 0, 5));
    assert!(status.iter().all(|item| !item.due));
    assert!(
        status
            .iter()
            .all(|item| item.next_run == now(2026, 3, 23, 2, 0).unix_millis),
        "next run must skip today's 02:00 window after midnight batch ran: {status:?}"
    );

    // Reaching today's 02:00 mark must NOT run the batch a second time.
    let at_two = engine
        .check(now(2026, 3, 22, 2, 0), &sink)
        .expect("02:00 same day");
    assert!(
        at_two.submitted.is_empty(),
        "02:00 on the same day must not double-run dailies: {:?}",
        at_two.submitted
    );

    // Tomorrow at 02:00 runs on the new schedule.
    let tomorrow = engine
        .check(now(2026, 3, 23, 2, 0), &sink)
        .expect("tomorrow 02:00");
    assert_eq!(tomorrow.submitted, vec!["heartbeat", "think-daily"]);
}

#[test]
fn restart_before_first_mark_and_sleep_over_three_marks() {
    let bed = Bed::new("sleep-restart");
    bed.write_config(json!({"job": {"cmd":["job"], "every":"daily"}}));
    let first = now(2026, 3, 21, 12, 0);
    let (mut engine, _) = ScheduleEngine::init(bed.config(), bed.state(), first.clone()).unwrap();
    let sink = Sink {
        accepted: true,
        ..Default::default()
    };
    assert!(
        engine
            .catch_up(first.clone(), &sink, &BTreeSet::from(["job".into()]))
            .submitted
            .is_empty()
    );
    let (mut reopened, _) = ScheduleEngine::init(bed.config(), bed.state(), first.clone()).unwrap();
    assert!(
        reopened
            .catch_up(first, &sink, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    let woke = now(2026, 3, 24, 9, 0);
    assert_eq!(
        reopened.check(woke.clone(), &sink).unwrap().submitted,
        ["job"]
    );
    let reference = sink.requests.lock().unwrap()[0].reference.clone();
    reopened
        .record_completion("job", local_epoch(&woke), "success", &reference)
        .unwrap();
    let later = now(2026, 3, 24, 11, 0);
    let (mut reopened, _) = ScheduleEngine::init(bed.config(), bed.state(), later.clone()).unwrap();
    assert!(
        reopened
            .catch_up(later, &sink, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    assert_eq!(sink.names(), ["job"]);
}

#[test]
fn rejected_catchup_retries_and_active_period_survives_reopen() {
    let bed = Bed::new("missed-admission");
    bed.write_config(json!({"job": {"cmd":["job"], "every":"daily"}}));
    let at = now(2026, 4, 7, 1, 58);
    let (mut engine, _) = ScheduleEngine::init(bed.config(), bed.state(), at.clone()).unwrap();
    assert!(
        engine
            .catch_up(at, &Sink::default(), &BTreeSet::new())
            .submitted
            .is_empty()
    );
    let sink = Sink {
        accepted: true,
        ..Default::default()
    };
    assert_eq!(
        engine.check(now(2026, 4, 7, 1, 59), &sink).unwrap().retried,
        ["job"]
    );
    let reference = sink.requests.lock().unwrap()[0].reference.clone();

    struct Busy;
    impl ScheduleSubmissionSink for Busy {
        fn has_active_schedule(&self, name: &str) -> bool {
            name == "job"
        }
        fn submit(&self, _: ScheduledRequest) -> bool {
            panic!("duplicate active schedule")
        }
    }
    let after_mark = now(2026, 4, 7, 2, 1);
    let (mut reopened, _) =
        ScheduleEngine::init(bed.config(), bed.state(), after_mark.clone()).unwrap();
    assert!(
        reopened
            .catch_up(after_mark.clone(), &Busy, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    reopened
        .record_completion("job", local_epoch(&after_mark), "ok", &reference)
        .unwrap();
    assert_eq!(
        reopened
            .check(now(2026, 4, 7, 2, 2), &sink)
            .unwrap()
            .retried,
        ["job"]
    );
}

#[test]
fn skipped_and_repeated_marks_match_status_and_real_elapsed_retry_time() {
    let bed = Bed::new("dst-schedule");
    bed.write_config(json!({"maintenance_time":"02:30", "job":{"cmd":["job"],"every":"daily"}}));
    let spring = now(2026, 3, 7, 12, 0);
    let (mut engine, _) = ScheduleEngine::init(bed.config(), bed.state(), spring.clone()).unwrap();
    let sink = Sink {
        accepted: true,
        ..Default::default()
    };
    engine
        .record_completion("job", local_epoch(&spring), "ok", "prior")
        .unwrap();
    engine.check(now(2026, 3, 8, 1, 59), &sink).unwrap();
    assert_eq!(
        engine.collect_status(now(2026, 3, 8, 1, 59))[0].next_run,
        now(2026, 3, 8, 3, 0).unix_millis
    );
    assert_eq!(
        engine
            .check(now(2026, 3, 8, 3, 0), &sink)
            .unwrap()
            .submitted,
        ["job"]
    );

    bed.write_config(json!({"maintenance_time":"01:30", "job":{"cmd":["job"],"every":"daily"}}));
    let fold = |instant: &str| ScheduleNow::in_zone(instant.parse().unwrap(), zone());
    let (mut engine, _) =
        ScheduleEngine::init(bed.config(), bed.state(), fold("2026-11-01T07:00:00Z")).unwrap();
    let first = fold("2026-11-01T07:30:00Z");
    assert_eq!(
        engine.check(first.clone(), &sink).unwrap().submitted,
        ["job"]
    );
    let reference = sink
        .requests
        .lock()
        .unwrap()
        .last()
        .unwrap()
        .reference
        .clone();
    engine
        .record_completion("job", local_epoch(&first), "failed", &reference)
        .unwrap();
    let second = fold("2026-11-01T08:10:00Z");
    assert!(
        engine
            .check(second.clone(), &sink)
            .unwrap()
            .submitted
            .is_empty()
    );
    let retry = fold("2026-11-01T08:30:00Z");
    assert_eq!(engine.collect_status(second)[0].next_run, retry.unix_millis);
    assert_eq!(engine.check(retry, &sink).unwrap().retried, ["job"]);
}

#[test]
fn changing_owner_zone_waits_for_the_new_zones_next_mark() {
    let bed = Bed::new("owner-zone-change");
    bed.write_config(json!({"job":{"cmd":["job"],"every":"daily"}}));
    let before = now(2026, 4, 4, 1, 48);
    let (mut engine, _) = ScheduleEngine::init(bed.config(), bed.state(), before).unwrap();
    let new_zone = solstone_core_time::zone("America/New_York").unwrap();
    let eastern = |s: &str| ScheduleNow::in_zone(s.parse().unwrap(), new_zone.clone());
    let after = eastern("2026-04-04T07:49:00Z");
    let sink = Sink {
        accepted: true,
        ..Default::default()
    };
    assert!(
        engine
            .check(after.clone(), &sink)
            .unwrap()
            .submitted
            .is_empty()
    );
    let (mut reopened, _) = ScheduleEngine::init(bed.config(), bed.state(), after.clone()).unwrap();
    assert!(
        reopened
            .catch_up(after.clone(), &sink, &BTreeSet::new())
            .submitted
            .is_empty()
    );
    let next = eastern("2026-04-05T06:00:00Z");
    assert_eq!(reopened.collect_status(after)[0].next_run, next.unix_millis);
    assert_eq!(reopened.check(next, &sink).unwrap().submitted, ["job"]);
}

#[test]
fn set_maintenance_time_rebases_daily_start_after_immediately_for_stopped_or_restarting_journal() {
    let bed = Bed::new("maintenance-time-immediate-rebase");
    // Prior daily run completed yesterday morning; maintenance time starts at 14:00.
    let prior_run = now(2026, 4, 3, 14, 1);
    bed.write_config(json!({
        "maintenance_time": "14:00",
        "daily_job": {"cmd": ["journal", "maintenance", "run", "daily"], "every": "daily"},
        "hourly_job": {"cmd": ["journal", "maintenance", "run", "hourly"], "every": "hourly"}
    }));
    fs::write(
        bed.state(),
        serde_json::to_vec(&json!({
            "daily_job": {"last_run": local_epoch(&prior_run), "last_status": "ok"}
        }))
        .unwrap(),
    )
    .unwrap();

    // At 10:00 on 2026-04-04, owner moves maintenance_time earlier to 06:00 while
    // the scheduler is stopped (or before the next engine.check() tick).
    let edit_time = now(2026, 4, 4, 10, 0);
    solstone_core_system::schedule::set_maintenance_time_at(
        &bed.root,
        "06:00",
        local_epoch(&edit_time),
    )
    .expect("set maintenance time");

    // Reopening the engine immediately after the edit must NOT fire catch_up for
    // `daily_job` (today's already-passed 06:00 mark waits for tomorrow), while
    // leaving `hourly_job` untouched (still due because it has no prior run).
    let (mut reopened, _) =
        ScheduleEngine::init(bed.config(), bed.state(), edit_time.clone()).unwrap();
    let sink = Sink {
        accepted: true,
        ..Default::default()
    };
    let caught_up = reopened.catch_up(edit_time.clone(), &sink, &BTreeSet::new());
    assert_eq!(
        caught_up.submitted,
        vec!["hourly_job".to_owned()],
        "moving maintenance_time earlier must rebase daily_job without touching hourly_job"
    );
    let daily_status = reopened
        .collect_status(edit_time)
        .into_iter()
        .find(|row| row.name == "daily_job")
        .expect("daily_job status");
    assert_eq!(
        daily_status.next_run,
        now(2026, 4, 5, 6, 0).unix_millis,
        "daily_job must wait for the next 06:00 window instead of reporting now"
    );
}

fn set_country(bed: &Bed, region: &str) {
    fs::write(
        bed.root.join("config/journal.json"),
        json!({"identity":{"region":region}}).to_string(),
    )
    .unwrap();
}

#[test]
fn weekly_reflections_reconcile_in_both_directions_without_moving_other_jobs() {
    for (region, start) in [("ES", "20261228"), ("EG", "20261226"), ("MV", "20261225")] {
        let bed = Bed::new("weekly-country");
        set_country(&bed, "US");
        bed.write_config(json!({
            "weekly_time":"03:15",
            "weekly-agents":{"cmd":["solstone","journal","think","--weekly","-v"],"every":"weekly"},
            "edges":{"cmd":["journal","indexer","--rebuild-edges"],"every":"weekly"}
        }));
        let sunday = now(2027, 1, 3, 4, 0);
        let monday = now(2027, 1, 4, 4, 0);
        let legacy =
            json!({"last_run":local_epoch(&sunday),"last_period":"2026-W53","last_status":"ok"});
        fs::write(
            bed.state(),
            json!({"weekly-agents":legacy,"edges":legacy}).to_string(),
        )
        .unwrap();
        let (mut engine, _) =
            ScheduleEngine::init(bed.config(), bed.state(), monday.clone()).unwrap();
        let sink = Sink {
            accepted: true,
            ..Sink::default()
        };
        assert!(
            engine
                .catch_up(monday.clone(), &sink, &BTreeSet::new())
                .submitted
                .is_empty()
        );
        set_country(&bed, region);
        let (mut offline, _) =
            ScheduleEngine::init(bed.config(), bed.state(), monday.clone()).unwrap();
        let offline_sink = Sink {
            accepted: true,
            ..Sink::default()
        };
        assert_eq!(
            offline
                .catch_up(monday.clone(), &offline_sink, &BTreeSet::new())
                .submitted,
            ["weekly-agents"]
        );
        assert_eq!(
            engine.check(monday.clone(), &sink).unwrap().submitted,
            ["weekly-agents"]
        );
        let requests = sink.requests.lock().unwrap();
        let job = &requests[0];
        assert_eq!(
            job.cmd.as_wire(),
            offline_sink.requests.lock().unwrap()[0].cmd.as_wire()
        );
        assert!(
            job.cmd
                .as_wire()
                .ends_with(&["--scheduled-week".into(), start.into()])
        );
        assert!(job.reference.ends_with(&format!("@{start}")));
        engine
            .record_completion("weekly-agents", local_epoch(&monday), "ok", &job.reference)
            .unwrap();
        let (mut reopened, _) =
            ScheduleEngine::init(bed.config(), bed.state(), monday.clone()).unwrap();
        assert!(
            reopened
                .catch_up(monday.clone(), &offline_sink, &BTreeSet::new())
                .submitted
                .is_empty()
        );
        let status = reopened.collect_status(monday);
        assert_eq!(
            status.iter().find(|r| r.name == "edges").unwrap().next_run,
            now(2027, 1, 10, 3, 15).unix_millis
        );
    }
}

#[test]
fn weekly_explicit_mark_changes_run_time_but_not_page_dates() {
    let bed = Bed::new("weekly-explicit");
    set_country(&bed, "EG");
    bed.write_config(json!({"weekly_day":"tuesday","weekly_time":"08:30",
        "weekly-agents":{"cmd":["journal","think","--weekly"],"every":"weekly"}}));
    let before = now(2027, 1, 5, 8, 29);
    let (mut engine, _) = ScheduleEngine::init(bed.config(), bed.state(), before.clone()).unwrap();
    let sink = Sink {
        accepted: true,
        ..Sink::default()
    };
    assert!(
        engine
            .catch_up(before, &sink, &BTreeSet::from(["weekly-agents".into()]))
            .submitted
            .is_empty()
    );
    let at = now(2027, 1, 5, 8, 30);
    assert_eq!(
        engine.collect_status(now(2027, 1, 5, 8, 29))[0].next_run,
        at.unix_millis
    );
    assert_eq!(
        engine.check(at, &sink).unwrap().submitted,
        ["weekly-agents"]
    );
    assert_eq!(
        sink.requests.lock().unwrap()[0]
            .cmd
            .as_wire()
            .last()
            .unwrap(),
        "20261226"
    );
}
