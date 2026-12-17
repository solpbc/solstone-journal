// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The retained synchronous event seam shared by relay and supervision code.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

/// Emits one owner-visible Callosum event with its JSON-object payload.
///
/// This belongs to the relay/service boundary: relay code supplies health and
/// tunnel events, while the service owns the enclosing lifecycle.
pub trait CallosumEmit: Send + Sync {
    /// Emits one named event with a JSON object payload.
    fn emit(&self, event: &'static str, payload: Value);
}

/// Operator verbosity for the supervised service.
///
/// `journal spl` is launched by the supervisor as `journal spl -v`, and the
/// Python it replaces logged its whole lifecycle at that level. Silence is a
/// regression an operator only discovers while diagnosing a live link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Verbosity {
    /// Only exceptional conditions reach stderr.
    #[default]
    Quiet,
    /// Lifecycle transitions reach stderr, with relay health changes and a
    /// periodic health heartbeat.
    Verbose,
    /// Lifecycle transitions plus the periodic health snapshot.
    Debug,
}

impl Verbosity {
    /// Resolves the level from the two CLI flags. `--debug` implies `--verbose`.
    #[must_use]
    pub fn from_flags(verbose: bool, debug: bool) -> Self {
        if debug {
            Self::Debug
        } else if verbose {
            Self::Verbose
        } else {
            Self::Quiet
        }
    }

    #[must_use]
    fn logs(self, event: &str) -> bool {
        match self {
            Self::Quiet => false,
            // `health` fires on every state change, every tunnel outcome and
            // every 30s; logged whole at -v it would bury the transitions an
            // operator is actually reading for. `LoggingEmit` logs only its
            // changes and a periodic heartbeat at this level.
            Self::Verbose => event != "health",
            Self::Debug => true,
        }
    }
}

/// The longest an unchanged relay health goes unlogged at `Verbose`.
///
/// About six lines an hour. While these keep arriving the relay service is
/// alive; if they stop, it has wedged.
const HEALTH_HEARTBEAT: Duration = Duration::from_secs(10 * 60);

/// How much of a tunnel id the log keeps. Enough to tell tunnels apart in one
/// log; the inner emitter still receives the whole id.
const LOGGED_TUNNEL_ID_CHARS: usize = 8;

/// A monotonic time source, so a wall-clock step cannot suppress heartbeats.
type MonotonicClock = Arc<dyn Fn() -> Instant + Send + Sync>;

/// The relay health fields whose change is a transition worth a line.
#[derive(Clone, Debug, PartialEq, Eq)]
struct HealthKey {
    state: Option<Value>,
    tunnel_error: Option<Value>,
}

impl HealthKey {
    fn of(payload: &Value) -> Self {
        Self {
            state: payload.get("state").cloned(),
            tunnel_error: payload.get("last_relay_tunnel_error").cloned(),
        }
    }
}

struct LoggedHealth {
    key: HealthKey,
    at: Instant,
}

/// Mirrors every callosum event to stderr at the requested verbosity.
///
/// Wrapping the emitter rather than sprinkling log statements keeps operator
/// output and the callosum vocabulary in lockstep by construction: a new
/// lifecycle event is observable the moment it is emitted, with nothing to
/// remember.
///
/// At `Verbose`, `health` is logged only when its `state` or
/// `last_relay_tunnel_error` changes, or as a heartbeat once
/// `HEALTH_HEARTBEAT` (ten minutes) has passed since the last logged one.
pub struct LoggingEmit {
    inner: Arc<dyn CallosumEmit>,
    verbosity: Verbosity,
    clock: MonotonicClock,
    // why: the emitter is shared as `Arc<dyn CallosumEmit>` across tasks, and
    // the compare and the update must happen under one lock or two health
    // events can both decide they are the first.
    last_health: Mutex<Option<LoggedHealth>>,
}

impl LoggingEmit {
    #[must_use]
    pub fn new(inner: Arc<dyn CallosumEmit>, verbosity: Verbosity) -> Self {
        Self::with_clock(inner, verbosity, Arc::new(Instant::now))
    }

    /// Builds the emitter with an injected monotonic clock.
    #[must_use]
    fn with_clock(
        inner: Arc<dyn CallosumEmit>,
        verbosity: Verbosity,
        clock: MonotonicClock,
    ) -> Self {
        Self {
            inner,
            verbosity,
            clock,
            last_health: Mutex::new(None),
        }
    }

    /// The stderr line for one event at `now`, or `None` when this verbosity
    /// keeps it quiet. `emit` prints exactly what this returns.
    fn line(&self, event: &str, payload: &Value, now: Instant) -> Option<String> {
        let logs = match self.verbosity {
            Verbosity::Verbose if event == crate::LINK_HEALTH_EVENT => {
                self.health_is_due(payload, now)
            }
            verbosity => verbosity.logs(event),
        };
        if !logs {
            return None;
        }
        let shortens_tunnel_id = matches!(event, "tunnel_pair" | "tunnel_close");
        match payload.as_object() {
            Some(fields) if !fields.is_empty() => {
                let rendered = fields
                    .iter()
                    .map(|(key, value)| match value {
                        Value::String(id) if shortens_tunnel_id && key == "tunnel_id" => {
                            // why: chars, never a byte slice. The id comes
                            // from the relay, and a multi-byte character
                            // must not panic the service.
                            let prefix = id.chars().take(LOGGED_TUNNEL_ID_CHARS).collect();
                            format!("{key}={}", Value::String(prefix))
                        }
                        _ => format!("{key}={value}"),
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                Some(format!("spl service: {event} {rendered}"))
            }
            _ => Some(format!("spl service: {event}")),
        }
    }

    fn health_is_due(&self, payload: &Value, now: Instant) -> bool {
        let key = HealthKey::of(payload);
        let mut last = self
            .last_health
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let due = last.as_ref().is_none_or(|logged| {
            logged.key != key || now.saturating_duration_since(logged.at) >= HEALTH_HEARTBEAT
        });
        if due {
            *last = Some(LoggedHealth { key, at: now });
        }
        due
    }
}

impl CallosumEmit for LoggingEmit {
    fn emit(&self, event: &'static str, payload: Value) {
        if self.verbosity != Verbosity::Quiet
            && let Some(line) = self.line(event, &payload, (self.clock)())
        {
            eprintln!("{line}");
        }
        self.inner.emit(event, payload);
    }
}

#[cfg(test)]
mod logging_tests {
    use super::*;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<&'static str>>);

    impl CallosumEmit for Recorder {
        fn emit(&self, event: &'static str, _payload: Value) {
            if let Ok(mut seen) = self.0.lock() {
                seen.push(event);
            }
        }
    }

    #[derive(Default)]
    struct PayloadRecorder(Mutex<Vec<Value>>);

    impl CallosumEmit for PayloadRecorder {
        fn emit(&self, _event: &'static str, payload: Value) {
            if let Ok(mut seen) = self.0.lock() {
                seen.push(payload);
            }
        }
    }

    fn verbose_at(start: Instant) -> LoggingEmit {
        LoggingEmit::with_clock(
            Arc::new(Recorder::default()),
            Verbosity::Verbose,
            Arc::new(move || start),
        )
    }

    fn health(state: &str, tunnel_error: Option<&str>) -> Value {
        serde_json::json!({
            "state": state,
            "listen_generation": 3,
            "last_relay_tunnel_error": tunnel_error,
            "relay_admission_saturated_count": 0,
        })
    }

    #[test]
    fn debug_implies_verbose_and_quiet_is_the_default() {
        assert_eq!(Verbosity::from_flags(false, false), Verbosity::Quiet);
        assert_eq!(Verbosity::from_flags(true, false), Verbosity::Verbose);
        assert_eq!(Verbosity::from_flags(false, true), Verbosity::Debug);
        assert_eq!(Verbosity::from_flags(true, true), Verbosity::Debug);
        assert_eq!(Verbosity::default(), Verbosity::Quiet);
    }

    #[test]
    fn verbose_reports_transitions_but_not_the_periodic_health_snapshot() {
        assert!(Verbosity::Verbose.logs("connected"));
        assert!(Verbosity::Verbose.logs("tunnel_pair"));
        assert!(!Verbosity::Verbose.logs("health"));
        assert!(Verbosity::Debug.logs("health"));
        assert!(!Verbosity::Quiet.logs("connected"));
    }

    #[test]
    fn wrapping_never_swallows_an_event_at_any_verbosity() {
        for verbosity in [Verbosity::Quiet, Verbosity::Verbose, Verbosity::Debug] {
            let recorder = std::sync::Arc::new(Recorder::default());
            let emitter = LoggingEmit::new(
                std::sync::Arc::clone(&recorder) as std::sync::Arc<dyn CallosumEmit>,
                verbosity,
            );
            emitter.emit("connecting", serde_json::json!({}));
            emitter.emit("tunnel_pair", serde_json::json!({"tunnel_id": "t-1"}));
            emitter.emit("health", serde_json::json!({"state": "connected"}));
            let seen = recorder.0.lock().expect("recorder lock");
            assert_eq!(seen.as_slice(), ["connecting", "tunnel_pair", "health"]);
        }
    }

    #[test]
    fn verbose_logs_health_on_a_state_change_and_on_a_new_tunnel_error() {
        let start = Instant::now();
        let emitter = verbose_at(start);
        let at = |seconds| start + Duration::from_secs(seconds);
        let first = emitter.line("health", &health("connecting", None), at(0));
        assert!(first.is_some_and(|line| line.starts_with("spl service: health ")));
        assert!(
            emitter
                .line("health", &health("connected", None), at(30))
                .is_some()
        );
        assert!(
            emitter
                .line(
                    "health",
                    &health("connected", Some("relay_tunnel_unreachable")),
                    at(60)
                )
                .is_some()
        );
        assert!(
            emitter
                .line(
                    "health",
                    &health("connected", Some("relay_tunnel_unreachable")),
                    at(90)
                )
                .is_none(),
            "an unchanged health within ten minutes stays quiet"
        );
        assert!(
            emitter
                .line("health", &health("connected", None), at(120))
                .is_some(),
            "a cleared tunnel error is a change too"
        );
    }

    #[test]
    fn unchanged_health_every_thirty_seconds_logs_once_at_ten_minutes() {
        let start = Instant::now();
        let emitter = verbose_at(start);
        let steady = health("connected", None);
        assert!(emitter.line("health", &steady, start).is_some());
        let mut offsets = (30..600).step_by(30).collect::<Vec<u64>>();
        offsets.push(599);
        let quiet = offsets
            .iter()
            .filter(|&&seconds| {
                emitter
                    .line("health", &steady, start + Duration::from_secs(seconds))
                    .is_some()
            })
            .count();
        assert_eq!(quiet, 0, "no line through 9m59s");
        assert!(
            emitter
                .line("health", &steady, start + Duration::from_secs(600))
                .is_some(),
            "exactly one heartbeat at 10m00s"
        );
        assert!(
            emitter
                .line("health", &steady, start + Duration::from_secs(630))
                .is_none(),
            "the heartbeat restarts the ten minutes"
        );
    }

    #[test]
    fn debug_still_logs_every_health_and_quiet_logs_none() {
        let start = Instant::now();
        let steady = health("connected", None);
        let debug = LoggingEmit::with_clock(
            Arc::new(Recorder::default()),
            Verbosity::Debug,
            Arc::new(move || start),
        );
        let quiet = LoggingEmit::with_clock(
            Arc::new(Recorder::default()),
            Verbosity::Quiet,
            Arc::new(move || start),
        );
        for seconds in [0, 30, 60] {
            let now = start + Duration::from_secs(seconds);
            assert!(debug.line("health", &steady, now).is_some());
            assert!(quiet.line("health", &steady, now).is_none());
        }
    }

    #[test]
    fn tunnel_ids_log_their_first_eight_characters_and_the_inner_emitter_gets_all() {
        let start = Instant::now();
        let ids = [
            "t-1".to_owned(),
            "0f8fad5b-d9cb-469f-a165-70867728950e".to_owned(),
            "ïdéñtïfïér-ünïcödé".to_owned(),
        ];
        for event in ["tunnel_pair", "tunnel_close"] {
            let recorder = Arc::new(PayloadRecorder::default());
            let emitter = LoggingEmit::with_clock(
                Arc::clone(&recorder) as Arc<dyn CallosumEmit>,
                Verbosity::Verbose,
                Arc::new(move || start),
            );
            for id in &ids {
                let payload = serde_json::json!({"tunnel_id": id});
                let line = emitter
                    .line(event, &payload, start)
                    .expect("tunnel events log at verbose");
                let prefix = id.chars().take(8).collect::<String>();
                assert!(
                    line.ends_with(&format!(" tunnel_id=\"{prefix}\"")),
                    "{line}"
                );
                emitter.emit(event, payload);
            }
            let seen = recorder.0.lock().expect("recorder lock");
            let received = seen
                .iter()
                .map(|payload| payload["tunnel_id"].as_str().expect("id").to_owned())
                .collect::<Vec<_>>();
            assert_eq!(received, ids);
        }
    }
}
