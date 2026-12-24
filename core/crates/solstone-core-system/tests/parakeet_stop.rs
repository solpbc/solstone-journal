// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use solstone_core_system::process::{
    ExecutionState, InspectResult, ProcessInstanceSource, SystemProcessInstanceSource,
};
use solstone_core_system::provider_runtime::{
    LaunchOutcomeStatus, LifecycleSeam, ManagedProcess, PARAKEET_SERVER_PROCESS_NAME,
    ParakeetLaunchConfig, ParakeetLifecycleSeam, ParakeetPlacement, ParakeetRuntimeShared,
    ProviderFence, ProviderName, ProviderRuntimeState, ProviderStopCleanupRequest, ReasonCode,
    RuntimeClock, RuntimePhase, StopCleanupStatus, SystemRuntimeClock, probe_parakeet_cpp_server,
};

fn fence(attempt: u32) -> ProviderFence {
    ProviderFence {
        incarnation: "test".to_owned(),
        generation: 1,
        fingerprint: Some("fingerprint".to_owned()),
        attempt,
    }
}

fn launch(model_path: &str) -> ParakeetLaunchConfig {
    ParakeetLaunchConfig {
        binary_backend: "cpu".to_owned(),
        env_updates: BTreeMap::new(),
        gpu_index: None,
        binary_path: crate::fixture_binary::path().to_path_buf(),
        model_path: PathBuf::from(model_path),
        package_root: None,
        journal_path: PathBuf::from("test-journal"),
        threads: 1,
        desired_fingerprint_json: "{}".to_owned(),
        desired_fingerprint_sha256: "desired".to_owned(),
        placement: ParakeetPlacement::Cpu,
    }
}

fn seam(
    shared: Arc<ParakeetRuntimeShared>,
    warmup_timeout: Duration,
    termination_timeout: Duration,
) -> (
    ParakeetLifecycleSeam,
    tempfile::TempDir,
    crate::fixture_binary::TestGeneration,
) {
    let journal = tempfile::tempdir().expect("temporary journal");
    let generation = crate::fixture_binary::TestGeneration::admit(journal.path());
    let clock: Arc<dyn RuntimeClock> = Arc::new(SystemRuntimeClock::default());
    let seam = ParakeetLifecycleSeam::with_timeouts(
        shared,
        clock,
        warmup_timeout,
        Duration::from_millis(1),
        termination_timeout,
    )
    .with_journal(journal.path());
    (seam, journal, generation)
}

fn start(
    lifecycle: &mut ParakeetLifecycleSeam,
    shared: &ParakeetRuntimeShared,
    model_path: &str,
    start_fence: &ProviderFence,
) -> solstone_core_system::provider_runtime::ProviderLaunchOutcome {
    let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
    state.desired_fingerprint = Some("desired".to_owned());
    shared.record_launch_request(state.desired_fingerprint.clone(), launch(model_path));
    lifecycle.dispatch_start(&state, start_fence);
    shared.results().wait_for_launch(start_fence)
}

#[cfg(target_os = "linux")]
fn is_running(pid: u32) -> bool {
    matches!(
        SystemProcessInstanceSource.inspect(pid),
        InspectResult::Present {
            execution: ExecutionState::Running,
            ..
        }
    )
}

#[cfg(target_os = "linux")]
fn assert_ended(pid: u32) {
    assert_eq!(
        SystemProcessInstanceSource.inspect(pid),
        InspectResult::Absent,
        "stop ended the helper"
    );
}

/// Ends the process when the test does, however it ends.
#[cfg(target_os = "linux")]
struct Helper(std::process::Child);

#[cfg(target_os = "linux")]
impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn stop_state(managed: ManagedProcess) -> ProviderRuntimeState {
    let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
    state.pending_stop_request = Some(ProviderStopCleanupRequest {
        managed,
        reason_code: ReasonCode::known("cleanup-succeeded"),
        target_phase: RuntimePhase::Stopped,
        target_reason_code: Some(ReasonCode::known("cleanup-succeeded")),
        admission_exclusive: false,
        orphaned_start_outcome: false,
    });
    state
}

#[cfg(target_os = "linux")]
#[test]
fn stopping_the_same_managed_process_twice_is_idempotent() {
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let (mut lifecycle, _journal, _generation) = seam(
        shared.clone(),
        Duration::from_millis(200),
        Duration::from_secs(2),
    );
    let started = start(&mut lifecycle, &shared, "test-hold", &fence(1));
    assert_eq!(started.status, LaunchOutcomeStatus::WarmupTimeout);
    let managed = started.managed.expect("warmup timeout retains the child");
    assert_eq!(managed.name, PARAKEET_SERVER_PROCESS_NAME);
    assert!(managed.fence.is_none());

    let first_fence = fence(2);
    lifecycle.dispatch_stop(&stop_state(managed.clone()), &first_fence);
    let first = shared.results().wait_for_stop_cleanup(&first_fence);
    assert_eq!(first.status, StopCleanupStatus::Stopped);

    let second_fence = fence(3);
    lifecycle.dispatch_stop(&stop_state(managed), &second_fence);
    let second = shared.results().wait_for_stop_cleanup(&second_fence);
    assert_eq!(second.status, StopCleanupStatus::Stopped);
    assert_eq!(second.managed, None);
}

#[cfg(target_os = "linux")]
#[test]
fn dispatch_stop_reports_cleanup_failed_for_a_term_resistant_child() {
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let (mut starting, _journal, _generation) = seam(
        shared.clone(),
        Duration::from_secs(5),
        Duration::from_secs(1),
    );
    let started = start(&mut starting, &shared, "test-ready-block-term", &fence(1));
    assert_eq!(started.status, LaunchOutcomeStatus::Ready);
    let managed = started.managed.expect("ready child");

    let (mut failing, _failing_journal, _failing_generation) =
        seam(shared.clone(), Duration::from_secs(5), Duration::ZERO);
    let stop_fence = fence(2);
    failing.dispatch_stop(&stop_state(managed), &stop_fence);
    let failed = shared.results().wait_for_stop_cleanup(&stop_fence);
    assert_eq!(failed.status, StopCleanupStatus::CleanupFailed);
    assert_eq!(
        failed.reason_code,
        ReasonCode::known("cleanup-attempt-failed")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_ready_helper_is_found_and_ended_by_a_later_stop() {
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let (mut lifecycle, _journal, _generation) = seam(
        shared.clone(),
        Duration::from_secs(30),
        Duration::from_secs(2),
    );
    let started = start(&mut lifecycle, &shared, "test-ready", &fence(1));
    assert_eq!(started.status, LaunchOutcomeStatus::Ready);
    let managed = started.managed.expect("ready helper");
    assert_eq!(managed.fence, Some(fence(1)));
    let pid = managed.pid;
    assert!(is_running(pid));

    let stop_fence = fence(2);
    lifecycle.dispatch_stop(&stop_state(managed), &stop_fence);
    let stopped = shared.results().wait_for_stop_cleanup(&stop_fence);
    assert_eq!(stopped.status, StopCleanupStatus::Stopped);
    assert_ended(pid);
}

#[cfg(target_os = "linux")]
#[test]
fn a_helper_that_exits_during_warmup_leaves_no_process() {
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let (mut lifecycle, _journal, _generation) = seam(
        shared.clone(),
        Duration::from_secs(30),
        Duration::from_secs(1),
    );
    let started = start(&mut lifecycle, &shared, "exit-early", &fence(1));
    assert_eq!(started.status, LaunchOutcomeStatus::Exited);
    assert_eq!(started.reason_code, ReasonCode::known("process-exited"));
    assert_eq!(started.managed, None);
}

#[cfg(target_os = "linux")]
#[test]
fn another_process_answering_ready_never_stands_in_for_the_launched_helper() {
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let (mut lifecycle, journal, _generation) = seam(
        shared.clone(),
        Duration::from_millis(500),
        Duration::from_secs(2),
    );
    let other = Helper(
        std::process::Command::new(crate::fixture_binary::path())
            .args(["serve", "--model", "test-ready", "--backend", "cpu"])
            .arg("--journal")
            .arg(journal.path())
            .spawn()
            .expect("spawn the other helper"),
    );
    let answers = || probe_parakeet_cpp_server(journal.path(), Duration::from_secs(1)).is_ok();
    for _ in 0..200 {
        if answers() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(answers(), "fixture precondition: the other helper is ready");

    let started = start(&mut lifecycle, &shared, "test-hold", &fence(1));
    assert_eq!(started.status, LaunchOutcomeStatus::WarmupTimeout);
    let managed = started.managed.expect("warmup timeout keeps the helper");
    assert_eq!(managed.fence, None);
    assert_ne!(managed.pid, other.0.id());
    assert!(is_running(managed.pid), "a slow helper is kept, not ended");

    let launched_pid = managed.pid;
    let stop_fence = fence(2);
    lifecycle.dispatch_stop(&stop_state(managed), &stop_fence);
    let stopped = shared.results().wait_for_stop_cleanup(&stop_fence);
    assert_eq!(stopped.status, StopCleanupStatus::Stopped);
    assert_ended(launched_pid);
    assert!(answers(), "the other helper was never asked to stop");
}

#[test]
fn dispatch_stop_reports_cancelled_without_a_child() {
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let (mut lifecycle, _journal, _generation) = seam(
        shared.clone(),
        Duration::from_secs(1),
        Duration::from_secs(1),
    );
    let mut cancelled = stop_state(ManagedProcess {
        id: "parakeet:cancelled".to_owned(),
        pid: 0,
        name: PARAKEET_SERVER_PROCESS_NAME.to_owned(),
        running: true,
        fence: None,
    });
    cancelled.stop_cancelled = true;
    let stop_fence = fence(1);
    lifecycle.dispatch_stop(&cancelled, &stop_fence);
    let outcome = shared.results().wait_for_stop_cleanup(&stop_fence);
    assert_eq!(outcome.status, StopCleanupStatus::Cancelled);
}

#[cfg(target_os = "linux")]
fn wait_for_ready(path: &Path) {
    for _ in 0..200 {
        if path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("fixture did not signal readiness");
}

#[cfg(target_os = "linux")]
fn process_is_gone(pid: u32) -> bool {
    let pid = i32::try_from(pid).expect("fixture pid fits i32");
    matches!(
        nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), None),
        Err(nix::errno::Errno::ESRCH)
    )
}

#[cfg(target_os = "linux")]
#[test]
fn linux_sigkill_of_spawner_kills_direct_child() {
    let root = tempfile::tempdir().expect("temporary journal");
    let ready = root.path().join("host-death-ready");
    let mut spawner = std::process::Command::new(crate::fixture_binary::path())
        .args(["host-death-direct", ready.to_str().expect("utf8")])
        .spawn()
        .expect("spawn host-death-direct fixture");
    wait_for_ready(&ready);
    let grandchild_pid: u32 = std::fs::read_to_string(&ready)
        .expect("read host-death child pid")
        .trim()
        .parse()
        .expect("host-death child published its pid");
    assert!(
        !process_is_gone(grandchild_pid),
        "fixture precondition: direct child is alive before SIGKILL"
    );
    let spawner_pid = spawner.id();
    nix::sys::signal::kill(
        nix::unistd::Pid::from_raw(i32::try_from(spawner_pid).expect("spawner pid fits i32")),
        nix::sys::signal::Signal::SIGKILL,
    )
    .expect("sigkill host-death spawner");
    for _ in 0..200 {
        if process_is_gone(grandchild_pid) && process_is_gone(spawner_pid) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        process_is_gone(grandchild_pid),
        "direct child {grandchild_pid} survived SIGKILL of its spawner"
    );
    let _ = spawner.wait();
}
