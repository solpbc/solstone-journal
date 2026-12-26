// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::time::Duration;

use solstone_core_system::cap::DefaultCapResolver;
use solstone_core_system::error::WireRequestError;
use solstone_core_system::partition::partition_for;
use solstone_core_system::request::{
    BusTaskRequest, ExecutionRequest, ScheduledArgv, ScheduledRequest, TaskArgv, WireTaskRequest,
};

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn ac5_every_production_argv_round_trips_byte_for_byte() {
    let corpus = [
        words(&[
            "solstone",
            "journal",
            "brain",
            "refresh",
            "--expected-fingerprint",
            "fp",
        ]),
        words(&["solstone", "journal", "think", "-v", "--day", "20260807"]),
        words(&[
            "solstone",
            "journal",
            "think",
            "-v",
            "--day",
            "20260807",
            "--segment",
            "a",
            "--stream",
            "field",
            "--live",
        ]),
        words(&[
            "solstone",
            "journal",
            "think",
            "-v",
            "--day",
            "20260807",
            "--segment",
            "a",
            "--flush",
        ]),
        words(&[
            "solstone",
            "journal",
            "think",
            "--activity",
            "id",
            "--facet",
            "work",
            "--day",
            "20260807",
        ]),
        words(&["solstone", "journal", "heartbeat"]),
        words(&[
            "solstone",
            "journal",
            "brain",
            "renew-prerequisites",
            "--json",
            "--expected-fingerprint",
            "fp",
        ]),
        words(&[
            "solstone",
            "journal",
            "brain",
            "refresh",
            "--json",
            "--expect-active-fingerprint-absent",
        ]),
        words(&[
            "solstone",
            "journal",
            "brain",
            "refresh",
            "--json",
            "--expected-fingerprint",
            "fp",
            "--expected-active-fingerprint",
        ]),
        words(&[
            "solstone", "journal", "importer", "--sync", "plaud", "--save",
        ]),
        words(&[
            "solstone", "journal", "importer", "--sync", "audio", "--save",
        ]),
        words(&[
            "solstone",
            "journal",
            "think",
            "-v",
            "--day",
            "20260801",
            "--from-scratch",
        ]),
        words(&["solstone", "journal", "maintenance", "run", "backup:run"]),
        words(&["solstone", "journal", "maintenance", "run", "backup:verify"]),
        words(&["solstone", "journal", "maintenance", "run", "app:routine"]),
        words(&[
            "solstone",
            "journal",
            "indexer",
            "--rescan-file",
            "/tmp/output.jsonl",
        ]),
        words(&["solstone", "journal", "indexer", "--rescan", "--verbose"]),
        words(&["solstone", "journal", "indexer", "--rescan-full"]),
        words(&[
            "solstone",
            "journal",
            "importer",
            "/tmp/in",
            "123",
            "--facet",
            "work",
            "--setting",
            "home",
            "--source",
            "camera",
            "--force",
        ]),
        words(&["solstone", "journal", "think", "--weekly", "-v"]),
        words(&["solstone", "journal", "think", "--cadence"]),
        words(&["solstone", "journal", "facet-candidates"]),
        words(&["solstone", "journal", "indexer", "--rebuild-edges"]),
    ];
    for cmd in corpus {
        assert_eq!(TaskArgv::from_wire(cmd.clone()).unwrap().as_wire(), cmd);
    }
    let scheduled = words(&["solstone", "call", "timeline", "rollup-day"]);
    assert_eq!(
        ScheduledArgv::from_wire(scheduled.clone())
            .unwrap()
            .as_wire(),
        scheduled
    );
}

#[test]
fn ac6_unknown_ordinary_bus_command_is_lossless_named_variant() {
    let raw = words(&["solstone", "call", "timeline", "rollup-day"]);
    let argv = TaskArgv::from_wire(raw.clone()).unwrap();
    assert!(matches!(argv, TaskArgv::Unknown { .. }));
    assert_eq!(argv.as_wire(), raw);
}

#[test]
fn ac8_partition_resolution_matches_ordered_python_contract() {
    assert_eq!(
        partition_for(&words(&["solstone", "journal", "think"])).as_str(),
        "daily"
    );
    assert_eq!(
        partition_for(&words(&[
            "solstone",
            "journal",
            "think",
            "--segment",
            "x",
            "--flush"
        ]))
        .as_str(),
        "flush"
    );
    assert_eq!(
        partition_for(&words(&[
            "solstone",
            "journal",
            "think",
            "--activity",
            "id",
            "--flush"
        ]))
        .as_str(),
        "activity"
    );
    assert_eq!(
        partition_for(&words(&[
            "solstone",
            "journal",
            "maintenance",
            "run",
            "backup:run"
        ]))
        .as_str(),
        "maintenance:backup:run"
    );
    assert_eq!(
        partition_for(&words(&["solstone", "journal", "maintenance", "status"])).as_str(),
        "maintenance"
    );
    assert_eq!(
        partition_for(&words(&["solstone", "think", "--segment", "x", "--flush"])).as_str(),
        partition_for(&words(&[
            "solstone",
            "journal",
            "think",
            "--segment",
            "x",
            "--flush"
        ]))
        .as_str()
    );
    assert_eq!(
        partition_for(&words(&["/usr/local/bin/tool"])).as_str(),
        "tool"
    );
    assert_eq!(partition_for(&[]).as_str(), "unknown");
}

#[test]
fn a_request_without_a_command_does_not_decode() {
    for cmd in [None, Some(Vec::new())] {
        let wire = WireTaskRequest {
            cmd,
            ..WireTaskRequest::default()
        };
        assert_eq!(
            BusTaskRequest::decode(wire, "ref"),
            Err(WireRequestError::MissingCommand)
        );
    }
}

/// Imports set the flag. Other senders, the brain refresh among them, leave it out.
#[test]
fn a_request_decodes_with_and_without_the_differing_command_flag() {
    for (sent, decoded) in [
        (r#"{"cmd":["solstone","journal","heartbeat"]}"#, false),
        (
            r#"{"cmd":["solstone","journal","heartbeat"],"queue_if_active_cmd_differs":true}"#,
            true,
        ),
    ] {
        let wire: WireTaskRequest = serde_json::from_str(sent).unwrap();
        let request = BusTaskRequest::decode(wire, "ref").unwrap();
        assert_eq!(request.queue_if_active_cmd_differs, decoded);
    }
}

#[test]
fn ac9_cap_resolution_uses_override_or_default() {
    let mut resolver = DefaultCapResolver::new(Duration::from_secs(42));
    let think = partition_for(&words(&["solstone", "journal", "think"]));
    resolver.set_override(think.clone(), Duration::from_secs(7));
    assert_eq!(
        solstone_core_system::cap::CapResolver::cap_for(&resolver, &think),
        Duration::from_secs(7)
    );
    assert_eq!(
        solstone_core_system::cap::CapResolver::cap_for(
            &resolver,
            &partition_for(&words(&["solstone", "journal", "heartbeat"]))
        ),
        Duration::from_secs(42)
    );
    resolver.set_override(
        partition_for(&words(&["solstone", "journal", "think"])),
        Duration::ZERO,
    );
    assert_eq!(
        solstone_core_system::cap::CapResolver::cap_for(
            &resolver,
            &partition_for(&words(&["solstone", "journal", "think"]))
        ),
        Duration::from_secs(42)
    );
}

#[test]
fn ac7_scheduler_construction_is_explicitly_separate_from_bus_decode() {
    let scheduled = ScheduledRequest::new(
        ScheduledArgv::from_wire(words(&["solstone", "call", "timeline", "rollup-day"])).unwrap(),
        "sched:timeline:1",
        "timeline",
    );
    let request = ExecutionRequest::Scheduled(scheduled);
    assert!(matches!(request, ExecutionRequest::Scheduled(_)));
    assert!(
        BusTaskRequest::decode(
            WireTaskRequest {
                cmd: Some(words(&["solstone", "call", "timeline", "rollup-day"])),
                ..WireTaskRequest::default()
            },
            "ref"
        )
        .is_ok()
    );
}
