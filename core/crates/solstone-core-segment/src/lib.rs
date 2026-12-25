// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The single native write door for journal segment content and sidecars.
//!
//! Segment timestamps are device-local wall-clock values, never UTC. Production
//! filesystem writes flow only through `solstone-core-journal-io`; direct reads
//! remain permitted for collision comparison and legacy content discovery.
//! `device.json` is written here as a journal-authored sidecar, never as
//! client-uploaded content. This crate intentionally does not write `ingest.json`:
//! distinguishing a crash
//! partial write from a legacy manifest-less segment requires an ingest writer
//! and coordinated Python-reader change, both outside this wave.
//! A `tombstone.json` sidecar marks a terminal content-identity state. Ordinary
//! segment deletion is owned by a separate crate; this crate removes bytes only
//! inside the one-time layout migrations it owns, and only through journal-io's
//! removal door.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

pub mod activity_images;
mod body_only;
pub mod face_backfill;
pub mod glow;

#[cfg(unix)]
use solstone_core_journal_io::{
    FlatDirectory as InventoryDir, list_flat_directory_checked as list_checked,
};
#[cfg(windows)]
use solstone_core_journal_io::{
    WindowsFlatDirectory as InventoryDir, list_windows_flat_directory_checked as list_checked,
};

/// Keep the ordinary segment budget while allowing many small Glow samples.
/// At ten voice chunks and two frames per second, even four files per
/// sample fit over an hour. Every name still passes through the same checks.
pub fn list_segment_inventory(
    directory: &InventoryDir,
    strict: impl Fn(&std::ffi::OsStr) -> bool,
    unmatched: solstone_core_journal_io::UnmatchedEntryPolicy,
) -> Result<Vec<solstone_core_journal_io::FlatDirectoryEntry>, String> {
    let ordinary = std::cell::Cell::new(0);
    let entries = list_checked(
        directory,
        262_144,
        |name| {
            if !glow::is_media_entry(name) {
                ordinary.set(ordinary.get() + 1);
            }
            strict(name)
        },
        unmatched,
    )
    .map_err(|error| error.to_string())?;
    entries
        .filter(|_| ordinary.get() <= 1024)
        .ok_or_else(|| "segment inventory exceeds budget".to_owned())
}

/// Digest of exact screen frame rows, excluding the mutable retry header.
pub fn screen_body_digest(screen: &std::path::Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    let bytes =
        solstone_core_journal_io::read_bytes(screen, vec![]).map_err(std::io::Error::other)?;
    let body = bytes
        .iter()
        .position(|b| *b == b'\n')
        .map_or(&[][..], |i| &bytes[i + 1..]);
    Ok(format!("{:x}", Sha256::digest(body)))
}
#[cfg(any(test, feature = "test-fixtures"))]
pub mod body_twins;
mod calendar;
mod content_name;
mod continuity;
mod cooperation;
mod device;
mod error;
mod identity;
mod late_log;
mod manifest;
pub mod output_attempt;
pub mod photo_observation;
pub mod photo_receipt;
mod projection;
mod relocate;
mod segment_dir;
mod source_mutation;
mod stream_record;
mod stream_repair;
mod supervisor;
mod talent_outputs;
#[cfg(test)]
pub(crate) mod test_support;
pub mod visual_still;
mod write;

pub use body_only::{
    could_be_deterministic_entry, day_holds_nothing_the_owner_did, holds_foreign_content,
    holds_nothing_the_owner_did, is_body_only_dir, is_body_only_listing, is_body_only_segment,
    is_connections_dir, is_deterministic_dir, is_deterministic_segment,
    is_discarded_photo_only_dir, is_split_rows_name,
};
pub use calendar::{
    BackfillDays, PHOTOS_SOURCE, SYNCING_SOURCES, classify_historical_backfill_days,
    day_holds_historical_backfill, day_holds_only_backfill_streams, day_is_backfill_only,
    is_activity_only_folder_dir, is_activity_only_folder_segment, is_backfill_stream,
    is_calendar_segment, is_calendar_stream, is_email_stream, is_folder_stream, is_obsidian_stream,
    is_photos_stream, is_screenshots_stream, is_syncing_source_name, is_syncing_source_stream,
    may_be_glow_stream, setup_completed_at_ms, stream_arrived_as_history_on_day,
};
pub use content_name::{
    ContentName, ContentNameError, RESERVED_SEGMENT_FILENAMES, is_reserved_name,
};
pub use continuity::{
    ContinuationBinding, ContinuityDocument, ContinuityRecord, StreamVisibilityIndex,
    TakeoverGuard, TakeoverPlan, TakeoverSourcePlan, continuation_binding, read_continuity,
    receipt_cids_for_stream, visible_stream_names, with_takeover_stream_boundary,
};
pub use device::{
    AiChatSource, DeviceSidecarInput, ImportSource, Kind, is_valid_device_cid, write_device,
};
pub use error::SegmentError;
pub use identity::{
    ContentIdentity, ContentIdentityEvidence, ContentIdentityFile, TerminalProofVerifier,
    load_content_identity,
};
pub use projection::project_stream_name;
pub use relocate::{
    Relocation, RelocationEnd, RelocationError, RelocationOutcome, RelocationRefusal,
    available_segment_key, relocate_segment, relocate_segment_for, restamp_relocated_events,
};
pub use segment_dir::{
    Arrival, GoneSegments, NamedKeyDirs, NamedSegmentState, NamedStreamActivitySegments,
    OwnerDeletionState, RetainedOwnerDeletion, SegmentDir, SegmentLiveStamp,
    classify_named_segment_state, day_has_tombstone, effective_activity_stream,
    is_activity_producing_named_stream, is_safe_stream_component, list_days, list_segments,
    list_segments_in, list_stream_segments, live_segment_dir, owner_deleted, owner_deletion_state,
    owner_deletion_state_with_mtime, reclaim_beside_late_log, reclaim_for_arrival, reclaimable,
    record_names_gone_segment, segment_live, segment_removed, stream_segment_dir,
    tombstone_matches_cid,
};
pub use solstone_core_journal_io::{
    DEFAULT_STREAM, DirEntryKind, LockOptions, PathError, PathOrDay, RecordIdentity, Segment,
    SegmentIdentityError, StreamLocation, check_record_identities, day_path, hold_lock,
    is_not_there, iter_segments, list_dir_entries, read_bytes, read_text,
};
pub use source_mutation::{hold_agent_memory_mutation, hold_source_mutation};
pub use stream_record::{
    BoundStream, PairedStreamBase, ResolvedStream, ReturnedTail, StreamAdvance, StreamAllocation,
    StreamAllocationBase, StreamAllocationCollision, StreamBindingRecord, StreamBindingState,
    StreamCollisionScheme, StreamHints, StreamRecord, UnboundStreamAdvanceError,
    advance_agent_memory_stream, advance_bound_stream, advance_unbound_stream,
    advance_unbound_stream_checked, bind_agent_memory_stream, bind_named_stream,
    bind_paired_stream, bound_stream_source, delete_stream_record, has_unattributed_stream_record,
    list_stream_bindings, list_stream_records, lookup_stream, lookup_stream_state,
    parse_agent_memory_chain, place_returned_tail, read_agent_memory_chain, record_unbound_source,
    resolve_stream, retry_bound_stream,
};
// Stream identity is allocated inside this crate; other crates reach the
// unpaired binder and cache counters only from tests.
#[cfg(feature = "test-hooks")]
pub use stream_record::{
    bind_stream, registry_cache_test_counters, reset_registry_cache_test_counters,
};
pub use stream_repair::{
    MarkerTail, RepairOutcome, StreamRecordAnomaly, StreamTailHealReport, StreamTailHold,
    TolerantStreamRecords, UnchangedReason, list_stream_records_tolerant, read_stream_record,
    repair_stream_tail_from_markers, self_heal_stream_tails, set_stream_tail_unconditionally,
    touch_stream_health_marker,
};
pub use supervisor::{
    SUPERVISOR_MESSAGE, SupervisorRefusal, is_solstone_up, read_convey_port, require_solstone,
    require_solstone_with,
};
pub use talent_outputs::{PriorTalentOutput, PriorTalentOutputStage, prior_talent_output};
pub use write::{ContentDescriptor, ContentWriteOutcome, write_content};
