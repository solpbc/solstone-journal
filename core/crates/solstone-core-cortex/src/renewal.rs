// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Map, Value};
use solstone_core_brain::BrainInspection;
use uuid::Uuid;

use crate::state::Outbound;

#[cfg(test)]
use serde_json::json;
#[cfg(test)]
use std::path::Path;

pub(crate) const SPP_RENEWAL_ATTEMPT_BOUND_S: u64 = 120;
pub(crate) const SPP_REFRESH_OBSERVATION_BOUND_S: u64 = 300;
pub(crate) const SPP_RENEWAL_RETRY_DELAYS_S: [u64; 5] = [5, 10, 20, 40, 60];
pub(crate) const SPP_RENEWAL_ACK_TIMEOUT_S: u64 = 15;
pub(crate) const SPP_RENEWAL_MAX_WAIT_S: u64 = 60;
pub(crate) const SPP_RENEWAL_DISABLED_IDLE_S: u64 = 30;
pub(crate) const SPP_RENEWAL_PROACTIVE_MARGIN_S: u64 =
    SPP_RENEWAL_ATTEMPT_BOUND_S + SPP_RENEWAL_RETRY_DELAYS_S[0];

const _: () = assert!(
    SPP_RENEWAL_PROACTIVE_MARGIN_S < solstone_core_spp_ratls::TPM_HEARTBEAT_INTERVAL.as_secs() / 2
);

pub(crate) type Now = Arc<dyn Fn() -> Timestamp + Send + Sync + 'static>;
pub(crate) type Wait = Arc<dyn Fn(Duration) -> bool + Send + Sync + 'static>;

#[derive(Clone, Debug)]
pub(crate) enum RenewalBrainError {
    Read(String),
}

impl std::fmt::Display for RenewalBrainError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for RenewalBrainError {}

pub(crate) trait RenewalBrain: Send + Sync {
    fn inspect(&self, now: Timestamp) -> Result<BrainInspection, RenewalBrainError>;
    fn active_fingerprint(&self) -> Result<Option<String>, RenewalBrainError>;
}

pub(crate) struct BrainAdapter {
    journal: PathBuf,
}

impl BrainAdapter {
    pub(crate) fn new(journal: PathBuf) -> Self {
        Self { journal }
    }

    fn config(&self) -> Result<Map<String, Value>, RenewalBrainError> {
        solstone_core_brain::read_journal_config(&self.journal)
            .map_err(|error| RenewalBrainError::Read(error.to_string()))
            .map(|read| read.config.unwrap_or_default())
    }
}

impl RenewalBrain for BrainAdapter {
    fn inspect(&self, now: Timestamp) -> Result<BrainInspection, RenewalBrainError> {
        let config = self.config()?;
        Ok(solstone_core_brain::inspect_brain_state(
            &self.journal,
            &config,
            now,
        ))
    }

    fn active_fingerprint(&self) -> Result<Option<String>, RenewalBrainError> {
        let config = self.config()?;
        let Some(key) = solstone_core_brain::load_existing_fingerprint_key(&self.journal) else {
            return Ok(None);
        };
        Ok(solstone_core_brain::build_active_brain_fingerprint(
            &config,
            &key,
            None,
            Some(&self.journal),
        )
        .ok()
        .flatten())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AttemptKind {
    Renew { fingerprint: String },
    RefreshExpectedFingerprint { fingerprint: String },
    RefreshExpectAbsent,
}

impl AttemptKind {
    fn action(&self) -> &'static str {
        match self {
            Self::Renew { .. } => "renew",
            Self::RefreshExpectedFingerprint { .. } | Self::RefreshExpectAbsent => "refresh",
        }
    }

    fn observation_bound(&self) -> Duration {
        match self {
            Self::Renew { .. } => Duration::from_secs(SPP_RENEWAL_ATTEMPT_BOUND_S),
            Self::RefreshExpectedFingerprint { .. } | Self::RefreshExpectAbsent => {
                Duration::from_secs(SPP_REFRESH_OBSERVATION_BOUND_S)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Attempt {
    kind: AttemptKind,
    reference: String,
    observed_before: Option<Timestamp>,
    expires_before: Option<Timestamp>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PlanOutcome {
    Disabled,
    Checking,
    Wait(Duration),
    Start {
        kind: AttemptKind,
        observed_before: Option<Timestamp>,
        expires_before: Option<Timestamp>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VerificationResult {
    Verified,
    Rejected,
}

#[derive(Clone, Debug)]
struct RenewalEvent {
    state: &'static str,
    fields: Vec<RenewalField>,
}

#[derive(Clone, Debug)]
pub(crate) struct RenewalField {
    key: &'static str,
    value: Option<RenewalFieldValue>,
}

#[derive(Clone, Debug)]
pub(crate) enum RenewalFieldValue {
    Text(String),
    Integer(i32),
    Seconds(f64),
}

impl RenewalField {
    fn text(key: &'static str, value: impl Into<String>) -> Self {
        Self {
            key,
            value: Some(RenewalFieldValue::Text(value.into())),
        }
    }

    fn integer(key: &'static str, value: i32) -> Self {
        Self {
            key,
            value: Some(RenewalFieldValue::Integer(value)),
        }
    }

    fn seconds(key: &'static str, value: f64) -> Self {
        Self {
            key,
            value: Some(RenewalFieldValue::Seconds(value)),
        }
    }
}

pub(crate) trait RenewalDiagnostics: Send {
    fn emit(&mut self, rendered: &str);
}

pub(crate) struct StderrRenewalDiagnostics<W: Write + Send> {
    sink: W,
}

impl<W: Write + Send> StderrRenewalDiagnostics<W> {
    pub(crate) fn new(sink: W) -> Self {
        Self { sink }
    }
}

impl<W: Write + Send> RenewalDiagnostics for StderrRenewalDiagnostics<W> {
    fn emit(&mut self, rendered: &str) {
        let _ = writeln!(self.sink, "{rendered}");
    }
}

pub(crate) fn format_renewal_event(state: &str, fields: &[RenewalField]) -> String {
    let mut sorted = BTreeMap::new();
    for field in fields {
        if let Some(value) = &field.value {
            let rendered = match value {
                RenewalFieldValue::Text(value) => value.clone(),
                RenewalFieldValue::Integer(value) => value.to_string(),
                RenewalFieldValue::Seconds(value) => python_float(*value),
            };
            sorted.insert(field.key, rendered);
        }
    }
    let suffix = sorted
        .into_iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join(" ");
    if suffix.is_empty() {
        format!("event=spp_renewal_{state}")
    } else {
        format!("event=spp_renewal_{state} {suffix}")
    }
}

fn python_float(value: f64) -> String {
    let mut rendered = value.to_string();
    if !rendered.contains(['.', 'e', 'E']) {
        rendered.push_str(".0");
    }
    rendered
}

#[derive(Default)]
pub(crate) struct RenewalMachine {
    pending: Option<Attempt>,
    ack_deadline: Option<Timestamp>,
    running: Option<Attempt>,
    running_deadline: Option<Timestamp>,
    successor_after_ref: Option<String>,
    successor_deadline: Option<Timestamp>,
    retry_index: usize,
    retry_after: Option<Timestamp>,
    last_mode: Option<&'static str>,
    events: Vec<RenewalEvent>,
}

impl RenewalMachine {
    fn event(&mut self, state: &'static str, fields: Vec<RenewalField>) {
        self.events.push(RenewalEvent { state, fields });
    }

    fn take_events(&mut self) -> Vec<RenewalEvent> {
        std::mem::take(&mut self.events)
    }

    fn schedule_retry(&mut self, now: Timestamp) {
        let delay = SPP_RENEWAL_RETRY_DELAYS_S[self
            .retry_index
            .min(SPP_RENEWAL_RETRY_DELAYS_S.len().saturating_sub(1))];
        self.retry_index += 1;
        self.retry_after = Some(now + SignedDuration::from_secs(delay as i64));
        self.event(
            "retrying",
            vec![RenewalField::seconds("delay_s", delay as f64)],
        );
    }

    fn clear_pending(&mut self, clear_retry: bool) {
        self.pending = None;
        self.ack_deadline = None;
        if clear_retry {
            self.retry_after = None;
        }
    }

    fn clear_running(&mut self) {
        self.running = None;
        self.running_deadline = None;
    }

    fn clear_successor(&mut self) {
        self.successor_after_ref = None;
        self.successor_deadline = None;
    }

    fn clear_demand(&mut self) {
        self.clear_pending(true);
        self.clear_running();
        self.clear_successor();
        self.retry_index = 0;
        self.retry_after = None;
    }

    fn step_error(&mut self, now: Timestamp, reason: &str) {
        self.event("failed", vec![RenewalField::text("reason", reason)]);
        self.clear_pending(false);
        self.clear_running();
        self.clear_successor();
        self.schedule_retry(now);
    }

    fn disabled(&mut self, disabled: bool) -> Option<Duration> {
        if !disabled {
            return None;
        }
        self.clear_demand();
        if self.last_mode != Some("disabled") {
            self.event(
                "disabled",
                vec![RenewalField::text("reason", "non_spp_lane")],
            );
        }
        self.last_mode = Some("disabled");
        Some(Duration::from_secs(SPP_RENEWAL_DISABLED_IDLE_S))
    }

    fn state_delay(&mut self, now: Timestamp) -> Option<Duration> {
        if let Some(pending) = &self.pending {
            if self.ack_deadline.is_some_and(|deadline| now >= deadline) {
                self.event(
                    "failed",
                    vec![
                        RenewalField::text("reason", "start_ack_timeout"),
                        RenewalField::text("ref", pending.reference.clone()),
                    ],
                );
                self.clear_pending(true);
                self.schedule_retry(now);
            }
            return Some(seconds_until(self.ack_deadline, now, 5));
        }
        if let Some(running) = &self.running {
            if self
                .running_deadline
                .is_some_and(|deadline| now >= deadline)
            {
                self.event(
                    "stale",
                    vec![
                        RenewalField::text("reason", "running_observation_timeout"),
                        RenewalField::text("ref", running.reference.clone()),
                    ],
                );
                self.clear_running();
                self.schedule_retry(now);
                return Some(seconds_until(self.retry_after, now, 5));
            }
            return Some(seconds_until(self.running_deadline, now, 5));
        }
        if let Some(reference) = &self.successor_after_ref {
            if self
                .successor_deadline
                .is_some_and(|deadline| now < deadline)
            {
                return Some(seconds_until(self.successor_deadline, now, 5));
            }
            self.event(
                "stale",
                vec![
                    RenewalField::text("reason", "successor_observation_timeout"),
                    RenewalField::text("active_ref", reference.clone()),
                ],
            );
            self.clear_successor();
        }
        if let Some(retry_after) = self.retry_after {
            if now < retry_after {
                return Some(seconds_until(Some(retry_after), now, 5));
            }
            self.retry_after = None;
        }
        None
    }

    pub(crate) fn plan(
        &mut self,
        now: Timestamp,
        inspection: &BrainInspection,
        active_fingerprint: Option<String>,
    ) -> PlanOutcome {
        let projection = &inspection.projection;
        if projection.active_lane.as_deref() != Some("spp") {
            self.last_mode = Some("disabled");
            return PlanOutcome::Disabled;
        }
        if projection.aggregate_state == "checking" {
            self.last_mode = Some("checking");
            return PlanOutcome::Checking;
        }
        let Some(fingerprint) = active_fingerprint else {
            self.last_mode = Some("refresh");
            return PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectAbsent,
                observed_before: None,
                expires_before: None,
            };
        };
        let record = inspection.record.as_ref().and_then(Value::as_object);
        let component = record
            .and_then(|record| record.get("evidence"))
            .and_then(Value::as_object)
            .and_then(|evidence| evidence.get("lane_prerequisites"))
            .and_then(Value::as_object);
        let observed = component
            .and_then(|component| component.get("observed_at"))
            .and_then(Value::as_str)
            .and_then(parse_time);
        let expires = component
            .and_then(|component| component.get("expires_at"))
            .and_then(Value::as_str)
            .and_then(parse_time);
        let refresh = projection.aggregate_state != "ready"
            || record.is_none()
            || record
                .and_then(|record| record.get("fingerprint_sha256"))
                .and_then(Value::as_str)
                != Some(fingerprint.as_str())
            || component.is_none()
            || component
                .and_then(|component| component.get("status"))
                .and_then(Value::as_str)
                != Some("ok")
            || observed.is_none()
            || expires.is_none()
            || expires.is_some_and(|expires| now >= expires);
        if refresh {
            self.last_mode = Some("refresh");
            return PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectedFingerprint { fingerprint },
                observed_before: observed,
                expires_before: expires,
            };
        }
        let expires = expires.expect("checked above");
        let renew_at = expires - SignedDuration::from_secs(SPP_RENEWAL_PROACTIVE_MARGIN_S as i64);
        if now < renew_at {
            let delay = Duration::try_from(renew_at - now).unwrap_or_default();
            self.event(
                "scheduled",
                vec![RenewalField::seconds(
                    "delay_s",
                    (delay.as_secs_f64() * 1000.0).round() / 1000.0,
                )],
            );
            self.last_mode = Some("wait");
            return PlanOutcome::Wait(delay);
        }
        self.last_mode = Some("renew");
        PlanOutcome::Start {
            kind: AttemptKind::Renew { fingerprint },
            observed_before: observed,
            expires_before: Some(expires),
        }
    }

    fn mark_pending(&mut self, now: Timestamp, attempt: Attempt) {
        self.event(
            "in_flight",
            vec![
                RenewalField::text("action", attempt.kind.action()),
                RenewalField::text("ref", attempt.reference.clone()),
            ],
        );
        self.ack_deadline = Some(now + SignedDuration::from_secs(SPP_RENEWAL_ACK_TIMEOUT_S as i64));
        self.pending = Some(attempt);
    }

    fn verification_result(
        attempt: &Attempt,
        exit_code: i32,
        inspection: &BrainInspection,
        active_fingerprint: Option<String>,
    ) -> VerificationResult {
        let persisted = |expected: &str, require_ready: bool| {
            let projection = &inspection.projection;
            if active_fingerprint.as_deref() != Some(expected)
                || projection.active_lane.as_deref() != Some("spp")
                || (require_ready && projection.aggregate_state != "ready")
            {
                return false;
            }
            let Some(record) = inspection.record.as_ref().and_then(Value::as_object) else {
                return false;
            };
            if record.get("active_lane").and_then(Value::as_str) != Some("spp")
                || record.get("fingerprint_sha256").and_then(Value::as_str) != Some(expected)
            {
                return false;
            }
            let component = record
                .get("evidence")
                .and_then(Value::as_object)
                .and_then(|evidence| evidence.get("lane_prerequisites"))
                .and_then(Value::as_object);
            let Some(component) = component else {
                return false;
            };
            if component.get("status").and_then(Value::as_str) != Some("ok") {
                return false;
            }
            let observed = component
                .get("observed_at")
                .and_then(Value::as_str)
                .and_then(parse_time);
            let expires = component
                .get("expires_at")
                .and_then(Value::as_str)
                .and_then(parse_time);
            observed.is_some_and(|observed| {
                attempt
                    .observed_before
                    .is_none_or(|before| observed > before)
            }) && expires
                .is_some_and(|expires| attempt.expires_before.is_none_or(|before| expires > before))
        };
        let verified = match &attempt.kind {
            AttemptKind::Renew { fingerprint } => persisted(fingerprint, false),
            AttemptKind::RefreshExpectedFingerprint { fingerprint } => {
                exit_code == 0 && persisted(fingerprint, true)
            }
            AttemptKind::RefreshExpectAbsent => {
                exit_code == 0
                    && active_fingerprint
                        .as_deref()
                        .is_some_and(|fingerprint| persisted(fingerprint, true))
            }
        };
        if verified {
            VerificationResult::Verified
        } else {
            VerificationResult::Rejected
        }
    }

    fn apply_verification(
        &mut self,
        now: Timestamp,
        attempt: Attempt,
        result: VerificationResult,
        exit: i32,
    ) {
        match result {
            VerificationResult::Verified => {
                self.retry_index = 0;
                self.retry_after = None;
                let mut fields = vec![RenewalField::text("ref", attempt.reference)];
                if attempt.kind.action() == "refresh" {
                    fields.push(RenewalField::text("action", "refresh"));
                }
                self.event("verified", fields);
            }
            VerificationResult::Rejected => {
                self.event(
                    "failed",
                    vec![
                        RenewalField::text("action", attempt.kind.action()),
                        RenewalField::integer("exit_code", exit),
                        RenewalField::text("ref", attempt.reference),
                    ],
                );
                self.schedule_retry(now);
            }
        }
    }

    #[cfg(test)]
    fn snapshot(&self) -> MachineSnapshot {
        MachineSnapshot {
            pending_ref: self
                .pending
                .as_ref()
                .map(|attempt| attempt.reference.clone()),
            running_ref: self
                .running
                .as_ref()
                .map(|attempt| attempt.reference.clone()),
            successor_ref: self.successor_after_ref.clone(),
            ack_deadline: self.ack_deadline,
            running_deadline: self.running_deadline,
            successor_deadline: self.successor_deadline,
            retry_index: self.retry_index,
        }
    }
}

#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MachineSnapshot {
    pub(crate) pending_ref: Option<String>,
    pub(crate) running_ref: Option<String>,
    pub(crate) successor_ref: Option<String>,
    pub(crate) ack_deadline: Option<Timestamp>,
    pub(crate) running_deadline: Option<Timestamp>,
    pub(crate) successor_deadline: Option<Timestamp>,
    pub(crate) retry_index: usize,
}

fn seconds_until(deadline: Option<Timestamp>, now: Timestamp, default: u64) -> Duration {
    deadline
        .and_then(|deadline| Duration::try_from(deadline - now).ok())
        .unwrap_or_else(|| Duration::from_secs(default))
}

fn parse_time(value: &str) -> Option<Timestamp> {
    solstone_core_time::parse_rfc3339(value)
        .ok()
        .map(|value| value.timestamp())
}

pub(crate) fn exit_code(fields: &Map<String, Value>) -> i32 {
    fields
        .get("exit_code")
        .and_then(|value| match value {
            Value::Number(value) => value
                .as_i64()
                .and_then(|value| i32::try_from(value).ok())
                .or_else(|| {
                    value.as_f64().and_then(|value| {
                        value
                            .is_finite()
                            .then_some(value)
                            .filter(|value| *value >= i32::MIN as f64 && *value <= i32::MAX as f64)
                            .map(|value| value as i32)
                    })
                }),
            Value::String(value) => value.parse::<i32>().ok(),
            Value::Bool(value) => Some(i32::from(*value)),
            _ => None,
        })
        .unwrap_or(-1)
}

#[cfg(test)]
pub(crate) fn write_valid_test_journal(directory: &Path) {
    std::fs::create_dir_all(directory.join("config")).unwrap();
    std::fs::create_dir_all(directory.join("health")).unwrap();
    std::fs::write(
        directory.join("config/journal.json"),
        serde_json::to_vec(&json!({
            "providers":{"active":{"model":"served-model","provider":"local"},"local":{"credential":"endpoint-credential","endpoint_url":"http://127.0.0.1:9099","served_model_id":"served-model"}},
            "services":{"confidential":{"credential_fingerprint_sha256":"cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a","endpoint_url":"http://127.0.0.1:9099","prior_active":{"provider":"local"},"served_model_id":"served-model"}}
        }))
        .unwrap(),
    )
    .unwrap();
    std::fs::write(
        directory.join("health/brain-fingerprint.key"),
        (0u8..32).collect::<Vec<_>>(),
    )
    .unwrap();
    std::fs::write(
        directory.join("health/brain.json"),
        serde_json::to_vec(&json!({
            "active_lane":"spp","active_model":"served-model","active_provider":"local","aggregate_state":"ready","checking":null,"diagnostic":{},
            "evidence":{
                "configuration":{"expires_at":"2026-08-07T13:00:00Z","observed_at":"2026-08-06T11:59:00Z","status":"ok"},
                "generate":{"expires_at":"2026-08-07T13:00:00Z","observed_at":"2026-08-06T11:59:00Z","status":"ok"},
                "lane_prerequisites":{"expires_at":"2026-08-07T13:00:00Z","observed_at":"2026-08-06T11:59:00Z","status":"ok"}
            },
            "fingerprint_sha256":"a27e8e81200b4171bb71a571e0b20b319c8943651cab704ac93530017a06d2ec","reason_code":null,"revision":3,"runtime_failure_marker":null,"schema_version":1,"updated_at":"2026-08-06T12:00:00+00:00"
        }))
        .unwrap(),
    )
    .unwrap();
}

#[derive(Clone)]
pub(crate) struct RenewalHandle {
    machine: Arc<Mutex<RenewalMachine>>,
    brain: Arc<dyn RenewalBrain>,
    diagnostics: Arc<Mutex<Box<dyn RenewalDiagnostics>>>,
    outbound: mpsc::Sender<Outbound>,
    now: Now,
}

impl RenewalHandle {
    pub(crate) fn production(journal: PathBuf, outbound: mpsc::Sender<Outbound>, now: Now) -> Self {
        Self::new(
            Arc::new(BrainAdapter::new(journal)),
            Box::new(StderrRenewalDiagnostics::new(io::stderr())),
            outbound,
            now,
        )
    }

    pub(crate) fn new(
        brain: Arc<dyn RenewalBrain>,
        diagnostics: Box<dyn RenewalDiagnostics>,
        outbound: mpsc::Sender<Outbound>,
        now: Now,
    ) -> Self {
        Self {
            machine: Arc::new(Mutex::new(RenewalMachine::default())),
            brain,
            diagnostics: Arc::new(Mutex::new(diagnostics)),
            outbound,
            now,
        }
    }

    pub(crate) fn startup_refresh_needed(&self) -> bool {
        let now = (self.now)();
        match self.brain.inspect(now) {
            Err(_) => true,
            // A stored record this build cannot read (one an earlier version
            // wrote, say) has no fingerprint for a renewal to match, so only a
            // plain refresh replaces it. That holds on every lane, spp included.
            Ok(inspection)
                if inspection.status == solstone_core_brain::InspectionStatus::Corrupt =>
            {
                true
            }
            Ok(inspection) => {
                let projection = inspection.projection;
                projection.active_lane.as_deref() != Some("spp")
                    && !matches!(projection.aggregate_state.as_str(), "checking" | "ready")
                    && !projection.runtime_transition_in_progress
            }
        }
    }

    pub(crate) fn startup_refresh(&self) -> Option<Outbound> {
        let outbound = Outbound {
            tract: "supervisor",
            event: "request".into(),
            fields: Map::from_iter([(
                "cmd".into(),
                Value::from(solstone_core_system::partition::canonical_journal_command(
                    ["brain", "refresh"],
                )),
            )]),
        };
        if self.outbound.send(outbound.clone()).is_err() {
            self.machine
                .lock()
                .expect("renewal state lock poisoned")
                .event("failed", vec![RenewalField::text("reason", "SendError")]);
            self.flush();
            None
        } else {
            Some(outbound)
        }
    }

    fn flush(&self) {
        let events = self
            .machine
            .lock()
            .expect("renewal state lock poisoned")
            .take_events();
        let mut diagnostics = self
            .diagnostics
            .lock()
            .expect("renewal diagnostics lock poisoned");
        for event in events {
            diagnostics.emit(&format_renewal_event(event.state, &event.fields));
        }
    }

    pub(crate) fn step(&self, now: Timestamp) -> Duration {
        let inspection = match self.brain.inspect(now) {
            Ok(inspection) => inspection,
            Err(error) => return self.fail_step(now, &error.to_string()),
        };
        let disabled = inspection.projection.active_lane.as_deref() != Some("spp");
        {
            let mut machine = self.machine.lock().expect("renewal state lock poisoned");
            if let Some(delay) = machine.disabled(disabled) {
                drop(machine);
                self.flush();
                return delay;
            }
            if let Some(delay) = machine.state_delay(now) {
                drop(machine);
                self.flush();
                return delay;
            }
        }
        let inspection = match self.brain.inspect(now) {
            Ok(inspection) => inspection,
            Err(error) => return self.fail_step(now, &error.to_string()),
        };
        let fingerprint = match self.brain.active_fingerprint() {
            Ok(fingerprint) => fingerprint,
            Err(error) => return self.fail_step(now, &error.to_string()),
        };
        let outcome = self
            .machine
            .lock()
            .expect("renewal state lock poisoned")
            .plan(now, &inspection, fingerprint);
        let delay = match outcome {
            PlanOutcome::Disabled => Duration::from_secs(SPP_RENEWAL_DISABLED_IDLE_S),
            PlanOutcome::Checking => Duration::from_secs(5),
            PlanOutcome::Wait(delay) => delay,
            PlanOutcome::Start {
                kind,
                observed_before,
                expires_before,
            } => self.enqueue_attempt(now, kind, observed_before, expires_before),
        };
        self.flush();
        delay
    }

    fn enqueue_attempt(
        &self,
        now: Timestamp,
        kind: AttemptKind,
        observed_before: Option<Timestamp>,
        expires_before: Option<Timestamp>,
    ) -> Duration {
        let reference = format!("spp-renewal-{}", Uuid::new_v4().simple());
        let command = match &kind {
            AttemptKind::Renew { fingerprint } => Value::from(
                solstone_core_system::partition::canonical_journal_command([
                    "brain",
                    "renew-prerequisites",
                    "--json",
                    "--expected-fingerprint",
                    fingerprint,
                ]),
            ),
            AttemptKind::RefreshExpectedFingerprint { fingerprint } => Value::from(
                solstone_core_system::partition::canonical_journal_command([
                    "brain",
                    "refresh",
                    "--json",
                    "--expected-fingerprint",
                    fingerprint,
                    "--expected-active-fingerprint",
                ]),
            ),
            AttemptKind::RefreshExpectAbsent => Value::from(
                solstone_core_system::partition::canonical_journal_command([
                    "brain",
                    "refresh",
                    "--json",
                    "--expect-active-fingerprint-absent",
                ]),
            ),
        };
        let sent = self.outbound.send(Outbound {
            tract: "supervisor",
            event: "request".into(),
            fields: Map::from_iter([
                ("cmd".into(), command),
                ("ref".into(), Value::String(reference.clone())),
                ("scheduler_name".into(), Value::String("spp-renewal".into())),
            ]),
        });
        if sent.is_err() {
            return self.fail_step(now, "SendError");
        }
        self.machine
            .lock()
            .expect("renewal state lock poisoned")
            .mark_pending(
                now,
                Attempt {
                    kind,
                    reference,
                    observed_before,
                    expires_before,
                },
            );
        Duration::from_secs(SPP_RENEWAL_ACK_TIMEOUT_S)
    }

    fn fail_step(&self, now: Timestamp, reason: &str) -> Duration {
        self.machine
            .lock()
            .expect("renewal state lock poisoned")
            .step_error(now, reason);
        self.flush();
        Duration::from_secs(SPP_RENEWAL_RETRY_DELAYS_S[0])
    }

    pub(crate) fn handle_supervisor(&self, event: &str, fields: &Map<String, Value>) {
        let now = (self.now)();
        let reference = fields.get("ref").and_then(Value::as_str);
        let verification = {
            let mut machine = self.machine.lock().expect("renewal state lock poisoned");
            match event {
                "started"
                    if reference
                        == machine
                            .pending
                            .as_ref()
                            .map(|attempt| attempt.reference.as_str()) =>
                {
                    let attempt = machine.pending.take().expect("checked pending");
                    machine.ack_deadline = None;
                    machine.running_deadline = Some(
                        now + SignedDuration::try_from(attempt.kind.observation_bound())
                            .expect("duration"),
                    );
                    machine.event(
                        "in_flight",
                        vec![
                            RenewalField::text("action", attempt.kind.action()),
                            RenewalField::text("ref", attempt.reference.clone()),
                        ],
                    );
                    machine.running = Some(attempt);
                    None
                }
                "skipped"
                    if reference
                        == machine
                            .pending
                            .as_ref()
                            .map(|attempt| attempt.reference.as_str()) =>
                {
                    let pending = machine.pending.take().expect("checked pending");
                    machine.ack_deadline = None;
                    let active = fields
                        .get("active_ref")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    let reason = fields
                        .get("reason")
                        .and_then(Value::as_str)
                        .unwrap_or("skipped");
                    let mut fields = vec![
                        RenewalField::text("reason", reason),
                        RenewalField::text("ref", pending.reference),
                    ];
                    if let Some(active) = &active {
                        fields.push(RenewalField::text("active_ref", active));
                    }
                    machine.event("in_flight", fields);
                    machine.successor_after_ref = active;
                    machine.successor_deadline = machine.successor_after_ref.as_ref().map(|_| {
                        now + SignedDuration::from_secs(SPP_REFRESH_OBSERVATION_BOUND_S as i64)
                    });
                    if machine.successor_after_ref.is_none() {
                        machine.schedule_retry(now);
                    }
                    None
                }
                "stopped"
                    if reference
                        == machine
                            .running
                            .as_ref()
                            .map(|attempt| attempt.reference.as_str()) =>
                {
                    let attempt = machine.running.take().expect("checked running");
                    machine.running_deadline = None;
                    Some((attempt, exit_code(fields)))
                }
                "stopped" if reference == machine.successor_after_ref.as_deref() => {
                    machine.clear_successor();
                    None
                }
                _ => None,
            }
        };
        if let Some((attempt, exit)) = verification {
            let result = match (self.brain.active_fingerprint(), self.brain.inspect(now)) {
                (Ok(fingerprint), Ok(inspection)) => {
                    RenewalMachine::verification_result(&attempt, exit, &inspection, fingerprint)
                }
                _ => VerificationResult::Rejected,
            };
            self.machine
                .lock()
                .expect("renewal state lock poisoned")
                .apply_verification(now, attempt, result, exit);
        }
        self.flush();
    }

    #[cfg(test)]
    pub(crate) fn snapshot(&self) -> MachineSnapshot {
        self.machine
            .lock()
            .expect("renewal state lock poisoned")
            .snapshot()
    }
}

pub(crate) struct RenewalWorkerStart {
    handle: RenewalHandle,
    now: Now,
    wait: Wait,
    stop: mpsc::Sender<()>,
}

pub(crate) struct RenewalWorker {
    stop: mpsc::Sender<()>,
    join: Option<thread::JoinHandle<()>>,
}

impl RenewalWorkerStart {
    pub(crate) fn production(handle: RenewalHandle) -> Self {
        let (stop, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        Self {
            now: handle.now.clone(),
            handle,
            wait: Arc::new(move |duration| {
                receiver
                    .lock()
                    .expect("renewal stop lock poisoned")
                    .recv_timeout(duration)
                    .is_ok()
            }),
            stop,
        }
    }

    #[cfg(test)]
    pub(crate) fn test(handle: RenewalHandle, wait: Wait) -> Self {
        let (stop, _) = mpsc::channel();
        let now = handle.now.clone();
        Self {
            handle,
            now,
            wait,
            stop,
        }
    }

    pub(crate) fn spawn(self) -> RenewalWorker {
        let handle = self.handle;
        let now = self.now;
        let wait = self.wait;
        let join = thread::spawn(move || {
            loop {
                let delay = handle.step(now());
                if wait(delay.min(Duration::from_secs(SPP_RENEWAL_MAX_WAIT_S))) {
                    break;
                }
            }
        });
        RenewalWorker {
            stop: self.stop,
            join: Some(join),
        }
    }
}

impl RenewalWorker {
    fn stop(&mut self) {
        let _ = self.stop.send(());
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

pub(crate) struct RenewalService {
    start: Option<RenewalWorkerStart>,
    worker: Option<RenewalWorker>,
}

impl RenewalService {
    pub(crate) fn new(start: RenewalWorkerStart) -> Self {
        Self {
            start: Some(start),
            worker: None,
        }
    }

    pub(crate) fn start_worker_once(&mut self) -> bool {
        let Some(start) = self.start.take() else {
            return false;
        };
        self.worker = Some(start.spawn());
        true
    }

    pub(crate) fn stop(&mut self) {
        if let Some(worker) = &mut self.worker {
            worker.stop();
        }
    }
}

impl Drop for RenewalService {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use solstone_core_brain::BrainProjection;
    use solstone_core_time::utc_rfc3339;
    use std::fs;

    use super::*;
    use crate::service::dispatch;
    use crate::state::CortexState;
    use crate::storage::CortexStore;

    #[derive(Clone)]
    struct FakeBrain {
        inspection: Arc<Mutex<Result<BrainInspection, RenewalBrainError>>>,
        fingerprint: Arc<Mutex<Result<Option<String>, RenewalBrainError>>>,
        seed_on_active_fingerprint: Arc<Mutex<Option<Arc<Mutex<RenewalMachine>>>>>,
    }

    impl RenewalBrain for FakeBrain {
        fn inspect(&self, _: Timestamp) -> Result<BrainInspection, RenewalBrainError> {
            self.inspection.lock().unwrap().clone()
        }
        fn active_fingerprint(&self) -> Result<Option<String>, RenewalBrainError> {
            if let Some(machine) = self.seed_on_active_fingerprint.lock().unwrap().take() {
                seed_machine_demand(&mut machine.lock().unwrap());
            }
            self.fingerprint.lock().unwrap().clone()
        }
    }

    struct SharedWriter(Arc<Mutex<Vec<u8>>>);
    impl Write for SharedWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn now() -> Timestamp {
        "2026-08-06T12:00:00Z".parse::<Timestamp>().unwrap()
    }
    fn fingerprint() -> String {
        "a".repeat(64)
    }
    fn inspection(
        lane: &str,
        aggregate: &str,
        observed: Timestamp,
        expires: Timestamp,
    ) -> BrainInspection {
        BrainInspection {
            status: solstone_core_brain::InspectionStatus::Ok,
            projection: BrainProjection {
                aggregate_state: aggregate.into(),
                reason_code: None,
                active_lane: Some(lane.into()),
                active_provider: Some("local".into()),
                active_model: Some("served-model".into()),
                fingerprint_sha256: Some(fingerprint()),
                runtime_transition_in_progress: false,
            },
            error: None,
            record: Some(
                json!({"active_lane":lane,"fingerprint_sha256":fingerprint(),"evidence":{"lane_prerequisites":{"status":"ok","observed_at":utc_rfc3339(observed),"expires_at":utc_rfc3339(expires)}}}),
            ),
            record_is_of_choice: true,
        }
    }
    fn fake(inspection: BrainInspection, value: Option<String>) -> FakeBrain {
        FakeBrain {
            inspection: Arc::new(Mutex::new(Ok(inspection))),
            fingerprint: Arc::new(Mutex::new(Ok(value))),
            seed_on_active_fingerprint: Arc::new(Mutex::new(None)),
        }
    }

    fn valid_journal() -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        write_valid_test_journal(directory.path());
        directory
    }
    fn handle(brain: FakeBrain) -> (RenewalHandle, mpsc::Receiver<Outbound>, Arc<Mutex<Vec<u8>>>) {
        let (tx, rx) = mpsc::channel();
        let bytes = Arc::new(Mutex::new(Vec::new()));
        (
            RenewalHandle::new(
                Arc::new(brain),
                Box::new(StderrRenewalDiagnostics::new(SharedWriter(bytes.clone()))),
                tx,
                Arc::new(now),
            ),
            rx,
            bytes,
        )
    }
    fn due() -> BrainInspection {
        inspection(
            "spp",
            "ready",
            now() - SignedDuration::from_mins(9),
            now() + SignedDuration::from_secs(30),
        )
    }
    fn advance(brain: &FakeBrain) {
        *brain.inspection.lock().unwrap() = Ok(inspection(
            "spp",
            "ready",
            now() + SignedDuration::from_secs(1),
            now() + SignedDuration::from_mins(10),
        ));
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn planned_refresh_uses_the_active_selection_with_an_old_or_absent_record() {
        use solstone_core_brain_owner::{
            OwnerProbe, OwnerRefreshOptions, OwnerRefreshOutcome, OwnerSppPrerequisite, refresh,
        };
        use solstone_core_generate::{GenerateResponse, GeneratedResponse};
        use std::path::Path;
        struct Fixture {
            switch_after_read: bool,
        }
        impl OwnerSppPrerequisite for Fixture {
            fn assess(&self, _: &Path, _: &Map<String, Value>, now: Timestamp) -> Value {
                serde_json::json!({"status":"ok","observed_at":solstone_core_time::utc_rfc3339(now),"expires_at":solstone_core_time::utc_rfc3339(now+SignedDuration::from_hours(24))})
            }
        }
        impl OwnerProbe for Fixture {
            fn process_overrides(&self) -> bool {
                false
            }
            fn bundled_runtime_fingerprint(
                &self,
                journal: &Path,
                _: &Map<String, Value>,
            ) -> Option<String> {
                if self.switch_after_read {
                    // The owner has read the planned selection. The writer
                    // must independently check the one it finds under lease.
                    std::fs::write(journal.join("config/journal.json"), b"{}").unwrap();
                }
                None
            }
            fn assess_bundled_runtime(
                &self,
                _: &Path,
                _: Option<&str>,
            ) -> solstone_core_brain_owner::BundledRuntimePrerequisiteAssessment {
                panic!("not bundled")
            }
            fn execute_generate(
                &self,
                _: &solstone_core_generate::GenerateRequest,
                _: &Path,
                _: &Map<String, Value>,
                _: &solstone_core_generate::Cancellation,
            ) -> Result<GenerateResponse, solstone_core_generate::ClientError> {
                Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                    id: None,
                    text: "OK".into(),
                    model: "fixture".into(),
                    usage: serde_json::json!({}),
                    finish_reason: "stop".into(),
                    thinking: None,
                    schema_validation: None,
                    input_budget: None,
                    request_budget: None,
                    inference: None,
                    hints_applied: Vec::new(),
                })))
            }
        }
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        let brain = BrainAdapter::new(journal.to_owned());
        std::fs::create_dir_all(journal.join("config")).unwrap();
        let save = |model: &str| {
            std::fs::write(journal.join("config/journal.json"),serde_json::json!({
            "providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"},"local":{"endpoint_url":"https://example.invalid/v1","served_model_id":model,"credential":"test"}},
            "services":{"confidential":{"endpoint_url":"https://example.invalid/v1","served_model_id":model,"credential_fingerprint_sha256":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"}}
        }).to_string()).unwrap()
        };
        save("first");
        solstone_core_brain::generate_fingerprint_key(journal).unwrap();
        for model in ["first", "second"] {
            save(model);
            let now = Timestamp::now();
            let prior = brain.inspect(now).unwrap();
            assert_eq!(prior.record.is_some(), model == "second");
            let PlanOutcome::Start {
                kind,
                observed_before,
                expires_before,
            } = RenewalMachine::default().plan(now, &prior, brain.active_fingerprint().unwrap())
            else {
                panic!("missing refresh")
            };
            let AttemptKind::RefreshExpectedFingerprint { ref fingerprint } = kind else {
                panic!("expected active fingerprint")
            };
            let options = OwnerRefreshOptions {
                expected_fingerprint: Some(fingerprint.clone()),
                expected_active_fingerprint: true,
                expect_active_fingerprint_absent: false,
            };
            let stable = Fixture {
                switch_after_read: false,
            };
            let run = || refresh(journal, &options, &stable, &stable, &|| false);
            assert!(matches!(
                refresh(
                    journal,
                    &options,
                    &Fixture {
                        switch_after_read: true
                    },
                    &stable,
                    &|| false
                ),
                OwnerRefreshOutcome::StaleExpectedFingerprint { .. }
            ));
            save("changed");
            assert!(matches!(
                run(),
                OwnerRefreshOutcome::StaleExpectedFingerprint { .. }
            ));
            save(model);
            let result = run();
            assert!(
                matches!(result, OwnerRefreshOutcome::PersistedReady { .. }),
                "{result:?}"
            );
            let attempt = Attempt {
                kind,
                reference: "fixture".into(),
                observed_before,
                expires_before,
            };
            assert_eq!(
                RenewalMachine::verification_result(
                    &attempt,
                    0,
                    &brain.inspect(Timestamp::now()).unwrap(),
                    brain.active_fingerprint().unwrap()
                ),
                VerificationResult::Verified
            );
        }
    }

    #[test]
    fn planner_returns_disabled_for_non_spp_lane() {
        assert_eq!(
            RenewalMachine::default().plan(
                now(),
                &inspection("none", "unknown", now(), now()),
                Some(fingerprint())
            ),
            PlanOutcome::Disabled
        );
    }
    #[test]
    fn planner_returns_checking_for_checking_projection() {
        assert_eq!(
            RenewalMachine::default().plan(
                now(),
                &inspection("spp", "checking", now(), now()),
                Some(fingerprint())
            ),
            PlanOutcome::Checking
        );
    }
    #[test]
    fn planner_waits_until_proactive_renewal_margin() {
        assert!(matches!(
            RenewalMachine::default().plan(
                now(),
                &inspection("spp", "ready", now(), now() + SignedDuration::from_mins(10)),
                Some(fingerprint())
            ),
            PlanOutcome::Wait(_)
        ));
    }
    #[test]
    fn planner_returns_renew_for_due_valid_prerequisites() {
        assert!(matches!(
            RenewalMachine::default().plan(now(), &due(), Some(fingerprint())),
            PlanOutcome::Start {
                kind: AttemptKind::Renew { .. },
                ..
            }
        ));
    }
    #[test]
    fn planner_returns_expect_absent_refresh_without_active_fingerprint() {
        assert!(matches!(
            RenewalMachine::default().plan(now(), &due(), None),
            PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectAbsent,
                ..
            }
        ));
    }
    #[test]
    fn planner_returns_expected_fingerprint_refresh_for_expired_prerequisites() {
        assert!(matches!(
            RenewalMachine::default().plan(
                now(),
                &inspection(
                    "spp",
                    "ready",
                    now() - SignedDuration::from_mins(2),
                    now() - SignedDuration::from_secs(1)
                ),
                Some(fingerprint())
            ),
            PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectedFingerprint { .. },
                ..
            }
        ));
    }
    #[test]
    fn proactive_margin_stays_below_half_tpm_heartbeat_interval() {
        assert!(
            SPP_RENEWAL_PROACTIVE_MARGIN_S
                < solstone_core_spp_ratls::TPM_HEARTBEAT_INTERVAL.as_secs() / 2
        );
    }

    fn completed(kind: AttemptKind, exit: i32, changed: bool) -> VerificationResult {
        let brain = fake(due(), Some(fingerprint()));
        let (handle, rx, _) = handle(brain.clone());
        let _ = handle.step(now());
        let request = rx.recv().unwrap();
        let reference = request.fields["ref"].as_str().unwrap().to_owned();
        {
            let mut machine = handle.machine.lock().unwrap();
            machine.pending = Some(Attempt {
                kind,
                reference: reference.clone(),
                observed_before: Some(now() - SignedDuration::from_mins(9)),
                expires_before: Some(now() + SignedDuration::from_secs(30)),
            });
            machine.ack_deadline = Some(now() + SignedDuration::from_secs(15));
        }
        handle.handle_supervisor(
            "started",
            &Map::from_iter([("ref".into(), Value::String(reference.clone()))]),
        );
        if changed {
            advance(&brain);
        }
        handle.handle_supervisor(
            "stopped",
            &Map::from_iter([
                ("ref".into(), Value::String(reference)),
                ("exit_code".into(), Value::from(exit)),
            ]),
        );
        if handle.snapshot().retry_index == 0 {
            VerificationResult::Verified
        } else {
            VerificationResult::Rejected
        }
    }
    #[test]
    fn renew_verifies_advanced_evidence_despite_nonzero_exit() {
        assert_eq!(
            completed(
                AttemptKind::Renew {
                    fingerprint: fingerprint()
                },
                9,
                true
            ),
            VerificationResult::Verified
        );
    }
    #[test]
    fn renew_rejects_unadvanced_evidence_despite_zero_exit() {
        assert_eq!(
            completed(
                AttemptKind::Renew {
                    fingerprint: fingerprint()
                },
                0,
                false
            ),
            VerificationResult::Rejected
        );
    }
    #[test]
    fn refresh_rejects_advanced_evidence_after_nonzero_exit() {
        assert_eq!(
            completed(
                AttemptKind::RefreshExpectedFingerprint {
                    fingerprint: fingerprint()
                },
                1,
                true
            ),
            VerificationResult::Rejected
        );
    }
    #[test]
    fn refresh_verifies_advanced_evidence_after_zero_exit() {
        assert_eq!(
            completed(
                AttemptKind::RefreshExpectedFingerprint {
                    fingerprint: fingerprint()
                },
                0,
                true
            ),
            VerificationResult::Verified
        );
    }
    #[test]
    fn retry_backoff_saturates_at_sixty_and_verified_attempt_resets_it() {
        let mut machine = RenewalMachine::default();
        for expected in [5, 10, 20, 40, 60, 60] {
            machine.schedule_retry(now());
            assert_eq!(
                seconds_until(machine.retry_after, now(), 0),
                Duration::from_secs(expected)
            );
        }
        machine.retry_index = 4;
        machine.apply_verification(
            now(),
            Attempt {
                kind: AttemptKind::Renew {
                    fingerprint: fingerprint(),
                },
                reference: "r".into(),
                observed_before: None,
                expires_before: None,
            },
            VerificationResult::Verified,
            0,
        );
        assert_eq!(machine.retry_index, 0);
        machine.schedule_retry(now());
        assert_eq!(
            seconds_until(machine.retry_after, now(), 0),
            Duration::from_secs(5)
        );
    }
    #[test]
    fn pending_attempt_fails_at_fifteen_second_ack_deadline() {
        let mut machine = RenewalMachine::default();
        machine.mark_pending(
            now(),
            Attempt {
                kind: AttemptKind::Renew {
                    fingerprint: fingerprint(),
                },
                reference: "r".into(),
                observed_before: None,
                expires_before: None,
            },
        );
        let _ = machine.state_delay(now() + SignedDuration::from_secs(15));
        assert_eq!(machine.retry_index, 1);
    }
    #[test]
    fn running_refresh_stales_at_three_hundred_seconds() {
        let mut machine = RenewalMachine {
            running: Some(Attempt {
                kind: AttemptKind::RefreshExpectAbsent,
                reference: "r".into(),
                observed_before: None,
                expires_before: None,
            }),
            running_deadline: Some(now() + SignedDuration::from_secs(300)),
            ..RenewalMachine::default()
        };
        let _ = machine.state_delay(now() + SignedDuration::from_secs(300));
        assert_eq!(machine.retry_index, 1);
    }
    #[test]
    fn running_renew_stales_at_one_hundred_twenty_seconds() {
        let mut machine = RenewalMachine {
            running: Some(Attempt {
                kind: AttemptKind::Renew {
                    fingerprint: fingerprint(),
                },
                reference: "r".into(),
                observed_before: None,
                expires_before: None,
            }),
            running_deadline: Some(now() + SignedDuration::from_secs(120)),
            ..RenewalMachine::default()
        };
        let _ = machine.state_delay(now() + SignedDuration::from_secs(120));
        assert_eq!(machine.retry_index, 1);
    }
    #[test]
    fn running_attempt_without_stop_schedules_retry_after_deadline() {
        let mut machine = RenewalMachine {
            running: Some(Attempt {
                kind: AttemptKind::Renew {
                    fingerprint: fingerprint(),
                },
                reference: "r".into(),
                observed_before: None,
                expires_before: None,
            }),
            running_deadline: Some(now()),
            ..RenewalMachine::default()
        };
        let _ = machine.state_delay(now());
        assert!(machine.retry_after.is_some());
    }
    #[test]
    fn skipped_attempt_with_active_ref_waits_for_successor_stop() {
        let brain = fake(due(), Some(fingerprint()));
        let (handle, rx, _) = handle(brain);
        let _ = handle.step(now());
        let reference = rx.recv().unwrap().fields["ref"]
            .as_str()
            .unwrap()
            .to_owned();
        handle.handle_supervisor(
            "skipped",
            &Map::from_iter([
                ("ref".into(), Value::String(reference)),
                ("active_ref".into(), Value::String("a".into())),
            ]),
        );
        assert_eq!(handle.snapshot().successor_ref.as_deref(), Some("a"));
        assert_eq!(handle.snapshot().retry_index, 0);
    }
    #[test]
    fn skipped_attempt_without_active_ref_schedules_retry() {
        let brain = fake(due(), Some(fingerprint()));
        let (handle, rx, bytes) = handle(brain);
        let _ = handle.step(now());
        let reference = rx.recv().unwrap().fields["ref"]
            .as_str()
            .unwrap()
            .to_owned();
        handle.handle_supervisor(
            "skipped",
            &Map::from_iter([("ref".into(), Value::String(reference))]),
        );
        assert_eq!(handle.snapshot().retry_index, 1);
        assert!(
            !String::from_utf8(bytes.lock().unwrap().clone())
                .unwrap()
                .contains("active_ref=")
        );
    }
    #[test]
    fn consecutive_disabled_steps_emit_one_disabled_line_per_transition() {
        let brain = fake(
            inspection("none", "unknown", now(), now()),
            Some(fingerprint()),
        );
        let (handle, _, bytes) = handle(brain);
        let _ = handle.step(now());
        let _ = handle.step(now());
        assert_eq!(
            String::from_utf8(bytes.lock().unwrap().clone())
                .unwrap()
                .lines()
                .count(),
            1
        );
    }
    #[test]
    fn startup_refresh_predicate_fires_five_cases_and_suppresses_three_cases() {
        let directory = valid_journal();
        let adapter = BrainAdapter::new(directory.path().to_path_buf());
        assert!(adapter.inspect(now()).unwrap().record.is_some());
        assert!(adapter.active_fingerprint().unwrap().is_some());
        for aggregate in ["unknown", "blocked", "unhealthy"] {
            let (controller, _, _) = handle(fake(
                inspection("none", aggregate, now(), now()),
                Some(fingerprint()),
            ));
            assert!(controller.startup_refresh_needed());
        }
        let (controller, _, _) = handle(FakeBrain {
            inspection: Arc::new(Mutex::new(Err(error_brain()))),
            fingerprint: Arc::new(Mutex::new(Ok(None))),
            seed_on_active_fingerprint: Arc::new(Mutex::new(None)),
        });
        assert!(controller.startup_refresh_needed());
        let (controller, _, _) = handle(fake(
            inspection("spp", "unknown", now(), now()),
            Some(fingerprint()),
        ));
        assert!(!controller.startup_refresh_needed());
        let mut unreadable = inspection("spp", "unknown", now(), now());
        unreadable.status = solstone_core_brain::InspectionStatus::Corrupt;
        unreadable.record = None;
        let (controller, _, _) = handle(fake(unreadable, Some(fingerprint())));
        assert!(controller.startup_refresh_needed());
        let (controller, _, _) = handle(fake(
            inspection("none", "checking", now(), now()),
            Some(fingerprint()),
        ));
        assert!(!controller.startup_refresh_needed());
        let (controller, _, _) = handle(fake(
            inspection("none", "ready", now(), now()),
            Some(fingerprint()),
        ));
        assert!(!controller.startup_refresh_needed());
    }
    #[test]
    fn shipped_stderr_sink_renders_and_writes_the_exact_renewal_line() {
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let sink = StderrRenewalDiagnostics::new(SharedWriter(bytes.clone()));
        let mut boxed: Box<dyn RenewalDiagnostics> = Box::new(sink);
        boxed.emit(&format_renewal_event(
            "retrying",
            &[
                RenewalField::seconds("delay_s", 5.0),
                RenewalField {
                    key: "skip",
                    value: None,
                },
            ],
        ));
        assert_eq!(
            &*bytes.lock().unwrap(),
            b"event=spp_renewal_retrying delay_s=5.0\n"
        );
    }
    #[test]
    fn startup_refresh_send_failure_is_diagnosed() {
        let (outbound, receiver) = mpsc::channel();
        drop(receiver);
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let handle = RenewalHandle::new(
            Arc::new(fake(due(), Some(fingerprint()))),
            Box::new(StderrRenewalDiagnostics::new(SharedWriter(bytes.clone()))),
            outbound,
            Arc::new(now),
        );
        assert!(handle.startup_refresh().is_none());
        assert!(
            String::from_utf8(bytes.lock().unwrap().clone())
                .unwrap()
                .contains("event=spp_renewal_failed reason=SendError")
        );
    }
    fn error_brain() -> RenewalBrainError {
        let directory = tempfile::tempdir().unwrap();
        fs::create_dir_all(directory.path().join("config")).unwrap();
        fs::write(directory.path().join("config/journal.json"), b"{").unwrap();
        match BrainAdapter::new(directory.path().to_path_buf()).inspect(now()) {
            Err(error) => error,
            Ok(_) => panic!("corrupt config must fail"),
        }
    }

    fn seed_demand(handle: &RenewalHandle) {
        seed_machine_demand(&mut handle.machine.lock().unwrap());
    }

    fn seed_machine_demand(machine: &mut RenewalMachine) {
        machine.pending = Some(Attempt {
            kind: AttemptKind::Renew {
                fingerprint: fingerprint(),
            },
            reference: "pending".into(),
            observed_before: None,
            expires_before: None,
        });
        machine.ack_deadline = Some(now() + SignedDuration::from_secs(15));
        machine.running = Some(Attempt {
            kind: AttemptKind::Renew {
                fingerprint: fingerprint(),
            },
            reference: "running".into(),
            observed_before: None,
            expires_before: None,
        });
        machine.running_deadline = Some(now() + SignedDuration::from_secs(120));
        machine.successor_after_ref = Some("successor".into());
        machine.successor_deadline = Some(now() + SignedDuration::from_secs(300));
    }

    fn seed_on_active_fingerprint(brain: &FakeBrain, handle: &RenewalHandle) {
        *brain.seed_on_active_fingerprint.lock().unwrap() = Some(handle.machine.clone());
    }

    fn assert_failed_step_clears_demand(handle: &RenewalHandle, bytes: &Arc<Mutex<Vec<u8>>>) {
        assert_eq!(handle.snapshot().pending_ref, None);
        assert_eq!(handle.snapshot().running_ref, None);
        assert_eq!(handle.snapshot().successor_ref, None);
        assert_eq!(handle.snapshot().retry_index, 1);
        assert_eq!(
            seconds_until(handle.machine.lock().unwrap().retry_after, now(), 0,),
            Duration::from_secs(SPP_RENEWAL_RETRY_DELAYS_S[0])
        );
        assert!(
            String::from_utf8(bytes.lock().unwrap().clone())
                .unwrap()
                .contains("event=spp_renewal_failed")
        );
    }

    fn run_two_worker_iterations(handle: RenewalHandle, wait: Wait) {
        let mut worker = RenewalWorkerStart::test(handle, wait).spawn();
        worker.stop();
    }

    #[test]
    fn brain_state_read_failure_does_not_stop_renewal_worker() {
        let brain = FakeBrain {
            inspection: Arc::new(Mutex::new(Err(error_brain()))),
            fingerprint: Arc::new(Mutex::new(Ok(None))),
            seed_on_active_fingerprint: Arc::new(Mutex::new(None)),
        };
        let (handle, _, bytes) = handle(brain.clone());
        seed_demand(&handle);
        let waits = Arc::new(Mutex::new(0));
        let wait: Wait = {
            let waits = waits.clone();
            let brain = brain.clone();
            Arc::new(move |_| {
                let mut waits = waits.lock().unwrap();
                *waits += 1;
                if *waits == 1 {
                    *brain.inspection.lock().unwrap() = Ok(due());
                }
                *waits >= 2
            })
        };
        run_two_worker_iterations(handle.clone(), wait);
        assert_eq!(*waits.lock().unwrap(), 2);
        assert_failed_step_clears_demand(&handle, &bytes);
    }
    #[test]
    fn fingerprint_read_failure_does_not_stop_renewal_worker() {
        let brain = FakeBrain {
            inspection: Arc::new(Mutex::new(Ok(due()))),
            fingerprint: Arc::new(Mutex::new(Err(error_brain()))),
            seed_on_active_fingerprint: Arc::new(Mutex::new(None)),
        };
        let (handle, _, bytes) = handle(brain.clone());
        seed_on_active_fingerprint(&brain, &handle);
        let waits = Arc::new(Mutex::new(0));
        let wait: Wait = {
            let waits = waits.clone();
            Arc::new(move |_| {
                let mut waits = waits.lock().unwrap();
                *waits += 1;
                *waits >= 2
            })
        };
        run_two_worker_iterations(handle.clone(), wait);
        assert_eq!(*waits.lock().unwrap(), 2);
        assert_failed_step_clears_demand(&handle, &bytes);
    }
    #[test]
    fn outbound_send_failure_does_not_stop_renewal_worker() {
        let brain = fake(due(), Some(fingerprint()));
        let (tx, rx) = mpsc::channel();
        drop(rx);
        let bytes = Arc::new(Mutex::new(Vec::new()));
        let handle = RenewalHandle::new(
            Arc::new(brain.clone()),
            Box::new(StderrRenewalDiagnostics::new(SharedWriter(bytes.clone()))),
            tx,
            Arc::new(now),
        );
        seed_on_active_fingerprint(&brain, &handle);
        let waits = Arc::new(Mutex::new(0));
        let wait: Wait = {
            let waits = waits.clone();
            Arc::new(move |_| {
                let mut waits = waits.lock().unwrap();
                *waits += 1;
                *waits >= 2
            })
        };
        run_two_worker_iterations(handle.clone(), wait);
        assert_eq!(*waits.lock().unwrap(), 2);
        assert_failed_step_clears_demand(&handle, &bytes);
    }
    #[test]
    fn worker_caps_a_multi_hour_planned_wait_at_sixty_seconds() {
        let waits = Arc::new(Mutex::new(Vec::new()));
        let wait: Wait = {
            let waits = waits.clone();
            Arc::new(move |delay| {
                waits.lock().unwrap().push(delay);
                true
            })
        };
        let brain = fake(
            inspection("spp", "ready", now(), now() + SignedDuration::from_hours(5)),
            Some(fingerprint()),
        );
        let (handle, _, _) = handle(brain);
        let start = RenewalWorkerStart::test(handle, wait);
        let mut worker = start.spawn();
        worker.stop();
        assert_eq!(
            waits.lock().unwrap().first(),
            Some(&Duration::from_secs(60))
        );
    }
    fn mismatch(event: &str, tract: &str) {
        let brain = fake(due(), Some(fingerprint()));
        let (handle, rx, _) = handle(brain);
        let _ = handle.step(now());
        let reference = rx.recv().unwrap().fields["ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let before = handle.snapshot();
        let directory = tempfile::tempdir().unwrap();
        let store = CortexStore::new(directory.path().to_path_buf()).unwrap();
        let (spawn, _) = mpsc::channel();
        let (cancel, _) = mpsc::channel();
        let (outbound, _) = mpsc::channel();
        let state = CortexState::new(store, spawn, cancel, outbound);
        dispatch(
            &state,
            &handle,
            tract,
            event,
            Map::from_iter([("ref".into(), Value::String(reference + "x"))]),
        );
        assert_eq!(handle.snapshot(), before);
    }
    #[test]
    fn wrong_tract_envelope_leaves_renewal_state_unchanged() {
        mismatch("started", "cortex");
    }
    #[test]
    fn wrong_event_envelope_leaves_renewal_state_unchanged() {
        mismatch("other", "supervisor");
    }
    #[test]
    fn wrong_ref_envelope_leaves_renewal_state_unchanged() {
        mismatch("started", "supervisor");
    }
    #[test]
    fn malformed_exit_code_normalizes_to_negative_one_and_renew_can_verify() {
        assert_eq!(
            exit_code(&Map::from_iter([(
                "exit_code".into(),
                Value::String("bad".into())
            )])),
            -1
        );
        assert_eq!(
            exit_code(&Map::from_iter([("exit_code".into(), json!(0.0))])),
            0
        );
        assert_eq!(
            exit_code(&Map::from_iter([("exit_code".into(), json!(true))])),
            1
        );
        assert_eq!(
            completed(
                AttemptKind::Renew {
                    fingerprint: fingerprint()
                },
                -1,
                true
            ),
            VerificationResult::Verified
        );
    }
    #[test]
    fn malformed_exit_code_normalizes_to_negative_one_and_refresh_fails() {
        assert_eq!(
            completed(
                AttemptKind::RefreshExpectedFingerprint {
                    fingerprint: fingerprint()
                },
                -1,
                true
            ),
            VerificationResult::Rejected
        );
    }

    fn spp_ready_evidence(now: Timestamp) -> Value {
        let observed = utc_rfc3339(now);
        let expires = utc_rfc3339(now + SignedDuration::from_hours(2));
        json!({
            "configuration": {"status": "ok", "observed_at": observed, "expires_at": expires},
            "generate": {"status": "ok", "observed_at": observed, "expires_at": expires},
            "lane_prerequisites": {
                "status": "ok",
                "observed_at": observed,
                "expires_at": expires,
            }
        })
    }

    #[test]
    fn attestation_refusal_fixtures_plan_refresh_expected_fingerprint() {
        let config_json = json!({
            "services": {
                "confidential": {
                    "device": "abc",
                    "endpoint_url": "http://127.0.0.1:9099",
                    "served_model_id": "served-model",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }
            },
            "providers": {
                "active": {"provider": "local", "model": "served-model"},
                "local": {
                    "endpoint_url": "http://127.0.0.1:9099",
                    "served_model_id": "served-model",
                    "credential": "endpoint-credential"
                }
            }
        });
        let config_map = config_json.as_object().unwrap().clone();

        // 1. Ready refusal fixture: gateway_unreachable
        let ready_temp = tempfile::tempdir().unwrap();
        let ready_path = ready_temp.path();
        std::fs::create_dir_all(ready_path.join("config")).unwrap();
        std::fs::write(
            ready_path.join("config/journal.json"),
            serde_json::to_vec(&config_map).unwrap(),
        )
        .unwrap();
        let ready_key = solstone_core_brain::generate_fingerprint_key(ready_path).unwrap();

        let now = Timestamp::now();
        let ready_permit = solstone_core_brain::begin_refresh(
            ready_path,
            now,
            Some("ready-run".to_owned()),
            None,
            false,
            None,
        )
        .expect("begin_refresh succeeds")
        .expect("permit exists");

        let finish_res = solstone_core_brain::finish_refresh(
            ready_path,
            ready_permit,
            spp_ready_evidence(now),
            now,
            None,
        );
        assert!(finish_res.is_ok());

        solstone_core_brain::record_confidential_attestation_refusal(
            ready_path,
            &config_map,
            "gateway_unreachable",
        );

        let fingerprint1 = solstone_core_brain::build_active_brain_fingerprint(
            &config_map,
            &ready_key,
            None,
            Some(ready_path),
        )
        .unwrap();
        assert!(fingerprint1.is_some());

        // The refusal writer timestamps with the real clock. Inspect after its
        // write rather than assuming both fixture setups finish within a second.
        let now_check = Timestamp::now();
        let inspection1 =
            solstone_core_brain::inspect_brain_state(ready_path, &config_map, now_check);
        let outcome1 = RenewalMachine::default().plan(now_check, &inspection1, fingerprint1);
        assert!(matches!(
            outcome1,
            PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectedFingerprint { .. },
                ..
            }
        ));

        // 2. Mid-check refusal fixture: certificate_invalid
        let mid_check_temp = tempfile::tempdir().unwrap();
        let mid_check_path = mid_check_temp.path();
        std::fs::create_dir_all(mid_check_path.join("config")).unwrap();
        std::fs::write(
            mid_check_path.join("config/journal.json"),
            serde_json::to_vec(&config_map).unwrap(),
        )
        .unwrap();
        let mid_check_key = solstone_core_brain::generate_fingerprint_key(mid_check_path).unwrap();

        let _mid_check_permit = solstone_core_brain::begin_refresh(
            mid_check_path,
            now,
            Some("mid-check-run".to_owned()),
            None,
            false,
            None,
        )
        .expect("begin_refresh succeeds")
        .expect("permit exists");

        solstone_core_brain::record_confidential_attestation_refusal(
            mid_check_path,
            &config_map,
            "certificate_invalid",
        );

        let fingerprint2 = solstone_core_brain::build_active_brain_fingerprint(
            &config_map,
            &mid_check_key,
            None,
            Some(mid_check_path),
        )
        .unwrap();
        assert!(fingerprint2.is_some());

        let now_check = Timestamp::now();
        let inspection2 =
            solstone_core_brain::inspect_brain_state(mid_check_path, &config_map, now_check);
        assert_eq!(inspection2.projection.aggregate_state, "unhealthy");
        assert_ne!(inspection2.projection.aggregate_state, "checking");

        let outcome2 = RenewalMachine::default().plan(now_check, &inspection2, fingerprint2);
        assert!(matches!(
            outcome2,
            PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectedFingerprint { .. },
                ..
            }
        ));
    }

    fn confidential_settings() -> Value {
        json!({
            "providers": {
                "active": {"provider": "local", "model": "local/qwen3.5-4b"},
                "local": {
                    "endpoint_url": "https://service.example",
                    "served_model_id": "service-model",
                    "credential": "secret",
                },
            },
            "services": {"confidential": {
                "endpoint_url": "https://service.example",
                "served_model_id": "service-model",
                "credential_fingerprint_sha256":
                    "2bb80d537b1da3e38bd30361aa855686bde0eacd7162fef6a25fe97bf527a25b",
            }},
        })
    }

    fn save_settings(journal: &std::path::Path, settings: &Value) {
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(journal.join("config/journal.json"), settings.to_string()).unwrap();
    }

    fn save_check(journal: &std::path::Path) {
        let permit = solstone_core_brain::begin_refresh(journal, now(), None, None, false, None)
            .unwrap()
            .expect("a check starts");
        let ok = json!({
            "status": "ok",
            "observed_at": utc_rfc3339(now()),
            "expires_at": utc_rfc3339(now() + SignedDuration::from_mins(10)),
        });
        solstone_core_brain::finish_refresh(
            journal,
            permit,
            json!({"configuration": ok, "lane_prerequisites": ok, "generate": ok}),
            now(),
            None,
        )
        .unwrap();
    }

    fn plan_for(journal: &std::path::Path) -> PlanOutcome {
        let brain = BrainAdapter::new(journal.to_path_buf());
        let inspection = brain.inspect(now()).unwrap();
        let fingerprint = brain.active_fingerprint().unwrap();
        RenewalMachine::default().plan(now(), &inspection, fingerprint)
    }

    fn startup_refresh_for(journal: &std::path::Path) -> bool {
        let (tx, _rx) = mpsc::channel();
        RenewalHandle::new(
            Arc::new(BrainAdapter::new(journal.to_path_buf())),
            Box::new(StderrRenewalDiagnostics::new(SharedWriter(Arc::new(
                Mutex::new(Vec::new()),
            )))),
            tx,
            Arc::new(now),
        )
        .startup_refresh_needed()
    }

    #[test]
    fn renewal_follows_the_choice_and_not_the_last_check() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path();
        save_settings(path, &confidential_settings());
        save_check(path);
        assert!(matches!(plan_for(path), PlanOutcome::Wait(_)));

        for settings in [
            json!({"providers": {}}),
            json!({"providers": {"active": {"provider": "local"}}}),
        ] {
            save_settings(path, &settings);
            assert_eq!(plan_for(path), PlanOutcome::Disabled, "{settings}");
            assert!(startup_refresh_for(path), "{settings}");
        }

        // Back on, with settings the saved check still matches.
        save_settings(path, &confidential_settings());
        assert!(matches!(plan_for(path), PlanOutcome::Wait(_)));

        // Without a key file, another service is still not renewed as this one.
        std::fs::remove_file(solstone_core_brain::brain_fingerprint_key_path(path)).unwrap();
        save_settings(
            path,
            &json!({
                "env": {"ANTHROPIC_API_KEY": "synthetic"},
                "providers": {"active": {"provider": "anthropic", "model": "claude-example"}},
            }),
        );
        assert_eq!(plan_for(path), PlanOutcome::Disabled);
        assert!(startup_refresh_for(path));
    }

    #[test]
    fn confidential_as_the_first_choice_asks_for_a_check_that_makes_the_key() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path();
        save_settings(path, &json!({"providers": {}}));
        assert!(
            solstone_core_brain::begin_refresh(path, now(), None, None, false, None)
                .unwrap()
                .is_none()
        );
        assert_eq!(plan_for(path), PlanOutcome::Disabled);
        save_settings(path, &confidential_settings());
        assert!(matches!(
            plan_for(path),
            PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectAbsent,
                ..
            }
        ));
        assert!(!startup_refresh_for(path), "renewal asks for this one");
    }

    #[test]
    fn turning_confidential_on_over_another_check_asks_for_its_own() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path();
        save_settings(
            path,
            &json!({
                "env": {"ANTHROPIC_API_KEY": "synthetic"},
                "providers": {"active": {"provider": "anthropic", "model": "claude-example"}},
            }),
        );
        save_check(path);
        assert_eq!(plan_for(path), PlanOutcome::Disabled);

        save_settings(path, &confidential_settings());
        assert!(matches!(
            plan_for(path),
            PlanOutcome::Start {
                kind: AttemptKind::RefreshExpectedFingerprint { .. },
                ..
            }
        ));

        // Without its key file no saved check counts, whichever choice it was of.
        std::fs::remove_file(solstone_core_brain::brain_fingerprint_key_path(path)).unwrap();
        for _ in 0..2 {
            assert!(matches!(
                plan_for(path),
                PlanOutcome::Start {
                    kind: AttemptKind::RefreshExpectAbsent,
                    ..
                }
            ));
            assert!(!startup_refresh_for(path), "renewal asks for this one");
        }

        // The check it asks for makes the key again, and its own result counts.
        save_check(path);
        assert!(matches!(plan_for(path), PlanOutcome::Wait(_)));
    }
}
