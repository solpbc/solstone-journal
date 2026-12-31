// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

mod activities;
pub(crate) mod activity_media;
mod activity_records;
mod awareness;
mod body_moves;
mod connections_horizon;
mod declaration;
pub mod description;
mod detected_entities;
mod detected_entity_activity;
mod error;
pub(crate) mod experiences;
mod facet_entities;
mod facet_entity_move;
mod facet_id;
mod hidden_names;
mod identity;
mod lifecycle;
mod logs;
mod map;
mod name_days;
mod news;
mod observations;
mod paths;
mod publication;
mod strava_converted;
pub mod stretch;
mod superseded;
pub use publication::queue_body_entries_once;
mod recent_names;
pub(crate) mod reference_scan;
mod relationship_scans;
mod retired;
mod review_candidates;
mod seeding;
mod typed_names;
mod write;

pub use activities::{
    add_activity, add_activity_attaching, read_activity_definitions, read_activity_file,
    remove_activity, remove_activity_attaching, update_activity, update_activity_attaching,
    write_activity_file,
};
pub use activity_media::{
    ActivityCoord, ActivityMediaStoreError, ApplyActivityMediaReport,
    apply_activity_media_cluster_checked, move_activity_media_link, remove_activity_media_link,
    restore_activity_media_link, scrub_erased_media_coords,
};
pub use activity_records::{
    ChosenActivities, FilingDay, FilingError, FilingFacet, NamedFacet, NamedFacets,
    UnfiledActivities, UnfiledActivity, move_unfiled_activities, unfiled_activities,
};

pub use activity_records::{
    ActivityRecord, ActivityRecordStoreError, AppendOutcome, BODY_RECORD_SOURCE,
    BodyAccountRefresh, EDIT_BEFORE, EDIT_LINES, EDIT_REMOVED, EDIT_SET, EDIT_SPEAKER, EditRefusal,
    FaceReconcileError, OWNER_LINES_ACTOR, PendingPhotoFacetSync, activity_day_mentions,
    activity_field_held, activity_is_available, activity_value_or_empty, activity_value_string,
    activity_value_truthy, admit_activity_destination, adopt_moved_activity_rows,
    append_activity_lines_edit, append_activity_record, append_activity_record_checked,
    append_activity_record_checked_deferring_photo_sync, append_edit, edit_removable, edit_removed,
    get_activity_record, hold_activity_enrichment, is_body_record, is_retired_plan,
    leave_out_removed, list_activity_day_stems, load_activity_records,
    load_activity_records_readable, load_activity_records_strict, parse_activity_records_strict,
    read_activity_day, read_activity_records_readable, read_activity_records_strict,
    reconcile_faceprints, reconcile_faceprints_classified, reconcile_faceprints_for_activity,
    reconcile_faceprints_for_segments, reconcile_faceprints_for_segments_classified,
    refresh_body_account, remake_activity_day, remove_activity_edit, remove_activity_edit_checked,
    set_activity_hidden, set_activity_hidden_checked, sync_photo_segment_facets,
    update_activity_record, update_activity_record_checked, update_activity_record_with,
};
pub use awareness::{
    AwarenessStoreError, append_log, load_current, load_imports, read_log, record_import,
    record_import_nudge, record_import_offer_declined,
};
pub use body_moves::{
    BodyMoveOutcome, BodyRecordPlace, LineRemoval, OpenBodyMove, body_record_key,
    complete_body_move, move_body_record, open_body_moves, remove_activity_line_if,
    write_body_record_with,
};
pub use connections_horizon::{
    ConnectionsHorizon, read_connections_horizon, refresh_connections_horizon,
};
pub use declaration::{
    DeclaredFacetInventory, DestinationObservation, FacetDeclarationSnapshot, FacetIdentityError,
    facet_declaration_entry, facet_declaration_file, facet_write_identity,
    list_admissible_activity_facets, observe_declared_facet_inventory, observe_facet_declaration,
    observe_facet_destination, observe_facet_write_identity, read_facet_declaration,
    require_declared_facet, require_facet_write_identity, require_observed_facet_write_identity,
};
pub use detected_entities::{
    DESCRIBED_BY, DetectedEntityInput, DetectionUpsertReport, detected_row_for,
    detected_written_name, detections_naming, narrow_detections, prune_removed_detections,
    read_detected_entities, read_detected_entities_strict, restore_detections, same_detected_rows,
    save_detected_entity, update_detected_entity, upsert_detection_segment,
};
pub use detected_entity_activity::{
    DetectedLinkRef, DetectedRecent, Namesakes, detected_days,
    iter_detected_entity_names_and_types_since_strict, iter_detected_entity_names_since,
    iter_detected_entity_names_since_strict, load_detected_entities_recent,
    load_detected_entities_recent_at, load_detected_link_days, load_detected_link_days_by_set,
    read_detected_entity_names_and_types_strict, read_detected_entity_names_strict,
};
#[cfg(all(test, feature = "full-tests"))]
pub(crate) use detected_entity_activity::{cutoff_day, exclusion_tier};
pub use error::{
    FacetEntityWriteError, FacetIdError, FacetIdResolveError, FacetStoreError, FacetWriteError,
};
pub use experiences::{
    COMPOSE_ACTOR, ComposedExperienceUpdate, CutBy, DetectedUpsert, ExperienceActivitiesMutation,
    ExperienceCascadeResult, ExperienceCompositionInputs, ExperienceDays, ExperienceDirectPatch,
    ExperienceLosses, ExperienceRewrite, ExperienceStoreError, JoinedActivity, ReturningActivities,
    STREAMLESS_REF_STREAM, SharesMove, Unsaved, activity_shares_lock, apply_composed_experience,
    apply_partly_composed_experience, cascade_experiences_for_removed_segments,
    compute_activities_span, create_owner_experience, day_holds_oversized_auto_experience,
    deterministic_experience_id, drop_unwritten_words, experience_composition_inputs,
    experience_needs_composition, experience_shares_lock, get_experience,
    is_displayable_experience, list_experience_day_stems, list_experiences_in_range,
    load_experiences, load_experiences_overlapping_day, load_live_experiences_in_week,
    load_live_experiences_on_day, match_default_stream, moment_taken_out,
    mutate_experience_activities, read_experience_file, resolve_default_stream,
    restore_experiences_snapshot, retire_regrouped_auto_experiences, save_moved_experiences,
    scrub_experience_edit_befores, set_experience_hidden, taken_from_kept_experiences,
    update_experience_direct, upsert_detected_experience, upsert_detected_experience_outcome,
    write_experience_file,
};
pub use facet_entities::{
    FacetEntityAttachResult, FacetEntityCreateOutcome, FacetEntityEnsureOutcome,
    PreparedReviewAttachment, PreparedReviewPromotion, ScopedFacetEntity, add_entity_aka,
    attach_chosen_entity, attach_or_reactivate_entity, attach_or_reactivate_entity_for_owner,
    attach_or_reactivate_entity_with_reserved_ids, create_facet_entity_if_absent,
    create_or_attach_facet_entity, detach_facet_entity, list_scoped_facet_entities,
    list_scoped_facet_entities_tolerant, list_scoped_facet_entities_tolerant_with_identities,
    list_scoped_facet_entities_tolerant_with_resolved_ids,
    list_scoped_facet_entities_with_identities, list_scoped_facet_entities_with_resolved_ids,
    list_scoped_facet_links_for_entity, prepare_review_promotion,
    prepare_review_promotion_with_reserved_ids, publish_review_aliases, publish_review_attachment,
    review_promotion_snapshot, review_promotion_snapshot_typed, update_facet_entity_description,
    update_facet_entity_identity,
};
#[cfg(any(test, feature = "test-hooks"))]
pub use facet_entities::{
    create_facet_entity_if_absent_with_hook, create_or_attach_facet_entity_with_hook,
};
pub use facet_entity_move::{
    FacetEntityMoveOptions, FacetEntityMoveResult, move_facet_entity,
    move_facet_entity_with_options, one_named,
};
pub use facet_id::{
    BackfillReport, allocate_facet_id, allocate_facet_id_locked, assign_new_facet_id,
    assign_new_facet_id_locked, backfill_facet_ids, ensure_daily_facet_id, is_well_formed_facet_id,
    resolve_facet_id, settle_imported_facet_id, strip_incoming_facet_id,
};
pub use hidden_names::{
    HiddenNameWrite, HiddenNamesError, check_hidden_names_readable, hide_detected_name,
    hide_detected_name_at, merge_archived_hidden_names_locked, merge_hidden_names_locked,
    queue_every_facet_detections, queue_facet_detections, queue_linked_facet_detections,
    unhide_detected_name,
};
pub use identity::{FacetEntityLinkSnapshot, read_facet_entity_link};
pub(crate) use lifecycle::detach_attached_for_hide;
pub use lifecycle::{
    BulkBlockReport, BulkJournalError, BulkUnblockReport, EntityBlockReport,
    EntityDeleteGuardOutcome, EntityDeleteReport, EntityHistoryReference, EntityUnblockReport,
    FacetEntityLifecycleError, FacetRelationshipPlan, FailedEntity, PlannedFacetRelationship,
    RestoredEntity, StoppedReport, UnreadableEntityRecord, block_journal_entities,
    block_journal_entity, delete_created_entity_if_unreferenced, delete_journal_entity,
    plan_facet_entity_relationships, unblock_journal_entity, unblock_journal_operation,
};
#[cfg(any(test, feature = "test-hooks"))]
pub use lifecycle::{
    block_journal_entity_with_hook, delete_created_entity_if_unreferenced_with_hook,
    delete_journal_entity_with_hook, reset_undone_operation_for_test, test_hooks,
    unblock_journal_entity_with_hook,
};
pub use logs::{read_log_file, write_log_file};
pub use map::{list_declared_facet_names, list_facet_directories, list_facet_entity_directories};
pub use name_days::{
    DetectedNameDays, NameDaysBasis, detected_name_days, detected_name_days_with_basis,
    detected_name_years,
};
pub use news::read_news_file;
pub use observations::{
    HistoryEntry, IncomingObservationRow, MovedObservationResult, ObservationChange,
    ObservationEntityResolution, ObservationErrorSource, ObservationLookup, ObservationLookupError,
    ObservationOperationCounts, ObservationPage, ObservationPageItem, ObservationParseSource,
    ObservationReadOrder, ObservationReadQuery, ObservationRow, ObservationStoreError,
    ObservationSummary, ObservationWriteError, ObservationWriteOutcome, ParsedObservations,
    PreparedObservationBatch, Retired, add_observation, add_observation_for_entity,
    apply_observation_change, count_observations, edit_observation_by_owner,
    load_observations_for_query, move_observation_by_owner, normalize_observation_content,
    observation_day_counts, observation_summary, parse_observation_file, prepare_observation_batch,
    publish_observation_batch, publish_observation_batch_checked, read_facet_entity_observations,
    read_live_observations, read_parsed_observations, record_observation_ops_strict,
    resolve_observation_entity_dir, resolve_observation_entity_dir_with_resolved_ids,
    serialize_observation_rows, set_observation_hidden_by_owner, validate_observation_operations,
    write_facet_entity_observations,
};
pub use recent_names::{
    extract_spoken_names, is_speakable, load_all_attached_entities, load_recent_entity_names,
};
pub use reference_scan::EntityReferenceBreakdown;
pub use relationship_scans::{
    FacetRelationshipRecord, enrich_relationship_with_journal, load_all_facet_relationships,
    load_all_facet_relationships_across_facets, scan_facet_relationships,
};
pub use retired::{
    RETIRED_FACETS_FILE, RetiredFacet, RetiredFacetState, RetiredFacets, RetiredFilesSnapshot,
    RetiredRecordError, RetiredRepairOutcome, facet_name_is_free, first_free_facet_name,
    parse_retired_facets, read_retired_facets, record_retired_facet,
    repair_malformed_retired_facets, restore_retired_files, retired_facet_entry,
    retired_facets_path, snapshot_retired_files,
};
pub(crate) use review_candidates::left_the_list;
pub use review_candidates::{
    FacetReviewCandidateError, accept_candidate, dismiss_candidate, humanize_facet_title,
    load_candidates, load_listed_candidates, record_facet_candidates,
    record_facet_candidates_checked, reopen_candidate,
};
pub use seeding::{
    SeedEntitiesError, SeedEntityBaseOutcome, SeedEntityInput, SeedEntityItemResult,
    SeedEntityOutcome, seed_entities,
};
pub use strava_converted::{StravaConvertedLine, append_strava_converted, read_strava_converted};
pub use superseded::{strava_lines_may_be_folded, superseded_record_ids};
pub use typed_names::{
    FacetNames, TitledFacet, activity_id_for_name, create_titled_facet, facet_name_key, facet_slug,
};
pub use write::{
    DEFAULT_FACET, create_facet, declare_undeclared_facet, delete_facet, delete_facet_entity_link,
    ensure_default_facet, retitle_facet, save_facet_entity_link, set_facet_entity_link_detached,
    set_facet_muted, update_facet,
};
