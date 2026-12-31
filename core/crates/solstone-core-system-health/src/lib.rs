// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only schema and folds for per-day thinking health logs.

use solstone_core_window_catalog::{Value as CatalogValue, render};

fn cardinal_quantity(count: u64) -> CatalogValue<'static> {
    // The displayed quantity remains exact. Only its grammatical category
    // uses a representative within the compiler's signed 32-bit range.
    let value = i32::try_from(count)
        .map(i64::from)
        .unwrap_or_else(|_| 1_000_000 + (count % 1_000_000) as i64);
    CatalogValue::Cardinal(value)
}

fn render_count(locale: &str, id: &str, count: u64) -> String {
    render(
        locale,
        id,
        &[
            ("count", CatalogValue::String(&count.to_string())),
            ("quantity", cardinal_quantity(count)),
        ],
    )
}

mod work_readiness;
pub use work_readiness::{
    ReadinessError, SET_ASIDE_CLOSE_SHARE, SegmentReadiness, day_segments_ready,
    day_segments_ready_typed, day_unpublished_segments, day_unpublished_segments_typed,
    day_waiting_speech, segment_publication_behind, segment_readiness, segment_recorded_seconds,
    segment_thinking_set_aside, segment_work_ready, waiting_speech,
};

#[cfg(test)]
mod acceptance_tests;
mod backlog;
mod backlog_copy;
mod catchup_state;
mod change_detection;
mod completion;
mod data_state;
mod error;
mod event;
mod freshness;
mod grep_compile;
mod index_health;
mod indexing_observation;
pub mod integrity;
mod kept_reading;
mod loader;
mod not_yet;
mod observations;
mod progress;
mod read;
mod safe_text;
mod scan;
mod segment_state;
mod source;
mod sync_copy;
mod terminal;
mod types;
mod vocabulary;

pub use backlog::{daily_failure_capped, read_backlog_view, read_backlog_view_with_roots};
pub use backlog_copy::{
    backlog_day_reason_copy, backlog_day_reason_copy_in, backlog_day_reason_talent,
};
pub use catchup_state::{
    read_backoff_summary, read_daily_catchup_finished, read_segment_repair_attempted,
    read_segment_repair_summary,
};
pub use change_detection::{detect_segment_change, resolve_predecessor};
pub use completion::{
    blocked_segment_details, blocked_segment_keys, classify_segment_completion,
    lookup_segment_progress, segment_fully_sensed, segment_fully_thought, segment_pending_talents,
    segment_requires_processing, segment_thinking_is_current,
};
pub use data_state::derive_modality_state;
pub use error::HealthError;
pub use event::{EventPayload, HealthEvent, RunLogRecord};
pub use freshness::{
    BACKLOG_FRESHNESS_MAX_AGE_HOURS, BacklogStatusEvaluation, FUTURE_SKEW_TOLERANCE_MS,
    SummaryFreshness, UNFINISHED_TEMPLATE_MANY_DAYS_ID, UNFINISHED_TEMPLATE_MANY_ONE_DAY_ID,
    UNFINISHED_TEMPLATE_ONE_ID, UnfinishedActivitiesAggregate, aggregate_unfinished_activities,
    aggregate_unfinished_from_days, backlog_unavailable, backlog_unavailable_in,
    evaluate_backlog_status, evaluate_backlog_status_in, format_summary_age, parse_summary_time,
    select_unfinished_template, stale_verdict, summary_freshness,
};
pub use grep_compile::{GrepCompileError, GrepPattern, compile_grep_pattern, decimal_digit_value};
pub use index_health::{
    IndexFailure, IndexHealth, IndexHealthState, behind_text, dashboard_search_problem,
    evaluate_index_health, evaluate_index_health_of, evaluate_index_health_of_in,
    evaluate_index_health_recent, evaluate_index_health_recent_in, evaluate_index_health_with,
    evaluate_index_health_with_in, index_health_for_report, retained_text, search_index_failing,
};
pub use indexing_observation::{
    IndexingAttemptObservation, IndexingDiagnostics, IndexingObservations,
    LIMIT_TOKEN_FAILURES_NOT_RETAINED_PAST_HISTORY, LIMIT_TOKEN_PUBLICATION_NOT_CRASH_ATOMIC,
    LIMIT_TOKEN_UNFINISHED_NO_DAY_INDEX, LIMIT_TOKEN_UNOBSERVED_OUTSIDE_DAYS,
    indexing_window_bounds, last_written_before, normalize_indexing_identity,
    read_indexing_observations, read_indexing_observations_recent,
};
pub use integrity::{
    ChecksumVerificationSummary, ChecksumVerifyOptions, DEFAULT_SCAN_BUDGET, DEFAULT_VERIFY_BUDGET,
    INTEGRITY_RECEIPT_SCHEMA_VERSION, IntegrityFinding, IntegrityReceipt, IntegrityScanOptions,
    IntegrityScopeKind, IntegrityState, IntegritySummary, JournalDiskStatus,
    OLDER_MISSING_CUTOFF_DAY, OlderMissingOriginal, ROUTINE_RECENT_DAYS,
    ROUTINE_ROLLING_OLDER_DAYS, integrity_receipt_path, read_integrity_receipt,
    read_integrity_summary, read_journal_disk_status, run_integrity_scan, verify_kept_originals,
    write_integrity_receipt,
};
pub use loader::{
    BoundedStderr, STDERR_LIMIT, classify_loader_failure, read_bounded_stderr, unresolved_library,
};
pub use not_yet::{
    NOT_YET_SEARCH_ID, NotYet, OVERNIGHT_WINDOW_END_HOUR, journal_not_yet, not_yet_evaluation,
    not_yet_evaluation_in, not_yet_rule, summary_not_yet,
};
pub use observations::{
    EVIDENCE_OBSERVATION_FILE, EvidenceObservation, HEALTH_OBSERVATION_FILE, HealthObservation,
    evidence_checked_at, health_observation_due, health_observation_due_with,
    read_evidence_observation, read_health_observation, summary_expected,
};
pub use progress::{
    read_pending_facet_routing, read_segment_progress, read_segment_progress_for_backlog,
};
pub use safe_text::{
    sanitize_for_terminal, sanitize_os_bytes_for_terminal, sanitize_os_bytes_for_terminal_bounded,
    sanitize_str_for_terminal_bounded, unsafe_ranges,
};
pub use scan::{
    BrowserDayScan, DaySegment, EnumeratedSegmentDir, LocationOnlySegment, LocationSegmentRow,
    OriginalsState, PartialBrowserDayScan, PhotosStreamCache, ScanResult, TimeRange,
    UnclaimedImageState, UnreadableSegmentDir, fold_glow_item_states, glow_data_state,
    glow_item_data_state, glow_voice_data_state, holds_location_file, is_audio_jsonl,
    is_location_only, list_location_only_segments, newest_segment_input_ms, originals_state,
    ranges_for_segment_keys, scan_day, scan_day_for_backlog, scan_day_with_location,
    scan_day_with_location_partial, unclaimed_image_state,
};
pub use segment_state::{find_segment_dir, read_segment_data_state};
pub use solstone_core_processing_record::jsonl_has_row_with_key;
pub use source::{
    ArchiveFrontierSegmentSource, FilesystemHealthLogSource, FilesystemSegmentSource,
    HealthLogSource, SegmentSource, day_is_complete, day_is_complete_with,
};
pub use sync_copy::{
    ADMISSION_WAIT_UNVERIFIABLE_COPY, HEARTBEAT_WITHOUT_WAIT_MARKER_COPY, SyncRescanDiagnosis,
    describe_sync_rescan, describe_sync_rescan_in, format_admission_waiting_copy,
    format_sync_scan_failure_copy, format_sync_scan_failure_copy_in,
};
pub use terminal::{
    DayHealthFolds, LONGEST_REST_MS, RepeatedFailure, SegmentTalentFailures,
    is_floor_talent_capped, read_capped_segment_talents, read_completed_since,
    read_completed_units, read_daily_deterministic_failures, read_day_health_folds,
    read_segment_talent_failures, read_terminal_states,
};
pub use types::{
    BacklogDay, BacklogError, BacklogUnit, BacklogView, BackoffSummary, CappedDailySummary,
    CappedDailyUnit, CompletedUnit, CompletionActivity, CompletionSegment, CompletionsSince,
    DailyUnit, DataStateMap, DeterministicFailure, FoldRead, IndexerPhase, SegmentBlocker,
    SegmentBlockerDimension, SegmentCompletion, SegmentIdentity, SegmentInput, SegmentProgress,
    SegmentRepairSummary, TerminalEvent, TerminalState, TerminalUnit, ThoughtVerdict,
    UnfinishedActivities,
};
pub use vocabulary::{
    BACKLOG_DEFAULT_WINDOW, BACKLOG_STATE_COMPLETE, BACKLOG_STATE_PENDING, BACKLOG_STATE_STUCK,
    BACKLOG_STATE_UNKNOWN, CAP, DETERMINISTIC_FAILURE_REASON_CODES, DataState, MIN_SPAN_MS,
    MODALITY_INPUT_AGED_MS, NO_SENSE_COMPLETE_AGED_MS, OWNER_ACTIONABLE_BACKOFF_REASON_CODES,
    REASON_CATCHUP_BACKOFF, REASON_CORRUPT_RAW, REASON_FAILING_STEP,
    REASON_SEGMENT_REPAIR_DEGRADED, REASON_SEGMENT_REPAIR_PROGRESSING, REASON_SEGMENT_REPAIR_STUCK,
    REASON_SEGMENT_REPAIR_UNKNOWN, SEGMENT_FLOOR_TALENTS, SEGMENT_NO_PROCESSING_MODALITIES,
    SEGMENT_NONGATING_TALENTS, SEGMENT_REPAIR_STATUS_DEGRADED, SEGMENT_REPAIR_STATUS_PROGRESSING,
    SEGMENT_REPAIR_STATUS_STUCK, SEGMENT_REPAIR_STATUS_UNKNOWN,
    SEGMENT_RETRY_TRACKED_NONGATING_TALENTS, SEGMENT_SUPERSEDED_TALENTS, SENSED_TERMINAL_STATES,
    STUCK_FAIL_THRESHOLD, WHY_CORRUPT_RAW, WHY_FAILED, WHY_NEVER_ATTEMPTED,
    WHY_NO_SENSE_COMPLETE_AGED, WHY_SENSED_NOT_THOUGHT, is_owner_actionable_backoff_reason,
};
