// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native child-visible queue capability proof; never records credential values.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use solstone_core_system::cap::DefaultCapResolver;
use solstone_core_system::process::{
    ProcessEvent, ProcessEventSink, ReadFileGrant, ReadFileGrantKind,
};
use solstone_core_system::provider_runtime::*;
use solstone_core_system::queue::{
    SystemProcessStateProbe, TaskQueue, TaskQueueEvent, TaskQueueEventSink, TaskQueueOptions,
};
use solstone_core_system::request::{BusTaskRequest, ExecutionRequest, WireTaskRequest};

#[derive(Default)]
struct DiagnosticSink(Mutex<Vec<String>>);

impl DiagnosticSink {
    fn push(&self, line: String) {
        if let Ok(mut guard) = self.0.lock()
            && guard.len() < 128
        {
            guard.push(line);
        }
    }

    fn clear(&self) {
        if let Ok(mut guard) = self.0.lock() {
            guard.clear();
        }
    }

    fn dump(&self) -> String {
        self.0
            .lock()
            .map(|guard| guard.join("\n"))
            .unwrap_or_else(|_| "<poisoned>".into())
    }
}

impl TaskQueueEventSink for DiagnosticSink {
    fn emit(&self, event: TaskQueueEvent) {
        self.push(format!("queue: {event:?}"));
    }
}

impl ProcessEventSink for DiagnosticSink {
    fn emit(&self, event: ProcessEvent) {
        self.push(format!("process: {event:?}"));
    }
}

pub fn probe(mut args: impl Iterator<Item = String>) {
    assert_eq!(args.next().as_deref(), Some("--queue-auth-probe"));
    let root = PathBuf::from(args.next().expect("proof root"));
    let tag = args.next().expect("proof tag");
    let expected = args.next().expect("capability expectation");
    let err_path = root.join(format!("{tag}.err"));
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _admission = solstone_core_system::process::receive_windows_launch()
            .expect("native queued child admission");
        probe_inner(&root, &tag, &expected);
    }));
    if let Err(payload) = outcome {
        let message = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("<non-string panic>");
        let _ = std::fs::write(&err_path, format!("probe panic: {message}\n"));
        eprintln!("probe panic ({tag}): {message}");
        std::process::exit(1);
    }
}

fn probe_inner(root: &Path, tag: &str, expected: &str) {
    assert_eq!(std::env::var("KEEP_QUEUE_ENV").as_deref(), Ok("preserved"));
    assert!(
        !std::env::vars_os().any(|(key, _)| key
            .to_string_lossy()
            .to_ascii_uppercase()
            .contains("PARAKEET_AUTH")),
        "legacy per-launch auth env vars must never be injected under private-pipe IPC"
    );
    assert!(
        !root.join("health/parakeet-cpp.port").exists(),
        "private-pipe IPC must not publish a loopback port file"
    );
    let result = if expected == "none" {
        if tag == "revoked" {
            assert!(
                probe_parakeet_cpp_server(root, Duration::from_millis(500)).is_err(),
                "stopped Parakeet pipe must not answer health"
            );
        }
        serde_json::json!({"capability":"unavailable"})
    } else {
        assert!(
            std::env::var_os(solstone_core_journal_config::work_priority::WORK_PRIORITY_ENV)
                .is_some()
        );
        probe_parakeet_cpp_server(root, Duration::from_secs(5))
            .expect("authenticated private-pipe health probe");
        serde_json::json!({"status":"ready"})
    };
    let output = root.join(format!("{tag}.json"));
    let mut file = std::fs::File::create_new(output).expect("new proof artifact");
    file.write_all(
        serde_json::to_string(&result)
            .expect("proof JSON")
            .as_bytes(),
    )
    .expect("proof output");
}

fn submit(
    queue: &TaskQueue,
    diagnostics: &DiagnosticSink,
    root: &Path,
    program: &Path,
    tag: &str,
    expected: &str,
    wav: Option<&str>,
) {
    let mut command = vec![
        program.display().to_string(),
        "journal".into(),
        "think".into(),
        "--queue-auth-probe".into(),
        root.display().to_string(),
        tag.into(),
        expected.into(),
    ];
    if let Some(wav) = wav {
        command.push(wav.into());
    }
    let request = BusTaskRequest::decode(
        WireTaskRequest {
            cmd: Some(command),
            reference: Some(tag.into()),
            ..Default::default()
        },
        tag,
    )
    .expect("queue request");
    diagnostics.clear();
    queue.submit(ExecutionRequest::Bus(request));
    let deadline = Instant::now() + Duration::from_secs(150);
    while !queue.history().iter().any(|entry| entry.reference == tag) {
        assert!(Instant::now() < deadline, "queue proof deadline");
        // Match supervisor ticks: an exited root can briefly precede the Job's
        // quiescence counter, and held completions need a later proof check.
        queue.enforce_deadlines(Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    if !root.join(format!("{tag}.json")).is_file() {
        let probe_err = std::fs::read_to_string(root.join(format!("{tag}.err")))
            .unwrap_or_else(|_| "<no probe .err file>".into());
        panic!(
            "queued child did not produce its proof artifact: {:?}\nprobe_err:\n{}\nevents:\n{}",
            queue.history().iter().find(|entry| entry.reference == tag),
            probe_err,
            diagnostics.dump(),
        );
    }
}

fn bind_fixture_installation(prefix: &Path, journal: &Path) {
    let share = prefix.join("share");
    for rel in [
        "solstone/talent/journal/contract/bundle.json",
        "solstone/think/contract/layout.json",
        "solstone/think/templates/segment_preamble.md",
    ] {
        let path = share.join(rel);
        std::fs::create_dir_all(path.parent().expect("anchor parent"))
            .expect("create anchor parent");
        if !path.exists() {
            std::fs::write(&path, b"{}\n").expect("write layout anchor");
        }
    }
    let owner = solstone_core_installation_identity::owner_base().expect("owner base");
    let root_token =
        solstone_core_installation_identity::root_token_from_path(&share).expect("root token");
    let journal_token = solstone_core_installation_identity::journal_token_from_path(journal)
        .expect("journal token");
    let _admission = solstone_core_installation_identity::admit_setup(
        solstone_core_installation_identity::SetupAdmissionRequest {
            owner,
            root_token,
            journal_token,
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: solstone_core_installation_identity::LegacyManifestEvidence::Absent,
            artifacts: solstone_core_installation_identity::ArtifactBindingEvidence::Fresh,
        },
    )
    .expect("admit fixture installation binding");
}

pub fn run_e2e(mut args: impl Iterator<Item = String>) {
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TestClock {
        millis: AtomicU64,
    }
    impl RuntimeClock for TestClock {
        fn now_utc_rfc3339(&self) -> String {
            "2026-08-09T12:00:00+00:00".into()
        }
        fn monotonic_seconds(&self) -> f64 {
            self.millis.load(Ordering::Relaxed) as f64 / 1_000.0
        }
        fn sleep(&self, duration: Duration) {
            self.millis.fetch_add(
                u64::try_from(duration.as_millis()).unwrap_or(1).max(1),
                Ordering::Relaxed,
            );
            std::thread::yield_now();
        }
    }

    let journal = PathBuf::from(args.next().expect("e2e journal"));
    let package = PathBuf::from(args.next().expect("e2e package"));
    let binary_path = package.join("bin/solstone-core-parakeet-serve.exe");
    let model_path = package.join("models/model.bin");
    std::fs::create_dir_all(model_path.parent().expect("models dir")).expect("models dir");
    std::fs::write(&model_path, "test-ready").expect("write fixture model marker");
    let port_path = journal.join("health/parakeet-cpp.port");
    std::fs::create_dir_all(port_path.parent().expect("health dir")).expect("health dir");
    std::fs::write(&port_path, "5015").expect("seed stale port file");
    bind_fixture_installation(&package, &journal);

    let shared = Arc::new(ParakeetRuntimeShared::default());
    let clock: Arc<dyn RuntimeClock> = Arc::new(TestClock {
        millis: AtomicU64::new(0),
    });
    let mut truth = NoopWorkers;
    let mut lifecycle = ParakeetLifecycleSeam::with_timeouts(
        shared.clone(),
        clock.clone(),
        Duration::from_secs(10),
        Duration::from_millis(10),
        Duration::from_secs(5),
    )
    .with_journal(&journal);
    let mut probe = ParakeetProbeSeam::new(shared.clone(), journal.clone());
    let mut store = FileRuntimeStore::new(
        journal.clone(),
        ProviderName::Parakeet,
        shared.clone(),
        clock,
    );
    let mut sink = VecEventSink::default();
    let coordinator = ProviderRuntimeCoordinator::new();
    let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
    state.desired_fingerprint = Some("desired-a".to_owned());
    state.has_plan = true;
    state.latest_phase = RuntimePhase::Starting;
    state.next_truth_at = 100.0;
    state.next_probe_at = 100.0;
    shared.record_launch_request(
        Some("desired-a".to_owned()),
        ParakeetLaunchConfig {
            binary_backend: "cpu".to_owned(),
            env_updates: BTreeMap::from([
                ("PARAKEET_ATT_CONTEXT".to_owned(), "128".to_owned()),
                ("PARAKEET_DEVICE".to_owned(), "cpu".to_owned()),
                ("PARAKEET_SUBSAMPLING_TILE".to_owned(), "256".to_owned()),
            ]),
            gpu_index: None,
            binary_path,
            model_path,
            package_root: Some(package),
            journal_path: journal.clone(),
            threads: 4,
            desired_fingerprint_json: "{}".to_owned(),
            desired_fingerprint_sha256: "desired-a".to_owned(),
            placement: ParakeetPlacement::Cpu,
        },
    );
    let mut processes = vec![];
    let now = ProviderRuntimeNow {
        monotonic_seconds: 0.0,
    };
    let pump_once = |state: &mut ProviderRuntimeState,
                     processes: &mut Vec<ManagedProcess>,
                     context: &mut ReconcileContext<'_>| {
        if let Some(in_flight) = state.start.as_mut()
            && in_flight.result.is_none()
        {
            in_flight.result = Some(shared.results().wait_for_launch(&in_flight.fence));
        }
        if let Some(in_flight) = state.stop_cleanup.as_mut()
            && in_flight.result.is_none()
        {
            in_flight.result = Some(shared.results().wait_for_stop_cleanup(&in_flight.fence));
        }
        if let Some(in_flight) = state.probe.as_mut()
            && in_flight.result.is_none()
        {
            in_flight.result = Some(shared.results().wait_for_probe(&in_flight.fence));
        }
        coordinator.reconcile(now, state, processes, context);
    };
    for _ in 0..6 {
        let mut context = ReconcileContext {
            truth: &mut truth,
            lifecycle: &mut lifecycle,
            probe: &mut probe,
            store: &mut store,
            sink: &mut sink,
            gate: None,
        };
        pump_once(&mut state, &mut processes, &mut context);
        if state.latest_phase == RuntimePhase::Ready {
            break;
        }
    }
    assert_eq!(state.latest_phase, RuntimePhase::Ready);
    assert_eq!(processes.len(), 1);
    let health: serde_json::Value = serde_json::from_slice(
        &std::fs::read(journal.join("health/providers/runtime/parakeet.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(health["phase"], "ready");
    assert_eq!(health["provider"], "parakeet");
    assert!(!port_path.exists());
    assert_eq!(health["process"]["port"].as_u64(), Some(0));
    assert_eq!(health["process"]["name"], "solstone-core-parakeet-serve");
    assert!(probe_parakeet_cpp_server(&journal, Duration::from_secs(2)).is_ok());
    state.pending_stop_request = Some(ProviderStopCleanupRequest {
        managed: processes[0].clone(),
        reason_code: ReasonCode::known("intent-removed"),
        target_phase: RuntimePhase::Stopped,
        target_reason_code: Some(ReasonCode::known("cleanup-succeeded")),
        admission_exclusive: false,
        orphaned_start_outcome: false,
    });
    for _ in 0..4 {
        let mut context = ReconcileContext {
            truth: &mut truth,
            lifecycle: &mut lifecycle,
            probe: &mut probe,
            store: &mut store,
            sink: &mut sink,
            gate: None,
        };
        pump_once(&mut state, &mut processes, &mut context);
        if state.latest_phase == RuntimePhase::Stopped {
            break;
        }
    }
    assert_eq!(state.latest_phase, RuntimePhase::Stopped);
    assert!(processes.is_empty());
    assert!(!port_path.exists());
    println!("PARAKEET_E2E_WINDOWS_PROOF=pass");
}

/// Ends the process when the proof does, however it ends. Left running, it
/// would hold this driver's output open and the caller would never return.
struct Helper(std::process::Child);

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A running process, held open so Windows itself says when it has ended. A
/// lookup by process ID can't tell on Windows.
struct WatchedProcess(OwnedHandle);

impl WatchedProcess {
    fn open(pid: u32) -> Self {
        use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};

        // SAFETY: OpenProcess takes plain integer arguments.
        #[allow(unsafe_code)]
        let raw = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
        assert!(
            !raw.is_null(),
            "open process {pid}: {}",
            std::io::Error::last_os_error()
        );
        // SAFETY: the handle was just opened and nothing else owns it.
        #[allow(unsafe_code)]
        Self(unsafe { OwnedHandle::from_raw_handle(raw) })
    }

    fn has_ended(&self) -> bool {
        use windows_sys::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
        use windows_sys::Win32::System::Threading::WaitForSingleObject;

        // SAFETY: `self` owns a live SYNCHRONIZE handle for this wait.
        #[allow(unsafe_code)]
        match unsafe { WaitForSingleObject(self.0.as_raw_handle(), 0) } {
            WAIT_OBJECT_0 => true,
            WAIT_TIMEOUT => false,
            other => panic!("process state is unreadable: 0x{other:08x}"),
        }
    }
}

/// A start reports an early exit, never takes another process's answer for the
/// launched helper's, and keeps a slow helper for a later stop to end.
pub fn run_start_outcomes(mut args: impl Iterator<Item = String>) {
    let journal = PathBuf::from(args.next().expect("start journal"));
    let package = PathBuf::from(args.next().expect("start package"));
    let binary = package.join("bin/solstone-core-parakeet-serve.exe");
    std::fs::create_dir_all(journal.join("health")).expect("health directory");
    std::fs::create_dir_all(package.join("models")).expect("models directory");
    bind_fixture_installation(&package, &journal);
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let mut lifecycle = ParakeetLifecycleSeam::with_timeouts(
        Arc::clone(&shared),
        Arc::new(SystemRuntimeClock::default()),
        Duration::from_secs(3),
        Duration::from_millis(10),
        Duration::from_secs(5),
    )
    .with_journal(&journal);
    let start = |lifecycle: &mut ParakeetLifecycleSeam, generation, mode: &str| {
        let model = package.join("models").join(mode);
        std::fs::write(&model, mode).expect("fixture model marker");
        let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
        state.desired_fingerprint = Some(mode.to_owned());
        shared.record_launch_request(
            state.desired_fingerprint.clone(),
            ParakeetLaunchConfig {
                binary_backend: "cpu".into(),
                env_updates: BTreeMap::from([
                    ("PARAKEET_ATT_CONTEXT".into(), "128".into()),
                    ("PARAKEET_DEVICE".into(), "cpu".into()),
                    ("PARAKEET_SUBSAMPLING_TILE".into(), "256".into()),
                ]),
                gpu_index: None,
                binary_path: binary.clone(),
                model_path: model,
                package_root: Some(package.clone()),
                journal_path: journal.clone(),
                threads: 4,
                desired_fingerprint_json: "{}".into(),
                desired_fingerprint_sha256: mode.to_owned(),
                placement: ParakeetPlacement::Cpu,
            },
        );
        let fence = ProviderFence {
            incarnation: "start-outcomes".into(),
            generation,
            fingerprint: Some(mode.to_owned()),
            attempt: 1,
        };
        lifecycle.dispatch_start(&state, &fence);
        shared.results().wait_for_launch(&fence)
    };

    let stop = |lifecycle: &mut ParakeetLifecycleSeam, generation, managed: ManagedProcess| {
        let helper = WatchedProcess::open(managed.pid);
        assert!(!helper.has_ended(), "a helper runs until it is stopped");
        let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
        state.pending_stop_request = Some(ProviderStopCleanupRequest {
            managed,
            reason_code: ReasonCode::known("cleanup-succeeded"),
            target_phase: RuntimePhase::Stopped,
            target_reason_code: None,
            admission_exclusive: false,
            orphaned_start_outcome: false,
        });
        let fence = ProviderFence {
            incarnation: "start-outcomes".into(),
            generation,
            fingerprint: None,
            attempt: 1,
        };
        lifecycle.dispatch_stop(&state, &fence);
        assert_eq!(
            shared.results().wait_for_stop_cleanup(&fence).status,
            StopCleanupStatus::Stopped
        );
        assert!(helper.has_ended(), "stop ended the helper");
    };

    let exited = start(&mut lifecycle, 1, "exit-early");
    assert_eq!(exited.status, LaunchOutcomeStatus::Exited);
    assert_eq!(exited.managed, None);

    let ready = package.join("models/test-ready");
    std::fs::write(&ready, "test-ready").expect("fixture model marker");
    let other = Helper(
        std::process::Command::new(&binary)
            .args(["serve", "--backend", "cpu", "--journal"])
            .arg(&journal)
            .arg("--model")
            .arg(&ready)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn the other helper"),
    );
    let answers = || probe_parakeet_cpp_server(&journal, Duration::from_secs(1)).is_ok();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !answers() {
        assert!(Instant::now() < deadline, "the other helper is not ready");
        std::thread::sleep(Duration::from_millis(20));
    }

    let kept = start(&mut lifecycle, 2, "test-hold");
    assert_eq!(kept.status, LaunchOutcomeStatus::WarmupTimeout);
    let managed = kept.managed.expect("warmup timeout keeps the helper");
    assert_eq!(managed.fence, None);
    assert_ne!(managed.pid, other.0.id());
    stop(&mut lifecycle, 3, managed);
    assert!(answers(), "the other helper was never asked to stop");
    drop(other);

    let ready = start(&mut lifecycle, 4, "test-ready");
    assert_eq!(ready.status, LaunchOutcomeStatus::Ready);
    let managed = ready.managed.expect("ready helper");
    assert_eq!(
        managed.fence.as_ref().map(|fence| fence.generation),
        Some(4)
    );
    stop(&mut lifecycle, 5, managed);
    println!("PARAKEET_START_WINDOWS_PROOF=pass");
}

pub fn run(mut args: impl Iterator<Item = String>) {
    let root = PathBuf::from(args.next().expect("proof root"));
    let real_package = args.next().map(PathBuf::from);
    let wav = args.next();
    let bin = std::env::current_exe()
        .expect("fixture executable")
        .parent()
        .expect("fixture bin")
        .to_path_buf();
    std::fs::create_dir_all(root.join("config")).expect("config directory");
    std::fs::create_dir_all(root.join("health")).expect("health directory");
    std::fs::write(root.join("config/journal.json"), br#"{"providers":{"active":{"provider":"local"}},"processing":{"gate":{"time_window":{"enabled":false}}}}"#).expect("local work permission");
    let grant_file = std::fs::File::open(root.join("config/journal.json")).expect("retained file");
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let diagnostics = Arc::new(DiagnosticSink::default());
    let options = || TaskQueueOptions {
        read_file_grants: vec![
            ReadFileGrant::try_clone_read_only(
                ReadFileGrantKind::SpeakersAnalyzeGeneration,
                &grant_file,
            )
            .expect("read-only grant"),
        ],
        journal_root: root.clone(),
        cap_resolver: Arc::new(DefaultCapResolver::new(Duration::from_secs(180))),
        process_state_probe: Arc::new(SystemProcessStateProbe),
        queue_sink: Some(Arc::clone(&diagnostics) as Arc<dyn TaskQueueEventSink>),
        process_sink: Some(Arc::clone(&diagnostics) as Arc<dyn ProcessEventSink>),
        ready: false,
        before_deadline_commit: None,
        task_binary: Some(bin.join("solstone.exe")),
        child_environment: BTreeMap::from([(OsString::from("KEEP_QUEUE_ENV"), "preserved".into())]),
    };
    let queue = TaskQueue::new(options());
    let unbound = TaskQueue::new(options());
    let is_fixture_package = real_package.is_none();
    let package = real_package.unwrap_or_else(|| root.to_path_buf());
    if is_fixture_package {
        bind_fixture_installation(&package, &root);
    }
    let (binary, model) = if wav.is_some() {
        (
            package.join("bin/solstone-core-parakeet-serve.exe"),
            package.join("lib/solstone_journal_models/assets/parakeet/tdt-0.6b-v3-q8_0.gguf"),
        )
    } else {
        let model = root.join("model.bin");
        std::fs::write(&model, "test-ready").expect("fixture model");
        (bin.join("solstone-core-parakeet-serve.exe"), model)
    };
    let mut lifecycle = ParakeetLifecycleSeam::with_timeouts(
        Arc::clone(&shared),
        Arc::new(SystemRuntimeClock::default()),
        Duration::from_secs(30),
        Duration::from_millis(20),
        Duration::from_secs(5),
    )
    .with_journal(&root);
    let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
    // Stop generation 1 before starting generation 2: the private named pipe is a
    // singleton owner-scoped endpoint bound to the journal installation.
    let mut active_launch: Option<(ProviderFence, ManagedProcess)> = None;
    for generation in 1..=2 {
        if let Some((prev_fence, prev_managed)) = active_launch.take() {
            state.pending_stop_request = Some(ProviderStopCleanupRequest {
                managed: prev_managed,
                reason_code: ReasonCode::known("intent-removed"),
                target_phase: RuntimePhase::Stopped,
                target_reason_code: None,
                admission_exclusive: false,
                orphaned_start_outcome: false,
            });
            lifecycle.dispatch_stop(&state, &prev_fence);
            assert_eq!(
                shared.results().wait_for_stop_cleanup(&prev_fence).status,
                StopCleanupStatus::Stopped
            );
        }
        let fingerprint = format!("queue-proof-{generation}");
        state.desired_fingerprint = Some(fingerprint.clone());
        shared.record_launch_request(
            Some(fingerprint.clone()),
            ParakeetLaunchConfig {
                binary_backend: "cpu".into(),
                env_updates: BTreeMap::from([
                    ("PARAKEET_ATT_CONTEXT".into(), "128".into()),
                    ("PARAKEET_DEVICE".into(), "cpu".into()),
                    ("PARAKEET_SUBSAMPLING_TILE".into(), "256".into()),
                ]),
                gpu_index: None,
                binary_path: binary.clone(),
                model_path: model.clone(),
                package_root: Some(package.clone()),
                journal_path: root.clone(),
                threads: 4,
                desired_fingerprint_json: "{}".into(),
                desired_fingerprint_sha256: fingerprint.clone(),
                placement: ParakeetPlacement::Cpu,
            },
        );
        let fence = ProviderFence {
            incarnation: "queue-proof".into(),
            generation,
            fingerprint: Some(fingerprint),
            attempt: 1,
        };
        lifecycle.dispatch_start(&state, &fence);
        let managed = shared
            .results()
            .wait_for_launch(&fence)
            .managed
            .expect("ready native provider");
        queue.set_ready();
        submit(
            &queue,
            &diagnostics,
            &root,
            &bin.join("solstone.exe"),
            &format!("authenticated-{generation}"),
            "ready",
            wav.as_deref(),
        );
        active_launch = Some((fence, managed));
    }
    let outside = root.join("outside/solstone.exe");
    std::fs::create_dir_all(outside.parent().expect("outside directory"))
        .expect("outside directory");
    std::fs::copy(bin.join("solstone.exe"), &outside).expect("unrelated same-basename executable");
    submit(
        &queue,
        &diagnostics,
        &root,
        &outside,
        "unrelated",
        "none",
        None,
    );
    unbound.set_ready();
    submit(
        &unbound,
        &diagnostics,
        &root,
        &bin.join("solstone.exe"),
        "unbound",
        "none",
        None,
    );
    if let Some((fence, managed)) = active_launch.take() {
        state.pending_stop_request = Some(ProviderStopCleanupRequest {
            managed,
            reason_code: ReasonCode::known("intent-removed"),
            target_phase: RuntimePhase::Stopped,
            target_reason_code: None,
            admission_exclusive: false,
            orphaned_start_outcome: false,
        });
        lifecycle.dispatch_stop(&state, &fence);
        assert_eq!(
            shared.results().wait_for_stop_cleanup(&fence).status,
            StopCleanupStatus::Stopped
        );
    }
    submit(
        &queue,
        &diagnostics,
        &root,
        &bin.join("solstone.exe"),
        "revoked",
        "none",
        None,
    );
    queue.shutdown();
    unbound.shutdown();
    println!("PARAKEET_QUEUE_CAPABILITY_PROOF=pass");
}
