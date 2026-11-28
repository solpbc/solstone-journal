// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;

use jiff::Timestamp;
use solstone_core_journal_io::{JournalRoot, LockOptions, hold_lock_bound_checked};
use solstone_core_system_health::{
    HEALTH_OBSERVATION_FILE, HealthObservation, health_observation_due,
};

use crate::{BacklogViewReader, FilesystemBacklogViewReader, publication::StatsPublication};

/// Refresh just the recent working window, without changing the date of an
/// all-history evidence sweep or of the compatibility report.
pub fn update_health_observation_checked(
    journal: &Path,
    now: Timestamp,
    talent_root: &Path,
    apps_root: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    let root = JournalRoot::open(journal).map_err(|error| error.to_string())?;
    let checked = || {
        checkpoint()?;
        root.revalidate_canonical_binding()
            .map_err(|error| error.to_string())
    };
    let _scan = hold_lock_bound_checked(
        &root,
        std::ffi::OsStr::new("stats.json"),
        root.canonical_path(),
        LockOptions {
            mode: Some(0o600),
            ..Default::default()
        },
        false,
        &checked,
    )
    .map_err(|error| error.to_string())?;
    checked()?;
    if !health_observation_due(root.canonical_path(), now) {
        return Ok(());
    }
    let publication = StatsPublication::open(
        &root.canonical_path().join(HEALTH_OBSERVATION_FILE),
        &checked,
    )
    .map_err(|error| error.to_string())?;
    let backlog = FilesystemBacklogViewReader
        .read_backlog_view(root.canonical_path(), now, talent_root, apps_root)
        .map_err(|error| error.to_string())?;
    let generated_at = solstone_core_time::rfc3339(
        now,
        jiff::tz::Offset::UTC,
        solstone_core_time::Precision::Micros,
        false,
    );
    publication
        .json(&HealthObservation::new(&generated_at, &backlog), &checked)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn quiet_refresh_writes_only_recent_health_and_retains_the_last_completed_read_on_stop() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let now: Timestamp = "2026-11-28T12:00:00Z".parse().unwrap();
        let health = root.join(HEALTH_OBSERVATION_FILE);
        let report = root.join("stats.json");
        let evidence = root.join(solstone_core_system_health::EVIDENCE_OBSERVATION_FILE);
        let refresh = |at, checkpoint: &dyn Fn() -> Result<(), String>| {
            update_health_observation_checked(
                root,
                at,
                &root.join("talents"),
                &root.join("apps"),
                checkpoint,
            )
        };
        refresh(now, &|| Ok(())).unwrap();
        assert!(!health.exists());
        assert!(!report.exists());

        let previous = br#"{"generated_at":"2026-11-24T12:00:00Z","backlog":{"days":[]}}"#;
        fs::write(&report, previous).unwrap();
        fs::write(&evidence, b"separate historical check").unwrap();
        fs::create_dir_all(root.join("chronicle/20261125")).unwrap();
        refresh(now, &|| Ok(())).unwrap();
        let bytes = fs::read(&health).unwrap();
        let compact: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(compact["backlog"]["days"][0]["day"], "20261125");
        assert!(
            compact["backlog"]["days"][0]
                .get("daily_coverage")
                .is_none()
        );
        assert_eq!(fs::read(&report).unwrap(), previous);
        assert_eq!(fs::read(&evidence).unwrap(), b"separate historical check");
        refresh(now + jiff::SignedDuration::from_mins(1), &|| Ok(())).unwrap();
        assert_eq!(fs::read(&health).unwrap(), bytes);
        assert!(
            refresh(now + jiff::SignedDuration::from_hours(8), &|| Err(
                "stopped".into()
            ))
            .is_err()
        );
        assert_eq!(fs::read(&health).unwrap(), bytes);
    }
}
