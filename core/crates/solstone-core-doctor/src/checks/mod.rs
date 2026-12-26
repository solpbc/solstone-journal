// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
pub mod backup_status;
pub mod brain;
pub mod capture_health;
pub mod client_binding;
pub mod client_delivery_stall;
pub mod client_ingest_health;
pub mod client_transport_refusal;
pub mod common;
pub mod config_dir_readable;
pub mod default_stt_ready;
pub mod device_day_listing;
pub mod directory_access;
pub mod disk_space;
pub mod facet_routing;
pub mod journal_caught_up;
pub mod journal_dir_writable;
pub mod journal_disk_space;
pub mod journal_durability;
pub mod journal_sources_readable;
pub mod journal_sync;
pub mod launchd_stale_plist;
pub mod local_bin_solstone_reachable;
pub(crate) mod managed_wrapper;
pub mod orphan_segment_pdf;
pub mod parakeet_cpp_stt_ready;
pub mod search_index;
pub mod sense_dispatch;
pub mod service_identity;
pub mod service_running;
pub mod service_status;
pub mod skill_state;
pub mod speakers_analyze_installation;
#[cfg(any(unix, windows))]
pub mod storage_privacy;
pub mod supervisor_conflict;
pub mod task_pace;
pub mod task_queue_holds;
pub mod unretryable_transcribe_input;
pub mod vad_runtime_ready;

#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod windows_parity_tests;
