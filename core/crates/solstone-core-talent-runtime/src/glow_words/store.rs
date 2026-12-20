// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private atomic persistence, lock discipline, crash recovery, and backoff
//! state under `config/glow/` for the Glow words talent.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use solstone_core_journal_io::{
    AtomicWriteOptions, FileLock, LockOptions, StagedDirOptions, atomic_replace,
    create_directory_with_mode, day_dirs, hold_lock_checked, publish_staged_dir_exclusive,
};
use solstone_core_time::parse_day;

use super::context::unmuted_facets;
use super::decay::{
    ProjectionSuppressions, WordsLedger, project_current_words_with_suppressions,
    project_typed_words_with_suppressions,
};

pub const PRIVATE_FILE_OPTIONS: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };
pub const PRIVATE_DIR_OPTIONS: StagedDirOptions = StagedDirOptions {
    directory_mode: Some(0o700),
};

pub(crate) fn hold_private_state_lock(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<FileLock, String> {
    checkpoint().map_err(|_| "glow words: cancelled".to_owned())?;
    let base = glow_base_dir(journal);
    create_directory_with_mode(&base, 0o700)
        .map_err(|_| "glow words: failed to create private glow directory".to_owned())?;
    let options = LockOptions {
        mode: Some(0o600),
        ..LockOptions::default()
    };
    let lock = hold_lock_checked(state_path(journal), options, checkpoint).map_err(|_| {
        if checkpoint().is_err() {
            "glow words: cancelled".to_owned()
        } else {
            "glow words: failed to acquire state lock".to_owned()
        }
    })?;
    checkpoint().map_err(|_| "glow words: cancelled".to_owned())?;
    Ok(lock)
}
pub const COLD_START_MAX_DAYS: usize = 3;
pub const FAILURE_BACKOFF_MS: i64 = 15 * 60 * 1_000;
/// Bounded cross-process lease so `WorkDiscovery` does not spawn duplicate
/// inference while `daily_lifecycle` (or another process) is actively tending.
pub const IN_FLIGHT_LEASE_MS: i64 = 2 * 60 * 1_000;

pub const OUTCOME_OK: &str = "ok";
pub const OUTCOME_QUIET: &str = "quiet";
pub const OUTCOME_QUIET_EMPTY: &str = "quiet_empty";
pub const OUTCOME_CORRUPT_LEDGER_DEFERRED: &str = "corrupt_ledger_deferred";
pub const OUTCOME_RECOVERED_PROJECTION: &str = "recovered_projection";
pub const OUTCOME_REFUSED: &str = "refused";
pub const OUTCOME_INVALID_OUTPUT: &str = "invalid_output";
pub const OUTCOME_EXECUTOR_ERROR: &str = "executor_error";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordsState {
    pub version: u32,
    #[serde(default)]
    pub last_tended_day: Option<String>,
    #[serde(default)]
    pub last_attempted_day: Option<String>,
    #[serde(default)]
    pub last_outcome: Option<String>,
    #[serde(default)]
    pub consecutive_failures: u32,
    #[serde(default)]
    pub next_retry_after_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_flight_until_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_retend_day: Option<String>,
}

impl Default for WordsState {
    fn default() -> Self {
        Self {
            version: 1,
            last_tended_day: None,
            last_attempted_day: None,
            last_outcome: None,
            consecutive_failures: 0,
            next_retry_after_ms: None,
            in_flight_until_ms: None,
            pending_retend_day: None,
        }
    }
}

pub(crate) fn is_retend_eligible(state: &WordsState, day: &str, allow_quiet_retend: bool) -> bool {
    if state.pending_retend_day.as_deref() == Some(day) {
        return true;
    }
    allow_quiet_retend
        && state.last_tended_day.as_deref() == Some(day)
        && matches!(
            state.last_outcome.as_deref(),
            Some(OUTCOME_QUIET_EMPTY | OUTCOME_QUIET)
        )
}

#[derive(Debug)]
pub(crate) enum StateRead {
    Absent,
    Valid(WordsState),
    Corrupt,
}

#[derive(Debug)]
pub(crate) enum LedgerRead {
    Absent,
    Valid(WordsLedger),
    Corrupt,
}

#[must_use]
pub fn glow_base_dir(journal: &Path) -> PathBuf {
    journal.join("config/glow")
}

#[must_use]
pub fn state_path(journal: &Path) -> PathBuf {
    glow_base_dir(journal).join("words-state.json")
}

#[must_use]
pub fn words_dir(journal: &Path) -> PathBuf {
    glow_base_dir(journal).join("words")
}

#[must_use]
pub fn ledger_path(journal: &Path) -> PathBuf {
    words_dir(journal).join("ledger.json")
}

#[must_use]
pub fn current_path(journal: &Path) -> PathBuf {
    words_dir(journal).join("current.json")
}

#[must_use]
pub fn typed_path(journal: &Path) -> PathBuf {
    words_dir(journal).join("typed.json")
}

pub(crate) fn read_state(journal: &Path) -> StateRead {
    let path = state_path(journal);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return StateRead::Absent,
        Err(_) => {
            log::warn!("glow words: state file unreadable");
            return StateRead::Corrupt;
        }
    };
    match serde_json::from_slice::<WordsState>(&bytes) {
        Ok(state) if state.version == 1 => StateRead::Valid(state),
        _ => {
            log::warn!("glow words: state file malformed");
            StateRead::Corrupt
        }
    }
}

pub(crate) fn read_ledger(journal: &Path) -> LedgerRead {
    let path = ledger_path(journal);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return LedgerRead::Absent,
        Err(_) => {
            log::warn!("glow words: ledger file unreadable");
            return LedgerRead::Corrupt;
        }
    };
    match serde_json::from_slice::<WordsLedger>(&bytes) {
        Ok(ledger) if ledger.version == 1 => LedgerRead::Valid(ledger),
        _ => {
            log::warn!("glow words: ledger file malformed");
            LedgerRead::Corrupt
        }
    }
}

pub(crate) fn resolve_state_with_ledger(
    state_read: StateRead,
    ledger_read: &LedgerRead,
) -> WordsState {
    match state_read {
        StateRead::Valid(state) => state,
        StateRead::Absent => WordsState::default(),
        StateRead::Corrupt => {
            let mut fallback = WordsState::default();
            if let LedgerRead::Valid(ledger) = ledger_read {
                fallback.last_tended_day = ledger.last_tended_day.clone();
            }
            fallback
        }
    }
}

pub(crate) fn write_state(journal: &Path, state: &WordsState) -> Result<(), String> {
    let base = glow_base_dir(journal);
    create_directory_with_mode(&base, 0o700)
        .map_err(|_| "glow words: failed to create private glow directory".to_owned())?;
    let bytes = serde_json::to_vec(state)
        .map_err(|_| "glow words: failed to serialize state".to_owned())?;
    atomic_replace(state_path(journal), &bytes, PRIVATE_FILE_OPTIONS)
        .map_err(|_| "glow words: failed to write state".to_owned())
}

pub(crate) fn publish_projection_only(
    journal: &Path,
    ledger: &WordsLedger,
    suppressions: ProjectionSuppressions,
) -> Result<(), String> {
    let words = project_current_words_with_suppressions(ledger, suppressions);
    let current_bytes = serde_json::to_vec(&words)
        .map_err(|_| "glow words: failed to serialize projection".to_owned())?;
    let typed = project_typed_words_with_suppressions(ledger, suppressions);
    let typed_bytes = serde_json::to_vec(&typed)
        .map_err(|_| "glow words: failed to serialize typed projection".to_owned())?;
    let dir = words_dir(journal);
    if dir
        .try_exists()
        .map_err(|_| "glow words: failed to inspect words directory".to_owned())?
    {
        atomic_replace(current_path(journal), &current_bytes, PRIVATE_FILE_OPTIONS)
            .map_err(|_| "glow words: failed to write current projection".to_owned())?;
        atomic_replace(typed_path(journal), &typed_bytes, PRIVATE_FILE_OPTIONS)
            .map_err(|_| "glow words: failed to write typed projection".to_owned())?;
    } else {
        let ledger_bytes = serde_json::to_vec(ledger)
            .map_err(|_| "glow words: failed to serialize ledger".to_owned())?;
        publish_staged_dir_exclusive(&dir, PRIVATE_DIR_OPTIONS, |staged| {
            atomic_replace(
                staged.join("ledger.json"),
                &ledger_bytes,
                PRIVATE_FILE_OPTIONS,
            )
            .map_err(io::Error::other)?;
            atomic_replace(
                staged.join("current.json"),
                &current_bytes,
                PRIVATE_FILE_OPTIONS,
            )
            .map_err(io::Error::other)?;
            atomic_replace(
                staged.join("typed.json"),
                &typed_bytes,
                PRIVATE_FILE_OPTIONS,
            )
            .map_err(io::Error::other)
        })
        .map_err(|_| "glow words: failed to publish words directory".to_owned())?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn publish_day_locked(
    journal: &Path,
    day: &str,
    ledger: &WordsLedger,
    outcome: &str,
    in_flight_until_ms: Option<i64>,
    suppressions: ProjectionSuppressions,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, String> {
    let _lock = hold_private_state_lock(journal, checkpoint)?;

    let current_state = resolve_state_with_ledger(read_state(journal), &read_ledger(journal));
    if !is_retend_eligible(&current_state, day, outcome == OUTCOME_OK)
        && current_state.last_tended_day.as_deref() >= Some(day)
    {
        return Ok(false);
    }

    let ledger_bytes = serde_json::to_vec(ledger)
        .map_err(|_| "glow words: failed to serialize ledger".to_owned())?;
    let words = project_current_words_with_suppressions(ledger, suppressions);
    let current_bytes = serde_json::to_vec(&words)
        .map_err(|_| "glow words: failed to serialize projection".to_owned())?;
    let typed = project_typed_words_with_suppressions(ledger, suppressions);
    let typed_bytes = serde_json::to_vec(&typed)
        .map_err(|_| "glow words: failed to serialize typed projection".to_owned())?;

    let dir = words_dir(journal);
    if dir
        .try_exists()
        .map_err(|_| "glow words: failed to inspect words directory".to_owned())?
    {
        atomic_replace(ledger_path(journal), &ledger_bytes, PRIVATE_FILE_OPTIONS)
            .map_err(|_| "glow words: failed to write ledger".to_owned())?;
        atomic_replace(current_path(journal), &current_bytes, PRIVATE_FILE_OPTIONS)
            .map_err(|_| "glow words: failed to write projection".to_owned())?;
        atomic_replace(typed_path(journal), &typed_bytes, PRIVATE_FILE_OPTIONS)
            .map_err(|_| "glow words: failed to write typed projection".to_owned())?;
    } else {
        publish_staged_dir_exclusive(&dir, PRIVATE_DIR_OPTIONS, |staged| {
            atomic_replace(
                staged.join("ledger.json"),
                &ledger_bytes,
                PRIVATE_FILE_OPTIONS,
            )
            .map_err(io::Error::other)?;
            atomic_replace(
                staged.join("current.json"),
                &current_bytes,
                PRIVATE_FILE_OPTIONS,
            )
            .map_err(io::Error::other)?;
            atomic_replace(
                staged.join("typed.json"),
                &typed_bytes,
                PRIVATE_FILE_OPTIONS,
            )
            .map_err(io::Error::other)
        })
        .map_err(|_| "glow words: failed to publish words directory".to_owned())?;
    }

    let next_state = WordsState {
        version: 1,
        last_tended_day: Some(day.to_owned()),
        last_attempted_day: Some(day.to_owned()),
        last_outcome: Some(outcome.to_owned()),
        consecutive_failures: 0,
        next_retry_after_ms: None,
        in_flight_until_ms,
        pending_retend_day: None,
    };
    write_state(journal, &next_state)?;
    Ok(true)
}

pub(crate) fn record_quiet_empty_locked(
    journal: &Path,
    day: &str,
    in_flight_until_ms: Option<i64>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, String> {
    let _lock = hold_private_state_lock(journal, checkpoint)?;
    let current_state = resolve_state_with_ledger(read_state(journal), &read_ledger(journal));
    if !is_retend_eligible(&current_state, day, false)
        && current_state.last_tended_day.as_deref() >= Some(day)
    {
        return Ok(false);
    }
    let next_state = WordsState {
        version: 1,
        last_tended_day: Some(day.to_owned()),
        last_attempted_day: Some(day.to_owned()),
        last_outcome: Some(OUTCOME_QUIET_EMPTY.to_owned()),
        consecutive_failures: 0,
        next_retry_after_ms: None,
        in_flight_until_ms,
        pending_retend_day: None,
    };
    write_state(journal, &next_state)?;
    Ok(true)
}

pub(crate) fn record_corrupt_ledger_deferred_locked(
    journal: &Path,
    day: &str,
    expected_lease_ms: Option<i64>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    let _lock = hold_private_state_lock(journal, checkpoint)?;
    let mut state = resolve_state_with_ledger(read_state(journal), &read_ledger(journal));
    if (expected_lease_ms.is_some() && state.in_flight_until_ms != expected_lease_ms)
        || (!is_retend_eligible(&state, day, false)
            && state.last_tended_day.as_deref() >= Some(day))
    {
        return Ok(());
    }
    state.last_attempted_day = Some(day.to_owned());
    state.last_outcome = Some(OUTCOME_CORRUPT_LEDGER_DEFERRED.to_owned());
    if expected_lease_ms.is_some() && state.in_flight_until_ms == expected_lease_ms {
        state.in_flight_until_ms = None;
    }
    write_state(journal, &state)
}

pub(crate) fn record_failure_backoff_locked(
    journal: &Path,
    day: &str,
    now_ms: i64,
    outcome: &str,
    expected_lease_ms: Option<i64>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    let _lock = hold_private_state_lock(journal, checkpoint)?;
    let mut state = resolve_state_with_ledger(read_state(journal), &read_ledger(journal));
    if (expected_lease_ms.is_some() && state.in_flight_until_ms != expected_lease_ms)
        || (!is_retend_eligible(&state, day, false)
            && state.last_tended_day.as_deref() >= Some(day))
    {
        return Ok(());
    }
    state.version = 1;
    state.last_attempted_day = Some(day.to_owned());
    state.last_outcome = Some(outcome.to_owned());
    state.consecutive_failures = state.consecutive_failures.saturating_add(1);
    state.next_retry_after_ms = Some(now_ms.saturating_add(FAILURE_BACKOFF_MS));
    if expected_lease_ms.is_some() && state.in_flight_until_ms == expected_lease_ms {
        state.in_flight_until_ms = None;
    }
    write_state(journal, &state)
}

pub(crate) fn clear_in_flight_locked(
    journal: &Path,
    expected_lease_ms: Option<i64>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint().map_err(|_| "glow words: cancelled".to_owned())?;
    let Some(expected) = expected_lease_ms else {
        return Ok(());
    };
    let base = glow_base_dir(journal);
    if !state_path(journal).exists() || !base.exists() {
        return Ok(());
    }
    let _lock = hold_private_state_lock(journal, checkpoint)?;
    let mut state = resolve_state_with_ledger(read_state(journal), &read_ledger(journal));
    if state.in_flight_until_ms == Some(expected) {
        state.in_flight_until_ms = None;
        write_state(journal, &state)?;
    }
    Ok(())
}

fn collect_candidate_days(journal: &Path, target_day: &str) -> BTreeSet<String> {
    let mut days = BTreeSet::new();
    if let Ok(chronicle_days) = day_dirs(journal) {
        for day in chronicle_days.into_keys() {
            if day.as_str() <= target_day && parse_day(&day).is_some() {
                days.insert(day);
            }
        }
    }
    let facets_dir = journal.join("facets");
    for fac in unmuted_facets(journal) {
        for sub in ["activities", "experiences"] {
            let dir = facets_dir.join(&fac).join(sub);
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().is_some_and(|ext| ext == "jsonl")
                    && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                    && stem.len() == 8
                    && stem <= target_day
                    && parse_day(stem).is_some()
                {
                    days.insert(stem.to_owned());
                }
            }
        }
    }
    days
}

#[must_use]
pub fn plan_days_to_tend(
    journal: &Path,
    target_day: &str,
    state: &WordsState,
    allow_quiet_retend: bool,
) -> Vec<String> {
    if parse_day(target_day).is_none() {
        return Vec::new();
    }
    if is_retend_eligible(state, target_day, allow_quiet_retend) {
        return vec![target_day.to_owned()];
    }
    if state.last_tended_day.as_deref() >= Some(target_day) {
        return Vec::new();
    }

    let mut candidates: Vec<String> = collect_candidate_days(journal, target_day)
        .into_iter()
        .filter(|d| {
            state
                .last_tended_day
                .as_deref()
                .is_none_or(|last| d.as_str() > last)
        })
        .collect();

    if !candidates.iter().any(|d| d == target_day) {
        candidates.push(target_day.to_owned());
    }
    candidates.sort();
    candidates.dedup();
    if candidates.len() > COLD_START_MAX_DAYS {
        let start = candidates.len() - COLD_START_MAX_DAYS;
        candidates = candidates.split_off(start);
    }
    candidates
}
