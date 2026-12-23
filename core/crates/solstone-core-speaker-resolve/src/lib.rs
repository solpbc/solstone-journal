// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Entity-backed speaker-attribution resolution.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

pub mod activity_reresolution;
pub mod admission;
pub mod artifact_wipe;
mod attribution_policy;
pub mod audio_sample;
pub mod backfill;
pub mod backfill_coordinator;
pub mod backfill_operations;
pub mod bootstrap;
pub mod candidate_pair_suggestions;
pub mod candidate_tracker;
pub mod direct_voiceprints;
pub mod discovery_cache;
pub mod discovery_helper;
pub mod discovery_scan;
pub mod eligibility;
pub mod evidence;
pub mod glow;
pub mod identify_cluster;
pub mod identify_forward_phases;
pub mod identify_operations;
pub mod identify_target;
pub mod identify_undo;
pub mod identify_undo_phases;
pub mod keep_separate;
pub mod layer1;
pub mod layer2;
pub mod layer3;
mod long_job;
pub mod name_variant_scan;
pub mod owner_admission;
pub mod owner_candidate;
pub mod owner_candidate_hydrate;
pub mod owner_centroid;
pub mod owner_contamination_screen;
pub mod owner_detection;
pub mod owner_line_labels;
pub mod owner_provisional;
pub mod owner_voice;
pub mod page_names;
pub mod pair_answers;
pub mod repair_coordinator;
pub mod repair_inventory;
pub mod repair_operations;
pub mod resolve;
pub mod retired_model;
pub mod retroactive_confirm;
pub mod segment_catalog;
pub mod speaker_candidate_pair_review_candidates;
pub mod speaker_review_candidates;
pub mod speakers_trash;
mod taught_lines;
mod training_labels;
pub mod transcribed_clusters;
pub mod voice_members;
pub mod voice_tags;
pub mod voiceprint_accumulation;
pub mod voiceprint_centroid;
pub mod voiceprint_evidence;
pub mod voiceprint_metadata;
mod voiceprint_playback;
#[cfg(test)]
mod zip_names;

pub use owner_admission::OWNER_IDENTITY_INVALID_REASON;

/// Clean up speaker-side open review candidates and discovery-cluster caches
/// referencing an entity that was just detached to the trash.
pub fn cleanup_entity_references_on_detach(journal_root: &std::path::Path, entity_id: &str) {
    if let Err(error) =
        speaker_review_candidates::remove_open_candidates_for_entity(journal_root, entity_id)
    {
        log::warn!("trash: {entity_id}'s open speaker review candidates weren't removed: {error}");
    }
    if let Err(error) =
        discovery_cache::prune_discovery_clusters_for_entity(journal_root, entity_id)
    {
        log::warn!("trash: {entity_id}'s discovery cluster references weren't pruned: {error}");
    }
}

/// Resolve a speaker record's segment using the legacy rule where `_default` denotes direct layout.
///
/// This is a historical `_default` -> Direct decoder only. New code must use
/// `crate::segment_catalog::resolve_exact`, `crate::segment_catalog::catalog_day`,
/// or `solstone_core_journal_io::resolve_segment_locator_exact`.
pub fn segment_path(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: &str,
    create: bool,
) -> Result<std::path::PathBuf, solstone_core_journal_io::PathError> {
    use solstone_core_journal_io::PathError;
    use solstone_core_segment::{SegmentDir, SegmentError};
    let directory =
        SegmentDir::resolve(journal, day, segment, stream).map_err(|error| match error {
            SegmentError::Path(error) => error,
            SegmentError::StreamInput(message) => PathError::InvalidRelativePath {
                rel: format!("{day}/{stream}/{segment}"),
                message,
            },
            other => PathError::Io {
                path: journal.to_path_buf(),
                source: std::io::Error::other(other),
            },
        })?;
    let path = directory.path().to_path_buf();
    if create {
        std::fs::create_dir_all(&path).map_err(|source| PathError::Io {
            path: path.clone(),
            source,
        })?;
    }
    Ok(path)
}
