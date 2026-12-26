// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be available")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "solstone-core-doctor-cli-{name}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temporary test directory");
        Self { path }
    }

    fn journal(&self, name: &str) -> PathBuf {
        let path = self.path.join(name);
        fs::create_dir(&path).expect("create temporary journal");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

const OWNER_PREFIX: &str = "your settings file at ";
const CORRUPT_FIX: &str = "repair or restore config/journal.json from a backup";
const STT_CHECKS: [&str; 2] = ["default_stt_ready", "parakeet_cpp_stt_ready"];

fn write_config(journal: &Path, contents: &str) {
    let config = journal.join("config");
    fs::create_dir_all(&config).expect("create journal config directory");
    fs::write(config.join("journal.json"), contents).expect("write journal config");
}

fn write_symlink_loop_config(journal: &Path) {
    let config = journal.join("config");
    fs::create_dir_all(&config).expect("create journal config directory");
    symlink("b", config.join("a")).expect("create first config symlink");
    symlink("a", config.join("b")).expect("create second config symlink");
    symlink("a", config.join("journal.json")).expect("create looping journal config");
}

fn doctor_stt_checks(journal: &Path) -> Vec<Value> {
    let output = Command::new(env!("CARGO_BIN_EXE_solstone-core"))
        .args(["doctor", "--jsonl"])
        .env("SOLSTONE_JOURNAL", journal)
        .env("HOME", journal)
        .output()
        .expect("solstone-core doctor --jsonl runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let records: Vec<Value> = stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("doctor JSONL line"))
        .collect();
    assert!(
        records
            .iter()
            .any(|record| record["event"] == "doctor.completed"),
        "doctor must emit completion JSONL\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr),
    );
    STT_CHECKS
        .iter()
        .map(|name| {
            records
                .iter()
                .find(|record| record["event"] == "check.completed" && record["name"] == *name)
                .cloned()
                .unwrap_or_else(|| panic!("missing doctor check {name}"))
        })
        .collect()
}

fn carries_corrupt_signature(check: &Value) -> bool {
    check["detail"]
        .as_str()
        .is_some_and(|detail| detail.starts_with(OWNER_PREFIX))
        && check["fix"] == CORRUPT_FIX
}

#[test]
fn doctor_jsonl_reports_corrupt_config_only_through_stt_readiness_checks() {
    let temp = TempDir::new("stt");
    let malformed = temp.journal("malformed");
    let looped = temp.journal("looped");
    let missing = temp.journal("missing");
    let valid = temp.journal("valid");
    write_config(&malformed, "{bad json");
    write_symlink_loop_config(&looped);
    write_config(
        &valid,
        r#"{"setup": {"completed_at": 1}, "transcribe": {"backend": "other"}}"#,
    );

    for journal in [&malformed, &looped] {
        let checks = doctor_stt_checks(journal);
        for check in checks {
            assert_eq!(check["status"], "failed", "{check}");
            assert!(
                check["detail"]
                    .as_str()
                    .expect("detail is a string")
                    .starts_with(OWNER_PREFIX),
                "{check}"
            );
            assert_eq!(check["fix"], CORRUPT_FIX, "{check}");
            assert!(check["execution_error"].is_null(), "{check}");
        }
    }

    for journal in [&missing, &valid] {
        let checks = doctor_stt_checks(journal);
        for check in checks {
            assert!(
                !carries_corrupt_signature(&check),
                "unexpected corrupt-config signature: {check}"
            );
        }
    }
}

#[test]
fn doctor_text_json_and_jsonl_preserve_full_and_readiness_shapes_and_bindings() {
    const EXPECTED_FULL_NAMES: &[&str] = &[
        "storage_privacy",
        "backup_status",
        "disk_space",
        "journal_disk_space",
        "config_dir_readable",
        "journal_dir_writable",
        "supervisor_conflict",
        "service_identity",
        "service_running",
        "journal_sync",
        "journal_caught_up",
        "journal_sources_readable",
        "task_pace",
        "sense_dispatch",
        "brain",
        "capture_health",
        "client_binding",
        "client_delivery_stall",
        "client_ingest_health",
        "device_day_listing",
        "facet_routing",
        "client_transport_refusal",
        "orphan_segment_pdf",
        "launchd_stale_plist",
        "default_stt_ready",
        "parakeet_cpp_stt_ready",
        "speakers_analyze_installation",
        "vad_runtime_ready",
        "skill_state",
        "unretryable_transcribe_input",
        "journal_durability",
        "search_index",
        "task_queue_holds",
    ];
    const EXPECTED_READINESS_NAMES: &[&str] = &[
        "local_bin_solstone_reachable",
        "disk_space",
        "journal_dir_writable",
        "default_stt_ready",
        "parakeet_cpp_stt_ready",
        "speakers_analyze_installation",
        "vad_runtime_ready",
    ];

    let temp = TempDir::new("shapes");
    let home = temp.journal("home");
    let absent_journal = temp.path.join("absent-journal");
    let run_cli = |args: &[&str], journal: &Path| {
        let output = Command::new(env!("CARGO_BIN_EXE_solstone-core"))
            .args(args)
            .env("SOLSTONE_JOURNAL", journal)
            .env("HOME", &home)
            .output()
            .expect("solstone-core doctor runs");
        String::from_utf8(output.stdout).expect("doctor stdout is UTF-8")
    };

    // Absent journal: full skips journal_dir_writable and journal_disk_space,
    // while --readiness tests the parent directory for journal_dir_writable
    // and omits journal_disk_space entirely.
    let full_json: Value = serde_json::from_str(&run_cli(&["doctor", "--json"], &absent_journal))
        .expect("full doctor JSON");
    let full_checks = full_json["checks"].as_array().expect("full checks array");
    let full_names: Vec<&str> = full_checks
        .iter()
        .map(|row| row["name"].as_str().expect("check name"))
        .collect();
    assert_eq!(full_names, EXPECTED_FULL_NAMES);
    assert!(full_json["summary"].is_object());
    let full_writable = full_checks
        .iter()
        .find(|row| row["name"] == "journal_dir_writable")
        .expect("full journal_dir_writable");
    assert_eq!(full_writable["status"], "skip");
    let full_jds = full_checks
        .iter()
        .find(|row| row["name"] == "journal_disk_space")
        .expect("full journal_disk_space");
    assert_eq!(full_jds["severity"], "advisory");
    assert_eq!(full_jds["status"], "skip");

    let readiness_json: Value = serde_json::from_str(&run_cli(
        &["doctor", "--readiness", "--json"],
        &absent_journal,
    ))
    .expect("readiness doctor JSON");
    let readiness_checks = readiness_json["checks"]
        .as_array()
        .expect("readiness checks array");
    let readiness_names: Vec<&str> = readiness_checks
        .iter()
        .map(|row| row["name"].as_str().expect("check name"))
        .collect();
    assert_eq!(readiness_names, EXPECTED_READINESS_NAMES);
    assert!(readiness_json["summary"].is_object());
    let readiness_writable = readiness_checks
        .iter()
        .find(|row| row["name"] == "journal_dir_writable")
        .expect("readiness journal_dir_writable");
    assert_eq!(readiness_writable["status"], "ok");

    // Existing journal: JSONL and --verbose text match the exact same check lists.
    let existing_journal = temp.journal("existing");
    for (args, expected) in [
        (&["doctor", "--jsonl"][..], EXPECTED_FULL_NAMES),
        (
            &["doctor", "--readiness", "--jsonl"][..],
            EXPECTED_READINESS_NAMES,
        ),
    ] {
        let stdout = run_cli(args, &existing_journal);
        let events: Vec<Value> = stdout
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect("doctor JSONL line"))
            .collect();
        assert_eq!(events.first().expect("started")["event"], "doctor.started");
        assert_eq!(
            events.last().expect("completed")["event"],
            "doctor.completed"
        );
        let completed_names: Vec<&str> = events
            .iter()
            .filter(|event| event["event"] == "check.completed")
            .map(|event| event["name"].as_str().expect("event name"))
            .collect();
        assert_eq!(completed_names, expected);
    }

    let full_text = run_cli(&["doctor", "--verbose"], &existing_journal);
    assert!(full_text.contains(" journal_disk_space "));
    let readiness_text = run_cli(&["doctor", "--readiness", "--verbose"], &existing_journal);
    assert!(!readiness_text.contains(" journal_disk_space "));
}
