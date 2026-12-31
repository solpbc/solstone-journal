// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Entity identity, matching primitives, durable-store access, and mutation-support plumbing.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

mod ambiguity;
mod archive_dedupe;
mod resolution;
mod review_owner;
mod store;
mod trust_lock;

pub use ambiguity::ambiguity_id;
pub use archive_dedupe::{archive_dedupe_akas, archive_dedupe_emails, archive_dedupe_observations};
pub use resolution::{
    ActivityName, EntityResolution, EntityResolutionEntity, EntityResolutionError,
    EntityResolutionOutcome, ResolutionCandidate, activity_name, activity_name_with_polite_meta,
    answered_or_survivor, possible_person_origin, record_entity_resolution,
    record_entity_resolution_checked, record_entity_resolution_from_name_evidence,
    record_entity_resolution_from_name_evidence_with_polite_meta,
    record_entity_resolution_with_polite_meta, resolve_activity_name,
    resolve_name_evidence_ruling_out,
};
pub use review_owner::{ReviewOwnerConflictKind, ReviewOwnerError};
pub use solstone_core_entity_matching::{
    NameOf, PLACE_TYPE, PoliteCandidateMeta, PoliteGuards, canonical_entity_type, entity_id_for,
    id_name_slug, is_place_id, types_apart,
};
pub use solstone_core_journal_io::FileLock;
pub use solstone_core_journal_io::LockError;
pub use solstone_core_journal_io::LockTimeout;
pub use solstone_core_journal_io::MalformedPolicy;
pub use store::faceprints;
pub use store::facet_links;
pub use store::hidden_names;
pub use store::keep_separate;
pub use store::linkedin;
pub use store::pair_refusals::{self, PairRefusals, RefusalStore};
pub use store::{
    AmbiguityChoiceEntity, AmbiguityChoiceRequest, AmbiguityGroupResolveRequest,
    AmbiguityObservation, CanonicalKeyField, CensusEntity, ChosenEntity, ConfirmedMerges,
    ENTITY_REVIEW_POLICY_VERSION, EncoderIdentity, EntityAmbiguityRemovalReport,
    EntityAmbiguityRescopeError, EntityAmbiguityRescopeReport, EntityEdgeAlias,
    EntityIdentityGroupMap, EntityIdentityMap, EntityIdentityRepairError,
    EntityIdentityRepairGuard, EntityIdentityRepairRefusal, EntityIdentityRepairReport,
    EntityIdentityRepairSkip, EntityIdentityRepairSkipReason, EntityLabel, EntityLifecycleError,
    EntityMergeError, EntityMergeOpenClass, EntityMergeOptions, EntityMergePreview,
    EntityMergeRefusal, EntityMergeReport, EntityOperationContext, EntityOperationKind,
    EntityReviewCandidateError, EntitySaveError, EntitySaveResult, EntityStoreError,
    EntityWriteError, HistoryEntry, HistoryEvent, IdentityCensus, IdentityMapLoser,
    IdentityMapLoserReason, IdentityObservation, IdentitySnapshot, IncomingObservationRow,
    JournalEntity, LABEL_MAX_CHARS, LabelTooLong, LiveTypes, MergeLogRow, MergedEntity,
    NamedIdentityGroups, ObservationChange, ObservationEntityResolution, ObservationErrorSource,
    ObservationLookup, ObservationLookupError, ObservationOperationCounts, ObservationPage,
    ObservationPageItem, ObservationParseSource, ObservationReadOrder, ObservationReadQuery,
    ObservationRow, ObservationStoreError, ObservationSummary, ObservationWriteError,
    ObservationWriteOutcome, PREFIX_CUTOFF, ParsedObservations, PreparedHistoryEvent,
    PreparedHistoryOutcome, PreparedIdentityChange, PreparedMergeProposals,
    PreparedObservationBatch, PreparedReconcileFailure, RETIRED_ENTITIES_FILE,
    REVIEW_SWEEP_RECEIPT_RELATIVE_PATH, ResolvedEntityIdentities, Retired, RetiredEntities,
    RetiredState, ReviewRestoreTarget, TYPO_FLOOR, TakenVoiceprint, VoiceprintArchive,
    VoiceprintEnvelope, VoiceprintItem, VoiceprintKey, VoiceprintNpzError,
    VoiceprintOperationError, VoiceprintRecording, VoiceprintRemoval, VoiceprintRemovalReport,
    VoiceprintSkipReasons, accept_merge_candidate, add_observation, add_observation_for_entity,
    adopt_configured_principal, ambiguity_group_revision, append_moved_observation_locked,
    apply_merge_candidate_review_policy, apply_merged_label, apply_observation_change,
    apply_ops_to_parsed, becomes_journal_principal, classify_prepared_history,
    cmp_composite_then_key, commit_entity_merge, commit_entity_merge_attributed,
    count_observations, create_journal_entity, damaged_record_detail, delete_entity_directory,
    dismiss_ambiguity, dismiss_merge_candidate, edit_observation_by_owner,
    ensure_configured_principal, entity_edge_aliases, entity_identity_destination_occupied,
    entity_identity_files, entity_identity_path, entity_is_hidden, entity_is_hide_protected,
    entity_label, entity_last_active_day, entity_last_active_ts, entity_matches_identity_name,
    entity_memory_path, entity_merge_open_class, entity_merge_recovery_pending,
    entity_merge_row_key, entity_path, entity_type_is_person, entity_type_is_place,
    entity_voiceprints_path, every_journal_entity, every_journal_entity_with_resolved_identities,
    extract_identity_names_and_emails_from_config, facet_entity_observations_path,
    find_active_recorded_merge, fresh_entity_id, fresh_entity_id_excluding,
    guard_restore_does_not_cross_merge, guard_visible_event_collision, guess_stream_layout,
    has_journal_principal, hidden_participation_entity_ids, hidden_participation_ids_for_live,
    identity_is_principal, identity_name_restore_allowed, identity_names, is_admissible_person,
    is_journal_label_event, is_non_entity_person_label, is_placeholder_name,
    is_placeholder_name_or_slug, is_placeholder_query, is_valid_entity_type, journal_day_start_ms,
    journal_identity_emails, journal_identity_names, journal_identity_names_and_emails,
    journal_label_text, journal_principal_entry, json_i64, last_active_day_for_ts,
    linked_entity_ids, list_facet_entity_directories, live_journal_entities,
    live_journal_entities_with_malformed_check, live_merge_successor, live_merge_successor_in,
    load_all_journal_entities, load_all_journal_entities_in, load_entity_voiceprints_file,
    load_existing_voiceprint_keys, load_journal_polite_guards, load_merge_candidates,
    load_merge_candidates_for_display, load_merge_candidates_strict, load_observations_for_query,
    load_resolved_ambiguity_choice, merged_away, merged_successor, normalize_embedding,
    normalize_observation_content, notify_entity_change, observation_day_counts,
    observation_protected, observation_summary, observe_contained_entity_identity,
    observe_entity_identity, own_entity_id, owner_name_configured, parse_observation_content,
    parse_observation_file, parse_retired_entities, polite_guards_from_entities,
    polite_guards_from_identities, polite_guards_from_resolved, prepare_identity_changes,
    prepare_merge_proposals, preview_entity_merge, principal_from_live_entities,
    prune_removed_recording_voiceprints, publish_identity_change, publish_merge_proposals,
    put_back_recording_voiceprints, read_ambiguities, read_entity_identity,
    read_identity_group_map, read_identity_map, read_journal_principal, read_live_observations,
    read_merge_log, read_named_identity_groups, read_parsed_observations, read_prepared_history,
    read_retired_entities, read_visible_history, read_voiceprints_npz, reconcile_prepared_history,
    reconcile_prepared_history_reporting, record_ambiguity_choice, record_ambiguity_group_choice,
    record_ambiguity_observation, record_ambiguity_observation_checked,
    record_ambiguity_observations, record_deleted_entity, record_merge_candidate,
    record_merge_candidate_checked, record_observation_ops_strict, recording_voiceprints,
    recover_interrupted_entity_merge, refresh_entity_review_policy,
    remove_entity_ambiguity_references, remove_entity_ambiguity_references_keeping,
    remove_voiceprints_by_key, remove_voiceprints_by_key_in_dir, repair_entity_identities,
    rescope_facet_ambiguities, resolve_entity_dir, resolve_observation_entity_dir,
    resolve_observation_entity_dir_with_resolved_ids, restore_entity_ambiguity_references,
    restore_identity_snapshot, restore_journal_entity_version, restore_review,
    retire_moved_observation_locked, retire_obsolete_identity_map_cache, retired_record_damage,
    retired_state, retry_add_for_test, retry_record_for_test, review_names_entity,
    rewrite_voiceprint_metadata, same_observation_day, save_entity_identity,
    save_entity_identity_in_folder, save_entity_identity_with_map, save_voiceprints_batch,
    save_voiceprints_batch_checked, saved_stream_layout, scan_identity_census,
    serialize_observation_rows, set_observation_hidden_by_owner, set_owner_label,
    standing_merge_for_suggestion, sweep_entity_review_policy, sync_configured_principal,
    take_recording_voiceprints, try_load_entity_voiceprints_file,
    try_load_entity_voiceprints_in_dir, unblock_journal_entity, unrecognized_entity_files,
    unresolved_encoder, validate_review_object, voiceprint_key_from_metadata, write_journal_label,
};
pub use store::{
    DiscoveredMergeCandidate, record_discovered_merge_candidates, remove_open_merge_candidates_for,
};
pub use trust_lock::{
    EntityTrustLock, EntityTrustLockError, FacetTrustLock, FacetTrustLockError, TrustLockError,
    after_entity_trust_released, hold_entity_trust_lock, hold_entity_trust_lock_raw_for_test,
    hold_facet_trust_lock, hold_facet_trust_lock_raw_for_test, hold_facet_trust_lock_with_options,
    try_hold_entity_trust_lock,
};

#[cfg(any(test, feature = "test-hooks"))]
pub use store::test_counters::test_instrumentation;
#[cfg(any(test, feature = "test-hooks"))]
pub use store::test_counters::test_instrumentation::{
    ambiguity_rewrite_count, entities_dir_listing_count, identity_read_count,
    increment_entities_dir_listing, increment_identity_read, increment_relationship_read,
    increment_visible_history_read, relationship_read_count_for_path, reset_test_counters,
    total_relationship_read_count, total_visible_history_read_count, visible_history_read_count,
};
#[cfg(any(test, feature = "test-hooks"))]
pub use store::test_refusals;

#[cfg(test)]
pub(crate) use store::{
    save_entity_identity_with_timeout, set_forced_history_apply_failure,
    set_forced_identity_write_failure, set_repair_identity_write_failure_on_attempt,
    write_history_event_json_for_test,
};

#[cfg(test)]
mod facet_links_tests;
#[cfg(test)]
mod fixture_tests;
#[cfg(test)]
mod hidden_names_tests;
#[cfg(test)]
mod label_tests;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod link_folder_hidden_tests;
#[cfg(test)]
mod merge_tests;
#[cfg(test)]
mod resolution_tests;
#[cfg(test)]
mod review_candidate_tests;
#[cfg(test)]
mod store_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod trust_lock_tests;
#[cfg(test)]
mod voiceprint_tests;

#[cfg(feature = "test-hooks")]
pub type MergeFailureInjectorForTest = dyn Fn(&str, usize) -> bool;

/// Exercise merge interruption boundaries from the component test harness.
#[cfg(feature = "test-hooks")]
pub fn commit_entity_merge_with_injector_for_test(
    journal: &std::path::Path,
    source_id: &str,
    target_id: &str,
    options: EntityMergeOptions,
    fallback_encoder: &EncoderIdentity,
    injector: Option<&MergeFailureInjectorForTest>,
) -> Result<EntityMergeReport, EntityMergeError> {
    store::merge::commit_entity_merge_with_injector(
        journal,
        source_id,
        target_id,
        options,
        fallback_encoder,
        injector,
    )
}

/// Choices for a new type. Historical records can contain other labels.
pub const ENTITY_TYPES: [&str; 5] = ["Person", "Company", "Project", "Tool", "Place"];

/// Whether the journal itself saves entities of this type from what it reads.
pub fn is_saved_type(entity_type: &str) -> bool {
    ENTITY_TYPES.contains(&entity_type)
}
