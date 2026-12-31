// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable read and write access to journal entity state.

mod ambiguity;
mod census;
mod create;
mod derived;
mod entity_paths;
mod error;
pub mod faceprints;
mod folder_contents;
mod history;
mod identity;
mod journal_entities;
mod label;
mod lifecycle;
pub mod linkedin;
mod map;
pub(crate) mod merge;
mod merge_names;
mod merge_rollback;
#[cfg(all(test, unix))]
pub(crate) use merge_rollback::with_source_sync_failure;
pub mod facet_links;
pub mod hidden_names;
pub mod keep_separate;
pub mod observations;
pub mod pair_refusals;
mod paths;
mod reconcile;
mod repair;
pub(crate) mod retired;
pub(crate) mod review_candidates;
pub mod review_policy;
#[cfg(any(test, feature = "test-hooks"))]
pub mod test_counters;
#[cfg(any(test, feature = "test-hooks"))]
pub mod test_refusals;
pub(crate) mod voiceprints;
mod write;

pub use ambiguity::{
    EntityAmbiguityRemovalReport, EntityAmbiguityRescopeError, EntityAmbiguityRescopeReport,
    load_resolved_ambiguity_choice, read_ambiguities, remove_entity_ambiguity_references,
    remove_entity_ambiguity_references_keeping, rescope_facet_ambiguities,
    restore_entity_ambiguity_references,
};
pub use census::{CensusEntity, IdentityCensus, scan_identity_census};
pub use create::{
    becomes_journal_principal, create_journal_entity, ensure_configured_principal,
    extract_identity_names_and_emails_from_config, journal_identity_emails, journal_identity_names,
    journal_identity_names_and_emails, owner_name_configured, sync_configured_principal,
};
pub use derived::{
    entity_last_active_day, entity_last_active_ts, entity_matches_identity_name,
    is_valid_entity_type, journal_day_start_ms, last_active_day_for_ts,
};
pub use entity_paths::{
    entity_identity_files, entity_identity_path, entity_memory_path, entity_path,
};
pub use error::EntityStoreError;
pub use folder_contents::unrecognized_entity_files;
pub use history::{
    HistoryEvent, PreparedHistoryEvent, guard_restore_does_not_cross_merge,
    guard_visible_event_collision, read_prepared_history, read_visible_history,
};
pub use identity::{
    IdentityObservation, IdentitySnapshot, entity_identity_destination_occupied,
    observe_entity_identity, read_entity_identity,
};
pub use journal_entities::{
    JournalEntity, LiveTypes, ResolvedEntityIdentities, entity_type_is_person,
    entity_type_is_place, every_journal_entity, every_journal_entity_with_resolved_identities,
    identity_names, is_admissible_person, is_non_entity_person_label, is_placeholder_name,
    is_placeholder_name_or_slug, live_journal_entities, live_journal_entities_with_malformed_check,
    load_all_journal_entities, load_all_journal_entities_in, load_journal_polite_guards,
    polite_guards_from_entities, polite_guards_from_identities, polite_guards_from_resolved,
};
pub use label::{
    EntityLabel, LABEL_MAX_CHARS, LabelTooLong, apply_merged_label, entity_label,
    is_journal_label_event, journal_label_text, set_owner_label, write_journal_label,
};
pub use lifecycle::{
    ChosenEntity, EntityLifecycleError, adopt_configured_principal, delete_entity_directory,
    entity_is_hidden, entity_is_hide_protected, has_journal_principal, identity_is_principal,
    identity_name_restore_allowed, journal_principal_entry, principal_from_live_entities,
    read_journal_principal, resolve_entity_dir, restore_identity_snapshot,
    restore_journal_entity_version, unblock_journal_entity,
};
pub use map::{
    EntityIdentityGroupMap, EntityIdentityMap, IdentityMapLoser, IdentityMapLoserReason,
    NamedIdentityGroups, observe_contained_entity_identity, read_identity_group_map,
    read_identity_map, read_named_identity_groups,
};
pub use merge::{
    EntityMergeError, EntityMergeOptions, EntityMergePreview, EntityMergeRefusal,
    EntityMergeReport, commit_entity_merge, commit_entity_merge_attributed, preview_entity_merge,
};
pub use merge_rollback::{entity_merge_recovery_pending, recover_interrupted_entity_merge};
pub use observations::{
    HistoryEntry, IncomingObservationRow, ObservationChange, ObservationEntityResolution,
    ObservationErrorSource, ObservationLookup, ObservationLookupError, ObservationOperationCounts,
    ObservationPage, ObservationPageItem, ObservationParseSource, ObservationReadOrder,
    ObservationReadQuery, ObservationRow, ObservationStoreError, ObservationSummary,
    ObservationWriteError, ObservationWriteOutcome, ParsedObservations, PreparedObservationBatch,
    Retired, add_observation, add_observation_for_entity, append_moved_observation_locked,
    apply_observation_change, apply_ops_to_parsed, count_observations, edit_observation_by_owner,
    facet_entity_observations_path, list_facet_entity_directories, load_observations_for_query,
    normalize_observation_content, observation_day_counts, observation_protected,
    observation_summary, parse_observation_content, parse_observation_file, read_live_observations,
    read_parsed_observations, record_observation_ops_strict, resolve_observation_entity_dir,
    resolve_observation_entity_dir_with_resolved_ids, retire_moved_observation_locked,
    retry_add_for_test, retry_record_for_test, same_observation_day, serialize_observation_rows,
    set_observation_hidden_by_owner,
};
pub use reconcile::{PreparedHistoryOutcome, classify_prepared_history};
pub use repair::{
    EntityIdentityRepairError, EntityIdentityRepairGuard, EntityIdentityRepairRefusal,
    EntityIdentityRepairReport, EntityIdentityRepairSkip, EntityIdentityRepairSkipReason,
    repair_entity_identities,
};
pub use retired::{
    ConfirmedMerges, EntityEdgeAlias, MergeLogRow, MergedEntity, RETIRED_ENTITIES_FILE,
    RetiredEntities, RetiredState, damaged_record_detail, entity_edge_aliases, fresh_entity_id,
    fresh_entity_id_excluding, hidden_participation_entity_ids, hidden_participation_ids_for_live,
    linked_entity_ids, live_merge_successor, live_merge_successor_in, merged_away,
    merged_successor, own_entity_id, parse_retired_entities, read_merge_log, read_retired_entities,
    record_deleted_entity, retired_record_damage, retired_state,
};
pub use review_candidates::{
    DiscoveredMergeCandidate, record_discovered_merge_candidates, remove_open_merge_candidates_for,
};
pub use review_candidates::{
    EntityMergeOpenClass, EntityReviewCandidateError, PreparedMergeProposals,
    accept_merge_candidate, cmp_composite_then_key, dismiss_merge_candidate,
    entity_merge_open_class, entity_merge_row_key, find_active_recorded_merge, json_i64,
    load_merge_candidates, load_merge_candidates_for_display, load_merge_candidates_strict,
    prepare_merge_proposals, publish_merge_proposals, record_merge_candidate,
    record_merge_candidate_checked, standing_merge_for_suggestion,
};
pub use review_policy::{
    AmbiguityGroupResolveRequest, ENTITY_REVIEW_POLICY_VERSION, PREFIX_CUTOFF,
    REVIEW_SWEEP_RECEIPT_RELATIVE_PATH, ReviewRestoreTarget, TYPO_FLOOR, ambiguity_group_revision,
    apply_merge_candidate_review_policy, is_placeholder_query, record_ambiguity_group_choice,
    refresh_entity_review_policy, restore_review, review_names_entity, sweep_entity_review_policy,
    validate_review_object,
};
pub use voiceprints::{
    CanonicalKeyField, EncoderIdentity, TakenVoiceprint, VoiceprintArchive, VoiceprintEnvelope,
    VoiceprintItem, VoiceprintKey, VoiceprintNpzError, VoiceprintOperationError,
    VoiceprintRecording, VoiceprintRemoval, VoiceprintRemovalReport, VoiceprintSkipReasons,
    entity_voiceprints_path, guess_stream_layout, load_entity_voiceprints_file,
    load_existing_voiceprint_keys, normalize_embedding, prune_removed_recording_voiceprints,
    put_back_recording_voiceprints, read_voiceprints_npz, recording_voiceprints,
    remove_voiceprints_by_key, remove_voiceprints_by_key_in_dir, rewrite_voiceprint_metadata,
    save_voiceprints_batch, save_voiceprints_batch_checked, saved_stream_layout,
    take_recording_voiceprints, try_load_entity_voiceprints_file,
    try_load_entity_voiceprints_in_dir, unresolved_encoder, voiceprint_key_from_metadata,
};
pub use write::{
    AmbiguityChoiceEntity, AmbiguityChoiceRequest, AmbiguityObservation, EntityOperationContext,
    EntityOperationKind, EntitySaveError, EntitySaveResult, EntityWriteError,
    PreparedIdentityChange, PreparedReconcileFailure, dismiss_ambiguity, notify_entity_change,
    prepare_identity_changes, publish_identity_change, reconcile_prepared_history,
    reconcile_prepared_history_reporting, record_ambiguity_choice, record_ambiguity_observation,
    record_ambiguity_observation_checked, record_ambiguity_observations,
    retire_obsolete_identity_map_cache, save_entity_identity, save_entity_identity_in_folder,
    save_entity_identity_with_map,
};

#[cfg(test)]
pub(crate) use repair::set_repair_identity_write_failure_on_attempt;
#[cfg(test)]
#[cfg(test)]
pub(crate) use write::{
    save_entity_identity_with_timeout, set_forced_history_apply_failure,
    set_forced_identity_write_failure, write_history_event_json_for_test,
};
