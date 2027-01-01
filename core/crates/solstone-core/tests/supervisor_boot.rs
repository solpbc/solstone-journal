// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use solstone_core::supervisor::{
    InstallationBindingRefusal, ShutdownCause, SupervisorBootRefusal, SupervisorHostOutcome,
    SupervisorSignal,
    receipt::{
        HostedSupervisorReceiptReadError, read_hosted_supervisor_receipt,
        write_hosted_supervisor_receipt,
    },
};
use solstone_core_system::direct_door::{
    DirectDoorOutcome, DirectDoorPublishResult, publish_direct_door,
};
use solstone_core_system::lifecycle::{
    AdmissionFinding, BootstrapRecoveryReason, ParentAdmissionFailure, ParentLossLedger,
    ParentLossPhase, ParentLossReaderOutcome, ParentLossTerminalDisposition,
    ParentLossUnresolvedReason, read_parent_loss_outcome,
};
use solstone_core_system::process::{
    InstanceCensus, InstanceVerdict, ProcessInstanceSource, SystemProcessInstanceSource,
};

#[path = "support/hostile_binary.rs"]
mod hostile_binary;
use super::{
    speakers_analyze_stub, supervisor_guard::SupervisorGuard, temporary_root::temporary_root,
};
use hostile_binary::{copied_binary, hostile_binary};

struct StableBinaries {
    root: PathBuf,
    core: PathBuf,
    hosted_supervisor_fixture: PathBuf,
    system_test_child: PathBuf,
}

impl StableBinaries {
    fn new(stamp: u128, sequence: u64) -> Self {
        // Cargo exposes un-hashed target/debug paths to integration tests. A
        // concurrent CI shard may atomically relink any of those paths while
        // this long-lived suite is running, including after a supervisor has
        // used current_exe() to plan a coordinator launch. Hard links taken
        // beside the Cargo outputs pin one complete inode for this journal's
        // entire process tree without copying the large core executable.
        let core = Path::new(env!("CARGO_BIN_EXE_solstone-core"));
        let target_dir = core.parent().expect("Cargo binary directory");
        let root = target_dir.join(format!(
            ".solstone-supervisor-contracts-{}-{stamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&root).expect("stable supervisor binary directory");
        let link = |source: &Path, name: &str| {
            let target = root.join(name);
            fs::hard_link(source, &target).unwrap_or_else(|error| {
                panic!(
                    "hard-link stable supervisor binary {} -> {}: {error}",
                    source.display(),
                    target.display()
                )
            });
            target
        };
        Self {
            core: link(core, "solstone-core"),
            hosted_supervisor_fixture: link(
                Path::new(env!(
                    "CARGO_BIN_EXE_solstone-core-hosted-supervisor-fixture"
                )),
                "solstone-core-hosted-supervisor-fixture",
            ),
            system_test_child: link(
                Path::new(env!("CARGO_BIN_EXE_solstone-core-system-test-child")),
                "solstone-core-system-test-child",
            ),
            root,
        }
    }
}

struct TempJournal(PathBuf, StableBinaries);

static NEXT_TEMP_JOURNAL: AtomicU64 = AtomicU64::new(0);

impl TempJournal {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let sequence = NEXT_TEMP_JOURNAL.fetch_add(1, Ordering::Relaxed);
        let root = temporary_root().join(format!(
            "solstone-core-supervisor-{}-{stamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("config")).expect("journal config directory");
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1}}"#,
        )
        .expect("journal config");
        Self(root, StableBinaries::new(stamp, sequence))
    }

    fn core_binary(&self) -> &Path {
        &self.1.core
    }

    fn hosted_supervisor_fixture(&self) -> &Path {
        &self.1.hosted_supervisor_fixture
    }

    fn system_test_child(&self) -> &Path {
        &self.1.system_test_child
    }
}

impl Drop for TempJournal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
        let _ = fs::remove_dir_all(&self.1.root);
    }
}

const RECOVERY_HEADER: &str = "this installation couldn't be verified.";
const RECOVERY_SETUP: &str =
    "run `solstone journal setup` to check it. if setup finishes successfully, try again.";
const TRUNCATION_MARKER: &str = "…[truncated]";

fn supervisor_output(binary: &Path, journal: &OsStr, home: Option<&Path>) -> Output {
    let mut command = Command::new(binary);
    command
        .args(["supervisor", "--journal"])
        .arg(journal)
        .stdin(Stdio::null())
        .env_remove("SOLSTONE_JOURNAL");
    if let Some(home) = home {
        command.env("HOME", home);
    } else {
        command.env_remove("HOME");
    }
    command.output().expect("supervisor process runs")
}

fn recovery_details(stderr: &[u8]) -> String {
    let rendered = std::str::from_utf8(stderr).expect("recovery stderr is UTF-8");
    assert!(
        rendered.ends_with('\n'),
        "recovery stderr has one final newline"
    );
    let lines: Vec<_> = rendered
        .strip_suffix('\n')
        .expect("final newline")
        .split('\n')
        .skip_while(|line| *line != RECOVERY_HEADER)
        .collect();
    assert_eq!(
        lines.len(),
        3,
        "recovery block has exactly three lines: {rendered}"
    );
    assert_eq!(lines[0], RECOVERY_HEADER);
    assert_eq!(lines[1], RECOVERY_SETUP);
    lines[2]
        .strip_prefix("details: ")
        .expect("recovery has details line")
        .to_owned()
}

#[test]
fn ready_workers_do_not_need_a_web_response() {
    use solstone_core_local_endpoint::{INTERNAL_ROOT_ENV, SOCKET_ENV, internal_environment};
    use solstone_core_system::lifecycle::wait_ready;

    let journal = TempJournal::new();
    let mut supervisor = start(&journal);
    wait_ready(
        &journal.0,
        Duration::from_secs(10),
        Duration::from_millis(10),
    )
    .expect("supervisor ready");
    let health = journal.0.join("health");
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    fs::write(health.join("convey.port"), port.to_string()).unwrap();

    let worker = |args: &[&str]| {
        let mut command = Command::new(journal.core_binary());
        command
            .args(args)
            .env("SOLSTONE_JOURNAL", &journal.0)
            .envs(internal_environment(&journal.0))
            .env(SOCKET_ENV, "")
            .env_remove("SOL_SKIP_SUPERVISOR_CHECK")
            .env_remove("SOL_SUPERVISOR_SPAWNED");
        command
    };
    let think = || worker(&["think", "--dry-run"]);
    // Selection validation runs after the supervisor check, before loading a model.
    let transcribe = || worker(&["transcribe"]);
    let spawned = || {
        let mut command = transcribe();
        command.env("SOL_SUPERVISOR_SPAWNED", "1");
        command
    };
    let check = |command: &mut Command, code| {
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        if code == 75 {
            assert!(output.stderr.iter().all(u8::is_ascii_whitespace));
        }
    };
    check(&mut think(), 0);
    check(&mut spawned(), 2);
    check(&mut transcribe(), 2);
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );

    check(think().env_remove(INTERNAL_ROOT_ENV), 1);
    assert!(listener.accept().is_ok());
    check(spawned().env(INTERNAL_ROOT_ENV, &health), 75);

    let ready = fs::read(health.join("supervisor.ready")).unwrap();
    let pid = fs::read(health.join("supervisor.pid")).unwrap();
    let birth = fs::read(health.join("supervisor.start_time")).unwrap();
    supervisor
        .shutdown_and_wait(Duration::from_secs(10))
        .unwrap();
    fs::write(health.join("supervisor.pid"), pid).unwrap();
    fs::write(health.join("supervisor.start_time"), birth).unwrap();
    fs::write(health.join("supervisor.ready"), ready).unwrap();
    check(&mut think(), 1);
}

fn start(journal: &TempJournal) -> SupervisorGuard {
    start_with_convey_argv(journal, None)
}

fn start_with_convey_argv(journal: &TempJournal, convey_argv: Option<String>) -> SupervisorGuard {
    start_with_convey_argv_in(journal, convey_argv, None)
}

/// Start the supervisor, optionally inside a transient `systemd --user` scope
/// with `KillMode=control-group` so a `systemctl kill` reaches every process
/// the run owns, the way an installed unit's stop timeout does.
/// `systemd-run --scope` execs the command in place, so the returned child is
/// the supervisor itself.
fn start_with_convey_argv_in(
    journal: &TempJournal,
    convey_argv: Option<String>,
    systemd_scope_unit: Option<&str>,
) -> SupervisorGuard {
    SupervisorGuard::new(
        supervisor_command(journal, convey_argv, systemd_scope_unit)
            .spawn()
            .expect("supervisor starts"),
    )
}

fn supervisor_command(
    journal: &TempJournal,
    convey_argv: Option<String>,
    systemd_scope_unit: Option<&str>,
) -> Command {
    let home = super::installation_binding::admit_for(&journal.0);
    let mut command = match systemd_scope_unit {
        Some(unit) => {
            let mut command = Command::new("systemd-run");
            command
                .args(["--user", "--scope", "--unit", unit])
                .args(["-p", "KillMode=control-group", "--quiet", "--"])
                .arg(journal.core_binary());
            command
        }
        None => Command::new(journal.core_binary()),
    };
    command
        .args(["supervisor", "--journal"])
        .arg(&journal.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE_FAST_TIMING", "1")
        .env("HOME", home)
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        );
    if let Some(argv) = convey_argv {
        command.env("SOLSTONE_SUPERVISOR_APP_CONVEY_ARGV", argv);
    }
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    command
}

fn start_paused_before_readiness(journal: &TempJournal, marker: &Path) -> SupervisorGuard {
    start_paused_before_readiness_with_args(journal, marker, &[])
}

fn start_paused_before_readiness_with_args(
    journal: &TempJournal,
    marker: &Path,
    extra_args: &[&str],
) -> SupervisorGuard {
    let home = super::installation_binding::admit_for(&journal.0);
    let mut command = Command::new(journal.core_binary());
    command
        .args(["supervisor", "--journal"])
        .arg(&journal.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE_FAST_TIMING", "1")
        .env("HOME", home)
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        )
        .env(
            "SOLSTONE_SUPERVISOR_HOSTED_PAUSE_BEFORE_FINAL_PARENT_CHECK",
            marker,
        );
    command.args(extra_args);
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    SupervisorGuard::new(command.spawn().expect("paused supervisor starts"))
}

fn wait_for_socket(child: &mut SupervisorGuard, socket: &std::path::Path) {
    for _ in 0..1_600 {
        if UnixStream::connect(socket).is_ok() {
            return;
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited during boot: {status}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("supervisor did not bind Callosum");
}

fn foreign_heartbeat(journal: &TempJournal) -> (PathBuf, Vec<u8>) {
    let sync = journal.0.join("health/sync");
    fs::create_dir_all(&sync).expect("sync directory");
    let path = sync.join("foreign-host.check");
    let body = format!(
            r#"{{"schema":1,"machine_id":"foreign-machine","hostname":"foreign-host","pid":4242,"wall_time":"now","solstone_version":"1","interval_seconds":15,"journal_path":"{}"}}"#,
            journal.0.display()
        )
    .into_bytes();
    fs::write(&path, &body).expect("foreign heartbeat");
    (path, body)
}

fn age_heartbeat_with_startup_cushion(path: &PathBuf) {
    let file = fs::File::open(path).expect("open foreign heartbeat");
    file.set_times(fs::FileTimes::new().set_modified(SystemTime::now() - Duration::from_secs(45)))
        .expect("age foreign heartbeat");
}

fn wait_for_bounded_status(mut child: SupervisorGuard, timeout: Duration) -> ExitStatus {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait().expect("supervisor status") {
            return status;
        }
        assert!(
            Instant::now() < deadline,
            "supervisor did not settle within {timeout:?}"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

fn renew_heartbeat_when_wait_marker_appears(
    journal: &TempJournal,
    heartbeat_path: PathBuf,
    heartbeat_body: Vec<u8>,
) -> thread::JoinHandle<()> {
    let sync = journal.0.join("health/sync");
    thread::spawn(move || {
        for _ in 0..1_600 {
            let marker_present = fs::read_dir(&sync).is_ok_and(|entries| {
                entries.flatten().any(|entry| {
                    entry
                        .file_name()
                        .to_str()
                        .is_some_and(|name| name.starts_with("solstone-wait-v2-"))
                })
            });
            if marker_present {
                fs::write(&heartbeat_path, &heartbeat_body).expect("renew foreign heartbeat");
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("admission-wait marker did not appear");
    })
}

fn start_hosted(journal: &TempJournal) -> (std::process::Child, PathBuf, PathBuf, String) {
    let home = super::installation_binding::admit_for(&journal.0);
    start_hosted_with_home(journal, home)
}

fn start_hosted_with_home(
    journal: &TempJournal,
    home: PathBuf,
) -> (std::process::Child, PathBuf, PathBuf, String) {
    let child_pid = journal.0.join("hosted-child.pid");
    let outcome = journal.0.join("hosted.outcome");
    let nonce = next_receipt_nonce(&outcome);
    let mut command = Command::new(journal.hosted_supervisor_fixture());
    command
        .args(["launcher"])
        .arg(&journal.0)
        .arg(&child_pid)
        .arg(&outcome)
        .arg(&nonce)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .env("HOME", home)
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        );
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    let launcher = command.spawn().expect("hosted launcher starts");
    (launcher, child_pid, outcome, nonce)
}

fn wait_for_ready_from_launcher(journal: &TempJournal, launcher: &mut std::process::Child) {
    let ready = journal.0.join("health/supervisor.ready");
    for _ in 0..1_600 {
        if ready.exists() {
            return;
        }
        if let Some(status) = launcher.try_wait().expect("launcher status") {
            let mut stderr = String::new();
            if let Some(pipe) = launcher.stderr.as_mut() {
                pipe.read_to_string(&mut stderr).expect("launcher stderr");
            }
            panic!("hosted launcher exited before readiness: {status}; stderr: {stderr}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("hosted supervisor did not become ready");
}

enum PendingOutcome {
    Missing,
    DifferentNonce(String),
    Malformed(String),
}

fn next_receipt_nonce(outcome: &Path) -> String {
    let nonce = format!(
        "{}-{:x}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    if outcome.exists() {
        let existing = read_hosted_supervisor_receipt(outcome)
            .unwrap_or_else(|error| panic!("existing hosted receipt is unreadable: {error}"));
        assert_ne!(
            existing.nonce, nonce,
            "fresh hosted receipt nonce collided with the existing receipt"
        );
    }
    nonce
}

fn poll_for_outcome(
    path: &Path,
    expected_nonce: &str,
    attempts: usize,
) -> Result<SupervisorHostOutcome, PendingOutcome> {
    let mut pending = PendingOutcome::Missing;
    for _ in 0..attempts {
        match read_hosted_supervisor_receipt(path) {
            Ok(receipt) if receipt.nonce == expected_nonce => return Ok(receipt.outcome),
            Ok(receipt) => pending = PendingOutcome::DifferentNonce(receipt.nonce),
            Err(HostedSupervisorReceiptReadError::Missing { .. }) => {}
            Err(error) => pending = PendingOutcome::Malformed(error.to_string()),
        }
        thread::sleep(Duration::from_millis(5));
    }
    Err(pending)
}

fn wait_for_outcome(path: &Path, expected_nonce: &str) -> SupervisorHostOutcome {
    match poll_for_outcome(path, expected_nonce, 6_000) {
        Ok(outcome) => outcome,
        Err(PendingOutcome::Missing) => {
            panic!(
                "timed out waiting for hosted supervisor receipt at {}",
                path.display()
            )
        }
        Err(PendingOutcome::DifferentNonce(actual)) => panic!(
            "found hosted supervisor receipt for a different/prior run at {}: expected nonce {:?}, found {:?}",
            path.display(),
            expected_nonce,
            actual
        ),
        Err(PendingOutcome::Malformed(detail)) => {
            panic!(
                "found malformed hosted supervisor receipt at {}: {detail}",
                path.display()
            )
        }
    }
}

fn run_hosted_with_parent(journal: &TempJournal, pid: u32, ticks: u64) -> SupervisorHostOutcome {
    let outcome = journal.0.join("declared-parent.outcome");
    let nonce = next_receipt_nonce(&outcome);
    let mut command = Command::new(journal.hosted_supervisor_fixture());
    command
        .args(["host-with-parent"])
        .arg(&journal.0)
        .arg(&outcome)
        .arg(&nonce)
        .arg(pid.to_string())
        .arg(ticks.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env("HOME", super::installation_binding::admit_for(&journal.0))
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        );
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    let status = command.status().expect("declared-parent host runs");
    assert_eq!(status.code(), Some(75));
    let result = wait_for_outcome(&outcome, &nonce);
    assert!(!journal.0.join("health/supervisor.pid").exists());
    assert!(!journal.0.join("health/supervisor.ready").exists());
    result
}

#[test]
fn one_unreadable_day_does_not_stop_the_supervisor_reaching_readiness() {
    struct Restore(PathBuf);
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
        }
    }
    let journal = TempJournal::new();
    let day = journal.0.join("chronicle/20240102");
    fs::create_dir_all(day.join("health")).expect("day directory");
    fs::set_permissions(&day, fs::Permissions::from_mode(0o000)).expect("make day unreadable");
    let _restore = Restore(day.clone());
    if fs::read_dir(&day).is_ok() {
        return; // permissions are not enforced for this user
    }
    let mut child = start(&journal);
    let ready = journal.0.join("health/supervisor.ready");
    for _ in 0..1_600 {
        if ready.exists() {
            return;
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            let mut stderr = String::new();
            if let Some(mut pipe) = child.stderr.take() {
                pipe.read_to_string(&mut stderr)
                    .expect("read supervisor stderr");
            }
            panic!("supervisor exited during boot: {status}; stderr: {stderr}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("supervisor did not reach readiness with one unreadable day");
}

#[test]
fn legacy_log_cleanup_failure_refuses_before_lifecycle_activation() {
    let journal = TempJournal::new();
    let unreadable_chronicle = journal.0.join("chronicle");
    fs::create_dir(&unreadable_chronicle).expect("chronicle directory");
    fs::set_permissions(&unreadable_chronicle, fs::Permissions::from_mode(0o000))
        .expect("make chronicle unreadable");
    let outcome = journal.0.join("legacy-log-cleanup.outcome");
    let nonce = next_receipt_nonce(&outcome);
    let mut command = Command::new(journal.hosted_supervisor_fixture());
    command
        .args(["host"])
        .arg(&journal.0)
        .arg(&outcome)
        .arg(&nonce)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env("HOME", super::installation_binding::admit_for(&journal.0))
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        );
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    let status = command.status().expect("hosted supervisor fixture runs");
    fs::set_permissions(&unreadable_chronicle, fs::Permissions::from_mode(0o700))
        .expect("restore chronicle permissions");

    assert_eq!(status.code(), Some(75));
    let result = wait_for_outcome(&outcome, &nonce);
    assert!(
        matches!(
            result,
            SupervisorHostOutcome::Refused {
                reason: SupervisorBootRefusal::LegacyLogCleanup(_)
            }
        ),
        "{result:?}"
    );
    assert!(!journal.0.join("health/supervisor.pid").exists());
    assert!(!journal.0.join("health/supervisor.ready").exists());
    for service in ["convey", "sense", "cortex", "spl"] {
        assert!(
            !journal
                .0
                .join(format!("health/fixture-{service}.marker"))
                .exists(),
            "cleanup refusal must precede spawning the {service} fixture"
        );
    }
}

#[test]
fn ac2_stale_receipt_cannot_be_accepted_for_a_new_nonce() {
    let journal = TempJournal::new();
    let outcome = journal.0.join("stale-hosted.outcome");
    let stale_nonce = "stale-receipt-nonce";
    write_hosted_supervisor_receipt(
        &outcome,
        stale_nonce,
        &SupervisorHostOutcome::OrderlyShutdown {
            cause: ShutdownCause::Signal(SupervisorSignal::SigTerm),
        },
    )
    .expect("write stale hosted receipt");

    let fresh_nonce = next_receipt_nonce(&outcome);
    assert_ne!(fresh_nonce, stale_nonce);
    match poll_for_outcome(&outcome, &fresh_nonce, 3) {
        Err(PendingOutcome::DifferentNonce(found)) => assert_eq!(found, stale_nonce),
        Ok(outcome) => panic!("stale receipt was accepted for fresh nonce: {outcome:?}"),
        Err(PendingOutcome::Missing) => panic!("stale receipt disappeared while polling"),
        Err(PendingOutcome::Malformed(error)) => panic!("stale receipt was malformed: {error}"),
    }
}

#[test]
fn ac4_parent_mismatch_refuses_before_lifecycle_publication() {
    let unrelated_journal = TempJournal::new();
    let mut unrelated = Command::new(unrelated_journal.system_test_child())
        .arg("never-ready")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("unrelated child");
    let unrelated_pid = unrelated.id();
    let unrelated_outcome = run_hosted_with_parent(&unrelated_journal, unrelated_pid, 1);
    assert!(matches!(
        unrelated_outcome,
        SupervisorHostOutcome::Refused {
            reason: SupervisorBootRefusal::ParentLiveness(
                ParentAdmissionFailure::DirectParentMismatch { .. }
            )
        }
    ));
    let _ = nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(unrelated_pid as i32),
        nix::sys::signal::Signal::SIGKILL,
    );
    let _ = unrelated.wait();

    let wrong_journal = TempJournal::new();
    let wrong_outcome = run_hosted_with_parent(&wrong_journal, u32::MAX, 1);
    assert!(matches!(
        wrong_outcome,
        SupervisorHostOutcome::Refused {
            reason: SupervisorBootRefusal::ParentLiveness(
                ParentAdmissionFailure::DirectParentMismatch { .. }
            )
        }
    ));

    let reused_journal = TempJournal::new();
    let reused_outcome = run_hosted_with_parent(&reused_journal, std::process::id(), 0);
    assert!(matches!(
        reused_outcome,
        SupervisorHostOutcome::Refused {
            reason: SupervisorBootRefusal::ParentLiveness(ParentAdmissionFailure::NotLiveOrReused)
        }
    ));
}

#[test]
fn ac4_parent_loss_before_readiness_aborts_the_pre_ready_lifecycle() {
    let journal = TempJournal::new();
    let home = super::installation_binding::admit_for(&journal.0);
    let marker = journal.0.join("pause-before-parent-check");
    let child_pid = journal.0.join("hosted-child.pid");
    let outcome = journal.0.join("hosted.outcome");
    let nonce = next_receipt_nonce(&outcome);
    let stderr_path = journal.0.join("hosted.stderr");
    let mut command = Command::new(journal.hosted_supervisor_fixture());
    command
        .args(["launcher"])
        .arg(&journal.0)
        .arg(&child_pid)
        .arg(&outcome)
        .arg(&nonce)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(
            fs::File::create(&stderr_path).expect("hosted stderr file"),
        ))
        .env("HOME", home)
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        )
        .env(
            "SOLSTONE_SUPERVISOR_HOSTED_PAUSE_BEFORE_FINAL_PARENT_CHECK",
            &marker,
        );
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    let mut launcher =
        SupervisorGuard::new(command.spawn().expect("paused hosted launcher starts"));
    for _ in 0..1_600 {
        if marker.exists() {
            break;
        }
        if let Some(status) = launcher.try_wait().expect("launcher status") {
            panic!(
                "launcher exited before pause: {status}; outcome={:?}; stderr={:?}",
                fs::read_to_string(&outcome),
                fs::read_to_string(&stderr_path),
            );
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(
        marker.exists(),
        "hosted runtime did not reach final parent-check barrier; outcome={:?}; stderr={:?}",
        fs::read_to_string(&outcome),
        fs::read_to_string(&stderr_path),
    );
    nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(launcher.id() as i32),
        nix::sys::signal::Signal::SIGKILL,
    )
    .expect("kill launcher parent");
    launcher
        .wait()
        .expect("launcher parent exits before releasing child");
    fs::write(format!("{}.go", marker.display()), b"go\n").expect("release final parent check");
    let result = wait_for_outcome(&outcome, &nonce);
    assert!(matches!(
        result,
        SupervisorHostOutcome::Refused {
            reason: SupervisorBootRefusal::ParentLostBeforeReadiness(_)
        }
    ));
    assert!(!journal.0.join("health/supervisor.pid").exists());
    assert!(!journal.0.join("health/supervisor.ready").exists());
}

#[test]
fn ac1_ac4_hosted_and_foreground_supervisors_record_the_resident_pid() {
    let foreground_journal = TempJournal::new();
    let mut foreground = start(&foreground_journal);
    wait_for_socket(
        &mut foreground,
        &foreground_journal.0.join("health/callosum.sock"),
    );
    let foreground_pid: u32 =
        fs::read_to_string(foreground_journal.0.join("health/supervisor.pid"))
            .expect("foreground pid")
            .trim()
            .parse()
            .expect("foreground numeric pid");
    assert_eq!(foreground_pid, foreground.id());

    let hosted_journal = TempJournal::new();
    let (mut launcher, child_pid_path, outcome_path, nonce) = start_hosted(&hosted_journal);
    wait_for_ready_from_launcher(&hosted_journal, &mut launcher);
    let hosted_pid: u32 = fs::read_to_string(hosted_journal.0.join("health/supervisor.pid"))
        .expect("hosted pid")
        .trim()
        .parse()
        .expect("hosted numeric pid");
    let hosted_child_pid: u32 = fs::read_to_string(&child_pid_path)
        .expect("hosted child pid")
        .trim()
        .parse()
        .expect("hosted numeric child pid");
    assert_eq!(hosted_pid, hosted_child_pid);
    assert_ne!(
        hosted_pid,
        launcher.id(),
        "identity must name the resident host, not its launcher"
    );

    nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(i32::try_from(launcher.id()).expect("launcher pid")),
        nix::sys::signal::Signal::SIGKILL,
    )
    .expect("kill hosted parent");
    let outcome = wait_for_outcome(&outcome_path, &nonce);
    assert!(matches!(outcome, SupervisorHostOutcome::ParentLost { .. }));
    assert!(!hosted_journal.0.join("health/supervisor.ready").exists());
    assert!(!hosted_journal.0.join("health/supervisor.pid").exists());
    let _ = launcher.wait();
}

#[test]
fn ac6_boot_order_is_identity_then_socket_then_ready() {
    let journal = TempJournal::new();
    assert!(journal.system_test_child().exists());
    let mut child = start(&journal);
    let socket = journal.0.join("health/callosum.sock");
    let pid = journal.0.join("health/supervisor.pid");
    let start_time = journal.0.join("health/supervisor.start_time");
    let ready = journal.0.join("health/supervisor.ready");
    let mut first_pid = None;
    let mut first_start_time = None;
    let mut first_socket = None;
    let mut first_ready = None;
    for tick in 0..1_600 {
        if first_pid.is_none() && pid.exists() {
            first_pid = Some(tick);
        }
        if first_start_time.is_none() && start_time.exists() {
            first_start_time = Some(tick);
        }
        if first_socket.is_none() && socket.exists() {
            first_socket = Some(tick);
        }
        if first_ready.is_none() && ready.exists() {
            first_ready = Some(tick);
        }
        if first_ready.is_some() {
            break;
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            let mut stderr = String::new();
            if let Some(mut pipe) = child.stderr.take() {
                pipe.read_to_string(&mut stderr)
                    .expect("read supervisor stderr");
            }
            panic!("supervisor exited during boot: {status}; stderr: {stderr}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    let first_pid = first_pid.expect("pid appeared");
    let first_start_time = first_start_time.expect("start-time appeared");
    let first_socket = first_socket.expect("socket appeared");
    let first_ready = first_ready.expect("ready appeared");
    assert!(first_pid <= first_socket, "pid must precede socket");
    assert!(
        first_start_time <= first_socket,
        "start time must precede socket"
    );
    assert!(first_socket <= first_ready, "socket must precede ready");
}

#[test]
fn schedules_are_reconciled_before_the_scheduler_loads() {
    // An installed journal carries a retired maintenance entry and an
    // operator-authored entry; the built-in entries and a registry routine are
    // absent. Boot must prune the retired name, register every built-in and
    // every registry routine this host can run, and leave the operator's entry byte-for-byte as
    // written, without any manual sync.
    let journal = TempJournal::new();
    let operator_entry = serde_json::json!({
        "cmd": ["journal", "heartbeat"],
        "every": "weekly",
        "enabled": false,
        "note": "operator-authored"
    });
    fs::write(
        journal.0.join("config/schedules.json"),
        serde_json::json!({
            "daily_time": "00:15",
            "weekly_time": "03:15",
            "maintenance:timeline:rollup": {
                "cmd": ["journal", "maintenance", "run", "timeline:rollup", "--commit"],
                "every": "daily",
                "enabled": true,
                "max_runtime": "60m"
            },
            "operator:custom": operator_entry,
        })
        .to_string(),
    )
    .expect("seed schedules");

    let mut child = start(&journal);
    let ready = journal.0.join("health/supervisor.ready");
    for _ in 0..1_600 {
        if ready.exists() {
            break;
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            let mut stderr = String::new();
            if let Some(mut pipe) = child.stderr.take() {
                pipe.read_to_string(&mut stderr)
                    .expect("read supervisor stderr");
            }
            panic!("supervisor exited during boot: {status}; stderr: {stderr}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(ready.exists(), "supervisor did not reach readiness");

    let raw: serde_json::Value = serde_json::from_slice(
        &fs::read(journal.0.join("config/schedules.json")).expect("schedules"),
    )
    .expect("schedules JSON");
    assert!(
        raw.get("maintenance:timeline:rollup").is_none(),
        "retired maintenance entry must be pruned at boot"
    );
    assert_eq!(
        raw["operator:custom"], operator_entry,
        "operator-authored entries are never rewritten"
    );
    assert_eq!(raw["daily_time"], "00:15");
    let routines = solstone_core_maintenance::registry::routines();
    assert!(!routines.is_empty());
    for routine in routines {
        let entry = &raw[format!("maintenance:{}", routine.id)];
        if solstone_core_maintenance::schedule_sync::host_unscheduled().contains(&routine.id) {
            assert!(
                entry.is_null(),
                "{} cannot run on this host and must not be scheduled",
                routine.id
            );
            continue;
        }
        assert_eq!(
            entry["cmd"],
            serde_json::json!(["solstone", "journal", "maintenance", "run", routine.id]),
            "registry routine {} must be scheduled after boot",
            routine.id
        );
        assert_eq!(entry["enabled"], true, "{}", routine.id);
    }
    for (name, cmd, every) in [
        (
            "heartbeat",
            &["solstone", "journal", "heartbeat"][..],
            "daily",
        ),
        (
            "weekly-agents",
            &["solstone", "journal", "think", "--weekly", "-v"][..],
            "weekly",
        ),
        (
            "cadence",
            &["solstone", "journal", "think", "--cadence"][..],
            "5m",
        ),
        (
            "brain",
            &["solstone", "journal", "brain", "refresh"][..],
            "daily",
        ),
        (
            "facet-candidates",
            &["solstone", "journal", "facet-candidates"][..],
            "weekly",
        ),
        (
            "rebuild-edges",
            &["solstone", "journal", "indexer", "--rebuild-edges"][..],
            "weekly",
        ),
    ] {
        assert_eq!(
            raw[name]["cmd"],
            serde_json::json!(cmd),
            "built-in {name} must be scheduled after boot"
        );
        assert_eq!(raw[name]["every"], every, "{name}");
        assert_eq!(raw[name]["enabled"], true, "{name}");
    }
    // Entries that first appeared at this boot start at their next cadence
    // mark; the boot catch-up must not have submitted any of them. The
    // five-minute cadence entry is excluded here because a minute boundary can
    // legitimately pass during this test.
    if let Ok(bytes) = fs::read(journal.0.join("health/scheduler.json")) {
        let state: serde_json::Value = serde_json::from_slice(&bytes).expect("scheduler state");
        let submitted = state
            .as_object()
            .map(|entries| {
                entries
                    .keys()
                    .filter(|name| {
                        name.starts_with("maintenance:")
                            || matches!(
                                name.as_str(),
                                "heartbeat"
                                    | "weekly-agents"
                                    | "brain"
                                    | "facet-candidates"
                                    | "rebuild-edges"
                            )
                    })
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        assert!(
            submitted.is_empty(),
            "fresh schedule entries were submitted at boot: {submitted:?}"
        );
    }
}

/// Run the supervisor until it is ready and `settled`, then shut it down.
fn boot_until(journal: &TempJournal, what: &str, settled: impl Fn() -> bool) {
    let mut child = start(journal);
    let ready = journal.0.join("health/supervisor.ready");
    let deadline = Instant::now() + Duration::from_secs(120);
    while !(ready.exists() && settled()) {
        assert!(Instant::now() < deadline, "{what} never happened");
        if let Some(status) = child.try_wait().expect("supervisor status") {
            // The last run can still be closing: it says to try again.
            assert_eq!(status.code(), Some(75), "supervisor exited before {what}");
            thread::sleep(Duration::from_millis(200));
            child = start(journal);
        }
        thread::sleep(Duration::from_millis(20));
    }
    child
        .shutdown_and_wait(Duration::from_secs(30))
        .expect("supervisor stops");
}

#[test]
fn a_booted_supervisor_moves_the_zips_of_finished_merges_to_the_trash_once() {
    let journal = TempJournal::new();
    let imports = journal.0.join("imports");
    let (first, second) = ("20261103_120000", "20261104_120000");
    let zip = |id: &str| imports.join(id).join("made-up.zip");
    for id in [first, second] {
        fs::create_dir_all(imports.join(id)).expect("import folder");
        fs::write(zip(id), format!("the ZIP of {id}")).expect("upload");
        fs::write(
            imports.join(id).join("import.json"),
            serde_json::json!({
                "source_type": "journal_archive",
                "original_filename": "made-up.zip",
                "file_path": zip(id),
                "merge_summary": {"imports_skipped": 0, "entity_links_skipped": 0},
                "attempt": {
                    "attempt_id": format!("{id}-1"), "generation": 1,
                    "started_at_ms": 1_000, "finished_at_ms": 2_000, "state": "completed",
                },
            })
            .to_string(),
        )
        .expect("import record");
    }
    // The second one's import is busy, so the first boot can't finish the pass.
    let busy = solstone_core_import::hold_import_lock(&journal.0, second).expect("import lock");
    boot_until(&journal, "the first ZIP leaving", || !zip(first).exists());
    let trash = journal.0.join(".trash");
    let item = fs::read_dir(&trash)
        .expect("trash")
        .map(|entry| entry.expect("trash entry").path())
        .find(|path| path.join("item.json").is_file())
        .expect("one item");
    let held = item.join("files/imports").join(first).join("made-up.zip");
    assert!(held.is_file() && zip(second).is_file());

    // Taken back, as a recover leaves it: in place, and no item.
    fs::rename(&held, zip(first)).expect("put the ZIP back");
    fs::remove_dir_all(&item).expect("drop the item");
    drop(busy);
    let note = journal.0.join("config/merged-zips.json");
    boot_until(&journal, "the pass finishing", || {
        fs::read(&note).is_ok_and(|bytes| {
            serde_json::from_slice::<serde_json::Value>(&bytes)
                .is_ok_and(|note| note["done"] == true)
        })
    });
    assert!(!zip(second).exists(), "the second boot settles the other");
    assert!(zip(first).is_file(), "what came back stays");
}

#[test]
fn a_booted_supervisor_reaps_decoded_audio_a_killed_analysis_left_behind() {
    // A process killed mid-analysis or mid-merge leaves a segment's decoded
    // audio outside its own cleanup. The running supervisor must remove every
    // such leftover without being asked, and leave in-flight scratch alone.
    let journal = TempJournal::new();
    let temp = journal.0.join("process-temp");
    fs::create_dir_all(&temp).expect("process temp root");
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let planted = |root: &Path, name: &str, modified: SystemTime| {
        let path = root.join(name);
        fs::create_dir_all(&path).expect("plant scratch");
        fs::write(path.join("audio.f32le"), [0_u8; 8]).expect("plant audio");
        fs::File::open(&path)
            .expect("open scratch")
            .set_times(fs::FileTimes::new().set_modified(modified))
            .expect("age scratch");
        path
    };
    let killed = UNIX_EPOCH + Duration::from_secs(86_400);
    let leftovers = [
        // The speakers root is fixed, not the process temp root.
        planted(
            Path::new("/var/tmp"),
            &format!(
                "solstone-speakers-analyze-boot-reap-{}-{stamp}",
                std::process::id()
            ),
            killed,
        ),
        planted(&temp, "solstone-transcribe-vad-killed", killed),
        planted(&temp, "solstone-ced-analyze-killed", killed),
        planted(
            &journal.0.join("imports/archive-merge-work"),
            "extract-killed",
            killed,
        ),
        planted(
            &journal
                .0
                .join("imports/archive-merge-work/runs/killed/staged-publish"),
            "chronicle",
            killed,
        ),
    ];
    let in_flight = planted(&temp, "solstone-transcribe-vad-live", SystemTime::now());

    let mut command = supervisor_command(&journal, None, None);
    command.env("TMPDIR", &temp);
    let mut child = SupervisorGuard::new(command.spawn().expect("supervisor starts"));
    let ready = journal.0.join("health/supervisor.ready");
    let deadline = Instant::now() + Duration::from_secs(30);
    while leftovers.iter().any(|path| path.exists()) && Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited before reaping: {status}");
        }
        thread::sleep(Duration::from_millis(20));
    }
    let remaining: Vec<_> = leftovers.iter().filter(|path| path.exists()).collect();
    for path in &remaining {
        let _ = fs::remove_dir_all(path);
    }
    assert!(ready.exists(), "supervisor did not reach readiness");
    assert!(
        remaining.is_empty(),
        "leftovers survived boot: {remaining:?}"
    );
    assert!(
        in_flight.exists(),
        "in-flight scratch must survive the sweep"
    );
}

#[test]
fn ac7_second_instance_refused_first_survives() {
    let journal = TempJournal::new();
    let mut first = start(&journal);
    wait_for_socket(&mut first, &journal.0.join("health/callosum.sock"));
    let pid = fs::read_to_string(journal.0.join("health/supervisor.pid"))
        .expect("pid")
        .trim()
        .parse::<i32>()
        .expect("numeric pid");
    let mut command = Command::new(journal.core_binary());
    command
        .args(["supervisor", "--journal"])
        .arg(&journal.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env("HOME", super::installation_binding::admit_for(&journal.0))
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        );
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    let second = command.status().expect("second supervisor runs");
    // The singleton journal admission precedes speakers-generation
    // acquisition on Unix, so a real first supervisor produces the ordinary
    // already-running refusal without probing its inherited child lease.
    assert_eq!(second.code(), Some(75));
    assert!(nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), None).is_ok());
    assert!(first.try_wait().expect("first status").is_none());
}

#[test]
fn two_empty_journal_boots_never_both_reach_readiness() {
    let journal = TempJournal::new();
    let mut first = start(&journal);
    let first_pid = first.id();
    let mut second = start(&journal);
    let second_pid = second.id();
    let ready = journal.0.join("health/supervisor.ready");

    for _ in 0..1_600 {
        if ready.exists() {
            let admitted_pid: u32 = fs::read_to_string(journal.0.join("health/supervisor.pid"))
                .expect("ready supervisor pid")
                .trim()
                .parse()
                .expect("numeric ready supervisor pid");
            assert!(
                admitted_pid == first_pid || admitted_pid == second_pid,
                "only one of the two competing supervisors may publish readiness"
            );
            let loser = if admitted_pid == first_pid {
                &mut second
            } else {
                &mut first
            };
            for _ in 0..200 {
                if loser.try_wait().expect("loser status").is_some() {
                    return;
                }
                thread::sleep(Duration::from_millis(5));
            }
            panic!("the non-ready competing supervisor remained live");
        }

        let first_exited = first.try_wait().expect("first status").is_some();
        let second_exited = second.try_wait().expect("second status").is_some();
        if first_exited && second_exited {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("competing supervisors did not settle");
}

#[test]
fn ac8_live_foreign_writer_blocks_boot_without_pid() {
    let journal = TempJournal::new();
    let (heartbeat_path, heartbeat_body) = foreign_heartbeat(&journal);
    age_heartbeat_with_startup_cushion(&heartbeat_path);
    let renewal =
        renew_heartbeat_when_wait_marker_appears(&journal, heartbeat_path, heartbeat_body);
    let stderr_path = journal.0.join("ac8-supervisor.stderr");
    let stderr_file = fs::File::create(&stderr_path).expect("supervisor stderr file");
    let mut command = Command::new(journal.core_binary());
    command
        .args(["supervisor", "--journal"])
        .arg(&journal.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file))
        .env("SOLSTONE_LOCAL_BINARY", journal.system_test_child())
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env("HOME", super::installation_binding::admit_for(&journal.0))
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            journal.system_test_child(),
        );
    speakers_analyze_stub::apply(&mut command);
    command.env(
        "SOLSTONE_SPEAKERS_ANALYZE_BINARY",
        journal.system_test_child(),
    );
    let status = wait_for_bounded_status(
        SupervisorGuard::new(command.spawn().expect("supervisor runs")),
        Duration::from_secs(30),
    );
    renewal.join().expect("foreign heartbeat renewal");
    let stderr = fs::read(stderr_path).expect("supervisor stderr");
    assert_eq!(status.code(), Some(75));
    assert!(String::from_utf8_lossy(&stderr).contains(
        "a recent heartbeat from another run is present.\nthe solstone app did not start while that heartbeat was still present.\nwait a moment, then try again."
    ));
    assert!(!journal.0.join("health/supervisor.pid").exists());
}

fn wait_for_backoff_record(
    child: &mut SupervisorGuard,
    journal: &TempJournal,
    minimum_attempts: u64,
) -> serde_json::Value {
    let backoff = journal.0.join("health/convey.backoff");
    for _ in 0..6_000 {
        if let Ok(body) = fs::read(&backoff) {
            let record: serde_json::Value = serde_json::from_slice(&body).expect("backoff JSON");
            if record["restart_attempts"].as_u64() >= Some(minimum_attempts) {
                return record;
            }
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited while convey retried: {status}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!(
        "convey.backoff did not reach {minimum_attempts} attempts: {}",
        backoff.display()
    );
}

#[test]
fn ac9_struggling_service_retries_indefinitely_without_ending_the_supervisor() {
    let prethreshold_journal = TempJournal::new();
    let prethreshold_attempts = prethreshold_journal.0.join("prethreshold-attempts");
    let prethreshold_argv = format!(
        "fail-count-then-park {} 4 1",
        prethreshold_attempts.display()
    );
    let mut prethreshold = start_with_convey_argv(&prethreshold_journal, Some(prethreshold_argv));
    for _ in 0..6_000 {
        if fs::read_to_string(&prethreshold_attempts)
            .ok()
            .is_some_and(|value| value.trim() == "5")
        {
            break;
        }
        if let Some(status) = prethreshold.try_wait().expect("supervisor status") {
            panic!("supervisor exited before the prethreshold fixture settled: {status}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        fs::read_to_string(&prethreshold_attempts)
            .expect("prethreshold fixture attempts")
            .trim(),
        "5",
        "the fixture must settle after exactly four short-lived exits"
    );
    assert!(
        !prethreshold_journal
            .0
            .join("health/convey.backoff")
            .exists(),
        "four short-lived exits must not publish a struggling record"
    );
    let _ = prethreshold.shutdown_and_wait(Duration::from_secs(5));

    let journal = TempJournal::new();
    let mut child = start_with_convey_argv(&journal, Some("always-exit".to_owned()));
    let first = wait_for_backoff_record(&mut child, &journal, 5);
    let first_attempts = first["restart_attempts"].as_u64().expect("attempt count");
    let refreshed = wait_for_backoff_record(&mut child, &journal, first_attempts.max(10) + 1);
    assert!(
        refreshed["restart_attempts"].as_u64() > Some(first_attempts),
        "the struggling record must refresh after the threshold"
    );
    assert_eq!(refreshed["exit_code"], 1);
    assert!(
        child.try_wait().expect("supervisor status").is_none(),
        "an indefinitely retrying service must not end the supervisor"
    );
    assert!(
        journal.0.join("health/supervisor.ready").exists(),
        "the live supervisor remains observable during a managed-service backoff"
    );
}

#[test]
fn tempfail_service_retries_indefinitely_at_its_distinct_cadence() {
    let journal = TempJournal::new();
    let mut child = start_with_convey_argv(&journal, Some("always-tempfail".to_owned()));
    let record = wait_for_backoff_record(&mut child, &journal, 10);
    assert_eq!(record["exit_code"], 75);
    assert!(
        child.try_wait().expect("supervisor status").is_none(),
        "tempfail retries must not end the supervisor"
    );
    assert!(journal.0.join("health/supervisor.ready").exists());
}

#[test]
fn struggling_backoff_clears_after_a_healthy_run() {
    let journal = TempJournal::new();
    let attempts = journal.0.join("healthy-reset-attempts");
    let argv = format!(
        "fail-count-then-healthy-exit-then-park {} 10 1",
        attempts.display()
    );
    let mut child = start_with_convey_argv(&journal, Some(argv));
    let record = wait_for_backoff_record(&mut child, &journal, 10);
    assert_eq!(record["restart_attempts"], 10);

    let backoff = journal.0.join("health/convey.backoff");
    for _ in 0..15_000 {
        let settled = fs::read_to_string(&attempts)
            .ok()
            .and_then(|value| value.trim().parse::<u32>().ok())
            .is_some_and(|count| count >= 12);
        if settled && !backoff.exists() {
            break;
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited before a healthy run cleared backoff: {status}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(
        !backoff.exists(),
        "a sixty-second healthy run must clear the struggling record"
    );
    assert!(child.try_wait().expect("supervisor status").is_none());
    assert!(journal.0.join("health/supervisor.ready").exists());
}

#[test]
fn struggling_backoff_clears_while_replacement_stays_running_without_extra_exit() {
    use std::io::{BufRead, BufReader};

    let journal = TempJournal::new();
    let attempts = journal.0.join("live-recovery-attempts");
    let mut child = start_with_convey_argv(
        &journal,
        Some(format!("fail-count-then-park {} 5 1", attempts.display())),
    );
    assert_eq!(
        wait_for_backoff_record(&mut child, &journal, 5)["restart_attempts"],
        5
    );
    let socket = journal.0.join("health/callosum.sock");
    wait_for_socket(&mut child, &socket);

    let connect_status = || {
        let stream = UnixStream::connect(&socket).expect("connect Callosum socket");
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .expect("timeout");
        BufReader::new(stream)
    };
    let next_status = |reader: &mut BufReader<UnixStream>, deadline: Instant| {
        let mut line = String::new();
        while Instant::now() < deadline {
            line.clear();
            assert!(reader.read_line(&mut line).expect("read line") > 0);
            let value: serde_json::Value = serde_json::from_str(&line).expect("Callosum JSON");
            if value["tract"] == "supervisor" && value["event"] == "status" {
                return value;
            }
        }
        panic!("timed out waiting for supervisor status");
    };
    let convey_pid = |status: &serde_json::Value| {
        status["services"].as_array().and_then(|rows| {
            rows.iter()
                .find(|row| row["name"] == "convey")
                .and_then(|row| row["pid"].as_u64())
        })
    };

    let mut reader = connect_status();
    let pre_deadline = Instant::now() + Duration::from_secs(30);
    let initial_pid = loop {
        let status = next_status(&mut reader, pre_deadline);
        let parked = fs::read_to_string(&attempts)
            .ok()
            .is_some_and(|value| value.trim() == "6");
        let in_backoff = status["crashed"].as_array().is_some_and(|rows| {
            rows.iter()
                .any(|row| row["name"] == "convey" && row["phase"] == "backoff")
        });
        if let Some(pid) = convey_pid(&status)
            && parked
            && in_backoff
        {
            break pid;
        }
    };

    let backoff = journal.0.join("health/convey.backoff");
    let recovery_deadline = Instant::now() + Duration::from_secs(90);
    loop {
        assert!(child.try_wait().expect("supervisor status").is_none());
        let status = next_status(&mut reader, recovery_deadline);
        if convey_pid(&status) == Some(initial_pid)
            && status["crashed"].as_array().is_some_and(Vec::is_empty)
            && !backoff.exists()
        {
            break;
        }
    }
    assert_eq!(fs::read_to_string(&attempts).expect("attempts").trim(), "6");

    let fresh = next_status(
        &mut connect_status(),
        Instant::now() + Duration::from_secs(10),
    );
    assert_eq!(convey_pid(&fresh), Some(initial_pid));
    assert_eq!(fresh["crashed"].as_array().map(Vec::len), Some(0));
    assert!(child.try_wait().expect("supervisor status").is_none());
    assert!(journal.0.join("health/supervisor.ready").exists());
}

#[test]
fn ac3_ac7_hosted_refusals_are_typed_and_leave_no_lifecycle_artifacts() {
    let unbound_journal = TempJournal::new();
    let unbound_home = super::installation_binding::admit_for(&unbound_journal.0);
    let record = super::installation_binding::admitted_record_path(&unbound_home);
    let marker = record
        .parent()
        .expect("record namespace")
        .join("adoption.marker");
    fs::remove_file(record).expect("remove admitted record");
    fs::remove_file(marker).expect("remove admitted marker");
    let (mut unbound, _, unbound_outcome, unbound_nonce) =
        start_hosted_with_home(&unbound_journal, unbound_home);
    let unbound_outcome = wait_for_outcome(&unbound_outcome, &unbound_nonce);
    let detail = match unbound_outcome {
        SupervisorHostOutcome::Refused {
            reason:
                SupervisorBootRefusal::InstallationBinding(InstallationBindingRefusal::LoadFailed(
                    detail,
                )),
        } => detail,
        outcome => panic!("expected installation binding refusal, got {outcome:?}"),
    };
    assert_eq!(detail, "saved binding: namespace record is missing");
    assert!(!unbound_journal.0.join("health/supervisor.pid").exists());
    assert!(!unbound_journal.0.join("health/supervisor.ready").exists());
    assert!(!unbound.wait().expect("unbound launcher wait").success());

    let conflict_journal = TempJournal::new();
    let (heartbeat_path, heartbeat_body) = foreign_heartbeat(&conflict_journal);
    age_heartbeat_with_startup_cushion(&heartbeat_path);
    let renewal =
        renew_heartbeat_when_wait_marker_appears(&conflict_journal, heartbeat_path, heartbeat_body);
    let (mut conflict, _, conflict_outcome, conflict_nonce) = start_hosted(&conflict_journal);
    let conflict_outcome = wait_for_outcome(&conflict_outcome, &conflict_nonce);
    renewal.join().expect("foreign heartbeat renewal");
    assert!(matches!(
        conflict_outcome,
        SupervisorHostOutcome::Refused {
            reason: SupervisorBootRefusal::AdmissionWaitTerminal
        }
    ));
    assert!(!conflict_journal.0.join("health/supervisor.pid").exists());
    assert!(!conflict_journal.0.join("health/supervisor.ready").exists());
    assert!(!conflict.wait().expect("conflict launcher wait").success());
}

#[test]
fn supervisor_installation_recovery_preserves_real_provider_causes() {
    let journal = TempJournal::new();

    let missing_home = supervisor_output(journal.core_binary(), journal.0.as_os_str(), None);
    assert_eq!(missing_home.status.code(), Some(75));
    assert!(missing_home.stdout.is_empty());
    assert_eq!(
        recovery_details(&missing_home.stderr),
        "home: HOME is not set"
    );

    let relative_home = supervisor_output(
        journal.core_binary(),
        journal.0.as_os_str(),
        Some(Path::new("relative-home")),
    );
    assert_eq!(relative_home.status.code(), Some(75));
    assert!(relative_home.stdout.is_empty());
    assert_eq!(
        recovery_details(&relative_home.stderr),
        "owner storage: home must be absolute"
    );

    let home = super::installation_binding::admit_for(&journal.0);
    super::installation_binding::corrupt_admitted_record_checksum(&home);
    let checksum_mismatch =
        supervisor_output(journal.core_binary(), journal.0.as_os_str(), Some(&home));
    assert_eq!(checksum_mismatch.status.code(), Some(75));
    assert!(checksum_mismatch.stdout.is_empty());
    assert_eq!(
        checksum_mismatch.stderr,
        b"this installation couldn't be verified.\n\
run `solstone journal setup` to check it. if setup finishes successfully, try again.\n\
details: saved binding: identity record checksum mismatch\n"
    );

    let journal_for_tokens = TempJournal::new();
    let token_home = super::installation_binding::admit_for(&journal_for_tokens.0);
    let relative_journal = supervisor_output(
        journal_for_tokens.core_binary(),
        OsStr::new("relative-journal"),
        Some(&token_home),
    );
    assert_eq!(relative_journal.status.code(), Some(75));
    assert_eq!(
        recovery_details(&relative_journal.stderr),
        "journal token: path must be absolute and NUL-free"
    );
    let overlong_journal = OsString::from(format!("/{}", "a".repeat(4096)));
    let overlong = supervisor_output(
        journal_for_tokens.core_binary(),
        overlong_journal.as_os_str(),
        Some(&token_home),
    );
    assert_eq!(overlong.status.code(), Some(75));
    assert_eq!(
        recovery_details(&overlong.stderr),
        "journal token: path exceeds 4096 bytes"
    );

    let different_journal = TempJournal::new();
    let mismatch = supervisor_output(
        different_journal.core_binary(),
        different_journal.0.as_os_str(),
        Some(&token_home),
    );
    assert_eq!(mismatch.status.code(), Some(75));
    assert_eq!(
        recovery_details(&mismatch.stderr),
        "the saved installation binding is for a different journal"
    );
}

#[test]
fn supervisor_installation_recovery_sanitizes_hostile_executable_paths() {
    let temporary = tempfile::Builder::new()
        .prefix("solstone-unmarked-executable-")
        .tempdir_in("/var/tmp")
        .expect("isolated marker-miss binary root");
    let binary = copied_binary(&temporary.path().join("bin"));
    let journal = TempJournal::new();
    let home = tempfile::Builder::new()
        .prefix("solstone-marker-miss-home-")
        .tempdir_in("/var/tmp")
        .expect("absolute marker-miss home");
    let marker_miss = supervisor_output(&binary, journal.0.as_os_str(), Some(home.path()));
    assert_eq!(marker_miss.status.code(), Some(75));
    assert_eq!(
        recovery_details(&marker_miss.stderr),
        format!(
            "installation root: could not resolve installation identity root from {}",
            binary.parent().expect("binary parent").display()
        )
    );

    let cases = [
        ("newline-control", "newline-\n-\x1b"),
        ("backslash", "backslash-\\-component"),
    ];
    for (name, component) in cases {
        let (_temporary, binary) = hostile_binary(component);
        let journal = TempJournal::new();
        let home = tempfile::Builder::new()
            .prefix("solstone-hostile-home-")
            .tempdir_in("/var/tmp")
            .expect("absolute hostile home");
        let output = supervisor_output(&binary, journal.0.as_os_str(), Some(home.path()));
        assert_eq!(output.status.code(), Some(75), "{name}");
        assert!(output.stdout.is_empty(), "{name}");
        let details = recovery_details(&output.stderr);
        assert!(
            details.starts_with(
                "installation root: could not resolve installation identity root from "
            ),
            "{name}: {details}"
        );
        match name {
            "newline-control" => {
                assert!(details.contains("\\n"), "{details}");
                assert!(details.contains("\\x1b"), "{details}");
                assert!(!details.contains('\n'), "{details}");
                assert!(!details.contains('\x1b'), "{details}");
            }
            "backslash" => {
                assert!(details.contains("\\\\"), "{details}");
                assert!(!details.contains("\\\\\\\\"), "{details}");
            }
            _ => unreachable!("known hostile path fixture"),
        }
    }

    let escaped_component = "\x1b".repeat(240);
    let temporary = tempfile::Builder::new()
        .prefix("solstone-hostile-executable-")
        .tempdir_in("/var/tmp")
        .expect("isolated oversized binary root");
    let mut binary_dir = temporary.path().to_path_buf();
    // Three 240-byte components leave room for Darwin's 1024-byte PATH_MAX
    // once the temporary-root prefix and the copied executable name are added,
    // while their escaped rendering is still well beyond the 2048-character
    // diagnostic cap exercised below.
    for _ in 0..3 {
        binary_dir.push(&escaped_component);
    }
    let binary = copied_binary(&binary_dir);
    let journal = TempJournal::new();
    let home = tempfile::Builder::new()
        .prefix("solstone-hostile-home-")
        .tempdir_in("/var/tmp")
        .expect("absolute hostile home");
    let output = supervisor_output(&binary, journal.0.as_os_str(), Some(home.path()));
    assert_eq!(output.status.code(), Some(75));
    assert!(output.stdout.is_empty());
    let details = recovery_details(&output.stderr);
    assert!(details.ends_with(TRUNCATION_MARKER));
    assert_eq!(details.chars().count(), 2048);
}

#[test]
fn pre_ready_startup_failure_clears_supervisor_identity() {
    let journal = TempJournal::new();
    fs::create_dir_all(journal.0.join("health/callosum.sock"))
        .expect("make callosum path non-removable");
    let mut child = start(&journal);
    let status = child.wait().expect("supervisor returns startup refusal");
    assert_eq!(status.code(), Some(75));
    assert!(!journal.0.join("health/supervisor.pid").exists());
    assert!(!journal.0.join("health/supervisor.start_time").exists());
    assert!(!journal.0.join("health/supervisor.ready").exists());
}

#[test]
fn pre_ready_convey_wait_renews_heartbeat_before_readiness() {
    let journal = TempJournal::new();
    let parked = journal.0.join("convey-parked");
    let mut child =
        start_with_convey_argv(&journal, Some(format!("ready-park {}", parked.display())));
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut first_heartbeat = None;
    loop {
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited during pre-ready renewal proof: {status}");
        }
        let heartbeat = fs::read_dir(journal.0.join("health/sync"))
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .find(|entry| {
                entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| name.starts_with("solstone-v2-"))
            })
            .and_then(|entry| fs::read(entry.path()).ok());
        if let Some(heartbeat) = heartbeat {
            match first_heartbeat.as_ref() {
                Some(first) if first != &heartbeat => {
                    assert!(
                        !journal.0.join("health/supervisor.ready").exists(),
                        "heartbeat renewal must happen while startup is still pre-ready"
                    );
                    break;
                }
                None => first_heartbeat = Some(heartbeat),
                Some(_) => {}
            }
        }
        assert!(
            Instant::now() < deadline,
            "pre-ready Convey wait did not renew its heartbeat"
        );
        thread::sleep(Duration::from_millis(2));
    }
    child
        .shutdown_and_wait(Duration::from_secs(5))
        .expect("supervisor shuts down after renewal proof");
}

#[test]
fn final_pre_ready_sync_refuses_an_interleaved_writer_without_convey() {
    let journal = TempJournal::new();
    let pause = journal.0.join("pause-before-final-sync");
    let mut child = start_paused_before_readiness_with_args(&journal, &pause, &["--no-convey"]);
    for _ in 0..1_600 {
        if pause.exists() {
            break;
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited before the final-sync pause: {status}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(pause.exists(), "supervisor reached the final-sync pause");
    let (foreign, _) = foreign_heartbeat(&journal);
    fs::write(format!("{}.go", pause.display()), b"go\n").expect("release final-sync pause");

    let status = child.wait().expect("supervisor returns sync refusal");
    assert_eq!(status.code(), Some(75));
    assert!(foreign.exists(), "foreign heartbeat is preserved");
    assert!(!journal.0.join("health/supervisor.ready").exists());
    assert!(!journal.0.join("health/supervisor.pid").exists());
    assert!(!journal.0.join("health/supervisor.start_time").exists());
}

#[test]
fn readiness_publication_failure_clears_heartbeat_and_supervisor_identity() {
    let journal = TempJournal::new();
    fs::write(
        journal.0.join("config/schedules.json"),
        serde_json::to_vec(&serde_json::json!({"pre-ready": {
            "cmd": [journal.system_test_child().display().to_string(), "lines"],
            "every": "1m"
        }}))
        .expect("schedule JSON"),
    )
    .expect("schedule fixture");
    fs::create_dir_all(journal.0.join("health/supervisor.ready"))
        .expect("make readiness target a directory");
    let pause = journal.0.join("pause-before-readiness");
    let mut child = start_paused_before_readiness(&journal, &pause);
    for _ in 0..1_600 {
        if pause.exists() {
            break;
        }
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited before the pre-readiness pause: {status}");
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(pause.exists(), "supervisor reached the pre-readiness pause");
    let direct_door_path = journal.0.join("health/direct-door.json");
    let direct_door = serde_json::from_slice::<serde_json::Value>(
        &fs::read(&direct_door_path).expect("boot-time direct-door record"),
    )
    .expect("direct-door JSON");
    let direct_port = u16::try_from(
        direct_door["port"]
            .as_u64()
            .expect("direct-door port is numeric"),
    )
    .expect("direct-door port fits u16");
    assert_eq!(
        publish_direct_door(
            &journal.0,
            0,
            DirectDoorOutcome::Bound { port: direct_port },
        )
        .expect("simulate Convey bound publication"),
        DirectDoorPublishResult::Published
    );
    let source = SystemProcessInstanceSource;
    let coordinator = ParentLossLedger::open(&journal.0)
        .expect("open parent-loss ledger")
        .active_generation()
        .expect("read active parent-loss generation")
        .expect("coordinator active generation")
        .coordinator
        .expect("coordinator identity");
    let rows = match source.census() {
        InstanceCensus::Complete(rows) | InstanceCensus::Incomplete(rows) => rows,
    };
    let app_instances = rows
        .into_iter()
        .filter(|row| row.ppid == child.id() && row.instance != coordinator)
        .map(|row| row.instance)
        .collect::<Vec<_>>();
    assert!(
        !app_instances.is_empty(),
        "the teardown proof must observe at least one started app fixture"
    );
    let scheduler = journal.0.join("health/scheduler.json");
    let scheduled_work_completed = fs::read(&scheduler)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .is_some_and(|value| value["pre-ready"]["last_status"] == "ok");
    assert!(
        !scheduled_work_completed,
        "pre-ready queue submissions must remain pending"
    );
    fs::write(format!("{}.go", pause.display()), b"go\n").expect("release readiness pause");
    let status = child.wait().expect("supervisor returns startup refusal");
    assert_eq!(status.code(), Some(75));
    assert!(!journal.0.join("health/supervisor.pid").exists());
    assert!(!journal.0.join("health/supervisor.start_time").exists());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(
            &fs::read(&direct_door_path).expect("withheld direct-door record")
        )
        .expect("withheld direct-door JSON"),
        serde_json::json!({"state": "withheld", "port": direct_port}),
        "pre-ready teardown must not leave a dead Convey door bound"
    );
    let sync_entries = fs::read_dir(journal.0.join("health/sync"))
        .expect("sync directory")
        .map(|entry| entry.expect("sync entry").file_name())
        .collect::<Vec<_>>();
    assert!(
        sync_entries.iter().all(|name| {
            !name
                .to_str()
                .is_some_and(|name| name.starts_with("solstone-v2-"))
        }),
        "a failed readiness publication must remove the retained self heartbeat"
    );
    for _ in 0..200 {
        if app_instances
            .iter()
            .all(|instance| matches!(source.observe(instance), InstanceVerdict::NotSameOrExited))
        {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("readiness refusal left an app fixture alive");
}

/// 🔴 The incident, reproduced. On 2026-09-15 a stop overran the service
/// manager's timeout and the control group was SIGKILLed: the supervisor and
/// its coordinator died together with the generation still open, and every
/// later start refused until an operator moved `health/parent-loss` aside.
///
/// Kill both authorities at once, mid-admission, with the admitted app
/// fixtures still running. The next start must boot with no operator action,
/// the abandoned generation must be closed with every admission proven exited
/// or retired, and the successor must be its own generation.
fn exercise_abandoned_generation_boots_unattended(systemd_scope_unit: Option<&str>) {
    let journal = TempJournal::new();
    let socket = journal.0.join("health/callosum.sock");
    let mut child = start_with_convey_argv_in(&journal, None, systemd_scope_unit);
    wait_for_socket(&mut child, &socket);

    // Callosum binds before the coordinator bootstraps and before any app is
    // admitted; wait until the generation is admitting, owns at least one app
    // fixture, and has COMPLETED at least one admission (a launcher-owned
    // `result.json` reading `admitted`), so the closure has a recorded exact
    // identity to prove exited or retire, not only a launch caught mid-flight.
    let ledger = ParentLossLedger::open(&journal.0).expect("open parent-loss ledger");
    let source = SystemProcessInstanceSource;
    let admitting_deadline = Instant::now() + Duration::from_secs(30);
    let (active, coordinator, admitted) = loop {
        if let Some(status) = child.try_wait().expect("supervisor status") {
            panic!("supervisor exited before admitting: {status}");
        }
        let admitting = ledger
            .active_generation()
            .expect("read active generation")
            .filter(|active| active.phase == ParentLossPhase::Admitting)
            .and_then(|active| active.coordinator.map(|coordinator| (active, coordinator)));
        if let Some((active, coordinator)) = admitting {
            let rows = match source.census() {
                InstanceCensus::Complete(rows) | InstanceCensus::Incomplete(rows) => rows,
            };
            let admitted = rows
                .into_iter()
                .filter(|row| row.ppid == active.supervisor.pid && row.instance != coordinator)
                .map(|row| row.instance)
                .collect::<Vec<_>>();
            let completed_admissions =
                fs::read_dir(ledger.generation_path(active.generation).join("admissions"))
                    .map(|entries| {
                        entries
                            .flatten()
                            .filter(|entry| {
                                fs::read(entry.path().join("result.json"))
                                    .ok()
                                    .and_then(|bytes| {
                                        serde_json::from_slice::<serde_json::Value>(&bytes).ok()
                                    })
                                    .is_some_and(|result| result["state"] == "admitted")
                            })
                            .count()
                    })
                    .unwrap_or(0);
            if !admitted.is_empty() && completed_admissions > 0 {
                break (active, coordinator, admitted);
            }
        }
        assert!(
            Instant::now() < admitting_deadline,
            "the first run never reached admission with an app fixture"
        );
        thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(
        active.supervisor.pid,
        child.id(),
        "the child is the supervisor itself"
    );

    let mut helper_child = Command::new(journal.system_test_child())
        .arg("sleep")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn helper child");
    let helper_instance = match source.inspect(helper_child.id()) {
        solstone_core_system::process::InspectResult::Present { instance, .. } => instance,
        other => panic!("helper child inspectable: {other:?}"),
    };
    let helper_launch_id =
        solstone_core_system::lifecycle::generate_helper_launch_id("task-worker")
            .expect("launch id");
    solstone_core_system::lifecycle::write_parent_loss_admission_intent(
        &journal.0,
        &solstone_core_system::lifecycle::AdmissionIntent::new(
            active.generation,
            &helper_launch_id,
            None,
            None,
        ),
    )
    .expect("write helper intent");
    let helper_identity = solstone_core_system::lifecycle::AdmissionIdentity {
        generation: active.generation,
        launch_id: helper_launch_id.clone(),
        instance: helper_instance,
        uid: nix::unistd::getuid().as_raw(),
        parent_launch_id: None,
    };
    solstone_core_system::lifecycle::write_parent_loss_admission_spawn_identity(
        &journal.0,
        &helper_identity,
    )
    .expect("write helper spawn identity");

    // Both authorities at once. Under the scope this is the control group;
    // otherwise two exact SIGKILLs, the coordinator first so it cannot
    // adjudicate the supervisor's death.
    match systemd_scope_unit {
        Some(unit) => {
            let status = Command::new("systemctl")
                .args(["--user", "kill", "--signal=KILL", &format!("{unit}.scope")])
                .status()
                .expect("systemctl kill runs");
            assert!(status.success(), "systemctl kill: {status}");
        }
        None => {
            for pid in [coordinator.pid, active.supervisor.pid] {
                nix::sys::signal::kill(
                    nix::unistd::Pid::from_raw(i32::try_from(pid).expect("pid fits")),
                    nix::sys::signal::Signal::SIGKILL,
                )
                .expect("SIGKILL");
            }
        }
    }
    let status = child.wait().expect("supervisor reaped");
    assert!(!status.success(), "the supervisor was killed: {status}");
    // One birth-checked `NotSameOrExited` is the proof; a second observation
    // can land after the pid is reused and read differently.
    let mut coordinator_gone = false;
    for _ in 0..400 {
        if matches!(
            source.observe(&coordinator),
            InstanceVerdict::NotSameOrExited
        ) {
            coordinator_gone = true;
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(
        coordinator_gone,
        "the coordinator must be gone before the second start"
    );
    assert!(
        matches!(
            read_parent_loss_outcome(&journal.0).expect("outcome"),
            ParentLossReaderOutcome::BootstrapRecoveryRequired {
                reason: BootstrapRecoveryReason::CoordinatorNotLive
                    | BootstrapRecoveryReason::CoordinatorUnverifiable,
                ..
            }
        ),
        "this is the wedge shape: an open generation whose coordinator is gone"
    );

    // The next start. The dead run's heartbeat is still fresh, so admission
    // waits out its window first; that is ordinary and bounded.
    let mut second = start(&journal);
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if UnixStream::connect(&socket).is_ok() {
            break;
        }
        if let Some(status) = second.try_wait().expect("second supervisor status") {
            let mut stderr = String::new();
            if let Some(mut pipe) = second.stderr.take() {
                let _ = pipe.read_to_string(&mut stderr);
            }
            let sync = fs::read_dir(journal.0.join("health/sync"))
                .map(|entries| {
                    entries
                        .flatten()
                        .map(|entry| {
                            let bytes = fs::read(entry.path()).unwrap_or_default();
                            format!(
                                "{} ({} bytes): {}",
                                entry.file_name().to_string_lossy(),
                                bytes.len(),
                                String::from_utf8_lossy(&bytes[..bytes.len().min(200)])
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_default();
            panic!(
                "the second start refused instead of closing the abandoned generation: {status}\n{stderr}\nhealth/sync:\n{sync}"
            );
        }
        assert!(
            Instant::now() < deadline,
            "the second start did not bind Callosum within the admission window"
        );
        thread::sleep(Duration::from_millis(20));
    }

    // As on the first run, the socket comes up before the successor's
    // coordinator has reserved its generation; wait for the reservation.
    let successor = loop {
        if let Some(status) = second.try_wait().expect("second supervisor status") {
            panic!("the second start exited after binding: {status}");
        }
        let reserved = ledger
            .active_generation()
            .expect("read successor generation")
            .filter(|successor| successor.generation != active.generation);
        if let Some(successor) = reserved {
            break successor;
        }
        assert!(
            Instant::now() < deadline,
            "the second start bound Callosum but never reserved a successor generation"
        );
        thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(successor.generation, active.generation + 1);
    let record = ledger
        .record(active.generation)
        .expect("read the abandoned record")
        .expect("the abandoned record is kept");
    assert_eq!(
        record.terminal,
        Some(ParentLossTerminalDisposition::Unresolved {
            reason: ParentLossUnresolvedReason::AuthoritiesLost,
        })
    );
    let closure = record.closure.expect("the closure is recorded");
    assert_eq!(closure.successor_generation, successor.generation);
    let summary = closure
        .summary
        .clone()
        .expect("the closure counts what it settled");
    assert!(
        summary.total() > 0,
        "the closure accounts for what the generation admitted"
    );
    // A control-group kill lands mid-launch as often as not: an intent with a
    // child that died before it acknowledged is the honest
    // `NeverAcknowledged` finding, and it never served. What may not appear
    // is a finding that left something live or unnamed.
    for admission in &closure.admissions {
        assert!(
            matches!(
                admission.finding,
                AdmissionFinding::Exited
                    | AdmissionFinding::Retired { .. }
                    | AdmissionFinding::NeverAcknowledged
            ),
            "every admission is proven exited, retired or never admitted: {admission:?}"
        );
    }
    assert!(
        summary.exited + summary.retired + summary.pid_reused_by_another_user > 0,
        "at least one admitted process was proven exited or retired: {summary:?}"
    );
    for instance in &admitted {
        assert!(
            matches!(source.observe(instance), InstanceVerdict::NotSameOrExited),
            "no app fixture of the dead generation survives the successor: {instance:?}"
        );
    }
    assert!(
        matches!(
            source.observe(&helper_instance),
            InstanceVerdict::NotSameOrExited
        ),
        "helper process of the dead generation survives the successor: {helper_instance:?}"
    );
    let _ = helper_child.wait();
    assert!(
        ledger.sealed_ledger_path(active.generation).is_file(),
        "the abandoned generation carries a sealed ledger"
    );

    let status = second
        .shutdown_and_wait(Duration::from_secs(60))
        .expect("second supervisor shuts down");
    assert!(status.success(), "clean shutdown: {status}");
}

#[test]
fn an_abandoned_generation_boots_unattended_after_both_authorities_are_killed() {
    exercise_abandoned_generation_boots_unattended(None);
}

/// A coordinator that refuses exits at once. The start says it stopped, not
/// that it missed a deadline, and the supervisor logs the coordinator's own
/// reason, which is otherwise lost with its stderr. The held lease stands in
/// for the last run's coordinator still being alive.
#[test]
fn a_coordinator_that_refuses_is_reported_as_stopped_with_its_reason_logged() {
    let journal = TempJournal::new();
    let ledger = ParentLossLedger::open(&journal.0).expect("open parent-loss ledger");
    let _last_run = ledger
        .acquire_coordinator_lease()
        .expect("take coordinator lease")
        .expect("lease is free");

    let output = supervisor_command(&journal, None, None)
        .output()
        .expect("supervisor runs");

    assert_eq!(output.status.code(), Some(75));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("details: a helper process stopped before it was ready\n"),
        "the refusal names a stop, not a timeout:\n{stderr}"
    );
    assert!(
        stderr.contains(
            "parent-loss coordinator stopped before it was ready (exit status 75): \
             bootstrap failed: another coordinator currently holds the lifecycle lease"
        ),
        "the coordinator's own reason reaches the supervisor log:\n{stderr}"
    );
}

/// The same incident under a transient `systemd --user` scope, killed through
/// the control group exactly as an installed unit's stop timeout does. Needs a
/// user systemd; run explicitly with `--ignored`.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs a running systemd --user manager; run with --ignored"]
fn an_abandoned_generation_boots_unattended_after_a_control_group_kill() {
    let unit = format!("solstone-abandoned-generation-{}", std::process::id());
    exercise_abandoned_generation_boots_unattended(Some(&unit));
}
