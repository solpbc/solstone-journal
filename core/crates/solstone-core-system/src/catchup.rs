// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Catchup-state reads and writer-owned progress records shared by native tasks.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::durability::{
    ArtifactId, DurableRead, read_json_durable, read_json_durable_validated,
};
use solstone_core_journal_io::{
    HealthMarkerError, HealthMarkerKind, HealthMarkerState, day_marker_pair_status,
    read_health_marker,
};
use solstone_core_journal_io::{
    JsonWriteOptions, LockOptions, PathError, PathOrDay, day_dirs, hold_lock, iter_segments,
    write_json,
};
use solstone_core_processing_record::{expected_handler, read_processing_record_header, vocab};
use thiserror::Error;

pub const CATCHUP_STATE_VERSION: u64 = 1;
pub const KIND_DAILY_CATCHUP: &str = "daily-catchup";
pub const KIND_SEGMENT_REPAIR: &str = "segment-repair";
const SEGMENT_REPAIR_AT_ADMISSION: &str = "segment_repair_at_admission";

const RAW_HASHED_NAMES: [&str; 6] = [
    "transaction_rows.jsonl",
    "audio.json",
    "audio.jsonl",
    "chat.jsonl",
    "screen.jsonl",
    "conversation_transcript.jsonl",
];
const RAW_HASHED_SUFFIXES: [&str; 3] = ["_audio.jsonl", "_screen.jsonl", "_transcript.md"];
const MEDIA_EXTENSIONS: [&str; 17] = [
    ".flac", ".opus", ".ogg", ".m4a", ".mp3", ".wav", ".webm", ".mp4", ".mov", ".png", ".jpg",
    ".jpeg", ".heic", ".heif", ".gif", ".webp", ".tiff",
];
const PDF_EXTENSIONS: [&str; 1] = [".pdf"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatchupKind {
    DailyCatchup,
    SegmentRepair,
}

impl CatchupKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DailyCatchup => KIND_DAILY_CATCHUP,
            Self::SegmentRepair => KIND_SEGMENT_REPAIR,
        }
    }
}

/// The shared catchup-state envelope is a versioned `entries` object keyed by
/// `"{day}:{kind}"`.  Readers intentionally retain their field-by-field
/// leniency; this definition supplies only the container, keys, and writers.
pub fn catchup_state_path(journal: &Path) -> PathBuf {
    journal.join("health/catchup-state.json")
}

pub fn catchup_state_key(day: &str, kind: &str) -> String {
    format!("{day}:{kind}")
}

pub fn normalized_catchup_entries(value: &Value) -> Map<String, Value> {
    catchup_entries(value).cloned().unwrap_or_default()
}

fn catchup_entries(value: &Value) -> Option<&Map<String, Value>> {
    value
        .as_object()
        .and_then(|object| object.get("entries"))
        .and_then(Value::as_object)
}

fn strict_catchup_entries(value: &Value) -> Result<Map<String, Value>, CatchupError> {
    catchup_entries(value)
        .cloned()
        .ok_or_else(|| CatchupError::State("entries is not an object".to_owned()))
}

fn empty_catchup_state() -> Value {
    json!({"version": CATCHUP_STATE_VERSION, "entries": {}})
}

fn read_catchup_state(journal: &Path) -> Value {
    let path = catchup_state_path(journal);
    match read_json_durable_validated::<Value>(ArtifactId::CatchupState, &path, |val| {
        strict_catchup_entries(val)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }) {
        Ok(DurableRead::Present(value)) => {
            json!({"version": CATCHUP_STATE_VERSION, "entries": normalized_catchup_entries(&value)})
        }
        Ok(DurableRead::Absent | DurableRead::SetAside(_) | DurableRead::Unreadable { .. }) => {
            empty_catchup_state()
        }
        Err(error) => {
            eprintln!("failed to read catchup state {}: {error}", path.display());
            empty_catchup_state()
        }
    }
}

fn record_from_entry(entry: Option<&Value>, day: &str, kind: &str) -> Map<String, Value> {
    let mut record = Map::from_iter([
        ("day".to_owned(), json!(day)),
        ("command_kind".to_owned(), json!(kind)),
        ("attempts".to_owned(), json!(0)),
        ("consecutive_non_completion".to_owned(), json!(0)),
        ("last_attempt_at".to_owned(), json!(0)),
        ("last_outcome".to_owned(), json!("")),
        ("next_retry_at".to_owned(), json!(0)),
        ("entered_backoff_at".to_owned(), Value::Null),
        ("notified_at".to_owned(), Value::Null),
        ("fingerprint".to_owned(), Value::Null),
        ("active".to_owned(), Value::Null),
        ("reason_code".to_owned(), Value::Null),
        ("timeout_seconds".to_owned(), Value::Null),
        ("bounded".to_owned(), Value::Null),
        ("cleared".to_owned(), Value::Null),
        ("remaining".to_owned(), Value::Null),
        ("exit_reason".to_owned(), Value::Null),
        ("daily_progress".to_owned(), Value::Null),
    ]);
    if let Some(existing) = entry.and_then(Value::as_object) {
        record.extend(existing.clone());
    }
    record.insert("day".to_owned(), json!(day));
    record.insert("command_kind".to_owned(), json!(kind));
    record
}

fn as_usize(value: Option<&Value>) -> usize {
    value.and_then(Value::as_u64).unwrap_or(0) as usize
}

fn reset_after_fingerprint_change(record: &mut Map<String, Value>, reset_attempts: bool) {
    for field in ["consecutive_non_completion", "next_retry_at"] {
        record.insert(field.to_owned(), json!(0));
    }
    if reset_attempts {
        record.insert("attempts".to_owned(), json!(0));
    }
    for field in [
        "entered_backoff_at",
        "notified_at",
        "reason_code",
        "timeout_seconds",
        "bounded",
        "cleared",
        "remaining",
        "exit_reason",
        "daily_progress",
    ] {
        record.insert(field.to_owned(), Value::Null);
    }
    record.insert("last_outcome".to_owned(), json!(""));
}

fn apply_daily_backoff(record: &mut Map<String, Value>, ended_at: f64) {
    let progress = record
        .get("daily_progress")
        .and_then(Value::as_object)
        .and_then(|value| value.get("cleared"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if progress > 0 {
        record.insert("last_outcome".to_owned(), json!("progressing"));
        record.insert("consecutive_non_completion".to_owned(), json!(0));
        record.insert("next_retry_at".to_owned(), json!(ended_at + 600.0));
        record.insert("entered_backoff_at".to_owned(), Value::Null);
        record.insert("notified_at".to_owned(), Value::Null);
    } else {
        apply_no_progress_backoff(record, ended_at);
    }
}

fn apply_no_progress_backoff(record: &mut Map<String, Value>, ended_at: f64) {
    record.insert("cleared".to_owned(), Value::Null);
    record.insert("remaining".to_owned(), Value::Null);
    record.insert("exit_reason".to_owned(), Value::Null);
    let consecutive = as_usize(record.get("consecutive_non_completion")) + 1;
    record.insert("consecutive_non_completion".to_owned(), json!(consecutive));
    record.insert(
        "next_retry_at".to_owned(),
        json!(
            ended_at
                + (600_u64
                    .saturating_mul(2_u64.saturating_pow((consecutive.saturating_sub(1)) as u32))
                    .min(86_400) as f64)
        ),
    );
    if consecutive >= 3 && record.get("entered_backoff_at").is_none_or(Value::is_null) {
        record.insert("entered_backoff_at".to_owned(), json!(ended_at));
        record.insert("notified_at".to_owned(), json!(ended_at));
    }
}

fn marker_generation(journal: &Path, day: &str, kind: HealthMarkerKind) -> u64 {
    versioned_generation(journal, day, kind).unwrap_or(0)
}

fn versioned_generation(journal: &Path, day: &str, kind: HealthMarkerKind) -> Option<u64> {
    match read_health_marker(journal, day, kind) {
        Ok(HealthMarkerState::Versioned { marker, .. }) => Some(marker.generation),
        Ok(
            HealthMarkerState::Absent
            | HealthMarkerState::LegacyEmpty { .. }
            | HealthMarkerState::MalformedNonEmpty { .. },
        ) => None,
        Err(error) => {
            eprintln!("failed to read {kind:?} health marker for {day}: {error}");
            None
        }
    }
}

fn daily_marker_proves_attempt(
    journal: &Path,
    day: &str,
    admitted_generation: u64,
    fingerprint: &str,
    talent_roots: Option<(&Path, &Path)>,
) -> bool {
    if !daily_marker_matches_attempt(journal, day, admitted_generation, fingerprint) {
        return false;
    }
    let coverage = match talent_roots {
        Some((talent, apps)) if talent.is_dir() && apps.is_dir() => {
            crate::daily_coverage::read_daily_coverage_with_roots(journal, day, talent, apps)
        }
        Some(_) => return false,
        None => crate::daily_coverage::read_daily_coverage(journal, day),
    };
    coverage.is_ok_and(|coverage| coverage.state.is_current())
        && daily_marker_matches_attempt(journal, day, admitted_generation, fingerprint)
}

fn daily_marker_matches_attempt(
    journal: &Path,
    day: &str,
    admitted_generation: u64,
    fingerprint: &str,
) -> bool {
    matches!(
        read_health_marker(journal, day, HealthMarkerKind::Daily),
        Ok(HealthMarkerState::Versioned { marker, .. })
            if marker.generation == admitted_generation
                && marker.fingerprint.as_deref() == Some(fingerprint)
    )
}

fn prune(entries: &mut Map<String, Value>, journal: &Path) {
    let days = match day_dirs(journal) {
        Ok(days) => days,
        Err(error) => {
            eprintln!("failed to prune catchup state: {error}");
            return;
        }
    };
    let Some(newest) = days.keys().max() else {
        return;
    };
    let Some(date) = solstone_core_time::parse_day(newest) else {
        return;
    };
    let cutoff = solstone_core_time::day_key(date - jiff::Span::new().days(30));
    entries.retain(|_, value| {
        let Some(record) = value.as_object() else {
            return true;
        };
        if record
            .get("day")
            .and_then(Value::as_str)
            .unwrap_or_default()
            >= cutoff.as_str()
            || record.get("active").is_some_and(|value| !value.is_null())
        {
            return true;
        }
        let completed = record.get("last_outcome").and_then(Value::as_str) == Some("completed");
        let cleared = as_usize(record.get("consecutive_non_completion")) == 0
            && record
                .get("next_retry_at")
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                == 0.0
            && record.get("entered_backoff_at").is_none_or(Value::is_null);
        !(completed || cleared)
    });
}

fn update_catchup_state(
    journal: &Path,
    prune_records: bool,
    update: impl FnOnce(&mut Map<String, Value>) -> bool,
) {
    if let Err(error) = update_catchup_state_checked(journal, prune_records, &|| Ok(()), update) {
        eprintln!("failed to update catchup state: {error}");
    }
}

fn update_catchup_state_checked(
    journal: &Path,
    prune_records: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
    update: impl FnOnce(&mut Map<String, Value>) -> bool,
) -> Result<(), CatchupError> {
    checkpoint().map_err(CatchupError::State)?;
    let path = catchup_state_path(journal);
    let _lock = hold_lock(&path, LockOptions::default())
        .map_err(|error| CatchupError::State(error.to_string()))?;
    checkpoint().map_err(CatchupError::State)?;
    let mut state = read_catchup_state(journal);
    let Some(entries) = state.get_mut("entries").and_then(Value::as_object_mut) else {
        return Ok(());
    };
    if !update(entries) {
        return Ok(());
    }
    if prune_records {
        prune(entries, journal);
    }
    checkpoint().map_err(CatchupError::State)?;
    write_json(&path, &state, JsonWriteOptions::default())
        .map_err(|error| CatchupError::State(error.to_string()))?;
    Ok(())
}

/// Record daily progress.  Unlike repair records, this deliberately never prunes.
pub fn record_daily_catchup_progress(journal: &Path, day: &str, cleared: usize, remaining: usize) {
    DailyProgress::observe(journal, day).record(journal, day, cleared, remaining)
}

/// Compare the active reference and its start time, since a retry can reuse a
/// reference. An old run must never report its clears on a successor.
#[derive(Clone)]
pub struct DailyProgress(Option<Value>);
impl DailyProgress {
    pub fn for_dispatch(journal: &Path, day: &str) -> Self {
        let observed = Self::observe(journal, day);
        if let Some(active) = observed.0.as_ref().filter(|value| !value.is_null())
            && active
                .get("ref")
                .and_then(Value::as_str)
                .is_none_or(|reference| {
                    Some(reference) != crate::queue::daily_dispatch_reference().as_deref()
                })
        {
            return Self(None);
        }
        observed
    }
    pub fn observe(journal: &Path, day: &str) -> Self {
        Self(read_entries(journal).ok().map(|entries| {
            entries
                .get(&catchup_state_key(day, KIND_DAILY_CATCHUP))
                .and_then(|entry| entry.get("active"))
                .cloned()
                .unwrap_or(Value::Null)
        }))
    }

    pub fn record(self, journal: &Path, day: &str, cleared: usize, remaining: usize) {
        update_catchup_state(journal, false, |entries| {
            let key = catchup_state_key(day, KIND_DAILY_CATCHUP);
            let mut record = record_from_entry(entries.get(&key), day, KIND_DAILY_CATCHUP);
            if self.0.as_ref() != Some(record.get("active").unwrap_or(&Value::Null)) {
                return false;
            }
            record.insert(
                "daily_progress".to_owned(),
                json!({"cleared": cleared, "remaining": remaining}),
            );
            entries.insert(key, Value::Object(record));
            true
        });
    }
}

/// Record an automatic whole-day catchup dispatch before its worker can start.
pub fn record_daily_catchup_attempt(
    journal: &Path,
    day: &str,
    reference: &str,
    started_at: f64,
    admitted_generation: u64,
    fingerprint: &str,
) {
    update_catchup_state(journal, false, |entries| {
        let key = catchup_state_key(day, KIND_DAILY_CATCHUP);
        let mut record = record_from_entry(entries.get(&key), day, KIND_DAILY_CATCHUP);
        if record.get("fingerprint").and_then(Value::as_str) != Some(fingerprint)
            || record.get("admitted_generation").and_then(Value::as_u64)
                != Some(admitted_generation)
        {
            reset_after_fingerprint_change(&mut record, true);
        }
        let attempts = as_usize(record.get("attempts")) + 1;
        record.insert("fingerprint".to_owned(), json!(fingerprint));
        record.insert("attempts".to_owned(), json!(attempts));
        record.insert("last_attempt_at".to_owned(), json!(started_at));
        record.insert("admitted_generation".to_owned(), json!(admitted_generation));
        // Progress belongs to one primary attempt.  A later task must not
        // inherit a previous task's measured output merely because its raw
        // input fingerprint did not change.
        record.insert("daily_progress".to_owned(), Value::Null);
        record.insert("exit_code".to_owned(), Value::Null);
        record.insert("exit_status".to_owned(), Value::Null);
        // Only an inactive repair already present at admission can be settled
        // by this daily attempt. Comparing its complete record at completion
        // preserves repairs that overlap or begin while the daily task runs.
        let prior_repair = entries
            .get(&catchup_state_key(day, KIND_SEGMENT_REPAIR))
            .filter(|repair| repair.get("active").is_some_and(Value::is_null))
            .cloned()
            .unwrap_or(Value::Null);
        record.insert(SEGMENT_REPAIR_AT_ADMISSION.to_owned(), prior_repair);
        record.insert(
            "active".to_owned(),
            json!({"ref": reference, "started_at": started_at}),
        );
        entries.insert(key, Value::Object(record));
        true
    });
}

fn settled_segment_repair_key(
    entries: &Map<String, Value>,
    day: &str,
    daily: &Map<String, Value>,
) -> Option<String> {
    let prior = daily
        .get(SEGMENT_REPAIR_AT_ADMISSION)
        .filter(|value| !value.is_null())?;
    let key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
    (entries.get(&key) == Some(prior)).then_some(key)
}

/// The stream/raw tuple sampled when a catchup task becomes the queue primary.
#[derive(Debug, Clone)]
pub struct DailyCatchupAdmission {
    pub generation: u64,
    pub fingerprint: String,
}

/// Sample and persist one catchup admission synchronously at primary dispatch.
pub fn admit_daily_catchup(
    journal: &Path,
    day: &str,
    reference: &str,
    started_at: f64,
) -> Result<DailyCatchupAdmission, CatchupError> {
    admit_daily_catchup_with_capability(
        journal,
        day,
        reference,
        started_at,
        catchup_marker_capability,
    )
}

pub(crate) fn admit_daily_catchup_with_capability<Capability>(
    journal: &Path,
    day: &str,
    reference: &str,
    started_at: f64,
    capability: Capability,
) -> Result<DailyCatchupAdmission, CatchupError>
where
    Capability: FnOnce() -> Result<(), CatchupError>,
{
    capability()?;
    {
        let generation = match read_health_marker(journal, day, HealthMarkerKind::Stream)? {
            HealthMarkerState::Versioned { marker, .. } => marker.generation,
            HealthMarkerState::Absent | HealthMarkerState::LegacyEmpty { .. } => 0,
            HealthMarkerState::MalformedNonEmpty { .. } => {
                return Err(CatchupError::State(format!(
                    "stream health marker for {day} is malformed"
                )));
            }
        };
        let fingerprint = read_raw_input_fingerprint(journal, day)?;
        record_daily_catchup_attempt(
            journal,
            day,
            reference,
            started_at,
            generation,
            &fingerprint,
        );
        Ok(DailyCatchupAdmission {
            generation,
            fingerprint,
        })
    }
}

/// Persist a fail-safe terminal result when primary admission cannot be sampled.
pub fn record_daily_catchup_admission_failure(journal: &Path, day: &str, started_at: f64) {
    update_catchup_state(journal, false, |entries| {
        let key = catchup_state_key(day, KIND_DAILY_CATCHUP);
        let mut record = record_from_entry(entries.get(&key), day, KIND_DAILY_CATCHUP);
        let attempts = as_usize(record.get("attempts")) + 1;
        record.insert("attempts".to_owned(), json!(attempts));
        record.insert("last_attempt_at".to_owned(), json!(started_at));
        record.insert("active".to_owned(), Value::Null);
        record.insert("admitted_generation".to_owned(), Value::Null);
        record.insert("daily_progress".to_owned(), Value::Null);
        record.remove(SEGMENT_REPAIR_AT_ADMISSION);
        record.insert("exit_code".to_owned(), json!(-1));
        record.insert("exit_status".to_owned(), json!("error"));
        record.insert("last_outcome".to_owned(), json!("error"));
        record.insert("reason_code".to_owned(), json!("admission_unreadable"));
        record.insert("timeout_seconds".to_owned(), Value::Null);
        record.insert("bounded".to_owned(), json!(false));
        apply_no_progress_backoff(&mut record, started_at);
        entries.insert(key, Value::Object(record));
        true
    });
}

/// The process-level terminal data associated with one daily-catchup dispatch.
#[derive(Debug, Clone)]
pub struct DailyCatchupOutcome {
    pub success: bool,
    pub timed_out: bool,
    pub timeout_seconds: Option<f64>,
    pub ended_at: f64,
    pub exit_code: i32,
    pub exit_status: String,
}

/// Record a daily-catchup completion using marker generation as durable proof.
pub fn record_daily_catchup_outcome(
    journal: &Path,
    day: &str,
    reference: &str,
    admitted_generation: u64,
    fingerprint: &str,
    outcome: DailyCatchupOutcome,
) -> Result<bool, CatchupError> {
    record_daily_catchup_outcome_with_capability(
        journal,
        day,
        reference,
        admitted_generation,
        fingerprint,
        outcome,
        catchup_marker_capability,
    )
}

/// Settle an embedded host's attempt against its admitted packaged talent roots.
pub fn record_daily_catchup_outcome_with_roots(
    journal: &Path,
    day: &str,
    reference: &str,
    admitted_generation: u64,
    fingerprint: &str,
    outcome: DailyCatchupOutcome,
    talent_roots: Option<(&Path, &Path)>,
) -> Result<bool, CatchupError> {
    record_daily_catchup_outcome_controlled(
        journal,
        day,
        reference,
        admitted_generation,
        fingerprint,
        outcome,
        catchup_marker_capability,
        talent_roots,
    )
}

pub(crate) fn record_daily_catchup_outcome_with_capability<Capability>(
    journal: &Path,
    day: &str,
    reference: &str,
    admitted_generation: u64,
    fingerprint: &str,
    outcome: DailyCatchupOutcome,
    capability: Capability,
) -> Result<bool, CatchupError>
where
    Capability: FnOnce() -> Result<(), CatchupError>,
{
    record_daily_catchup_outcome_controlled(
        journal,
        day,
        reference,
        admitted_generation,
        fingerprint,
        outcome,
        capability,
        None,
    )
}

// Keep the admitted attempt fields explicit beside the capability and host roots.
#[allow(clippy::too_many_arguments)]
fn record_daily_catchup_outcome_controlled<Capability>(
    journal: &Path,
    day: &str,
    reference: &str,
    admitted_generation: u64,
    fingerprint: &str,
    outcome: DailyCatchupOutcome,
    capability: Capability,
    talent_roots: Option<(&Path, &Path)>,
) -> Result<bool, CatchupError>
where
    Capability: FnOnce() -> Result<(), CatchupError>,
{
    capability()?;
    {
        let stream_generation = marker_generation(journal, day, HealthMarkerKind::Stream);
        let current_fingerprint = read_raw_input_fingerprint(journal, day);
        let daily_completed = current_fingerprint.as_ref().is_ok_and(|current| {
            current == fingerprint
                && daily_marker_proves_attempt(
                    journal,
                    day,
                    admitted_generation,
                    fingerprint,
                    talent_roots,
                )
        });
        let mut recorded = false;
        update_catchup_state(journal, false, |entries| {
            let key = catchup_state_key(day, KIND_DAILY_CATCHUP);
            let mut record = record_from_entry(entries.get(&key), day, KIND_DAILY_CATCHUP);
            if record.get("fingerprint").and_then(Value::as_str) != Some(fingerprint)
                || record.get("admitted_generation").and_then(Value::as_u64)
                    != Some(admitted_generation)
                || record
                    .get("active")
                    .and_then(Value::as_object)
                    .and_then(|active| active.get("ref"))
                    .and_then(Value::as_str)
                    != Some(reference)
            {
                return false;
            }
            record.insert("active".to_owned(), Value::Null);
            record.insert("admitted_generation".to_owned(), json!(admitted_generation));
            record.insert("exit_code".to_owned(), json!(outcome.exit_code));
            record.insert("exit_status".to_owned(), json!(outcome.exit_status));

            if daily_completed {
                record.insert("attempts".to_owned(), json!(0));
                record.insert("consecutive_non_completion".to_owned(), json!(0));
                record.insert("next_retry_at".to_owned(), json!(0));
                record.insert("entered_backoff_at".to_owned(), Value::Null);
                record.insert("notified_at".to_owned(), Value::Null);
                record.insert("reason_code".to_owned(), Value::Null);
                record.insert("timeout_seconds".to_owned(), Value::Null);
                record.insert("bounded".to_owned(), json!(false));
                record.insert("last_outcome".to_owned(), json!("completed"));
            } else if current_fingerprint.is_err() {
                record.insert("last_outcome".to_owned(), json!("error"));
                record.insert("reason_code".to_owned(), json!("fingerprint_unreadable"));
                record.insert("timeout_seconds".to_owned(), Value::Null);
                record.insert("bounded".to_owned(), json!(false));
                apply_no_progress_backoff(&mut record, outcome.ended_at);
            } else if stream_generation > admitted_generation
                || current_fingerprint
                    .as_ref()
                    .is_ok_and(|current| current != fingerprint)
            {
                reset_after_fingerprint_change(&mut record, true);
                record.insert(
                    "reason_code".to_owned(),
                    json!(if stream_generation > admitted_generation {
                        "stream_advanced"
                    } else {
                        "fingerprint_changed"
                    }),
                );
                record.insert("timeout_seconds".to_owned(), Value::Null);
                record.insert("bounded".to_owned(), json!(false));
                record.insert("last_outcome".to_owned(), json!("superseded"));
            } else {
                let reason = if outcome.timed_out {
                    "wall_clock_exceeded"
                } else {
                    "daily_catchup_failed"
                };
                record.insert(
                    "last_outcome".to_owned(),
                    json!(if outcome.timed_out {
                        "timeout"
                    } else {
                        "error"
                    }),
                );
                record.insert("reason_code".to_owned(), json!(reason));
                record.insert(
                    "timeout_seconds".to_owned(),
                    if outcome.timed_out {
                        outcome
                            .timeout_seconds
                            .map_or(Value::Null, |value| json!(value))
                    } else {
                        Value::Null
                    },
                );
                record.insert("bounded".to_owned(), json!(outcome.timed_out));
                apply_daily_backoff(&mut record, outcome.ended_at);
            }
            if daily_completed
                && let Some(repair_key) = settled_segment_repair_key(entries, day, &record)
            {
                entries.remove(&repair_key);
            }
            record.remove(SEGMENT_REPAIR_AT_ADMISSION);
            entries.insert(key, Value::Object(record));
            recorded = true;
            true
        });
        Ok(recorded)
    }
}

/// Reconcile catchup attempts that survived a supervisor crash.  Completion
/// proof wins; newer input supersedes an old attempt; only unchanged work is
/// charged an interrupted retry.
pub fn reconcile_stale_catchup_attempts(
    journal: &Path,
    now: SystemTime,
) -> Result<(), CatchupError> {
    reconcile_stale_catchup_attempts_checked(journal, now, &|| Ok(()))
}

pub fn reconcile_stale_catchup_attempts_checked(
    journal: &Path,
    now: SystemTime,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), CatchupError> {
    reconcile_stale_catchup_attempts_controlled(
        journal,
        now,
        catchup_marker_capability,
        checkpoint,
        None,
    )
}

/// Reconcile an embedded host using the same packaged roots as its execution.
pub fn reconcile_stale_catchup_attempts_with_roots_checked(
    journal: &Path,
    now: SystemTime,
    checkpoint: &dyn Fn() -> Result<(), String>,
    talent_roots: Option<(&Path, &Path)>,
) -> Result<(), CatchupError> {
    reconcile_stale_catchup_attempts_controlled(
        journal,
        now,
        catchup_marker_capability,
        checkpoint,
        talent_roots,
    )
}

#[cfg(test)]
pub(crate) fn reconcile_stale_catchup_attempts_with_capability<Capability>(
    journal: &Path,
    now: SystemTime,
    capability: Capability,
) -> Result<(), CatchupError>
where
    Capability: FnOnce() -> Result<(), CatchupError>,
{
    reconcile_stale_catchup_attempts_controlled(journal, now, capability, &|| Ok(()), None)
}

pub(crate) fn reconcile_stale_catchup_attempts_controlled<Capability>(
    journal: &Path,
    now: SystemTime,
    capability: Capability,
    checkpoint: &dyn Fn() -> Result<(), String>,
    talent_roots: Option<(&Path, &Path)>,
) -> Result<(), CatchupError>
where
    Capability: FnOnce() -> Result<(), CatchupError>,
{
    capability()?;
    {
        let ended_at = now
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();
        update_catchup_state_checked(journal, false, checkpoint, |entries| {
            let keys = entries.keys().cloned().collect::<Vec<_>>();
            let mut changed = false;
            for key in keys {
                let Some(existing) = entries.get(&key) else {
                    continue;
                };
                let Some(kind) = existing.get("command_kind").and_then(Value::as_str) else {
                    continue;
                };
                if !matches!(kind, KIND_DAILY_CATCHUP | KIND_SEGMENT_REPAIR) {
                    continue;
                }
                let Some(day) = existing.get("day").and_then(Value::as_str) else {
                    continue;
                };
                let active = existing.get("active").is_some_and(json_truthy);
                if !active {
                    let admitted = existing.get("admitted_generation").and_then(Value::as_u64);
                    let fingerprint = existing.get("fingerprint").and_then(Value::as_str);
                    if kind != KIND_DAILY_CATCHUP
                        || existing.get("last_outcome").and_then(Value::as_str) != Some("error")
                        || existing.get("exit_code").and_then(Value::as_i64) != Some(0)
                        || !admitted
                            .zip(fingerprint)
                            .is_some_and(|(generation, fingerprint)| {
                                daily_marker_matches_attempt(journal, day, generation, fingerprint)
                            })
                    {
                        continue;
                    }
                }
                let mut record = record_from_entry(Some(existing), day, kind);
                let current_fingerprint = read_raw_input_fingerprint(journal, day);
                let fingerprint_unreadable = current_fingerprint.is_err();
                let fingerprint_changed = match (
                    record.get("fingerprint").and_then(Value::as_str),
                    current_fingerprint.as_ref(),
                ) {
                    (Some(old), Ok(current)) => old != current,
                    _ => true,
                };
                record.insert("active".to_owned(), Value::Null);
                if kind == KIND_DAILY_CATCHUP {
                    let admitted = record
                        .get("admitted_generation")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let fingerprint = record.get("fingerprint").and_then(Value::as_str);
                    let daily_completed = fingerprint.is_some_and(|fingerprint| {
                        current_fingerprint.as_ref().is_ok_and(|current| {
                            current == fingerprint
                                && daily_marker_proves_attempt(
                                    journal,
                                    day,
                                    admitted,
                                    fingerprint,
                                    talent_roots,
                                )
                        })
                    });
                    if !active && !daily_completed {
                        continue;
                    }
                    let stream_advanced =
                        marker_generation(journal, day, HealthMarkerKind::Stream) > admitted;
                    if daily_completed {
                        record.insert("attempts".to_owned(), json!(0));
                        record.insert("consecutive_non_completion".to_owned(), json!(0));
                        record.insert("next_retry_at".to_owned(), json!(0));
                        record.insert("entered_backoff_at".to_owned(), Value::Null);
                        record.insert("notified_at".to_owned(), Value::Null);
                        record.insert("reason_code".to_owned(), Value::Null);
                        record.insert("timeout_seconds".to_owned(), Value::Null);
                        record.insert("bounded".to_owned(), json!(false));
                        record.insert("last_outcome".to_owned(), json!("completed"));
                    } else if fingerprint_unreadable {
                        record.insert("last_outcome".to_owned(), json!("error"));
                        record.insert("reason_code".to_owned(), json!("fingerprint_unreadable"));
                        apply_no_progress_backoff(&mut record, ended_at);
                    } else if stream_advanced || fingerprint_changed {
                        reset_after_fingerprint_change(&mut record, true);
                        record.insert("last_outcome".to_owned(), json!("superseded"));
                        record.insert(
                            "reason_code".to_owned(),
                            json!(if stream_advanced {
                                "stream_advanced"
                            } else {
                                "fingerprint_changed"
                            }),
                        );
                    } else {
                        record.insert("last_outcome".to_owned(), json!("interrupted"));
                        record.insert("reason_code".to_owned(), json!("interrupted"));
                        apply_daily_backoff(&mut record, ended_at);
                    }
                } else if fingerprint_changed {
                    reset_after_fingerprint_change(&mut record, false);
                    record.insert("last_outcome".to_owned(), json!("superseded"));
                    record.insert("reason_code".to_owned(), json!("fingerprint_changed"));
                } else {
                    record.insert("last_outcome".to_owned(), json!("interrupted"));
                    record.insert("reason_code".to_owned(), json!("interrupted"));
                    apply_no_progress_backoff(&mut record, ended_at);
                }
                let repair_to_settle = if kind == KIND_DAILY_CATCHUP
                    && record.get("last_outcome").and_then(Value::as_str) == Some("completed")
                {
                    settled_segment_repair_key(entries, day, &record)
                } else {
                    None
                };
                record.remove(SEGMENT_REPAIR_AT_ADMISSION);
                entries.insert(key, Value::Object(record));
                if let Some(repair_key) = repair_to_settle {
                    entries.remove(&repair_key);
                }
                changed = true;
            }
            changed
        })?;
        Ok(())
    }
}

/// Record the beginning of a segment repair and its raw-input fingerprint.
pub fn record_segment_repair_attempt(journal: &Path, day: &str, started_at: f64) {
    let Ok(fingerprint) = read_raw_input_fingerprint(journal, day) else {
        eprintln!("failed to fingerprint segment repair {day}");
        return;
    };
    update_catchup_state(journal, true, |entries| {
        let key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
        let mut record = record_from_entry(entries.get(&key), day, KIND_SEGMENT_REPAIR);
        if record.get("fingerprint").and_then(Value::as_str) != Some(fingerprint.as_str()) {
            reset_after_fingerprint_change(&mut record, false);
        }
        let attempts = as_usize(record.get("attempts")) + 1;
        record.insert("fingerprint".to_owned(), json!(fingerprint));
        record.insert("attempts".to_owned(), json!(attempts));
        record.insert("last_attempt_at".to_owned(), json!(started_at));
        record.insert(
            "active".to_owned(),
            json!({"ref": "segment-repair", "started_at": started_at}),
        );
        entries.insert(key, Value::Object(record));
        true
    });
}

/// Record a segment-repair result. Failures are logged and swallowed so callers
/// cannot accidentally turn bookkeeping into a failed repair.
#[derive(Debug, Clone, Copy)]
pub struct SegmentRepairOutcome {
    pub success: bool,
    pub timed_out: bool,
    pub timeout_seconds: Option<f64>,
    pub ended_at: f64,
    pub cleared: Option<usize>,
    pub remaining: Option<usize>,
}

pub fn record_segment_repair_outcome(journal: &Path, day: &str, outcome: SegmentRepairOutcome) {
    update_catchup_state(journal, true, |entries| {
        let key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
        if outcome.success {
            entries.remove(&key);
            return true;
        }
        let mut record = record_from_entry(entries.get(&key), day, KIND_SEGMENT_REPAIR);
        let reason = if outcome.timed_out {
            "wall_clock_exceeded"
        } else {
            "repair_failed"
        };
        record.insert("active".to_owned(), Value::Null);
        record.insert(
            "last_outcome".to_owned(),
            json!(if outcome.timed_out {
                "timeout"
            } else {
                "error"
            }),
        );
        record.insert("reason_code".to_owned(), json!(reason));
        record.insert(
            "timeout_seconds".to_owned(),
            if outcome.timed_out {
                outcome
                    .timeout_seconds
                    .map_or(Value::Null, |value| json!(value))
            } else {
                Value::Null
            },
        );
        record.insert("bounded".to_owned(), json!(outcome.timed_out));
        if outcome.cleared.is_some_and(|value| value > 0) {
            record.insert("last_outcome".to_owned(), json!("progressing"));
            record.insert("consecutive_non_completion".to_owned(), json!(0));
            record.insert("entered_backoff_at".to_owned(), Value::Null);
            record.insert("notified_at".to_owned(), Value::Null);
            record.insert("next_retry_at".to_owned(), json!(outcome.ended_at + 600.0));
            record.insert("cleared".to_owned(), json!(outcome.cleared));
            record.insert("remaining".to_owned(), json!(outcome.remaining));
            record.insert("exit_reason".to_owned(), json!(reason));
        } else {
            apply_no_progress_backoff(&mut record, outcome.ended_at);
        }
        entries.insert(key, Value::Object(record));
        true
    });
}

#[derive(Debug, Error)]
pub enum CatchupError {
    #[error("catchup capability unavailable on this platform")]
    CapabilityUnavailable,
    #[error("catchup journal path error: {0}")]
    Path(#[from] PathError),
    #[error("catchup I/O failed at {}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("catchup state is malformed: {0}")]
    State(String),
    #[error("catchup marker error: {0}")]
    Marker(#[from] HealthMarkerError),
}

/// Health-marker reads and the catchup state file are plain `std::fs` + JSON
/// on every platform this product ships (see `health_marker.rs`); this
/// capability seam exists so a caller can simulate refusal (tests below), not
/// because any platform genuinely lacks the capability.
pub(crate) fn catchup_marker_capability() -> Result<(), CatchupError> {
    Ok(())
}

/// Return ascending day keys whose stream marker has not been completed.
pub fn updated_days(
    journal: &Path,
    exclude: &BTreeSet<String>,
) -> Result<Vec<String>, CatchupError> {
    catchup_marker_capability()?;
    {
        let days = day_dirs(journal)?;
        let mut updated = Vec::new();
        for (day, _) in days {
            if exclude.contains(&day) {
                continue;
            }
            if !day_marker_pair_status(journal, &day)?.is_complete()
                && !solstone_core_segment::day_holds_nothing_the_owner_did(journal, &day)
            {
                updated.push(day);
            }
        }
        updated.sort();
        Ok(updated)
    }
}

/// Return whether one day/kind record may be drained now.
pub fn day_eligible_to_drain(
    journal: &Path,
    day: &str,
    kind: CatchupKind,
    now: SystemTime,
) -> Result<bool, CatchupError> {
    Ok(matches!(
        drain_status(journal, day, kind, now, &read_entries(journal)?)?,
        DrainStatus::Ready
    ))
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DrainStatus {
    Ready,
    Active,
    WaitUntilMs(i64),
}

fn drain_status(
    journal: &Path,
    day: &str,
    kind: CatchupKind,
    now: SystemTime,
    entries: &Map<String, Value>,
) -> Result<DrainStatus, CatchupError> {
    let key = format!("{day}:{}", kind.as_str());
    let Some(entry) = entries.get(&key) else {
        return Ok(DrainStatus::Ready);
    };
    let entry = entry
        .as_object()
        .ok_or_else(|| CatchupError::State(format!("entry {key} is not an object")))?;
    if entry.get("active").is_some_and(json_truthy) {
        return Ok(DrainStatus::Active);
    }
    let retry_at = entry.get("next_retry_at").map_or(Ok(0.0), json_number)?;
    let now = now
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    if now >= retry_at {
        return Ok(DrainStatus::Ready);
    }
    let wait = DrainStatus::WaitUntilMs((retry_at * 1000.0).ceil() as i64);
    if retry_at > 0.0
        && entry.get("reason_code").and_then(Value::as_str) == Some("admission_unreadable")
    {
        return Ok(wait);
    }
    let fingerprint = entry
        .get("fingerprint")
        .and_then(Value::as_str)
        .ok_or_else(|| CatchupError::State(format!("entry {key} has no string fingerprint")))?;
    match read_raw_input_fingerprint(journal, day) {
        Ok(current) => Ok(if current != fingerprint {
            DrainStatus::Ready
        } else {
            wait
        }),
        // A terminal/restart fingerprint failure has already been charged a
        // retry boundary. Repeating the same unreadable scan must not let the
        // automatic fail-open wrapper resubmit it before that boundary.
        Err(_)
            if retry_at > 0.0
                && entry.get("reason_code").and_then(Value::as_str)
                    == Some("fingerprint_unreadable") =>
        {
            Ok(wait)
        }
        Err(error) => Err(error),
    }
}

/// Return the Python-compatible raw-input fingerprint for a chronicle day.
pub fn read_raw_input_fingerprint(journal: &Path, day: &str) -> Result<String, CatchupError> {
    let day_dir = journal.join("chronicle").join(day);
    let mut entries = Vec::new();
    for segment in iter_segments(journal, PathOrDay::Day(day))? {
        push_raw_input_entries(&day_dir, segment.path(), &mut entries)?;
    }
    Ok(sorted_input_digest(entries))
}

/// The same raw-input fingerprint, for one segment directory under its day.
pub fn read_segment_input_fingerprint(
    journal: &Path,
    day: &str,
    segment_dir: &Path,
) -> Result<String, CatchupError> {
    let mut entries = Vec::new();
    push_raw_input_entries(
        &journal.join("chronicle").join(day),
        segment_dir,
        &mut entries,
    )?;
    Ok(sorted_input_digest(entries))
}

fn push_raw_input_entries(
    day_dir: &Path,
    segment_dir: &Path,
    entries: &mut Vec<(String, String)>,
) -> Result<(), CatchupError> {
    // Use the visible transcript, not attempts, lock files, or original
    // expiry. A recovered utterance must invalidate the old day exactly once.
    if let Some(g) = solstone_core_segment::glow::load(segment_dir)
        && (g.has_written_content()
            || g.voice_runs().iter().any(|r| {
                r[0].recording
                    || (r.len() > 1
                        && solstone_core_segment::glow::runs::accepted(segment_dir, r)
                            == Some(true))
            }))
        && let Some(lines) = solstone_core_segment::glow::lines(segment_dir)
    {
        let mut digest = Sha256::new();
        for line in lines {
            digest.update(line.at_ms.to_le_bytes());
            digest.update(line.channel.as_bytes());
            digest.update((line.text.len() as u64).to_le_bytes());
            digest.update(line.text.as_bytes());
        }
        let relative = segment_dir
            .strip_prefix(day_dir)
            .ok()
            .and_then(Path::to_str)
            .ok_or_else(|| CatchupError::State("invalid segment".into()))?;
        entries.push((
            format!("{}/glow.json", relative.replace('\\', "/")),
            hex_digest(digest.finalize()),
        ));
    }
    for entry in read_dir(segment_dir)? {
        let entry = entry.map_err(|source| CatchupError::Io {
            path: segment_dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            return Err(CatchupError::State(format!(
                "non-UTF-8 input name under {}",
                segment_dir.display()
            )));
        };
        if solstone_core_format::content::segment_items::parse_raw_attachment_name(&name).is_some()
        {
            continue;
        }
        let marker = if is_raw_hashed(&name) && !is_processing_projection(&path) {
            sha256_file(&path)?
        } else if is_sized_media(&path) {
            format!("size:{}", metadata(&path)?.len())
        } else {
            continue;
        };
        let relative = path
            .strip_prefix(day_dir)
            .map_err(|_| {
                CatchupError::State(format!("segment path escaped day: {}", path.display()))
            })?
            .to_str()
            .ok_or_else(|| {
                CatchupError::State(format!(
                    "non-UTF-8 relative path under {}",
                    day_dir.display()
                ))
            })?
            .replace('\\', "/");
        entries.push((relative, marker));
    }
    // Include published nested email attachment transcripts so post-landing
    // settlement advances the day's raw-input fingerprint (while raw unlink does not).
    for item_path in
        solstone_core_format::content::segment_items::list(segment_dir).map_err(|source| {
            CatchupError::Io {
                path: segment_dir.to_path_buf(),
                source,
            }
        })?
    {
        let relative = item_path
            .strip_prefix(day_dir)
            .map_err(|_| {
                CatchupError::State(format!("segment path escaped day: {}", item_path.display()))
            })?
            .to_str()
            .ok_or_else(|| {
                CatchupError::State(format!(
                    "non-UTF-8 relative path under {}",
                    day_dir.display()
                ))
            })?
            .replace('\\', "/");
        entries.push((relative, sha256_file(&item_path)?));
    }
    Ok(())
}

fn sorted_input_digest(mut entries: Vec<(String, String)>) -> String {
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    hex_digest(Sha256::digest(compact_ascii_entries(&entries).as_bytes()))
}

pub fn eligible_or_fail_open(journal: &Path, day: &str, now: SystemTime) -> bool {
    eligible_since_ask_or_fail_open(journal, day, now, None)
}

/// [`eligible_or_fail_open`], where a backoff whose last attempt began
/// before `asked_at_ms` does not hold the day: the owner asked after it was
/// earned. A backoff earned at or after the ask, or a run still active,
/// holds as before. Attempt times are seconds; the ask's time is milliseconds.
pub fn eligible_since_ask_or_fail_open(
    journal: &Path,
    day: &str,
    now: SystemTime,
    asked_at_ms: Option<i64>,
) -> bool {
    matches!(
        drain_status_since_ask(journal, day, now, asked_at_ms),
        DrainStatus::Ready
    )
}

/// Eligibility and its wake hint must come from the same observation. A
/// read error cannot erase a hold already established for the other kind.
pub fn drain_status_since_ask(
    journal: &Path,
    day: &str,
    now: SystemTime,
    asked_at_ms: Option<i64>,
) -> DrainStatus {
    let entries = match read_entries(journal) {
        Ok(entries) => entries,
        Err(error) => {
            log::warn!("catchup eligibility unavailable for {day}: {error}");
            return DrainStatus::Ready;
        }
    };
    let mut wait = None;
    for kind in [CatchupKind::DailyCatchup, CatchupKind::SegmentRepair] {
        let entry = entries.get(&catchup_state_key(day, kind.as_str()));
        if let Some(ask) = asked_at_ms
            && let Some(entry) = entry
            && !entry.get("active").is_some_and(json_truthy)
            && entry
                .get("last_attempt_at")
                .and_then(Value::as_f64)
                .is_some_and(|seconds| seconds * 1000.0 < ask as f64)
        {
            continue;
        }
        match drain_status(journal, day, kind, now, &entries) {
            Ok(DrainStatus::Ready) => {}
            Ok(DrainStatus::Active) => return DrainStatus::Active,
            Ok(DrainStatus::WaitUntilMs(at)) => wait = wait.max(Some(at)),
            Err(error) => log::warn!("catchup eligibility unavailable for {day}: {error}"),
        }
    }
    wait.map_or(DrainStatus::Ready, DrainStatus::WaitUntilMs)
}

/// Return days with a persisted, expired retry watermark without fingerprint work.
pub fn days_with_expired_retry(
    journal: &Path,
    exclude: &BTreeSet<String>,
    now: SystemTime,
) -> Result<Vec<String>, CatchupError> {
    days_with_expired_retry_for(journal, exclude, now, None)
}

fn days_with_expired_retry_for(
    journal: &Path,
    exclude: &BTreeSet<String>,
    now: SystemTime,
    only_kind: Option<&str>,
) -> Result<Vec<String>, CatchupError> {
    let now = now
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    let mut days = BTreeSet::new();
    for entry in read_entries(journal)?.into_values() {
        let Some(record) = entry.as_object() else {
            continue;
        };
        let Some(day) = record.get("day").and_then(Value::as_str) else {
            continue;
        };
        let kind = record.get("command_kind").and_then(Value::as_str);
        if !matches!(kind, Some(KIND_DAILY_CATCHUP | KIND_SEGMENT_REPAIR))
            || only_kind.is_some_and(|expected| kind != Some(expected))
            || exclude.contains(day)
            || record.get("active").is_some_and(json_truthy)
        {
            continue;
        }
        let Some(retry_at) = record.get("next_retry_at").and_then(Value::as_f64) else {
            continue;
        };
        if retry_at > 0.0 && now >= retry_at {
            days.insert(day.to_owned());
        }
    }
    Ok(days.into_iter().collect())
}

fn read_entries(journal: &Path) -> Result<Map<String, Value>, CatchupError> {
    let path = catchup_state_path(journal);
    // ⛔ Retry bookkeeping, not an authority: attempts, backoff watermarks and
    // timestamps, all re-derivable from the next run. A file we cannot parse
    // must read as empty so the next write REBUILDS it -- erroring here makes
    // `update_catchup_state` bail without writing, so every outcome is dropped
    // silently, backoff never advances, and days re-run forever with nothing
    // recorded. Losing the history costs one early retry per day; keeping the
    // error costs the whole ledger, permanently. The damaged bytes are set
    // aside beside the file, where `journal doctor` names them.
    let value = match read_json_durable::<Value>(ArtifactId::CatchupState, &path) {
        Ok(DurableRead::Present(value)) => value,
        Ok(DurableRead::Absent | DurableRead::SetAside(_) | DurableRead::Unreadable { .. }) => {
            return Ok(Map::new());
        }
        Err(source) => return Err(CatchupError::Io { path, source }),
    };
    strict_catchup_entries(&value)
}

fn json_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(value) => value.as_f64().is_none_or(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(value) => !value.is_empty(),
        Value::Object(value) => !value.is_empty(),
    }
}

fn json_number(value: &Value) -> Result<f64, CatchupError> {
    value
        .as_f64()
        .ok_or_else(|| CatchupError::State("next_retry_at is not numeric".to_owned()))
}

fn is_raw_hashed(name: &str) -> bool {
    RAW_HASHED_NAMES.contains(&name)
        || RAW_HASHED_SUFFIXES
            .iter()
            .any(|suffix| name.ends_with(suffix))
        || (name.starts_with("monitor_")
            && (name.ends_with("_diff.json") || name.ends_with("_diff_box.json")))
}

/// Distinguish a server-authored media analysis sidecar from a legacy raw
/// JSONL input that happens to use the same filename.
///
/// A processing record alone is not authority to exclude content from the
/// raw-input fingerprint. The record must name the canonical schema and a
/// handler whose same-stem media sibling has the exact recorded input size.
/// Any unreadable or incomplete evidence remains fingerprinted as raw.
fn is_processing_projection(path: &Path) -> bool {
    if path.extension().and_then(|value| value.to_str()) != Some("jsonl")
        || !fs::symlink_metadata(path)
            .map(|metadata| metadata.file_type().is_file())
            .unwrap_or(false)
    {
        return false;
    }
    let Some(record) = read_processing_record_header(path) else {
        return false;
    };
    if record.get("schema").and_then(Value::as_str) != Some(vocab::SCHEMA) {
        return false;
    }
    let Some(handler) = record.get("handler").and_then(Value::as_str) else {
        return false;
    };
    if !matches!(
        record.get("state").and_then(Value::as_str),
        Some(vocab::STATE_ANALYZED | vocab::STATE_EMPTY | vocab::STATE_FAILED)
    ) {
        return false;
    }
    let Some(input_size) = record.get("input_size").and_then(Value::as_u64) else {
        return false;
    };
    let Some(stem) = path.file_stem() else {
        return false;
    };
    let Some(parent) = path.parent() else {
        return false;
    };
    let Ok(siblings) = fs::read_dir(parent) else {
        return false;
    };
    siblings.filter_map(Result::ok).any(|entry| {
        let sibling = entry.path();
        if sibling == path
            || sibling.file_stem() != Some(stem)
            || !entry
                .file_type()
                .map(|file_type| file_type.is_file())
                .unwrap_or(false)
        {
            return false;
        }
        let Some(extension) = sibling.extension().and_then(|value| value.to_str()) else {
            return false;
        };
        expected_handler(extension) == Some(handler)
            && entry
                .metadata()
                .map(|metadata| metadata.len() == input_size)
                .unwrap_or(false)
    })
}

fn is_sized_media(path: &Path) -> bool {
    let raw_ext = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let dotted = format!(".{raw_ext}");
    MEDIA_EXTENSIONS.contains(&dotted.as_str())
        || PDF_EXTENSIONS.contains(&dotted.as_str())
        || solstone_core_doc_extract::is_supported_extension(&raw_ext)
}

fn compact_ascii_entries(entries: &[(String, String)]) -> String {
    let body = entries
        .iter()
        .map(|(path, marker)| format!("[{},{}]", quote_ascii(path), quote_ascii(marker)))
        .collect::<Vec<_>>()
        .join(",");
    format!("[{body}]")
}

fn quote_ascii(value: &str) -> String {
    let mut result = String::with_capacity(value.len() + 2);
    result.push('"');
    for character in value.chars() {
        match character {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\u{08}' => result.push_str("\\b"),
            '\u{0c}' => result.push_str("\\f"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            character if character <= '\u{1f}' => {
                use std::fmt::Write;
                write!(&mut result, "\\u{:04x}", character as u32).expect("String write");
            }
            character if character.is_ascii() => result.push(character),
            character => {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    use std::fmt::Write;
                    write!(&mut result, "\\u{unit:04x}").expect("String write");
                }
            }
        }
    }
    result.push('"');
    result
}

fn sha256_file(path: &Path) -> Result<String, CatchupError> {
    let bytes = fs::read(path).map_err(|source| CatchupError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(hex_digest(Sha256::digest(&bytes)))
}

fn hex_digest(bytes: impl AsRef<[u8]>) -> String {
    bytes
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn read_dir(path: &Path) -> Result<fs::ReadDir, CatchupError> {
    fs::read_dir(path).map_err(|source| CatchupError::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn metadata(path: &Path) -> Result<fs::Metadata, CatchupError> {
    fs::metadata(path).map_err(|source| CatchupError::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, UNIX_EPOCH};

    use sha2::{Digest, Sha256};

    use super::*;

    static NEXT_PATH: AtomicUsize = AtomicUsize::new(0);

    struct Bed {
        root: PathBuf,
    }

    impl Bed {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "solstone-catchup-{name}-{}",
                NEXT_PATH.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).expect("temporary journal");
            Self { root }
        }

        fn write(&self, relative: impl AsRef<Path>, contents: impl AsRef<[u8]>) {
            let path = self.root.join(relative);
            fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
            fs::write(path, contents).expect("write fixture");
        }

        fn segment_file(&self, day: &str, segment: &str, name: &str, contents: &[u8]) {
            self.write(
                Path::new("chronicle").join(day).join(segment).join(name),
                contents,
            );
        }

        fn updated_day(&self, day: &str) {
            self.write(
                Path::new("chronicle")
                    .join(day)
                    .join("health/stream.updated"),
                br#"{"version":1,"generation":1,"fingerprint":null}"#,
            );
        }
    }

    impl Drop for Bed {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn a_backoff_earned_before_an_ask_does_not_hold_and_one_earned_after_does() {
        let bed = Bed::new("ask-backoff");
        let day = "20260101";
        // The last attempt began at 1000 s and backs off for a day.
        bed.write(
            "health/catchup-state.json",
            state_entry(
                day,
                CatchupKind::DailyCatchup,
                r#"{"day":"20260101","command_kind":"daily_catchup","last_attempt_at":1000,"next_retry_at":90000,"fingerprint":"older","reason_code":"daily_failed"}"#,
            ),
        );
        bed.segment_file(day, "120000_60", "audio.jsonl", b"{}\n");
        let fingerprint = read_raw_input_fingerprint(&bed.root, day).unwrap();
        let state = fs::read_to_string(bed.root.join("health/catchup-state.json")).unwrap();
        bed.write(
            "health/catchup-state.json",
            state.replace("\"older\"", &format!("\"{fingerprint}\"")),
        );
        let now = UNIX_EPOCH + Duration::from_secs(2000);
        assert!(!eligible_or_fail_open(&bed.root, day, now));
        assert!(!eligible_since_ask_or_fail_open(&bed.root, day, now, None));
        // Asked after the attempt began: seconds compared with milliseconds.
        assert!(eligible_since_ask_or_fail_open(
            &bed.root,
            day,
            now,
            Some(1_000_001)
        ));
        // Asked before, or at, the attempt that earned the backoff.
        assert!(!eligible_since_ask_or_fail_open(
            &bed.root,
            day,
            now,
            Some(999_999)
        ));
        assert!(!eligible_since_ask_or_fail_open(
            &bed.root,
            day,
            now,
            Some(1_000_000)
        ));
    }

    fn state_entry(day: &str, kind: CatchupKind, entry: &str) -> String {
        format!(
            r#"{{"version":1,"entries":{{"{day}:{}":{entry}}}}}"#,
            kind.as_str()
        )
    }

    fn digest(bytes: &[u8]) -> String {
        hex_digest(Sha256::digest(bytes))
    }

    fn empty_fingerprint() -> String {
        digest(b"[]")
    }

    fn daily_marker(generation: u64, fingerprint: &str) -> String {
        json!({
            "version": 1,
            "generation": generation,
            "fingerprint": fingerprint,
        })
        .to_string()
    }

    fn daily_outcome(ended_at: f64, exit_code: i32) -> DailyCatchupOutcome {
        DailyCatchupOutcome {
            success: exit_code == 0,
            timed_out: false,
            timeout_seconds: None,
            ended_at,
            exit_code,
            exit_status: if exit_code == 0 {
                "ok".to_owned()
            } else {
                "error".to_owned()
            },
        }
    }

    /// Yesterday in the fixture journal's owner zone: a closed day inside the
    /// contract re-owe window, where a changed contract must make it owed again.
    /// A fixed date ages out of that window, and older days keep their result.
    fn closed_day_inside_reowe_window(journal: &Path) -> String {
        let today = solstone_core_time::parse_day(&crate::daily_coverage::local_day(
            journal,
            jiff::Timestamp::now(),
        ))
        .unwrap();
        solstone_core_time::day_key(today - jiff::Span::new().days(1))
    }

    fn accepted_embedded_daily(bed: &Bed, day: &str) -> (PathBuf, PathBuf, String) {
        use solstone_core_journal_io::{
            AcceptedDailyResult, DailyUnitRecord, DailyUnitStatus, save_daily_unit_record,
        };
        let talent = bed.root.join("embedded/talent");
        let apps = bed.root.join("embedded/apps");
        fs::create_dir_all(&talent).unwrap();
        fs::create_dir_all(&apps).unwrap();
        bed.write(
            "embedded/apps/entities/talent/entity_suggest.md",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":57,\"multi_facet\":true,\"hook\":{\"pre\":\"entities:entity_suggest\",\"post\":\"entities:entity_suggest\"}\n}\nPropose durable facts.",
        );
        // The daily unit is facet-scoped: one declared facet, active on the day.
        bed.write("facets/work/facet.json", r#"{"title":"Work"}"#);
        bed.write(
            format!("chronicle/{day}/120000_60/talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        );
        bed.write(
            format!("chronicle/{day}/talents/flow.md"),
            "Meeting at ten.",
        );
        let coverage =
            crate::daily_coverage::read_daily_coverage_with_roots(&bed.root, day, &talent, &apps)
                .unwrap();
        assert_eq!(coverage.units.len(), 1);
        let unit = &coverage.units[0];
        let mut record = DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = DailyUnitStatus::CommittedNoOutput;
        record.accepted = Some(AcceptedDailyResult {
            evidence_revision: unit.evidence_revision.clone(),
            contract_digest: unit.contract_digest.clone(),
            status: DailyUnitStatus::CommittedNoOutput,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(
                json!({"response":"{\"events\":[]}","output":"{\"events\":[]}"}),
            ),
            receipts: Vec::new(),
            committed_at_ms: 1,
        });
        save_daily_unit_record(&bed.root, &record).unwrap();
        assert!(
            crate::daily_coverage::read_daily_coverage_with_roots(&bed.root, day, &talent, &apps)
                .unwrap()
                .state
                .is_current()
        );
        let fingerprint = read_raw_input_fingerprint(&bed.root, day).unwrap();
        bed.write(
            format!("chronicle/{day}/health/stream.updated"),
            br#"{"version":1,"generation":2,"fingerprint":null}"#,
        );
        bed.write(
            format!("chronicle/{day}/health/daily.updated"),
            daily_marker(2, &fingerprint),
        );
        (talent, apps, fingerprint)
    }

    #[test]
    fn embedded_daily_outcome_uses_current_declared_payload_instead_of_desktop_roots() {
        for case in [
            "current",
            "missing-root",
            "changed-contract",
            "missing-marker",
            "changed-marker",
            "changed-raw",
        ] {
            let bed = Bed::new(&format!("embedded-outcome-{case}"));
            let day = closed_day_inside_reowe_window(&bed.root);
            let day = day.as_str();
            let (talent, apps, fingerprint) = accepted_embedded_daily(&bed, day);
            record_daily_catchup_attempt(&bed.root, day, "embedded", 10.0, 2, &fingerprint);
            match case {
                "missing-root" => fs::remove_dir_all(&apps).unwrap(),
                "changed-contract" => {
                    let path = apps.join("entities/talent/entity_suggest.md");
                    let prompt = fs::read_to_string(&path).unwrap();
                    fs::write(
                        path,
                        prompt.replace("Propose durable facts.", "A changed instruction."),
                    )
                    .unwrap();
                }
                "changed-marker" => bed.write(
                    format!("chronicle/{day}/health/daily.updated"),
                    daily_marker(3, &fingerprint),
                ),
                "missing-marker" => fs::remove_file(
                    bed.root
                        .join(format!("chronicle/{day}/health/daily.updated")),
                )
                .unwrap(),
                "changed-raw" => bed.segment_file(day, "120000_1", "audio.json", b"new raw input"),
                _ => {}
            }
            if case == "changed-contract" {
                let coverage = crate::daily_coverage::read_daily_coverage_with_roots(
                    &bed.root, day, &talent, &apps,
                )
                .unwrap();
                assert_eq!(coverage.units.len(), 1);
                assert!(!coverage.state.is_current());
            }
            assert!(
                record_daily_catchup_outcome_with_roots(
                    &bed.root,
                    day,
                    "embedded",
                    2,
                    &fingerprint,
                    daily_outcome(20.0, 0),
                    Some((&talent, &apps))
                )
                .unwrap()
            );
            let state = read_catchup_state(&bed.root);
            let entry = &state["entries"][catchup_state_key(day, KIND_DAILY_CATCHUP)];
            assert_eq!(
                entry["last_outcome"] == "completed",
                case == "current",
                "{case}: {entry}"
            );
        }
    }

    #[test]
    fn embedded_startup_recovers_only_proven_inactive_zero_exit_errors() {
        for case in [
            "current",
            "missing-root",
            "wrong-root",
            "missing-marker",
            "changed-marker",
            "changed-raw",
            "nonzero-exit",
            "cancelled",
        ] {
            let bed = Bed::new(&format!("embedded-stale-{case}"));
            let day = closed_day_inside_reowe_window(&bed.root);
            let day = day.as_str();
            let (talent, mut apps, fingerprint) = accepted_embedded_daily(&bed, day);
            record_daily_catchup_attempt(&bed.root, day, "embedded", 10.0, 2, &fingerprint);
            // The desktop reader cannot certify this distinct embedded contract.
            assert!(
                !crate::daily_coverage::read_daily_coverage(&bed.root, day)
                    .unwrap()
                    .state
                    .is_current()
            );
            record_daily_catchup_outcome(
                &bed.root,
                day,
                "embedded",
                2,
                &fingerprint,
                daily_outcome(20.0, if case == "nonzero-exit" { 1 } else { 0 }),
            )
            .unwrap();
            assert_eq!(
                read_catchup_state(&bed.root)["entries"]
                    [catchup_state_key(day, KIND_DAILY_CATCHUP)]["last_outcome"],
                "error"
            );
            match case {
                "missing-root" => fs::remove_dir_all(&apps).unwrap(),
                "wrong-root" => {
                    let other = bed.root.join("other/apps");
                    let prompt =
                        fs::read_to_string(apps.join("entities/talent/entity_suggest.md")).unwrap();
                    bed.write(
                        "other/apps/entities/talent/entity_suggest.md",
                        prompt.replace(
                            "Propose durable facts.",
                            "A different declared daily contract.",
                        ),
                    );
                    apps = other;
                }
                "changed-marker" => bed.write(
                    format!("chronicle/{day}/health/daily.updated"),
                    daily_marker(3, &fingerprint),
                ),
                "missing-marker" => fs::remove_file(
                    bed.root
                        .join(format!("chronicle/{day}/health/daily.updated")),
                )
                .unwrap(),
                "changed-raw" => bed.segment_file(day, "120000_1", "audio.json", b"new raw input"),
                _ => {}
            }
            if case == "wrong-root" {
                let coverage = crate::daily_coverage::read_daily_coverage_with_roots(
                    &bed.root, day, &talent, &apps,
                )
                .unwrap();
                assert_eq!(coverage.units.len(), 1);
                assert!(!coverage.state.is_current());
            }
            let before = fs::read(catchup_state_path(&bed.root)).unwrap();
            let checkpoint = || {
                if case == "cancelled" {
                    Err("cancelled".to_owned())
                } else {
                    Ok(())
                }
            };
            let result = reconcile_stale_catchup_attempts_with_roots_checked(
                &bed.root,
                UNIX_EPOCH + Duration::from_secs(30),
                &checkpoint,
                Some((&talent, &apps)),
            );
            if case == "cancelled" {
                assert!(result.is_err());
            } else {
                result.unwrap();
            }
            if case == "current" {
                let state = read_catchup_state(&bed.root);
                let entry = &state["entries"][catchup_state_key(day, KIND_DAILY_CATCHUP)];
                assert_eq!(entry["last_outcome"], "completed");
                assert_eq!(entry["attempts"], 0);
                assert_eq!(entry["next_retry_at"], 0);
                assert!(entry["active"].is_null());
            } else {
                assert_eq!(
                    fs::read(catchup_state_path(&bed.root)).unwrap(),
                    before,
                    "{case}"
                );
            }
        }
    }

    #[test]
    fn daily_catchup_attempt_records_admitted_generation_and_active_reference() {
        let bed = Bed::new("daily-attempt");
        record_daily_catchup_attempt(
            &bed.root,
            "20260101",
            "supervisor-catchup-20260101",
            10.0,
            7,
            "fp",
        );

        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["command_kind"], KIND_DAILY_CATCHUP);
        assert_eq!(daily["attempts"], 1);
        assert_eq!(daily["fingerprint"], "fp");
        assert_eq!(daily["admitted_generation"], 7);
        assert_eq!(
            daily["active"],
            json!({"ref": "supervisor-catchup-20260101", "started_at": 10.0})
        );
    }

    #[test]
    fn marker_capability_is_not_platform_gated() {
        // Regression for the Windows catchup gap: health-marker reads and the
        // catchup-state file are plain std::fs + JSON on every platform this
        // product ships, so this capability must not refuse on any target.
        assert!(catchup_marker_capability().is_ok());
    }

    #[test]
    fn capability_refusal_precedes_daily_catchup_admission_state() {
        let bed = Bed::new("admission-capability");
        bed.write(
            "health/catchup-state.json",
            br#"{"version":1,"entries":{"20260101:daily-catchup":{"sentinel":"keep"}}}"#,
        );
        let state_path = catchup_state_path(&bed.root);
        let before = fs::read(&state_path).expect("seeded catchup state");

        let result =
            admit_daily_catchup_with_capability(&bed.root, "20260101", "catchup", 10.0, || {
                Err(CatchupError::CapabilityUnavailable)
            });

        assert!(matches!(result, Err(CatchupError::CapabilityUnavailable)));
        assert_eq!(fs::read(state_path).expect("catchup state"), before);
    }

    #[test]
    fn capability_refusal_precedes_daily_catchup_outcome_state() {
        let bed = Bed::new("outcome-capability");
        bed.write(
            "health/catchup-state.json",
            br#"{"version":1,"entries":{"20260101:daily-catchup":{"sentinel":"keep"}}}"#,
        );
        let state_path = catchup_state_path(&bed.root);
        let before = fs::read(&state_path).expect("seeded catchup state");

        let result = record_daily_catchup_outcome_with_capability(
            &bed.root,
            "20260101",
            "catchup",
            1,
            "fingerprint",
            daily_outcome(20.0, 0),
            || Err(CatchupError::CapabilityUnavailable),
        );

        assert!(matches!(result, Err(CatchupError::CapabilityUnavailable)));
        assert_eq!(fs::read(state_path).expect("catchup state"), before);
    }

    #[test]
    fn capability_refusal_precedes_stale_catchup_reconciliation_state() {
        let bed = Bed::new("reconcile-capability");
        bed.write(
            "health/catchup-state.json",
            br#"{"version":1,"entries":{"20260101:daily-catchup":{"sentinel":"keep"}}}"#,
        );
        let state_path = catchup_state_path(&bed.root);
        let before = fs::read(&state_path).expect("seeded catchup state");

        let result =
            reconcile_stale_catchup_attempts_with_capability(&bed.root, UNIX_EPOCH, || {
                Err(CatchupError::CapabilityUnavailable)
            });

        assert!(matches!(result, Err(CatchupError::CapabilityUnavailable)));
        assert_eq!(fs::read(state_path).expect("catchup state"), before);
    }

    #[test]
    fn completed_daily_catchup_settles_preexisting_inactive_segment_repair() {
        for reconcile in [false, true] {
            let bed = Bed::new("daily-settles-repair");
            crate::daily_coverage::configure_no_daily_work(&bed.root);
            let day = "20260101";
            let fingerprint = empty_fingerprint();
            record_segment_repair_attempt(&bed.root, day, 1.0);
            record_segment_repair_outcome(
                &bed.root,
                day,
                SegmentRepairOutcome {
                    success: false,
                    timed_out: false,
                    timeout_seconds: None,
                    ended_at: 5.0,
                    cleared: Some(32),
                    remaining: Some(2),
                },
            );
            record_daily_catchup_attempt(&bed.root, day, "catchup", 10.0, 2, &fingerprint);
            bed.write(
                "chronicle/20260101/health/daily.updated",
                daily_marker(2, &fingerprint),
            );
            if reconcile {
                reconcile_stale_catchup_attempts(&bed.root, UNIX_EPOCH + Duration::from_secs(20))
                    .unwrap();
            } else {
                assert!(
                    record_daily_catchup_outcome(
                        &bed.root,
                        day,
                        "catchup",
                        2,
                        &fingerprint,
                        daily_outcome(20.0, 0),
                    )
                    .unwrap()
                );
            }
            let state = read_catchup_state(&bed.root);
            let entries = catchup_entries(&state).unwrap();
            assert_eq!(
                entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)]["last_outcome"],
                "completed"
            );
            assert!(!entries.contains_key(&catchup_state_key(day, KIND_SEGMENT_REPAIR)));
            assert!(
                !entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)]
                    .as_object()
                    .unwrap()
                    .contains_key(SEGMENT_REPAIR_AT_ADMISSION)
            );
        }
    }

    #[test]
    fn completed_daily_catchup_supersedes_inactive_repair_with_older_fingerprint() {
        for reconcile in [false, true] {
            for mutate_after_admission in [false, true] {
                let bed = Bed::new(&format!(
                    "daily-supersedes-older-{reconcile}-{mutate_after_admission}"
                ));
                let day = "20260101";
                record_segment_repair_attempt(&bed.root, day, 1.0);
                record_segment_repair_outcome(
                    &bed.root,
                    day,
                    SegmentRepairOutcome {
                        success: false,
                        timed_out: false,
                        timeout_seconds: None,
                        ended_at: 5.0,
                        cleared: Some(32),
                        remaining: Some(2),
                    },
                );
                bed.segment_file(day, "120000_1", "audio.json", b"chronicle-input-b");
                let fingerprint_b = read_raw_input_fingerprint(&bed.root, day).unwrap();
                let admitted = admit_daily_catchup(&bed.root, day, "catchup", 10.0).unwrap();
                assert_eq!(admitted.fingerprint, fingerprint_b);

                let repair_key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
                let daily_key = catchup_state_key(day, KIND_DAILY_CATCHUP);
                let initial_repair = read_catchup_state(&bed.root)["entries"][&repair_key].clone();
                assert_eq!(
                    read_catchup_state(&bed.root)["entries"][&daily_key]
                        [SEGMENT_REPAIR_AT_ADMISSION],
                    initial_repair,
                    "admission snapshot must capture inactive repair A even though fingerprint is older than B"
                );

                if mutate_after_admission {
                    update_catchup_state(&bed.root, false, |entries| {
                        entries
                            .get_mut(&repair_key)
                            .unwrap()
                            .as_object_mut()
                            .unwrap()
                            .insert(
                                "fingerprint".to_owned(),
                                json!("post-admission-fingerprint"),
                            );
                        true
                    });
                }
                let expected_repair = read_catchup_state(&bed.root)["entries"][&repair_key].clone();

                crate::daily_coverage::configure_no_daily_work(&bed.root);
                bed.write(
                    "chronicle/20260101/health/daily.updated",
                    daily_marker(admitted.generation, &fingerprint_b),
                );
                if reconcile {
                    reconcile_stale_catchup_attempts(
                        &bed.root,
                        UNIX_EPOCH + Duration::from_secs(20),
                    )
                    .unwrap();
                } else {
                    assert!(
                        record_daily_catchup_outcome(
                            &bed.root,
                            day,
                            "catchup",
                            admitted.generation,
                            &fingerprint_b,
                            daily_outcome(20.0, 0),
                        )
                        .unwrap()
                    );
                }
                let state = read_catchup_state(&bed.root);
                let entries = catchup_entries(&state).unwrap();
                assert_eq!(
                    entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)]["last_outcome"],
                    "completed"
                );
                if mutate_after_admission {
                    assert_eq!(
                        entries[&repair_key], expected_repair,
                        "mutated repair must be preserved"
                    );
                } else {
                    assert!(
                        !entries.contains_key(&repair_key),
                        "older inactive repair must be settled and removed by proven daily catchup"
                    );
                }
                assert!(
                    !entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)]
                        .as_object()
                        .unwrap()
                        .contains_key(SEGMENT_REPAIR_AT_ADMISSION)
                );
            }
        }
    }

    #[test]
    fn daily_catchup_completion_preserves_repair_mutated_after_admission() {
        for reconcile in [false, true] {
            for mutation in ["fingerprint", "active", "attempt-data", "unknown-sentinel"] {
                let bed = Bed::new(&format!("preserve-mutated-{mutation}-{reconcile}"));
                let day = "20260101";
                record_segment_repair_attempt(&bed.root, day, 1.0);
                record_segment_repair_outcome(
                    &bed.root,
                    day,
                    SegmentRepairOutcome {
                        success: false,
                        timed_out: false,
                        timeout_seconds: None,
                        ended_at: 5.0,
                        cleared: Some(32),
                        remaining: Some(2),
                    },
                );
                bed.segment_file(day, "120000_1", "audio.json", b"chronicle-input-b");
                let fingerprint_b = read_raw_input_fingerprint(&bed.root, day).unwrap();
                let admitted = admit_daily_catchup(&bed.root, day, "catchup", 10.0).unwrap();
                assert_eq!(admitted.fingerprint, fingerprint_b);

                let repair_key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
                update_catchup_state(&bed.root, false, |entries| {
                    let repair = entries
                        .get_mut(&repair_key)
                        .unwrap()
                        .as_object_mut()
                        .unwrap();
                    match mutation {
                        "fingerprint" => {
                            repair.insert(
                                "fingerprint".to_owned(),
                                json!("post-admission-fingerprint"),
                            );
                        }
                        "active" => {
                            repair.insert(
                                "active".to_owned(),
                                json!({"ref": "overlapping-repair", "started_at": 15.0}),
                            );
                        }
                        "attempt-data" => {
                            repair.insert("attempts".to_owned(), json!(2));
                            repair.insert("last_outcome".to_owned(), json!("progressing"));
                            repair.insert("cleared".to_owned(), json!(10));
                            repair.insert("remaining".to_owned(), json!(1));
                            repair.insert("next_retry_at".to_owned(), json!(605.0));
                            repair.insert("exit_reason".to_owned(), json!("wall_clock_exceeded"));
                        }
                        "unknown-sentinel" => {
                            repair.insert("sentinel".to_owned(), json!("keep"));
                        }
                        _ => unreachable!(),
                    }
                    true
                });
                let expected_repair = read_catchup_state(&bed.root)["entries"][&repair_key].clone();

                crate::daily_coverage::configure_no_daily_work(&bed.root);
                bed.write(
                    "chronicle/20260101/health/daily.updated",
                    daily_marker(admitted.generation, &fingerprint_b),
                );
                if reconcile {
                    reconcile_stale_catchup_attempts(
                        &bed.root,
                        UNIX_EPOCH + Duration::from_secs(20),
                    )
                    .unwrap();
                } else {
                    assert!(
                        record_daily_catchup_outcome(
                            &bed.root,
                            day,
                            "catchup",
                            admitted.generation,
                            &fingerprint_b,
                            daily_outcome(20.0, 0),
                        )
                        .unwrap()
                    );
                }
                let state = read_catchup_state(&bed.root);
                let entries = catchup_entries(&state).unwrap();
                assert_eq!(
                    entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)]["last_outcome"],
                    "completed"
                );
                if reconcile && mutation == "active" {
                    assert!(
                        entries.contains_key(&repair_key),
                        "active repair must not be settled/removed by daily catchup completion"
                    );
                    assert!(
                        entries[&repair_key]["active"].is_null(),
                        "stale active repair was reconciled to inactive"
                    );
                } else {
                    assert_eq!(
                        entries[&repair_key], expected_repair,
                        "mutated repair must be preserved for case {mutation} (reconcile: {reconcile})"
                    );
                }
            }
        }
    }

    #[test]
    fn daily_catchup_completion_preserves_repair_active_or_created_after_admission() {
        for reconcile in [false, true] {
            for case in ["active-at-admission", "created-after-admission"] {
                let bed = Bed::new(&format!("preserve-timing-{case}-{reconcile}"));
                let day = "20260101";
                if case == "active-at-admission" {
                    record_segment_repair_attempt(&bed.root, day, 1.0);
                }
                bed.segment_file(day, "120000_1", "audio.json", b"chronicle-input-b");
                let fingerprint_b = read_raw_input_fingerprint(&bed.root, day).unwrap();
                let admitted = admit_daily_catchup(&bed.root, day, "catchup", 10.0).unwrap();

                let daily_key = catchup_state_key(day, KIND_DAILY_CATCHUP);
                if case == "active-at-admission" {
                    assert_eq!(
                        read_catchup_state(&bed.root)["entries"][&daily_key]
                            [SEGMENT_REPAIR_AT_ADMISSION],
                        Value::Null,
                        "active repair must not be captured at admission"
                    );
                }

                if case == "created-after-admission" {
                    record_segment_repair_attempt(&bed.root, day, 12.0);
                    record_segment_repair_outcome(
                        &bed.root,
                        day,
                        SegmentRepairOutcome {
                            success: false,
                            timed_out: false,
                            timeout_seconds: None,
                            ended_at: 15.0,
                            cleared: Some(10),
                            remaining: Some(1),
                        },
                    );
                }
                let repair_key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
                let expected_repair = read_catchup_state(&bed.root)["entries"][&repair_key].clone();
                assert!(expected_repair.is_object());

                crate::daily_coverage::configure_no_daily_work(&bed.root);
                bed.write(
                    "chronicle/20260101/health/daily.updated",
                    daily_marker(admitted.generation, &fingerprint_b),
                );
                if reconcile {
                    reconcile_stale_catchup_attempts(
                        &bed.root,
                        UNIX_EPOCH + Duration::from_secs(20),
                    )
                    .unwrap();
                } else {
                    assert!(
                        record_daily_catchup_outcome(
                            &bed.root,
                            day,
                            "catchup",
                            admitted.generation,
                            &fingerprint_b,
                            daily_outcome(20.0, 0),
                        )
                        .unwrap()
                    );
                }
                let state = read_catchup_state(&bed.root);
                let entries = catchup_entries(&state).unwrap();
                assert_eq!(
                    entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)]["last_outcome"],
                    "completed"
                );
                if reconcile && case == "active-at-admission" {
                    assert!(
                        entries.contains_key(&repair_key),
                        "active repair must not be settled/removed by daily catchup completion"
                    );
                    assert!(
                        entries[&repair_key]["active"].is_null(),
                        "stale active repair was reconciled to inactive"
                    );
                } else {
                    assert_eq!(
                        entries[&repair_key], expected_repair,
                        "case {case} must be preserved (reconcile: {reconcile})"
                    );
                }
            }
        }
    }

    #[test]
    fn daily_catchup_non_completion_preserves_admitted_inactive_repair() {
        let cases = [
            (
                "superseded-stream",
                false,
                "superseded",
                Some("stream_advanced"),
            ),
            (
                "superseded-stream",
                true,
                "superseded",
                Some("stream_advanced"),
            ),
            (
                "superseded-fingerprint",
                false,
                "superseded",
                Some("fingerprint_changed"),
            ),
            (
                "superseded-fingerprint",
                true,
                "superseded",
                Some("fingerprint_changed"),
            ),
            (
                "terminal-timeout",
                false,
                "timeout",
                Some("wall_clock_exceeded"),
            ),
            (
                "terminal-failed",
                false,
                "error",
                Some("daily_catchup_failed"),
            ),
            (
                "terminal-progressing",
                false,
                "progressing",
                Some("daily_catchup_failed"),
            ),
            (
                "reconcile-interrupted-no-marker-no-coverage",
                true,
                "interrupted",
                Some("interrupted"),
            ),
            (
                "reconcile-interrupted-coverage-no-marker",
                true,
                "interrupted",
                Some("interrupted"),
            ),
            #[cfg(target_os = "linux")]
            (
                "unreadable-fingerprint",
                false,
                "error",
                Some("fingerprint_unreadable"),
            ),
            #[cfg(target_os = "linux")]
            (
                "unreadable-fingerprint",
                true,
                "error",
                Some("fingerprint_unreadable"),
            ),
        ];

        for (case_name, reconcile, expected_outcome, expected_reason) in cases {
            let bed = Bed::new(&format!("non-completion-{case_name}-{reconcile}"));
            let day = "20260101";
            record_segment_repair_attempt(&bed.root, day, 1.0);
            record_segment_repair_outcome(
                &bed.root,
                day,
                SegmentRepairOutcome {
                    success: false,
                    timed_out: false,
                    timeout_seconds: None,
                    ended_at: 5.0,
                    cleared: Some(32),
                    remaining: Some(2),
                },
            );
            bed.segment_file(day, "120000_1", "audio.json", b"chronicle-input-b");
            let fingerprint_b = read_raw_input_fingerprint(&bed.root, day).unwrap();
            let admitted = admit_daily_catchup(&bed.root, day, "catchup", 10.0).unwrap();
            let repair_key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
            let daily_key = catchup_state_key(day, KIND_DAILY_CATCHUP);

            let state_before = read_catchup_state(&bed.root);
            let entries_before = catchup_entries(&state_before).unwrap();
            let before_repair = entries_before[&repair_key].clone();
            assert_eq!(
                entries_before[&daily_key][SEGMENT_REPAIR_AT_ADMISSION], before_repair,
                "case {case_name}: admitted snapshot must retain initial repair"
            );

            match case_name {
                "superseded-stream" => {
                    bed.write(
                        "chronicle/20260101/health/stream.updated",
                        br#"{"version":1,"generation":3,"fingerprint":null}"#,
                    );
                }
                "superseded-fingerprint" => {
                    bed.segment_file(day, "120000_2", "audio.json", b"chronicle-input-c");
                }
                "terminal-progressing" => {
                    record_daily_catchup_progress(&bed.root, day, 10, 2);
                }
                "reconcile-interrupted-coverage-no-marker" => {
                    crate::daily_coverage::configure_no_daily_work(&bed.root);
                }
                #[cfg(target_os = "linux")]
                "unreadable-fingerprint" => {
                    use std::ffi::OsString;
                    use std::os::unix::ffi::OsStringExt;
                    let unreadable = bed
                        .root
                        .join(format!("chronicle/{day}/000000_1"))
                        .join(OsString::from_vec(vec![0xff]));
                    fs::create_dir_all(unreadable.parent().unwrap()).unwrap();
                    fs::write(&unreadable, b"raw").unwrap();
                }
                _ => {}
            }

            if reconcile {
                reconcile_stale_catchup_attempts(&bed.root, UNIX_EPOCH + Duration::from_secs(20))
                    .unwrap();
            } else {
                let outcome = match case_name {
                    "terminal-timeout" => DailyCatchupOutcome {
                        success: false,
                        timed_out: true,
                        timeout_seconds: Some(10.0),
                        ended_at: 20.0,
                        exit_code: -1,
                        exit_status: "timeout".to_owned(),
                    },
                    "terminal-failed" | "terminal-progressing" => DailyCatchupOutcome {
                        success: false,
                        timed_out: false,
                        timeout_seconds: None,
                        ended_at: 20.0,
                        exit_code: 1,
                        exit_status: "error".to_owned(),
                    },
                    _ => daily_outcome(20.0, 0),
                };
                record_daily_catchup_outcome(
                    &bed.root,
                    day,
                    "catchup",
                    admitted.generation,
                    &fingerprint_b,
                    outcome,
                )
                .unwrap();
            }

            let state_after = read_catchup_state(&bed.root);
            let entries_after = catchup_entries(&state_after).unwrap();

            // Repair key is byte-identical to pre-consumer A
            assert_eq!(
                entries_after[&repair_key], before_repair,
                "admitted repair must remain intact for case {case_name}"
            );

            // Every other key except daily key is unchanged
            for (k, v) in entries_before {
                if k != &daily_key {
                    assert_eq!(entries_after.get(k), Some(v), "key {k} must not change");
                }
            }
            assert_eq!(
                entries_before.len(),
                entries_after.len(),
                "no extra ledger keys added"
            );

            // Daily key structural assertions
            let daily_after = entries_after[&daily_key].as_object().unwrap();
            assert!(
                !daily_after.contains_key(SEGMENT_REPAIR_AT_ADMISSION),
                "case {case_name}: admission snapshot must be stripped"
            );
            assert_eq!(daily_after["active"], Value::Null);
            assert_eq!(
                daily_after["last_outcome"], expected_outcome,
                "case {case_name}"
            );
            assert_eq!(
                daily_after["reason_code"].as_str(),
                expected_reason,
                "case {case_name}"
            );

            if case_name == "terminal-progressing" {
                assert_eq!(
                    daily_after["daily_progress"],
                    json!({"cleared": 10, "remaining": 2})
                );
                assert_eq!(daily_after["consecutive_non_completion"], json!(0));
                assert_eq!(daily_after["next_retry_at"], json!(620.0));
                assert!(daily_after["entered_backoff_at"].is_null());
                assert!(daily_after["notified_at"].is_null());
            } else if expected_outcome == "superseded" {
                assert_eq!(daily_after["consecutive_non_completion"], json!(0));
                assert_eq!(daily_after["next_retry_at"], json!(0));
                assert!(daily_after["entered_backoff_at"].is_null());
                assert!(daily_after["notified_at"].is_null());
            } else {
                assert_eq!(daily_after["consecutive_non_completion"], json!(1));
                assert_eq!(daily_after["next_retry_at"], json!(620.0));
                assert!(daily_after["entered_backoff_at"].is_null());
                assert!(daily_after["notified_at"].is_null());
            }
        }
    }

    #[test]
    fn completed_daily_catchup_clears_expired_repair_natural_eligibility_and_sentinel_preserves() {
        for with_sentinel in [false, true] {
            let bed = Bed::new(&format!("r6-natural-clearance-{with_sentinel}"));
            let day = "20200101";
            let now = UNIX_EPOCH + Duration::from_secs(601);

            bed.write(
                "chronicle/20200101/health/stream.updated",
                br#"{"version":1,"generation":1,"fingerprint":null}"#,
            );
            record_segment_repair_attempt(&bed.root, day, 1.0);
            record_segment_repair_outcome(
                &bed.root,
                day,
                SegmentRepairOutcome {
                    success: false,
                    timed_out: false,
                    timeout_seconds: None,
                    ended_at: 1.0,
                    cleared: Some(0),
                    remaining: Some(1),
                },
            );

            bed.segment_file(day, "120000_1", "audio.json", b"new-chronicle-input");
            let fingerprint_b = read_raw_input_fingerprint(&bed.root, day).unwrap();

            assert_eq!(
                days_with_expired_retry_for(
                    &bed.root,
                    &BTreeSet::new(),
                    now,
                    Some(KIND_SEGMENT_REPAIR)
                )
                .unwrap(),
                vec![day.to_owned()]
            );

            let admitted =
                admit_daily_catchup(&bed.root, day, "supervisor-catchup-20200101", 601.0).unwrap();
            assert_eq!(admitted.fingerprint, fingerprint_b);

            if with_sentinel {
                let repair_key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
                update_catchup_state(&bed.root, false, |entries| {
                    entries
                        .get_mut(&repair_key)
                        .unwrap()
                        .as_object_mut()
                        .unwrap()
                        .insert("sentinel".to_owned(), json!("keep"));
                    true
                });
            }

            crate::daily_coverage::configure_no_daily_work(&bed.root);
            bed.write(
                "chronicle/20200101/health/daily.updated",
                daily_marker(admitted.generation, &fingerprint_b),
            );
            assert!(
                record_daily_catchup_outcome(
                    &bed.root,
                    day,
                    "supervisor-catchup-20200101",
                    admitted.generation,
                    &fingerprint_b,
                    daily_outcome(620.0, 0),
                )
                .unwrap()
            );

            let state = read_catchup_state(&bed.root);
            let entries = catchup_entries(&state).unwrap();
            let daily = &entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)];
            assert_eq!(daily["last_outcome"], "completed");
            assert!(
                !daily
                    .as_object()
                    .unwrap()
                    .contains_key(SEGMENT_REPAIR_AT_ADMISSION)
            );

            if with_sentinel {
                let repair = &entries[&catchup_state_key(day, KIND_SEGMENT_REPAIR)];
                assert_eq!(repair["sentinel"], "keep");
                assert_eq!(repair["next_retry_at"], 601.0);
            } else {
                assert!(!entries.contains_key(&catchup_state_key(day, KIND_SEGMENT_REPAIR)));
            }

            let next_scan = days_with_expired_retry_for(
                &bed.root,
                &BTreeSet::new(),
                now + Duration::from_secs(60),
                Some(KIND_SEGMENT_REPAIR),
            )
            .unwrap();

            if with_sentinel {
                assert_eq!(
                    next_scan,
                    vec![day.to_owned()],
                    "sentinel repair was preserved, so expired retry is still naturally eligible"
                );
            } else {
                assert!(
                    next_scan.is_empty(),
                    "repair was settled, so day has no remaining natural eligibility"
                );
            }
        }
    }

    #[test]
    fn daily_catchup_preserves_unproven_or_overlapping_repairs() {
        for case in [
            "active-before",
            "overlap-finishes",
            "changed-after",
            "new-after",
            "no-marker",
            "wrong-reference",
            "wrong-generation",
        ] {
            let bed = Bed::new(case);
            let day = "20260101";
            let fingerprint = empty_fingerprint();
            crate::daily_coverage::configure_no_daily_work(&bed.root);
            let failed = SegmentRepairOutcome {
                success: false,
                timed_out: false,
                timeout_seconds: None,
                ended_at: 5.0,
                cleared: Some(32),
                remaining: Some(2),
            };
            if case != "new-after" {
                record_segment_repair_attempt(&bed.root, day, 1.0);
                if !matches!(case, "active-before" | "overlap-finishes") {
                    record_segment_repair_outcome(&bed.root, day, failed);
                }
            }
            record_daily_catchup_attempt(&bed.root, day, "catchup", 10.0, 2, &fingerprint);
            if matches!(case, "changed-after" | "new-after") {
                record_segment_repair_attempt(&bed.root, day, 15.0);
                record_segment_repair_outcome(
                    &bed.root,
                    day,
                    SegmentRepairOutcome {
                        ended_at: 16.0,
                        ..failed
                    },
                );
            } else if case == "overlap-finishes" {
                record_segment_repair_outcome(
                    &bed.root,
                    day,
                    SegmentRepairOutcome {
                        ended_at: 16.0,
                        ..failed
                    },
                );
            }
            let repair_key = catchup_state_key(day, KIND_SEGMENT_REPAIR);
            let before = read_catchup_state(&bed.root)["entries"][&repair_key].clone();
            assert!(before.is_object());
            if case != "no-marker" {
                bed.write(
                    "chronicle/20260101/health/daily.updated",
                    daily_marker(2, &fingerprint),
                );
            }
            let recorded = record_daily_catchup_outcome(
                &bed.root,
                day,
                if case == "wrong-reference" {
                    "old-catchup"
                } else {
                    "catchup"
                },
                if case == "wrong-generation" { 1 } else { 2 },
                &fingerprint,
                daily_outcome(20.0, 0),
            )
            .unwrap();
            assert_eq!(
                recorded,
                !matches!(case, "wrong-reference" | "wrong-generation"),
                "{case}"
            );
            assert_eq!(
                read_catchup_state(&bed.root)["entries"][&repair_key],
                before,
                "{case}"
            );
        }
    }

    #[test]
    fn daily_catchup_completion_uses_generation_proof_over_exit_status() {
        let bed = Bed::new("daily-complete");
        crate::daily_coverage::configure_no_daily_work(&bed.root);
        let fingerprint = empty_fingerprint();
        record_daily_catchup_attempt(&bed.root, "20260101", "catchup", 10.0, 2, &fingerprint);
        bed.write(
            "chronicle/20260101/health/daily.updated",
            daily_marker(2, &fingerprint),
        );
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "catchup",
                2,
                &fingerprint,
                daily_outcome(20.0, 1),
            )
            .unwrap()
        );

        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "completed");
        assert_eq!(daily["attempts"], 0);
        assert_eq!(daily["active"], Value::Null);
        assert_eq!(daily["next_retry_at"], 0);
        assert_eq!(daily["exit_status"], "error");
    }

    #[test]
    fn daily_catchup_zero_generation_requires_versioned_daily_marker() {
        let bed = Bed::new("daily-zero-generation");
        crate::daily_coverage::configure_no_daily_work(&bed.root);
        let fingerprint = empty_fingerprint();
        record_daily_catchup_attempt(&bed.root, "20260101", "catchup", 10.0, 0, &fingerprint);

        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "catchup",
                0,
                &fingerprint,
                daily_outcome(20.0, 1)
            )
            .unwrap()
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "error");
        assert_eq!(daily["consecutive_non_completion"], 1);
        assert_eq!(daily["next_retry_at"], 620.0);

        bed.write(
            "chronicle/20260101/health/daily.updated",
            daily_marker(0, &fingerprint),
        );
        record_daily_catchup_attempt(&bed.root, "20260101", "catchup-2", 25.0, 0, &fingerprint);
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "catchup-2",
                0,
                &fingerprint,
                daily_outcome(30.0, 1)
            )
            .unwrap()
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "completed");
        assert_eq!(daily["attempts"], 0);
        assert_eq!(daily["active"], Value::Null);
    }

    #[test]
    fn daily_catchup_newer_stream_generation_skips_backoff() {
        let bed = Bed::new("daily-superseded");
        let fingerprint = empty_fingerprint();
        record_daily_catchup_attempt(&bed.root, "20260101", "catchup", 10.0, 1, &fingerprint);
        bed.write(
            "chronicle/20260101/health/stream.updated",
            br#"{"version":1,"generation":2,"fingerprint":null}"#,
        );
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "catchup",
                1,
                &fingerprint,
                daily_outcome(20.0, 1)
            )
            .unwrap()
        );

        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "superseded");
        assert_eq!(daily["consecutive_non_completion"], 0);
        assert_eq!(daily["next_retry_at"], 0);
        assert_eq!(daily["active"], Value::Null);
    }

    #[test]
    fn daily_catchup_no_progress_applies_backoff_and_stuck_projection() {
        let bed = Bed::new("daily-backoff");
        let fingerprint = empty_fingerprint();
        record_daily_catchup_attempt(&bed.root, "20260101", "catchup", 10.0, 1, &fingerprint);
        bed.write(
            "chronicle/20260101/health/stream.updated",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "catchup",
                1,
                &fingerprint,
                daily_outcome(20.0, 1)
            )
            .unwrap()
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["consecutive_non_completion"], 1);
        assert_eq!(daily["next_retry_at"], 620.0);
        record_daily_catchup_attempt(&bed.root, "20260101", "catchup-2", 25.0, 1, &fingerprint);
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "catchup-2",
                1,
                &fingerprint,
                daily_outcome(30.0, 1)
            )
            .unwrap()
        );
        record_daily_catchup_attempt(&bed.root, "20260101", "catchup-3", 35.0, 1, &fingerprint);
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "catchup-3",
                1,
                &fingerprint,
                daily_outcome(40.0, 1)
            )
            .unwrap()
        );

        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["consecutive_non_completion"], 3);
        assert_eq!(daily["next_retry_at"], 2440.0);
        assert_eq!(daily["entered_backoff_at"], 40.0);
        assert_eq!(daily["notified_at"], 40.0);
        assert_eq!(daily["active"], Value::Null);
    }

    #[test]
    fn daily_outcome_requires_the_active_reference_and_records_measured_progress() {
        let bed = Bed::new("daily-correlation");
        let fingerprint = empty_fingerprint();
        record_daily_catchup_attempt(&bed.root, "20260101", "right", 10.0, 1, &fingerprint);
        assert!(
            !record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "wrong",
                1,
                &fingerprint,
                daily_outcome(20.0, 1),
            )
            .unwrap()
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        assert_eq!(
            state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)]["active"]["ref"],
            "right"
        );

        record_daily_catchup_progress(&bed.root, "20260101", 2, 1);
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "right",
                1,
                &fingerprint,
                daily_outcome(20.0, 1),
            )
            .unwrap()
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "progressing");
        assert_eq!(daily["consecutive_non_completion"], 0);
        assert_eq!(daily["next_retry_at"], 620.0);

        // Progress is correlated to the primary attempt, not merely to the
        // fingerprint.  A subsequent attempt that reports no progress must
        // take the ordinary retry path.
        record_daily_catchup_attempt(&bed.root, "20260101", "right-2", 21.0, 1, &fingerprint);
        assert!(
            record_daily_catchup_outcome(
                &bed.root,
                "20260101",
                "right-2",
                1,
                &fingerprint,
                daily_outcome(30.0, 1),
            )
            .unwrap()
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["consecutive_non_completion"], 1);
        assert_eq!(daily["next_retry_at"], 630.0);

        // A new dirty generation is a new lifecycle, even when its raw files
        // fingerprint identically.  It must not inherit the old backoff.
        record_daily_catchup_attempt(
            &bed.root,
            "20260101",
            "new-generation",
            31.0,
            2,
            &fingerprint,
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["consecutive_non_completion"], 0);
        assert_eq!(daily["next_retry_at"], 0.0);
    }

    #[test]
    fn manual_and_replaced_daily_writers_cannot_credit_the_active_run() {
        let bed = Bed::new("progress-ownership");
        let day = "20260101";
        record_daily_catchup_attempt(&bed.root, day, "first", 1.0, 1, &empty_fingerprint());
        let old = DailyProgress::observe(&bed.root, day);
        record_daily_catchup_attempt(&bed.root, day, "first", 2.0, 1, &empty_fingerprint());
        old.record(&bed.root, day, 3, 1);
        DailyProgress::for_dispatch(&bed.root, day).record(&bed.root, day, 3, 1);
        let entries = read_entries(&bed.root).unwrap();
        assert!(entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)]["daily_progress"].is_null());
    }

    #[test]
    fn interrupted_progress_does_not_double_the_retry_wait() {
        let bed = Bed::new("interrupted-progress");
        crate::daily_coverage::configure_no_daily_work(&bed.root);
        let day = "20260101";
        for (at, cleared) in [(20, 0), (700, 1)] {
            record_daily_catchup_attempt(
                &bed.root,
                day,
                "active",
                at as f64 - 1.0,
                1,
                &empty_fingerprint(),
            );
            record_daily_catchup_progress(&bed.root, day, cleared, 1);
            reconcile_stale_catchup_attempts(&bed.root, UNIX_EPOCH + Duration::from_secs(at))
                .unwrap();
        }
        reconcile_stale_catchup_attempts(&bed.root, UNIX_EPOCH + Duration::from_secs(800)).unwrap();
        let entries = read_entries(&bed.root).unwrap();
        let row = &entries[&catchup_state_key(day, KIND_DAILY_CATCHUP)];
        assert_eq!(row["next_retry_at"], 1300.0);
        assert_eq!(row["consecutive_non_completion"], 0);
    }

    #[test]
    fn stale_active_reconciliation_uses_completion_then_new_input_then_interruption() {
        let completed = Bed::new("reconcile-completed");
        crate::daily_coverage::configure_no_daily_work(&completed.root);
        let fingerprint = empty_fingerprint();
        record_daily_catchup_attempt(&completed.root, "20260101", "active", 1.0, 2, &fingerprint);
        completed.write(
            "chronicle/20260101/health/daily.updated",
            daily_marker(2, &fingerprint),
        );
        reconcile_stale_catchup_attempts(&completed.root, UNIX_EPOCH + Duration::from_secs(20))
            .unwrap();
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&completed.root)).unwrap())
                .unwrap();
        assert_eq!(
            state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)]["last_outcome"],
            "completed"
        );

        let superseded = Bed::new("reconcile-superseded");
        crate::daily_coverage::configure_no_daily_work(&superseded.root);
        record_daily_catchup_attempt(&superseded.root, "20260101", "active", 1.0, 1, &fingerprint);
        superseded.write(
            "chronicle/20260101/health/stream.updated",
            br#"{"version":1,"generation":2,"fingerprint":null}"#,
        );
        reconcile_stale_catchup_attempts(&superseded.root, UNIX_EPOCH + Duration::from_secs(20))
            .unwrap();
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&superseded.root)).unwrap())
                .unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "superseded");
        assert_eq!(daily["next_retry_at"], 0);

        let interrupted = Bed::new("reconcile-interrupted");
        crate::daily_coverage::configure_no_daily_work(&interrupted.root);
        record_daily_catchup_attempt(
            &interrupted.root,
            "20260101",
            "active",
            1.0,
            1,
            &fingerprint,
        );
        reconcile_stale_catchup_attempts(&interrupted.root, UNIX_EPOCH + Duration::from_secs(20))
            .unwrap();
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&interrupted.root)).unwrap())
                .unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "interrupted");
        assert_eq!(daily["next_retry_at"], 620.0);

        let segment = Bed::new("reconcile-segment");
        crate::daily_coverage::configure_no_daily_work(&segment.root);
        record_segment_repair_attempt(&segment.root, "20260101", 1.0);
        reconcile_stale_catchup_attempts(&segment.root, UNIX_EPOCH + Duration::from_secs(20))
            .unwrap();
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&segment.root)).unwrap()).unwrap();
        let repair = &state["entries"][catchup_state_key("20260101", KIND_SEGMENT_REPAIR)];
        assert_eq!(repair["last_outcome"], "interrupted");
        assert_eq!(repair["next_retry_at"], 620.0);

        let changed_segment = Bed::new("reconcile-segment-changed");
        crate::daily_coverage::configure_no_daily_work(&changed_segment.root);
        record_segment_repair_attempt(&changed_segment.root, "20260101", 1.0);
        changed_segment.segment_file("20260101", "000000_1", "audio.json", br#"{}"#);
        reconcile_stale_catchup_attempts(
            &changed_segment.root,
            UNIX_EPOCH + Duration::from_secs(20),
        )
        .unwrap();
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&changed_segment.root)).unwrap())
                .unwrap();
        let repair = &state["entries"][catchup_state_key("20260101", KIND_SEGMENT_REPAIR)];
        assert_eq!(repair["last_outcome"], "superseded");
        assert_eq!(repair["next_retry_at"], 0);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unreadable_fingerprint_never_completes_or_supersedes_a_daily_attempt() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let terminal = Bed::new("daily-terminal-unreadable-fingerprint");
        crate::daily_coverage::configure_no_daily_work(&terminal.root);
        let fingerprint = empty_fingerprint();
        record_daily_catchup_attempt(&terminal.root, "19691231", "active", 10.0, 1, &fingerprint);
        terminal.write(
            "chronicle/19691231/health/daily.updated",
            daily_marker(1, &fingerprint),
        );
        let unreadable = terminal
            .root
            .join("chronicle/19691231/000000_1")
            .join(OsString::from_vec(vec![0xff]));
        fs::create_dir_all(unreadable.parent().unwrap()).unwrap();
        fs::write(&unreadable, b"raw").unwrap();

        assert!(
            record_daily_catchup_outcome(
                &terminal.root,
                "19691231",
                "active",
                1,
                &fingerprint,
                daily_outcome(20.0, 0),
            )
            .unwrap()
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&terminal.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("19691231", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "error");
        assert_eq!(daily["reason_code"], "fingerprint_unreadable");
        assert_eq!(daily["next_retry_at"], 620.0);
        // Keep the day dirty so the automatic selector reaches the retry gate
        // instead of treating the matching daily marker as already complete.
        terminal.write(
            "chronicle/19691231/health/stream.updated",
            br#"{"version":1,"generation":2,"fingerprint":null}"#,
        );
        assert!(!eligible_or_fail_open(
            &terminal.root,
            "19691231",
            UNIX_EPOCH + Duration::from_secs(619)
        ));
        assert!(eligible_or_fail_open(
            &terminal.root,
            "19691231",
            UNIX_EPOCH + Duration::from_secs(620)
        ));

        let restart = Bed::new("daily-restart-unreadable-fingerprint");
        record_daily_catchup_attempt(&restart.root, "19691231", "active", 10.0, 1, &fingerprint);
        restart.write(
            "chronicle/19691231/health/daily.updated",
            daily_marker(1, &fingerprint),
        );
        let unreadable = restart
            .root
            .join("chronicle/19691231/000000_1")
            .join(OsString::from_vec(vec![0xff]));
        fs::create_dir_all(unreadable.parent().unwrap()).unwrap();
        fs::write(&unreadable, b"raw").unwrap();

        reconcile_stale_catchup_attempts(&restart.root, UNIX_EPOCH + Duration::from_secs(20))
            .unwrap();
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&restart.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("19691231", KIND_DAILY_CATCHUP)];
        assert_eq!(daily["last_outcome"], "error");
        assert_eq!(daily["reason_code"], "fingerprint_unreadable");
        assert_eq!(daily["next_retry_at"], 620.0);
    }

    #[test]
    fn writers_preserve_repair_transitions_and_daily_retention() {
        let bed = Bed::new("repair-writers");
        bed.segment_file("20260101", "120000_60", "audio.json", b"raw");
        record_daily_catchup_progress(&bed.root, "20260101", 2, 3);
        record_segment_repair_attempt(&bed.root, "20260101", 10.0);
        record_segment_repair_attempt(&bed.root, "20260101", 11.0);
        record_segment_repair_outcome(
            &bed.root,
            "20260101",
            SegmentRepairOutcome {
                success: false,
                timed_out: true,
                timeout_seconds: Some(9.0),
                ended_at: 20.0,
                cleared: None,
                remaining: None,
            },
        );
        record_segment_repair_outcome(
            &bed.root,
            "20260101",
            SegmentRepairOutcome {
                success: false,
                timed_out: false,
                timeout_seconds: None,
                ended_at: 21.0,
                cleared: None,
                remaining: None,
            },
        );
        record_segment_repair_outcome(
            &bed.root,
            "20260101",
            SegmentRepairOutcome {
                success: false,
                timed_out: false,
                timeout_seconds: None,
                ended_at: 22.0,
                cleared: None,
                remaining: None,
            },
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        let daily = &state["entries"][catchup_state_key("20260101", KIND_DAILY_CATCHUP)];
        assert_eq!(
            daily["daily_progress"],
            json!({"cleared": 2, "remaining": 3})
        );
        let repair = &state["entries"][catchup_state_key("20260101", KIND_SEGMENT_REPAIR)];
        assert_eq!(repair["attempts"], 2);
        assert_eq!(repair["consecutive_non_completion"], 3);
        assert_eq!(repair["entered_backoff_at"], 22.0);
        assert_eq!(repair["notified_at"], 22.0);
        record_segment_repair_outcome(
            &bed.root,
            "20260101",
            SegmentRepairOutcome {
                success: true,
                timed_out: false,
                timeout_seconds: None,
                ended_at: 23.0,
                cleared: None,
                remaining: None,
            },
        );
        let state: Value =
            serde_json::from_slice(&fs::read(catchup_state_path(&bed.root)).unwrap()).unwrap();
        assert!(
            state["entries"]
                .get(catchup_state_key("20260101", KIND_SEGMENT_REPAIR))
                .is_none()
        );
    }

    #[test]
    fn missing_catchup_state_is_eligible() {
        let bed = Bed::new("missing-state");
        assert!(
            day_eligible_to_drain(&bed.root, "20260101", CatchupKind::DailyCatchup, UNIX_EPOCH)
                .expect("missing state")
        );
    }

    #[test]
    fn strict_drain_reader_keeps_malformed_state_errors() {
        let bed = Bed::new("strict-state");

        bed.write("health/catchup-state.json", b"[]");
        assert!(matches!(
            day_eligible_to_drain(&bed.root, "20260101", CatchupKind::DailyCatchup, UNIX_EPOCH),
            Err(CatchupError::State(_))
        ));

        bed.write("health/catchup-state.json", br#"{"entries":[]}"#);
        assert!(matches!(
            day_eligible_to_drain(&bed.root, "20260101", CatchupKind::DailyCatchup, UNIX_EPOCH),
            Err(CatchupError::State(_))
        ));

        bed.write(
            "health/catchup-state.json",
            state_entry(
                "20260101",
                CatchupKind::DailyCatchup,
                r#"{"next_retry_at":"bad","fingerprint":"fingerprint"}"#,
            ),
        );
        assert!(matches!(
            day_eligible_to_drain(&bed.root, "20260101", CatchupKind::DailyCatchup, UNIX_EPOCH),
            Err(CatchupError::State(_))
        ));

        bed.write(
            "health/catchup-state.json",
            state_entry(
                "20260101",
                CatchupKind::DailyCatchup,
                r#"{"next_retry_at":10}"#,
            ),
        );
        assert!(matches!(
            day_eligible_to_drain(&bed.root, "20260101", CatchupKind::DailyCatchup, UNIX_EPOCH),
            Err(CatchupError::State(_))
        ));

        bed.write(
            "health/catchup-state.json",
            state_entry(
                "20260101",
                CatchupKind::DailyCatchup,
                r#"{"next_retry_at":10,"fingerprint":false}"#,
            ),
        );
        assert!(matches!(
            day_eligible_to_drain(&bed.root, "20260101", CatchupKind::DailyCatchup, UNIX_EPOCH),
            Err(CatchupError::State(_))
        ));
    }

    #[test]
    fn active_catchup_state_is_not_eligible() {
        let bed = Bed::new("active");
        bed.write(
            "health/catchup-state.json",
            state_entry("20260101", CatchupKind::DailyCatchup, r#"{"active":true}"#),
        );
        assert!(
            !day_eligible_to_drain(&bed.root, "20260101", CatchupKind::DailyCatchup, UNIX_EPOCH)
                .expect("active state")
        );
    }

    #[test]
    fn past_retry_is_eligible() {
        let bed = Bed::new("past-retry");
        bed.write(
            "health/catchup-state.json",
            state_entry(
                "20260101",
                CatchupKind::DailyCatchup,
                r#"{"next_retry_at":10,"fingerprint":"ignored"}"#,
            ),
        );
        assert!(
            day_eligible_to_drain(
                &bed.root,
                "20260101",
                CatchupKind::DailyCatchup,
                UNIX_EPOCH + Duration::from_secs(10)
            )
            .expect("past retry")
        );
    }

    #[test]
    fn unchanged_fingerprint_before_retry_is_not_eligible() {
        let bed = Bed::new("unchanged-fingerprint");
        let fingerprint = empty_fingerprint();
        bed.write(
            "health/catchup-state.json",
            state_entry(
                "20260101",
                CatchupKind::DailyCatchup,
                &format!(r#"{{"next_retry_at":10,"fingerprint":"{fingerprint}"}}"#),
            ),
        );
        assert!(
            !day_eligible_to_drain(
                &bed.root,
                "20260101",
                CatchupKind::DailyCatchup,
                UNIX_EPOCH + Duration::from_secs(9)
            )
            .expect("unchanged fingerprint")
        );
    }

    #[test]
    fn changed_fingerprint_before_retry_is_eligible() {
        let bed = Bed::new("changed-fingerprint");
        bed.segment_file("20260101", "120000_1", "audio.json", b"new raw input");
        bed.write(
            "health/catchup-state.json",
            state_entry(
                "20260101",
                CatchupKind::DailyCatchup,
                &format!(
                    r#"{{"next_retry_at":10,"fingerprint":"{}"}}"#,
                    empty_fingerprint()
                ),
            ),
        );
        assert!(
            day_eligible_to_drain(
                &bed.root,
                "20260101",
                CatchupKind::DailyCatchup,
                UNIX_EPOCH + Duration::from_secs(9)
            )
            .expect("changed fingerprint")
        );
    }

    #[test]
    fn raw_hash_conditions_use_sha256_markers() {
        let bed = Bed::new("raw-names");
        let files = [
            ("audio.json", b"exact".as_slice()),
            ("chat.jsonl", b"chat".as_slice()),
            ("capture_audio.jsonl", b"suffix".as_slice()),
            ("monitor_12_diff_box.json", b"glob".as_slice()),
        ];
        for (name, contents) in &files {
            bed.segment_file("20260101", "120000_1", name, contents);
        }
        let entries = files
            .iter()
            .map(|(name, contents)| (format!("120000_1/{name}"), digest(contents)))
            .collect::<Vec<_>>();
        let mut entries = entries;
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        assert_eq!(
            read_raw_input_fingerprint(&bed.root, "20260101").expect("fingerprint"),
            digest(compact_ascii_entries(&entries).as_bytes())
        );
        assert!(is_raw_hashed("audio.json"));
        assert!(is_raw_hashed("chat.jsonl"));
        assert!(is_raw_hashed("capture_audio.jsonl"));
        assert!(is_raw_hashed("monitor_12_diff_box.json"));
    }

    #[test]
    fn server_media_projections_do_not_redirty_their_own_raw_fingerprint() {
        for (case, media, sidecar, handler) in [
            (
                "audio",
                "audio.wav",
                "audio.jsonl",
                vocab::HANDLER_TRANSCRIBE,
            ),
            (
                "screen",
                "screen.webm",
                "screen.jsonl",
                vocab::HANDLER_DESCRIBE,
            ),
            (
                "legacy-suffix",
                "mic_audio.flac",
                "mic_audio.jsonl",
                vocab::HANDLER_TRANSCRIBE,
            ),
        ] {
            let bed = Bed::new(case);
            let raw = b"raw media bytes";
            bed.segment_file("20260101", "120000_1", media, raw);
            let before =
                read_raw_input_fingerprint(&bed.root, "20260101").expect("raw fingerprint");

            let derived = format!(
                "{{\"raw\":\"{media}\",\"_solstone_processing\":{{\"schema\":\"{}\",\"state\":\"analyzed\",\"handler\":\"{handler}\",\"input_size\":{}}}}}\n{{\"start\":\"12:00:00\",\"text\":\"derived\"}}\n",
                vocab::SCHEMA,
                raw.len()
            );
            bed.segment_file("20260101", "120000_1", sidecar, derived.as_bytes());

            let path = bed.root.join("chronicle/20260101/120000_1").join(sidecar);
            assert!(is_processing_projection(&path), "{case}");
            assert_eq!(
                read_raw_input_fingerprint(&bed.root, "20260101").expect("stable fingerprint"),
                before,
                "{case}"
            );
        }
    }

    #[test]
    fn processing_shaped_jsonl_without_exact_media_authority_remains_raw() {
        let bed = Bed::new("projection-fail-closed");
        let sidecar = format!(
            "{{\"_solstone_processing\":{{\"schema\":\"{}\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":9}}}}\n",
            vocab::SCHEMA
        );
        bed.segment_file("20260101", "120000_1", "audio.jsonl", sidecar.as_bytes());
        let path = bed.root.join("chronicle/20260101/120000_1/audio.jsonl");
        assert!(!is_processing_projection(&path));
        assert_eq!(
            read_raw_input_fingerprint(&bed.root, "20260101").expect("fingerprint"),
            digest(
                compact_ascii_entries(&[(
                    "120000_1/audio.jsonl".to_owned(),
                    digest(sidecar.as_bytes()),
                )])
                .as_bytes()
            )
        );

        bed.segment_file("20260101", "120000_1", "audio.wav", b"wrong size");
        assert!(!is_processing_projection(&path));
    }

    #[test]
    fn non_jsonl_incomplete_and_wrong_handler_records_remain_raw() {
        let bed = Bed::new("projection-shape");
        let raw = b"raw media bytes";
        bed.segment_file("20260101", "120000_1", "audio.wav", raw);
        let processing = format!(
            "{{\"_solstone_processing\":{{\"schema\":\"{}\",\"state\":\"analyzed\",\"handler\":\"transcribe\",\"input_size\":{}}}}}\n",
            vocab::SCHEMA,
            raw.len()
        );
        bed.segment_file("20260101", "120000_1", "audio.json", processing.as_bytes());
        assert!(!is_processing_projection(
            &bed.root.join("chronicle/20260101/120000_1/audio.json")
        ));

        let incomplete = format!(
            "{{\"_solstone_processing\":{{\"schema\":\"{}\",\"handler\":\"transcribe\",\"input_size\":{}}}}}\n",
            vocab::SCHEMA,
            raw.len()
        );
        bed.segment_file("20260101", "120000_1", "audio.jsonl", incomplete.as_bytes());
        assert!(!is_processing_projection(
            &bed.root.join("chronicle/20260101/120000_1/audio.jsonl")
        ));

        bed.segment_file("20260101", "120000_1", "screen.webm", raw);
        let wrong_handler = format!(
            "{{\"_solstone_processing\":{{\"schema\":\"{}\",\"state\":\"failed\",\"handler\":\"transcribe\",\"input_size\":{}}}}}\n",
            vocab::SCHEMA,
            raw.len()
        );
        bed.segment_file(
            "20260101",
            "120000_1",
            "screen.jsonl",
            wrong_handler.as_bytes(),
        );
        assert!(!is_processing_projection(
            &bed.root.join("chronicle/20260101/120000_1/screen.jsonl")
        ));
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_projection_or_media_authority_remains_raw() {
        use std::os::unix::fs::symlink;

        let bed = Bed::new("projection-symlinks");
        let segment = bed.root.join("chronicle/20260101/120000_1");
        fs::create_dir_all(&segment).unwrap();
        let raw = b"raw media bytes";
        fs::write(segment.join("source.bin"), raw).unwrap();
        symlink("source.bin", segment.join("audio.wav")).unwrap();
        let derived = format!(
            "{{\"_solstone_processing\":{{\"schema\":\"{}\",\"state\":\"empty\",\"handler\":\"transcribe\",\"input_size\":{}}}}}\n",
            vocab::SCHEMA,
            raw.len()
        );
        fs::write(segment.join("actual.jsonl"), &derived).unwrap();
        symlink("actual.jsonl", segment.join("audio.jsonl")).unwrap();
        assert!(!is_processing_projection(&segment.join("audio.jsonl")));

        fs::remove_file(segment.join("audio.jsonl")).unwrap();
        fs::write(segment.join("audio.jsonl"), derived).unwrap();
        assert!(!is_processing_projection(&segment.join("audio.jsonl")));
    }

    #[test]
    fn media_and_pdf_use_sizes_and_skip_unrelated_files() {
        let bed = Bed::new("media");
        bed.segment_file("20260101", "120000_1", "image.PNG", b"1234");
        bed.segment_file("20260101", "120000_1", "report.pdf", b"123456");
        bed.segment_file("20260101", "120000_1", "notes.txt", b"must not count");
        let entries = vec![
            ("120000_1/image.PNG".to_owned(), "size:4".to_owned()),
            ("120000_1/report.pdf".to_owned(), "size:6".to_owned()),
        ];
        assert_eq!(
            read_raw_input_fingerprint(&bed.root, "20260101").expect("fingerprint"),
            digest(compact_ascii_entries(&entries).as_bytes())
        );
    }

    #[test]
    fn fingerprint_sorts_entries_by_path_not_marker() {
        let bed = Bed::new("path-sort");
        bed.segment_file("20260101", "130000_1", "audio.json", b"a");
        bed.segment_file("20260101", "120000_1", "audio.json", b"z");
        let entries = vec![
            ("120000_1/audio.json".to_owned(), digest(b"z")),
            ("130000_1/audio.json".to_owned(), digest(b"a")),
        ];
        assert_eq!(
            read_raw_input_fingerprint(&bed.root, "20260101").expect("fingerprint"),
            digest(compact_ascii_entries(&entries).as_bytes())
        );
    }

    #[test]
    fn expired_retry_days_are_watermark_only_and_honor_exclusion() {
        let bed = Bed::new("expired-retry");
        bed.write(
            "health/catchup-state.json",
            r#"{"version":1,"entries":{"20260101:daily-catchup":{"day":"20260101","command_kind":"daily-catchup","active":null,"next_retry_at":10,"fingerprint":"would-not-hash"},"20260102:segment-repair":{"day":"20260102","command_kind":"segment-repair","active":null,"next_retry_at":20,"fingerprint":"would-not-hash"},"20260103:daily-catchup":{"day":"20260103","command_kind":"daily-catchup","active":{"ref":"active"},"next_retry_at":1},"20260104:daily-catchup":{"day":"20260104","command_kind":"daily-catchup","active":null,"next_retry_at":0},"20260105:daily-catchup":{"day":"20260105","command_kind":"daily-catchup","active":null,"next_retry_at":30}}}"#,
        );

        assert_eq!(
            days_with_expired_retry(
                &bed.root,
                &BTreeSet::from(["20260102".to_owned()]),
                UNIX_EPOCH + Duration::from_secs(20),
            )
            .expect("expired retry days"),
            vec!["20260101".to_owned()]
        );
    }

    #[test]
    fn a_day_holding_only_body_records_is_not_an_updated_day() {
        let bed = Bed::new("updated-days-body");
        bed.write(
            "chronicle/20260101/import.apple_health/063000_300/body.jsonl",
            b"{}\n",
        );
        bed.write(
            "chronicle/20260101/health/stream.updated",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        assert!(
            updated_days(&bed.root, &BTreeSet::new())
                .expect("updated days")
                .is_empty()
        );
    }

    #[test]
    fn updated_days_honors_exclusion_and_marker_order() {
        let bed = Bed::new("updated-days");
        bed.updated_day("20260101");
        bed.write(
            "chronicle/20260102/health/daily.updated",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        bed.write(
            "chronicle/20260102/health/stream.updated",
            br#"{"version":1,"generation":2,"fingerprint":null}"#,
        );
        bed.write(
            "chronicle/20260103/health/stream.updated",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        bed.write(
            "chronicle/20260103/health/daily.updated",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        bed.write(
            "chronicle/20260104/health/stream.updated",
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        );
        bed.write(
            "chronicle/20260104/health/daily.updated",
            br#"{"version":1,"generation":2,"fingerprint":null}"#,
        );
        assert_eq!(
            updated_days(&bed.root, &BTreeSet::new()).expect("updated days"),
            vec![
                "20260101".to_owned(),
                "20260102".to_owned(),
                "20260104".to_owned(),
            ]
        );
        assert_eq!(
            updated_days(&bed.root, &BTreeSet::from(["20260101".to_owned()]))
                .expect("updated days"),
            vec!["20260102".to_owned(), "20260104".to_owned()]
        );
    }

    #[test]
    fn raw_input_fingerprint_ignores_email_raw_att_and_includes_published_items() {
        let bed = Bed::new("email-att-fingerprint");
        let day = "20261206";
        bed.write(
            "chronicle/20261206/import.email/101600_0/conversation_transcript.jsonl",
            b"{\"source\":\"email\"}\n",
        );
        let fp_base = read_raw_input_fingerprint(&bed.root, day).unwrap();

        let id = "44".repeat(32);
        let raw_rel = format!("chronicle/20261206/import.email/101600_0/att_{id}.pdf");
        bed.write(&raw_rel, b"%PDF-1.7 raw bytes");
        assert_eq!(
            read_raw_input_fingerprint(&bed.root, day).unwrap(),
            fp_base,
            "adding raw att_* must not alter fingerprint"
        );

        let item_rel =
            format!("chronicle/20261206/import.email/101600_0/items/{id}/document_transcript.md");
        bed.write(&item_rel, b"# doc\n\nhello\n");
        let fp_doc = read_raw_input_fingerprint(&bed.root, day).unwrap();
        assert_ne!(
            fp_doc, fp_base,
            "published items/<id>/*_transcript.md must update fingerprint"
        );

        std::fs::remove_file(bed.root.join(&raw_rel)).unwrap();
        assert_eq!(
            read_raw_input_fingerprint(&bed.root, day).unwrap(),
            fp_doc,
            "unlinking raw att_* after settlement must not alter fingerprint"
        );
    }

    #[test]
    fn raw_input_fingerprint_includes_watch_tapped_glow_without_churn() {
        use sha2::{Digest, Sha256};

        let bed = Bed::new("watch-glow-fingerprint");
        let day = "20261220";
        let stream = "phone_watch_glow";
        let key = "091500_1";
        let id = "33333333-3333-4333-8333-333333333333";
        let fp_empty = read_raw_input_fingerprint(&bed.root, day).unwrap();

        let write_watch = |text: &str| {
            let manifest = serde_json::json!({
                "id": id,
                "source": "glow",
                "device": "watch",
                "owner": true,
                "opened_at": "2026-12-20T09:15:00.000-07:00",
                "duration_ms": 0,
                "text": "",
                "text_at_ms": null,
                "typing_ms": [],
                "notes": [{
                    "id": "44444444-4444-4444-8444-444444444444",
                    "at_ms": 0,
                    "text": text,
                    "category": "feel",
                    "parts": ["feel", "calm"]
                }],
                "media": []
            })
            .to_string();
            let digest = format!("{:x}", Sha256::digest(manifest.as_bytes()));
            let event = serde_json::json!({
                "record_type": "device_ingest",
                "source": "watch-glow",
                "cid": "phone",
                "segment": key,
                "day": day,
                "stream": stream,
                "files": [{"written": "glow.json", "size": manifest.len(), "sha256": digest}]
            })
            .to_string();
            let receipt = serde_json::json!({
                "done": true,
                "day": day,
                "stream": stream,
                "key": key,
                "cid": "phone"
            })
            .to_string();
            bed.write(
                format!("chronicle/{day}/{stream}/{key}/glow.json"),
                manifest.as_bytes(),
            );
            bed.write(
                format!("chronicle/{day}/{stream}/{key}/events.jsonl"),
                format!("{event}\n").as_bytes(),
            );
            bed.write(format!("config/glow/received/{id}"), receipt.as_bytes());
        };

        let seg_dir = bed.root.join("chronicle").join(day).join(stream).join(key);
        write_watch("i feel calm");
        let fp_one = read_raw_input_fingerprint(&bed.root, day).unwrap();
        let seg_fp = read_segment_input_fingerprint(&bed.root, day, &seg_dir).unwrap();
        if solstone_core_segment::glow::ENABLED {
            assert_ne!(
                fp_one, fp_empty,
                "tap-only watch glow must advance day fingerprint"
            );
            let fp_one_again = read_raw_input_fingerprint(&bed.root, day).unwrap();
            assert_eq!(fp_one_again, fp_one);
            write_watch("i feel grateful");
            let fp_two = read_raw_input_fingerprint(&bed.root, day).unwrap();
            let seg_fp_two = read_segment_input_fingerprint(&bed.root, day, &seg_dir).unwrap();
            assert_ne!(fp_two, fp_one);
            assert_ne!(seg_fp_two, seg_fp);
        } else {
            assert_eq!(fp_one, fp_empty);
        }
    }
}
