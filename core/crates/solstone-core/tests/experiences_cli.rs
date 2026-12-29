// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use solstone_core_facets::create_facet;
use tempfile::TempDir;

const BINARY: &str = env!("CARGO_BIN_EXE_solstone-core");

struct PermGuard(PathBuf, u32);

impl PermGuard {
    fn lock(path: PathBuf, restore_mode: u32, is_dir: bool) -> Self {
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let guard = Self(path, restore_mode);
        let denied = if is_dir {
            matches!(fs::read_dir(&guard.0), Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied)
        } else {
            matches!(fs::read(&guard.0), Err(ref e) if e.kind() == std::io::ErrorKind::PermissionDenied)
        };
        assert!(denied, "chmod 000 did not deny {}", guard.0.display());
        guard
    }
}

impl Drop for PermGuard {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(self.1));
    }
}

fn run_list(journal: &Path, args: &[&str], locale: Option<&str>) -> Output {
    let mut cmd = Command::new(BINARY);
    for key in [
        "SOLSTONE_LOCALE",
        "LC_ALL",
        "LC_MESSAGES",
        "LANG",
        "SOL_SUPERVISOR_SPAWNED",
    ] {
        cmd.env_remove(key);
    }
    if let Some(loc) = locale {
        cmd.env("SOLSTONE_LOCALE", loc);
    }
    cmd.args(["experiences", "list", "--journal"])
        .arg(journal)
        .args(args)
        .output()
        .expect("run solstone-core experiences list")
}

fn write_exp(journal: &Path, facet: &str, id: &str, hours: (&str, &str), hidden: bool) -> PathBuf {
    let dir = journal.join("facets").join(facet).join("experiences");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("20261211.jsonl");
    let row = json!({
        "id": id,
        "primary_facet": facet,
        "anchor_day": "20261211",
        "started_at": format!("2026-12-11T{}:00:00Z", hours.0),
        "ended_at": format!("2026-12-11T{}:00:00Z", hours.1),
        "title": id,
        "hidden": hidden,
        "activities": [],
    });
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .unwrap();
    writeln!(f, "{row}").unwrap();
    path
}

fn json_ids(output: &Output) -> Vec<String> {
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let payload: Value = serde_json::from_slice(&output.stdout).unwrap();
    payload["experiences"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap().to_owned())
        .collect()
}

fn assert_failed(output: &Output, expected_token: Option<&str>) {
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr.clone()).unwrap();
    assert!(!stderr.trim().is_empty());
    if let Some(token) = expected_token {
        assert!(
            stderr.contains(token),
            "stderr `{stderr}` missing `{token}`"
        );
    }
}

#[test]
fn experiences_list_process_exits_zero_for_empty_populated_hidden_and_sorted_results() {
    let journal = TempDir::new().unwrap();
    let empty_human = run_list(journal.path(), &["--day", "20261211"], None);
    assert_eq!(empty_human.status.code(), Some(0));
    assert!(empty_human.stderr.is_empty() && !empty_human.stdout.is_empty());
    let empty_json = run_list(journal.path(), &["--day", "20261211", "--json"], None);
    assert_eq!(json_ids(&empty_json), Vec::<String>::new());

    for slug in ["alpha", "beta"] {
        create_facet(journal.path(), slug, slug, "", "", "", None).unwrap();
    }
    write_exp(journal.path(), "beta", "exp_early", ("09", "10"), false);
    write_exp(journal.path(), "alpha", "exp_late", ("14", "15"), false);
    write_exp(journal.path(), "alpha", "exp_hidden", ("11", "12"), true);

    assert_eq!(
        json_ids(&run_list(
            journal.path(),
            &["--day", "20261211", "--json"],
            None
        )),
        vec!["exp_early", "exp_late"]
    );
    assert_eq!(
        json_ids(&run_list(
            journal.path(),
            &["--day", "20261211", "--include-hidden", "--json"],
            None
        )),
        vec!["exp_early", "exp_hidden", "exp_late"]
    );

    let human = run_list(journal.path(), &["--day", "20261211"], None);
    assert_eq!(human.status.code(), Some(0));
    let text = String::from_utf8(human.stdout).unwrap();
    assert!(text.find("exp_early").unwrap() < text.find("exp_late").unwrap());
    assert!(!text.contains("exp_hidden"));
}

#[test]
fn experiences_list_process_fails_closed_on_facets_and_single_facet_errors_and_recovers() {
    let journal = TempDir::new().unwrap();
    for slug in ["alpha", "beta", "gamma"] {
        create_facet(journal.path(), slug, slug, "", "", "", None).unwrap();
    }
    write_exp(journal.path(), "alpha", "exp_a", ("09", "10"), false);
    let beta_file = write_exp(journal.path(), "beta", "exp_b", ("11", "12"), false);
    write_exp(journal.path(), "gamma", "exp_g", ("13", "14"), false);

    {
        let _guard = PermGuard::lock(journal.path().join("facets"), 0o700, true);
        for args in [
            ["--day", "20261211"].as_slice(),
            ["--day", "20261211", "--json"].as_slice(),
            ["--from", "20261210", "--to", "20261212", "--json"].as_slice(),
            ["--day", "20261211", "--facet", "beta", "--json"].as_slice(),
        ] {
            assert_failed(&run_list(journal.path(), args, None), None);
        }
        let de_json = run_list(journal.path(), &["--day", "20261211", "--json"], Some("de"));
        let en_json = run_list(
            journal.path(),
            &["--day", "20261211", "--json"],
            Some("en-US"),
        );
        assert_failed(&de_json, None);
        assert_eq!(de_json.stderr, en_json.stderr);
    }

    {
        let _guard = PermGuard::lock(beta_file, 0o600, false);
        for args in [
            ["--day", "20261211"].as_slice(),
            ["--day", "20261211", "--json"].as_slice(),
            ["--from", "20261210", "--to", "20261212"].as_slice(),
            ["--from", "20261210", "--to", "20261212", "--json"].as_slice(),
        ] {
            assert_failed(&run_list(journal.path(), args, None), Some("beta"));
        }
    }

    assert_eq!(
        json_ids(&run_list(
            journal.path(),
            &["--day", "20261211", "--json"],
            None
        )),
        vec!["exp_a", "exp_b", "exp_g"]
    );
}
