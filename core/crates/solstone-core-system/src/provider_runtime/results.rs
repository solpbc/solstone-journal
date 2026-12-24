// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Finished worker results, held by fence until the engine's owner collects them.

use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex, MutexGuard};

use super::model::{
    InFlight, ProviderFence, ProviderLaunchOutcome, ProviderProbeOutcome, ProviderRuntimeState,
    ProviderStopCleanupOutcome, ProviderTruthObservation,
};
use super::store::FenceKey;

/// One engine's finished results. Each engine owns its own instance, because
/// two engines can use equal fences. Taking a result removes it.
#[derive(Debug)]
pub struct ProviderResults {
    /// Names the engine when a worker panicked while holding the lock.
    lock_name: &'static str,
    finished: Mutex<Finished>,
    available: Condvar,
}

#[derive(Debug, Default)]
struct Finished {
    truth: BTreeMap<FenceKey, ProviderTruthObservation>,
    launch: BTreeMap<FenceKey, ProviderLaunchOutcome>,
    stop_cleanup: BTreeMap<FenceKey, ProviderStopCleanupOutcome>,
    probe: BTreeMap<FenceKey, ProviderProbeOutcome>,
}

/// Picks the map one kind of result lives in.
type Kind<T> = fn(&mut Finished) -> &mut BTreeMap<FenceKey, T>;

const TRUTH: Kind<ProviderTruthObservation> = |finished| &mut finished.truth;
const LAUNCH: Kind<ProviderLaunchOutcome> = |finished| &mut finished.launch;
const STOP_CLEANUP: Kind<ProviderStopCleanupOutcome> = |finished| &mut finished.stop_cleanup;
const PROBE: Kind<ProviderProbeOutcome> = |finished| &mut finished.probe;

impl ProviderResults {
    pub(super) fn new(lock_name: &'static str) -> Self {
        Self {
            lock_name,
            finished: Mutex::default(),
            available: Condvar::new(),
        }
    }

    pub fn record_truth(&self, fence: &ProviderFence, result: ProviderTruthObservation) {
        self.record(TRUTH, fence, result);
    }

    pub fn record_launch(&self, fence: &ProviderFence, result: ProviderLaunchOutcome) {
        self.record(LAUNCH, fence, result);
    }

    pub fn record_stop_cleanup(&self, fence: &ProviderFence, result: ProviderStopCleanupOutcome) {
        self.record(STOP_CLEANUP, fence, result);
    }

    pub fn record_probe(&self, fence: &ProviderFence, result: ProviderProbeOutcome) {
        self.record(PROBE, fence, result);
    }

    pub fn wait_for_truth(&self, fence: &ProviderFence) -> ProviderTruthObservation {
        self.wait_for(TRUTH, fence)
    }

    pub fn wait_for_launch(&self, fence: &ProviderFence) -> ProviderLaunchOutcome {
        self.wait_for(LAUNCH, fence)
    }

    pub fn wait_for_stop_cleanup(&self, fence: &ProviderFence) -> ProviderStopCleanupOutcome {
        self.wait_for(STOP_CLEANUP, fence)
    }

    pub fn wait_for_probe(&self, fence: &ProviderFence) -> ProviderProbeOutcome {
        self.wait_for(PROBE, fence)
    }

    /// Hand finished results to the work `state` is waiting on. Work that
    /// already has its result keeps it, and a later one stays here.
    pub fn collect_into(&self, state: &mut ProviderRuntimeState) {
        self.collect(TRUTH, &mut state.truth);
        self.collect(LAUNCH, &mut state.start);
        self.collect(STOP_CLEANUP, &mut state.stop_cleanup);
        self.collect(PROBE, &mut state.probe);
    }

    fn collect<T>(&self, kind: Kind<T>, work: &mut Option<InFlight<T>>) {
        if let Some(work) = work
            && work.result.is_none()
        {
            work.result = self.take(kind, &work.fence);
        }
    }

    fn record<T>(&self, kind: Kind<T>, fence: &ProviderFence, result: T) {
        kind(&mut self.lock()).insert(FenceKey::from(fence), result);
        self.available.notify_all();
    }

    fn take<T>(&self, kind: Kind<T>, fence: &ProviderFence) -> Option<T> {
        kind(&mut self.lock()).remove(&FenceKey::from(fence))
    }

    fn wait_for<T>(&self, kind: Kind<T>, fence: &ProviderFence) -> T {
        let key = FenceKey::from(fence);
        let mut finished = self.lock();
        loop {
            if let Some(result) = kind(&mut finished).remove(&key) {
                return result;
            }
            finished = self.available.wait(finished).expect(self.lock_name);
        }
    }

    fn lock(&self) -> MutexGuard<'_, Finished> {
        self.finished.lock().expect(self.lock_name)
    }

    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        let finished = self.lock();
        finished.truth.is_empty()
            && finished.launch.is_empty()
            && finished.stop_cleanup.is_empty()
            && finished.probe.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, mpsc};
    use std::thread;
    use std::time::Duration;

    use super::super::model::{
        LaunchOutcomeStatus, ProbeStatus, ProviderName, ReasonCode, RuntimePhase, StopCleanupStatus,
    };
    use super::*;

    const EARLIER: &str = "launch-requested";
    const LATER: &str = "target-changed";

    fn fence(attempt: u32) -> ProviderFence {
        ProviderFence {
            incarnation: "incarnation".to_owned(),
            generation: 1,
            fingerprint: Some("fingerprint".to_owned()),
            attempt,
        }
    }

    fn truth(reason: &'static str) -> ProviderTruthObservation {
        ProviderTruthObservation {
            provider: ProviderName::Local,
            phase: RuntimePhase::Starting,
            reason_code: Some(ReasonCode::known(reason)),
            desired_fingerprint: None,
            has_plan: true,
            boot_required: false,
            detail: None,
        }
    }

    fn launch(reason: &'static str) -> ProviderLaunchOutcome {
        ProviderLaunchOutcome {
            status: LaunchOutcomeStatus::Exited,
            reason_code: ReasonCode::known(reason),
            managed: None,
        }
    }

    fn stop_cleanup(reason: &'static str) -> ProviderStopCleanupOutcome {
        ProviderStopCleanupOutcome {
            status: StopCleanupStatus::Stopped,
            reason_code: ReasonCode::known(reason),
            managed: None,
        }
    }

    fn probe(reason: &'static str) -> ProviderProbeOutcome {
        ProviderProbeOutcome {
            status: ProbeStatus::Ready,
            reason_code: ReasonCode::known(reason),
        }
    }

    // Each kind of work gets its own fence, as the coordinator gives it.
    fn record_all(results: &ProviderResults, group: u32, reason: &'static str) {
        results.record_truth(&fence(group), truth(reason));
        results.record_launch(&fence(group + 1), launch(reason));
        results.record_stop_cleanup(&fence(group + 2), stop_cleanup(reason));
        results.record_probe(&fence(group + 3), probe(reason));
    }

    fn assert_all(results: &ProviderResults, group: u32, reason: &'static str) {
        assert_eq!(results.wait_for_truth(&fence(group)), truth(reason));
        assert_eq!(results.wait_for_launch(&fence(group + 1)), launch(reason));
        assert_eq!(
            results.wait_for_stop_cleanup(&fence(group + 2)),
            stop_cleanup(reason)
        );
        assert_eq!(results.wait_for_probe(&fence(group + 3)), probe(reason));
    }

    fn waiting_on(group: u32) -> ProviderRuntimeState {
        fn work<T>(attempt: u32) -> Option<InFlight<T>> {
            Some(InFlight {
                fence: fence(attempt),
                result: None,
            })
        }
        let mut state = ProviderRuntimeState::new(ProviderName::Local);
        state.truth = work(group);
        state.start = work(group + 1);
        state.stop_cleanup = work(group + 2);
        state.probe = work(group + 3);
        state
    }

    fn assert_slots(state: &ProviderRuntimeState, reason: Option<&'static str>) {
        assert_eq!(state.truth.as_ref().unwrap().result, reason.map(truth));
        assert_eq!(state.start.as_ref().unwrap().result, reason.map(launch));
        assert_eq!(
            state.stop_cleanup.as_ref().unwrap().result,
            reason.map(stop_cleanup)
        );
        assert_eq!(state.probe.as_ref().unwrap().result, reason.map(probe));
    }

    #[test]
    fn engines_with_equal_fences_keep_their_own_results() {
        let (local, speech) = (
            ProviderResults::new("local"),
            ProviderResults::new("speech"),
        );
        record_all(&local, 10, EARLIER);
        record_all(&speech, 10, LATER);
        assert_all(&local, 10, EARLIER);
        assert!(local.is_empty());
        assert_all(&speech, 10, LATER);
    }

    #[test]
    fn a_repeat_replaces_the_result_and_taking_it_leaves_other_attempts() {
        let results = ProviderResults::new("results");
        record_all(&results, 10, EARLIER);
        record_all(&results, 10, LATER);
        record_all(&results, 20, EARLIER);
        assert_all(&results, 10, LATER);

        let mut taken = waiting_on(10);
        results.collect_into(&mut taken);
        assert_slots(&taken, None);

        assert_all(&results, 20, EARLIER);
        assert!(results.is_empty());
    }

    #[test]
    fn collecting_fills_empty_slots_and_never_a_filled_one() {
        let results = ProviderResults::new("results");
        let mut state = waiting_on(10);
        record_all(&results, 20, EARLIER);
        results.collect_into(&mut state);
        assert_slots(&state, None);

        record_all(&results, 10, EARLIER);
        results.collect_into(&mut state);
        assert_slots(&state, Some(EARLIER));

        // A repeat that arrives after its slot was filled waits, unread. What
        // to do with a filled slot at shutdown is the owner's choice.
        state.shutdown_requested = true;
        record_all(&results, 10, LATER);
        results.collect_into(&mut state);
        assert_slots(&state, Some(EARLIER));
        assert_all(&results, 10, LATER);
        assert_all(&results, 20, EARLIER);
        assert!(results.is_empty());

        // Shutdown still needs its results, the stop's above all.
        let mut stopping = waiting_on(30);
        stopping.shutdown_requested = true;
        record_all(&results, 30, EARLIER);
        results.collect_into(&mut stopping);
        assert_slots(&stopping, Some(EARLIER));
        assert!(results.is_empty());

        // Nothing in flight, nothing taken.
        record_all(&results, 10, EARLIER);
        results.collect_into(&mut ProviderRuntimeState::new(ProviderName::Local));
        assert_all(&results, 10, EARLIER);
    }

    #[test]
    fn every_waiter_wakes_for_its_own_fence() {
        // A distinct result per worker, so taking another's is noticed.
        const WORKERS: [&str; 3] = [EARLIER, LATER, "process-exited"];
        const ROUNDS: u32 = 100;
        fn turn(round: u32, worker: usize) -> ProviderFence {
            fence(round * 10 + worker as u32)
        }
        let results = Arc::new(ProviderResults::new("results"));
        let (done, finished) = mpsc::channel();
        // Workers and the driver sleep on the same collector until the other
        // side records, so one lost wakeup stops the exchange.
        for (worker, reason) in WORKERS.into_iter().enumerate() {
            let results = Arc::clone(&results);
            thread::spawn(move || {
                for round in 0..ROUNDS {
                    let fence = turn(round, worker);
                    assert_eq!(results.wait_for_launch(&fence), launch(reason));
                    results.record_stop_cleanup(&fence, stop_cleanup(reason));
                }
            });
        }
        thread::spawn(move || {
            for round in 0..ROUNDS {
                for (worker, reason) in WORKERS.into_iter().enumerate().rev() {
                    let fence = turn(round, worker);
                    results.record_launch(&fence, launch(reason));
                    let stopped = results.wait_for_stop_cleanup(&fence);
                    assert_eq!(stopped, stop_cleanup(reason));
                }
            }
            done.send(results.is_empty()).unwrap();
        });
        // Bounds a failure only. A passing run never waits this out.
        let drained = finished
            .recv_timeout(Duration::from_secs(30))
            .expect("a waiter missed its result");
        assert!(drained);
    }
}
