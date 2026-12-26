// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::Value;
use solstone_core_callosum::{
    CallosumConnectionPhase, CallosumEnvelope, CallosumGapReason, CallosumReceiveEvent,
};
use std::collections::VecDeque;

use solstone_core_top::{
    FrameSample, PlainTopStyle, ProcessBirth, ProcessIdentity, ProcessObserver, ProcessSample,
    ReductionDisposition, ReductionSample, TopState, apply_receive_event, cleanup_processes,
    reduce_envelope, render_frame,
};

const FIXTURE: &str = include_str!("../../../fixtures/top_reference.json");

struct Observer;
impl ProcessObserver for Observer {
    fn sample(&mut self, pid: u32, _now: f64) -> ProcessSample {
        if pid == 102 {
            ProcessSample::Missing
        } else {
            ProcessSample::Live {
                identity: ProcessIdentity {
                    pid,
                    birth: ProcessBirth::LinuxStartTicks(1),
                },
                rss_bytes: 10 * 1024 * 1024,
                cpu_percent: 12.4,
            }
        }
    }
}

fn envelope(value: &Value) -> CallosumEnvelope {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn retained_valid_events_reduce_in_order_without_singleton_shortcuts() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let mut state = TopState {
        selected: 99,
        ..TopState::default()
    };
    let mut observer = Observer;
    for (index, entry) in fixture["events"].as_array().unwrap().iter().enumerate() {
        let result = reduce_envelope(
            &mut state,
            &envelope(&entry["event"]),
            &ReductionSample::fixture(1_800_000_000.0 + index as f64 * 7.0, "2027-01-15T08:00:00"),
            &mut observer,
        );
        assert!(matches!(result, ReductionDisposition::Applied(_)));
    }
    assert_eq!(state.services.len(), 2);
    assert_eq!(
        state.command_queues.get("backup"),
        Some(&serde_json::json!(4))
    );
    assert_eq!(state.recent_segments.len(), 3);
    assert_eq!(state.recent_segments[0][1], "004");
    assert!(state.think_last_completed.contains_key("duration_ms"));
    assert!(!state.think_running);
}

#[test]
fn retained_malformed_cases_are_classified_without_coercion() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["malformed_events"].as_array().unwrap() {
        let mut state = TopState::default();
        let mut observer = Observer;
        let result = reduce_envelope(
            &mut state,
            &envelope(&case["event"]),
            &ReductionSample::fixture(1_800_000_000.0, "2027-01-15T08:00:00"),
            &mut observer,
        );
        let name = case["name"].as_str().unwrap();
        match name {
            "unknown-tract" => {
                assert_eq!(result, ReductionDisposition::Ignored);
                assert_eq!(state.malformed_events, 0);
            }
            "logs-line-wrong-stream" => {
                assert!(matches!(result, ReductionDisposition::Malformed(_)));
                assert_eq!(state.fixture_value(), TopState::default().fixture_value());
                assert_eq!(state.malformed_events, 1);
            }
            "observe-duration-wrong-type" => {
                assert!(matches!(result, ReductionDisposition::Malformed(_)));
                assert_eq!(state.fixture_value(), TopState::default().fixture_value());
                assert_eq!(state.malformed_events, 1);
            }
            "think-completed-defaults" => {
                assert!(matches!(result, ReductionDisposition::Malformed(_)));
                assert_eq!(state.fixture_value(), TopState::default().fixture_value());
                assert_eq!(state.malformed_events, 1);
            }
            _ => {
                assert!(
                    matches!(result, ReductionDisposition::Malformed(_)),
                    "{name}"
                );
                assert_eq!(
                    state.fixture_value(),
                    TopState::default().fixture_value(),
                    "{name}"
                );
                assert_eq!(state.malformed_events, 1, "{name}");
            }
        }
    }
}

#[test]
fn malformed_cases_each_have_a_same_route_valid_twin() {
    let twins = [
        serde_json::json!({"tract":"other","event":"status"}),
        serde_json::json!({"tract":"supervisor","event":"status","services":[],"crashed":[],"queues":{}}),
        serde_json::json!({"tract":"supervisor","event":"restarting","service":"ok"}),
        serde_json::json!({"tract":"supervisor","event":"started","service":"ok"}),
        serde_json::json!({"tract":"supervisor","event":"stopped","service":"ok"}),
        serde_json::json!({"tract":"supervisor","event":"queue","command":"x","queued":1}),
        serde_json::json!({"tract":"supervisor","event":"queue","command":"x","queued":1}),
        serde_json::json!({"tract":"logs","event":"exec","name":"n","ref":"r","pid":1}),
        serde_json::json!({"tract":"logs","event":"line","ref":"r","name":"n","pid":1,"stream":"stdout","line":"x"}),
        serde_json::json!({"tract":"observe","event":"status","mode":"idle"}),
        serde_json::json!({"tract":"observe","event":"observed","day":"d","segment":"s","duration":1}),
        serde_json::json!({"tract":"think","event":"completed","success":1,"failed":0,"duration_ms":1,"failed_names":[]}),
    ];
    for value in twins {
        let mut state = TopState::default();
        let result = reduce_envelope(
            &mut state,
            &envelope(&value),
            &ReductionSample::fixture(0.0, "x"),
            &mut Observer,
        );
        if value["tract"] == "other" {
            assert_eq!(result, ReductionDisposition::Ignored);
        } else {
            assert!(matches!(result, ReductionDisposition::Applied(_)));
        }
    }
}

#[test]
fn identity_and_order_twins_preserve_distinct_refs_and_service_order() {
    let mut state = TopState::default();
    let mut observer = Observer;
    for value in [
        serde_json::json!({"tract":"supervisor","event":"status","services":[{"name":"svc-10","ref":"r10","pid":10,"uptime_seconds":0},{"name":"svc-2","ref":"r2","pid":2,"uptime_seconds":0}],"crashed":[],"queues":{}}),
        serde_json::json!({"tract":"logs","event":"exec","ref":"a","name":"same","pid":3}),
        serde_json::json!({"tract":"logs","event":"exec","ref":"b","name":"same","pid":4}),
    ] {
        let result = reduce_envelope(
            &mut state,
            &envelope(&value),
            &ReductionSample::fixture(0.0, "x"),
            &mut observer,
        );
        assert!(matches!(result, ReductionDisposition::Applied(_)));
    }
    assert_eq!(state.services[0]["name"], "svc-10");
    assert_eq!(state.services[1]["name"], "svc-2");
    assert!(state.running_tasks.contains_key("a") && state.running_tasks.contains_key("b"));
}

#[test]
fn supervisor_status_preserves_crash_phase_for_rendering() {
    let mut state = TopState::default();
    let mut observer = Observer;
    let result = reduce_envelope(
        &mut state,
        &envelope(&serde_json::json!({
            "tract":"supervisor",
            "event":"status",
            "services":[],
            "crashed":[{"name":"convey","restart_attempts":5,"phase":"backoff"}],
            "queues":{}
        })),
        &ReductionSample::fixture(0.0, "x"),
        &mut observer,
    );
    assert!(matches!(result, ReductionDisposition::Applied(_)));
    assert_eq!(state.crashed[0]["phase"], "backoff");
}

#[test]
fn new_connection_generation_invalidates_stale_supervisor_state_until_status() {
    let mut state = TopState {
        services: vec![serde_json::json!({"name":"stale", "pid":1})],
        continuity: solstone_core_top::DomainContinuity {
            generation: 1,
            ..solstone_core_top::DomainContinuity::default()
        },
        ..TopState::default()
    };
    apply_receive_event(
        &mut state,
        &CallosumReceiveEvent::Continuity {
            generation: 2,
            epoch: 2,
            phase: CallosumConnectionPhase::Gapped {
                reason: CallosumGapReason::Disconnected,
                dropped_count: 1,
            },
        },
        &ReductionSample::fixture(0.0, "x"),
        &mut Observer,
    );
    assert!(state.services.is_empty());
    assert!(state.continuity.supervisor.is_incomplete());
}

#[test]
fn cleanup_refreshes_live_task_metrics_on_every_cycle() {
    struct SequenceObserver(VecDeque<ProcessSample>);
    impl ProcessObserver for SequenceObserver {
        fn sample(&mut self, _: u32, _: f64) -> ProcessSample {
            self.0.pop_front().expect("one sample per cleanup cycle")
        }
    }

    let mut state = TopState {
        running_tasks: [(
            "task".into(),
            serde_json::json!({"ref":"task", "name":"backup", "pid":55}),
        )]
        .into(),
        task_started_at: [("task".into(), 0.0)].into(),
        ..TopState::default()
    };
    let mut observer = SequenceObserver(VecDeque::from([
        ProcessSample::Live {
            identity: ProcessIdentity {
                pid: 55,
                birth: ProcessBirth::LinuxStartTicks(1),
            },
            rss_bytes: 11 * 1_048_576,
            cpu_percent: 12.0,
        },
        ProcessSample::Live {
            identity: ProcessIdentity {
                pid: 55,
                birth: ProcessBirth::LinuxStartTicks(1),
            },
            rss_bytes: 47 * 1_048_576,
            cpu_percent: 73.0,
        },
    ]));
    cleanup_processes(
        &mut state,
        &ReductionSample::fixture(5.0, "x"),
        &mut observer,
    );
    cleanup_processes(
        &mut state,
        &ReductionSample::fixture(10.0, "x"),
        &mut observer,
    );

    assert_eq!(state.memory_cache.get(&55), Some(&(47 * 1_048_576)));
    assert_eq!(state.cpu_cache.get(&55), Some(&73.0));
    let rendered = render_frame(
        &state,
        FrameSample {
            wall_seconds: 10.0,
            monotonic_seconds: 10.0,
        },
        120,
        &PlainTopStyle,
    );
    assert!(rendered.contains("     47     73"));
}

#[test]
fn domain_gaps_render_then_clear_on_fresh_domain_events() {
    let mut state = TopState {
        continuity: solstone_core_top::DomainContinuity {
            generation: 1,
            ..solstone_core_top::DomainContinuity::default()
        },
        ..TopState::default()
    };
    let mut observer = Observer;
    apply_receive_event(
        &mut state,
        &CallosumReceiveEvent::Continuity {
            generation: 2,
            epoch: 2,
            phase: CallosumConnectionPhase::Gapped {
                reason: CallosumGapReason::Disconnected,
                dropped_count: 1,
            },
        },
        &ReductionSample::fixture(0.0, "x"),
        &mut observer,
    );
    assert!(
        state.continuity.tasks.is_incomplete()
            && state.continuity.observe.is_incomplete()
            && state.continuity.think.is_incomplete()
    );
    let rendered = render_frame(&state, FrameSample::default(), 120, &PlainTopStyle);
    assert_eq!(rendered.matches("(reconnecting)").count(), 4);

    apply_receive_event(
        &mut state,
        &CallosumReceiveEvent::Continuity {
            generation: 2,
            epoch: 2,
            phase: CallosumConnectionPhase::Connected,
        },
        &ReductionSample::fixture(1.0, "x"),
        &mut observer,
    );
    for value in [
        serde_json::json!({"tract":"supervisor","event":"status","services":[],"crashed":[],"queues":{}}),
        serde_json::json!({"tract":"logs","event":"exec","ref":"task","name":"backup","pid":3}),
        serde_json::json!({"tract":"observe","event":"status","mode":"idle"}),
        serde_json::json!({"tract":"think","event":"started"}),
    ] {
        apply_receive_event(
            &mut state,
            &CallosumReceiveEvent::Envelope {
                generation: 2,
                epoch: 2,
                envelope: envelope(&value),
            },
            &ReductionSample::fixture(1.0, "x"),
            &mut observer,
        );
    }
    assert!(!state.continuity.supervisor.is_incomplete());
    assert!(
        state.continuity.tasks.is_incomplete()
            && state.continuity.observe.is_incomplete()
            && state.continuity.think.is_incomplete()
    );
    let rendered = render_frame(&state, FrameSample::default(), 120, &PlainTopStyle);
    assert_eq!(rendered.matches("(reconnecting)").count(), 3);
}

fn refreshes_brain(disposition: &ReductionDisposition) -> bool {
    matches!(disposition, ReductionDisposition::Applied(effects) if effects.refresh_brain)
}

#[test]
fn native_think_cli_producer_shapes_reduce_and_render_cleanly() {
    let sample = ReductionSample::fixture(100.0, "2026-12-26T12:00:00");
    let mut observer = Observer;

    let cases: Vec<(&str, Option<Value>, Value, Option<&str>)> = vec![
        (
            "daily",
            Some(serde_json::json!({
                "tract": "think",
                "event": "started",
                "ts": 1_766_750_000_000_i64,
                "mode": "daily",
                "day": "2026-12-26",
                "agents_total": 3,
                "agents_completed": 0
            })),
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_000_000_i64,
                "mode": "daily",
                "day": "2026-12-26",
                "success": 3,
                "failed": 0
            }),
            None,
        ),
        (
            "weekly",
            Some(serde_json::json!({
                "tract": "think",
                "event": "started",
                "ts": 1_766_750_001_000_i64,
                "mode": "weekly",
                "day": "2026-12-26",
                "agents_total": 2,
                "agents_completed": 0
            })),
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_001_000_i64,
                "mode": "weekly",
                "day": "2026-12-26",
                "success": 2,
                "failed": 0
            }),
            None,
        ),
        (
            "cadence",
            Some(serde_json::json!({
                "tract": "think",
                "event": "started",
                "ts": 1_766_750_002_000_i64,
                "mode": "cadence",
                "day": "2026-12-26",
                "agents_total": 1,
                "agents_completed": 0
            })),
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_002_000_i64,
                "mode": "cadence",
                "day": "2026-12-26",
                "success": 1,
                "failed": 0
            }),
            None,
        ),
        (
            "segment-density-idle",
            Some(serde_json::json!({
                "tract": "think",
                "event": "started",
                "ts": 1_766_750_003_000_i64,
                "mode": "segment",
                "day": "2026-12-26",
                "segment": "090000_300",
                "count": 1,
                "groups": 1
            })),
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_003_000_i64,
                "mode": "segment",
                "day": "2026-12-26",
                "segment": "090000_300",
                "success": 0,
                "failed": 0,
                "density": "idle"
            }),
            None,
        ),
        (
            "segment-complete-with-failure",
            Some(serde_json::json!({
                "tract": "think",
                "event": "started",
                "ts": 1_766_750_004_000_i64,
                "mode": "segment",
                "day": "2026-12-26",
                "segment": "090500_300",
                "stream": "default",
                "count": 1,
                "groups": 1
            })),
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_004_000_i64,
                "mode": "segment",
                "day": "2026-12-26",
                "segment": "090500_300",
                "stream": "default",
                "success": 2,
                "failed": 1,
                "failed_names": ["sense (timeout: /tmp/raw-error.log)"],
                "nonblocking_failed": 1,
                "nonblocking_failed_names": ["hint"]
            }),
            Some("sense"),
        ),
        (
            "segment-strava-standalone",
            None,
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_005_000_i64,
                "mode": "segment",
                "day": "2026-12-26",
                "segment": "091000_300",
                "stream": "import.strava",
                "success": 0,
                "failed": 0,
                "failed_names": []
            }),
            None,
        ),
        (
            "activity",
            Some(serde_json::json!({
                "tract": "think",
                "event": "started",
                "ts": 1_766_750_006_000_i64,
                "mode": "activity",
                "day": "2026-12-26",
                "activity": "act-1",
                "facet": "work",
                "count": 2,
                "groups": 1,
                "agents_total": 2,
                "agents_completed": 0
            })),
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_006_000_i64,
                "mode": "activity",
                "day": "2026-12-26",
                "activity": "act-1",
                "facet": "work",
                "success": 2,
                "failed": 0,
                "duration_ms": 0
            }),
            None,
        ),
        (
            "flush",
            Some(serde_json::json!({
                "tract": "think",
                "event": "started",
                "ts": 1_766_750_007_000_i64,
                "mode": "flush",
                "day": "2026-12-26",
                "segment": "091500_300",
                "count": 1,
                "groups": 1,
                "agents_total": 1,
                "agents_completed": 0
            })),
            serde_json::json!({
                "tract": "think",
                "event": "completed",
                "ts": 1_766_750_007_000_i64,
                "mode": "flush",
                "day": "2026-12-26",
                "segment": "091500_300",
                "success": 1,
                "failed": 0,
                "duration_ms": 0
            }),
            None,
        ),
    ];

    for (label, started, completed, expected_name) in cases {
        let mut state = TopState::default();
        if let Some(start_value) = started {
            let start_result =
                reduce_envelope(&mut state, &envelope(&start_value), &sample, &mut observer);
            assert!(
                matches!(start_result, ReductionDisposition::Applied(_)),
                "{label}"
            );
            assert!(state.think_running, "{label}");
        }
        let end_result = reduce_envelope(&mut state, &envelope(&completed), &sample, &mut observer);
        assert!(
            matches!(end_result, ReductionDisposition::Applied(_)),
            "{label}"
        );
        assert!(refreshes_brain(&end_result), "{label}");
        assert_eq!(state.malformed_events, 0, "{label}");
        assert!(!state.think_running, "{label}");
        assert_eq!(
            state.fixture_value().as_object().unwrap().len(),
            20,
            "{label}"
        );

        let rendered = render_frame(&state, FrameSample::default(), 120, &PlainTopStyle);
        let think_line = rendered
            .lines()
            .skip_while(|line| !line.contains("<BOLD>Think<NORMAL>"))
            .nth(1)
            .expect("think body line");
        assert!(
            !think_line.contains("(waiting for status)"),
            "{label}: {think_line:?}"
        );
        assert!(!think_line.contains("(0s)"), "{label}: {think_line:?}");
        assert!(
            !think_line.contains("/tmp/raw-error.log"),
            "{label}: {think_line:?}"
        );
        if let Some(name) = expected_name {
            assert!(
                think_line.contains(&format!(" — {name}")),
                "{label}: {think_line:?}"
            );
        } else {
            assert!(!think_line.contains(" — "), "{label}: {think_line:?}");
        }
    }
}

#[test]
fn think_tracking_guards_overlaps_orphans_late_reordered_duplicate_and_bounds() {
    let sample = ReductionSample::fixture(100.0, "2026-12-26T12:00:00");
    let mut observer = Observer;

    let started = |mode: &str, seg: Option<&str>, ts: Option<i64>| {
        let mut obj = serde_json::json!({
            "tract": "think",
            "event": "started",
            "mode": mode,
            "day": "2026-12-26",
        });
        if let Some(segment) = seg {
            obj["segment"] = serde_json::json!(segment);
        }
        if let Some(ts) = ts {
            obj["ts"] = serde_json::json!(ts);
        }
        envelope(&obj)
    };
    let completed = |mode: &str, seg: Option<&str>, ts: Option<i64>, ok: u64, fail: u64| {
        let mut obj = serde_json::json!({
            "tract": "think",
            "event": "completed",
            "mode": mode,
            "day": "2026-12-26",
            "success": ok,
            "failed": fail,
        });
        if let Some(segment) = seg {
            obj["segment"] = serde_json::json!(segment);
        }
        if let Some(ts) = ts {
            obj["ts"] = serde_json::json!(ts);
        }
        envelope(&obj)
    };

    // 1. Orphaned started (routing_pending / held_aside) self-heals on next normal run.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("segment", Some("090000_300"), Some(1_000)),
        &sample,
        &mut observer,
    );
    assert!(state.think_running);
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(2_000)),
        &sample,
        &mut observer,
    );
    let r = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(2_000), 4, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r));
    assert!(!state.think_running);
    assert_eq!(state.think_last_completed["success"], serde_json::json!(4));

    // 2. Monotonic completed.ts > started.ts clears active run.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(1_000)),
        &sample,
        &mut observer,
    );
    let r = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(1_500), 2, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r));
    assert!(!state.think_running);
    assert!(state.think_status.is_empty());

    // 3. Overlap: older run finishes while newer run is active -> newer stays running with status.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("segment", Some("090000_300"), Some(1_000)),
        &sample,
        &mut observer,
    );
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(2_000)),
        &sample,
        &mut observer,
    );
    reduce_envelope(
        &mut state,
        &envelope(
            &serde_json::json!({"tract":"think","event":"status","mode":"daily","agents_total":3,"agents_completed":1}),
        ),
        &sample,
        &mut observer,
    );
    let r_old = reduce_envelope(
        &mut state,
        &completed("segment", Some("090000_300"), Some(1_000), 1, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_old));
    assert!(state.think_running);
    assert_eq!(state.think_status["agents_completed"], serde_json::json!(1));
    let r_new = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(2_000), 3, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_new));
    assert!(!state.think_running);
    assert!(state.think_status.is_empty());
    assert_eq!(state.think_last_completed["success"], serde_json::json!(3));

    // 4. Long run (started at 1000) overlapped by fast run (started & finished at 2000)
    //    must still commit its own completion when it finishes later.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(1_000)),
        &sample,
        &mut observer,
    );
    reduce_envelope(
        &mut state,
        &started("cadence", None, Some(2_000)),
        &sample,
        &mut observer,
    );
    reduce_envelope(
        &mut state,
        &completed("cadence", None, Some(2_000), 0, 0),
        &sample,
        &mut observer,
    );
    let r_daily = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(1_000), 12, 2),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_daily));
    assert_eq!(state.think_last_completed["success"], serde_json::json!(12));
    assert_eq!(state.think_last_completed["failed"], serde_json::json!(2));
    let r_dup = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(1_000), 12, 2),
        &sample,
        &mut observer,
    );
    assert!(matches!(r_dup, ReductionDisposition::Applied(_)));
    assert!(!refreshes_brain(&r_dup));

    // 5. Shared-timestamp repair batch finishing in reverse start order.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("segment", Some("090000_300"), Some(5_000)),
        &sample,
        &mut observer,
    );
    reduce_envelope(
        &mut state,
        &started("segment", Some("090500_300"), Some(5_000)),
        &sample,
        &mut observer,
    );
    let r2 = reduce_envelope(
        &mut state,
        &completed("segment", Some("090500_300"), Some(5_000), 1, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r2));
    let r1 = reduce_envelope(
        &mut state,
        &completed("segment", Some("090000_300"), Some(5_000), 3, 1),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r1));
    assert_eq!(state.think_last_completed["success"], serde_json::json!(3));
    assert_eq!(state.think_last_completed["failed"], serde_json::json!(1));

    // 6. Duplicate density_idle finishes: paired, before running B, after completed B, standalone.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("segment", Some("100000_300"), Some(1_000)),
        &sample,
        &mut observer,
    );
    let r_first = reduce_envelope(
        &mut state,
        &completed("segment", Some("100000_300"), Some(1_000), 0, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_first));
    let snapshot = state.clone();
    let r_second = reduce_envelope(
        &mut state,
        &completed("segment", Some("100000_300"), Some(1_000), 0, 0),
        &sample,
        &mut observer,
    );
    assert!(matches!(r_second, ReductionDisposition::Applied(_)));
    assert!(!refreshes_brain(&r_second));
    assert_eq!(state, snapshot);

    // Interleaved with running B: duplicate A does not clear B.
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(2_000)),
        &sample,
        &mut observer,
    );
    let r_dup_during_b = reduce_envelope(
        &mut state,
        &completed("segment", Some("100000_300"), Some(1_000), 0, 0),
        &sample,
        &mut observer,
    );
    assert!(!refreshes_brain(&r_dup_during_b));
    assert!(state.think_running);

    // Interleaved with completed B: duplicate A does not overwrite B.
    reduce_envelope(
        &mut state,
        &completed("daily", None, Some(2_000), 9, 1),
        &sample,
        &mut observer,
    );
    let r_dup_after_b = reduce_envelope(
        &mut state,
        &completed("segment", Some("100000_300"), Some(1_000), 0, 0),
        &sample,
        &mut observer,
    );
    assert!(!refreshes_brain(&r_dup_after_b));
    assert_eq!(state.think_last_completed["success"], serde_json::json!(9));
    assert_eq!(state.think_last_completed["failed"], serde_json::json!(1));

    // Standalone density_idle (mid-run attach without prior started) still dedupes #2.
    let mut standalone = TopState::default();
    let r_s1 = reduce_envelope(
        &mut standalone,
        &completed("segment", Some("101000_300"), Some(3_000), 0, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_s1));
    let r_s2 = reduce_envelope(
        &mut standalone,
        &completed("segment", Some("101000_300"), Some(3_000), 0, 0),
        &sample,
        &mut observer,
    );
    assert!(!refreshes_brain(&r_s2));
    assert_eq!(standalone.malformed_events, 0);

    // 7. Per-scope late finishes and unidentified legacy overlap.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(1_000)),
        &sample,
        &mut observer,
    );
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(2_000)),
        &sample,
        &mut observer,
    );
    let r_late_active = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(1_000), 1, 0),
        &sample,
        &mut observer,
    );
    assert!(!refreshes_brain(&r_late_active));
    assert!(state.think_running);
    assert!(state.think_last_completed.is_empty());
    let r_cur = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(2_000), 5, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_cur));
    assert!(!state.think_running);
    let r_late_done = reduce_envelope(
        &mut state,
        &completed("daily", None, Some(1_000), 1, 0),
        &sample,
        &mut observer,
    );
    assert!(!refreshes_brain(&r_late_done));
    assert_eq!(state.think_last_completed["success"], serde_json::json!(5));

    // Unidentified legacy completed does not clear an active identifiable run.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &started("daily", None, Some(2_000)),
        &sample,
        &mut observer,
    );
    let r_legacy = reduce_envelope(
        &mut state,
        &envelope(
            &serde_json::json!({"tract":"think","event":"completed","success":1,"failed":0,"duration_ms":1000,"failed_names":[]}),
        ),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_legacy));
    assert!(state.think_running);

    // 8. Reordered same-ts started after completed is a stale no-op; retry with newer ts works.
    let mut state = TopState::default();
    reduce_envelope(
        &mut state,
        &completed("cadence", None, Some(1_000), 0, 0),
        &sample,
        &mut observer,
    );
    let before = state.clone();
    let r_reordered = reduce_envelope(
        &mut state,
        &started("cadence", None, Some(1_000)),
        &sample,
        &mut observer,
    );
    assert!(matches!(r_reordered, ReductionDisposition::Applied(_)));
    assert!(!refreshes_brain(&r_reordered));
    assert_eq!(state, before);
    assert!(!state.think_running);

    // Stale older started while newer is active is also a no-op.
    reduce_envelope(
        &mut state,
        &started("cadence", None, Some(2_000)),
        &sample,
        &mut observer,
    );
    assert!(state.think_running);
    reduce_envelope(
        &mut state,
        &envelope(
            &serde_json::json!({"tract":"think","event":"status","mode":"cadence","agents_total":2,"agents_completed":1}),
        ),
        &sample,
        &mut observer,
    );
    reduce_envelope(
        &mut state,
        &started("cadence", None, Some(1_500)),
        &sample,
        &mut observer,
    );
    assert_eq!(state.think_status["agents_completed"], serde_json::json!(1));
    let r_retry = reduce_envelope(
        &mut state,
        &completed("cadence", None, Some(2_000), 2, 0),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&r_retry));
    assert!(!state.think_running);
    assert_eq!(state.think_last_completed["success"], serde_json::json!(2));

    // ts: None same-scope retry works.
    let mut none_ts = TopState::default();
    reduce_envelope(
        &mut none_ts,
        &started("cadence", None, None),
        &sample,
        &mut observer,
    );
    assert!(refreshes_brain(&reduce_envelope(
        &mut none_ts,
        &completed("cadence", None, None, 1, 0),
        &sample,
        &mut observer
    )));
    reduce_envelope(
        &mut none_ts,
        &started("cadence", None, None),
        &sample,
        &mut observer,
    );
    assert!(none_ts.think_running);
    assert!(refreshes_brain(&reduce_envelope(
        &mut none_ts,
        &completed("cadence", None, None, 2, 0),
        &sample,
        &mut observer
    )));
    assert!(!none_ts.think_running);
    assert_eq!(
        none_ts.think_last_completed["success"],
        serde_json::json!(2)
    );

    // 9. Bounded tracking map eviction (>256 distinct scopes) and Gapped reset.
    let mut bounded = TopState::default();
    for i in 0..300_usize {
        let seg = format!("{i:06}_300");
        let r = reduce_envelope(
            &mut bounded,
            &completed("segment", Some(&seg), Some(10_000 + i as i64), 1, 0),
            &sample,
            &mut observer,
        );
        assert!(refreshes_brain(&r));
    }
    assert_eq!(bounded.think_tracking.completed_len(), 256);
    // Most recent scope is still deduped.
    let r_recent_dup = reduce_envelope(
        &mut bounded,
        &completed("segment", Some("000299_300"), Some(10_299), 1, 0),
        &sample,
        &mut observer,
    );
    assert!(!refreshes_brain(&r_recent_dup));

    // Gapped clears think_tracking completely.
    apply_receive_event(
        &mut bounded,
        &CallosumReceiveEvent::Continuity {
            generation: 1,
            epoch: 2,
            phase: CallosumConnectionPhase::Gapped {
                reason: CallosumGapReason::Disconnected,
                dropped_count: 1,
            },
        },
        &sample,
        &mut observer,
    );
    assert_eq!(bounded.think_tracking.completed_len(), 0);
    assert!(!bounded.think_running);
    assert!(bounded.think_last_completed.is_empty());
}
