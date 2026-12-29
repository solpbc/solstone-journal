// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;

use serde_json::json;
use solstone_core_system_health::{
    CAP, DETERMINISTIC_FAILURE_REASON_CODES, MIN_SPAN_MS, OWNER_ACTIONABLE_BACKOFF_REASON_CODES,
    REASON_CATCHUP_BACKOFF, REASON_FAILING_STEP, SEGMENT_FLOOR_TALENTS,
    SEGMENT_NO_PROCESSING_MODALITIES, SEGMENT_NONGATING_TALENTS,
    SEGMENT_RETRY_TRACKED_NONGATING_TALENTS, SEGMENT_SUPERSEDED_TALENTS, backlog_day_reason_copy,
    is_owner_actionable_backoff_reason,
};

#[test]
fn vocabulary_constants_match_inlined_expectations() {
    assert_eq!(json!(SEGMENT_FLOOR_TALENTS), json!(["documents"]), "floor");
    assert_eq!(
        json!(SEGMENT_NONGATING_TALENTS),
        json!(["entities:detection", "entities:possible_names"]),
        "nongating"
    );
    assert_eq!(
        json!(SEGMENT_RETRY_TRACKED_NONGATING_TALENTS),
        json!(["entities:detection"]),
        "retry_tracked_nongating"
    );
    assert_eq!(
        SEGMENT_NO_PROCESSING_MODALITIES,
        &[
            "markdown",
            "browser",
            "transactions",
            "home",
            "folder_activity"
        ],
        "no_processing"
    );
    assert_eq!(
        SEGMENT_SUPERSEDED_TALENTS,
        &[("entities", "entities:detection")],
        "superseded pairs"
    );
    assert_eq!(json!(CAP), json!(5), "cap");
    assert_eq!(MIN_SPAN_MS, 7_200_000, "min_span_ms");
    assert_eq!(
        DETERMINISTIC_FAILURE_REASON_CODES,
        &[
            "agent_stuck",
            "context_window_exceeded",
            "max_turns_exhausted",
            "model_not_found",
            "no_output",
            "provider_request_rejected",
            "schema_invalid",
            "token_budget_exceeded",
            "wall_clock_exceeded"
        ],
        "deterministic"
    );
}

#[test]
fn owner_actionable_backoff_codes_stay_aligned_with_generate_contract() {
    // Blocking codes that deliberately stay calm during automatic catch-up backoff:
    // day-0 awaiting-engine note, transient startup/install, short rate-limit blips,
    // live-surfaced attestation states, and transient provider/local reachability.
    const NON_ACTIONABLE_BLOCKING_CODES: &[&str] = &[
        "attestation_failed",
        "attestation_not_yet_verified",
        "attestation_stale",
        "chatgpt_usage_limit",
        "install_busy",
        "local_endpoint_unreachable",
        "local_model_installing",
        "local_model_loading",
        "local_model_not_ready",
        "local_server_unhealthy",
        "provider_quota_exceeded",
        "provider_unavailable",
        "thinking_engine_not_chosen",
    ];

    let contract = solstone_core_generate::contract();
    let entries = contract["reason_codes"]
        .as_array()
        .expect("generate contract reason_codes array");

    let all_contract_codes: BTreeSet<&str> = entries
        .iter()
        .filter_map(|entry| entry["code"].as_str())
        .collect();
    let blocking_or_non_retryable: BTreeSet<&str> = entries
        .iter()
        .filter(|entry| {
            entry["blocking"].as_bool() == Some(true) || entry["retryable"].as_bool() == Some(false)
        })
        .filter_map(|entry| entry["code"].as_str())
        .collect();

    let actionable: BTreeSet<&str> = OWNER_ACTIONABLE_BACKOFF_REASON_CODES
        .iter()
        .copied()
        .collect();
    let non_actionable: BTreeSet<&str> = NON_ACTIONABLE_BLOCKING_CODES.iter().copied().collect();

    assert_eq!(
        actionable.len(),
        OWNER_ACTIONABLE_BACKOFF_REASON_CODES.len(),
        "OWNER_ACTIONABLE_BACKOFF_REASON_CODES must not contain duplicates"
    );
    assert_eq!(
        non_actionable.len(),
        NON_ACTIONABLE_BLOCKING_CODES.len(),
        "NON_ACTIONABLE_BLOCKING_CODES must not contain duplicates"
    );
    assert!(
        actionable.is_disjoint(&non_actionable),
        "actionable and non-actionable blocking lists overlap: {:?}",
        actionable.intersection(&non_actionable).collect::<Vec<_>>()
    );

    // Every actionable code must still exist in the generate contract.
    let stale_actionable: Vec<&str> = actionable
        .difference(&all_contract_codes)
        .copied()
        .collect();
    assert!(
        stale_actionable.is_empty(),
        "stale actionable backoff codes absent from generate contract: {stale_actionable:?}"
    );

    // Every non-actionable blocking allowlist entry must still be blocking or non-retryable in the contract.
    let stale_non_actionable: Vec<&str> = non_actionable
        .difference(&blocking_or_non_retryable)
        .copied()
        .collect();
    assert!(
        stale_non_actionable.is_empty(),
        "stale non-actionable allowlist codes: {stale_non_actionable:?}"
    );

    // Every blocking or non-retryable contract code must be explicitly classified.
    let classified: BTreeSet<&str> = actionable.union(&non_actionable).copied().collect();
    let unclassified: Vec<&str> = blocking_or_non_retryable
        .difference(&classified)
        .copied()
        .collect();
    assert!(
        unclassified.is_empty(),
        "new blocking or non-retryable generate reason_codes must be classified as owner-actionable or explicitly non-actionable: {unclassified:?}"
    );

    // Every owner-actionable code must resolve to specific recovery guidance,
    // never generic fallback or automatic-retry backoff text.
    let generic_copy = backlog_day_reason_copy(
        json!({"reason": REASON_FAILING_STEP, "reason_code": "unknown"})
            .as_object()
            .unwrap(),
    );
    let backoff_copy = backlog_day_reason_copy(
        json!({"reason": REASON_CATCHUP_BACKOFF, "reason_code": REASON_CATCHUP_BACKOFF})
            .as_object()
            .unwrap(),
    );
    for &code in OWNER_ACTIONABLE_BACKOFF_REASON_CODES {
        assert!(is_owner_actionable_backoff_reason(code), "{code}");
        let reason = if code == "confidential_access_ended" {
            "confidential_access_ended"
        } else {
            REASON_FAILING_STEP
        };
        let copy = backlog_day_reason_copy(
            json!({"reason": reason, "reason_code": code})
                .as_object()
                .unwrap(),
        );
        assert_ne!(
            copy, generic_copy,
            "owner-actionable code {code} fell back to generic failing-step copy"
        );
        assert_ne!(
            copy, backoff_copy,
            "owner-actionable code {code} rendered automatic-retry backoff copy"
        );
    }
    for &code in NON_ACTIONABLE_BLOCKING_CODES {
        assert!(!is_owner_actionable_backoff_reason(code), "{code}");
    }
}
