// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Proves AC1: Parakeet launches behind the same `LifecycleSeam` trait Local
//! implements and reaches `Ready` with a fixture executable, no real model,
//! using the real seams/store (no mocks) exactly like
//! `local_end_to_end.rs`'s `ac18_real_coordinator_seams_and_store`.
//!
//! `ParakeetTruthSeam` is wired through the native supervisor. This remains a
//! deliberate lower-level lifecycle regression: it seeds `ProviderRuntimeState`
//! directly and uses `NoopWorkers` so it can prove lifecycle, probe, and the
//! durable store reach `Ready` without driving a truth dispatch.

#[cfg(target_os = "linux")]
use std::collections::BTreeMap;
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::sync::Arc;
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(target_os = "linux")]
use std::thread;
#[cfg(target_os = "linux")]
use std::time::Duration;

#[cfg(target_os = "linux")]
use solstone_core_system::provider_runtime::{
    FileRuntimeStore, NoopWorkers, ParakeetLaunchConfig, ParakeetLifecycleSeam, ParakeetPlacement,
    ParakeetProbeSeam, ParakeetRuntimeShared, ProviderName, ProviderRuntimeCoordinator,
    ProviderRuntimeNow, ProviderRuntimeState, ProviderStopCleanupRequest, ReasonCode,
    ReconcileContext, RuntimeClock, RuntimePhase, VecEventSink,
};

#[cfg(target_os = "linux")]
struct TestClock {
    millis: AtomicU64,
}
#[cfg(target_os = "linux")]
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
        thread::yield_now();
    }
}

fn journal() -> PathBuf {
    let root = std::env::temp_dir().join(format!("solstone-parakeet-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[cfg(target_os = "linux")]
fn fixture_launch_paths(
    _: &std::path::Path,
) -> (PathBuf, PathBuf, Option<PathBuf>, BTreeMap<String, String>) {
    (
        crate::fixture_binary::path().to_path_buf(),
        PathBuf::from("test-ready"),
        None,
        BTreeMap::new(),
    )
}

#[cfg(target_os = "linux")]
fn pump(
    coordinator: &ProviderRuntimeCoordinator,
    now: ProviderRuntimeNow,
    state: &mut ProviderRuntimeState,
    processes: &mut Vec<solstone_core_system::provider_runtime::ManagedProcess>,
    shared: &ParakeetRuntimeShared,
    context: &mut ReconcileContext<'_>,
) {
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
}

#[cfg(windows)]
#[test]
fn parakeet_launches_through_the_real_lifecycle_seam_and_reaches_ready() {
    let journal = journal();
    let package = journal.join("signed-fixture-package");
    let bin = package.join("bin");
    std::fs::create_dir_all(&bin).expect("fixture package bin");
    for name in ["e2e-driver.exe", "solstone-core-parakeet-serve.exe"] {
        std::fs::copy(crate::fixture_binary::path(), bin.join(name))
            .expect("copy fixture into package bin");
    }
    let output = std::process::Command::new(bin.join("e2e-driver.exe"))
        .args([
            "parakeet-e2e-driver",
            journal.to_str().expect("journal path"),
            package.to_str().expect("package path"),
        ])
        .output()
        .expect("run windows parakeet e2e driver");
    assert!(
        output.status.success(),
        "windows parakeet e2e driver failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("PARAKEET_E2E_WINDOWS_PROOF=pass"));
    let _ = std::fs::remove_dir_all(journal);
}

#[cfg(windows)]
#[test]
fn a_start_reports_exit_ignores_another_process_and_keeps_a_slow_helper_for_stop() {
    let root = tempfile::tempdir().expect("start proof directory");
    let package = root.path().join("package");
    let bin = package.join("bin");
    std::fs::create_dir_all(&bin).expect("fixture package bin");
    for name in ["start-driver.exe", "solstone-core-parakeet-serve.exe"] {
        std::fs::copy(crate::fixture_binary::path(), bin.join(name))
            .expect("copy fixture into package bin");
    }
    let output = std::process::Command::new(bin.join("start-driver.exe"))
        .arg("parakeet-start-driver")
        .arg(root.path().join("journal"))
        .arg(&package)
        .output()
        .expect("run windows parakeet start driver");
    assert!(
        output.status.success(),
        "windows parakeet start driver failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("PARAKEET_START_WINDOWS_PROOF=pass"));
}

#[cfg(target_os = "linux")]
#[test]
fn parakeet_launches_through_the_real_lifecycle_seam_and_reaches_ready() {
    let journal = journal();
    #[cfg(unix)]
    let _generation = crate::fixture_binary::TestGeneration::admit(&journal);
    let (binary_path, model_path, package_root, env_updates) = fixture_launch_paths(&journal);
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let clock: Arc<dyn RuntimeClock> = Arc::new(TestClock {
        millis: AtomicU64::new(0),
    });
    let mut truth = NoopWorkers;
    let mut lifecycle = ParakeetLifecycleSeam::with_timeouts(
        shared.clone(),
        clock.clone(),
        Duration::from_secs(5),
        Duration::from_millis(1),
        Duration::from_secs(1),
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
            env_updates,
            gpu_index: None,
            binary_path,
            model_path,
            package_root,
            journal_path: journal.clone(),
            threads: 4,
            desired_fingerprint_json: "{}".to_owned(),
            desired_fingerprint_sha256: "desired-a".to_owned(),
            placement: ParakeetPlacement::Cpu,
        },
    );

    // Seed a stale legacy port file to prove launch unlinks it and never writes one.
    let port_path = journal.join("health/parakeet-cpp.port");
    std::fs::create_dir_all(port_path.parent().unwrap()).unwrap();
    std::fs::write(&port_path, "5015").unwrap();

    let mut processes = vec![];
    let now = ProviderRuntimeNow {
        monotonic_seconds: 0.0,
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
        pump(
            &coordinator,
            now,
            &mut state,
            &mut processes,
            &shared,
            &mut context,
        );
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

    // Parakeet now runs over owner-scoped socket/pipe IPC with zero TCP port file.
    assert!(
        !port_path.exists(),
        "stale health/parakeet-cpp.port must be removed and never written"
    );
    assert_eq!(health["process"]["port"].as_u64(), Some(0));
    assert_eq!(health["process"]["name"], "solstone-core-parakeet-serve");
    assert!(
        solstone_core_system::provider_runtime::probe_parakeet_cpp_server(
            &journal,
            Duration::from_secs(1),
        )
        .is_ok()
    );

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
        pump(
            &coordinator,
            now,
            &mut state,
            &mut processes,
            &shared,
            &mut context,
        );
        if state.latest_phase == RuntimePhase::Stopped {
            break;
        }
    }
    assert_eq!(state.latest_phase, RuntimePhase::Stopped);
    assert!(processes.is_empty());
    assert!(!port_path.exists());

    let _ = std::fs::remove_dir_all(journal);
}

#[cfg(windows)]
#[test]
fn queued_analysis_authenticates_after_provider_readiness_and_rotation_without_leaking_to_other_children()
 {
    let root = std::env::temp_dir().join(format!("pq-{}", std::process::id()));
    std::fs::create_dir_all(root.join("bin")).expect("fixture bin");
    for name in [
        "queue-driver.exe",
        "solstone.exe",
        "solstone-core-parakeet-serve.exe",
    ] {
        std::fs::copy(crate::fixture_binary::path(), root.join("bin").join(name))
            .expect("fixture executable");
    }
    let output = std::process::Command::new(root.join("bin/queue-driver.exe"))
        .args([
            "parakeet-queue-driver",
            root.to_str().expect("fixture root"),
        ])
        .output()
        .expect("native queue proof");
    assert!(
        output.status.success(),
        "native queue proof: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("PARAKEET_QUEUE_CAPABILITY_PROOF=pass")
    );
    for tag in [
        "authenticated-1",
        "authenticated-2",
        "unrelated",
        "unbound",
        "revoked",
    ] {
        assert!(root.join(format!("{tag}.json")).is_file());
    }
    std::fs::remove_dir_all(root).expect("remove native queue fixture");
}
