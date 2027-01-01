// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::time::timeout;

#[path = "support/installation_binding.rs"]
mod installation_binding;
#[path = "support/speakers_analyze_stub.rs"]
mod speakers_analyze_stub;
#[path = "support/supervisor_guard.rs"]
mod supervisor_guard;

use supervisor_guard::SupervisorGuard;

#[allow(dead_code)]
#[path = "support/await_outcome.rs"]
mod await_outcome;

use await_outcome::{PollState, WaitOutcome, WaitPolarity, await_outcome, await_outcome_async};

struct TempJournal(PathBuf);
impl TempJournal {
    fn new() -> Self {
        // A Mac's clock counts in microseconds, so tests that start together can read the same time.
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        // Keep the root short enough that `health/callosum.sock` remains below
        // macOS's sockaddr_un path limit even under its long per-user temp root.
        let root = std::env::temp_dir().join(format!("sj-shutdown-{stamp}-{sequence}"));
        fs::create_dir_all(root.join("config")).expect("config directory");
        fs::write(
            root.join("config/journal.json"),
            br#"{"setup":{"completed_at":1}}"#,
        )
        .expect("journal config");
        Self(root)
    }
}
impl Drop for TempJournal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn panic_for_wait(context: &str, outcome: WaitOutcome) {
    match outcome {
        WaitOutcome::Passed(_) => {}
        WaitOutcome::Failed { reason, metrics } => {
            panic!("{context}: {reason}; {}", metrics.describe());
        }
        WaitOutcome::Inconclusive(metrics) => {
            panic!(
                "SUPERVISOR_RACE_INCONCLUSIVE {context}: {}",
                metrics.describe()
            );
        }
    }
}

fn start(journal: &TempJournal) -> SupervisorGuard {
    let home = installation_binding::admit_for(&journal.0);
    let mut command = Command::new(env!("CARGO_BIN_EXE_solstone-core"));
    command
        .args(["supervisor", "--journal"])
        .arg(&journal.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .env(
            "SOLSTONE_LOCAL_BINARY",
            env!("CARGO_BIN_EXE_solstone-core-system-test-child"),
        )
        .env("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE", "1")
        .env("SOLSTONE_SUPERVISOR_APP_FIXTURE", "1")
        .env("HOME", home)
        .env(
            "SOLSTONE_SUPERVISOR_APP_BINARY",
            env!("CARGO_BIN_EXE_solstone-core-system-test-child"),
        );
    speakers_analyze_stub::apply(&mut command);
    SupervisorGuard::new(command.spawn().expect("supervisor starts"))
}

fn available_stderr(child: &mut SupervisorGuard) -> String {
    use nix::fcntl::{FcntlArg, OFlag, fcntl};
    let Some(pipe) = child.stderr.take() else {
        return String::new();
    };
    let flags = match fcntl(&pipe, FcntlArg::F_GETFL) {
        Ok(flags) => OFlag::from_bits_truncate(flags),
        Err(error) => return format!("stderr flags unavailable: {error}"),
    };
    if let Err(error) = fcntl(&pipe, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK)) {
        return format!("stderr nonblocking capture unavailable: {error}");
    }
    let mut bytes = Vec::new();
    let _ = pipe.take(16 * 1024).read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

fn wait_for(path: &std::path::Path, child: &mut SupervisorGuard) {
    // Parallel full suites can delay fixture-supervisor startup while native
    // test processes are exiting. Keep an eight-second readiness proof on every
    // host; the tests still measure shutdown against their separate deadlines.
    let (interval, iterations) = (Duration::from_millis(100), 80);
    let outcome = await_outcome(
        WaitPolarity::Positive,
        interval,
        iterations,
        Instant::now,
        || {
            if path.exists() {
                PollState::Held
            } else {
                match child.try_wait() {
                    Ok(Some(status)) => {
                        let stderr = available_stderr(child);
                        PollState::HardFail(format!(
                            "supervisor exited: {status}; stderr: {stderr}"
                        ))
                    }
                    Ok(None) => PollState::Pending,
                    Err(error) => PollState::HardFail(format!("supervisor status: {error}")),
                }
            }
        },
        thread::sleep,
    );
    let mut context = format!("{} did not appear", path.display());
    if !matches!(&outcome, WaitOutcome::Passed(_)) && child.stderr.is_some() {
        context.push_str(&format!("; stderr: {}", available_stderr(child)));
    }
    panic_for_wait(&context, outcome);
}

async fn receive_started(
    reader: &mut tokio::io::BufReader<tokio::net::unix::OwnedReadHalf>,
    reference: &str,
) -> i32 {
    loop {
        let mut line = String::new();
        let bytes = reader.read_line(&mut line).await.expect("event line");
        assert!(
            bytes > 0,
            "the connection closed before supervisor started event for {reference}"
        );
        let value: Value = serde_json::from_str(&line).expect("event JSON");
        if value["tract"] == "supervisor"
            && value["event"] == "started"
            && value["ref"] == reference
        {
            return value["pid"].as_i64().expect("process event pid") as i32;
        }
    }
}

async fn request_and_started(socket: &std::path::Path, cmd: Vec<String>, reference: &str) -> i32 {
    let stream = UnixStream::connect(socket).await.expect("connect Callosum");
    let (read, mut write) = stream.into_split();
    let mut reader = tokio::io::BufReader::new(read);
    let line = serde_json::to_vec(
        &json!({"tract":"supervisor","event":"request","cmd":cmd,"ref":reference}),
    )
    .expect("request JSON");
    write.write_all(&line).await.expect("request");
    write.write_all(b"\n").await.expect("frame");
    timeout(
        Duration::from_secs(8),
        receive_started(&mut reader, reference),
    )
    .await
    .expect("started event")
}

async fn seed_same_partition_backlog(
    socket: &std::path::Path,
    commands: &[Vec<String>],
) -> (i32, usize) {
    let stream = UnixStream::connect(socket).await.expect("connect Callosum");
    let (read, mut write) = stream.into_split();
    let mut reader = tokio::io::BufReader::new(read);
    for (index, cmd) in commands.iter().enumerate() {
        let line = serde_json::to_vec(&json!({
            "tract": "supervisor",
            "event": "request",
            "cmd": cmd,
            "ref": format!("backlog-{index}"),
        }))
        .expect("request JSON");
        write.write_all(&line).await.expect("request");
        write.write_all(b"\n").await.expect("frame");
    }

    timeout(Duration::from_secs(8), async {
        let mut running_pid = None;
        let mut queued_depth = 0;
        loop {
            let mut line = String::new();
            let bytes = reader.read_line(&mut line).await.expect("event line");
            assert!(bytes > 0, "connection closed while seeding backlog");
            let value: Value = serde_json::from_str(&line).expect("event JSON");
            if value["tract"] == "supervisor"
                && value["event"] == "started"
                && let Some(pid) = value["pid"].as_i64()
            {
                running_pid = Some(pid as i32);
            }
            if value["tract"] == "supervisor" && value["event"] == "queue" {
                queued_depth =
                    queued_depth.max(value["queued"].as_u64().expect("queue event depth") as usize);
            }
            if let Some(pid) = running_pid
                && queued_depth == commands.len() - 1
            {
                return (pid, queued_depth);
            }
        }
    })
    .await
    .expect("backlog reaches measured depth")
}
fn foreign_heartbeat(journal: &TempJournal) {
    let sync = journal.0.join("health/sync");
    fs::create_dir_all(&sync).expect("sync directory");
    fs::write(sync.join("foreign-host.check"), format!(
        r#"{{"schema":1,"machine_id":"foreign-machine","hostname":"foreign-host","pid":4242,"wall_time":"now","solstone_version":"1","interval_seconds":15,"journal_path":"{}"}}"#, journal.0.display()
    )).expect("foreign heartbeat");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ac14_shutdown_clears_lifecycle_in_order_and_reaps_task_child() {
    let journal = TempJournal::new();
    let ready_path = journal.0.join("task-ready");
    let mut child = start(&journal);
    let socket = journal.0.join("health/callosum.sock");
    let ready = journal.0.join("health/supervisor.ready");
    let pid_file = journal.0.join("health/supervisor.pid");
    wait_for(&ready, &mut child);
    let task_pid = request_and_started(
        &socket,
        vec![
            env!("CARGO_BIN_EXE_solstone-core-system-test-child").into(),
            "ready-sleep".into(),
            ready_path.display().to_string(),
            "30000".into(),
        ],
        "ac14-task",
    )
    .await;
    let outcome = await_outcome_async(
        WaitPolarity::Positive,
        Duration::from_millis(10),
        300,
        Instant::now,
        || {
            if ready_path.exists() {
                PollState::Held
            } else {
                PollState::Pending
            }
        },
        tokio::time::sleep,
    )
    .await;
    panic_for_wait("task child did not reach its ready point", outcome);
    assert!(ready_path.exists(), "task child reached its ready point");
    nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(child.id() as i32),
        nix::sys::signal::Signal::SIGTERM,
    )
    .expect("signal supervisor");
    let mut ready_removed = None;
    let mut pid_removed = None;
    let mut socket_removed = None;
    let mut status = None;
    let mut tick = 0;
    #[cfg(target_os = "macos")]
    let (shutdown_interval, shutdown_iterations) = (Duration::from_millis(100), 300);
    #[cfg(not(target_os = "macos"))]
    let (shutdown_interval, shutdown_iterations) = (Duration::from_millis(5), 6_000);
    let outcome = await_outcome_async(
        WaitPolarity::Positive,
        shutdown_interval,
        shutdown_iterations,
        Instant::now,
        || {
            let current_tick = tick;
            tick += 1;
            if ready_removed.is_none() && !ready.exists() {
                ready_removed = Some(current_tick);
            }
            if pid_removed.is_none() && !pid_file.exists() {
                pid_removed = Some(current_tick);
            }
            if socket_removed.is_none() && !socket.exists() {
                socket_removed = Some(current_tick);
            }
            match child.try_wait() {
                Ok(Some(exited)) => {
                    status = Some(exited);
                    if ready_removed.is_some() && pid_removed.is_some() && socket_removed.is_some()
                    {
                        PollState::Held
                    } else {
                        PollState::Pending
                    }
                }
                Ok(None) => PollState::Pending,
                Err(error) => PollState::HardFail(format!("supervisor status: {error}")),
            }
        },
        tokio::time::sleep,
    )
    .await;
    panic_for_wait("supervisor did not exit after SIGTERM", outcome);
    let status = status.expect("supervisor exit status");
    assert!(status.success(), "standard shutdown exits cleanly");
    assert!(ready_removed.expect("ready marker removed") <= pid_removed.expect("pid removed"));
    assert!(pid_removed.expect("pid removed") <= socket_removed.expect("socket removed"));
    assert!(!ready.exists(), "readiness clears before teardown");
    assert!(!pid_file.exists(), "normal shutdown clears identity");
    assert!(!socket.exists(), "bus is joined after child shutdown");
    assert!(
        nix::sys::signal::kill(nix::unistd::Pid::from_raw(task_pid), None).is_err(),
        "task child was reaped"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn standard_shutdown_under_real_queue_backlog_fits_launchd_boundary() {
    let journal = TempJournal::new();
    let mut child = start(&journal);
    let socket = journal.0.join("health/callosum.sock");
    let ready = journal.0.join("health/supervisor.ready");
    wait_for(&ready, &mut child);

    let ready_paths = (0..8)
        .map(|index| journal.0.join(format!("backlog-task-{index}.ready")))
        .collect::<Vec<_>>();
    let commands = ready_paths
        .iter()
        .map(|path| {
            vec![
                env!("CARGO_BIN_EXE_solstone-core-system-test-child").into(),
                "ready-sleep".into(),
                path.display().to_string(),
                "30000".into(),
            ]
        })
        .collect::<Vec<_>>();
    let (running_pid, queued_before) = seed_same_partition_backlog(&socket, &commands).await;
    assert_eq!(queued_before, 7, "one task runs and seven remain queued");
    let outcome = await_outcome_async(
        WaitPolarity::Positive,
        Duration::from_millis(10),
        300,
        Instant::now,
        || {
            if ready_paths[0].exists() {
                PollState::Held
            } else {
                PollState::Pending
            }
        },
        tokio::time::sleep,
    )
    .await;
    panic_for_wait("active backlog task did not reach ready point", outcome);

    let shutdown_started = Instant::now();
    nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(child.id() as i32),
        nix::sys::signal::Signal::SIGTERM,
    )
    .expect("signal supervisor");
    let status = timeout(Duration::from_secs(20), async {
        loop {
            if let Some(status) = child.try_wait().expect("supervisor status") {
                return status;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("supervisor exits inside launchd boundary");
    let elapsed = shutdown_started.elapsed();

    assert!(status.success(), "standard shutdown exits cleanly");
    assert!(
        elapsed < Duration::from_secs(15),
        "healthy backlog shutdown must fit the in-process budget: {elapsed:?}"
    );
    assert!(
        nix::sys::signal::kill(nix::unistd::Pid::from_raw(running_pid), None).is_err(),
        "the active task is reaped"
    );
    assert!(
        ready_paths[1..].iter().all(|path| !path.exists()),
        "queued tasks stay inert once shutdown begins"
    );
    eprintln!(
        "LIVE_BACKLOG_MEASUREMENT elapsed_ms={} queued_before={} queued_after=0 active_reaped=true queued_started=0 exit={}",
        elapsed.as_millis(),
        queued_before,
        status.code().unwrap_or_default(),
    );
}

/// After the supervisor process (its own root speakers-analyze generation
/// owner) is terminated and fully reaped, the lock it held is free again —
/// bounded containment releases it, and a new independent owner acquires
/// without lock-file deletion.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ac4_speakers_analyze_generation_is_free_after_bounded_shutdown() {
    let journal = TempJournal::new();
    let mut child = start(&journal);
    let ready = journal.0.join("health/supervisor.ready");
    wait_for(&ready, &mut child);
    let lock_path = journal
        .0
        .join("health/speakers-analyze/install-generation.lock");
    assert!(
        lock_path.exists(),
        "supervisor must have published its generation lock by readiness"
    );
    assert!(
        solstone_core_journal_io::acquire_file_lease(
            &lock_path,
            solstone_core_journal_io::LeaseOptions {
                attempts: 1,
                retry_max: Duration::ZERO,
                ..solstone_core_journal_io::LeaseOptions::default()
            },
        )
        .expect("lease probe does not error")
        .is_none(),
        "the running supervisor must still hold its own generation"
    );
    nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(child.id() as i32),
        nix::sys::signal::Signal::SIGTERM,
    )
    .expect("signal supervisor");
    let outcome = await_outcome_async(
        WaitPolarity::Positive,
        Duration::from_millis(5),
        6_000,
        Instant::now,
        || match child.try_wait() {
            Ok(Some(_)) => PollState::Held,
            Ok(None) => PollState::Pending,
            Err(error) => PollState::HardFail(format!("supervisor status: {error}")),
        },
        tokio::time::sleep,
    )
    .await;
    panic_for_wait("supervisor did not exit after SIGTERM", outcome);
    let outcome = await_outcome_async(
        WaitPolarity::Positive,
        Duration::from_millis(5),
        2_000,
        Instant::now,
        || match solstone_core_journal_io::acquire_file_lease(
            &lock_path,
            solstone_core_journal_io::LeaseOptions {
                attempts: 1,
                retry_max: Duration::ZERO,
                ..solstone_core_journal_io::LeaseOptions::default()
            },
        ) {
            Ok(Some(_)) => PollState::Held,
            Ok(None) => PollState::Pending,
            Err(error) => PollState::HardFail(format!("lease probe: {error}")),
        },
        tokio::time::sleep,
    )
    .await;
    panic_for_wait(
        "generation lock did not free after bounded supervisor shutdown",
        outcome,
    );
    assert!(
        lock_path.exists(),
        "reacquisition must not have required deleting the lock file"
    );
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| {
            payload
                .downcast_ref::<&str>()
                .map(|message| (*message).to_owned())
        })
        .expect("string panic")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn request_and_started_reports_closed_callosum_connection() {
    let journal = TempJournal::new();
    let mut child = start(&journal);
    let socket = journal.0.join("health/callosum.sock");
    wait_for(&journal.0.join("health/supervisor.ready"), &mut child);
    let stream = UnixStream::connect(&socket)
        .await
        .expect("connect Callosum");
    let (read, write) = stream.into_split();
    drop(write);
    let task = tokio::spawn(async move {
        let mut reader = tokio::io::BufReader::new(read);
        let _ = timeout(
            Duration::from_secs(8),
            receive_started(&mut reader, "eof-reference"),
        )
        .await
        .expect("started event");
    });
    let panic = task
        .await
        .expect_err("reader must panic on EOF")
        .into_panic();
    assert!(
        panic_message(panic)
            .contains("the connection closed before supervisor started event for eof-reference")
    );
}

#[test]
fn ac15_mid_tick_sync_conflict_exits_2_keeps_own_identity_and_heartbeat() {
    let journal = TempJournal::new();
    let mut child = start(&journal);
    let ready = journal.0.join("health/supervisor.ready");
    wait_for(&ready, &mut child);
    // The first immediate sync pass needs to establish its baseline before a
    // foreign writer can be classified as a mid-tick conflict.
    thread::sleep(Duration::from_secs(2));
    foreign_heartbeat(&journal);
    let status = child.wait().expect("wait sync conflict");
    assert_eq!(status.code(), Some(2));
    assert!(journal.0.join("health/supervisor.pid").exists());
    assert!(!ready.exists());
    let sync = fs::read_dir(journal.0.join("health/sync")).expect("sync directory");
    assert!(
        sync.filter_map(Result::ok)
            .any(|entry| entry.file_name() != "foreign-host.check")
    );
}

#[test]
fn unsafe_sync_entry_exits_tempfail_and_uses_non_conflict_cleanup() {
    let journal = TempJournal::new();
    let mut child = start(&journal);
    let ready = journal.0.join("health/supervisor.ready");
    wait_for(&ready, &mut child);
    // The initial scan establishes the tick baseline before the unsafe entry
    // is introduced; the following scan must fail closed rather than treating
    // the directory as an ignored non-heartbeat name.
    thread::sleep(Duration::from_secs(2));
    fs::create_dir(journal.0.join("health/sync/unsafe")).expect("unsafe sync entry");

    let status = child.wait().expect("wait complete scan failure");
    assert_eq!(status.code(), Some(75));
    assert!(!ready.exists(), "failure shutdown clears readiness");
    assert!(
        !journal.0.join("health/supervisor.pid").exists(),
        "non-conflict failure attempts normal identity cleanup"
    );
}
