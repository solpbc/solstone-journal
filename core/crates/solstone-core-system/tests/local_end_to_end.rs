// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(target_os = "linux")]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use solstone_core_system::provider_runtime::{
    FileRuntimeStore, LocalHost, LocalLifecycleSeam, LocalProbeSeam, LocalRuntimeShared,
    LocalTruthConfig, LocalTruthSeam, ManagedProcess, ProviderName, ProviderRuntimeCoordinator,
    ProviderRuntimeNow, ProviderRuntimeState, ReasonCode, ReconcileContext, RuntimeClock,
    RuntimePhase, VecEventSink,
};
use solstone_core_system::vulkan_observe::VulkanObservation;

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
        thread::yield_now();
    }
}
fn journal() -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!("solstone-local-e2e-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    crate::local_installed_fixture::install(&root, "test-ready");
    std::fs::create_dir_all(root.join("config")).unwrap();
    std::fs::write(
        root.join("config/journal.json"),
        br#"{"providers":{"active":{"provider":"local"}}}"#,
    )
    .unwrap();
    root
}
fn pump(
    c: &ProviderRuntimeCoordinator,
    n: ProviderRuntimeNow,
    s: &mut ProviderRuntimeState,
    p: &mut Vec<ManagedProcess>,
    sh: &LocalRuntimeShared,
    x: &mut ReconcileContext<'_>,
) {
    if let Some(f) = s.truth.as_mut()
        && f.result.is_none()
    {
        f.result = Some(sh.results().wait_for_truth(&f.fence));
    }
    if let Some(f) = s.start.as_mut()
        && f.result.is_none()
    {
        f.result = Some(sh.results().wait_for_launch(&f.fence));
    }
    if let Some(f) = s.stop_cleanup.as_mut()
        && f.result.is_none()
    {
        f.result = Some(sh.results().wait_for_stop_cleanup(&f.fence));
    }
    if let Some(f) = s.probe.as_mut()
        && f.result.is_none()
    {
        f.result = Some(sh.results().wait_for_probe(&f.fence));
    }
    c.reconcile(n, s, p, x);
}
#[test]
fn ac18_real_coordinator_seams_and_store() {
    let journal = journal();
    let _generation = crate::fixture_binary::TestGeneration::admit(&journal);
    let shared = Arc::new(LocalRuntimeShared::default());
    let clock: Arc<dyn RuntimeClock> = Arc::new(TestClock {
        millis: AtomicU64::new(0),
    });
    let mut truth = LocalTruthSeam::with_config(
        shared.clone(),
        LocalTruthConfig {
            windows_package: None,
            journal_path: journal.clone(),
            platform: LocalHost::Linux,
            arch: std::env::consts::ARCH,
            nvidia_probe: Some(solstone_core_local::NvidiaProbe::absent()),
            vulkan: VulkanObservation {
                devices: vec![solstone_core_local::VulkanDevice {
                    index: 0,
                    name: "fixture GPU".into(),
                    device_type: Some(2),
                    vram_mib: 16_000,
                }],
                succeeded: true,
            },
        },
    );
    let mut lifecycle = LocalLifecycleSeam::with_timeouts(
        shared.clone(),
        clock.clone(),
        Duration::from_secs(5),
        Duration::from_millis(1),
        Duration::from_secs(1),
    )
    .with_journal(&journal);
    let mut probe = LocalProbeSeam::new(shared.clone(), journal.clone());
    let mut store =
        FileRuntimeStore::new(journal.clone(), ProviderName::Local, shared.clone(), clock);
    let mut sink = VecEventSink::default();
    let c = ProviderRuntimeCoordinator::new();
    let mut s = ProviderRuntimeState::new(ProviderName::Local);
    let mut ps = vec![];
    let n = ProviderRuntimeNow {
        monotonic_seconds: 0.0,
    };
    {
        let mut x = ReconcileContext {
            truth: &mut truth,
            lifecycle: &mut lifecycle,
            probe: &mut probe,
            store: &mut store,
            sink: &mut sink,
            gate: None,
        };
        c.reconcile(n, &mut s, &mut ps, &mut x);
    }
    let f = s.truth.as_ref().unwrap().fence.clone();
    s.truth.as_mut().unwrap().result = Some(shared.results().wait_for_truth(&f));
    let fp = s
        .truth
        .as_ref()
        .unwrap()
        .result
        .as_ref()
        .unwrap()
        .desired_fingerprint
        .clone()
        .unwrap();
    assert!(
        shared.launch_request_for(&Some(fp)).is_some(),
        "truth recorded the pinned launch request"
    );
    for _ in 0..6 {
        let mut x = ReconcileContext {
            truth: &mut truth,
            lifecycle: &mut lifecycle,
            probe: &mut probe,
            store: &mut store,
            sink: &mut sink,
            gate: None,
        };
        pump(&c, n, &mut s, &mut ps, &shared, &mut x);
        if s.latest_phase == RuntimePhase::Ready {
            break;
        }
    }
    assert_eq!(s.latest_phase, RuntimePhase::Ready);
    assert_eq!(ps.len(), 1);
    let port = journal.join("health/local.port");
    let health: serde_json::Value = serde_json::from_slice(
        &std::fs::read(journal.join("health/providers/runtime/local.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(health["phase"], "ready");
    assert!(port.exists());
    let published_port = std::fs::read_to_string(&port)
        .expect("port file")
        .trim()
        .parse::<u16>()
        .expect("port number");
    assert_eq!(
        health["process"]["port"].as_u64(),
        Some(u64::from(published_port))
    );
    assert!(health["incarnation"].is_string());
    assert!(health["generation"].is_u64());
    assert!(health["attempt"].is_u64());
    let mut probed_ready = false;
    for _ in 0..4 {
        let mut x = ReconcileContext {
            truth: &mut truth,
            lifecycle: &mut lifecycle,
            probe: &mut probe,
            store: &mut store,
            sink: &mut sink,
            gate: None,
        };
        pump(&c, n, &mut s, &mut ps, &shared, &mut x);
        if s.latest_reason_code == Some(ReasonCode::known("probe-ready")) {
            probed_ready = true;
            break;
        }
    }
    assert!(
        probed_ready,
        "expected a probe-ready reason code, got {:?}",
        s.latest_reason_code
    );
    std::fs::write(
        journal.join("config/journal.json"),
        br#"{"providers":{"active":{"provider":"google"}}}"#,
    )
    .unwrap();
    s.next_truth_at = 0.0;
    for _ in 0..6 {
        let mut x = ReconcileContext {
            truth: &mut truth,
            lifecycle: &mut lifecycle,
            probe: &mut probe,
            store: &mut store,
            sink: &mut sink,
            gate: None,
        };
        pump(&c, n, &mut s, &mut ps, &shared, &mut x);
        if s.latest_phase == RuntimePhase::NotDesired && s.stop_cleanup.is_none() {
            break;
        }
    }
    assert_eq!(s.latest_phase, RuntimePhase::NotDesired);
    assert!(ps.iter().all(|process| !process.running));
    assert!(!port.exists());
    let _ = std::fs::remove_dir_all(journal);
}
