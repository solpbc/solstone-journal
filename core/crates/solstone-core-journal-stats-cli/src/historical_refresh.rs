// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A historical daily signals once per batch. Only a successful full-report
//! writer acknowledges a claimed batch, while holding the report lock.

use std::{ffi::OsStr, io, path::Path};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use solstone_core_journal_io::{JournalRoot, LockOptions, hold_lock_bound_checked};

use crate::publication::StatsPublication;

const NAME: &str = "stats-refresh-work.json";
const BATCH_MS: i64 = 15 * 60 * 1_000;

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Serialize)]
struct State {
    pending_since: Option<i64>,
    claimed_at: Option<i64>,
    last_started: Option<i64>,
}

fn read(path: &Path) -> Result<State, String> {
    let rebuild = || State {
        pending_since: Some(0),
        ..State::default()
    };
    match solstone_core_journal_io::read_regular_file_capped(path, 4096) {
        Ok(bytes) => {
            // This is rebuildable work. A damaged receipt conservatively owes
            // another refresh. A successful claim rewrites it atomically.
            Ok(serde_json::from_slice(&bytes).unwrap_or_else(|_| rebuild()))
        }
        Err(solstone_core_journal_io::ReadError::Io { source, .. })
            if source.kind() == io::ErrorKind::NotFound =>
        {
            Ok(State::default())
        }
        Err(solstone_core_journal_io::ReadError::Io { source, .. })
            if source.kind() == io::ErrorKind::InvalidData =>
        {
            Ok(rebuild())
        }
        Err(error) => Err(error.to_string()),
    }
}

fn modify<T>(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
    update: impl FnOnce(&mut State) -> T,
) -> Result<T, String> {
    checkpoint()?;
    let root = JournalRoot::open(journal).map_err(|e| e.to_string())?;
    let check = || {
        checkpoint()?;
        root.revalidate_canonical_binding()
            .map_err(|e| e.to_string())
    };
    let _guard = hold_lock_bound_checked(
        &root,
        OsStr::new(NAME),
        root.canonical_path(),
        LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
        false,
        &check,
    )
    .map_err(|e| e.to_string())?;
    check()?;
    let path = root.canonical_path().join(NAME);
    let before = read(&path)?;
    let mut after = before;
    let result = update(&mut after);
    if after != before {
        StatsPublication::open(&path, &check)
            .and_then(|writer| writer.json(&after, &check))
            .map_err(|e| e.to_string())?;
    }
    Ok(result)
}

pub fn record_pending_refresh(
    journal: &Path,
    now: Timestamp,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    modify(journal, checkpoint, |state| {
        state.pending_since.get_or_insert(now.as_millisecond());
    })
}

fn elapsed(now_ms: i64, since: i64) -> bool {
    // A queued writer's clock can predate the one that just released the
    // publication lock. Treat small future times as recent, while recovering
    // work if the system clock was set back by a whole day.
    let age = now_ms.saturating_sub(since);
    !(-86_400_000..BATCH_MS).contains(&age)
}

pub fn full_maintenance_due(journal: &Path, now: Timestamp) -> Result<bool, String> {
    maintenance_due(journal, now, || {
        solstone_core_system_health::summary_expected(journal, now)
    })
}

/// Both independent refresh clocks may ask about the first night. Its
/// journal walk belongs to this check alone.
pub fn refresh_flag(journal: &Path, now: Timestamp) -> Result<Option<&'static str>, String> {
    let expected =
        std::cell::LazyCell::new(|| solstone_core_system_health::summary_expected(journal, now));
    if maintenance_due(journal, now, || *expected)? {
        Ok(Some("--refresh-if-due"))
    } else {
        Ok(
            solstone_core_system_health::health_observation_due_with(journal, now, || *expected)
                .then_some("--refresh-health"),
        )
    }
}

fn maintenance_due(
    journal: &Path,
    now: Timestamp,
    expected: impl FnOnce() -> bool,
) -> Result<bool, String> {
    let state = read(&journal.join(NAME))?;
    let now_ms = now.as_millisecond();
    if let Some(claimed) = state.claimed_at {
        // A crash or failed refresh leaves the claim on disk. Bound retries
        // even if an independent evidence sweep is also overdue.
        return Ok(elapsed(now_ms, claimed));
    }
    if state
        .pending_since
        .is_some_and(|since| elapsed(now_ms, since))
    {
        return Ok(true);
    }
    if state
        .last_started
        .is_some_and(|last| !elapsed(now_ms, last))
    {
        return Ok(false);
    }
    if !journal
        .join("stats.json")
        .try_exists()
        .map_err(|e| e.to_string())?
    {
        return Ok(expected());
    }
    Ok(crate::historical_evidence_due(journal, now))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Claim {
    None,
    HistoryChange,
    EvidenceOnly,
}

/// Must be called under the report's scan lock, before reading any inputs.
pub(crate) fn claim_refresh(
    journal: &Path,
    now: Timestamp,
    maintenance: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Claim, String> {
    if !maintenance && !journal.join(NAME).try_exists().map_err(|e| e.to_string())? {
        return Ok(Claim::None);
    }
    modify(journal, checkpoint, |state| {
        let claimed = if state.pending_since.is_some() || state.claimed_at.is_some() {
            Claim::HistoryChange
        } else if maintenance {
            Claim::EvidenceOnly
        } else {
            Claim::None
        };
        if claimed != Claim::None {
            state.pending_since = None;
            state.claimed_at = Some(now.as_millisecond());
            state.last_started = state.claimed_at;
        }
        claimed
    })
}

/// Leave the first signal received during this scan for a trailing pass.
pub(crate) fn record_publication(
    journal: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    modify(journal, checkpoint, |state| {
        state.claimed_at = None;
    })
}

/// Scope the initial automatic refresh to reports that are missing, damaged
/// or obsolete. The full route and Doctor both rely on these observations.
pub fn usable_saved_report(journal: &Path, now: Timestamp) -> bool {
    #[derive(Deserialize)]
    struct Header {
        schema_version: u32,
        generated_at: String,
        #[serde(rename = "day_count")]
        _days_count: usize,
        #[serde(rename = "days")]
        _days: std::collections::BTreeMap<String, serde::de::IgnoredAny>,
        #[serde(rename = "totals")]
        _totals: std::collections::BTreeMap<String, serde::de::IgnoredAny>,
        #[serde(rename = "heatmap")]
        _heatmap: Vec<serde::de::IgnoredAny>,
        #[serde(rename = "tokens")]
        _tokens: std::collections::BTreeMap<String, serde::de::IgnoredAny>,
        #[serde(rename = "talents")]
        _talents: std::collections::BTreeMap<String, serde::de::IgnoredAny>,
        #[serde(rename = "facets")]
        _facets: std::collections::BTreeMap<String, serde::de::IgnoredAny>,
        #[serde(rename = "backlog")]
        _backlog: std::collections::BTreeMap<String, serde::de::IgnoredAny>,
        #[serde(rename = "evidence_unreadable_days")]
        _unreadable: Vec<serde::de::IgnoredAny>,
        #[serde(rename = "segment_fold_failed_days")]
        _failed: Vec<serde::de::IgnoredAny>,
    }
    let path = journal.join("stats.json");
    let Ok(info) = std::fs::symlink_metadata(&path) else {
        return false;
    };
    let fresh_publication = info.is_file()
        && info
            .modified()
            .ok()
            .and_then(|time| Timestamp::try_from(time).ok())
            .is_some_and(|time| (-300..=36 * 3600).contains(&(now.as_second() - time.as_second())));
    if !fresh_publication {
        return false;
    }
    let Ok(bytes) = solstone_core_journal_io::read_regular_file_capped(path, info.len()) else {
        return false;
    };
    let Ok(Header {
        schema_version,
        generated_at,
        ..
    }) = serde_json::from_slice::<Header>(&bytes)
    else {
        return false;
    };
    let Ok(at) = generated_at.parse::<Timestamp>() else {
        return false;
    };
    // The compatibility timestamp conservatively dates a rotating evidence
    // sweep. Its *old* age alone is not a reason to repeat 32 days of that
    // sweep inline on every historical run. The health and evidence clocks
    // select their own background maintenance when a dated report exists.
    schema_version == crate::SCHEMA_VERSION && at <= now
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: i64) -> Timestamp {
        Timestamp::from_millisecond(ms).unwrap()
    }

    #[test]
    fn repeated_signals_keep_the_first_due_time_and_a_concurrent_signal_survives_publication() {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path();
        let ok = || Ok(());
        record_pending_refresh(journal, at(1000), &ok).unwrap();
        record_pending_refresh(journal, at(5000), &ok).unwrap();
        let path = journal.join(NAME);
        assert_eq!(read(&path).unwrap().pending_since, Some(1000));
        assert!(claim_refresh(journal, at(1000 + BATCH_MS), true, &ok).unwrap() != Claim::None);
        record_pending_refresh(journal, at(2000 + BATCH_MS), &ok).unwrap();
        record_publication(journal, &ok).unwrap();
        let restored = read(&path).unwrap();
        assert_eq!(restored.pending_since, Some(2000 + BATCH_MS));
        assert_eq!(restored.claimed_at, None);
        // A manual refresh covers this final batch without waiting for another
        // incoming signal or submitting a second scheduled full scan.
        assert!(claim_refresh(journal, at(3000 + BATCH_MS), false, &ok).unwrap() != Claim::None);
        record_publication(journal, &ok).unwrap();
        assert_eq!(read(&path).unwrap().pending_since, None);
        assert!(claim_refresh(journal, at(4000 + BATCH_MS), false, &ok).unwrap() == Claim::None);
    }

    #[test]
    fn first_and_damaged_summaries_must_run_inline() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("stats.json");
        let now = Timestamp::now();
        assert!(!usable_saved_report(tmp.path(), now));
        std::fs::write(&path, b"").unwrap();
        assert!(!usable_saved_report(tmp.path(), now));
        let mut value = serde_json::json!({
            "schema_version": crate::SCHEMA_VERSION, "generated_at": now.to_string(), "day_count":0,
            "days":{}, "totals":{}, "heatmap":[], "tokens":{}, "talents":{}, "facets":{},
            "evidence_unreadable_days":[], "segment_fold_failed_days":[], "backlog":{}
        });
        std::fs::write(&path, value.to_string()).unwrap();
        assert!(usable_saved_report(tmp.path(), now));
        value.as_object_mut().unwrap().remove("totals");
        std::fs::write(&path, value.to_string()).unwrap();
        assert!(!usable_saved_report(tmp.path(), now));
    }

    #[test]
    fn historical_stats_mature_idle_journal_recovers_a_missing_report() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let now = Timestamp::now();
        assert!(!full_maintenance_due(root, now).unwrap());
        std::fs::create_dir_all(root.join("chronicle/20200101")).unwrap();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            br#"{"providers":{"active":{"provider":"local"}}}"#,
        )
        .unwrap();
        assert!(full_maintenance_due(root, now).unwrap());
    }

    #[test]
    fn restart_retries_claims_after_a_failed_or_interrupted_scan() {
        let tmp = tempfile::tempdir().unwrap();
        let journal = tmp.path();
        record_pending_refresh(journal, at(1000), &|| Ok(())).unwrap();
        claim_refresh(journal, at(5000), true, &|| Ok(())).unwrap();
        assert!(!full_maintenance_due(journal, at(5001)).unwrap());
        assert!(full_maintenance_due(journal, at(5000 + BATCH_MS)).unwrap());
        assert!(record_publication(journal, &|| Err("stopped".into())).is_err());
        assert!(full_maintenance_due(journal, at(5000 + BATCH_MS)).unwrap());
    }
}
