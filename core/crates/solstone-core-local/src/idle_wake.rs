// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Finish waking a bundled model that was unloaded for being idle.
//!
//! The supervisor's "unavailable" reply does not say why there is no engine, so
//! it can never start a wait. The runtime record does say why. A caller that
//! read "unloaded for being idle" there before its first connection attempt may
//! keep attempting while the record shows that same model starting. The
//! scheduled check may also join a wake that is already under way. Every other
//! refusal stays immediate.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;
use solstone_core_brain::{RuntimeRecordInspection, inspect_runtime_health};
use solstone_core_journal_config::read_journal_config;

use crate::connect::{ConnectOutcome, LocalInferenceAuthority};
use crate::fixture::runtime_transition_phases;

const POLL_INTERVAL: Duration = Duration::from_millis(250);
/// The record keeps saying idle until the supervisor has looked at the host
/// again. On a host with an NVIDIA GPU one look can take 20 seconds, and the
/// wake may have to let another finish first.
const IDLE_LIMIT: Duration = Duration::from_secs(45);
/// The supervisor hands out the launch's credentials just after it records
/// ready.
const READY_LIMIT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WakePhase {
    Idle,
    Starting,
    Ready,
}

impl WakePhase {
    fn limit(self) -> Option<Duration> {
        match self {
            Self::Idle => Some(IDLE_LIMIT),
            Self::Starting => None,
            Self::Ready => Some(READY_LIMIT),
        }
    }
}

/// Where the selected bundled model stands on its way from idle to ready.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WakeState {
    phase: WakePhase,
    fingerprint: String,
}

/// Read where the bundled model stands. `None` means there is nothing to wait
/// for: no live supervisor, another selection, a hold, a failure, or a config
/// or record that does not read.
pub(crate) fn observe(
    journal: &Path,
    supervisor_is_ready: &dyn Fn(&Path) -> bool,
) -> Option<WakeState> {
    if !supervisor_is_ready(journal) {
        return None;
    }
    let config = read_journal_config(journal).ok()?.config?;
    if !crate::bundled_local_model_holds_gpu(&config) {
        return None;
    }
    wake_state(&inspect_runtime_health(journal))
}

fn wake_state(inspection: &RuntimeRecordInspection) -> Option<WakeState> {
    // Only a record that read whole is present here.
    let record = inspection.record.as_ref()?;
    let field = |name: &str| record.get(name).and_then(Value::as_str);
    let fingerprint = field("desired_fingerprint_sha256")?.to_owned();
    let phase = match field("phase")? {
        "not-desired" if field("reason_code") == Some("idle-unloaded") => WakePhase::Idle,
        "ready" => WakePhase::Ready,
        phase
            if runtime_transition_phases()
                .iter()
                .any(|known| known == phase) =>
        {
            WakePhase::Starting
        }
        _ => return None,
    };
    Some(WakeState { phase, fingerprint })
}

/// Time as the wait sees it.
pub(crate) trait WakeClock {
    fn now(&self) -> Instant;
    fn sleep(&self, duration: Duration);
}

pub(crate) struct SystemWakeClock;

impl WakeClock for SystemWakeClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

/// Ask the supervisor for the bundled engine, and wait until `deadline` for one
/// that is asleep or already starting. Returns at once when there is nothing to
/// wait for, and asks nothing of the model itself.
pub fn await_engine(
    journal: &Path,
    authority: &mut LocalInferenceAuthority,
    supervisor_is_ready: &dyn Fn(&Path) -> bool,
    deadline: Instant,
) {
    let observe = || observe(journal, supervisor_is_ready);
    let from = observe();
    if from.is_none() {
        return;
    }
    let _ = attempt_through_wake(
        &SystemWakeClock,
        deadline,
        from,
        observe,
        || authority.begin_operation(deadline),
        Result::is_err,
    );
}

/// Attempt a connection, and keep attempting only through an idle wake.
///
/// The model is observed before the first attempt because that attempt is what
/// asks the supervisor to wake it. `attempt` opens a connection and nothing
/// more, so repeating it never repeats a request for an answer.
pub(crate) fn connect_through_idle_wake(
    clock: &dyn WakeClock,
    deadline: Instant,
    mut observe: impl FnMut() -> Option<WakeState>,
    attempt: impl FnMut() -> ConnectOutcome,
) -> ConnectOutcome {
    let idle = observe().filter(|state| state.phase == WakePhase::Idle);
    attempt_through_wake(clock, deadline, idle, observe, attempt, |outcome| {
        matches!(outcome, ConnectOutcome::NotReady { .. })
    })
}

/// Attempt once, and again while the model seen in `from` is on its way up.
fn attempt_through_wake<T>(
    clock: &dyn WakeClock,
    deadline: Instant,
    from: Option<WakeState>,
    mut observe: impl FnMut() -> Option<WakeState>,
    mut attempt: impl FnMut() -> T,
    not_ready: impl Fn(&T) -> bool,
) -> T {
    let mut outcome = attempt();
    let Some(from) = from else {
        return outcome;
    };
    let started = clock.now();
    let mut phase = from.phase;
    let mut phase_since = started;
    let ended = loop {
        if !not_ready(&outcome) {
            break "answered";
        }
        let remaining = deadline.saturating_duration_since(clock.now());
        clock.sleep(POLL_INTERVAL.min(remaining));
        let now = clock.now();
        if now >= deadline {
            break "deadline";
        }
        let Some(state) = observe().filter(|state| state.fingerprint == from.fingerprint) else {
            break "no longer waking";
        };
        if state.phase != phase {
            phase = state.phase;
            phase_since = now;
        }
        if phase
            .limit()
            .is_some_and(|limit| now.duration_since(phase_since) >= limit)
        {
            break "stalled";
        }
        outcome = attempt();
    };
    log::info!(
        "bundled model idle wake: {ended} after {} ms, last seen {phase:?}",
        clock.now().duration_since(started).as_millis()
    );
    outcome
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde_json::json;

    use super::*;
    use crate::connect::ConnectedServer;

    const FINGERPRINT: &str = "a5a5a5a5";

    struct FakeClock {
        start: Instant,
        elapsed: Cell<Duration>,
    }

    impl FakeClock {
        fn new() -> Self {
            Self {
                start: Instant::now(),
                elapsed: Cell::new(Duration::ZERO),
            }
        }
    }

    impl WakeClock for FakeClock {
        fn now(&self) -> Instant {
            self.start + self.elapsed.get()
        }

        fn sleep(&self, duration: Duration) {
            self.elapsed.set(self.elapsed.get() + duration);
        }
    }

    fn state(phase: WakePhase) -> Option<WakeState> {
        Some(WakeState {
            phase,
            fingerprint: FINGERPRINT.into(),
        })
    }

    fn not_ready() -> ConnectOutcome {
        ConnectOutcome::NotReady {
            reason: "no engine".into(),
        }
    }

    fn ready(port: u16) -> ConnectOutcome {
        ConnectOutcome::Ready {
            server: ConnectedServer {
                model_id: "model".into(),
                served_model_id: "served".into(),
                port,
                base_url: format!("http://127.0.0.1:{port}"),
                parallel_slots: 1,
                capacity_source: "props".into(),
                profile: "test".into(),
            },
        }
    }

    struct Run {
        outcome: ConnectOutcome,
        attempts: usize,
        elapsed: Duration,
    }

    /// `script` gives the state seen from each moment on. A connection opens
    /// from `ready_from` on.
    fn run(
        script: &[(f64, Option<WakeState>)],
        ready_from: Option<f64>,
        deadline_seconds: f64,
    ) -> Run {
        let clock = FakeClock::new();
        let attempts = Cell::new(0);
        let outcome = connect_through_idle_wake(
            &clock,
            clock.start + Duration::from_secs_f64(deadline_seconds),
            || {
                script
                    .iter()
                    .rev()
                    .find(|(from, _)| clock.elapsed.get().as_secs_f64() >= *from)
                    .and_then(|(_, state)| state.clone())
            },
            || {
                attempts.set(attempts.get() + 1);
                if ready_from.is_some_and(|from| clock.elapsed.get().as_secs_f64() >= from) {
                    ready(4100)
                } else {
                    not_ready()
                }
            },
        );
        Run {
            outcome,
            attempts: attempts.get(),
            elapsed: clock.elapsed.get(),
        }
    }

    #[test]
    fn an_idle_model_is_connected_once_its_wake_finishes() {
        let run = run(
            &[
                (0.0, state(WakePhase::Idle)),
                (2.0, state(WakePhase::Starting)),
                (70.0, state(WakePhase::Ready)),
            ],
            Some(70.5),
            120.0,
        );
        assert_eq!(run.outcome, ready(4100));
        assert_eq!(run.elapsed, Duration::from_millis(70_500));
    }

    #[test]
    fn a_slow_look_at_the_host_does_not_end_the_wait() {
        let run = run(
            &[
                (0.0, state(WakePhase::Idle)),
                (42.0, state(WakePhase::Starting)),
                (50.0, state(WakePhase::Ready)),
            ],
            Some(50.0),
            120.0,
        );
        assert_eq!(run.outcome, ready(4100));
    }

    #[test]
    fn a_model_that_was_not_idle_gets_one_attempt() {
        for first in [None, state(WakePhase::Starting), state(WakePhase::Ready)] {
            // Turning idle after the first look must not start a wait either.
            let run = run(
                &[(0.0, first.clone()), (0.1, state(WakePhase::Idle))],
                Some(1.0),
                120.0,
            );
            assert_eq!(run.outcome, not_ready(), "{first:?}");
            assert_eq!(run.attempts, 1, "{first:?}");
            assert_eq!(run.elapsed, Duration::ZERO, "{first:?}");
        }
    }

    #[test]
    fn a_caller_may_join_a_wake_that_is_already_under_way() {
        for (from, attempts) in [(state(WakePhase::Starting), 5), (None, 1)] {
            let clock = FakeClock::new();
            let tried = Cell::new(0);
            let connected = attempt_through_wake(
                &clock,
                clock.start + Duration::from_secs(60),
                from,
                || state(WakePhase::Starting),
                || {
                    tried.set(tried.get() + 1);
                    clock.elapsed.get() >= Duration::from_secs(1)
                },
                |connected| !connected,
            );
            assert_eq!((connected, tried.get()), (attempts > 1, attempts));
        }
    }

    #[test]
    fn an_idle_model_that_connects_at_once_is_not_waited_for() {
        let run = run(&[(0.0, state(WakePhase::Idle))], Some(0.0), 120.0);
        assert_eq!(run.outcome, ready(4100));
        assert_eq!(run.attempts, 1);
        assert_eq!(run.elapsed, Duration::ZERO);
    }

    #[test]
    fn the_wait_ends_when_the_model_stops_waking() {
        let other_model = Some(WakeState {
            phase: WakePhase::Starting,
            fingerprint: "b6b6b6b6".into(),
        });
        for stopped in [None, other_model] {
            let run = run(
                &[
                    (0.0, state(WakePhase::Idle)),
                    (1.0, state(WakePhase::Starting)),
                    (3.0, stopped.clone()),
                ],
                Some(3.0),
                120.0,
            );
            assert_eq!(run.outcome, not_ready(), "{stopped:?}");
            assert_eq!(run.elapsed, Duration::from_secs(3), "{stopped:?}");
        }
    }

    #[test]
    fn each_stage_of_the_wait_is_bounded() {
        let stuck_idle = run(&[(0.0, state(WakePhase::Idle))], None, 120.0);
        assert_eq!(stuck_idle.outcome, not_ready());
        assert_eq!(stuck_idle.elapsed, IDLE_LIMIT);

        let no_credentials = run(
            &[
                (0.0, state(WakePhase::Idle)),
                (10.0, state(WakePhase::Ready)),
            ],
            None,
            120.0,
        );
        assert_eq!(no_credentials.outcome, not_ready());
        assert_eq!(
            no_credentials.elapsed,
            Duration::from_secs(10) + READY_LIMIT
        );

        let slow_start = run(
            &[
                (0.0, state(WakePhase::Idle)),
                (1.0, state(WakePhase::Starting)),
            ],
            None,
            20.1,
        );
        assert_eq!(slow_start.outcome, not_ready());
        assert_eq!(slow_start.elapsed, Duration::from_secs_f64(20.1));
    }

    #[test]
    fn any_other_outcome_ends_the_wait_as_it_is() {
        for expected in [
            ConnectOutcome::Loading {
                reason: "loading".into(),
            },
            ConnectOutcome::Failed {
                reason: "bad contract".into(),
            },
        ] {
            let clock = FakeClock::new();
            let outcomes = RefCell::new(vec![ready(4100), expected.clone(), not_ready()]);
            let outcome = connect_through_idle_wake(
                &clock,
                clock.start + Duration::from_secs(120),
                || state(WakePhase::Idle),
                || outcomes.borrow_mut().pop().expect("one attempt too many"),
            );
            assert_eq!(outcome, expected);
        }
    }

    static NEXT_JOURNAL: AtomicU64 = AtomicU64::new(0);

    struct Journal(PathBuf);

    impl Journal {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "solstone-core-local-idle-wake-{}-{}",
                std::process::id(),
                NEXT_JOURNAL.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(root.join("config")).expect("config directory");
            std::fs::create_dir_all(root.join("health/providers/runtime"))
                .expect("runtime directory");
            let journal = Self(root);
            journal.config(br#"{"providers":{"active":{"provider":"local"}}}"#);
            journal.record("not-desired", Some("idle-unloaded"), Some(FINGERPRINT));
            journal
        }

        fn config(&self, bytes: &[u8]) {
            std::fs::write(self.0.join("config/journal.json"), bytes).expect("config");
        }

        fn record_bytes(&self, bytes: &[u8]) {
            std::fs::write(self.0.join("health/providers/runtime/local.json"), bytes)
                .expect("runtime record");
        }

        fn record(&self, phase: &str, reason: Option<&str>, fingerprint: Option<&str>) {
            self.record_bytes(
                json!({
                    "schema_version": 1, "provider": "local", "revision": 7,
                    "phase": phase, "reason_code": reason, "detail": {},
                    "desired_fingerprint_sha256": fingerprint, "incarnation": null,
                    "generation": 3, "attempt": 0, "process": null, "updated_at": null,
                    "display_deadline_at": null, "owner": null,
                })
                .to_string()
                .as_bytes(),
            );
        }

        fn observe(&self) -> Option<WakeState> {
            observe(&self.0, &|_| true)
        }
    }

    impl Drop for Journal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_runtime_record_says_which_refusals_are_an_idle_wake() {
        let journal = Journal::new();
        assert_eq!(journal.observe(), state(WakePhase::Idle));

        for (phase, reason, expected) in [
            ("observing", None, state(WakePhase::Starting)),
            ("retry-requested", None, state(WakePhase::Starting)),
            (
                "starting",
                Some("launch-requested"),
                state(WakePhase::Starting),
            ),
            ("warming", None, state(WakePhase::Starting)),
            ("ready", None, state(WakePhase::Ready)),
            ("not-desired", Some("paused-on-battery"), None),
            ("not-desired", Some("deferred-window-closed"), None),
            ("not-desired", Some("provider-not-needed"), None),
            ("not-desired", None, None),
            ("artifact-not-ready", None, None),
            ("backoff", Some("launch-failed"), None),
            ("cleanup-failed", None, None),
            ("failed", Some("launch-failed"), None),
            ("host-blocked", None, None),
            ("ready-proof-unavailable", None, None),
            ("state-corrupt", None, None),
            ("state-unavailable", None, None),
            ("stop-deferred", None, None),
            ("stopped", None, None),
            ("stopping", None, None),
        ] {
            journal.record(phase, reason, Some(FINGERPRINT));
            assert_eq!(journal.observe(), expected, "{phase} {reason:?}");
        }
    }

    #[test]
    fn a_record_without_a_fingerprint_is_never_a_wake() {
        let journal = Journal::new();
        for (phase, reason) in [
            ("not-desired", Some("idle-unloaded")),
            ("observing", None),
            ("starting", Some("launch-requested")),
            ("ready", None),
        ] {
            journal.record(phase, reason, None);
            assert_eq!(journal.observe(), None, "{phase}");
        }
    }

    #[test]
    fn an_idle_record_alone_is_not_enough() {
        let journal = Journal::new();
        assert_eq!(observe(&journal.0, &|_| false), None, "no live supervisor");

        for config in [
            br#"{"providers":{"active":{"provider":"google"}}}"#.as_slice(),
            br#"{"providers":{"active":{"provider":"local"},"local":{"endpoint_url":"http://127.0.0.1:8080","served_model_id":"mine"}}}"#,
            b"{not json",
        ] {
            journal.config(config);
            assert_eq!(
                journal.observe(),
                None,
                "{}",
                String::from_utf8_lossy(config)
            );
        }
    }

    #[test]
    fn a_record_that_does_not_read_is_not_a_wake() {
        let journal = Journal::new();
        journal.record_bytes(b"{not json");
        assert_eq!(journal.observe(), None);
        let record = journal.0.join("health/providers/runtime/local.json");
        assert_eq!(
            std::fs::read(&record).expect("record is left in place"),
            b"{not json"
        );

        std::fs::remove_file(&record).expect("remove record");
        assert_eq!(journal.observe(), None, "absent");
        std::fs::create_dir(&record).expect("unreadable record");
        assert_eq!(journal.observe(), None, "unreadable");
    }
}
