// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

const CLI_BOUNDARY_JSON: &str = include_str!("../../../fixtures/native-sol/cli-boundary-v1.json");

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be available")
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "solstone-core-{name}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("create temporary test directory");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_solstone-core-sol")
}

fn write_forbidden_shim(path: &Path, sentinel: &Path) {
    let script = format!(
        "#!/bin/sh\nprintf '%s %s\\n' \"$0\" \"$*\" >> '{}'\nexit 97\n",
        sentinel.display()
    );
    fs::write(path, script).expect("write forbidden interpreter shim");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .expect("make forbidden interpreter shim executable");
}

fn poison_path(temp: &TempDir) -> (PathBuf, PathBuf) {
    let shims = temp.path.join("shims");
    let sentinel = temp.path.join("sentinel.log");
    fs::create_dir(&shims).expect("create shim directory");
    for name in ["python", "python3"] {
        write_forbidden_shim(&shims.join(name), &sentinel);
    }
    (shims, sentinel)
}

fn assert_sentinel_untouched(sentinel: &Path) {
    assert!(
        !sentinel.exists()
            || fs::read_to_string(sentinel)
                .expect("read sentinel")
                .is_empty(),
        "sol identity invoked a forbidden interpreter: {}",
        fs::read_to_string(sentinel).unwrap_or_default(),
    );
}

fn run_sol(args: &[&str], path: &Path, journal: Option<&Path>) -> Output {
    let mut command = Command::new(bin());
    command
        .args(args)
        .env("PATH", path)
        .env_remove("HOME")
        .env_remove("SOLSTONE_JOURNAL")
        .env("SOLSTONE_JOURNAL_SOCKET", "")
        .env("SOLSTONE_CONVEY_PORT", "1");
    if let Some(journal) = journal {
        command.env("SOLSTONE_JOURNAL", journal);
    }
    command.output().expect("solstone-core should execute")
}

fn fixture() -> Value {
    serde_json::from_str(CLI_BOUNDARY_JSON).expect("parse CLI boundary fixture")
}

fn strings<'a>(value: &'a Value, field: &str) -> Vec<&'a str> {
    value[field]
        .as_array()
        .expect("fixture field must be an array")
        .iter()
        .map(|entry| entry.as_str().expect("fixture entry must be a string"))
        .collect()
}

fn assert_unique(values: &[&str], field: &str) {
    let unique = values.iter().copied().collect::<BTreeSet<_>>();
    assert_eq!(unique.len(), values.len(), "{field} contains duplicates");
}

#[test]
fn sol_binary_owns_only_the_sol_identity() {
    let temp = TempDir::new("sol-process-identity");
    let (path, sentinel) = poison_path(&temp);

    let version = run_sol(&["--version"], &path, None);
    assert_eq!(version.status.code(), Some(0));
    assert!(
        String::from_utf8(version.stdout)
            .expect("version stdout should be utf-8")
            .starts_with("solstone ")
    );

    let journal_marker = run_sol(&["__solstone_identity=journal", "--version"], &path, None);
    assert_ne!(journal_marker.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&journal_marker.stdout).starts_with("journal (solstone) "));
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn cli_boundary_declares_the_complete_sol_partition() {
    let fixture = fixture();
    let sol = &fixture["identities"]["solstone"];
    let api = strings(sol, "api_commands");
    let device = strings(sol, "invoking_device_commands");
    let journal_leaves = strings(sol, "http_paths");

    assert_eq!(api.len(), 3);
    assert_eq!(device.len(), 3);
    assert_eq!(journal_leaves.len(), 16);
    assert_unique(&api, "api_commands");
    assert_unique(&device, "invoking_device_commands");
    assert_unique(&journal_leaves, "http_paths");
    assert_eq!(
        api.iter().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from(["call", "import", "status"])
    );
    assert_eq!(
        device.iter().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from(["link", "root", "skills"])
    );
    assert!(api.iter().all(|command| !device.contains(command)));
    assert!(
        journal_leaves
            .iter()
            .all(|path| path.starts_with("call journal "))
    );

    let temp = TempDir::new("sol-api-help");
    let (path, sentinel) = poison_path(&temp);
    for command in api {
        let output = run_sol(&[command, "--help"], &path, None);
        assert_eq!(output.status.code(), Some(0), "sol {command} --help");
        let stdout = String::from_utf8(output.stdout).expect("help stdout should be utf-8");
        assert!(
            stdout.starts_with(&format!("Usage: solstone {command}")),
            "solstone {command} --help did not reach generated help: {stdout}"
        );
        assert!(
            !stdout.contains("Unsupported native solstone command."),
            "solstone {command} --help fell through to unsupported output"
        );
        assert_eq!(output.stderr, b"", "sol {command} --help");
    }
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn fixture_retired_sol_invocations_are_unsupported_without_spawning() {
    let fixture = fixture();
    let retired = strings(&fixture["identities"]["solstone"], "retired_invocations");
    assert_eq!(retired.len(), 12);
    assert_unique(&retired, "retired_invocations");

    let temp = TempDir::new("sol-retired");
    let (path, sentinel) = poison_path(&temp);
    for invocation in retired {
        let args = invocation.split_ascii_whitespace().collect::<Vec<_>>();
        let output = run_sol(&args, &path, None);
        assert!(
            !output.status.success(),
            "retired sol invocation succeeded: {invocation}"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.contains("panicked at") && !stderr.contains("thread 'main' panicked"),
            "retired sol invocation crashed: {invocation}: {stderr}"
        );
    }
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn status_ignores_journal_local_state_when_no_runtime_socket_is_selected() {
    let temp = TempDir::new("sol-status");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal");
    fs::create_dir_all(journal.join("health")).expect("create journal health directory");
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind journal-local decoy port");
    listener
        .set_nonblocking(true)
        .expect("make decoy listener nonblocking");
    let port = listener.local_addr().expect("read reserved port").port();
    fs::write(journal.join("health/convey.port"), port.to_string())
        .expect("write decoy convey port");

    let _output = run_sol(&["status"], &path, Some(&journal));
    assert_eq!(
        listener
            .accept()
            .expect_err("sol must not dial journal-local decoy")
            .kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn bare_help_never_resolves_a_journal() {
    let temp = TempDir::new("sol-bare-help");
    let (path, sentinel) = poison_path(&temp);

    for args in [Vec::new(), vec!["--help"]] {
        let output = run_sol(&args, &path, None);
        assert_eq!(output.status.code(), Some(0), "sol {args:?}");
        let stdout = String::from_utf8(output.stdout).expect("help stdout should be utf-8");
        assert!(!stdout.contains("Journal:"), "sol {args:?}");
        assert!(!stdout.contains("Days:"), "sol {args:?}");
        assert_eq!(output.stderr, b"", "sol {args:?}");
    }
    assert_sentinel_untouched(&sentinel);
}

/// A `journal` name that points at this binary. That name is not its own
/// command family.
fn journal_alias(temp: &TempDir) -> PathBuf {
    let alias = temp.path.join("journal");
    std::os::unix::fs::symlink(bin(), &alias).expect("link the journal name");
    alias
}

fn run_program(program: &Path, args: &[&str], path: &Path, journal: Option<&Path>) -> Output {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("PATH", path)
        .env_remove("HOME")
        .env_remove("SOLSTONE_JOURNAL");
    if let Some(journal) = journal {
        command.env("SOLSTONE_JOURNAL", journal);
    }
    command.output().expect("solstone-core should execute")
}

#[test]
fn public_journal_alias_is_a_notice() {
    let temp = TempDir::new("journal-namespace");
    let (path, sentinel) = poison_path(&temp);
    let alias = journal_alias(&temp);
    let journal = temp.path.join("journal-root");
    fs::create_dir_all(journal.join("chronicle/20260807")).expect("create day");

    for args in [&["--version"][..], &["-V"], &["--help"], &[]] {
        let through_alias = run_program(&alias, args, &path, Some(&journal));
        let through_binary = run_program(Path::new(bin()), args, &path, Some(&journal));
        assert_eq!(
            through_alias.status.code(),
            through_binary.status.code(),
            "{args:?}"
        );
        assert_eq!(through_alias.stdout, through_binary.stdout, "{args:?}");
        assert_eq!(through_alias.stderr, through_binary.stderr, "{args:?}");
        let stderr = String::from_utf8(through_alias.stderr).expect("stderr should be utf-8");
        assert!(
            !stderr.contains("the 'journal' command has moved"),
            "{args:?}"
        );
    }

    let version = run_program(Path::new(bin()), &["journal", "--version"], &path, None);
    assert_eq!(
        String::from_utf8(version.stdout).expect("version stdout should be utf-8"),
        format!("journal (solstone) {}\n", env!("CARGO_PKG_VERSION"))
    );
    let status = run_program(
        Path::new(bin()),
        &["journal", "status"],
        &path,
        Some(&journal),
    );
    assert_eq!(status.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(status.stdout).expect("status stdout should be utf-8"),
        format!(
            "Journal: {}\nSource: env\nExists: yes\nDays: 1\nMark: your journal's identity is created when its mark is locked in during setup.\n",
            journal.display()
        )
    );
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn solstone_journal_acts_on_this_computer_and_never_dials_the_journal_api() {
    let temp = TempDir::new("journal-namespace-local");
    let (path, sentinel) = poison_path(&temp);
    let journal = temp.path.join("journal-root");
    fs::create_dir_all(journal.join("chronicle/20260807")).expect("create day");
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind decoy journal API port");
    listener
        .set_nonblocking(true)
        .expect("make decoy listener nonblocking");
    let port = listener.local_addr().expect("read reserved port").port();

    for args in [
        &["journal", "status"][..],
        &["journal", "--path"],
        &["journal", "about"],
    ] {
        let output = Command::new(bin())
            .args(args)
            .env("PATH", &path)
            .env_remove("HOME")
            .env("SOLSTONE_JOURNAL", &journal)
            .env("SOLSTONE_CONVEY_PORT", port.to_string())
            .output()
            .expect("solstone-core should execute");
        assert_eq!(output.status.code(), Some(0), "{args:?}");
    }
    assert_eq!(
        listener
            .accept()
            .expect_err("solstone journal must not dial the journal API")
            .kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_sentinel_untouched(&sentinel);
}

#[test]
fn a_moved_journal_command_points_at_solstone_journal() {
    let temp = TempDir::new("journal-namespace-moved");
    let (path, sentinel) = poison_path(&temp);
    let output = run_sol(&["think"], &path, None);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8(output.stderr)
            .expect("stderr should be utf-8")
            .starts_with("'think' moved to 'solstone journal think'; run that instead.\n")
    );
    assert_sentinel_untouched(&sentinel);
}

#[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
#[test]
fn status_uses_an_explicit_socket_without_a_journal_root() {
    use std::io::{Read, Write};
    let temp = TempDir::new("sol-status-socket");
    let socket = temp.path.join("journal.sock");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buffer = [0; 4096];
        let len = stream.read(&mut buffer).unwrap();
        let request = String::from_utf8_lossy(&buffer[..len]).into_owned();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}").unwrap();
        request
    });
    let output = Command::new(bin())
        .arg("status")
        .env_remove("SOLSTONE_CONVEY_PORT")
        .env_remove("SOLSTONE_LOCAL_JOURNAL_ROOT")
        .env_remove("SOLSTONE_LOCAL_CONVEY_PORT")
        .env("SOLSTONE_JOURNAL_SOCKET", &socket)
        .env_remove("SOLSTONE_JOURNAL")
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&output.stderr).contains("unreachable"));
    let request = server.join().unwrap();
    assert!(
        request.starts_with("GET /app/network/api/status "),
        "{request}"
    );
}
