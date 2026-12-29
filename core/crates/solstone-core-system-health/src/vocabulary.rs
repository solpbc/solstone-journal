// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataState {
    Analyzed,
    Empty,
    Pending,
    /// A recording kept until speech in its language is offered. Only the offer can move it, so
    /// everything that can be done without its words goes ahead, and is done again with them.
    WaitingForLanguage,
    Analyzing,
    Failed,
    FailedFinal,
    Purged,
    Absent,
}

impl DataState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Analyzed => "analyzed",
            Self::Empty => "empty",
            Self::Pending => "pending",
            Self::WaitingForLanguage => "waiting_for_language",
            Self::Analyzing => "analyzing",
            Self::Failed => "failed",
            Self::FailedFinal => "failed_final",
            Self::Purged => "purged",
            Self::Absent => "absent",
        }
    }
}

pub const SEGMENT_FLOOR_TALENTS: &[&str] = &["documents"];
pub const SEGMENT_NONGATING_TALENTS: &[&str] = &["entities:detection", "entities:possible_names"];
/// Non-gating segment talents that never block Sense, timelines, stories,
/// activities, or daily work, yet still record `work_retry` holds on real
/// failures so Status and Doctor surface them and owners can retry them.
pub const SEGMENT_RETRY_TRACKED_NONGATING_TALENTS: &[&str] = &["entities:detection"];
pub const SEGMENT_SUPERSEDED_TALENTS: &[(&str, &str)] = &[("entities", "entities:detection")];
pub const SEGMENT_NO_PROCESSING_MODALITIES: &[&str] = &[
    "markdown",
    "browser",
    "transactions",
    "home",
    "folder_activity",
];
pub const CAP: usize = 5;
pub const MIN_SPAN_MS: i64 = 7_200_000;
pub const STUCK_FAIL_THRESHOLD: usize = 3;
pub const BACKLOG_DEFAULT_WINDOW: usize = 30;
pub const NO_SENSE_COMPLETE_AGED_MS: i64 = 3 * 24 * 60 * 60 * 1000;
/// Minimum time a not-yet-sensed modality's raw/jsonl input file must sit
/// unresolved before it counts toward backlog PENDING state in
/// `read_backlog_view`. Independent of `NO_SENSE_COMPLETE_AGED_MS`, which
/// gates a different, already-sensed-but-not-thought-complete concern.
pub const MODALITY_INPUT_AGED_MS: i64 = 12 * 60 * 60 * 1000; // 12h: ~3x the ~4h median transcription lag

pub const WHY_FAILED: &str = "failed";
pub const WHY_CORRUPT_RAW: &str = "corrupt_raw";
pub const WHY_NEVER_ATTEMPTED: &str = "never_attempted";
pub const WHY_NO_SENSE_COMPLETE_AGED: &str = "no_sense_complete_aged";
pub const WHY_SENSED_NOT_THOUGHT: &str = "sensed_not_thought";

pub const REASON_CORRUPT_RAW: &str = "corrupt_raw";
pub const REASON_FAILING_STEP: &str = "failing_step";
pub const REASON_CATCHUP_BACKOFF: &str = "catchup_backoff";
pub const REASON_SEGMENT_REPAIR_DEGRADED: &str = "segment_repair_degraded";
pub const REASON_SEGMENT_REPAIR_PROGRESSING: &str = "segment_repair_progressing";
pub const REASON_SEGMENT_REPAIR_STUCK: &str = "segment_repair_stuck";
pub const REASON_SEGMENT_REPAIR_UNKNOWN: &str = "segment_repair_unknown";

pub const BACKLOG_STATE_COMPLETE: &str = "complete";
pub const BACKLOG_STATE_PENDING: &str = "pending";
pub const BACKLOG_STATE_STUCK: &str = "stuck";
pub const BACKLOG_STATE_UNKNOWN: &str = "unknown";

pub const SEGMENT_REPAIR_STATUS_DEGRADED: &str = "degraded";
pub const SEGMENT_REPAIR_STATUS_PROGRESSING: &str = "progressing";
pub const SEGMENT_REPAIR_STATUS_STUCK: &str = "stuck";
pub const SEGMENT_REPAIR_STATUS_UNKNOWN: &str = "unknown";

/// Terminal subset (analyzed, purged, empty, failed-final) retained from the
/// retired Python implementation's eight-member `DataState` enum:
/// ANALYZED, EMPTY, PENDING, ANALYZING, FAILED, FAILED_FINAL, PURGED, ABSENT.
pub const SENSED_TERMINAL_STATES: &[&str] = &[
    "analyzed",
    "purged",
    "empty",
    "failed_final",
    "waiting_for_language",
];

pub const DETERMINISTIC_FAILURE_REASON_CODES: &[&str] = &[
    "agent_stuck",
    "context_window_exceeded",
    "max_turns_exhausted",
    "model_not_found",
    "no_output",
    "provider_request_rejected",
    "schema_invalid",
    "token_budget_exceeded",
    "wall_clock_exceeded",
];

/// Failure reason codes that require owner action even while a day is in
/// automatic `daily-catchup` backoff. Backoff days without one of these (and
/// without a stuck unit or stuck repair) stay pending rather than asking the
/// owner for a hand.
pub const OWNER_ACTIONABLE_BACKOFF_REASON_CODES: &[&str] = &[
    // Auth and access issues that retries cannot clear.
    "confidential_access_ended",
    "provider_key_invalid",
    "provider_key_missing",
    "chatgpt_sign_in_required",
    "chatgpt_not_eligible",
    // Non-retryable reasoning ceiling.
    "thinking_consumed_budget",
    // Deterministic request refusal (retrying won't help).
    "provider_request_rejected",
    // Permanent setup, hardware, or artifact-integrity failures.
    "model_not_found",
    "unsupported_model",
    "model_missing",
    "local_model_missing",
    "binary_missing",
    "ram_insufficient",
    "gpu_unavailable",
    "gpu_probe_failed",
    "unsupported_platform",
    "host_unfit",
    "cuda_runtime_incomplete",
    "sha256_mismatch",
    "archive_path_traversal",
];

pub fn is_owner_actionable_backoff_reason(code: &str) -> bool {
    OWNER_ACTIONABLE_BACKOFF_REASON_CODES.contains(&code)
}
