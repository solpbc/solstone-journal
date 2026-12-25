// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bundled local-model standby controller: unloads the local model when outside
//! an off-hours window, paused on battery, or idle past the timeout, and wakes
//! it cleanly when queued or direct local work arrives.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::processing::{ProcessingHoldReason, processing_hold_reason, processing_settings};
use crate::queue::{LocalAnalysisPause, LocalWork, TaskQueue};

use super::model::{ProviderRuntimeState, RuntimePhase, is_local_standby_reason};
use super::store::RuntimeClock;

/// Unload bundled local model after 10 minutes of zero local work when
/// `processing.unload_when_idle` is enabled.
pub const IDLE_UNLOAD_SECONDS: f64 = 600.0;

#[derive(Default)]
struct SharedStandby {
    reason: Mutex<Option<&'static str>>,
    wake_requested: AtomicBool,
    check_asked: AtomicBool,
}

/// Thread-safe handle shared between `LocalIdleStandby`, `LocalTruthSeam`, and
/// the supervisor's `local_inference_snapshot` RPC source.
#[derive(Clone, Default)]
pub struct LocalStandbyHandle {
    shared: Arc<SharedStandby>,
}

impl LocalStandbyHandle {
    pub fn reason(&self) -> Option<&'static str> {
        *self.shared.reason.lock().expect("local standby reason")
    }

    pub fn set_reason(&self, next: Option<&'static str>) {
        *self.shared.reason.lock().expect("local standby reason") = next;
    }

    pub fn is_idle_unloaded(&self) -> bool {
        self.reason() == Some("idle-unloaded")
    }

    /// A caller asked the supervisor for the engine. If there was none to offer,
    /// the next tick wakes an `idle-unloaded` local model, which is how a
    /// non-queued caller like `sense` `describe`/`depict` or `solstone local
    /// generate` wakes it. A running check of what is due has then found work,
    /// whether the engine is loaded or not.
    pub fn engine_requested(&self, queue: &TaskQueue, offered: bool) {
        if !offered && self.is_idle_unloaded() {
            self.shared.wake_requested.store(true, Ordering::Release);
        }
        if queue.due_check_running() {
            self.shared.check_asked.store(true, Ordering::Release);
        }
    }

    fn take_wake_requested(&self) -> bool {
        self.shared.wake_requested.swap(false, Ordering::AcqRel)
    }

    fn clear_requests(&self) {
        self.shared.wake_requested.store(false, Ordering::Release);
        self.shared.check_asked.store(false, Ordering::Release);
    }
}

/// Evaluate boot-time / truth-time standby directly from journal config and
/// live hold reason so a supervisor starting during closed off-hours or on
/// battery never launches a 4-5 GB local model first.
pub(super) fn immediate_hold_standby_reason(
    config: &serde_json::Map<String, serde_json::Value>,
    hold: Option<ProcessingHoldReason>,
) -> Option<&'static str> {
    let settings = processing_settings(config).ok()?;
    match hold {
        Some(ProcessingHoldReason::PausedOnBattery) => Some("paused-on-battery"),
        Some(ProcessingHoldReason::DeferredWindowClosed) if settings.unload_when_idle => {
            Some("deferred-window-closed")
        }
        _ => None,
    }
}

#[derive(Default)]
struct StandbyMemory {
    quiet_since: Option<f64>,
    pause: Option<LocalAnalysisPause>,
    waking: bool,
}

pub(super) struct LocalIdleStandby {
    journal: PathBuf,
    queue: TaskQueue,
    clock: Arc<dyn RuntimeClock>,
    handle: LocalStandbyHandle,
    idle_seconds: f64,
    memory: Mutex<StandbyMemory>,
}

impl LocalIdleStandby {
    pub(super) fn new(
        journal: PathBuf,
        queue: TaskQueue,
        clock: Arc<dyn RuntimeClock>,
        handle: LocalStandbyHandle,
    ) -> Self {
        Self::with_idle_seconds(journal, queue, clock, handle, IDLE_UNLOAD_SECONDS)
    }

    pub(super) fn with_idle_seconds(
        journal: PathBuf,
        queue: TaskQueue,
        clock: Arc<dyn RuntimeClock>,
        handle: LocalStandbyHandle,
        idle_seconds: f64,
    ) -> Self {
        Self {
            journal,
            queue,
            clock,
            handle,
            idle_seconds,
            memory: Mutex::new(StandbyMemory::default()),
        }
    }

    #[cfg(debug_assertions)]
    pub(super) fn unloading_after(mut self, idle_seconds: f64) -> Self {
        self.idle_seconds = idle_seconds;
        self
    }

    /// Synchronize standby state with live policy, queue depth, and wake signals.
    /// Returns `true` when the supervisor should trigger an immediate truth pass
    /// (`state.next_truth_at = now`).
    pub(super) fn advance(&self, state: &mut ProviderRuntimeState, now_monotonic: f64) -> bool {
        let config = match solstone_core_journal_config::read_journal_config(&self.journal) {
            Ok(read) => read.config.unwrap_or_default(),
            Err(_) => return false,
        };
        let bundled_active = solstone_core_local::bundled_local_model_holds_gpu(&config);
        let hold = processing_hold_reason(&self.journal);
        let settings = processing_settings(&config).ok();
        let unload_when_idle = settings.is_some_and(|s| s.unload_when_idle);
        self.advance_with_inputs(state, now_monotonic, bundled_active, unload_when_idle, hold)
    }

    /// What needs the model now. A scheduled check that asked for the engine
    /// counts as work on the first pass that finds the queue empty after it, so
    /// the whole idle wait follows it.
    fn local_work(&self) -> LocalWork {
        let asked = &self.handle.shared.check_asked;
        match self.queue.local_work() {
            LocalWork::None if asked.swap(false, Ordering::AcqRel) => LocalWork::Other,
            work => work,
        }
    }

    pub(super) fn advance_with_inputs(
        &self,
        state: &mut ProviderRuntimeState,
        now_monotonic: f64,
        bundled_active: bool,
        unload_when_idle: bool,
        hold: Option<ProcessingHoldReason>,
    ) -> bool {
        let mut memory = self.memory.lock().expect("local standby state");
        let current_reason = self.handle.reason();

        // Shutting down or switched off bundled local: release everything cleanly.
        if state.shutdown_requested || !bundled_active {
            self.handle.set_reason(None);
            self.handle.clear_requests();
            *memory = StandbyMemory::default();
            return false;
        }

        // If waking up from standby and we either reached Ready or hit a terminal
        // failure/block, release our admission pause so the queue never wedges.
        if memory.waking {
            match state.latest_phase {
                RuntimePhase::Ready
                | RuntimePhase::Failed
                | RuntimePhase::HostBlocked
                | RuntimePhase::ArtifactNotReady
                | RuntimePhase::StateCorrupt
                | RuntimePhase::StateUnavailable => {
                    memory.waking = false;
                    memory.pause = None;
                    memory.quiet_since = None;
                }
                _ => {}
            }
        }

        // Policy-driven hold (paused on battery, or deferred window closed with unload enabled).
        let policy_reason = match hold {
            Some(ProcessingHoldReason::PausedOnBattery) => Some("paused-on-battery"),
            Some(ProcessingHoldReason::DeferredWindowClosed) if unload_when_idle => {
                Some("deferred-window-closed")
            }
            _ => None,
        };

        if let Some(target_reason) = policy_reason {
            memory.quiet_since = None;
            memory.waking = false;
            self.handle.clear_requests();

            if current_reason == Some(target_reason) {
                if state.latest_phase == RuntimePhase::NotDesired && state.stop_cleanup.is_none() {
                    memory
                        .pause
                        .get_or_insert_with(|| self.queue.pause_local_analysis())
                        .set_thinking_only(true);
                }
                return false;
            }

            // Boot-time or already stopped: enter standby immediately before any launch.
            if matches!(
                state.latest_phase,
                RuntimePhase::Stopped
                    | RuntimePhase::Observing
                    | RuntimePhase::NotDesired
                    | RuntimePhase::Starting
                    | RuntimePhase::Warming
            ) {
                self.handle.set_reason(Some(target_reason));
                memory
                    .pause
                    .get_or_insert_with(|| self.queue.pause_local_analysis())
                    .set_thinking_only(true);
                state.next_truth_at = now_monotonic;
                return true;
            }

            // Running (Ready / ReadyProofUnavailable): drain active local work first.
            if matches!(
                state.latest_phase,
                RuntimePhase::Ready | RuntimePhase::ReadyProofUnavailable
            ) {
                if memory.pause.is_none() {
                    memory.pause = Some(self.queue.pause_local_analysis());
                }
                if !memory.pause.as_ref().expect("drain pause").is_idle() {
                    return false;
                }
                self.handle.set_reason(Some(target_reason));
                state.next_truth_at = now_monotonic;
                return true;
            }

            return false;
        }

        // No policy hold (gate open or realtime, and not paused on battery).
        if current_reason.is_none() && !memory.waking {
            // The hold ended before the reservation drained.
            memory.pause = None;
        }
        if current_reason.is_some() {
            // A previously dispatched observation may still order a stop.
            // Do not mistake the outgoing child's Ready for a successful wake.
            if state.truth.is_some()
                || state.stop_cleanup.is_some()
                || state.pending_stop_request.is_some()
            {
                return false;
            }
            memory
                .pause
                .get_or_insert_with(|| self.queue.pause_local_analysis())
                .set_thinking_only(false);
        }
        // If we are still in a policy standby reason, leave it now.
        if matches!(
            current_reason,
            Some("deferred-window-closed" | "paused-on-battery")
        ) {
            let has_work =
                self.local_work() == LocalWork::Other || self.handle.take_wake_requested();
            if !unload_when_idle || has_work {
                memory.waking = true;
                memory.quiet_since = None;
                self.handle.set_reason(None);
                state.next_truth_at = now_monotonic;
                return true;
            }
            // Window opened while unload_when_idle is on and nothing needs the model:
            // stay unloaded as `idle-unloaded` with a pause guard so incoming work wakes cleanly.
            self.handle.set_reason(Some("idle-unloaded"));
            state.next_truth_at = now_monotonic;
            return true;
        }

        // If currently idle-unloaded: wake on config opt-out, queued/discovered work, or direct RPC wake.
        if current_reason == Some("idle-unloaded") {
            let work = self.local_work();
            let wake_now =
                !unload_when_idle || work == LocalWork::Other || self.handle.take_wake_requested();
            if wake_now {
                memory.waking = true;
                memory.quiet_since = None;
                self.handle.set_reason(None);
                state.next_truth_at = now_monotonic;
                return true;
            }
            // The reason is set before the engine is stopped and the record says
            // so. A check with work reads that record, so it waits for both.
            let settled = match state.latest_phase {
                RuntimePhase::Ready
                | RuntimePhase::ReadyProofUnavailable
                | RuntimePhase::StopDeferred
                | RuntimePhase::Stopping => false,
                RuntimePhase::NotDesired => state
                    .latest_reason_code
                    .as_ref()
                    .is_some_and(|code| code.as_str() == "idle-unloaded"),
                _ => true,
            };
            if settled
                && work == LocalWork::DueCheck
                && let Some(pause) = &memory.pause
            {
                pause.admit_due_check();
            }
            return false;
        }

        // If runtime itself persisted a standby reason (e.g. from boot-time truth)
        // without our handle having set it yet, wake when allowed and needed.
        if state.latest_phase == RuntimePhase::NotDesired
            && state
                .latest_reason_code
                .as_ref()
                .is_some_and(|code| is_local_standby_reason(code.as_str()))
            && !memory.waking
        {
            // A check can't ask for this wake: that needs the handle's reason.
            let has_work =
                self.local_work() != LocalWork::None || self.handle.take_wake_requested();
            if !unload_when_idle || has_work {
                if memory.pause.is_none() {
                    memory.pause = Some(self.queue.pause_local_analysis());
                }
                memory.waking = true;
                self.handle.set_reason(None);
                state.next_truth_at = now_monotonic;
                return true;
            }
        }

        // Otherwise model is running (or starting). Track idle time for `idle-unloaded`.
        if !unload_when_idle
            || !matches!(
                state.latest_phase,
                RuntimePhase::Ready | RuntimePhase::ReadyProofUnavailable
            )
            || memory.waking
        {
            memory.quiet_since = None;
            return false;
        }

        let work = self.local_work();
        if work == LocalWork::Other || self.handle.take_wake_requested() {
            memory.quiet_since = None;
            if memory.pause.is_some() && !memory.waking {
                memory.pause = None;
            }
            return false;
        }

        let now = self.clock.monotonic_seconds();
        let since = *memory.quiet_since.get_or_insert(now);
        if now - since < self.idle_seconds {
            return false;
        }

        // Idle threshold reached: acquire admission pause and double-check emptiness
        // before unloading so no racing work is lost or killed mid-flight.
        if memory.pause.is_none() {
            memory.pause = Some(self.queue.pause_local_analysis());
        }
        let work = self.local_work();
        if !memory.pause.as_ref().expect("idle pause").is_idle()
            || work != LocalWork::None
            || self.handle.take_wake_requested()
        {
            memory.pause = None;
            // A check doesn't restart the wait here, but the model stays until it ends.
            if work != LocalWork::DueCheck {
                memory.quiet_since = None;
            }
            return false;
        }

        memory.quiet_since = None;
        self.handle.set_reason(Some("idle-unloaded"));
        state.next_truth_at = now_monotonic;
        true
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::provider_runtime::model::ProviderName;
    use crate::queue::{ProcessState, ProcessStateProbe, TaskQueueOptions};
    use crate::request::{BusTaskRequest, ExecutionRequest, TaskArgv};
    use std::collections::BTreeMap;
    use std::path::Path;
    #[cfg(feature = "full-tests")]
    use std::sync::mpsc;
    use std::time::Duration;

    #[derive(Default)]
    struct TestClock(Mutex<f64>);
    impl RuntimeClock for TestClock {
        fn monotonic_seconds(&self) -> f64 {
            *self.0.lock().unwrap()
        }
        fn now_utc_rfc3339(&self) -> String {
            "2026-11-30T20:00:00Z".into()
        }
        fn sleep(&self, _: Duration) {}
    }
    impl TestClock {
        fn set(&self, seconds: f64) {
            *self.0.lock().unwrap() = seconds;
        }
    }

    struct UnknownProbe;
    impl ProcessStateProbe for UnknownProbe {
        fn state(&self, _: u32) -> ProcessState {
            ProcessState::Unknown
        }
    }

    pub(in crate::provider_runtime) fn test_queue(journal: &Path) -> TaskQueue {
        TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.to_path_buf(),
            cap_resolver: Arc::new(crate::cap::DefaultCapResolver::default()),
            process_state_probe: Arc::new(UnknownProbe),
            queue_sink: None,
            process_sink: None,
            ready: false,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        })
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn cancelled_battery_drain_resumes_the_next_callable_twice() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"}}}"#,
        )
        .unwrap();
        let (entered, started) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let wait = Mutex::new(wait);
        let queue = TaskQueue::with_callable_worker(
            TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: dir.path().into(),
                cap_resolver: Arc::new(crate::cap::DefaultCapResolver::default()),
                process_state_probe: Arc::new(UnknownProbe),
                queue_sink: None,
                process_sink: None,
                ready: true,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            },
            Arc::new(move |cmd: &[String], _| {
                entered.send(cmd.last().unwrap().clone()).unwrap();
                let _ = wait.lock().unwrap().recv_timeout(Duration::from_secs(10));
                0
            }),
        );
        let standby = LocalIdleStandby::new(
            dir.path().into(),
            queue.clone(),
            Arc::new(TestClock::default()),
            LocalStandbyHandle::default(),
        );
        let mut state = ProviderRuntimeState::new(ProviderName::Local);
        state.latest_phase = RuntimePhase::Ready;
        let submit = |day: &str| {
            let _ = queue.submit(ExecutionRequest::Bus(BusTaskRequest {
                cmd: TaskArgv::from_wire(vec![
                    "journal".into(),
                    "think".into(),
                    "--day".into(),
                    day.into(),
                ])
                .unwrap(),
                reference: format!("think:{day}"),
                day: Some(day.into()),
                scheduler_name: None,
                queue_if_active_cmd_differs: false,
                priority: None,
                daily_catchup_provenance: None,
            }));
        };
        submit("20261201");
        assert_eq!(
            started.recv_timeout(Duration::from_secs(5)).unwrap(),
            "20261201"
        );
        for next in ["20261202", "20261203"] {
            assert!(!standby.advance_with_inputs(
                &mut state,
                1.0,
                true,
                false,
                Some(ProcessingHoldReason::PausedOnBattery)
            ));
            submit(next);
            let independent = queue.pause_local_analysis();
            assert!(!standby.advance_with_inputs(&mut state, 2.0, true, false, None));
            assert!(
                standby.memory.lock().unwrap().pause.is_none(),
                "cancelled drain still owns a pause"
            );
            release.send(()).unwrap();
            drop(independent);
            assert_eq!(started.recv_timeout(Duration::from_secs(5)).unwrap(), next);
        }
        release.send(()).unwrap();
        let _ = queue.shutdown();
        queue.join_callable_workers().unwrap();
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn policy_stop_keeps_thinking_waiting_across_early_resume_but_allows_exempt_jobs() {
        let dir = tempfile::tempdir().unwrap();
        let queue = test_queue(dir.path());
        let standby = LocalIdleStandby::new(
            dir.path().into(),
            queue.clone(),
            Arc::new(TestClock::default()),
            LocalStandbyHandle::default(),
        );
        let mut state = ProviderRuntimeState::new(ProviderName::Local);
        let held = Some(ProcessingHoldReason::PausedOnBattery);
        state.latest_phase = RuntimePhase::Ready;
        assert!(standby.advance_with_inputs(&mut state, 0.0, true, true, held));
        state.latest_phase = RuntimePhase::NotDesired;
        standby.advance_with_inputs(&mut state, 1.0, true, true, held);
        let think = &["journal", "think", "--day", "20260101"][..];
        assert_eq!(
            queue.reserve_fixture(
                false,
                false,
                &[
                    ("waiting", think),
                    ("describe", &["journal", "describe", "segment"])
                ]
            ),
            ["describe"]
        );
        queue.finish_fixture();
        assert_eq!(
            queue.reserve_fixture(false, false, &[("check", &["journal", "brain", "refresh"])]),
            ["check"]
        );
        queue.finish_fixture();
        assert!(
            queue.reserve_fixture(true, false, &[]).is_empty(),
            "thinking ran before wake"
        );
        assert!(standby.advance_with_inputs(&mut state, 2.0, true, true, None));
        assert_eq!(
            queue.reserve_fixture(true, true, &[("own", &["journal", "brain", "refresh"])]),
            ["own"]
        );
        queue.finish_fixture();
        assert!(queue.reserve_fixture(true, false, &[]).is_empty());
        state.latest_phase = RuntimePhase::Ready;
        standby.advance_with_inputs(&mut state, 3.0, true, true, None);
        assert_eq!(queue.reserve_fixture(true, false, &[]), ["waiting"]);
        queue.finish_fixture();
    }

    #[test]
    fn boot_during_closed_off_hours_or_battery_enters_standby_without_launching() {
        let dir = tempfile::tempdir().unwrap();
        let queue = test_queue(dir.path());
        let clock = Arc::new(TestClock::default());
        let handle = LocalStandbyHandle::default();
        let standby = LocalIdleStandby::with_idle_seconds(
            dir.path().to_path_buf(),
            queue,
            clock,
            handle.clone(),
            600.0,
        );
        let mut state = ProviderRuntimeState::new(ProviderName::Local);
        state.latest_phase = RuntimePhase::Stopped;
        state.next_truth_at = 60.0;

        assert!(standby.advance_with_inputs(
            &mut state,
            1.0,
            true,
            true,
            Some(ProcessingHoldReason::DeferredWindowClosed),
        ));
        assert_eq!(handle.reason(), Some("deferred-window-closed"));
        assert_eq!(state.next_truth_at, 1.0);

        assert!(standby.advance_with_inputs(
            &mut state,
            2.0,
            true,
            true,
            Some(ProcessingHoldReason::PausedOnBattery),
        ));
        assert_eq!(handle.reason(), Some("paused-on-battery"));
        assert_eq!(state.next_truth_at, 2.0);
    }

    #[test]
    fn idle_unload_wakes_on_queued_work_and_rpc_request_and_releases_pause_on_ready_or_fail() {
        let dir = tempfile::tempdir().unwrap();
        let queue = test_queue(dir.path());
        let clock = Arc::new(TestClock::default());
        let handle = LocalStandbyHandle::default();
        let standby = LocalIdleStandby::with_idle_seconds(
            dir.path().to_path_buf(),
            queue.clone(),
            clock.clone(),
            handle.clone(),
            600.0,
        );
        let mut state = ProviderRuntimeState::new(ProviderName::Local);
        state.latest_phase = RuntimePhase::Ready;
        state.next_truth_at = 999.0;

        // First quiet tick starts timer.
        clock.set(100.0);
        assert!(!standby.advance_with_inputs(&mut state, 100.0, true, true, None));
        assert_eq!(handle.reason(), None);

        // Before 600s: stays loaded.
        clock.set(699.0);
        assert!(!standby.advance_with_inputs(&mut state, 699.0, true, true, None));
        assert_eq!(handle.reason(), None);

        // At 600s: unloads to `idle-unloaded` while holding admission pause.
        clock.set(700.0);
        assert!(standby.advance_with_inputs(&mut state, 700.0, true, true, None));
        assert_eq!(handle.reason(), Some("idle-unloaded"));
        assert_eq!(state.next_truth_at, 700.0);

        // Direct local_inference_snapshot RPC wake request clears standby.
        state.latest_phase = RuntimePhase::NotDesired;
        handle.engine_requested(&queue, false);
        assert!(standby.advance_with_inputs(&mut state, 705.0, true, true, None));
        assert_eq!(handle.reason(), None);
        assert_eq!(state.next_truth_at, 705.0);

        // Reaching Ready releases the waking pause.
        state.latest_phase = RuntimePhase::Ready;
        assert!(!standby.advance_with_inputs(&mut state, 710.0, true, true, None));

        // Unload again, then verify queued local analysis wakes it and Failed releases pause.
        clock.set(710.0);
        assert!(!standby.advance_with_inputs(&mut state, 710.0, true, true, None));
        clock.set(1310.0);
        assert!(standby.advance_with_inputs(&mut state, 1310.0, true, true, None));
        assert_eq!(handle.reason(), Some("idle-unloaded"));
        state.latest_phase = RuntimePhase::NotDesired;

        // Enqueue a think task -> the queue holds other work -> wakes standby.
        let _ = queue.submit(ExecutionRequest::Bus(BusTaskRequest {
            cmd: TaskArgv::from_wire(vec![
                "journal".into(),
                "think".into(),
                "--day".into(),
                "20261130".into(),
            ])
            .unwrap(),
            reference: "think:20261130".into(),
            day: Some("20261130".into()),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: None,
            daily_catchup_provenance: None,
        }));
        assert_eq!(queue.local_work(), LocalWork::Other);
        assert!(standby.advance_with_inputs(&mut state, 1315.0, true, true, None));
        assert_eq!(handle.reason(), None);

        // Failure during wake releases the pause cleanly so queue cannot wedge.
        state.latest_phase = RuntimePhase::Failed;
        assert!(!standby.advance_with_inputs(&mut state, 1320.0, true, true, None));
        assert!(standby.memory.lock().unwrap().pause.is_none());
    }

    /// A controller over a queue that really runs what it admits, one task at a
    /// time until the test ends it.
    #[cfg(feature = "full-tests")]
    struct Checked {
        _dir: tempfile::TempDir,
        queue: TaskQueue,
        clock: Arc<TestClock>,
        handle: LocalStandbyHandle,
        standby: LocalIdleStandby,
        state: ProviderRuntimeState,
        started: mpsc::Receiver<String>,
        finish: mpsc::Sender<()>,
        finish_describing: mpsc::Sender<()>,
    }

    #[cfg(feature = "full-tests")]
    impl Checked {
        const CHECK: [&'static str; 4] = ["solstone", "journal", "think", "--cadence"];
        const THINK: [&'static str; 4] = ["journal", "think", "--day", "20260101"];
        const DESCRIBE: [&'static str; 3] = ["journal", "describe", "segment"];
        const PATIENCE: Duration = Duration::from_secs(10);

        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir(dir.path().join("config")).unwrap();
            std::fs::write(
                dir.path().join("config/journal.json"),
                r#"{"providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"}}}"#,
            )
            .unwrap();
            let (start, started) = mpsc::channel();
            let (finish, finished) = mpsc::channel();
            let finished = Mutex::new(finished);
            let (finish_describing, described) = mpsc::channel();
            let described = Mutex::new(described);
            let queue = TaskQueue::with_callable_worker(
                TaskQueueOptions {
                    #[cfg(windows)]
                    read_file_grants: Vec::new(),
                    journal_root: dir.path().into(),
                    cap_resolver: Arc::new(crate::cap::DefaultCapResolver::default()),
                    process_state_probe: Arc::new(UnknownProbe),
                    queue_sink: None,
                    process_sink: None,
                    ready: true,
                    before_deadline_commit: None,
                    child_environment: BTreeMap::new(),
                    task_binary: None,
                },
                Arc::new(move |command: &[String], _| {
                    let _ = start.send(command.join(" "));
                    let ended = if command == Self::DESCRIBE {
                        &described
                    } else {
                        &finished
                    };
                    let _ = ended.lock().unwrap().recv_timeout(Self::PATIENCE);
                    0
                }),
            );
            let clock = Arc::new(TestClock::default());
            let handle = LocalStandbyHandle::default();
            let standby = LocalIdleStandby::new(
                dir.path().into(),
                queue.clone(),
                clock.clone(),
                handle.clone(),
            );
            let mut state = ProviderRuntimeState::new(ProviderName::Local);
            state.latest_phase = RuntimePhase::Ready;
            Self {
                _dir: dir,
                queue,
                clock,
                handle,
                standby,
                state,
                started,
                finish,
                finish_describing,
            }
        }

        fn asleep() -> Self {
            let mut checked = Self::new();
            assert!(!checked.advance(0.0));
            assert!(checked.advance(600.0));
            checked.stopped_for("idle-unloaded");
            checked.expect_asleep();
            checked
        }

        /// What the reconciler records once the engine is down.
        fn stopped_for(&mut self, reason: &'static str) {
            self.state.latest_phase = RuntimePhase::NotDesired;
            self.state.latest_reason_code =
                Some(crate::provider_runtime::model::ReasonCode::known(reason));
        }

        fn advance(&mut self, now: f64) -> bool {
            self.advance_under(now, None)
        }

        fn advance_under(&mut self, now: f64, hold: Option<ProcessingHoldReason>) -> bool {
            self.clock.set(now);
            self.standby
                .advance_with_inputs(&mut self.state, now, true, true, hold)
        }

        fn expect_asleep(&self) {
            assert_eq!(self.handle.reason(), Some("idle-unloaded"));
        }

        fn request(command: &[&str], reference: &str) -> BusTaskRequest {
            BusTaskRequest {
                cmd: TaskArgv::from_wire(command.iter().map(|part| (*part).into()).collect())
                    .unwrap(),
                reference: reference.into(),
                day: None,
                scheduler_name: None,
                queue_if_active_cmd_differs: false,
                priority: None,
                daily_catchup_provenance: None,
            }
        }

        fn submit(&self, command: &[&str], reference: &str) {
            let request = Self::request(command, reference);
            let _ = self.queue.submit(ExecutionRequest::Bus(request));
        }

        fn admit_due_check(&self) {
            let memory = self.standby.memory.lock().unwrap();
            memory.pause.as_ref().unwrap().admit_due_check();
        }

        fn until(&self, what: &str, reached: impl Fn() -> bool) {
            let began = std::time::Instant::now();
            while !reached() {
                assert!(
                    began.elapsed() < Self::PATIENCE,
                    "waited too long for {what}"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        }

        fn expect_started(&self, command: &[&str]) {
            assert_eq!(
                self.started.recv_timeout(Self::PATIENCE).unwrap(),
                command.join(" ")
            );
        }

        /// An admitted task reserves its lane before the call returns.
        fn expect_nothing_started(&self) {
            assert!(self.queue.nothing_running());
            assert!(self.started.try_recv().is_err());
        }

        /// What the supervisor does when a caller asks it for the engine.
        fn ask_for_engine(&self) {
            let offered = self.state.latest_phase == RuntimePhase::Ready;
            self.handle.engine_requested(&self.queue, offered);
        }

        fn finish(&self) {
            self.finish.send(()).unwrap();
            self.until("the task to end", || self.queue.nothing_running());
        }
    }

    #[cfg(feature = "full-tests")]
    impl Drop for Checked {
        fn drop(&mut self) {
            // Closes the channels first, so nothing waits out its patience.
            self.finish = mpsc::channel().0;
            self.finish_describing = mpsc::channel().0;
            let _ = self.queue.shutdown();
            let _ = self.queue.join_callable_workers();
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_check_with_nothing_to_do_runs_while_the_model_stays_asleep() {
        let mut checked = Checked::asleep();
        for (reference, now) in [("check-1", 900.0), ("check-2", 1_200.0)] {
            checked.submit(&Checked::CHECK, reference);
            checked.expect_nothing_started();
            assert!(!checked.advance(now));
            checked.expect_started(&Checked::CHECK);
            assert!(!checked.advance(now + 1.0));
            checked.finish();
            assert!(!checked.advance(now + 2.0));
            checked.expect_asleep();
        }

        // Ordinary work beside a check still wakes the model before either runs.
        checked.submit(&Checked::CHECK, "check-3");
        checked.submit(&Checked::THINK, "think");
        assert!(checked.advance(1_500.0));
        assert_eq!(checked.handle.reason(), None);
        assert!(!checked.advance(1_501.0));
        checked.expect_nothing_started();
        checked.state.latest_phase = RuntimePhase::Ready;
        assert!(!checked.advance(1_502.0));
        assert!(checked.started.recv_timeout(Checked::PATIENCE).is_ok());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_check_that_asks_for_the_model_wakes_it_and_other_work_waits_for_ready() {
        let mut checked = Checked::asleep();
        checked.submit(&Checked::CHECK, "check");
        assert!(!checked.advance(900.0));
        checked.expect_started(&Checked::CHECK);
        checked.ask_for_engine();
        assert!(checked.advance(901.0));
        assert_eq!(checked.handle.reason(), None);
        checked.submit(&Checked::THINK, "think");
        checked.finish();
        assert!(!checked.advance(902.0));
        checked.expect_nothing_started();
        checked.state.latest_phase = RuntimePhase::Ready;
        assert!(!checked.advance(903.0));
        checked.expect_started(&Checked::THINK);
    }

    /// Other work can arrive between the look at the queue and the start.
    #[cfg(feature = "full-tests")]
    #[test]
    fn only_the_check_is_let_past_the_pause() {
        let checked = Checked::asleep();
        checked.submit(&Checked::THINK, "think");
        checked
            .queue
            .add_discovered(vec![crate::queue::DiscoveredTask {
                day_request: None,
                request: Checked::request(&["journal", "think", "--day", "20260102"], "found"),
            }]);
        checked.admit_due_check();
        checked.expect_nothing_started();
        assert_eq!(checked.queue.discovered_len(), 1);

        checked.submit(&Checked::CHECK, "check");
        checked.admit_due_check();
        checked.expect_started(&Checked::CHECK);
        checked.finish();
        checked.expect_nothing_started();
        assert_eq!(checked.queue.discovered_len(), 1);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn another_controllers_pause_still_holds_a_check() {
        let mut checked = Checked::asleep();
        checked.submit(&Checked::CHECK, "check");
        let other = checked.queue.pause_local_analysis();
        assert!(!checked.advance(900.0));
        checked.expect_nothing_started();
        drop(other);
        checked.expect_nothing_started();
        assert!(!checked.advance(901.0));
        checked.expect_started(&Checked::CHECK);
        checked.expect_asleep();
    }

    /// The wait began at 100 and is over at 700.
    #[cfg(feature = "full-tests")]
    #[test]
    fn a_check_restarts_the_idle_wait_only_when_it_used_the_model() {
        for used in [false, true] {
            let mut checked = Checked::new();
            assert!(!checked.advance(100.0));
            checked.submit(&Checked::CHECK, "check");
            checked.expect_started(&Checked::CHECK);
            assert!(!checked.advance(300.0));
            if used {
                checked.ask_for_engine();
            }
            for now in [301.0, 700.0, 701.0] {
                assert!(!checked.advance(now), "the check is still running");
            }
            checked.finish();
            if used {
                assert!(!checked.advance(702.0));
                assert!(!checked.advance(703.0));
                assert!(!checked.advance(1_302.0));
                assert!(checked.advance(1_303.0));
            } else {
                assert!(checked.advance(702.0));
            }
            checked.expect_asleep();
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_check_that_used_the_model_between_two_passes_restarts_the_idle_wait() {
        let mut checked = Checked::new();
        assert!(!checked.advance(100.0));
        checked.submit(&Checked::CHECK, "check");
        checked.expect_started(&Checked::CHECK);
        checked.ask_for_engine();
        checked.finish();
        assert!(!checked.advance(700.0));
        assert!(!checked.advance(701.0));
        assert!(!checked.advance(1_300.0));
        assert!(checked.advance(1_301.0));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_check_that_asks_beside_other_work_restarts_the_idle_wait_when_it_ends() {
        let mut checked = Checked::new();
        checked.submit(&Checked::DESCRIBE, "describe");
        checked.expect_started(&Checked::DESCRIBE);
        checked.submit(&Checked::CHECK, "check");
        checked.expect_started(&Checked::CHECK);
        checked.ask_for_engine();
        assert!(!checked.advance(100.0));
        checked.finish_describing.send(()).unwrap();
        checked.until("the description to end", || {
            checked.queue.local_work() == LocalWork::DueCheck
        });
        assert!(!checked.advance(101.0));
        checked.finish();
        assert!(!checked.advance(500.0));
        assert!(!checked.advance(501.0));
        assert!(!checked.advance(1_100.0));
        assert!(checked.advance(1_101.0));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_check_waits_for_an_unload_to_settle_and_for_nothing_else() {
        let mut checked = Checked::new();
        assert!(!checked.advance(0.0));
        assert!(checked.advance(600.0));
        checked.submit(&Checked::CHECK, "check");
        for phase in [RuntimePhase::Ready, RuntimePhase::Stopping] {
            checked.state.latest_phase = phase;
            assert!(!checked.advance(601.0));
            checked.expect_nothing_started();
        }
        checked.stopped_for("idle-unloaded");
        assert!(!checked.advance(602.0));
        checked.expect_started(&Checked::CHECK);
        checked.finish();

        // A later look at the host can find a model that couldn't start.
        for phase in [RuntimePhase::HostBlocked, RuntimePhase::ArtifactNotReady] {
            checked.state.latest_phase = phase;
            checked.submit(&Checked::CHECK, phase.as_str());
            assert!(!checked.advance(900.0));
            checked.expect_started(&Checked::CHECK);
            checked.finish();
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_direct_caller_without_a_check_leaves_the_idle_wait_alone() {
        let mut checked = Checked::new();
        assert!(!checked.advance(100.0));
        checked.ask_for_engine();
        assert!(!checked.advance(300.0));
        assert!(checked.advance(700.0));

        // An engine on its way out can still be offered. That isn't a wake.
        checked.ask_for_engine();
        assert!(!checked.advance(701.0));
        checked.expect_asleep();
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn leaving_a_hold_wakes_for_work_and_not_for_a_check() {
        let hold = Some(ProcessingHoldReason::DeferredWindowClosed);
        for work in [false, true] {
            let mut checked = Checked::new();
            // A check that used the model as the hold began has no say after it.
            checked.submit(&Checked::CHECK, "last check");
            checked.expect_started(&Checked::CHECK);
            checked.ask_for_engine();
            assert!(!checked.advance_under(1.0, hold));
            checked.finish();
            assert!(checked.advance_under(2.0, hold));
            checked.stopped_for("deferred-window-closed");
            assert!(!checked.advance_under(3.0, hold));

            checked.submit(&Checked::CHECK, "check");
            if work {
                checked.submit(&Checked::THINK, "think");
            }
            assert!(!checked.advance_under(4.0, hold));
            checked.queue.resume_processing();
            checked.expect_nothing_started();
            assert!(checked.advance(5.0));
            checked.expect_nothing_started();
            if work {
                assert_eq!(checked.handle.reason(), None);
            } else {
                checked.expect_asleep();
                // The record still names the hold.
                assert!(!checked.advance(6.0));
                checked.expect_nothing_started();
                checked.stopped_for("idle-unloaded");
                assert!(!checked.advance(7.0));
                checked.expect_started(&Checked::CHECK);
                checked.finish();
                assert!(!checked.advance(8.0));
                checked.expect_asleep();
            }
        }
    }
}
