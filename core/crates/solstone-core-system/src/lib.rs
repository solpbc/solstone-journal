// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Typed system-process and task-request primitives.

pub mod activity_provenance;
pub mod activity_state;
pub mod backfill_span_state;
pub mod cap;
pub mod catchup;
pub mod daily_coverage;
pub mod daily_evidence;
pub mod direct_door;
pub mod error;
pub mod face_query;
pub mod lifecycle;
pub mod memory_admission;
pub mod ocr_packs;
pub mod operational_log_parse;
pub mod owner_activity;
pub mod owner_ask;
pub mod owner_host;
pub mod owner_path;
pub mod partition;
pub mod process;
pub mod processing;
#[cfg(any(unix, windows))]
pub mod provider_runtime;
pub mod queue;
pub mod queue_hold;
pub mod queue_hold_store;
pub use queue_hold_store::{
    HoldPlatform, TaskQueueHoldFinding, classify_task_queue_holds, classify_task_queue_holds_in,
    current_boot_identity,
};
pub mod priority;
pub mod recognition_dirs;
pub mod request;
#[cfg(unix)]
pub mod rfdetr;
pub mod schedule;
pub mod segment_publication;
#[cfg(any(unix, windows))]
pub mod speech_routing;
#[cfg(any(unix, windows))]
pub mod speech_setup;
#[cfg(any(unix, windows))]
pub mod status_wire;
#[cfg(any(unix, windows))]
pub mod storage_privacy;
pub mod stt_backend_choice;
pub mod vulkan_observe;
pub mod work_intent;
pub mod work_inventory;
#[cfg(any(unix, windows))]
pub mod work_policy;
pub mod work_retry;

#[cfg(any(unix, windows))]
pub use solstone_core_journal_config::no_thinking_engine_chosen;

/// Task-service tokens shared with the native journal process census.
pub const TASK_VERB_TOKENS: [&str; 7] = [
    "think",
    "indexer",
    "importer",
    "brain",
    "maintenance",
    "heartbeat",
    "facet-candidates",
];
