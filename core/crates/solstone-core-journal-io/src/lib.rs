// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable file-I/O primitives for caller-owned journal paths.
//!
//! ```compile_fail,E0425
//! let _ = solstone_core_journal_io::read_journal_config;
//! ```
//!
#[cfg(not(any(unix, windows)))]
compile_error!(
    "solstone-core-journal-io requires a Unix or Windows target: atomic write, locking, and lease durability guarantees have no portable backend"
);

#[cfg(any(unix, windows))]
pub mod access_facts;
#[cfg(any(unix, windows))]
pub mod activity;
pub mod activity_obligations;
#[cfg(any(unix, windows))]
pub mod append;
mod archive_origin;
pub mod archive_recovery;
#[cfg(any(unix, windows))]
pub mod atomic;
pub mod bounded_read;
#[cfg(unix)]
pub mod claim_remove;
#[cfg(any(unix, windows))]
pub mod cli_diagnostics;
pub mod copy_excludes;
pub mod cortex_use;
mod create_only_retry;
pub mod daily_error;
pub mod daily_unit;
pub mod deconflict;
#[cfg(any(unix, windows))]
pub mod disk_space;
pub mod durability;
pub mod entry;
pub mod errors;
mod exclusive_copy;
pub mod file_stamp;
#[cfg(unix)]
pub mod flat_directory;
pub mod health_marker;
pub mod identifier;
mod install_retry;
pub mod inventory_budget;
pub mod journal_directory;
pub mod journal_root;
#[cfg(any(unix, windows))]
pub mod jsonl_integrity;
#[cfg(any(unix, windows))]
pub mod lease;
pub mod legacy_log_alias;
#[cfg(any(unix, windows))]
pub mod locking;
pub mod media;
pub mod name_admission;
pub mod observation;
#[cfg(any(unix, windows))]
pub mod operational_log;
pub mod path_overlap;
pub mod path_ownership;
pub mod paths;
#[cfg(feature = "test-hooks")]
pub mod read_test_hook;
pub mod readers;
pub mod removal;
pub mod saved_place;
pub mod side_by_side;
pub mod snapshot;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub mod socket_endpoint;
#[cfg(any(unix, windows))]
pub mod staged;
pub mod strict_segment;
pub mod trash_asks;
#[cfg(unix)]
pub mod unix_peer;
pub mod whole_journal_restore;
#[cfg(windows)]
mod windows_disk_space;
#[cfg(windows)]
mod windows_identity;
#[cfg(windows)]
pub mod windows_inventory;
#[cfg(windows)]
mod windows_lock;
#[cfg(windows)]
mod windows_ntcreate;
pub mod zip2_name;
// Parser is host-neutral (AC1); Windows prepare/revalidate are cfg'd inside.
mod windows_publication_path;
#[cfg(windows)]
pub mod windows_sync_dir;
#[cfg(windows)]
mod windows_volumes;

#[cfg(test)]
pub(crate) mod test_support;

#[cfg(any(unix, windows))]
pub use append::append_jsonl;
#[cfg(any(unix, windows))]
pub use append::append_jsonl_no_follow;
#[cfg(any(unix, windows))]
pub use append::append_text;
#[cfg(any(test, feature = "test-hooks"))]
pub use append::run_with_bound_append_open_barrier;
#[cfg(any(unix, windows))]
pub use append::{
    JsonlAppendOptions, append_jsonl_at_checkpoint, append_jsonl_with_options,
    append_lines_to_existing,
};
#[cfg(any(unix, windows))]
pub use append::{append_text_bound_checked, append_text_checked};
#[cfg(any(unix, windows))]
pub use atomic::atomic_replace_from_bound_stage_checked;
pub use atomic::serialize_json_bytes;
#[cfg(any(unix, windows))]
pub use atomic::write_bytes_exclusive;
#[cfg(any(unix, windows))]
pub use atomic::{
    AtomicWriteOptions, JsonWriteOptions, atomic_replace, atomic_replace_checked, write_json,
    write_json_checked,
};
#[cfg(unix)]
pub use atomic::{
    BoundAtomicOutcome, atomic_replace_bound, atomic_replace_bound_checked,
    write_bytes_exclusive_bound,
};
#[cfg(all(unix, feature = "test-hooks"))]
pub use atomic::{
    BoundPublicationPrimitive, run_with_bound_publication_barrier,
    run_with_bound_publication_fault, run_with_two_bound_publication_barriers,
};
#[cfg(any(unix, windows))]
pub use atomic::{DetailedAtomicError, DetailedAtomicOutcome, atomic_replace_detailed};
#[cfg(any(unix, windows))]
pub use atomic::{
    ExclusivePublication, FinalNameConfirmation, MetadataDurability, StageCleanup,
    write_bytes_exclusive_detailed,
};
#[cfg(windows)]
pub use atomic::{
    ExclusiveWriteError, atomic_replace_detailed_bound, atomic_replace_detailed_bound_checked,
    write_file_exclusive,
};
#[cfg(all(windows, feature = "test-hooks"))]
pub use atomic::{
    WindowsCreateOnlyPrimitive, WindowsCreateOnlyTrace, run_with_windows_create_only_barrier,
    run_with_windows_create_only_faults, run_with_windows_create_only_faults_and_barrier,
};
#[cfg(all(windows, feature = "test-hooks"))]
pub use atomic::{
    WindowsInstallPrimitive, WindowsInstallTrace, run_with_windows_install_barrier,
    run_with_windows_install_faults, run_with_windows_install_faults_and_barrier,
};
#[cfg(any(unix, windows))]
pub use atomic::{install_file, install_retained_file};
pub use atomic::{is_incidental_file_name, is_publication_candidate_name};
#[cfg(all(unix, feature = "test-hooks"))]
pub use atomic::{
    run_with_bound_publication_faults, run_with_bound_publication_faults_and_barrier,
};
#[cfg(any(unix, windows))]
pub use atomic::{
    write_bytes_exclusive_bound_detailed, write_bytes_exclusive_bound_detailed_checked,
};
#[cfg(any(unix, windows))]
pub use atomic::{write_jsonl, write_text};
pub use bounded_read::{JournalReadError, MAX_BYTES, resolve_read_path};
#[cfg(target_os = "android")]
pub use claim_remove::claim_and_remove_android_teardown_observed_bounded;
#[cfg(all(unix, feature = "test-hooks"))]
pub use claim_remove::{
    ClaimRemovalPrimitive, run_with_claim_removal_barrier, run_with_claim_removal_fault,
    run_with_two_claim_removal_barriers,
};
#[cfg(unix)]
pub use claim_remove::{claim_and_remove_observed, claim_and_remove_observed_bounded};
pub use daily_unit::{
    AcceptedDailyResult, DAILY_UNIT_RECORD_VERSION, DailyUnitAuthority, DailyUnitError,
    DailyUnitIdentity, DailyUnitReadError, DailyUnitRecord, DailyUnitStatus,
    OWNER_REPROCESS_SENTINEL, accepted_daily_artifacts_valid, claim_daily_execution,
    daily_unit_record_dir, daily_unit_record_path, list_daily_unit_records, load_daily_unit_record,
    load_daily_unit_record_detailed, maintenance_unit_record_path, observe_daily_unit_record,
    read_daily_unit_record, save_daily_unit_record, with_daily_unit_authority,
    with_existing_daily_unit_authority, with_locked_daily_unit_record, write_daily_unit_record,
};
pub use deconflict::{
    SegmentDeconflictError, find_available_segment, find_available_segment_with_occupied,
};
#[cfg(any(unix, windows))]
pub use disk_space::{
    JOURNAL_DISK_MIN_FLOOR_BYTES, JournalDiskLevel, JournalDiskSpace, available_disk_bytes,
    journal_disk_floor_bytes, journal_disk_is_low, journal_disk_level, journal_disk_percent_used,
    read_journal_disk_space, same_filesystem_volume, total_disk_bytes,
};
#[cfg(unix)]
pub use entry::sync_root;
pub use entry::{Removed, remove_file, remove_file_immediate, rename_within, sync_dir};
pub use errors::{
    AppendError, AtomicWriteError, ClaimDurability, ClaimRemovalError, ClaimRemovalOutcome,
    ClaimUnchangedReason, ExistingParentLockError, FlatDirectoryError, IdentityChangeDisposition,
    LeaseError, LockError, LockTimeout, MalformedDataError, NoReplacePrimitive, PathError,
    PathEscapeError, ReadError, SegmentIdentityError, SnapshotError,
};
#[cfg(unix)]
pub use flat_directory::{
    FlatDirectory, create_or_open_flat_directory_bound, list_flat_directory,
    list_flat_directory_checked, list_flat_directory_matching, open_flat_directory_bound,
    read_observed_file, read_observed_file_bounded, read_observed_root_file_bounded,
};
pub use health_marker::{
    DayMarkerPairStatus, HealthMarker, HealthMarkerError, HealthMarkerKind, HealthMarkerState,
    PublishOutcome, bump_body_marker, bump_stream_marker, day_marker_pair_status,
    day_marker_pair_status_with_daily_modified, health_marker_path,
    publish_daily_marker_if_current, read_health_marker,
};
pub use identifier::{IdentifierMintError, is_uuid_v4, mint_uuid_v4};
pub use inventory_budget::{InventoryBudget, InventoryBudgetLimit};
#[cfg(all(unix, feature = "test-hooks"))]
pub use journal_root::{AcquisitionPrimitive, run_with_acquisition_fault};
pub use journal_root::{
    DirectoryIdentityWitness, JournalEntryKind, JournalRoot, JournalRootError, ObjectIdentity,
    WindowsRefusalCategory,
};
#[cfg(all(windows, feature = "test-hooks"))]
pub use journal_root::{
    WindowsAcquisitionPrimitive, WindowsAcquisitionTrace, run_with_windows_acquisition_fault,
    run_with_windows_acquisition_trace,
};
#[cfg(any(unix, windows))]
pub use jsonl_integrity::{
    DamagedJsonlLine, JsonlDamageKind, JsonlInspection, JsonlQuarantine,
    OPERATIONAL_HEAL_RECURRENCE, OPERATIONAL_HEAL_WINDOW, OperationalHeal,
    OperationalHealRecurrence, inspect_jsonl, inspect_jsonl_bytes, journal_relative_path,
    operational_heal_recurrence, operational_heals_since, quarantine_damaged_jsonl_lines,
};
#[cfg(unix)]
pub use lease::probe_exclusive_flock_no_release;
#[cfg(any(unix, windows))]
pub use lease::{
    DEFAULT_LEASE_ATTEMPTS, DEFAULT_LEASE_MODE, DEFAULT_LEASE_RETRY_MAX, FileLease, LeaseOptions,
    acquire_file_lease, acquire_file_lease_bound_checked, acquire_file_lease_checked,
};
pub use legacy_log_alias::{
    LegacyAliasCleanupError, LegacyAliasCleanupReport, LegacyAliasDisposition,
    LegacyAliasObservation, LegacyAliasObservationResult, LegacyAliasRefusal, LegacyAliasRefused,
    LegacyAliasSkippedDay, LegacyAliasTarget, cleanup_legacy_log_aliases,
    observe_legacy_alias_symlink, remove_observed_legacy_alias_symlink,
};
#[cfg(any(unix, windows))]
pub use locking::hold_shared_lock;
#[cfg(any(unix, windows))]
pub use locking::{
    BoundParentLock, acquire_existing_parent_lock_bound,
    acquire_existing_parent_lock_bound_checked, hold_exclusive_parent_lock_bound_checked,
    hold_lock_bound_checked, open_existing_parent_lock_bound,
};
#[cfg(any(unix, windows))]
pub use locking::{
    DEFAULT_LOCK_POLL_INTERVAL, DEFAULT_LOCK_TIMEOUT, ExistingParentLock, FileLock, LockOptions,
    acquire_existing_parent_lock, hold_daily_location_admission, hold_existing_lock, hold_lock,
    hold_lock_checked, hold_or_reuse_lock, hold_or_reuse_lock_checked, read_only_locks_enabled,
    set_read_only_locks,
};
#[cfg(any(unix, windows))]
pub use locking::{lock_is_held, lock_is_held_by_any};
pub use media::publish_directory_noreplace;
pub use name_admission::{
    ClaimName, ConflictEntry, ConflictKind, NameAdmissionError, NameAdmissionReason,
    NoFollowEntryKind, StreamName, check_portable_component,
};
pub use observation::{FileObservation, FlatDirectoryEntry, NativeMtime, UnmatchedEntryPolicy};
pub use path_ownership::{PathGateGuard, current_thread_holds_lock, hold_path_gate};
pub use paths::{
    ContainedChildFile, DEFAULT_STREAM, DaySegments, DirEntry, DirEntryKind, PathOrDay,
    RecordIdentity, Segment, SegmentLayout, SegmentLocatorIdentity, StreamLocation,
    any_day_segment, check_record_identities, check_unique_record_keys, contained_path,
    create_directory_with_mode, day_dirs, day_path, ensure_directory, inspect_contained_child_file,
    is_day_key, is_not_there, is_segment_key, iter_segments, iter_segments_with_stream_filter,
    iter_stream_segments, list_dir_entries, list_dir_entries_bounded, path_lexists,
    read_day_segments, realpath_non_strict, resolve_configured_journal, resolve_journal_path,
    same_directory, segment_key_os, segment_origin, segment_path, utf8_identities,
};
#[cfg(unix)]
pub use readers::read_bytes_bound;
#[cfg(all(unix, feature = "test-hooks"))]
pub use readers::{
    BoundReadPrimitive, run_with_bound_read_barrier, run_with_bound_read_fault,
    run_with_bound_read_fault_trace, run_with_two_bound_read_barriers,
};
pub use readers::{
    JsonlReadReport, JsonlRecord, MalformedPolicy, read_bytes, read_json, read_jsonl,
    read_jsonl_log, read_jsonl_with_report, read_optional_text, read_regular_file_capped,
    read_relative_file_bounded, read_text, visit_health_log_with_report,
};
pub use removal::{
    DISCARDED_IMPORT_RECORD, is_discarded_import, remove_contained_tree, remove_dir_all,
};
pub use snapshot::{
    JournalSnapshot, SnapshotDirectory, SnapshotFile, capture_snapshot, restore_snapshot,
};
#[cfg(any(unix, windows))]
pub use staged::{
    ExclusiveStagedDir, StagedDirOptions, StagedWriteError, publish_staged_dir,
    publish_staged_dir_exclusive,
};
pub use strict_segment::{
    ExactLookupError, StrictCreateError, StrictDayResolver, create_segment_parent_strict,
    create_segment_strict, preflight_segment_admission, resolve_segment_exact,
    resolve_segment_locator_exact, resolve_stream_exact,
};
#[cfg(windows)]
pub use windows_disk_space::{
    WindowsDiskSpace, windows_available_disk_bytes, windows_disk_space, windows_volume_serial,
};
#[cfg(windows)]
pub use windows_identity::{WindowsFileIdentity, windows_file_identity};
#[cfg(windows)]
pub use windows_inventory::{
    WindowsCheckedFileReader, WindowsCheckedReadSession, WindowsInventory, WindowsInventoryEntry,
    WindowsInventoryError, WindowsLiveFileReader, enumerate_windows_inventory,
    enumerate_windows_inventory_live_pruned,
    enumerate_windows_inventory_live_pruned_allowing_symlinks, enumerate_windows_inventory_pruned,
    enumerate_windows_inventory_pruned_allowing_symlinks, open_windows_inventory_file_reader,
    open_windows_inventory_file_reader_live, read_windows_inventory_file,
    read_windows_inventory_live_snapshot, revalidate_windows_live_entry,
};
#[cfg(all(windows, feature = "test-hooks"))]
pub use windows_inventory::{
    WindowsInventoryPrimitive, WindowsInventoryTrace, run_with_windows_inventory_fault,
    run_with_windows_inventory_trace,
};
#[cfg(all(windows, feature = "test-hooks"))]
pub use windows_lock::{
    WindowsLockFileExSubstitution, WindowsUnlockFileExObservation,
    run_with_forced_post_lock_identity_mismatch, run_with_windows_lock_file_ex_substitution,
    run_with_windows_lock_file_ex_trace, run_with_windows_unlock_file_ex_observation,
};
#[cfg(windows)]
pub use windows_sync_dir::{
    WindowsFlatDirectory, create_or_open_windows_flat_directory_bound, list_windows_flat_directory,
    list_windows_flat_directory_checked, list_windows_flat_directory_matching,
    open_windows_flat_directory_bound, open_windows_regular_file_from_bound_parent,
    read_windows_observed_file_bounded, remove_windows_observed_file_bounded,
};
#[cfg(windows)]
pub use windows_volumes::{
    WindowsDisk, WindowsDiskKind, WindowsVolume, windows_asks_nobody, windows_disks,
    windows_rename_new, windows_volume, windows_volume_name, windows_volume_paths,
};

/// Digest of the Markdown being published, held until its matching weekly
/// JSON is committed. Search and notifications wait for the pair.
pub fn week_publication_path(journal: &std::path::Path, start: &str) -> std::path::PathBuf {
    journal.join("health/weekly-publication").join(start)
}

pub fn week_publication_pending(journal: &std::path::Path, start: &str) -> bool {
    !matches!(
        path_lexists(&week_publication_path(journal, start)),
        Ok(false)
    )
}
