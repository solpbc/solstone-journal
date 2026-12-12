// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

mod support;

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

const POISON_INTERPRETER: &str = r#"#!/bin/sh
printf '%s\n' "$0" > "$POISON_MARKER"
exit 97
"#;

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "solstone-core-journal-doctor-cutover-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temporary directory");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct Harness {
    _temp: TempDir,
    binary: PathBuf,
    home: PathBuf,
    journal: PathBuf,
    poison_marker: PathBuf,
}

impl Harness {
    fn new() -> Self {
        let temp = TempDir::new();
        let bin = temp.path.join("bin");
        fs::create_dir(&bin).expect("create binary directory");

        let binary = bin.join("solstone-core-journal");
        fs::copy(env!("CARGO_BIN_EXE_solstone-core-journal"), &binary)
            .expect("copy native journal binary");
        make_executable(&binary);

        let core = bin.join("solstone-core");
        fs::copy(support::core_binary(), &core).expect("copy native core binary");
        make_executable(&core);

        for interpreter in ["python", "python3", "pytest", "uv", "ruff"] {
            let path = bin.join(interpreter);
            fs::write(&path, POISON_INTERPRETER).expect("write poison interpreter");
            make_executable(&path);
        }

        let journal = temp.path.join("journal");
        fs::create_dir(&journal).expect("create journal");
        Self {
            home: temp.path.join("home"),
            poison_marker: temp.path.join("python-invoked.txt"),
            _temp: temp,
            binary,
            journal,
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        let _ = fs::remove_file(&self.poison_marker);
        Command::new(&self.binary)
            .args(args)
            .env("POISON_MARKER", &self.poison_marker)
            .env("HOME", &self.home)
            .env("SOLSTONE_JOURNAL", &self.journal)
            .env("PATH", self.binary.parent().expect("binary parent"))
            .env_remove("SOL_SKIP_SUPERVISOR_CHECK")
            .env_remove("SOL_SUPERVISOR_SPAWNED")
            .output()
            .expect("run native journal process")
    }

    fn assert_python_was_not_invoked(&self) {
        assert!(
            !self.poison_marker.exists(),
            "native dispatch invoked a poisoned Python interpreter"
        );
    }
}

fn make_executable(path: &Path) {
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make executable");
}

#[test]
fn doctor_batteries_run_natively_without_pinning_host_verdicts() {
    let harness = Harness::new();

    for args in [["doctor"].as_slice(), ["doctor", "--readiness"].as_slice()] {
        let output = harness.run(args);
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("doctor:"),
            "missing doctor summary for {args:?}: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        harness.assert_python_was_not_invoked();
    }

    for args in [
        ["doctor", "--json"].as_slice(),
        ["doctor", "--readiness", "--json"].as_slice(),
    ] {
        let output = harness.run(args);
        let value: Value = serde_json::from_slice(&output.stdout).expect("doctor JSON output");
        assert!(value["checks"].is_array(), "missing checks for {args:?}");
        assert!(value["summary"].is_object(), "missing summary for {args:?}");
        harness.assert_python_was_not_invoked();
    }

    for args in [
        ["doctor", "--jsonl"].as_slice(),
        ["doctor", "--readiness", "--jsonl"].as_slice(),
    ] {
        let output = harness.run(args);
        harness.assert_python_was_not_invoked();
        let events = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("doctor JSONL event"))
            .collect::<Vec<_>>();
        assert_eq!(events.first().unwrap()["event"], "doctor.started");
        assert_eq!(events.last().unwrap()["event"], "doctor.completed");
        let checks = events
            .iter()
            .filter(|event| event["event"] == "check.completed")
            .collect::<Vec<_>>();
        assert!(!checks.is_empty(), "missing check event for {args:?}");

        let stderr = String::from_utf8_lossy(&output.stderr);
        let prefix = solstone_core_setup::steps::DOCTOR_PROGRESS_PREFIX;
        if args.contains(&"--readiness") {
            for check in checks {
                let name = check["name"].as_str().expect("check name");
                assert!(
                    stderr.lines().any(|line| line
                        .strip_prefix(prefix)
                        .is_some_and(|rest| rest.ends_with(&format!(" checking {name}")))),
                    "no progress line for {name}: {stderr}"
                );
            }
        } else {
            assert!(!stderr.contains(prefix), "only readiness reports progress");
        }
    }
}

#[test]
fn doctor_help_and_usage_match_the_owner_facing_grammar_without_python() {
    let harness = Harness::new();
    for args in [["doctor", "--help"].as_slice(), ["doctor", "-h"].as_slice()] {
        let output = harness.run(args);
        assert_eq!(output.status.code(), Some(0), "{args:?}");
        let help = std::str::from_utf8(&output.stdout).unwrap();
        assert!(help.contains("solstone journal doctor"));
        for flag in [
            "-h",
            "--help",
            "--verbose",
            "--json",
            "--jsonl",
            "--port",
            "--readiness",
        ] {
            assert!(
                help.split_ascii_whitespace()
                    .any(|word| word.trim_end_matches(',') == flag),
                "missing {flag}: {help}"
            );
        }
        assert!(output.stderr.is_empty());
        harness.assert_python_was_not_invoked();
    }

    let output = harness.run(&["doctor", "--nonsense"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("solstone journal doctor"));
    harness.assert_python_was_not_invoked();
}
