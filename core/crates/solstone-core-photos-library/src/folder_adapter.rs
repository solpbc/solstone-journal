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
//!   `caption`, `keywords`, and `capture_time` with `CaptureTimeProvenance::Sidecar`)
//!   when [`SidecarPairingState::Ambiguous`], while preserving embedded XMP/EXIF
//!   metadata on the same file.
//! - Degrades malformed capture timestamps (such as `"0000:00:00 00:00:00"` or
//!   `"2026-02-30T12:00:00"`) to missing rather than epoch `0`.
//! - Passes [`solstone_core_format::photo_collection::CloudAvailability`]
//!   straight through so cloud-only placeholders go through metadata selection
//!   without opening or hydrating bytes.

use std::collections::BTreeSet;

use solstone_core_format::photo_collection::{
    CandidateAuthorship, FolderInterpretation, FolderOriginSignal, FolderPhotoCandidate,
    MetadataProvenance, SidecarPairingState, XmpRatingClass, classify_xmp_rating,
};

use crate::evidence::{adapt_capture_time, adapt_location};
use crate::geo::GeoResolver;
use crate::selection::{
    PhotoSelectionOutput, SelectionCandidate, UndatedPolicy, select_candidates,
};
use crate::types::{OwnerCorrections, SelectionConfig};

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

    SelectionCandidate {
        id: cand.candidate_id.clone(),
        cloud_id: None,
        media_type: cand.media_type.clone(),
        capture_time: adapt_capture_time(&cand.capture_time, sidecar_ambiguous),
        location: adapt_location(cand.location.as_ref()),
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
    owner_zone: &str,
    resolver: &GeoResolver,
) -> PhotoSelectionOutput {
    let adapted = adapt_folder_candidates(candidates, interpretation);
    select_candidates(
        &adapted,
        config,
        corrections,
        UndatedPolicy::LeaveOutForReview,
        owner_zone,
        resolver,
    )
}
