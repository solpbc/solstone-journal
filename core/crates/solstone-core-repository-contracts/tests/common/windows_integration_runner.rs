// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::Value;
use solstone_core_repository_contracts::ci::cargo_environment::{
    apply_rustup_toolchain_pin, cargo_command, prepend_path_dir,
};
use solstone_core_repository_contracts::ci::load_registry;
use solstone_core_repository_contracts::windows_package::{
    execute_windows_integrations_with_spawner, load_workspace_metadata,
};
use solstone_core_repository_contracts::windows_suite::{
    ProcessTree, SourceBinding, WindowsDisposition, plan_windows, spawn_process_tree,
};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};

struct IntegrationFixture {
    _temporary: tempfile::TempDir,
    root: PathBuf,
    proxy_dir: Option<PathBuf>,
    proxy_mode: Option<String>,
    proxy_log: Option<PathBuf>,
}

type FixtureMember<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a [(&'a str, &'a str)],
    Option<(&'a str, &'a str)>,
);

impl IntegrationFixture {
    fn new(members: &[FixtureMember<'_>]) -> Self {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().join("ws");
        fs::create_dir_all(root.join("core/distribution")).unwrap();
        fs::write(
            root.join("core/distribution/shipped-core-features.txt"),
            "shipped-dev\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("scripts")).unwrap();
        fs::write(root.join("scripts/win-ci.cmd"), "@echo off\r\n").unwrap();
        fs::write(
            root.join("Makefile"),
            "RUST_HOST_EXCLUDES := --exclude solstone-core-speakers-analyze --exclude solstone-core-speakers-onnx --exclude solstone-core-vad-analyze\n",
        )
        .unwrap();
        let names: Vec<_> = members.iter().map(|(n, _, _, _, _)| *n).collect();
        fs::write(
            root.join("core/Cargo.toml"),
            format!(
                "[workspace]\nmembers={}\nresolver=\"3\"\n",
                serde_json::to_string(&names).unwrap()
            ),
        )
        .unwrap();
        for (name, extra_toml, lib_rs, tests, bin) in members {
            let pkg = root.join("core").join(name);
            fs::create_dir_all(pkg.join("src")).unwrap();
            fs::write(
                pkg.join("Cargo.toml"),
                format!(
                    "[package]\nname=\"{name}\"\nversion=\"0.0.0\"\nedition=\"2024\"\n{extra_toml}"
                ),
            )
            .unwrap();
            fs::write(pkg.join("src/lib.rs"), lib_rs).unwrap();
            if !tests.is_empty() {
                fs::create_dir_all(pkg.join("tests")).unwrap();
                for (tname, tsrc) in *tests {
                    fs::write(pkg.join("tests").join(format!("{tname}.rs")), tsrc).unwrap();
                }
            }
            if let Some((bname, bsrc)) = bin {
                fs::create_dir_all(pkg.join("src/bin")).unwrap();
                fs::write(pkg.join("src/bin").join(format!("{bname}.rs")), bsrc).unwrap();
            }
        }
        assert!(
            cargo_command(env!("CARGO"))
                .args(["generate-lockfile", "--manifest-path", "core/Cargo.toml"])
                .current_dir(&root)
                .status()
                .unwrap()
                .success()
        );
        Self {
            _temporary: temporary,
            root,
            proxy_dir: None,
            proxy_mode: None,
            proxy_log: None,
        }
    }

    fn write_registry(&self, content: &str) {
        fs::write(self.root.join("registry.toml"), content).unwrap();
    }

    fn install_proxy(&mut self, host_pkg: &str, mode: &str) {
        let bin = self.root.join("core").join(host_pkg).join("src/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(
            bin.join("cargo-proxy-tool.rs"),
            r#"
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::process::Command;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if let Ok(log_path) = std::env::var("PROXY_LOG") {
        let mut f = OpenOptions::new().create(true).append(true).open(log_path).unwrap();
        let line = args.join(" ");
        writeln!(f, "{line}").unwrap();
    }
    let mode = std::env::var("PROXY_MODE").unwrap_or_default();
    if args.first().is_some_and(|s| s == "test")
        && matches!(
            mode.as_str(),
            "strip-pkg-feature" | "strip-int-feature" | "inject-int-hooks"
        )
    {
        let output = Command::new(std::env::var_os("REAL_CARGO").unwrap())
            .args(&args)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let rewritten = match mode.as_str() {
                "strip-pkg-feature" if line.contains("pkg-a#") && line.contains("\"test\":true") => {
                    line.replace("\"features\":[\"full-tests\"]", "\"features\":[]")
                }
                "strip-int-feature" if line.contains("\"target_a\"") && line.contains("\"test\":true") => {
                    line.replace("\"features\":[\"full-tests\"]", "\"features\":[]")
                }
                "inject-int-hooks" if line.contains("\"target_a\"") && line.contains("\"test\":true") => {
                    line.replace(
                        "\"features\":[\"full-tests\"]",
                        "\"features\":[\"full-tests\",\"test-hooks\"]",
                    )
                }
                _ => line.to_owned(),
            };
            println!("{rewritten}");
        }
        use std::io::Write as _;
        let _ = std::io::stderr().write_all(&output.stderr);
        std::process::exit(output.status.code().unwrap_or(1));
    }
    let status = Command::new(std::env::var_os("REAL_CARGO").unwrap())
        .args(&args)
        .status()
        .unwrap();
    if args.first().is_some_and(|s| s == "test") {
        if mode != "record" {
            for entry in fs::read_dir("core/target").unwrap() {
                let entry = entry.unwrap();
                if !entry.file_name().to_string_lossy().starts_with("journal-win-integration-captures-") {
                    continue;
                }
                if mode == "foreign-launch" {
                    fs::write(entry.path().join("foreign.launch.json"), b"{}").unwrap();
                    continue;
                }
                for child in fs::read_dir(entry.path()).unwrap() {
                    let path = child.unwrap().path();
                    if !path.to_string_lossy().ends_with(".launch.json") {
                        continue;
                    }
                    let text = fs::read_to_string(&path).unwrap();
                    if !text.contains("suite_a") {
                        continue;
                    }
                    match mode.as_str() {
                        "missing-launch" => fs::remove_file(&path).unwrap(),
                        "truncated-launch" => fs::write(&path, b"{").unwrap(),
                        "tampered-sha" => {
                            let updated = text.replace("\"config_sha256\":\"", "\"config_sha256\":\"0");
                            fs::write(&path, updated).unwrap();
                        }
                        "tampered-dir" => {
                            let updated = text.replace("\"directory\":\"", "\"directory\":\"/wrong");
                            fs::write(&path, updated).unwrap();
                        }
                        "tampered-exe" => {
                            let updated = text.replace("\"executable\":\"", "\"executable\":\"/wrong");
                            fs::write(&path, updated).unwrap();
                        }
                        _ => {}
                    }
                }
            }
            if mode == "aggregate-fail" {
                std::process::exit(9);
            }
        }
    }
    std::process::exit(status.code().unwrap_or(1));
}
"#,
        )
        .unwrap();
        let build = cargo_command(env!("CARGO"))
            .args([
                "build",
                "--manifest-path",
                "core/Cargo.toml",
                "--locked",
                "-p",
                host_pkg,
                "--bin",
                "cargo-proxy-tool",
                "--message-format=json",
            ])
            .current_dir(&self.root)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let wrapper = std::str::from_utf8(&build.stdout)
            .unwrap()
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|v| {
                v["reason"] == "compiler-artifact" && v["target"]["name"] == "cargo-proxy-tool"
            })
            .and_then(|v| v["executable"].as_str().map(PathBuf::from))
            .expect("proxy executable");
        let proxy_dir = self.root.join("cargo-proxy");
        let _ = fs::remove_dir_all(&proxy_dir);
        fs::create_dir(&proxy_dir).unwrap();
        fs::copy(
            wrapper,
            proxy_dir.join(format!("cargo{}", std::env::consts::EXE_SUFFIX)),
        )
        .unwrap();
        let log_path = self.root.join("cargo-invocations.log");
        let _ = fs::remove_file(&log_path);
        self.proxy_dir = Some(proxy_dir);
        self.proxy_mode = Some(mode.to_owned());
        self.proxy_log = Some(log_path);
    }

    fn command(&self, with_evidence_vars: bool) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_solstone-ci"));
        command
            .args([
                "windows-run",
                "--registry",
                "registry.toml",
                "--coverage",
                "coverage.json",
            ])
            .env("EXPECTED_JOURNAL_COMMIT", "a".repeat(40))
            .env("EXPECTED_JOURNAL_CARGO_LOCK_SHA256", "b".repeat(64))
            .env_remove("SOLSTONE_WIN_PACKAGE_WIDTH")
            .current_dir(&self.root);
        if with_evidence_vars {
            command.args(["--evidence-vars", "evidence-vars.cmd"]);
        }
        let current_toolchain = std::env::var_os("RUSTUP_TOOLCHAIN");
        let current_path = std::env::var_os("PATH");
        let rustc_name = if cfg!(windows) { "rustc.exe" } else { "rustc" };
        apply_rustup_toolchain_pin(
            &mut command,
            Path::new(env!("CARGO")),
            current_toolchain.as_deref(),
            current_path.as_deref(),
            |bin_dir| bin_dir.join(rustc_name).is_file(),
        );
        if let Some(proxy_dir) = &self.proxy_dir {
            let base_path = command
                .get_envs()
                .find_map(|(key, value)| (key == "PATH").then_some(value).flatten())
                .map(OsStr::to_os_string)
                .or(current_path);
            let proxy_path = prepend_path_dir(base_path.as_deref(), proxy_dir)
                .unwrap()
                .or(base_path)
                .unwrap();
            command
                .env("PATH", proxy_path)
                .env("REAL_CARGO", env!("CARGO"))
                .env("PROXY_MODE", self.proxy_mode.as_deref().unwrap_or("record"));
            if let Some(log) = &self.proxy_log {
                command.env("PROXY_LOG", log);
            }
        }
        command
    }

    fn read_coverage(&self, output: &Output) -> Value {
        let path = self.root.join("coverage.json");
        assert!(
            path.exists(),
            "coverage.json missing!\nstdout={}\nstderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }
}

fn find_row<'a>(report: &'a Value, suite_id: &str) -> &'a Value {
    report["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["suite_id"] == suite_id)
        .unwrap_or_else(|| panic!("missing row {suite_id} in {report}"))
}

#[test]
fn unified_batching_runs_four_cargo_passes_emits_receipts_once_and_honors_args_and_unlaunched() {
    let mut fixture = IntegrationFixture::new(&[
        ("lib-def-a", "", "#[test] fn ok() {}", &[], None),
        ("lib-def-b", "", "#[test] fn ok() {}", &[], None),
        (
            "lib-feat-a",
            "[features]\nfull-tests=[]\n",
            "#[cfg(feature=\"full-tests\")] #[test] fn ok() {}",
            &[],
            None,
        ),
        (
            "lib-feat-b",
            "[features]\nfull-tests=[]\ntest-hooks=[]\n",
            "#[cfg(all(feature=\"full-tests\", feature=\"test-hooks\"))] #[test] fn ok() {}",
            &[],
            None,
        ),
        (
            "int-def",
            "",
            "",
            &[
                (
                    "cargo_suite",
                    r#"#[test] fn checks_args() {
                        assert!(std::env::args().any(|a| a == "--test-threads=1"), "args={:?}", std::env::args().collect::<Vec<_>>());
                        println!("SYNTH_CARGO_MARKER=ok");
                    }"#,
                ),
                (
                    "cloud_suite",
                    r#"#[test] fn cloud_ok() { println!("SYNTH_CLOUD_MARKER=ok"); }"#,
                ),
                ("backup_suite", r#"#[test] fn backup_ok() {}"#),
            ],
            None,
        ),
        (
            "int-feat-body",
            "[features]\nfull-tests=[]\n[[test]]\nname=\"body_receipts\"\nrequired-features=[\"full-tests\"]\n",
            "",
            &[(
                "body_receipts",
                r#"#[cfg(feature="full-tests")] #[test] fn body_ok() { println!("SYNTH_BODY_MARKER=ok"); }
                #[cfg(feature="full-tests")] #[test] #[ignore] fn receipt_one() { println!("SYNTH_RECEIPT_1=ok"); }
                #[cfg(feature="full-tests")] #[test] #[ignore] fn receipt_two() { println!("SYNTH_RECEIPT_2=ok"); }"#,
            )],
            None,
        ),
        (
            "int-feat-only",
            "[features]\nfull-tests=[]\ntest-hooks=[]\n[[test]]\nname=\"only_receipts\"\nrequired-features=[\"full-tests\",\"test-hooks\"]\n",
            "",
            &[(
                "only_receipts",
                r#"#[cfg(all(feature="full-tests", feature="test-hooks"))] #[test] #[ignore] fn only_receipt() { println!("SYNTH_ONLY_RECEIPT=ok"); }
                #[test] #[ignore] fn forbidden_helper() {
                    std::fs::write("unlaunched.sentinel", "ran").unwrap();
                    panic!("unlaunched helper must never execute");
                }"#,
            )],
            None,
        ),
    ]);

    fixture.write_registry(
        r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::lib-def-a"
package = "lib-def-a"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[package_suites]]
id = "package::lib-def-b"
package = "lib-def-b"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[package_suites]]
id = "package::lib-feat-a"
package = "lib-feat-a"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests"]

[[package_suites]]
id = "package::lib-feat-b"
package = "lib-feat-b"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests", "test-hooks"]

[[package_suites]]
id = "package::int-def"
package = "int-def"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[package_suites]]
id = "package::int-feat-body"
package = "int-feat-body"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests"]

[[package_suites]]
id = "package::int-feat-only"
package = "int-feat-only"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests"]

[[suites]]
id = "int-def::cargo_suite"
package = "int-def"
target = "cargo_suite"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
[suites.windows]
satisfaction = "cargo"
args = ["--test-threads=1"]
markers = ["SYNTH_CARGO_MARKER=ok"]
acknowledgement = "SYNTH_ACK_CARGO=ok"

[[suites]]
id = "int-def::cloud_suite"
package = "int-def"
target = "cloud_suite"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
[suites.windows]
satisfaction = "cargo"
markers = ["SYNTH_CLOUD_MARKER=ok"]
[suites.windows.opt_in]
control = "JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST"
requires = []

[[suites]]
id = "int-def::backup_suite"
package = "int-def"
target = "backup_suite"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
[suites.windows]
satisfaction = "cargo"
[suites.windows.opt_in]
control = "JOURNAL_WIN_CI_RUN_BACKUP"
requires = []

[[suites]]
id = "int-feat-body::body_receipts"
package = "int-feat-body"
target = "body_receipts"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = ["full-tests"]
runtime = "none"
[suites.windows]
satisfaction = "receipts"
body = true
markers = ["SYNTH_BODY_MARKER=ok"]
acknowledgement = "SYNTH_ACK_RECEIPTS=ok"
[[suites.windows.tests]]
name = "receipt_one"
lines = ["SYNTH_RECEIPT_1=ok"]
[[suites.windows.tests]]
name = "receipt_two"
lines = ["SYNTH_RECEIPT_2=ok"]

[[suites]]
id = "int-feat-only::only_receipts"
package = "int-feat-only"
target = "only_receipts"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = ["full-tests", "test-hooks"]
runtime = "none"
[suites.windows]
satisfaction = "receipts"
body = false
unlaunched = ["forbidden_helper"]
[[suites.windows.tests]]
name = "only_receipt"
lines = ["SYNTH_ONLY_RECEIPT=ok"]
"#,
    );

    fixture.install_proxy("lib-def-a", "record");
    let output = fixture
        .command(true)
        .env("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST", "1")
        .env("JOURNAL_WIN_CI_RUN_BACKUP", "0")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "expected success!\nstdout={stdout}\nstderr={stderr}"
    );

    // Exactly 4 `cargo test` invocations (default lib, featured lib, default int, featured int)
    // and ZERO cargo invocations with `--ignored` or `--exact`.
    let proxy_log = fs::read_to_string(fixture.proxy_log.as_ref().unwrap()).unwrap();
    let cargo_test_lines: Vec<_> = proxy_log
        .lines()
        .filter(|line| line.starts_with("test "))
        .collect();
    assert_eq!(
        cargo_test_lines.len(),
        4,
        "expected exactly 4 cargo test batches, got {}:\n{proxy_log}",
        cargo_test_lines.len()
    );
    for line in &cargo_test_lines {
        assert!(
            !line.contains("--ignored") && !line.contains("--exact"),
            "cargo test must not run per-receipt filters: {line}"
        );
    }

    // Every receipt marker and acknowledgement appears on stdout EXACTLY ONCE.
    for marker in [
        "SYNTH_CARGO_MARKER=ok",
        "SYNTH_CLOUD_MARKER=ok",
        "SYNTH_BODY_MARKER=ok",
        "SYNTH_RECEIPT_1=ok",
        "SYNTH_RECEIPT_2=ok",
        "SYNTH_ONLY_RECEIPT=ok",
        "SYNTH_ACK_CARGO=ok",
        "SYNTH_ACK_RECEIPTS=ok",
    ] {
        let count = stdout
            .lines()
            .filter(|l| l.trim_end_matches('\r').ends_with(marker))
            .count();
        assert_eq!(
            count, 1,
            "marker {marker} must appear exactly once on stdout, found {count}\nstdout={stdout}"
        );
    }

    // Unlaunched sentinel must never be created.
    assert!(
        !fixture
            .root
            .join("core/int-feat-only/unlaunched.sentinel")
            .exists()
    );

    // Coverage report verification.
    let report = fixture.read_coverage(&output);
    assert_eq!(report["cloud_sync_evidence"], "passed");
    assert_eq!(report["backup_evidence"], "not-run");

    let body_row = find_row(&report, "int-feat-body::body_receipts");
    assert_eq!(body_row["disposition"], "passed");
    assert_eq!(body_row["commands"].as_array().unwrap().len(), 4);
    assert_eq!(body_row["exit_codes"].as_array().unwrap().len(), 4);
    assert_eq!(body_row["executed_counts"], serde_json::json!([1, 1, 1]));

    let only_row = find_row(&report, "int-feat-only::only_receipts");
    assert_eq!(only_row["disposition"], "passed");
    assert_eq!(only_row["commands"].as_array().unwrap().len(), 2);
    assert_eq!(only_row["exit_codes"].as_array().unwrap().len(), 2);
    assert_eq!(only_row["executed_counts"], serde_json::json!([1]));

    // Evidence vars written cleanly on success.
    let vars = fs::read_to_string(fixture.root.join("evidence-vars.cmd")).unwrap();
    assert!(vars.contains("set JOURNAL_WIN_CI_BACKUP_EVIDENCE=not-run"));
    assert!(vars.contains("set JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=passed"));
}

#[test]
fn batch_by_batch_execution_prevents_cargo_bin_exe_clobbering_across_feature_sets() {
    let fixture = IntegrationFixture::new(&[(
        "bin-owner",
        "[features]\ntest-hooks=[]\n[[test]]\nname=\"suite_featured\"\nrequired-features=[\"test-hooks\"]\n",
        "",
        &[
            (
                "suite_default",
                r#"#[test] fn sees_default_bin() {
                    let out = std::process::Command::new(env!("CARGO_BIN_EXE_helper")).output().unwrap();
                    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "HELPER_FEATURE=default");
                }"#,
            ),
            (
                "suite_featured",
                r#"#[cfg(feature="test-hooks")] #[test] fn sees_featured_bin() {
                    let out = std::process::Command::new(env!("CARGO_BIN_EXE_helper")).output().unwrap();
                    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "HELPER_FEATURE=enabled");
                }"#,
            ),
        ],
        Some((
            "helper",
            r#"fn main() {
                #[cfg(feature = "test-hooks")]
                println!("HELPER_FEATURE=enabled");
                #[cfg(not(feature = "test-hooks"))]
                println!("HELPER_FEATURE=default");
            }"#,
        )),
    )]);

    fixture.write_registry(
        r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::bin-owner"
package = "bin-owner"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[suites]]
id = "bin-owner::suite_default"
package = "bin-owner"
target = "suite_default"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"

[[suites]]
id = "bin-owner::suite_featured"
package = "bin-owner"
target = "suite_featured"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = ["test-hooks"]
runtime = "none"
"#,
    );

    let output = fixture.command(false).output().unwrap();
    assert!(
        output.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report = fixture.read_coverage(&output);
    assert_eq!(
        find_row(&report, "bin-owner::suite_default")["disposition"],
        "passed"
    );
    assert_eq!(
        find_row(&report, "bin-owner::suite_featured")["disposition"],
        "passed"
    );
}

#[test]
fn integration_capture_failures_isolate_siblings_persist_coverage_and_suppress_evidence_vars() {
    let base_registry = r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::pkg-a"
package = "pkg-a"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[package_suites]]
id = "package::pkg-b"
package = "pkg-b"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[suites]]
id = "pkg-a::suite_a"
package = "pkg-a"
target = "suite_a"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"

[[suites]]
id = "pkg-b::suite_b"
package = "pkg-b"
target = "suite_b"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"

[[suites]]
id = "pkg-b::backup_opt"
package = "pkg-b"
target = "backup_opt"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
[suites.windows]
satisfaction = "cargo"
[suites.windows.opt_in]
control = "JOURNAL_WIN_CI_RUN_BACKUP"
requires = []

[[suites]]
id = "pkg-b::cloud_opt"
package = "pkg-b"
target = "cloud_opt"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
[suites.windows]
satisfaction = "cargo"
[suites.windows.opt_in]
control = "JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST"
requires = []
"#;

    for mode in [
        "aggregate-fail",
        "missing-launch",
        "truncated-launch",
        "tampered-sha",
        "tampered-dir",
        "tampered-exe",
        "foreign-launch",
    ] {
        let mut fixture = IntegrationFixture::new(&[
            ("pkg-a", "", "", &[("suite_a", "#[test] fn ok() {}")], None),
            (
                "pkg-b",
                "",
                "",
                &[
                    ("suite_b", "#[test] fn ok() {}"),
                    ("backup_opt", "#[test] fn ok() {}"),
                    ("cloud_opt", "#[test] fn ok() {}"),
                ],
                None,
            ),
        ]);
        fixture.write_registry(base_registry);
        fixture.install_proxy("pkg-a", mode);

        let output = fixture.command(true).output().unwrap();
        assert!(!output.status.success(), "mode {mode} must exit non-zero");
        assert!(
            !fixture.root.join("evidence-vars.cmd").exists(),
            "mode {mode} must never write --evidence-vars"
        );
        let report = fixture.read_coverage(&output);
        match mode {
            "aggregate-fail" => {
                assert_eq!(find_row(&report, "pkg-a::suite_a")["disposition"], "passed");
                assert_eq!(find_row(&report, "pkg-b::suite_b")["disposition"], "passed");
                assert_eq!(find_row(&report, "pkg-a::suite_a")["exit_codes"][0], 9);
                assert_eq!(find_row(&report, "pkg-a::suite_a")["exit_codes"][1], 0);
            }
            "foreign-launch" => {
                assert_eq!(find_row(&report, "pkg-a::suite_a")["disposition"], "failed");
                assert_eq!(find_row(&report, "pkg-b::suite_b")["disposition"], "failed");
            }
            _ => {
                assert_eq!(
                    find_row(&report, "pkg-a::suite_a")["disposition"],
                    "failed",
                    "mode {mode}: {report}"
                );
                assert_eq!(
                    find_row(&report, "pkg-b::suite_b")["disposition"],
                    "passed",
                    "mode {mode}: {report}"
                );
            }
        }
    }

    // Failing opt-in cloud-sync suite must still write coverage.json, preserve
    // sibling passed row, omit --evidence-vars, and exit non-zero.
    let fixture = IntegrationFixture::new(&[
        ("pkg-a", "", "", &[("suite_a", "#[test] fn ok() {}")], None),
        (
            "pkg-cloud",
            "",
            "",
            &[("cloud_fail", "#[test] fn fails() { panic!(\"boom\"); }")],
            None,
        ),
    ]);
    fixture.write_registry(
        r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::pkg-a"
package = "pkg-a"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[package_suites]]
id = "package::pkg-cloud"
package = "pkg-cloud"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[suites]]
id = "pkg-a::suite_a"
package = "pkg-a"
target = "suite_a"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"

[[suites]]
id = "pkg-cloud::cloud_fail"
package = "pkg-cloud"
target = "cloud_fail"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
[suites.windows]
satisfaction = "cargo"
[suites.windows.opt_in]
control = "JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST"
requires = []
"#,
    );
    let output = fixture
        .command(true)
        .env("JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST", "1")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!fixture.root.join("evidence-vars.cmd").exists());
    let report = fixture.read_coverage(&output);
    assert_eq!(find_row(&report, "pkg-a::suite_a")["disposition"], "passed");
    assert_eq!(
        find_row(&report, "pkg-cloud::cloud_fail")["disposition"],
        "failed"
    );
    assert!(report["cloud_sync_evidence"].is_null());
}

struct FailingKillTree {
    inner: solstone_core_repository_contracts::windows_suite::StandardProcessTree,
    fail_kill: bool,
}

impl ProcessTree for FailingKillTree {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.inner.try_wait()
    }

    fn kill_tree(&mut self) -> std::io::Result<()> {
        let _ = self.inner.kill_tree();
        if self.fail_kill {
            Err(std::io::Error::other("synthetic kill_tree failure"))
        } else {
            Ok(())
        }
    }
}

#[test]
fn kill_tree_error_fails_integration_suite_and_missing_separator_fails_closed_without_spawning() {
    let fixture = IntegrationFixture::new(&[
        (
            "pkg-a",
            "",
            "",
            &[(
                "suite_a",
                r#"#[test] fn marks_run() {
                    if std::env::var_os("SENTINEL_PATH").is_some() {
                        std::fs::write(std::env::var_os("SENTINEL_PATH").unwrap(), "ran").unwrap();
                    }
                }"#,
            )],
            None,
        ),
        ("pkg-b", "", "", &[("suite_b", "#[test] fn ok() {}")], None),
    ]);
    fixture.write_registry(
        r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[suites]]
id = "pkg-a::suite_a"
package = "pkg-a"
target = "suite_a"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"

[[suites]]
id = "pkg-b::suite_b"
package = "pkg-b"
target = "suite_b"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
"#,
    );

    let registry = load_registry(&fixture.root.join("registry.toml")).unwrap();
    let plan = plan_windows(&registry, &BTreeMap::new(), &BTreeMap::new()).unwrap();
    let target_dir = fixture.root.join("core/target");
    fs::create_dir_all(&target_dir).unwrap();
    let binding = SourceBinding {
        commit: "a".repeat(40),
        cargo_lock_sha256: "b".repeat(64),
        owner_account: None,
        prepared_owner_nonce: None,
    };
    let loaded = load_workspace_metadata(&fixture.root, &target_dir, "inv-kill", 60).unwrap();
    let runner = PathBuf::from(env!("CARGO_BIN_EXE_solstone-ci"));

    // Case 1: kill_tree() error on first spawned integration suite fails it while sibling passes.
    let mut spawn_count = 0usize;
    let run = execute_windows_integrations_with_spawner(
        &fixture.root,
        &plan,
        &target_dir,
        "inv-kill",
        &binding,
        &runner,
        &loaded,
        |cmd| {
            spawn_count += 1;
            let fail_kill = spawn_count == 1;
            Ok(FailingKillTree {
                inner: spawn_process_tree(cmd)?,
                fail_kill,
            })
        },
    )
    .unwrap();
    assert!(run.failed());
    assert_eq!(
        run.rows
            .iter()
            .find(|r| r.suite_id == "pkg-a::suite_a")
            .unwrap()
            .disposition,
        WindowsDisposition::Failed
    );
    assert_eq!(
        run.rows
            .iter()
            .find(|r| r.suite_id == "pkg-b::suite_b")
            .unwrap()
            .disposition,
        WindowsDisposition::Passed
    );

    // Case 2: missing "--" in planned_cmd.argv fails pkg-a closed WITHOUT spawning
    // launch.executable, while sibling pkg-b still runs and passes.
    let mut bad_plan = plan;
    bad_plan.items[0].commands[0].argv = vec!["cargo".to_owned(), "test".to_owned()];
    let sentinel = fixture.root.join("must-not-spawn.sentinel");
    let mut spawned_programs = Vec::new();
    let run2 = execute_windows_integrations_with_spawner(
        &fixture.root,
        &bad_plan,
        &target_dir,
        "inv-nosep",
        &binding,
        &runner,
        &loaded,
        |cmd| {
            spawned_programs.push(cmd.get_program().to_string_lossy().into_owned());
            cmd.env("SENTINEL_PATH", &sentinel);
            spawn_process_tree(cmd)
        },
    )
    .unwrap();
    assert!(run2.failed());
    assert!(
        !sentinel.exists(),
        "missing `--` must never spawn executable"
    );
    assert_eq!(
        spawned_programs.len(),
        1,
        "only sibling pkg-b should have spawned: {spawned_programs:?}"
    );
    assert!(
        spawned_programs[0].contains("suite_b"),
        "expected suite_b only, got {spawned_programs:?}"
    );
    assert_eq!(
        run2.rows
            .iter()
            .find(|r| r.suite_id == "pkg-a::suite_a")
            .unwrap()
            .disposition,
        WindowsDisposition::Failed
    );
    assert_eq!(
        run2.rows
            .iter()
            .find(|r| r.suite_id == "pkg-b::suite_b")
            .unwrap()
            .disposition,
        WindowsDisposition::Passed
    );
}

#[test]
fn per_package_and_per_target_feature_errors_isolate_siblings_end_to_end() {
    // 1. Multi-feature package batch: pkg-a loses its required feature in Cargo JSON
    // while sibling pkg-b keeps its feature -> pkg-a fails, pkg-b passes, CLI exits non-zero.
    let mut pkg_fixture = IntegrationFixture::new(&[
        (
            "pkg-a",
            "[features]\nfull-tests=[]\n",
            "#[cfg(feature=\"full-tests\")] #[test] fn ok() {}",
            &[],
            None,
        ),
        (
            "pkg-b",
            "[features]\nfull-tests=[]\ntest-hooks=[]\n",
            "#[cfg(all(feature=\"full-tests\", feature=\"test-hooks\"))] #[test] fn ok() {}",
            &[],
            None,
        ),
    ]);
    pkg_fixture.write_registry(
        r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::pkg-a"
package = "pkg-a"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests"]

[[package_suites]]
id = "package::pkg-b"
package = "pkg-b"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests", "test-hooks"]
"#,
    );
    pkg_fixture.install_proxy("pkg-a", "strip-pkg-feature");
    let output = pkg_fixture.command(true).output().unwrap();
    assert!(!output.status.success());
    assert!(!pkg_fixture.root.join("evidence-vars.cmd").exists());
    let report = pkg_fixture.read_coverage(&output);
    assert_eq!(find_row(&report, "package::pkg-a")["disposition"], "failed");
    assert_eq!(find_row(&report, "package::pkg-b")["disposition"], "passed");

    // 2. Multi-target integration batch in a single package: target_a loses its required
    // feature or reports unexpected test-hooks while sibling target_b stays valid.
    for mode in ["strip-int-feature", "inject-int-hooks"] {
        let mut int_fixture = IntegrationFixture::new(&[(
            "pkg-multi",
            "[features]\nfull-tests=[]\n[[test]]\nname=\"target_a\"\nrequired-features=[\"full-tests\"]\n[[test]]\nname=\"target_b\"\nrequired-features=[\"full-tests\"]\n",
            "",
            &[
                (
                    "target_a",
                    "#[cfg(feature=\"full-tests\")] #[test] fn ok() {}",
                ),
                (
                    "target_b",
                    "#[cfg(feature=\"full-tests\")] #[test] fn ok() {}",
                ),
            ],
            None,
        )]);
        int_fixture.write_registry(
            r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::pkg-multi"
package = "pkg-multi"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = ["full-tests"]

[[suites]]
id = "pkg-multi::target_a"
package = "pkg-multi"
target = "target_a"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = ["full-tests"]
runtime = "none"

[[suites]]
id = "pkg-multi::target_b"
package = "pkg-multi"
target = "target_b"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = ["full-tests"]
runtime = "none"
"#,
        );
        int_fixture.install_proxy("pkg-multi", mode);
        let output = int_fixture.command(true).output().unwrap();
        assert!(!output.status.success(), "mode {mode} must fail CLI");
        assert!(!int_fixture.root.join("evidence-vars.cmd").exists());
        let report = int_fixture.read_coverage(&output);
        assert_eq!(
            find_row(&report, "pkg-multi::target_a")["disposition"],
            "failed",
            "mode {mode}: {report}"
        );
        assert_eq!(
            find_row(&report, "pkg-multi::target_b")["disposition"],
            "passed",
            "mode {mode}: {report}"
        );
    }
}

#[test]
fn package_width_env_fails_closed_before_cargo_and_propagates_valid_width_and_test_threads() {
    // 1. Invalid SOLSTONE_WIN_PACKAGE_WIDTH against a valid zero-package-batch
    // Windows registry (integration-only) must fail closed before spawning any
    // cargo invocation (neither `cargo metadata` nor `cargo test`).
    let mut zero_pkg_fixture =
        IntegrationFixture::new(&[("int-only", "", "", &[("smoke", "#[test] fn ok() {}")], None)]);
    zero_pkg_fixture.write_registry(
        r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::int-only"
package = "int-only"
set = "component"
areas = ["test"]
platforms = ["linux"]
timeout = "quick"
default_full = true
runtime = "none"
features = []

[[suites]]
id = "int-only::smoke"
package = "int-only"
target = "smoke"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
required_features = []
runtime = "none"
"#,
    );
    zero_pkg_fixture.install_proxy("int-only", "record");
    for bad in ["0", "17", "bogus", " ", " 3 "] {
        let output = zero_pkg_fixture
            .command(false)
            .env("SOLSTONE_WIN_PACKAGE_WIDTH", bad)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "bad width {bad:?} must exit non-zero"
        );
        assert!(
            stderr.contains("SOLSTONE_WIN_PACKAGE_WIDTH"),
            "stderr for {bad:?} must name SOLSTONE_WIN_PACKAGE_WIDTH: {stderr}"
        );
        let log_path = zero_pkg_fixture.proxy_log.as_ref().unwrap();
        let logged = fs::read_to_string(log_path).unwrap_or_default();
        assert!(
            logged.trim().is_empty(),
            "bad width {bad:?} must fail before spawning any cargo command, saw:\n{logged}"
        );
    }

    // 2. Valid SOLSTONE_WIN_PACKAGE_WIDTH=3 and real multi-threaded child proof:
    // pkg-mt declares test_threads = 4 with two #[test] functions that assert
    // `--test-threads=4` (and no stray `--`) in std::env::args() and rendezvous
    // through a bounded Condvar::wait_timeout_while (fails fast under --test-threads=1);
    // sibling pkg-st omits test_threads and asserts `--test-threads=1`.
    let pkg_fixture = IntegrationFixture::new(&[
        (
            "pkg-mt",
            "",
            r#"
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

fn gate() -> &'static (Mutex<usize>, Condvar) {
    static GATE: OnceLock<(Mutex<usize>, Condvar)> = OnceLock::new();
    GATE.get_or_init(|| (Mutex::new(0), Condvar::new()))
}

fn verify_mt_args_and_rendezvous() {
    let args: Vec<String> = std::env::args().collect();
    assert!(
        args.iter().any(|a| a == "--test-threads=4"),
        "expected --test-threads=4 in args: {args:?}"
    );
    assert!(
        !args.iter().any(|a| a == "--"),
        "unexpected stray `--` separator in child args: {args:?}"
    );
    let (lock, cvar) = gate();
    let mut arrived = lock.lock().unwrap();
    *arrived += 1;
    cvar.notify_all();
    let (arrived, _) = cvar
        .wait_timeout_while(arrived, Duration::from_secs(5), |n| *n < 2)
        .unwrap();
    assert!(
        *arrived >= 2,
        "tests did not run concurrently under --test-threads=4 (arrived={})",
        *arrived
    );
}

#[test]
fn worker_a() {
    verify_mt_args_and_rendezvous();
}

#[test]
fn worker_b() {
    verify_mt_args_and_rendezvous();
}
"#,
            &[],
            None,
        ),
        (
            "pkg-st",
            "",
            r#"
#[test]
fn verifies_single_thread() {
    let args: Vec<String> = std::env::args().collect();
    assert!(
        args.iter().any(|a| a == "--test-threads=1"),
        "expected --test-threads=1 in args: {args:?}"
    );
    assert!(
        !args.iter().any(|a| a == "--"),
        "unexpected stray `--` separator in child args: {args:?}"
    );
}
"#,
            &[],
            None,
        ),
    ]);
    pkg_fixture.write_registry(
        r#"
version = 1
sets = ["component", "differential", "race", "live"]
areas = ["test"]
platforms = ["linux", "windows"]
prerequisites = []
serial_groups = []
runtimes = ["none"]

[timeouts]
quick = 60

[[package_suites]]
id = "package::pkg-mt"
package = "pkg-mt"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
test_threads = 4
features = []

[[package_suites]]
id = "package::pkg-st"
package = "pkg-st"
set = "component"
areas = ["test"]
platforms = ["windows"]
timeout = "quick"
default_full = true
runtime = "none"
features = []
"#,
    );
    let output = pkg_fixture
        .command(false)
        .env("SOLSTONE_WIN_PACKAGE_WIDTH", "3")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "expected success!\nstdout={stdout}\nstderr={stderr}"
    );
    assert!(
        stdout.contains("WINDOWS_PACKAGE_BATCH index=0 members=2 width=3 "),
        "expected width=3 in batch summary:\n{stdout}"
    );
    assert!(
        stdout.contains("WINDOWS_PACKAGE_MEMBER_START package::pkg-mt ")
            && stdout.contains(" threads=4\n"),
        "expected threads=4 in pkg-mt start line:\n{stdout}"
    );
    assert!(
        stdout.contains("WINDOWS_PACKAGE_MEMBER_START package::pkg-st ")
            && stdout.contains(" threads=1\n"),
        "expected threads=1 in pkg-st start line:\n{stdout}"
    );
    let report = pkg_fixture.read_coverage(&output);
    let mt_row = find_row(&report, "package::pkg-mt");
    assert_eq!(mt_row["disposition"], "passed");
    assert!(
        mt_row["commands"][1]
            .as_str()
            .is_some_and(|c| c.contains("--test-threads=4")),
        "expected --test-threads=4 in pkg-mt commands[1]: {mt_row}"
    );
    let st_row = find_row(&report, "package::pkg-st");
    assert_eq!(st_row["disposition"], "passed");
    assert!(
        st_row["commands"][1]
            .as_str()
            .is_some_and(|c| c.contains("--test-threads=1")),
        "expected --test-threads=1 in pkg-st commands[1]: {st_row}"
    );
}
