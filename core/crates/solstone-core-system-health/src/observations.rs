// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Independently dated projections of recent health and all-history evidence.

use std::{fs, io, path::Path};

use jiff::{SignedDuration, Timestamp};
use serde::Serialize;
use serde_json::Value;

use crate::{BacklogView, FUTURE_SKEW_TOLERANCE_MS, parse_summary_time};

pub const HEALTH_OBSERVATION_FILE: &str = "stats-health.json";
pub const EVIDENCE_OBSERVATION_FILE: &str = "stats-evidence.json";
const OBSERVATION_VERSION: u64 = 1;

#[derive(Serialize)]
pub struct HealthObservation<'a> {
    version: u64,
    generated_at: &'a str,
    #[serde(serialize_with = "crate::types::serialize_display_backlog")]
    backlog: &'a BacklogView,
}

impl<'a> HealthObservation<'a> {
    pub fn new(generated_at: &'a str, backlog: &'a BacklogView) -> Self {
        Self {
            version: OBSERVATION_VERSION,
            generated_at,
            backlog,
        }
    }
}

#[derive(Serialize)]
pub struct EvidenceObservation<'a, T> {
    version: u64,
    generated_at: &'a str,
    evidence_unreadable_days: &'a [T],
    segment_fold_failed_days: &'a [String],
}

impl<'a, T> EvidenceObservation<'a, T> {
    pub fn new(generated_at: &'a str, unreadable: &'a [T], failed_folds: &'a [String]) -> Self {
        Self {
            version: OBSERVATION_VERSION,
            generated_at,
            evidence_unreadable_days: unreadable,
            segment_fold_failed_days: failed_folds,
        }
    }
}

fn read_json(path: &Path) -> io::Result<Value> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    // An interrupted or externally replaced report must never let a pipe
    // block a maintenance tick. Bound the read to the observed regular file.
    let bytes = solstone_core_journal_io::read_regular_file_capped(path, metadata.len()).map_err(
        |error| match error {
            solstone_core_journal_io::ReadError::Io { source, .. } => source,
            other => io::Error::new(io::ErrorKind::InvalidData, other.to_string()),
        },
    )?;
    serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn valid_health(value: &Value) -> bool {
    let backlog = &value["backlog"];
    backlog["days"].is_array()
        && backlog["pending_days"].is_u64()
        && backlog["stuck_days"].is_u64()
        && backlog["degraded"].is_boolean()
}

fn valid_evidence(value: &Value) -> bool {
    value["evidence_unreadable_days"]
        .as_array()
        .is_some_and(|rows| {
            rows.iter()
                .all(|row| row["day"].is_string() && row["cause"].is_string())
        })
        && value["segment_fold_failed_days"]
            .as_array()
            .is_some_and(|rows| rows.iter().all(Value::is_string))
}

fn read_projection(path: &Path, valid: fn(&Value) -> bool) -> io::Result<Value> {
    let value = read_json(path)?;
    if value["version"].as_u64() == Some(OBSERVATION_VERSION)
        && value["generated_at"]
            .as_str()
            .and_then(parse_summary_time)
            .is_some()
        && valid(&value)
    {
        Ok(value)
    } else {
        Err(io::Error::from(io::ErrorKind::InvalidData))
    }
}

fn with_legacy(root: &Path, file: &str, valid: fn(&Value) -> bool) -> io::Result<Value> {
    read_projection(&root.join(file), valid).or_else(|projection_error| {
        read_json(&root.join("stats.json")).map_err(|legacy_error| {
            if legacy_error.kind() == io::ErrorKind::NotFound {
                projection_error
            } else {
                legacy_error
            }
        })
    })
}

/// Prefer the recent-health projection. Preserve a legacy document's shape so
/// readers can distinguish missing fields, malformed fields and real zeros.
pub fn read_health_observation(root: &Path) -> io::Result<Value> {
    with_legacy(root, HEALTH_OBSERVATION_FILE, valid_health)
}

pub fn read_evidence_observation(root: &Path) -> io::Result<Value> {
    with_legacy(root, EVIDENCE_OBSERVATION_FILE, valid_evidence)
}

/// Source time of the independent, completed historical observation.
pub fn evidence_checked_at(root: &Path) -> Option<Timestamp> {
    let evidence = read_projection(&root.join(EVIDENCE_OBSERVATION_FILE), valid_evidence).ok()?;
    parse_summary_time(evidence["generated_at"].as_str()?)
}

/// Whether an absent summary is due under the journal's first-night schedule.
pub fn summary_expected(root: &Path, now: Timestamp) -> bool {
    let local = now.to_zoned_datetime(solstone_core_journal_config::owner_zone(root));
    crate::summary_not_yet(root, local.datetime()).is_none()
}

/// Pending or degraded work gets a clock check each quarter hour. Settled
/// work is checked at least every six hours, inside the 36-hour stale bound.
pub fn health_observation_due(root: &Path, now: Timestamp) -> bool {
    health_observation_due_with(root, now, || summary_expected(root, now))
}

pub fn health_observation_due_with(
    root: &Path,
    now: Timestamp,
    expected: impl FnOnce() -> bool,
) -> bool {
    let Ok(value) = read_projection(&root.join(HEALTH_OBSERVATION_FILE), valid_health) else {
        return expected();
    };
    let Some(observed) = value["generated_at"].as_str().and_then(parse_summary_time) else {
        return true;
    };
    let backlog = &value["backlog"];
    let interval = if backlog["degraded"] == true
        || backlog["pending_days"] != 0
        || backlog["stuck_days"] != 0
    {
        SignedDuration::from_mins(15)
    } else {
        SignedDuration::from_hours(6)
    };
    now - observed >= interval
        || observed - now > SignedDuration::from_millis(FUTURE_SKEW_TOLERANCE_MS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn health(generated_at: &str, pending: usize) -> Value {
        json!({"version":1,"generated_at":generated_at,"backlog":{
            "days":[], "pending_days":pending, "stuck_days":0, "degraded":false
        }})
    }

    #[test]
    fn recent_health_and_historical_evidence_keep_independent_dates() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let current = "2026-11-28T12:00:00Z";
        let old = "2026-11-26T12:00:00Z";
        let legacy = json!({"generated_at":old,"backlog":{"pending_days":7},
            "evidence_unreadable_days":[{"day":"20261125","cause":"damaged"}],"segment_fold_failed_days":[]});
        fs::write(root.join("stats.json"), legacy.to_string()).unwrap();
        fs::write(
            root.join(HEALTH_OBSERVATION_FILE),
            health(current, 1).to_string(),
        )
        .unwrap();
        assert_eq!(
            read_health_observation(root).unwrap()["generated_at"],
            current
        );
        assert_eq!(read_evidence_observation(root).unwrap(), legacy);

        let unreadable = [json!({"day":"20261125","cause":"damaged"})];
        let evidence = EvidenceObservation::new(old, &unreadable, &[]);
        fs::write(
            root.join(EVIDENCE_OBSERVATION_FILE),
            serde_json::to_vec(&evidence).unwrap(),
        )
        .unwrap();
        fs::remove_file(root.join("stats.json")).unwrap();
        assert_eq!(
            read_evidence_observation(root).unwrap()["generated_at"],
            old
        );
        assert_eq!(
            read_health_observation(root).unwrap()["backlog"]["pending_days"],
            1
        );
    }

    #[test]
    fn unsupported_or_unreadable_projections_use_legacy_without_claiming_no_damage() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(
            read_health_observation(root).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        let legacy = json!({"generated_at":"2026-11-28T12:00:00Z","backlog":{"degraded":true}});
        fs::write(root.join("stats.json"), legacy.to_string()).unwrap();
        fs::write(root.join(HEALTH_OBSERVATION_FILE), b"{").unwrap();
        assert_eq!(read_health_observation(root).unwrap(), legacy);
        fs::write(root.join(EVIDENCE_OBSERVATION_FILE),
            br#"{"version":1,"generated_at":"2026-11-28T12:00:00Z","evidence_unreadable_days":null,"segment_fold_failed_days":[]}"#).unwrap();
        assert_eq!(read_evidence_observation(root).unwrap(), legacy);
        let mut newer = health("2026-11-28T12:00:00Z", 0);
        newer["version"] = json!(2);
        fs::write(root.join(HEALTH_OBSERVATION_FILE), newer.to_string()).unwrap();
        assert_eq!(read_health_observation(root).unwrap(), legacy);
        fs::remove_file(root.join("stats.json")).unwrap();
        assert_eq!(
            read_health_observation(root).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn quiet_maintenance_observes_the_first_night_and_ages_its_own_snapshot() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let stamp = "2026-11-28T12:00:00Z";
        let observed: Timestamp = stamp.parse().unwrap();
        assert!(!health_observation_due(root, observed));
        let file = root.join(HEALTH_OBSERVATION_FILE);
        fs::write(&file, health(stamp, 1).to_string()).unwrap();
        assert!(!health_observation_due(
            root,
            observed + SignedDuration::from_mins(14)
        ));
        assert!(health_observation_due(
            root,
            observed + SignedDuration::from_mins(15)
        ));
        fs::write(&file, health(stamp, 0).to_string()).unwrap();
        assert!(!health_observation_due(
            root,
            observed + SignedDuration::from_hours(5)
        ));
        assert!(health_observation_due(
            root,
            observed + SignedDuration::from_hours(6)
        ));
        assert!(health_observation_due(
            root,
            observed - SignedDuration::from_hours(1)
        ));
    }
}
