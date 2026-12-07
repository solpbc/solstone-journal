// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Watched-folder input adapter for the shared source-neutral photo selector.
//!
//! Translates [`FolderPhotoCandidate`] evidence truthfully into
//! [`SelectionCandidate`] records:
//! - Never treats `camera_make`, `camera_model`, `label`, `file_modified_at`,
//!   or year/month path components as authorship, owner mark, album membership,
//!   or capture date.
//! - Drops every sidecar-derived field (`rating` positive AND negative,
//!   `caption`, `keywords`, and `capture_time` with [`CaptureTimeProvenance::Sidecar`])
//!   when [`SidecarPairingState::Ambiguous`], while preserving embedded XMP/EXIF
//!   metadata on the same file.
//! - Degrades malformed capture timestamps (such as `"0000:00:00 00:00:00"` or
//!   `"2026-02-30T12:00:00"`) to missing rather than epoch `0`.
//! - Passes [`solstone_core_format::photo_collection::CloudAvailability`]
//!   straight through so cloud-only placeholders go through metadata selection
//!   without opening or hydrating bytes.

use std::collections::BTreeSet;

use solstone_core_format::photo_collection::{
    CandidateAuthorship, CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance,
    FolderInterpretation, FolderOriginSignal, FolderPhotoCandidate, MetadataProvenance,
    SidecarPairingState, XmpRatingClass, classify_xmp_rating,
};

use crate::geo::{GeoResolver, parse_rfc3339_timestamp};
use crate::selection::{
    CandidateCaptureTime, PhotoSelectionOutput, SelectionCandidate, UndatedPolicy,
    select_candidates,
};
use crate::types::{AssetLocation, OwnerCorrections, SelectionConfig};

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

fn adapt_capture_time(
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

/// Adapt watched-folder photo candidates into source-neutral [`SelectionCandidate`]s.
#[must_use]
pub fn adapt_folder_candidates(
    candidates: &[FolderPhotoCandidate],
    interpretation: FolderInterpretation,
) -> Vec<SelectionCandidate> {
    candidates
        .iter()
        .map(|c| adapt_one(c, interpretation))
        .collect()
}

fn adapt_one(
    cand: &FolderPhotoCandidate,
    interpretation: FolderInterpretation,
) -> SelectionCandidate {
    let sidecar_ambiguous = cand.sidecar == SidecarPairingState::Ambiguous;
    let is_trusted_field =
        |prov: MetadataProvenance| !(sidecar_ambiguous && prov == MetadataProvenance::SidecarXmp);

    let (authorship, anchors_own_context) = match cand.origin_signal {
        FolderOriginSignal::TrustedCameraFolder => (CandidateAuthorship::ConfirmedOwn, true),
        FolderOriginSignal::None => match interpretation {
            FolderInterpretation::PersonalPhotoCollection => {
                (CandidateAuthorship::PersonalCollection, false)
            }
            FolderInterpretation::Mixed => (CandidateAuthorship::Uncertain, false),
        },
    };

    let mut marks = Vec::new();
    if cand.favorite {
        marks.push("favorite".to_owned());
    }
    if cand.edited {
        marks.push("edited".to_owned());
    }

    let mut rejected_rating = false;
    if let Some(rated) = &cand.rating
        && is_trusted_field(rated.provenance)
    {
        match classify_xmp_rating(Some(rated.value)) {
            XmpRatingClass::Positive => marks.push("rating".to_owned()),
            XmpRatingClass::Rejected => rejected_rating = true,
            XmpRatingClass::Unrated | XmpRatingClass::Invalid => {}
        }
    }

    if let Some(cap) = &cand.caption
        && is_trusted_field(cap.provenance)
        && !cap.value.trim().is_empty()
    {
        marks.push("caption".to_owned());
    }

    if cand
        .keywords
        .iter()
        .any(|kw| is_trusted_field(kw.provenance) && !kw.value.trim().is_empty())
    {
        marks.push("keywords".to_owned());
    }

    let album_ids: Vec<String> = cand
        .album_ids
        .iter()
        .filter(|a| !a.trim().is_empty())
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if !album_ids.is_empty() {
        marks.push("user_album".to_owned());
    }

    let location = cand.location.as_ref().and_then(|l| {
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
    });

    SelectionCandidate {
        id: cand.candidate_id.clone(),
        cloud_id: None,
        media_type: cand.media_type.clone(),
        capture_time: adapt_capture_time(&cand.capture_time, sidecar_ambiguous),
        location,
        authorship,
        anchors_own_context,
        hidden: cand.hidden,
        screenshot: cand.screenshot,
        rejected_rating,
        base_owner_marks: marks,
        correction_album_ids: album_ids,
        burst_identifier: cand.burst_identifier.clone(),
        represents_burst: cand.represents_burst,
        burst_selection: cand.burst_selection,
        availability: cand.availability,
        exclusion_detail: None,
    }
}

/// Adapt watched-folder photo candidates and execute the shared selector under
/// [`UndatedPolicy::LeaveOutForReview`].
#[must_use]
pub fn select_folder_candidates(
    candidates: &[FolderPhotoCandidate],
    interpretation: FolderInterpretation,
    config: &SelectionConfig,
    corrections: &OwnerCorrections,
    resolver: &GeoResolver,
) -> PhotoSelectionOutput {
    let adapted = adapt_folder_candidates(candidates, interpretation);
    select_candidates(
        &adapted,
        config,
        corrections,
        UndatedPolicy::LeaveOutForReview,
        resolver,
    )
}
