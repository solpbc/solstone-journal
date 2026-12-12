// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared evidence validation for file and export photo inventories.

use crate::geo::parse_rfc3339_timestamp;
use crate::selection::CandidateCaptureTime;
use crate::types::AssetLocation;
use solstone_core_format::photo_collection::{
    CandidateLocation, CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance,
};

pub(crate) fn adapt_location(location: Option<&CandidateLocation>) -> Option<AssetLocation> {
    location.and_then(|l| {
        if l.latitude.is_finite()
            && l.longitude.is_finite()
            && (-90.0..=90.0).contains(&l.latitude)
            && (-180.0..=180.0).contains(&l.longitude)
        {
            Some(AssetLocation {
                latitude: l.latitude,
                longitude: l.longitude,
                horizontal_accuracy_m: l.horizontal_accuracy_m,
                altitude: l.altitude,
            })
        } else {
            None
        }
    })
}

fn parse_strict_civil_datetime(
    raw: &str,
    precision: CaptureTimePrecision,
) -> Option<jiff::civil::DateTime> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    // Reject explicit offsets on inputs declared as bare local wall times.
    if trimmed.ends_with('Z') || trimmed.ends_with('z') {
        return None;
    }
    if let Some(after_date) = trimmed.get(10..)
        && (after_date.contains('+') || after_date.contains('-'))
    {
        return None;
    }
    let dt = match precision {
        CaptureTimePrecision::Day => {
            if trimmed.len() != 10 {
                return None;
            }
            let date = trimmed.parse::<jiff::civil::Date>().ok()?;
            date.at(0, 0, 0, 0)
        }
        CaptureTimePrecision::Minute => {
            let normalized = if trimmed.len() == 16 {
                format!("{trimmed}:00")
            } else {
                trimmed.to_owned()
            };
            let parsed = normalized.parse::<jiff::civil::DateTime>().ok()?;
            parsed.date().at(parsed.hour(), parsed.minute(), 0, 0)
        }
        CaptureTimePrecision::Second => trimmed.parse::<jiff::civil::DateTime>().ok()?,
    };
    if dt.year() <= 0 {
        return None;
    }
    Some(dt)
}

pub(crate) fn adapt_capture_time(
    evidence: &CaptureTimeEvidence,
    sidecar_ambiguous: bool,
) -> CandidateCaptureTime {
    let missing = CandidateCaptureTime::Missing {
        legacy_raw: None,
        legacy_ts: 0.0,
    };
    match evidence {
        CaptureTimeEvidence::Missing => missing,
        CaptureTimeEvidence::ExactInstant {
            instant,
            recorded_offset_seconds,
            precision,
            provenance,
        } => {
            if sidecar_ambiguous && *provenance == CaptureTimeProvenance::Sidecar {
                return missing;
            }
            if let Some(off) = recorded_offset_seconds
                && jiff::tz::Offset::from_seconds(*off).is_err()
            {
                return missing;
            }
            let Some(timestamp) = parse_rfc3339_timestamp(instant) else {
                return missing;
            };
            let year = jiff::tz::Offset::UTC.to_datetime(timestamp).year();
            if year <= 0 {
                return missing;
            }
            CandidateCaptureTime::ExactInstant {
                raw: instant.trim().to_owned(),
                timestamp,
                recorded_offset_seconds: *recorded_offset_seconds,
                precision: *precision,
            }
        }
        CaptureTimeEvidence::LocalWallTime {
            local,
            precision,
            provenance,
        } => {
            if sidecar_ambiguous && *provenance == CaptureTimeProvenance::Sidecar {
                return missing;
            }
            let Some(datetime) = parse_strict_civil_datetime(local, *precision) else {
                return missing;
            };
            CandidateCaptureTime::LocalWallTime {
                datetime,
                precision: *precision,
            }
        }
    }
}
