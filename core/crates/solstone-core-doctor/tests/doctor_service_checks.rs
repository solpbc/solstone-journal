// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

use serde_json::{Map, json};
use solstone_core_callosum::{CallosumEnvelope, CallosumSocketServer};
use solstone_core_doctor::{
    args::DoctorArgs,
    checks::{journal_sync, service_running, task_pace},
    context::CheckContext,
    registry::{self, Battery},
    run,
    vocabulary::{Check, CheckResult, Platform, Severity, Status, results_failed},
};
use solstone_core_sense::{beacon::Health, memory::ThrottleState};
use solstone_core_system::lifecycle::{HeartbeatV2, RunId, WriterId, v2_heartbeat_filename};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::{
        fs::PermissionsExt,
        net::{UnixDatagram, UnixListener, UnixStream},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

const ACCEPT_BOUND: Duration = Duration::from_millis(250);
// Keep the harness scheduling envelope separate from the production timeout
// exercised by each check. Loaded CI hosts can delay the worker after the
// expected wire timeout has elapsed without changing the check's semantics.
const CHECK_RESULT_BOUND: Duration = Duration::from_secs(2);
const COMPLETE_STATUS_TIMEOUT: Duration = Duration::from_millis(250);
const WIRE_STATUS_TIMEOUT: Duration = Duration::from_millis(50);
const ISOLATED_BATTERY_BOUND: Duration = Duration::from_secs(10);
const HEALTHY_TASK_PACE_FRAME: &[u8] =
    br#"{"event":"status","tasks":[{"name":"index","slow":false}],"tract":"supervisor"}
"#;

fn context() -> (CheckContext, tempfile::TempDir) {
    let dir = tempfile::Builder::new()
        .prefix("sol-doctor-")
        .tempdir_in("/tmp")
        .expect("create staged test root exclusively");
    let root = dir.path();
    (
        CheckContext {
            report_form: solstone_core_doctor::vocabulary::ReportForm::Structured,
            home_dir: root.join("home"),
            install_bin_dir: root.join("install/bin"),
            journal_path: root.join("journal"),
            callosum_socket_path: root.join("journal/health/callosum.sock"),
            platform: Platform::Linux,
            now: "2026-01-01T00:00:00Z".parse::<jiff::Timestamp>().unwrap(),
            host_arch: "x86_64".into(),
            hostname: "test-host".into(),
            checkout_root: None,
            payload_root: None,
            port: 5015,
            service_status_timeout: Duration::from_millis(10),
            service_status_command_override: None,
            parakeet_server_probe_override: None,
            speakers_analyze_resolvers: None,
            vad_runtime_probe: None,
            free_space_bytes_override: None,
            journal_disk_status_probe: None,
            windows_service_probe: None,
        },
        dir,
    )
}

fn task_pace_check() -> Check {
    Check {
        name: "task_pace",
        severity: Severity::Advisory,
        platforms: &[Platform::Linux],
    }
}

fn service_running_check() -> Check {
    Check {
        name: "service_running",
        severity: Severity::Blocker,
        platforms: &[Platform::Linux],
    }
}

fn bind_listener(path: &Path) -> UnixListener {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create socket parent");
    }
    if path.exists() {
        fs::remove_file(path).expect("remove stale socket");
    }
    UnixListener::bind(path).expect("bind callosum socket")
}

fn spawn_result<T, F>(work: F) -> mpsc::Receiver<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (tx, rx) = mpsc::sync_channel(0);
    thread::spawn(move || {
        let _ = tx.send(work());
    });
    rx
}

fn accept_stream(listener: UnixListener) -> UnixStream {
    let (ready_tx, ready_rx) = mpsc::sync_channel(0);
    thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accept doctor client");
        let _ = ready_tx.send(stream);
    });
    ready_rx
        .recv_timeout(ACCEPT_BOUND)
        .expect("receipted accept")
}

fn write_exact(stream: &mut UnixStream, payload: &[u8]) {
    stream.write_all(payload).expect("write frame bytes");
    stream.flush().ok();
}

fn recv_result<T>(rx: mpsc::Receiver<T>, bound: Duration) -> T {
    rx.recv_timeout(bound).expect("check finished")
}

fn install_linux_unit(context: &CheckContext) {
    let unit = context
        .home_dir
        .join(".config/systemd/user/solstone.service");
    fs::create_dir_all(unit.parent().expect("unit parent")).expect("create unit parent");
    fs::write(&unit, b"x").expect("write service unit");
}

fn write_script(path: &Path, body: &str) {
    fs::write(path, body).expect("write override script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod override script");
}

struct BoundedProcessGroup {
    child: Option<Child>,
    group: nix::unistd::Pid,
}

impl BoundedProcessGroup {
    fn spawn(mut command: Command) -> Self {
        command.process_group(0);
        let child = command.spawn().expect("spawn isolated doctor battery");
        let group = nix::unistd::Pid::from_raw(
            i32::try_from(child.id()).expect("doctor battery PID fits process-group ID"),
        );
        Self {
            child: Some(child),
            group,
        }
    }

    fn wait_bounded(&mut self, timeout: Duration) -> ExitStatus {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self
                .child
                .as_mut()
                .expect("owned doctor battery")
                .try_wait()
                .expect("poll isolated doctor battery")
            {
                self.terminate_group();
                self.child.take();
                self.assert_group_gone();
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "isolated doctor battery exceeded {timeout:?}"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn terminate_group(&self) {
        match nix::sys::signal::killpg(self.group, nix::sys::signal::Signal::SIGKILL) {
            Ok(()) | Err(nix::errno::Errno::ESRCH) => {}
            Err(error) => panic!("terminate isolated doctor battery group: {error}"),
        }
    }

    fn assert_group_gone(&self) {
        let deadline = Instant::now() + Duration::from_millis(500);
        loop {
            match nix::sys::signal::killpg(self.group, None::<nix::sys::signal::Signal>) {
                Err(nix::errno::Errno::ESRCH) => return,
                Ok(()) | Err(nix::errno::Errno::EPERM) if Instant::now() < deadline => {
                    thread::sleep(Duration::from_millis(5));
                }
                Ok(()) | Err(nix::errno::Errno::EPERM) => {
                    panic!("isolated doctor battery group survived cleanup")
                }
                Err(error) => panic!("inspect isolated doctor battery group: {error}"),
            }
        }
    }
}

impl Drop for BoundedProcessGroup {
    fn drop(&mut self) {
        if self.child.is_some() {
            self.terminate_group();
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.assert_group_gone();
    }
}

fn shell_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\"'\"'"))
}

struct DescendantRelease {
    release_socket: PathBuf,
}

impl DescendantRelease {
    fn release(&self) {
        let Ok(socket) = UnixDatagram::unbound() else {
            return;
        };
        if socket.connect(&self.release_socket).is_ok() {
            let _ = socket.send(b"release");
        }
    }
}

impl Drop for DescendantRelease {
    fn drop(&mut self) {
        self.release();
    }
}

fn descendant_survives_cleanup_bound(lifetime_socket: &Path) -> bool {
    let deadline = Instant::now() + Duration::from_millis(300);
    loop {
        if UnixStream::connect(lifetime_socket).is_err() {
            return false;
        }
        if Instant::now() >= deadline {
            return true;
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn parakeet_unreachable_probe(_: &Path, _: Duration) -> Result<(), String> {
    Err("fixture unreachable".into())
}

fn speakers_binary_missing() -> Result<PathBuf, String> {
    Err("fixture helper missing".into())
}

fn speakers_model_ready(_: &str) -> Result<PathBuf, solstone_core_transcribe::TranscribeError> {
    Ok("/fixture/model.onnx".into())
}

fn journal_disk_status_ok(_: &Path) -> Option<solstone_core_system_health::JournalDiskStatus> {
    Some(solstone_core_system_health::JournalDiskStatus {
        free_bytes: 50_000_000_000,
        total_bytes: 100_000_000_000,
        floor_bytes: 20_000_000_000,
        percent_used: 50,
        low: false,
    })
}

fn poison_battery_context(root: &Path) -> CheckContext {
    let journal_path = root.join("journal");
    fs::create_dir_all(&journal_path).expect("create poison-battery journal");
    fs::set_permissions(&journal_path, fs::Permissions::from_mode(0o700))
        .expect("make poison-battery journal private");
    CheckContext {
        report_form: solstone_core_doctor::vocabulary::ReportForm::Structured,
        home_dir: root.join("home"),
        install_bin_dir: root.join("install/bin"),
        journal_path,
        callosum_socket_path: root.join("journal/health/callosum.sock"),
        platform: Platform::Linux,
        now: "2026-01-01T00:00:00Z".parse::<jiff::Timestamp>().unwrap(),
        host_arch: "x86_64".into(),
        hostname: "fixture-host".into(),
        checkout_root: None,
        payload_root: None,
        port: 5015,
        service_status_timeout: Duration::from_millis(1),
        service_status_command_override: None,
        parakeet_server_probe_override: Some(parakeet_unreachable_probe),
        speakers_analyze_resolvers: Some((speakers_binary_missing, speakers_model_ready)),
        vad_runtime_probe: None,
        free_space_bytes_override: None,
        journal_disk_status_probe: Some(journal_disk_status_ok),
        windows_service_probe: None,
    }
}

fn verdicts(rows: &[CheckResult]) -> BTreeMap<&str, Status> {
    rows.iter().map(|row| (row.name, row.status)).collect()
}

fn run_poison_battery_child(root: &Path) {
    let context = poison_battery_context(root);
    let journal = run(
        &DoctorArgs {
            verbose: false,
            json: false,
            jsonl: false,
            port: 5015,
            readiness: false,
        },
        &context,
    );
    let readiness = run(
        &DoctorArgs {
            readiness: true,
            ..DoctorArgs {
                verbose: false,
                json: false,
                jsonl: false,
                port: 5015,
                readiness: false,
            }
        },
        &context,
    );
    assert!(
        journal
            .iter()
            .chain(&readiness)
            .all(|row| row.execution_error.is_none()),
        "poison battery must complete every native check without an execution error"
    );
    assert_eq!(
        verdicts(&journal),
        BTreeMap::from([
            ("disk_space", Status::Skip),
            ("journal_disk_space", Status::Ok),
            ("config_dir_readable", Status::Ok),
            ("journal_dir_writable", Status::Ok),
            ("storage_privacy", Status::Ok),
            ("supervisor_conflict", Status::Skip),
            ("service_identity", Status::Skip),
            ("service_running", Status::Skip),
            ("journal_sync", Status::Ok),
            // No whole-journal inspection has reported for this empty journal.
            ("journal_caught_up", Status::Warn),
            ("journal_durability", Status::Ok),
            ("search_index", Status::Ok),
            ("backup_status", Status::Skip),
            ("journal_sources_readable", Status::Skip),
            ("task_pace", Status::Skip),
            ("sense_dispatch", Status::Warn),
            ("brain", Status::Warn),
            ("capture_health", Status::Skip),
            ("client_binding", Status::Ok),
            ("client_delivery_stall", Status::Skip),
            ("client_ingest_health", Status::Skip),
            ("device_day_listing", Status::Skip),
            ("facet_routing", Status::Skip),
            ("client_transport_refusal", Status::Skip),
            ("orphan_segment_pdf", Status::Skip),
            ("launchd_stale_plist", Status::Skip),
            ("default_stt_ready", Status::Warn),
            ("parakeet_cpp_stt_ready", Status::Skip),
            ("speakers_analyze_installation", Status::Fail),
            ("vad_runtime_ready", Status::Fail),
            ("skill_state", Status::Skip),
            ("task_queue_holds", Status::Ok),
            ("unretryable_transcribe_input", Status::Ok),
        ])
    );
    assert_eq!(
        verdicts(&readiness),
        BTreeMap::from([
            ("local_bin_solstone_reachable", Status::Warn),
            ("disk_space", Status::Skip),
            ("journal_dir_writable", Status::Ok),
            ("default_stt_ready", Status::Warn),
            ("parakeet_cpp_stt_ready", Status::Skip),
            ("speakers_analyze_installation", Status::Fail),
            ("vad_runtime_ready", Status::Fail),
        ])
    );
}

fn service_running_from_status(crashed: serde_json::Value) -> CheckResult {
    let (mut context, _root) = context();
    install_linux_unit(&context);
    context.service_status_timeout = COMPLETE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let socket_path = context.callosum_socket_path.clone();
    let result_rx = spawn_result(move || {
        service_running::run(&context, service_running_check()).expect("service check")
    });
    let mut stream = accept_stream(listener);
    let mut frame = serde_json::json!({
        "tract": "supervisor",
        "event": "status",
        "crashed": crashed,
    })
    .to_string()
    .into_bytes();
    frame.push(b'\n');
    write_exact(&mut stream, &frame);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    drop(stream);
    fs::remove_file(socket_path).expect("remove callosum fixture socket");
    row
}

#[test]
fn ac15_service_running_receives_ok_and_crash_status_over_callosum() {
    let ok = service_running_from_status(serde_json::json!([]));
    assert_eq!(ok.status, Status::Ok);
    assert_eq!(ok.detail, "journal service is running");

    let crash = service_running_from_status(serde_json::json!([{
        "name": "foo",
        "restart_attempts": 3,
    }]));
    assert_eq!(crash.status, Status::Fail);
    assert!(
        crash
            .detail
            .contains("crash-loop: foo (3 restart attempts)")
    );
    assert_eq!(
        crash.fix.as_deref(),
        Some("run solstone journal service logs")
    );
}

#[test]
fn callosum_complete_frame_status_consumed() {
    let (mut context, _root) = context();
    context.service_status_timeout = COMPLETE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let started = Instant::now();
    let result_rx = spawn_result(move || task_pace::run(&context, task_pace_check()).unwrap());
    let mut stream = accept_stream(listener);
    write_exact(&mut stream, HEALTHY_TASK_PACE_FRAME);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    drop(stream);
    assert!(started.elapsed() < COMPLETE_STATUS_TIMEOUT + ACCEPT_BOUND);
    assert_eq!(row.status, Status::Ok);
    assert_eq!(row.detail, "tasks on pace");
}

#[test]
fn registered_sense_dispatch_reads_the_native_beacon_after_unrelated_status() {
    let (mut context, _root) = context();
    context.service_status_timeout = Duration::from_secs(1);
    fs::create_dir_all(&context.journal_path).expect("create disposable journal");
    let socket_path = context.callosum_socket_path.clone();
    let (ready_tx, ready_rx) = mpsc::sync_channel(0);
    let server = thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("server runtime");
        runtime.block_on(async move {
            let server = CallosumSocketServer::bind(&socket_path)
                .await
                .expect("Callosum server");
            ready_tx.send(()).expect("server ready");
            let connected_by = tokio::time::Instant::now() + Duration::from_secs(1);
            while server.client_count() == 0 && tokio::time::Instant::now() < connected_by {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            assert!(server.client_count() > 0, "doctor connected to Callosum");
            tokio::time::sleep(Duration::from_millis(25)).await;
            assert!(server.broadcast(CallosumEnvelope {
                tract: "supervisor".into(),
                event: "status".into(),
                ts: None,
                extra: Map::from_iter([("tasks".into(), json!([]))]),
            }));
            tokio::time::sleep(Duration::from_millis(15)).await;
            let mut health = Health::default();
            health.failure("lease_timeout");
            assert!(server.broadcast(CallosumEnvelope {
                tract: "observe".into(),
                event: "status".into(),
                ts: None,
                extra: health.beacon(0, ThrottleState::default()),
            }));
            tokio::time::sleep(Duration::from_millis(25)).await;
            server.stop().await;
        });
    });
    ready_rx
        .recv_timeout(ACCEPT_BOUND)
        .expect("Callosum server bound");
    let entry = registry::lookup(Battery::Journal, "sense_dispatch")
        .expect("registered Sense dispatch check");
    let result =
        spawn_result(move || (entry.runner)(&context, entry.check).expect("Sense dispatch check"));
    let row = recv_result(result, CHECK_RESULT_BOUND);
    server.join().expect("Callosum server finished");
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.contains("1 Sense dispatch errors"));
    assert!(row.detail.contains("latest reason: lease_timeout"));
}

#[test]
fn callosum_malformed_frame_does_not_count_as_status() {
    let payload = b"not-json\n";
    let (mut context, _root) = context();
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let result_rx = spawn_result(move || task_pace::run(&context, task_pace_check()).unwrap());
    let mut stream = accept_stream(listener);
    write_exact(&mut stream, payload);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    drop(stream);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(row.detail, "supervisor status unavailable");
}

#[test]
fn callosum_partial_frame_does_not_count_as_status() {
    let payload = br#"{"tract":"supervisor","event":"status""#;
    let (mut context, _root) = context();
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let result_rx = spawn_result(move || task_pace::run(&context, task_pace_check()).unwrap());
    let mut stream = accept_stream(listener);
    write_exact(&mut stream, payload);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    drop(stream);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(row.detail, "supervisor status unavailable");
}

#[test]
fn callosum_accepted_silent_times_out() {
    let (mut context, _root) = context();
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let waited_from = Instant::now();
    let result_rx = spawn_result(move || task_pace::run(&context, task_pace_check()).unwrap());
    let stream = accept_stream(listener);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    let elapsed = waited_from.elapsed();
    drop(stream);
    assert!(
        elapsed >= WIRE_STATUS_TIMEOUT,
        "silent peer must wait out service_status_timeout, elapsed={elapsed:?}"
    );
    assert_eq!(row.status, Status::Skip);
    assert_eq!(row.detail, "supervisor status unavailable");
}

#[test]
fn callosum_accepted_then_eof_without_status() {
    // ReadFrame::Eof becomes a reconnect gap; next_message keeps waiting, so fetch
    // still ends on service_status_timeout. Distinguishability is the close: this
    // test drops the peer immediately. The silent case must hold the stream open
    // for the whole wait — an immediate close cannot satisfy that case.
    let (mut context, _root) = context();
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let result_rx = spawn_result(move || task_pace::run(&context, task_pace_check()).unwrap());
    let stream = accept_stream(listener);
    drop(stream);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(row.detail, "supervisor status unavailable");
}

#[test]
fn service_running_accepted_silent_cannot_tell() {
    let (mut context, _root) = context();
    install_linux_unit(&context);
    let script = context.home_dir.join("not-failed.sh");
    write_script(&script, "#!/bin/sh\necho active\nexit 1\n");
    context.service_status_command_override = Some((script, Vec::new()));
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let waited_from = Instant::now();
    let result_rx =
        spawn_result(move || service_running::run(&context, service_running_check()).unwrap());
    let stream = accept_stream(listener);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    let elapsed = waited_from.elapsed();
    drop(stream);
    assert!(
        elapsed >= WIRE_STATUS_TIMEOUT,
        "silent service_running must wait out fetch, elapsed={elapsed:?}"
    );
    // ⚠ Skip, not Warn. The socket exists and the connection was accepted, so
    // something IS listening -- only no status frame arrived. Reporting "not
    // running" about a live service is the defect this arm exists to remove.
    assert_eq!(row.status, Status::Skip);
    assert_eq!(
        row.detail,
        "couldn't get a status — took too long to answer"
    );
    assert!(row.execution_error.is_none());
    assert!(!results_failed(&[row]));
}

#[test]
fn service_running_failed_service_command_fails() {
    let (mut context, _root) = context();
    install_linux_unit(&context);
    let script = context.home_dir.join("failed-service.sh");
    write_script(&script, "#!/bin/sh\necho failed\nexit 0\n");
    context.service_status_command_override = Some((script, Vec::new()));
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;
    let listener = bind_listener(&context.callosum_socket_path);
    let result_rx =
        spawn_result(move || service_running::run(&context, service_running_check()).unwrap());
    let stream = accept_stream(listener);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    drop(stream);
    assert_eq!(row.status, Status::Fail);
    assert_eq!(row.detail, "journal service unit is failed");
    assert_eq!(
        row.fix.as_deref(),
        Some(
            "run solstone journal service restart; if it persists, run solstone journal service logs"
        )
    );
    assert!(row.execution_error.is_none());
}

#[test]
fn service_timeout_descendant() {
    if std::env::var_os("SOLSTONE_DOCTOR_TIMEOUT_DESCENDANT").is_none() {
        return;
    }
    let lifetime_socket = PathBuf::from(
        std::env::var_os("SOLSTONE_DOCTOR_TIMEOUT_LIFETIME_SOCKET")
            .expect("descendant lifetime socket"),
    );
    let release_socket = PathBuf::from(
        std::env::var_os("SOLSTONE_DOCTOR_TIMEOUT_RELEASE_SOCKET")
            .expect("descendant release socket"),
    );
    let ready_socket = PathBuf::from(
        std::env::var_os("SOLSTONE_DOCTOR_TIMEOUT_READY_SOCKET")
            .expect("descendant readiness socket"),
    );
    let lifetime = UnixListener::bind(lifetime_socket).expect("bind descendant lifetime socket");
    thread::spawn(move || while lifetime.accept().is_ok() {});
    let release = UnixDatagram::bind(release_socket).expect("bind descendant release socket");
    release
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("bound descendant cleanup watchdog");
    let ready = UnixDatagram::unbound().expect("create descendant readiness sender");
    ready
        .connect(ready_socket)
        .expect("connect descendant readiness sender");
    ready.send(b"ready").expect("signal descendant readiness");
    if let Some(ready_fifo) = std::env::var_os("SOLSTONE_DOCTOR_TIMEOUT_READY_FIFO") {
        let mut ready_fifo = fs::OpenOptions::new()
            .write(true)
            .open(ready_fifo)
            .expect("open descendant readiness FIFO");
        ready_fifo
            .write_all(b"ready\n")
            .expect("signal shell readiness");
    }
    let mut message = [0_u8; 16];
    let _ = release.recv(&mut message);
}

#[test]
fn service_command_exit_still_terminates_descendants_holding_output_pipes() {
    let (mut context, _root) = context();
    install_linux_unit(&context);
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;

    // Keep Unix-domain paths short even when the checkout or TMPDIR is deeply nested.
    let ready_path = context.home_dir.join("er");
    let ready_fifo = context.home_dir.join("ef");
    let lifetime_path = context.home_dir.join("el");
    let release_path = context.home_dir.join("ex");
    nix::unistd::mkfifo(
        &ready_fifo,
        nix::sys::stat::Mode::S_IRUSR | nix::sys::stat::Mode::S_IWUSR,
    )
    .expect("create descendant readiness FIFO");
    let ready = UnixDatagram::bind(&ready_path).expect("bind descendant readiness socket");
    ready
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("bound readiness watchdog");
    let cleanup = DescendantRelease {
        release_socket: release_path.clone(),
    };

    let script = context.home_dir.join("exit-with-descendant.sh");
    let executable = std::env::current_exe().expect("test executable");
    write_script(
        &script,
        &format!(
            "#!/bin/sh\nSOLSTONE_DOCTOR_TIMEOUT_DESCENDANT=1 \\\nSOLSTONE_DOCTOR_TIMEOUT_LIFETIME_SOCKET={} \\\nSOLSTONE_DOCTOR_TIMEOUT_RELEASE_SOCKET={} \\\nSOLSTONE_DOCTOR_TIMEOUT_READY_SOCKET={} \\\nSOLSTONE_DOCTOR_TIMEOUT_READY_FIFO={} \\\n{} --exact service_timeout_descendant --nocapture &\nIFS= read -r descendant_ready < {}\n",
            shell_quote(&lifetime_path),
            shell_quote(&release_path),
            shell_quote(&ready_path),
            shell_quote(&ready_fifo),
            shell_quote(&executable),
            shell_quote(&ready_fifo),
        ),
    );
    context.service_status_command_override = Some((script, Vec::new()));

    let listener = bind_listener(&context.callosum_socket_path);
    let result_rx =
        spawn_result(move || service_running::run(&context, service_running_check()).unwrap());
    let stream = accept_stream(listener);
    let mut message = [0_u8; 16];
    let length = ready
        .recv(&mut message)
        .expect("descendant signaled readiness");
    assert_eq!(&message[..length], b"ready");

    let row = result_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("exited service command completed without pipe hang");
    drop(stream);
    let survived = descendant_survives_cleanup_bound(&lifetime_path);
    cleanup.release();
    assert!(
        !survived,
        "service command descendant held output pipes after its parent exited"
    );
    // ⚠ Skip, not Warn. The socket exists and the connection was accepted, so
    // something IS listening -- only no status frame arrived. Reporting "not
    // running" about a live service is the defect this arm exists to remove.
    assert_eq!(row.status, Status::Skip);
    assert_eq!(
        row.detail,
        "couldn't get a status — took too long to answer"
    );
    assert!(row.execution_error.is_none());
}

#[test]
fn service_timeout_terminates_the_owned_descendant_group() {
    let (mut context, _root) = context();
    install_linux_unit(&context);
    context.service_status_timeout = WIRE_STATUS_TIMEOUT;

    // Keep Unix-domain paths short even when the checkout or TMPDIR is deeply nested.
    let ready_path = context.home_dir.join("tr");
    let lifetime_path = context.home_dir.join("tl");
    let release_path = context.home_dir.join("tx");
    let ready = UnixDatagram::bind(&ready_path).expect("bind descendant readiness socket");
    ready
        .set_read_timeout(Some(Duration::from_secs(1)))
        .expect("bound readiness watchdog");
    let cleanup = DescendantRelease {
        release_socket: release_path.clone(),
    };

    let script = context.home_dir.join("timeout-with-descendant.sh");
    let executable = std::env::current_exe().expect("test executable");
    write_script(
        &script,
        &format!(
            "#!/bin/sh\nSOLSTONE_DOCTOR_TIMEOUT_DESCENDANT=1 \\\nSOLSTONE_DOCTOR_TIMEOUT_LIFETIME_SOCKET={} \\\nSOLSTONE_DOCTOR_TIMEOUT_RELEASE_SOCKET={} \\\nSOLSTONE_DOCTOR_TIMEOUT_READY_SOCKET={} \\\n{} --exact service_timeout_descendant --nocapture >/dev/null 2>&1 &\nwait \"$!\"\n",
            shell_quote(&lifetime_path),
            shell_quote(&release_path),
            shell_quote(&ready_path),
            shell_quote(&executable),
        ),
    );
    context.service_status_command_override = Some((script, Vec::new()));

    let listener = bind_listener(&context.callosum_socket_path);
    let result_rx =
        spawn_result(move || service_running::run(&context, service_running_check()).unwrap());
    let stream = accept_stream(listener);
    let mut message = [0_u8; 16];
    let length = ready
        .recv(&mut message)
        .expect("descendant signaled readiness");
    assert_eq!(&message[..length], b"ready");
    assert!(
        UnixStream::connect(&lifetime_path).is_ok(),
        "positive control must observe the live descendant"
    );

    let row = result_rx
        .recv_timeout(Duration::from_secs(3))
        .expect("timed-out service probe completed");
    drop(stream);
    let survived = descendant_survives_cleanup_bound(&lifetime_path);
    cleanup.release();
    assert!(
        !survived,
        "service probe descendant survived its owned process-group timeout"
    );
    // ⚠ Skip, not Warn. The socket exists and the connection was accepted, so
    // something IS listening -- only no status frame arrived. Reporting "not
    // running" about a live service is the defect this arm exists to remove.
    assert_eq!(row.status, Status::Skip);
    assert_eq!(
        row.detail,
        "couldn't get a status — took too long to answer"
    );
    assert!(row.execution_error.is_none());
}

#[test]
fn ac9_full_batteries_never_invoke_poisoned_interpreters() {
    if let Some(root) = std::env::var_os("SOLSTONE_DOCTOR_AC9_ROOT") {
        run_poison_battery_child(&PathBuf::from(root));
        return;
    }

    let (staged, _root) = context();
    let root = staged.home_dir.parent().expect("staged root").to_path_buf();
    fs::create_dir_all(&staged.journal_path).expect("create staged journal");
    let poison_dir = root.join("poison");
    let marker = root.join("poison-marker");
    fs::create_dir_all(&poison_dir).expect("create poison directory");
    let poison_script = "#!/bin/sh\nprintf '%s\\n' \"$0\" > \"$POISON_MARKER\"\nexit 97\n";
    for name in ["python", "python3", "pytest", "ruff", "uv", "pip"] {
        let shim = poison_dir.join(name);
        fs::write(&shim, poison_script).expect("write poison PATH shim");
        fs::set_permissions(&shim, fs::Permissions::from_mode(0o755))
            .expect("make poison PATH shim executable");
    }
    let aliases = staged.home_dir.join(".local/bin");
    fs::create_dir_all(&aliases).expect("create staged aliases");
    for name in ["journal", "solstone"] {
        fs::write(aliases.join(name), "fixture alias").expect("write staged alias");
    }
    let python_env = root.join("venv/bin");
    fs::create_dir_all(&python_env).expect("create staged Python environment");
    fs::write(python_env.join("python"), poison_script).expect("write staged Python poison");
    fs::set_permissions(python_env.join("python"), fs::Permissions::from_mode(0o755))
        .expect("make staged Python poison executable");

    let positive = Command::new(poison_dir.join("python"))
        .env("POISON_MARKER", &marker)
        .status()
        .expect("invoke poison shim as positive control");
    assert_eq!(positive.code(), Some(97));
    assert!(
        marker.exists(),
        "positive control must create the poison marker"
    );
    fs::remove_file(&marker).expect("clear positive-control marker");

    let stdout_path = root.join("doctor-battery.stdout");
    let stderr_path = root.join("doctor-battery.stderr");
    let stdout = fs::File::create(&stdout_path).expect("create doctor battery stdout");
    let stderr = fs::File::create(&stderr_path).expect("create doctor battery stderr");
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command
        .args([
            "--exact",
            "ac9_full_batteries_never_invoke_poisoned_interpreters",
        ])
        .env_clear()
        .env("SOLSTONE_DOCTOR_AC9_ROOT", &root)
        .env("POISON_MARKER", &marker)
        .env("PATH", &poison_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(stderr));
    let mut child = BoundedProcessGroup::spawn(command);
    let status = child.wait_bounded(ISOLATED_BATTERY_BOUND);
    let stdout = fs::read(&stdout_path).expect("read doctor battery stdout");
    let stderr = fs::read(&stderr_path).expect("read doctor battery stderr");
    assert!(
        status.success(),
        "child test failed:\n{}\n{}",
        String::from_utf8_lossy(&stdout),
        String::from_utf8_lossy(&stderr)
    );
    assert!(
        !marker.exists(),
        "native doctor invoked a poison interpreter: {}",
        fs::read_to_string(&marker).unwrap_or_default()
    );
}

fn journal_sync_check() -> Check {
    Check {
        name: "journal_sync",
        severity: Severity::Blocker,
        platforms: &[Platform::Linux],
    }
}

/// A healthy, currently-running supervisor's own fresh heartbeat must
/// not trip `journal_sync`'s blocker check. Boots a real
/// `solstone_core_system::lifecycle::SupervisorLifecycle` onto a disposable
/// journal (the exact mechanism the production supervisor uses to publish
/// its heartbeat file under `health/sync/`), then answers doctor's
/// service-status probe the same way a running supervisor would, using the
/// same accept/write rendezvous the existing `service_running` callosum
/// tests use so the check thread's confirmation is not a timing race.
#[test]
fn ac_journal_sync_ok_against_confirmed_running_supervisors_own_heartbeat() {
    let (mut context, _root) = context();
    context.service_status_timeout = COMPLETE_STATUS_TIMEOUT;
    fs::create_dir_all(&context.journal_path).expect("create disposable journal");
    let writer_id =
        WriterId::parse("0123456789abcdef0123456789abcdef").expect("parse fixture writer id");
    let lifecycle = solstone_core_system::lifecycle::boot(&context.journal_path, writer_id)
        .expect("boot a real supervisor lifecycle onto the disposable journal");

    let listener = bind_listener(&context.callosum_socket_path);
    let socket_path = context.callosum_socket_path.clone();
    let result_rx = spawn_result(move || {
        journal_sync::run(&context, journal_sync_check()).expect("journal_sync check")
    });
    let mut stream = accept_stream(listener);
    let mut frame = serde_json::json!({
        "tract": "supervisor",
        "event": "status",
        "crashed": [],
    })
    .to_string()
    .into_bytes();
    frame.push(b'\n');
    write_exact(&mut stream, &frame);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    drop(stream);
    drop(lifecycle);
    fs::remove_file(&socket_path).expect("remove callosum fixture socket");

    assert_eq!(
        row.status,
        Status::Ok,
        "journal_sync must not fail against the running supervisor's own live heartbeat; detail: {}",
        row.detail
    );
}

/// Follow-up: confirming our own supervisor is reachable must not mask a
/// genuinely different, live foreign writer's heartbeat. `journal_sync` may
/// downgrade the blocker (our own supervisor being fine is real information),
/// but it must still name the foreign writer in the detail rather than
/// asserting an unqualified "this device only" that would be false.
#[test]
fn ac_journal_sync_still_names_a_genuinely_foreign_live_writer_when_our_supervisor_is_reachable() {
    let (mut context, _root) = context();
    context.service_status_timeout = COMPLETE_STATUS_TIMEOUT;
    fs::create_dir_all(&context.journal_path).expect("create disposable journal");

    // Our own real supervisor, exactly as the sibling test above.
    let writer_id =
        WriterId::parse("0123456789abcdef0123456789abcdef").expect("parse fixture writer id");
    let lifecycle = solstone_core_system::lifecycle::boot(&context.journal_path, writer_id)
        .expect("boot a real supervisor lifecycle onto the disposable journal");

    // A genuinely different, live foreign writer's heartbeat, written
    // directly into health/sync so it lands with a fresh mtime -- exactly
    // what a real concurrent writer's heartbeat looks like from doctor's
    // read-only perspective. Its writer id ("fedc...") sorts after ours
    // ("0123...") in list_flat_directory's byte-sorted enumeration
    // (core/crates/solstone-core-journal-io/src/flat_directory.rs:268), so
    // it is deterministically the `peer_observations.last()` entry the
    // shared detail-renderer names.
    let foreign_writer_id =
        WriterId::parse("fedcba9876543210fedcba9876543210").expect("parse foreign writer id");
    let foreign_run_id = RunId::generate().expect("generate foreign run id");
    let foreign_heartbeat = HeartbeatV2::new(
        foreign_writer_id.clone(),
        foreign_run_id,
        "foreign-host".to_owned(),
        99_999,
        "1234.5".to_owned(),
        "test".to_owned(),
        15,
        "/foreign-journal".to_owned(),
    );
    let sync_dir = context.journal_path.join("health/sync");
    fs::write(
        sync_dir.join(v2_heartbeat_filename(&foreign_writer_id, &foreign_run_id)),
        serde_json::to_vec(&foreign_heartbeat).expect("serialize foreign heartbeat"),
    )
    .expect("write foreign heartbeat file directly into health/sync");

    let listener = bind_listener(&context.callosum_socket_path);
    let socket_path = context.callosum_socket_path.clone();
    let result_rx = spawn_result(move || {
        journal_sync::run(&context, journal_sync_check()).expect("journal_sync check")
    });
    let mut stream = accept_stream(listener);
    let mut frame = serde_json::json!({
        "tract": "supervisor",
        "event": "status",
        "crashed": [],
    })
    .to_string()
    .into_bytes();
    frame.push(b'\n');
    write_exact(&mut stream, &frame);
    let row = recv_result(result_rx, CHECK_RESULT_BOUND);
    drop(stream);
    drop(lifecycle);
    fs::remove_file(&socket_path).expect("remove callosum fixture socket");

    assert_eq!(
        row.status,
        Status::Ok,
        "our own confirmed-running supervisor should still downgrade the blocker; detail: {}",
        row.detail
    );
    assert!(
        row.detail.contains("foreign-host"),
        "a genuinely foreign live writer must still be named, not silently erased by \"this device only\"; detail: {}",
        row.detail
    );
}

#[cfg(target_os = "linux")]
#[test]
fn linux_journal_sync_run_excludes_own_resident_across_clock_drift_and_names_foreign_writer() {
    use solstone_core_system::lifecycle::{
        ActiveGeneration, BootstrapReservation, PARENT_LOSS_LEDGER_SCHEMA_V1,
        ParentLossGenerationRecord, ParentLossPhase, recorded_live_resident,
    };
    use solstone_core_system::process::{
        InspectResult, ProcessInstance, ProcessInstanceSource, SystemProcessInstanceSource,
    };

    let (mut context, _root) = context();
    context.service_status_timeout = COMPLETE_STATUS_TIMEOUT;
    context.now = jiff::Timestamp::now();
    context.hostname = solstone_core_system::lifecycle::local_hostname();
    fs::create_dir_all(&context.journal_path).expect("create disposable journal");

    // Own writer id ("ffff...") sorts AFTER foreign ("0123..."), so both
    // own-only and two-writer cases require genuinely excluding our own heartbeat.
    let own_writer =
        WriterId::parse("ffffffffffffffffffffffffffffffff").expect("parse own writer id");
    let lifecycle = solstone_core_system::lifecycle::boot(&context.journal_path, own_writer)
        .expect("boot real supervisor lifecycle");
    let own_filename = lifecycle.heartbeat_filename().to_owned();

    let pid = std::process::id();
    let InspectResult::Present { instance: live, .. } = SystemProcessInstanceSource.inspect(pid)
    else {
        panic!("current Linux process must be inspectable");
    };
    let mut live_json = serde_json::to_value(live).unwrap();
    let btime = live_json["birth"]["btime"].as_u64().unwrap();
    live_json["birth"]["btime"] = serde_json::json!(btime.saturating_sub(86_400));
    let drifted_recorded: ProcessInstance = serde_json::from_value(live_json).unwrap();

    // Positive control before clock drift: legacy recorded_live_resident succeeds.
    assert!(
        recorded_live_resident(&context.journal_path).is_some(),
        "positive control: unshifted start_time must resolve through recorded_live_resident"
    );

    // Shift supervisor.start_time by -1 day and stage the active Linux parent-loss
    // generation carrying the drifted btime, real boot_id + start_ticks, and own heartbeat.
    let start_time_path = context.journal_path.join("health/supervisor.start_time");
    let orig_start: f64 = fs::read_to_string(&start_time_path)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    fs::write(&start_time_path, format!("{:.6}\n", orig_start - 86_400.0)).unwrap();
    assert!(
        recorded_live_resident(&context.journal_path).is_none(),
        "baseline falsification: shifted start_time must break legacy recorded_live_resident"
    );

    let pl_root = context.journal_path.join("health/parent-loss");
    let gen_dir = pl_root.join("generations/1");
    fs::create_dir_all(&gen_dir).unwrap();
    let active = ActiveGeneration {
        schema: PARENT_LOSS_LEDGER_SCHEMA_V1,
        generation: 1,
        coordinator: None,
        supervisor: drifted_recorded,
        enabled: Vec::new(),
        phase: ParentLossPhase::Admitting,
        reservation: BootstrapReservation::InitialAdmissionPersisted,
    };
    let record = ParentLossGenerationRecord {
        schema: PARENT_LOSS_LEDGER_SCHEMA_V1,
        generation: 1,
        coordinator: None,
        supervisor: drifted_recorded,
        sealed_ledger_digest: None,
        terminal: None,
        supervisor_heartbeat: Some(own_filename),
        closure: None,
    };
    fs::write(
        pl_root.join("active-generation.json"),
        serde_json::to_vec(&active).unwrap(),
    )
    .unwrap();
    fs::write(
        gen_dir.join("record.json"),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();

    let run_with_live_socket = |ctx: CheckContext| {
        let listener = bind_listener(&ctx.callosum_socket_path);
        let socket_path = ctx.callosum_socket_path.clone();
        let result_rx = spawn_result(move || {
            journal_sync::run(&ctx, journal_sync_check()).expect("journal_sync check")
        });
        let mut stream = accept_stream(listener);
        let mut frame = serde_json::json!({
            "tract": "supervisor",
            "event": "status",
            "crashed": [],
        })
        .to_string()
        .into_bytes();
        frame.push(b'\n');
        write_exact(&mut stream, &frame);
        let row = recv_result(result_rx, CHECK_RESULT_BOUND);
        drop(stream);
        fs::remove_file(&socket_path).expect("remove callosum fixture socket");
        row
    };

    // 1. Own heartbeat only under clock drift -> local only on both the
    //    HeartbeatNeedsAttention + reachable-socket path and the Clean path
    //    (stale mtime without a Callosum socket).
    let own_only = run_with_live_socket(context.clone());
    assert_eq!(own_only.status, Status::Ok, "{}", own_only.detail);
    assert_eq!(
        own_only.detail,
        format!("this computer only ({})", context.hostname),
        "own heartbeat under Linux clock drift must not be reported as another writer"
    );

    let mut clean_ctx = context.clone();
    clean_ctx.now += jiff::SignedDuration::from_secs(
        solstone_core_system::lifecycle::FRESH_WINDOW_SECONDS.ceil() as i64 + 60,
    );
    let own_clean =
        journal_sync::run(&clean_ctx, journal_sync_check()).expect("journal_sync clean check");
    assert_eq!(own_clean.status, Status::Ok, "{}", own_clean.detail);
    assert_eq!(
        own_clean.detail,
        format!("this computer only ({})", clean_ctx.hostname),
        "own heartbeat under Linux clock drift on the Clean path must not be reported as another writer"
    );

    // 2. Add a foreign writer sorting BEFORE our own ("0123..." < "ffff...").
    let foreign_writer =
        WriterId::parse("0123456789abcdef0123456789abcdef").expect("parse foreign writer id");
    let foreign_run = RunId::generate().expect("generate foreign run id");
    let foreign_heartbeat = HeartbeatV2::new(
        foreign_writer.clone(),
        foreign_run,
        "foreign-host".to_owned(),
        99_999,
        context.now.as_second().to_string(),
        "test".to_owned(),
        15,
        "/foreign-journal".to_owned(),
    );
    fs::write(
        context
            .journal_path
            .join("health/sync")
            .join(v2_heartbeat_filename(&foreign_writer, &foreign_run)),
        serde_json::to_vec(&foreign_heartbeat).unwrap(),
    )
    .unwrap();

    let two_writers = run_with_live_socket(context);
    drop(lifecycle);
    assert_eq!(two_writers.status, Status::Ok, "{}", two_writers.detail);
    assert!(
        two_writers.detail.contains("foreign-host"),
        "foreign writer sorting before own must still be named; detail: {}",
        two_writers.detail
    );
}
