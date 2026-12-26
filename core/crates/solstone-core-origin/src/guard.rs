// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Refuse-by-default origin retention decisions.

use std::collections::{BTreeMap, BTreeSet};

use crate::pins::{
    OriginPin, PinsError, head_origin_pins, historical_origin_pins, supported_release_versions,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinOwner {
    Release(String),
    HeadUnreleased,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PruneAssessment {
    Prunable,
    PinnedBy { owners: Vec<PinOwner> },
    Unknown,
}

#[derive(Debug)]
pub enum GuardError {
    Pins(PinsError),
    Refused {
        origin_key: String,
        assessment: PruneAssessment,
    },
}

// Operator approval was given for de-publication of this one pre-v2 archive on 2026-09-28.
// Other v1 pins remain protected; all v2+ pins remain protected.
pub(crate) const APPROVED_PRE_V2_DEPUBLICATION: &str =
    "providers/nvattest/libnvat-linux-x86_64-1.2.2-sol.1-archive.tar.xz";

pub(crate) fn filter_supported_for_current_policy(
    origin_key: &str,
    supported: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut filtered = supported.clone();
    if origin_key == APPROVED_PRE_V2_DEPUBLICATION {
        filtered.retain(|version| {
            version
                .split_once('.')
                .and_then(|(major, _)| major.parse::<u64>().ok())
                .is_none_or(|major| major >= 2)
        });
    }
    filtered
}

/// Production composition: preserve all historical pins except pre-v2 pins
/// for the one archive explicitly approved for de-publication.
pub fn assess_prune_with_current_support(origin_key: &str) -> Result<PruneAssessment, GuardError> {
    let supported = filter_supported_for_current_policy(origin_key, &supported_release_versions()?);
    assess_prune(origin_key, &supported)
}

/// Assess a caller-supplied release set. Production reaches this only through
/// `assess_prune_with_current_support`; it is exposed for policy tests.
pub(crate) fn assess_prune(
    origin_key: &str,
    supported_releases: &BTreeSet<String>,
) -> Result<PruneAssessment, GuardError> {
    let historical = historical_origin_pins()?;
    let head = head_origin_pins()?;
    Ok(assess_prune_from_inputs(
        origin_key,
        supported_releases,
        &historical,
        &head,
    ))
}

pub(crate) fn assess_prune_from_inputs(
    origin_key: &str,
    supported_releases: &BTreeSet<String>,
    historical: &BTreeMap<String, Vec<OriginPin>>,
    head: &[OriginPin],
) -> PruneAssessment {
    let mut universe = BTreeMap::<String, Vec<PinOwner>>::new();
    for (release, pins) in historical {
        for pin in pins {
            let owners = universe.entry(pin.origin_key.clone()).or_default();
            if supported_releases.contains(release) {
                owners.push(PinOwner::Release(release.clone()));
            }
        }
    }
    for pin in head {
        universe
            .entry(pin.origin_key.clone())
            .or_default()
            .push(PinOwner::HeadUnreleased);
    }
    match universe.get(origin_key) {
        None => PruneAssessment::Unknown,
        Some(owners) if owners.is_empty() => PruneAssessment::Prunable,
        Some(owners) => PruneAssessment::PinnedBy {
            owners: owners.clone(),
        },
    }
}

impl std::fmt::Display for GuardError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pins(error) => error.fmt(formatter),
            Self::Refused {
                origin_key,
                assessment: PruneAssessment::PinnedBy { owners },
            } => write!(
                formatter,
                "refusing to prune {origin_key}: pinned by {}",
                owners
                    .iter()
                    .map(PinOwner::display_name)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Refused { origin_key, .. } => {
                write!(
                    formatter,
                    "refusing to prune {origin_key}: unknown origin key"
                )
            }
        }
    }
}

impl std::error::Error for GuardError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Pins(error) => Some(error),
            Self::Refused { .. } => None,
        }
    }
}

impl From<PinsError> for GuardError {
    fn from(error: PinsError) -> Self {
        Self::Pins(error)
    }
}

impl PinOwner {
    fn display_name(&self) -> &str {
        match self {
            Self::Release(version) => version,
            Self::HeadUnreleased => "HEAD (unreleased)",
        }
    }
}

pub fn require_prunable(origin_key: &str) -> Result<(), GuardError> {
    let assessment = assess_prune_with_current_support(origin_key)?;
    if assessment == PruneAssessment::Prunable {
        Ok(())
    } else {
        Err(GuardError::Refused {
            origin_key: origin_key.to_owned(),
            assessment,
        })
    }
}
