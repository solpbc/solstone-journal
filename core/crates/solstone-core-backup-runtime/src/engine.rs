// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Backup, prune, verification, and archive operations.

use solstone_core_window_catalog as copy;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use solstone_core_backup::{
    BackupKeys, Check, Destination, FilesUntold, HostedBinding, VERIFICATION_INTEGRITY_REASONS,
    assemble_backend_env, clear_backup_config, delete_hosted_binding, format_recovery_key_display,
    get_backup_config, hosted_storage, own_storage, part_to_read_again, read_setup_in_use,
    record_backup_attempt, record_checks, record_files_untold, record_prune_result,
    record_restore_result,
};
use solstone_core_journal_io::{JournalRoot, media::ArchiveSource};

use crate::hosted_runtime::{
    HostedCredsReason, HostedCredsUnavailable, HttpTransport, RotateHostedTokenError,
    RuntimeResolution, UreqHttpTransport, fetch_hosted_credentials, hosted_append_only_session,
    hosted_session, resolve_runtime, rotate_hosted_token_at_root, same_hosted_storage_coordinates,
};
use crate::runner::{ToolRunner, reason_for_returncode, run_restic, select_summary};
use crate::storage_use::{self, CHECKING, DAMAGED, StorageUse, StorageUseRefusal, TURNING_OFF};

pub const ARCHIVE_TAG: &str = "solstone-archive";
/// A restore during setup puts this on every backup newer than the one it
/// restored. Those hold what the restored journal doesn't, so rotation keeps
/// them, as it keeps archives.
pub const KEPT_BEFORE_RESTORE_TAG: &str = "solstone-kept-before-restore";
use solstone_core_backup::archive_activity::{
    OwnedPreparedArchiveHold, OwnedPreparedArchiveOperation, OwnedUnusedArchiveRetirement,
    PreparedArchiveOperation, UnusedArchiveRelease,
};
pub use solstone_core_backup::archive_admission::{
    ARCHIVE_BACKUP_TIMEOUT_SECONDS, ARCHIVE_LS_TIMEOUT_SECONDS, Clock,
};
use solstone_core_backup::archive_admission::{AdmissionError, ArchiveCancellation};
use solstone_core_backup::archive_readback::{
    ArchiveEndpointCapture, ArchivePredecessorCapture, ArchiveWriterObservation,
    DirectArchiveEffects, DirectReadCompletion, OFFLOAD_ARCHIVE_TAG, OwnedArchiveCreator,
    OwnedDirectReadHold, OwnedReadOperation, OwnedReadbackAdmissionError, OwnedSettledDirectRead,
    ReadbackError, RefusedDirectRead,
};
use solstone_core_backup::lock_wait::retry_lock;
pub const BACKUP_TIMEOUT_SECONDS: u64 = 6 * 60 * 60;
pub const INITIAL_BACKUP_TIMEOUT_SECONDS: u64 = 48 * 60 * 60;
pub const PRUNE_TIMEOUT_SECONDS: u64 = 2 * 60 * 60;
/// Its schedule stops clean-up after three hours. This leaves time to save.
const PRUNE_AND_CHECK: Duration = Duration::from_secs(175 * 60);
/// Less than this isn't worth starting a check for.
const SHORTEST_CHECK: Duration = Duration::from_secs(5 * 60);
pub const PRUNE_MAX_REPACK_SIZE: &str = "1G";
pub const KEY_LABEL_TIMEOUT_SECONDS: u64 = 5 * 60;
pub const UNLOCK_TIMEOUT_SECONDS: u64 = 5 * 60;
pub const VERIFY_TIMEOUT_SECONDS: u64 = 60 * 60;

/// Write boundary for whole-journal restore attempts.
pub trait RestoreRecorder {
    #[allow(clippy::too_many_arguments)] // Mirrors backup's owner-owned record API.
    fn record(
        &self,
        journal: &Path,
        status: &str,
        time: Value,
        reason: Value,
        scope: &str,
        day: Value,
        segments_selected: Value,
        segments_restored: Value,
        files_expected: Value,
        files_restored: Value,
        bytes_expected: Value,
        bytes_restored: Value,
    ) -> Result<(), solstone_core_backup::BackupError>;

    /// What that restore couldn't tell, beside its result.
    fn record_untold(
        &self,
        journal: &Path,
        untold: &FilesUntold,
    ) -> Result<(), solstone_core_backup::BackupError> {
        record_files_untold(journal, untold)
    }
}

/// Production restore-attempt writer. Backup remains the sole state owner.
pub struct NativeRestoreRecorder;
impl RestoreRecorder for NativeRestoreRecorder {
    fn record(
        &self,
        journal: &Path,
        status: &str,
        time: Value,
        reason: Value,
        scope: &str,
        day: Value,
        segments_selected: Value,
        segments_restored: Value,
        files_expected: Value,
        files_restored: Value,
        bytes_expected: Value,
        bytes_restored: Value,
    ) -> Result<(), solstone_core_backup::BackupError> {
        record_restore_result(
            journal,
            status,
            time,
            reason,
            scope,
            day,
            segments_selected,
            segments_restored,
            files_expected,
            files_restored,
            bytes_expected,
            bytes_restored,
            0,
            None,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JournalMaintenanceError;
impl fmt::Display for JournalMaintenanceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("journal maintenance failed")
    }
}
impl std::error::Error for JournalMaintenanceError {}

/// Full journal scan boundary used after a restore.
pub trait JournalMaintenance {
    fn full_scan(&self, journal: &Path) -> Result<(), JournalMaintenanceError>;
}

/// Production implementation of post-restore journal maintenance.
pub struct NativeJournalMaintenance;
impl JournalMaintenance for NativeJournalMaintenance {
    fn full_scan(&self, journal: &Path) -> Result<(), JournalMaintenanceError> {
        solstone_core_indexer_store::todo::enqueue_token(
            journal,
            solstone_core_indexer_store::todo::Token::ScanFull,
        )
        .map_err(|_| JournalMaintenanceError)
    }
}

/// Explicit dependencies for native backup runtime operations.
pub struct BackupServices<'a> {
    pub runner: &'a dyn ToolRunner,
    pub http: &'a dyn HttpTransport,
    pub clock: &'a dyn Clock,
    /// Captured execution authority; readiness/install remains resolution authority.
    pub restic: Option<crate::runner::ResticInvocation<'a>>,
    /// Required only for operated append-only backup/archive sessions.
    pub rclone_path: Option<&'a Path>,
    pub version: &'a str,
    pub journal_maintenance: &'a dyn JournalMaintenance,
}

impl BackupServices<'_> {
    pub fn restic_invocation(&self) -> Result<crate::runner::ResticInvocation<'_>, String> {
        self.restic.ok_or_else(|| "restic_unavailable".to_owned())
    }

    /// Linked and admitted archive selection. Offload and ordinary backup stay
    /// on `restic_path`, which remains executable-only.
    pub fn archive_invocation(&self) -> Result<crate::runner::ResticInvocation<'_>, String> {
        self.restic_invocation()
    }

    /// Offload and ordinary backup stay executable-only.
    pub fn restic_path(&self) -> Result<&Path, String> {
        self.restic_invocation()?
            .executable_path()
            .ok_or_else(|| "restic_unavailable".to_owned())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupResult {
    pub status: String,
    pub snapshot_id: Option<String>,
    pub error_reason: Option<String>,
    /// What restic said it could not read, when it said anything.
    ///
    /// 🔴 The tool already hands us the reason per file, on its JSON stderr, and
    /// the runner already captures it. Discarding it and telling the owner to
    /// go check their permissions is sending them elsewhere for an answer this
    /// line is holding -- and it is a guess: a vanished file, an I/O error and a
    /// mode problem all land here and only one of them is a permission problem.
    pub unreadable: Option<UnreadableSources>,
    /// Journal-relative directory links observed when preparing this snapshot.
    pub linked_folders: Vec<String>,
    pub detail: Option<String>,
    /// What the tool or the service said went wrong. Kept with the result for
    /// the owner to open, and never printed by a scheduled run.
    pub error_text: Option<String>,
}

/// The source-read failures behind a partial backup, as restic reported them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadableSources {
    /// How many source files restic reported it could not read.
    pub count: usize,
    /// The first reason verbatim, for an owner who has one thing to fix.
    pub first_reason: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PruneResult {
    pub status: String,
    pub error_reason: Option<String>,
    /// As in [`BackupResult`].
    pub error_text: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationResult {
    pub status: String,
    pub reason: Option<String>,
    pub checked_subset: Option<String>,
    /// As in [`BackupResult`].
    pub error_text: Option<String>,
}

impl VerificationResult {
    /// Whether it says how the backup is, good or bad.
    fn finished(&self) -> bool {
        self.reason
            .as_deref()
            .is_none_or(|reason| VERIFICATION_INTEGRITY_REASONS.contains(&reason))
    }
}

/// Why there is no storage to use, and what it or its service said.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unreached {
    pub reason: String,
    pub error_text: Option<String>,
}

impl From<String> for Unreached {
    fn from(reason: String) -> Self {
        Self {
            reason,
            error_text: None,
        }
    }
}

impl From<&str> for Unreached {
    fn from(reason: &str) -> Self {
        reason.to_owned().into()
    }
}

impl From<HostedCredsUnavailable> for Unreached {
    fn from(refused: HostedCredsUnavailable) -> Self {
        Self {
            reason: refused.reason_code().to_owned(),
            error_text: refused.error_text,
        }
    }
}

pub(crate) struct Runtime {
    verifier_binding: Option<HostedBinding>,
    pub(crate) destination: Destination,
    password: String,
    backend_env: BTreeMap<String, Option<String>>,
    global_options: Vec<String>,
}

/// An admitted backup run bound to one resolved journal and captured configuration.
///
/// ```compile_fail,E0451
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// let _ = AdmittedCapability { _private: () };
/// ```
///
/// ```compile_fail,E0599
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// let _ = AdmittedCapability::default();
/// ```
///
/// ```compile_fail,E0277
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// let _ = serde_json::from_str::<AdmittedCapability>("{}");
/// ```
///
/// ```compile_fail,E0277
/// use std::path::PathBuf;
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_convert(capability: AdmittedCapability) {
///     let _: PathBuf = capability.into();
/// }
/// ```
///
/// ```compile_fail,E0277
/// use std::path::Path;
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn needs_path<T: AsRef<Path>>(_: T) {}
///
/// fn cannot_as_ref(capability: AdmittedCapability) {
///     needs_path(capability);
/// }
/// ```
///
/// ```compile_fail,E0277
/// use std::borrow::Borrow;
/// use std::path::Path;
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_borrow(capability: AdmittedCapability) {
///     let _: &Path = Borrow::<Path>::borrow(&capability);
/// }
/// ```
///
/// ```compile_fail,E0277
/// use std::ops::Deref;
/// use std::path::Path;
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_deref(capability: AdmittedCapability) {
///     let _: &Path = Deref::deref(&capability);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_clone(capability: AdmittedCapability) {
///     let _: AdmittedCapability = capability.clone();
/// }
/// ```
///
/// ```compile_fail,E0382
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn consume(_: AdmittedCapability) {}
///
/// fn cannot_copy(capability: AdmittedCapability) {
///     consume(capability);
///     consume(capability);
/// }
/// ```
///
/// ```compile_fail,E0277
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_debug(capability: &AdmittedCapability) {
///     let _ = format!("{capability:?}");
/// }
/// ```
///
/// ```compile_fail,E0277
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_display(capability: &AdmittedCapability) {
///     let _ = format!("{capability}");
/// }
/// ```
///
/// ```compile_fail,E0277
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn requires_serialize<T: serde::Serialize>(_: T) {}
///
/// fn cannot_serialize(capability: AdmittedCapability) {
///     requires_serialize(capability);
/// }
/// ```
///
/// ```compile_fail,E0616
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_read_journal(capability: AdmittedCapability) {
///     let _ = capability.resolved_journal;
/// }
/// ```
///
/// ```compile_fail,E0616
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_read_timeout(capability: AdmittedCapability) {
///     let _ = capability.timeout_seconds;
/// }
/// ```
///
/// ```compile_fail,E0616
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_read_keys(capability: AdmittedCapability) {
///     let _ = capability.keys;
/// }
/// ```
///
/// ```compile_fail,E0616
/// use solstone_core_backup_runtime::AdmittedCapability;
///
/// fn cannot_read_mode(capability: AdmittedCapability) {
///     let _ = capability.mode;
/// }
/// ```
///
/// ```compile_fail,E0382
/// use solstone_core_backup_runtime::{
///     AdmittedCapability, BackupServices, Clock, ClosedToolError,
/// };
///
/// fn cannot_execute_then_record(
///     capability: AdmittedCapability,
///     services: &BackupServices<'_>,
///     clock: &dyn Clock,
/// ) {
///     let _ = capability.execute(services);
///     let _ = capability.record_tool_error(
///         clock,
///         ClosedToolError::ResticUnavailable {
///             detail: "d".into(),
///             guidance: "g".into(),
///         },
///     );
/// }
/// ```
///
/// ```compile_fail,E0382
/// use solstone_core_backup_runtime::{
///     AdmittedCapability, BackupServices, Clock, ClosedToolError,
/// };
///
/// fn cannot_record_then_execute(
///     capability: AdmittedCapability,
///     services: &BackupServices<'_>,
///     clock: &dyn Clock,
/// ) {
///     let _ = capability.record_tool_error(
///         clock,
///         ClosedToolError::RcloneUnavailable {
///             detail: "d".into(),
///             guidance: "g".into(),
///         },
///     );
///     let _ = capability.execute(services);
/// }
/// ```
///
/// ```compile_fail
/// #![deny(unused_must_use)]
/// use std::path::Path;
/// use solstone_core_backup_runtime::{prepare, AdmittedCapability, Clock};
///
/// fn drops_the_capability(journal: &Path, clock: &dyn Clock) {
///     let capability: AdmittedCapability = prepare(journal, clock).unwrap();
///     capability;
/// }
/// ```
#[must_use = "an admitted backup capability must be executed or recorded as a tool-resolution error"]
pub struct AdmittedCapability {
    pub(crate) resolved_journal: PathBuf,
    pub(crate) timeout_seconds: u64,
    pub(crate) keys: BackupKeys,
    pub(crate) mode: AdmittedBackupMode,
    setup_fingerprint: Option<String>,
    learn_storage: Option<String>,
    // Keeps a turn-off out until this backup's result is recorded.
    storage: StorageUse,
    pub(crate) _private: (),
}

pub(crate) enum AdmittedBackupMode {
    Byo {
        destination: Destination,
    },
    Operated {
        binding: HostedBinding,
        needs_pass_upgrade: bool,
    },
}

/// Tool-resolution failure closed to restic or rclone unavailability.
///
/// The vocabulary is externally exhaustive:
///
/// ```
/// use solstone_core_backup_runtime::ClosedToolError;
///
/// fn reason(error: ClosedToolError) -> &'static str {
///     match error {
///         ClosedToolError::ResticUnavailable { .. } => "restic_unavailable",
///         ClosedToolError::RcloneUnavailable { .. } => "rclone_unavailable",
///     }
/// }
/// # assert_eq!(reason(ClosedToolError::ResticUnavailable { detail: "missing".into(), guidance: solstone_core_installed_payload::guidance::MANIFEST_MISSING.into() }), "restic_unavailable");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClosedToolError {
    ResticUnavailable { detail: String, guidance: String },
    RcloneUnavailable { detail: String, guidance: String },
}

impl ClosedToolError {
    pub fn detail(&self) -> &str {
        match self {
            Self::ResticUnavailable { detail, .. } => detail,
            Self::RcloneUnavailable { detail, .. } => detail,
        }
    }

    pub fn guidance(&self) -> &str {
        match self {
            Self::ResticUnavailable { guidance, .. } => guidance,
            Self::RcloneUnavailable { guidance, .. } => guidance,
        }
    }
}

impl fmt::Display for ClosedToolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ResticUnavailable { .. } => "restic_unavailable",
            Self::RcloneUnavailable { .. } => "rclone_unavailable",
        })
    }
}

impl std::error::Error for ClosedToolError {}

enum BackupAdmissionTerminal {
    Skip,
    /// The owner is turning backup off right now.
    TurningOff,
    /// The owner paused backup; nothing reaches the destination until resume.
    Paused,
    Unresolved,
    Error {
        record_journal: PathBuf,
        reason: &'static str,
        error_text: String,
    },
}

pub(crate) fn value_env(destination: &Destination) -> Option<BTreeMap<String, Option<String>>> {
    assemble_backend_env(destination).ok().map(|env| {
        env.into_iter()
            .map(|(key, value)| (key, value.as_str().map(str::to_owned)))
            .collect()
    })
}

/// The runtime, and the name of the storage it is for, from one read of the
/// settings. The name is there also when that storage can't be reached.
pub(crate) fn runtime_and_storage(
    journal: &Path,
    services: &BackupServices<'_>,
    scope: &str,
) -> (Result<Option<Runtime>, Unreached>, Option<String>) {
    match resolve_runtime(journal) {
        Ok(RuntimeResolution::Skip) => (Ok(None), None),
        Ok(RuntimeResolution::Byo { destination, keys }) => {
            let storage = own_storage(&destination.repository);
            let runtime = value_env(&destination)
                .map(|backend_env| {
                    Some(Runtime {
                        verifier_binding: None,
                        destination,
                        password: keys.daily_key,
                        backend_env,
                        global_options: vec![],
                    })
                })
                .ok_or_else(|| "failed".into());
            (runtime, Some(storage))
        }
        Ok(RuntimeResolution::Operated { binding }) => {
            let storage = hosted_storage(&binding);
            let runtime = hosted_runtime(journal, services, scope, binding);
            (runtime.map(Some), Some(storage))
        }
        Err(error) => (Err(error.into()), None),
    }
}

fn hosted_runtime(
    journal: &Path,
    services: &BackupServices<'_>,
    scope: &str,
    mut binding: HostedBinding,
) -> Result<Runtime, Unreached> {
    let granted = if scope == "backup" { "operated" } else { scope };
    let credentials =
        match fetch_hosted_credentials(services.http, &binding, granted, services.version) {
            Ok(creds) => creds,
            Err(err) if err.reason == HostedCredsReason::BindingInvalid => {
                if let Some(fresh) = solstone_core_backup::load_hosted_binding(journal)
                    && same_hosted_storage_coordinates(&fresh, &binding)
                    && fresh.broker_token != binding.broker_token
                {
                    binding = fresh;
                    fetch_hosted_credentials(services.http, &binding, granted, services.version)?
                } else {
                    return Err(err.into());
                }
            }
            Err(err) => return Err(err.into()),
        };
    let session = hosted_session(&binding, &credentials).map_err(|_| "failed")?;
    let runtime = Runtime {
        verifier_binding: (credentials.supports_recovery_verifier && scope == "maintenance")
            .then_some(binding),
        destination: session.destination,
        password: resolve_keys(journal)?,
        backend_env: session
            .backend_env
            .into_iter()
            .map(|(key, value)| (key, Some(value)))
            .collect(),
        global_options: session.global_options,
    };
    // Only the operated maintenance credential response supplies this
    // writable session. A BYO destination's append-only intent stays intact.
    #[cfg(target_os = "ios")]
    let runtime = if scope == "maintenance" {
        without_ios_append_only(runtime)
    } else {
        runtime
    };
    Ok(runtime)
}

fn resolve_keys(journal: &Path) -> Result<String, String> {
    solstone_core_backup::get_keys(journal)
        .ok()
        .flatten()
        .map(|keys| keys.daily_key)
        .ok_or_else(|| "failed".into())
}

pub(crate) fn restic(
    services: &BackupServices<'_>,
    runtime: &Runtime,
    mut args: Vec<String>,
    json_output: bool,
    timeout: u64,
    max_repack_size: Option<&str>,
) -> Result<crate::runner::ResticResult, String> {
    let restic_path = services.restic_invocation()?;
    let mut full = Vec::new();
    full.append(&mut runtime.global_options.clone());
    let waits_for_repository = matches!(
        args.first().map(String::as_str),
        Some("backup" | "forget" | "check")
    );
    full.append(&mut args);
    if waits_for_repository {
        full.extend(retry_lock(Duration::from_secs(timeout)));
    }
    run_restic(
        services.runner,
        &full,
        &runtime.destination.repository,
        &runtime.password,
        restic_path,
        Some(&runtime.backend_env),
        json_output,
        max_repack_size,
        Some(Duration::from_secs(timeout)),
        &[],
    )
    .map_err(|_| "failed".into())
}

/// Run another restic-compatible program (the journal's erase helper) with this
/// runtime's repository, password, backend environment and global options.
pub(crate) fn run_program(
    services: &BackupServices<'_>,
    runtime: &Runtime,
    program: &Path,
    args: Vec<String>,
    timeout: u64,
) -> Result<crate::runner::ResticResult, String> {
    let mut full = runtime.global_options.clone();
    full.extend(args);
    run_restic(
        services.runner,
        &full,
        &runtime.destination.repository,
        &runtime.password,
        program,
        Some(&runtime.backend_env),
        false,
        None,
        Some(Duration::from_secs(timeout)),
        &[],
    )
    .map_err(|_| "failed".into())
}

fn unlock(services: &BackupServices<'_>, runtime: &Runtime) {
    let _ = restic(
        services,
        runtime,
        vec!["unlock".into()],
        false,
        UNLOCK_TIMEOUT_SECONDS,
        None,
    );
}
#[cfg(test)]
fn backup_args(resolved_journal: &Path) -> Vec<String> {
    backup_args_for(resolved_journal, cfg!(target_os = "ios"))
}

fn backup_args_for(resolved_journal: &Path, linked: bool) -> Vec<String> {
    let mut args = vec![
        "backup".into(),
        crate::restic_filesystem_path(resolved_journal),
    ];
    // The linked walker applies this policy inside its held source.
    if !linked {
        args.extend([
            // Restic checks this while it walks. A concurrent photo install may
            // already have written original.jpg with the raw selection still private.
            "--exclude-if-present".into(),
            format!(
                "library_photo_result.json:{}",
                solstone_core_journal_io::copy_excludes::PENDING_LIBRARY_PHOTO_TAG
            ),
        ]);
    }
    // Interrupted desktop adoption may leave a decrypted server here.
    args.extend([
        "--exclude".into(),
        crate::restic_paths::rooted_exclude(resolved_journal, ".pds-restore-*"),
    ]);
    for excluded in solstone_core_journal_io::copy_excludes::COPY_EXCLUDES {
        args.extend([
            "--exclude".into(),
            crate::restic_paths::rooted_exclude(resolved_journal, excluded),
        ]);
    }
    args
}

pub(crate) struct PreparedBackup {
    linked_folders: Vec<String>,
    pub(crate) args: Vec<String>,
    // The child reads this file while running; keep it private and alive throughout.
    _exclude_file: tempfile::NamedTempFile,
    _independent_inputs: Option<tempfile::NamedTempFile>,
}

// Restic protects the whole directory containing a pending photo tag. An
// explicit regular-file input preserves an independent recording at the same
// coordinate. The parent walk still suppresses partially installed photos.
fn include_mixed_recordings(
    photos: &Path,
    inputs: &mut Option<tempfile::NamedTempFile>,
) -> std::io::Result<()> {
    use std::io::Write;
    match fs::symlink_metadata(photos) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    }
    for segment in fs::read_dir(photos)? {
        let segment = segment?;
        if !segment.file_type()?.is_dir()
            || segment.file_name().as_encoded_bytes().starts_with(b".")
        {
            continue;
        }
        let dir = segment.path();
        let tag = solstone_core_journal_io::copy_excludes::PENDING_LIBRARY_PHOTO_TAG;
        // A restored pending segment may contain only the verdict and audio.
        // Only the exact tag can suppress children in the ordinary restic walk.
        if !fs::symlink_metadata(dir.join("library_photo_result.json"))
            .is_ok_and(|m| m.is_file() && m.len() == tag.len() as u64)
        {
            continue;
        }
        for item in fs::read_dir(dir)? {
            let item = item?;
            let path = item.path();
            if !item.file_type()?.is_file()
                || !solstone_core_processing_record::media::independent_recording(&path)
            {
                continue;
            }
            let f = match inputs {
                Some(f) => f,
                None => inputs.insert(tempfile::NamedTempFile::new()?),
            };
            #[cfg(unix)]
            f.write_all(path.as_os_str().as_encoded_bytes())?;
            #[cfg(not(unix))]
            f.write_all(crate::restic_filesystem_path(&path).as_bytes())?;
            f.write_all(&[0])?;
        }
    }
    Ok(())
}

pub(crate) fn prepare_backup_args(root: &Path) -> std::io::Result<PreparedBackup> {
    prepare_backup_for(root, cfg!(target_os = "ios"))
}

// A disconnected drive can make the target unreadable. Restic still saves
// only the link. Omit known file links and the journal's old instruction links.
fn linked_folder(path: &Path) -> bool {
    if path.metadata().is_ok_and(|m| !m.is_dir()) {
        return false;
    }
    !path.file_name().is_some_and(|name| {
        ["CLAUDE.md", "GEMINI.md"].iter().any(|alias| {
            name == *alias
                || (cfg!(windows) && name.eq_ignore_ascii_case(std::ffi::OsStr::new(alias)))
        })
    })
}

fn prepare_backup_for(root: &Path, linked: bool) -> std::io::Result<PreparedBackup> {
    use solstone_core_journal_io::copy_excludes::{
        BODY_DATABASES, LEGACY_DAY_DATABASES, SQLITE_SUFFIXES,
    };
    use std::io::Write;

    let mut excludes = tempfile::NamedTempFile::new()?;
    let mut add_slots = |parent: &str, names: &[&str]| -> std::io::Result<()> {
        for name in names {
            for suffix in SQLITE_SUFFIXES {
                let member = format!("{parent}/{name}{suffix}");
                match fs::symlink_metadata(root.join(&member)) {
                    Ok(metadata) if metadata.is_dir() => continue,
                    Ok(_) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error),
                }
                let pattern = crate::restic_paths::rooted_exclude(root, &member);
                if pattern.contains(['\r', '\n']) {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        copy::text(
                            copy::ENGLISH,
                            "journal.window.backup.detail.path.line.break",
                        ),
                    ));
                }
                // restic expands environment variables in exclude files.
                writeln!(excludes, "{}", pattern.replace('$', "$$"))?;
            }
        }
        Ok(())
    };
    // Restic records directory links without copying their contents. Look
    // only at the root and the day entries already inspected below.
    let mut linked_folders = Vec::new();
    if !linked && let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_symlink()) && linked_folder(&entry.path())
            {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !solstone_core_journal_io::copy_excludes::copy_excluded(&name) {
                    linked_folders.push(name);
                }
            }
        }
    }
    let mut independent_inputs = None;
    let chronicle = root.join("chronicle");
    // Explicit restic inputs must never traverse a linked chronicle.
    let real_chronicle = fs::symlink_metadata(&chronicle).is_ok_and(|m| m.is_dir());
    add_slots("imports", BODY_DATABASES)?;
    match fs::read_dir(root.join("chronicle")) {
        Ok(days) => {
            for day in days {
                let day = day?;
                let name = day.file_name();
                let Some(name) = name.to_str() else { continue };
                if name.len() != 8 || !name.bytes().all(|byte| byte.is_ascii_digit()) {
                    continue;
                }
                let kind = day.file_type()?;
                if real_chronicle && !linked && kind.is_symlink() && linked_folder(&day.path()) {
                    linked_folders.push(format!("chronicle/{name}"));
                }
                if kind.is_dir() {
                    // Day databases only ever live in a real indexer directory.
                    // Naming them for every other day costs restic a match per
                    // walked path per line, every run.
                    match fs::symlink_metadata(day.path().join("indexer")) {
                        Ok(metadata) if metadata.is_dir() => {
                            add_slots(&format!("chronicle/{name}/indexer"), LEGACY_DAY_DATABASES)?
                        }
                        Ok(_) => {}
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => return Err(error),
                    }
                    if real_chronicle && !linked {
                        include_mixed_recordings(
                            &day.path().join("photos"),
                            &mut independent_inputs,
                        )?;
                    }
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    for member in body_card_downloads(root)? {
        let pattern = crate::restic_paths::rooted_exclude(root, &member);
        if pattern.contains(['\r', '\n']) {
            return Err(std::io::Error::other(copy::text(
                copy::ENGLISH,
                "journal.window.backup.detail.path.line.break",
            )));
        }
        writeln!(excludes, "{}", pattern.replace('$', "$$"))?;
    }
    let admitted =
        solstone_core_journal_io::JournalRoot::open(root).map_err(std::io::Error::other)?;
    // A few rooted shapes rather than a line per log: restic scans every line
    // for every walked path, every run.
    solstone_core_journal_io::operational_log::visit_runtime_log_exclusions(
        &admitted,
        |relative| {
            let pattern = crate::restic_paths::rooted_exclude(root, relative);
            if pattern.contains(['\r', '\n']) {
                return Err(std::io::Error::other(copy::text(
                    copy::ENGLISH,
                    "journal.window.backup.detail.path.line.break",
                )));
            }
            writeln!(excludes, "{}", pattern.replace('$', "$$"))
        },
    )?;
    excludes.flush()?;
    let mut args = backup_args_for(root, linked);
    args.extend([
        "--exclude-file".into(),
        crate::restic_filesystem_path(excludes.path()),
    ]);
    if let Some(inputs) = independent_inputs.as_mut() {
        inputs.flush()?;
        args.extend([
            "--files-from-raw".into(),
            crate::restic_filesystem_path(inputs.path()),
        ]);
    }
    linked_folders.sort();
    Ok(PreparedBackup {
        linked_folders,
        args,
        _exclude_file: excludes,
        _independent_inputs: independent_inputs,
    })
}

/// The downloads uploaded on the Strava and Apple Health cards, as literal exclude patterns.
///
/// The card says the download isn't kept: its import reads it and removes it when the
/// run ends, and one never started is swept. No snapshot holds it meanwhile, whether
/// the import has started or not. Metadata that can't be read names nothing.
/// What a stop left of a discarded import is left out whole.
fn body_card_downloads(root: &Path) -> std::io::Result<Vec<String>> {
    const BODY_CARD_SOURCES: &[&str] = &["strava", "apple_health"];
    let imports = root.join("imports");
    let entries = match fs::read_dir(&imports) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut members = Vec::new();
    for entry in entries {
        let entry = entry?;
        let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if id.starts_with('.') || !entry.file_type()?.is_dir() {
            continue;
        }
        if solstone_core_journal_io::is_discarded_import(&entry.path()) {
            members.push(format!("imports/{}", literal_glob(&id)));
            continue;
        }
        let Ok(bytes) = fs::read(entry.path().join("import.json")) else {
            continue;
        };
        let Ok(Value::Object(metadata)) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        let from_card = metadata
            .get("source_hint")
            .and_then(Value::as_str)
            .is_some_and(|hint| BODY_CARD_SOURCES.contains(&hint));
        if !from_card {
            continue;
        }
        let Some(file_path) = metadata.get("file_path").and_then(Value::as_str) else {
            continue;
        };
        // Gone already: nothing to leave out.
        let Ok(download) = fs::canonicalize(file_path) else {
            continue;
        };
        let Ok(relative) = download.strip_prefix(imports.join(&id)) else {
            continue;
        };
        let parts: Option<Vec<String>> = relative
            .components()
            .map(|part| match part {
                std::path::Component::Normal(part) => part.to_str().map(literal_glob),
                _ => None,
            })
            .collect();
        if let Some(parts) = parts.filter(|parts| !parts.is_empty()) {
            members.push(format!("imports/{}/{}", literal_glob(&id), parts.join("/")));
        }
    }
    Ok(members)
}

/// A path component matched literally by restic's glob syntax.
fn literal_glob(component: &str) -> String {
    let mut literal = String::with_capacity(component.len());
    for character in component.chars() {
        match character {
            '*' => literal.push_str("[*]"),
            '?' => literal.push_str("[?]"),
            '[' => literal.push_str("[[]"),
            #[cfg(not(windows))]
            '\\' => literal.push_str("\\\\"),
            _ => literal.push(character),
        }
    }
    literal
}

fn resolve_backup_journal(journal: &Path) -> std::io::Result<PathBuf> {
    #[cfg(any(test, feature = "test-hooks"))]
    BACKUP_PATH_RESOLUTION_ATTEMPTS.with(|attempts| attempts.set(attempts.get() + 1));
    let resolved = fs::canonicalize(journal)?;
    if !fs::metadata(&resolved)?.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "backup journal must be a directory",
        ));
    }
    Ok(resolved)
}

fn keys_from_backup_config(config: &Map<String, Value>) -> Result<Option<BackupKeys>, ()> {
    match (config.get("daily_key"), config.get("recovery_key")) {
        (Some(Value::Null) | None, _) | (_, Some(Value::Null) | None) => Ok(None),
        (Some(Value::String(daily_key)), Some(Value::String(recovery_key))) => {
            format_recovery_key_display(recovery_key).map_err(|_| ())?;
            Ok(Some(BackupKeys {
                daily_key: daily_key.clone(),
                recovery_key: recovery_key.clone(),
            }))
        }
        _ => Err(()),
    }
}

fn destination_from_backup_config(config: &Map<String, Value>) -> Option<Destination> {
    let destination = config.get("destination")?.as_object()?;
    let repository = destination.get("repository")?.as_str()?;
    let backend = destination.get("backend")?.as_str()?;
    let credentials = match destination.get("credentials") {
        None => Map::new(),
        Some(Value::Object(credentials)) => credentials.clone(),
        Some(_) => return None,
    };
    Some(Destination {
        repository: repository.to_owned(),
        backend: backend.to_owned(),
        credentials,
    })
}

fn backup_timeout_seconds(config: &Map<String, Value>) -> u64 {
    config
        .get("last_backup")
        .and_then(Value::as_object)
        .filter(|last| {
            last.get("status") == Some(&Value::String("ok".into()))
                && last
                    .get("snapshot_id")
                    .and_then(Value::as_str)
                    .is_some_and(|id| !id.is_empty())
        })
        .map_or(INITIAL_BACKUP_TIMEOUT_SECONDS, |_| BACKUP_TIMEOUT_SECONDS)
}

fn prepare_backup_run(journal: &Path) -> Result<AdmittedCapability, BackupAdmissionTerminal> {
    let resolved_journal = match resolve_backup_journal(journal) {
        Ok(resolved_journal) => resolved_journal,
        Err(_) => {
            #[cfg(any(test, feature = "test-hooks"))]
            clear_backup_journal_resolved_hook();
            return Err(BackupAdmissionTerminal::Unresolved);
        }
    };
    #[cfg(any(test, feature = "test-hooks"))]
    run_on_backup_journal_resolved_hook();

    // Before the settings are read: a turn-off that comes later can't start, and
    // one that finished is seen in them.
    let storage = storage_use::share(&resolved_journal).map_err(|refusal| match refusal {
        StorageUseRefusal::Held => BackupAdmissionTerminal::TurningOff,
        StorageUseRefusal::Unavailable => BackupAdmissionTerminal::Error {
            record_journal: resolved_journal.clone(),
            reason: "failed",
            error_text: "the lock that keeps two backup jobs apart wasn't taken".into(),
        },
    })?;
    let config =
        get_backup_config(&resolved_journal).map_err(|error| BackupAdmissionTerminal::Error {
            record_journal: resolved_journal.clone(),
            reason: "failed",
            error_text: solstone_core_backup::settings_error(&error),
        })?;
    if config.get("enabled") != Some(&Value::Bool(true)) {
        return Err(BackupAdmissionTerminal::Skip);
    }
    if solstone_core_backup::backup_paused_at(&config).is_some() {
        return Err(BackupAdmissionTerminal::Paused);
    }
    let Some(keys) =
        keys_from_backup_config(&config).map_err(|_| BackupAdmissionTerminal::Error {
            record_journal: resolved_journal.clone(),
            reason: "failed",
            error_text: "the backup's keys in the settings file aren't usable".into(),
        })?
    else {
        return Err(BackupAdmissionTerminal::Skip);
    };
    let mode = if config.get("mode") == Some(&Value::String("operated".into())) {
        let Some(stored) = solstone_core_backup::load_hosted_binding_stored(&resolved_journal)
        else {
            return Err(BackupAdmissionTerminal::Skip);
        };
        let needs_pass_upgrade =
            !stored.excluded_from_backup && !config.contains_key("pending_key_revocation");
        AdmittedBackupMode::Operated {
            binding: stored.binding,
            needs_pass_upgrade,
        }
    } else {
        let Some(destination) = destination_from_backup_config(&config) else {
            return Err(BackupAdmissionTerminal::Skip);
        };
        AdmittedBackupMode::Byo { destination }
    };
    // Upgraded journals have offload records but no observation of the
    // storage in use. Learn it once, under the admitted backup's own setup.
    let learn_storage = if (solstone_core_backup::offload_marked(&config)
        || resolved_journal.join("health/offload").is_dir())
        && solstone_core_backup::observed_repository(&resolved_journal).is_none()
    {
        Some(match &mode {
            AdmittedBackupMode::Operated { binding, .. } => {
                solstone_core_backup::hosted_storage(binding)
            }
            AdmittedBackupMode::Byo { destination } => {
                solstone_core_backup::own_storage(&destination.repository)
            }
        })
    } else {
        None
    };
    Ok(AdmittedCapability {
        learn_storage,
        resolved_journal,
        timeout_seconds: backup_timeout_seconds(&config),
        setup_fingerprint: solstone_core_backup::backup_setup_fingerprint(
            &config,
            match &mode {
                AdmittedBackupMode::Operated { binding, .. } => Some(binding),
                AdmittedBackupMode::Byo { .. } => None,
            },
        ),
        keys,
        mode,
        storage,
        _private: (),
    })
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static ON_BACKUP_JOURNAL_RESOLVED: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(any(all(test, not(windows)), feature = "test-hooks"))]
type BackupToolResolutionStartedHook = Box<dyn FnOnce(&Path)>;

#[cfg(any(all(test, not(windows)), feature = "test-hooks"))]
thread_local! {
    static ON_BACKUP_TOOL_RESOLUTION_STARTED: std::cell::RefCell<Option<BackupToolResolutionStartedHook>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    #[cfg(target_os = "android")]
    static BACKUP_PATH_RESOLUTION_ATTEMPTS: Box<std::cell::Cell<u32>> = Box::new(std::cell::Cell::new(0));
    #[cfg(not(target_os = "android"))]
    static BACKUP_PATH_RESOLUTION_ATTEMPTS: std::cell::Cell<u32> = const {
        std::cell::Cell::new(0)
    };
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    #[cfg(target_os = "android")]
    static BACKUP_RECORD_FAILURE_TARGET: Box<std::cell::RefCell<Option<PathBuf>>> = Box::new(std::cell::RefCell::new(None));
    #[cfg(not(target_os = "android"))]
    static BACKUP_RECORD_FAILURE_TARGET: std::cell::RefCell<Option<PathBuf>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    #[cfg(target_os = "android")]
    static BACKUP_RECORD_FAILURE_CONSUMED_TARGET: Box<std::cell::RefCell<Option<PathBuf>>> = Box::new(std::cell::RefCell::new(None));
    #[cfg(not(target_os = "android"))]
    static BACKUP_RECORD_FAILURE_CONSUMED_TARGET: std::cell::RefCell<Option<PathBuf>> = const {
        std::cell::RefCell::new(None)
    };
}

#[cfg(any(test, feature = "test-hooks"))]
fn run_on_backup_journal_resolved_hook() {
    let hook = ON_BACKUP_JOURNAL_RESOLVED.with(|slot| slot.borrow_mut().take());
    if let Some(hook) = hook {
        hook();
    }
}

#[cfg(all(not(windows), any(test, feature = "test-hooks")))]
pub(crate) fn run_backup_tool_resolution_started_hook(resolved_journal: &Path) {
    let hook = ON_BACKUP_TOOL_RESOLUTION_STARTED.with(|slot| slot.borrow_mut().take());
    if let Some(hook) = hook {
        hook(resolved_journal);
    }
}

#[cfg(feature = "test-hooks")]
fn arm_backup_tool_resolution_started_hook(hook: impl FnOnce(&Path) + 'static) {
    ON_BACKUP_TOOL_RESOLUTION_STARTED.with(|slot| {
        assert!(
            slot.borrow().is_none(),
            "backup tool resolution started hook is already active"
        );
        *slot.borrow_mut() = Some(Box::new(hook));
    });
}

#[cfg(feature = "test-hooks")]
fn clear_backup_tool_resolution_started_hook() {
    ON_BACKUP_TOOL_RESOLUTION_STARTED.with(|slot| {
        slot.borrow_mut().take();
    });
}

#[cfg(any(test, feature = "test-hooks"))]
fn arm_backup_journal_resolved_hook(hook: impl FnOnce() + 'static) {
    ON_BACKUP_JOURNAL_RESOLVED.with(|slot| {
        assert!(
            slot.borrow().is_none(),
            "backup journal resolved hook is already active"
        );
        *slot.borrow_mut() = Some(Box::new(hook));
    });
}

#[cfg(any(test, feature = "test-hooks"))]
fn clear_backup_journal_resolved_hook() {
    ON_BACKUP_JOURNAL_RESOLVED.with(|slot| {
        slot.borrow_mut().take();
    });
}

#[cfg(any(test, feature = "test-hooks"))]
fn arm_backup_record_failure_hook(expected_target: PathBuf) {
    BACKUP_RECORD_FAILURE_TARGET.with(|slot| {
        assert!(
            slot.borrow().is_none(),
            "backup record failure hook is already active"
        );
        *slot.borrow_mut() = Some(expected_target);
    });
    BACKUP_RECORD_FAILURE_CONSUMED_TARGET.with(|slot| {
        slot.borrow_mut().take();
    });
}

#[cfg(any(test, feature = "test-hooks"))]
fn run_backup_record_failure_hook(journal: &Path) -> bool {
    let expected_target = BACKUP_RECORD_FAILURE_TARGET.with(|slot| slot.borrow_mut().take());
    let Some(expected_target) = expected_target else {
        return false;
    };
    assert!(
        journal == expected_target,
        "backup record failure hook target mismatch: expected {}, actual {}",
        expected_target.display(),
        journal.display()
    );
    BACKUP_RECORD_FAILURE_CONSUMED_TARGET.with(|slot| {
        *slot.borrow_mut() = Some(journal.to_path_buf());
    });
    true
}

#[cfg(any(test, feature = "test-hooks"))]
fn clear_backup_record_failure_hook() {
    BACKUP_RECORD_FAILURE_TARGET.with(|slot| {
        slot.borrow_mut().take();
    });
    BACKUP_RECORD_FAILURE_CONSUMED_TARGET.with(|slot| {
        slot.borrow_mut().take();
    });
}

#[cfg(test)]
fn run_with_backup_journal_resolved_hook<T>(
    hook: impl FnOnce() + 'static,
    op: impl FnOnce() -> T,
) -> T {
    arm_backup_journal_resolved_hook(hook);
    let result = op();
    ON_BACKUP_JOURNAL_RESOLVED.with(|slot| {
        assert!(
            slot.borrow().is_none(),
            "backup journal resolved hook was not reached"
        );
    });
    result
}

/// Test-only instrumentation: arm a one-shot callback after journal path resolution.
///
/// The callback runs before backup configuration is read. Arming a second callback
/// on the same thread fails visibly instead of replacing the first callback.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn install_backup_journal_resolved_hook(hook: impl FnOnce() + 'static) {
    arm_backup_journal_resolved_hook(hook);
}

/// Test-only instrumentation: discard any armed resolver-completion callback.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn reset_backup_journal_resolved_hook() {
    clear_backup_journal_resolved_hook();
}

/// Test-only instrumentation: report whether this thread has an armed callback.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn backup_journal_resolved_hook_armed() -> bool {
    ON_BACKUP_JOURNAL_RESOLVED.with(|slot| slot.borrow().is_some())
}

/// Test-only instrumentation: arm a one-shot callback at tool-resolution entry.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn install_backup_tool_resolution_started_hook(hook: impl FnOnce(&Path) + 'static) {
    arm_backup_tool_resolution_started_hook(hook);
}

/// Test-only instrumentation: discard any armed tool-resolution callback.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn reset_backup_tool_resolution_started_hook() {
    clear_backup_tool_resolution_started_hook();
}

/// Test-only instrumentation: report whether this thread has an armed tool-resolution callback.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn backup_tool_resolution_started_hook_armed() -> bool {
    ON_BACKUP_TOOL_RESOLUTION_STARTED.with(|slot| slot.borrow().is_some())
}

/// Test-only instrumentation: arm a one-shot backup-record failure seam.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn install_backup_record_failure_hook(expected_target: PathBuf) {
    arm_backup_record_failure_hook(expected_target);
}

/// Test-only instrumentation: discard backup-record failure seam state.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn reset_backup_record_failure_hook() {
    clear_backup_record_failure_hook();
}

/// Test-only instrumentation: report whether this thread has an armed backup-record seam.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn backup_record_failure_hook_armed() -> bool {
    BACKUP_RECORD_FAILURE_TARGET.with(|slot| slot.borrow().is_some())
}

/// Test-only instrumentation: read the target consumed by the backup-record seam.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn backup_record_failure_hook_consumed_target() -> Option<PathBuf> {
    BACKUP_RECORD_FAILURE_CONSUMED_TARGET.with(|slot| slot.borrow().clone())
}

/// Test-only instrumentation: reset the per-thread `resolve_backup_journal` attempt count.
#[cfg(any(test, feature = "test-hooks"))]
pub fn reset_backup_path_resolution_attempts() {
    BACKUP_PATH_RESOLUTION_ATTEMPTS.with(|attempts| attempts.set(0));
}

/// Test-only instrumentation: read the per-thread `resolve_backup_journal` attempt count.
#[cfg(any(test, feature = "test-hooks"))]
pub fn backup_path_resolution_attempts() -> u32 {
    BACKUP_PATH_RESOLUTION_ATTEMPTS.with(|count| count.get())
}
pub(crate) fn snapshot_id(value: Option<&Value>) -> Option<String> {
    select_summary(value?)
        .and_then(|summary| summary.get("snapshot_id"))
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}
/// Count restic's own per-file read failures and keep the first reason verbatim.
///
/// restic emits one `{"message_type":"error", …}` record per unreadable source.
/// 🔴 It writes them to **stderr**, not to the stdout stream the summary
/// arrives on (measured on Windows, restic `backup --json`: every error record
/// on stderr, none on stdout), so both streams are read; stdout first, for any
/// build that puts them there. A stderr line that is not JSON is skipped, never
/// a reason to drop the others. ⛔ The reason is NOT interpreted here: a
/// vanished file, an I/O error and a mode problem all arrive through this
/// record and only the tool knows which one it hit.
fn unreadable_sources(output: &crate::runner::ResticResult) -> Option<UnreadableSources> {
    let stdout: &[Value] = match output.json.as_ref() {
        Some(Value::Array(records)) => records,
        Some(single) => std::slice::from_ref(single),
        None => &[],
    };
    let stderr: Vec<Value> = output
        .stderr
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
        .collect();
    let mut count = 0;
    let mut first_reason = None;
    for record in stdout.iter().chain(&stderr) {
        if record.get("message_type").and_then(Value::as_str) != Some("error") {
            continue;
        }
        count += 1;
        if first_reason.is_none() {
            first_reason = record
                .get("error")
                .and_then(|error| error.get("message"))
                .and_then(Value::as_str)
                .filter(|message| !message.is_empty())
                .map(str::to_owned);
        }
    }
    (count > 0).then_some(UnreadableSources {
        count,
        first_reason,
    })
}

pub(crate) fn record_backup(
    journal: &Path,
    clock: &dyn Clock,
    result: &BackupResult,
    setup_fingerprint: Option<&str>,
) {
    #[cfg(any(test, feature = "test-hooks"))]
    if run_backup_record_failure_hook(journal) {
        return;
    }
    let prior_setup = get_backup_config(journal).ok().and_then(|config| {
        config
            .get("last_backup")
            .and_then(|latest| latest.get("setup_fingerprint"))
            .and_then(Value::as_str)
            .filter(|value| value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(str::to_owned)
    });
    let recorded = record_backup_attempt(
        journal,
        &result.status,
        json!(clock.now_unix()),
        result
            .snapshot_id
            .clone()
            .map_or(Value::Null, Value::String),
        result
            .error_reason
            .clone()
            .map_or(Value::Null, Value::String),
        result.detail.as_deref(),
        setup_fingerprint,
        result.error_text.as_deref(),
        &result.linked_folders,
    );
    if recorded.is_ok() {
        crate::owner_notice::observe_attempt(journal, prior_setup.as_deref(), setup_fingerprint);
    }
}

/// Whether this journal has backup turned on. A journal without it needs no
/// backup tool: its maintenance and prune commands skip before running one.
pub fn backup_enabled(journal: &Path) -> bool {
    get_backup_config(journal).is_ok_and(|config| config.get("enabled") == Some(&Value::Bool(true)))
}

/// Whether the owner paused this journal's backup. Paused work skips before
/// any tool runs.
pub fn backup_paused(journal: &Path) -> bool {
    get_backup_config(journal)
        .is_ok_and(|config| solstone_core_backup::backup_paused_at(&config).is_some())
}

/// Persist a backup-run failure that happened before `run_backup` was invoked.
pub fn record_backup_error(
    journal: &Path,
    clock: &dyn Clock,
    reason: &str,
    error_text: Option<String>,
) -> BackupResult {
    let result = BackupResult {
        status: "error".into(),
        snapshot_id: None,
        error_reason: Some(reason.to_owned()),
        linked_folders: Vec::new(),
        unreadable: None,
        detail: None,
        error_text,
    };
    record_backup(journal, clock, &result, None);
    result
}

/// Admit a backup configuration and bind it to its canonical journal path.
///
/// ```
/// use std::path::Path;
/// use solstone_core_backup_runtime::{
///     prepare, resolve_tools, Clock, ToolRunner,
/// };
///
/// fn prepares_then_borrows_for_tool_resolution(
///     journal: &Path,
///     clock: &dyn Clock,
///     runner: &dyn ToolRunner,
///     executable: &Path,
/// ) {
///     if let Ok(capability) = prepare(journal, clock) {
///         let _ = resolve_tools(
///             &capability,
///             runner,
///             executable,
///         );
///     }
/// }
/// ```
#[allow(clippy::result_large_err)] // The refusal record is the Err. It carries the run status and the resolver code.
pub fn prepare(journal: &Path, clock: &dyn Clock) -> Result<AdmittedCapability, BackupResult> {
    match prepare_backup_run(journal) {
        Ok(capability) => Ok(capability),
        Err(BackupAdmissionTerminal::Skip) => Err(BackupResult {
            status: "skipped".into(),
            snapshot_id: None,
            error_reason: None,
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        }),
        Err(BackupAdmissionTerminal::TurningOff) => Err(BackupResult {
            status: "skipped".into(),
            snapshot_id: None,
            error_reason: None,
            linked_folders: Vec::new(),
            unreadable: None,
            detail: Some(TURNING_OFF.into()),
            error_text: None,
        }),
        Err(BackupAdmissionTerminal::Paused) => Err({
            // Paused work is never an attempt; it only ends a failure notice.
            crate::owner_notice::observe(journal);
            BackupResult {
                status: "skipped".into(),
                snapshot_id: None,
                error_reason: None,
                linked_folders: Vec::new(),
                unreadable: None,
                detail: Some("paused".into()),
                error_text: None,
            }
        }),
        Err(BackupAdmissionTerminal::Unresolved) => Err(BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some("journal_path_unresolved".into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        }),
        Err(BackupAdmissionTerminal::Error {
            record_journal,
            reason,
            error_text,
        }) => Err(record_backup_error(
            &record_journal,
            clock,
            reason,
            Some(error_text),
        )),
    }
}

fn record_prune(journal: &Path, clock: &dyn Clock, result: &PruneResult) {
    let _ = record_prune_result(
        journal,
        &result.status,
        json!(clock.now_unix()),
        result
            .error_reason
            .clone()
            .map_or(Value::Null, Value::String),
        result.error_text.as_deref(),
    );
}
fn record_verify(
    journal: &Path,
    clock: &dyn Clock,
    storage: Option<&str>,
    results: &[(&VerificationResult, Option<&str>)],
) {
    let checks = results.iter().map(|(result, part)| Check {
        status: &result.status,
        time: json!(clock.now_unix()),
        reason: result.reason.clone().map_or(Value::Null, Value::String),
        checked_subset: json!(part),
        storage,
        error_text: result.error_text.as_deref(),
    });
    let _ = record_checks(journal, checks.collect());
}

// Restic saves links as links even on exit 0. Read through the held
// directory hierarchy before dispatch, without following a config link.
fn backup_source_has_key(journal: &Path, expected: &str) -> bool {
    let Ok(root) = solstone_core_journal_io::JournalRoot::open(journal) else {
        return false;
    };
    let Ok(Some(config)) = solstone_core_journal_io::read_relative_file_bounded(
        &root,
        Path::new("config/journal.json"),
        solstone_core_journal_config_write::MAX_BOUND_CONFIG_BYTES,
    ) else {
        return false;
    };
    serde_json::from_slice::<Value>(&config.bytes)
        .is_ok_and(|cfg| cfg["backup"]["recovery_key"].as_str() == Some(expected))
        && root.revalidate_canonical_binding().is_ok()
}

// Restic may publish a partial snapshot even if it could not read the
// settings. Only report a usable backup after reading its recovery key.
fn snapshot_has_key(
    services: &BackupServices<'_>,
    runtime: &Runtime,
    journal: &Path,
    id: &str,
    key: &str,
    timeout: u64,
) -> bool {
    let probe = crate::runner::RecoveryProbe {
        inner: services.runner,
        expected: key,
    };
    let tools = BackupServices {
        runner: &probe,
        ..*services
    };
    let path = format!(
        "{}/config/journal.json",
        crate::restic_tree_path(journal).trim_end_matches('/')
    );
    restic(
        &tools,
        runtime,
        vec!["dump".into(), id.into(), path, "--no-lock".into()],
        false,
        timeout,
        None,
    )
    .is_ok_and(|out| out.returncode == 0)
}

impl AdmittedCapability {
    /// Consume the capability and run the admitted backup, recording the outcome at its resolved journal.
    pub fn execute(self, services: &BackupServices<'_>) -> BackupResult {
        let AdmittedCapability {
            resolved_journal,
            timeout_seconds,
            keys,
            mode,
            mut setup_fingerprint,
            learn_storage,
            storage: _storage,
            _private: (),
        } = self;
        let prepared = match prepare_backup_args(&resolved_journal) {
            Ok(prepared) => prepared,
            Err(error) => {
                // Log discovery refuses a linked chronicle. Keep that refusal:
                // an empty replacement snapshot could retire the last real one.
                let linked_chronicle = resolved_journal.join("chronicle").is_symlink();
                let result = BackupResult {
                    status: "error".into(),
                    snapshot_id: None,
                    error_reason: Some(
                        if linked_chronicle {
                            "linked_chronicle"
                        } else {
                            "failed"
                        }
                        .into(),
                    ),
                    linked_folders: Vec::new(),
                    unreadable: None,
                    detail: Some(error.to_string()),
                    error_text: (!linked_chronicle).then(|| {
                        format!(
                            "the list of what a backup leaves out wasn't made: {}",
                            error.kind()
                        )
                    }),
                };
                record_backup(
                    &resolved_journal,
                    services.clock,
                    &result,
                    setup_fingerprint.as_deref(),
                );
                return result;
            }
        };
        if !backup_source_has_key(&resolved_journal, &keys.recovery_key) {
            // Never write the failure through an untrusted directory link.
            log::error!("backup: cannot verify the journal settings at the admitted root");
            return BackupResult {
                status: "error".into(),
                snapshot_id: None,
                error_reason: Some("failed".into()),
                linked_folders: Vec::new(),
                unreadable: None,
                detail: None,
                error_text: Some(
                    "the settings file didn't hold this backup's recovery key when it was read again"
                        .into(),
                ),
            };
        }
        let runtime = match mode {
            AdmittedBackupMode::Byo { destination }
                if !solstone_core_backup::repository_names_backend(&destination) =>
            {
                Err(Unreached::from("repository_unsupported"))
            }
            AdmittedBackupMode::Byo { destination } => value_env(&destination)
                .map(|backend_env| Runtime {
                    verifier_binding: None,
                    destination,
                    password: keys.daily_key,
                    backend_env,
                    global_options: vec![],
                })
                .ok_or_else(|| "failed".into()),
            AdmittedBackupMode::Operated {
                mut binding,
                needs_pass_upgrade,
            } => {
                let mut credentials_result: Option<
                    Result<crate::hosted_runtime::HostedCredentials, Unreached>,
                > = None;
                if needs_pass_upgrade && !binding.is_restore_grant() {
                    #[cfg(not(target_os = "ios"))]
                    let root_res = JournalRoot::open(&resolved_journal)
                        .map(std::sync::Arc::new)
                        .ok();
                    #[cfg(target_os = "ios")]
                    let root_res = services
                        .runner
                        .ios_journal_root()
                        .filter(|root| {
                            crate::rotation::transaction::admits_journal_root(
                                root,
                                &resolved_journal,
                            )
                        })
                        .cloned();
                    match root_res {
                        None => {
                            credentials_result = Some(Err(Unreached {
                                reason: "failed".into(),
                                error_text: Some(
                                    "the journal folder couldn't be verified before updating the backup sign-in"
                                        .into(),
                                ),
                            }));
                        }
                        Some(root) => match solstone_core_backup::hold_pass_rotation_lock(
                            root.canonical_path(),
                            services.runner.cancellation(),
                        ) {
                            Err(_) => {
                                credentials_result = Some(Err(Unreached {
                                    reason: "failed".into(),
                                    error_text: Some(
                                        "waiting for another backup sign-in change to finish"
                                            .into(),
                                    ),
                                }));
                            }
                            Ok(_pass_lock) => {
                                #[cfg(target_os = "ios")]
                                let admitted = crate::rotation::transaction::admits_journal_root(
                                    &root,
                                    &resolved_journal,
                                );
                                #[cfg(not(target_os = "ios"))]
                                let admitted = true;
                                if !admitted {
                                    credentials_result = Some(Err(Unreached {
                                        reason: "failed".into(),
                                        error_text: Some(
                                            "the journal folder changed before updating the backup sign-in"
                                                .into(),
                                        ),
                                    }));
                                } else {
                                    #[cfg(not(target_os = "ios"))]
                                    let re_read = solstone_core_backup::load_hosted_binding_stored(
                                        &resolved_journal,
                                    );
                                    #[cfg(target_os = "ios")]
                                    let re_read =
                                        solstone_core_backup::load_hosted_binding_stored_at_root(
                                            &root,
                                        );
                                    match re_read {
                                        None => {
                                            credentials_result = Some(Err(Unreached {
                                                reason: "failed".into(),
                                                error_text: Some(
                                                    "the link to the backup service disappeared before backup started"
                                                        .into(),
                                                ),
                                            }));
                                        }
                                        Some(re_read)
                                            if !same_hosted_storage_coordinates(
                                                &re_read.binding,
                                                &binding,
                                            ) =>
                                        {
                                            credentials_result = Some(Err(Unreached {
                                                reason: "failed".into(),
                                                error_text: Some(
                                                    "the link to the backup service changed before backup started"
                                                        .into(),
                                                ),
                                            }));
                                        }
                                        Some(re_read) if re_read.excluded_from_backup => {
                                            binding = re_read.binding;
                                            setup_fingerprint =
                                                solstone_core_backup::operated_setup_fingerprint(
                                                    &keys.daily_key,
                                                    &binding,
                                                );
                                        }
                                        Some(re_read) => {
                                            #[cfg(not(target_os = "ios"))]
                                            let pending_check =
                                                solstone_core_backup::get_backup_config(
                                                    &resolved_journal,
                                                )
                                                .map(|cfg| {
                                                    cfg.contains_key("pending_key_revocation")
                                                })
                                                .map_err(|_| ());
                                            #[cfg(target_os = "ios")]
                                            let pending_check =
                                                solstone_core_journal_config::read_journal_config_bound(
                                                    &root,
                                                )
                                                .map(|read| {
                                                    read.config
                                                        .and_then(|c| {
                                                            c.get("backup")
                                                                .and_then(Value::as_object)
                                                                .map(|b| {
                                                                    b.contains_key(
                                                                        "pending_key_revocation",
                                                                    )
                                                                })
                                                        })
                                                        .unwrap_or(false)
                                                })
                                                .map_err(|_| ());
                                            match pending_check {
                                                Err(()) => {
                                                    credentials_result = Some(Err(Unreached {
                                                        reason: "failed".into(),
                                                        error_text: Some(
                                                            "reading the journal's backup settings before updating the backup sign-in"
                                                                .into(),
                                                        ),
                                                    }));
                                                }
                                                Ok(true) => {}
                                                Ok(false) => {
                                                    match rotate_hosted_token_at_root(
                                                        &root,
                                                        services,
                                                        &re_read.binding,
                                                    ) {
                                                        Ok(new_binding) => {
                                                            binding = new_binding;
                                                            // Update setup_fingerprint immediately before
                                                            // activation so any activation failure records
                                                            // under the new binding instead of EarlierSetup.
                                                            setup_fingerprint =
                                                                solstone_core_backup::operated_setup_fingerprint(
                                                                    &keys.daily_key,
                                                                    &binding,
                                                                );
                                                            credentials_result = Some(
                                                                fetch_hosted_credentials(
                                                                    services.http,
                                                                    &binding,
                                                                    "operated",
                                                                    services.version,
                                                                )
                                                                .map_err(Unreached::from),
                                                            );
                                                        }
                                                        Err(
                                                            RotateHostedTokenError::UnsupportedScope,
                                                        ) => {
                                                            log::warn!(
                                                                "backup: broker does not support rotate-token yet; deferring one-time pass upgrade"
                                                            );
                                                        }
                                                        Err(RotateHostedTokenError::Credentials(
                                                            err,
                                                        )) => {
                                                            credentials_result =
                                                                Some(Err(err.into()));
                                                        }
                                                        Err(
                                                            RotateHostedTokenError::IdentityMismatch,
                                                        ) => {
                                                            credentials_result =
                                                                Some(Err(Unreached {
                                                                    reason: "binding_invalid"
                                                                        .into(),
                                                                    error_text: Some(
                                                                        "the saved backup sign-in doesn't match this journal's identity"
                                                                            .into(),
                                                                    ),
                                                                }));
                                                        }
                                                        Err(
                                                            RotateHostedTokenError::IdentityMissing
                                                            | RotateHostedTokenError::RootInvalid
                                                            | RotateHostedTokenError::BindingChanged
                                                            | RotateHostedTokenError::WriteFailed
                                                            | RotateHostedTokenError::RestoreGrant,
                                                        ) => {
                                                            credentials_result =
                                                                Some(Err(Unreached {
                                                                    reason: "failed".into(),
                                                                    error_text: Some(
                                                                        "updating the backup sign-in didn't finish"
                                                                            .into(),
                                                                    ),
                                                                }));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    }
                }
                let creds_res = match credentials_result {
                    Some(res) => res,
                    None => match fetch_hosted_credentials(
                        services.http,
                        &binding,
                        "operated",
                        services.version,
                    ) {
                        Ok(creds) => Ok(creds),
                        Err(err) if err.reason == HostedCredsReason::BindingInvalid => {
                            if let Some(fresh) =
                                solstone_core_backup::load_hosted_binding(&resolved_journal)
                                && same_hosted_storage_coordinates(&fresh, &binding)
                                && fresh.broker_token != binding.broker_token
                            {
                                binding = fresh;
                                setup_fingerprint =
                                    solstone_core_backup::operated_setup_fingerprint(
                                        &keys.daily_key,
                                        &binding,
                                    );
                                fetch_hosted_credentials(
                                    services.http,
                                    &binding,
                                    "operated",
                                    services.version,
                                )
                                .map_err(Unreached::from)
                            } else {
                                Err(err.into())
                            }
                        }
                        Err(err) => Err(err.into()),
                    },
                };
                creds_res.and_then(|credentials| {
                    // iOS's operated destination is itself create-only.
                    #[cfg(target_os = "ios")]
                    let session = hosted_session(&binding, &credentials).map_err(|_| "failed")?;
                    #[cfg(not(target_os = "ios"))]
                    let session = {
                        let rclone = services.rclone_path.ok_or("rclone_unavailable")?;
                        hosted_append_only_session(&binding, &credentials, rclone)
                            .map_err(|_| "rclone_unavailable")?
                    };
                    Ok(Runtime {
                        verifier_binding: None,
                        destination: session.destination,
                        password: keys.daily_key,
                        backend_env: session
                            .backend_env
                            .into_iter()
                            .map(|(key, value)| (key, Some(value)))
                            .collect(),
                        global_options: session.global_options,
                    })
                })
            }
        };
        let result = match runtime {
            Ok(runtime) => {
                unlock(services, &runtime);
                match restic(
                    services,
                    &runtime,
                    prepared.args.clone(),
                    true,
                    timeout_seconds,
                    None,
                ) {
                    Ok(output) => {
                        let id = snapshot_id(output.json.as_ref()).filter(|id| {
                            // The linked archiver checks the selected tree before
                            // returning its ID. Executable restic needs readback.
                            matches!(output.returncode, 0 | 3)
                                && (cfg!(target_os = "ios")
                                    || snapshot_has_key(
                                        services,
                                        &runtime,
                                        &resolved_journal,
                                        id,
                                        &keys.recovery_key,
                                        timeout_seconds,
                                    ))
                        });
                        // Display evidence is optional. A failed look must not
                        // change a successful backup or its unreadable-file caveat.
                        if id.is_some()
                            && let Some(storage) = learn_storage
                            && let Ok(config) = restic(
                                services,
                                &runtime,
                                vec!["cat".into(), "config".into()],
                                false,
                                timeout_seconds.min(crate::own_repository::LOOK_LIMIT.as_secs()),
                                None,
                            )
                            && config.returncode == 0
                            && let Ok(config) = serde_json::from_str::<Value>(&config.stdout)
                            && let Some(identity) = config["id"].as_str()
                        {
                            solstone_core_backup::remember_repository(
                                &resolved_journal,
                                &storage,
                                Some(identity),
                            );
                        }
                        match (output.returncode, id) {
                            (0, Some(id)) => BackupResult {
                                status: "ok".into(),
                                snapshot_id: Some(id),
                                error_reason: None,
                                linked_folders: prepared.linked_folders,
                                unreadable: None,
                                detail: None,
                                error_text: None,
                            },
                            // 🔴 restic exit 3 means a snapshot WAS written and
                            // some source files could not be read. That is a
                            // backup with a caveat, not a failed backup, and
                            // calling it an error made the owner's own status
                            // surface read "failed" while their data was in
                            // fact backed up -- `status` is what drives that
                            // copy key. ⛔ Exit 3 is NOT the ordinary outcome
                            // on Windows, or anywhere: what the running journal
                            // holds open or locks is excluded above, and
                            // installed Windows journals back up complete while
                            // running. When it does happen (a file removed
                            // mid-run, a permission problem), what was read is
                            // backed up, so `ok` stays true and `error_reason`
                            // keeps the caveat.
                            (3, Some(id)) => BackupResult {
                                status: "ok".into(),
                                snapshot_id: Some(id),
                                error_reason: Some("incomplete".into()),
                                linked_folders: prepared.linked_folders,
                                unreadable: unreadable_sources(&output),
                                detail: None,
                                error_text: output.error_text,
                            },
                            // ⛔ No snapshot means no backup, whatever the code.
                            // ⛔ Reaching here on code 3 means the summary did
                            // not parse, which is "we do not have the id" and
                            // never "nothing was written" -- a source-read
                            // failure is exactly the condition that DOES write
                            // a snapshot. The copy must not claim an absence
                            // this branch cannot prove.
                            (code, _) => BackupResult {
                                status: "error".into(),
                                snapshot_id: None,
                                error_reason: Some(if code == 0 {
                                    "unknown".into()
                                } else {
                                    reason_for_returncode(code).into()
                                }),
                                linked_folders: Vec::new(),
                                unreadable: (code == 3)
                                    .then(|| unreadable_sources(&output))
                                    .flatten(),
                                detail: None,
                                error_text: output.error_text,
                            },
                        }
                    }
                    Err(reason) => BackupResult {
                        status: "error".into(),
                        snapshot_id: None,
                        error_reason: Some(reason),
                        linked_folders: Vec::new(),
                        unreadable: None,
                        detail: None,
                        error_text: None,
                    },
                }
            }
            Err(unreached) => BackupResult {
                status: "error".into(),
                snapshot_id: None,
                error_reason: Some(unreached.reason),
                linked_folders: Vec::new(),
                unreadable: None,
                detail: None,
                error_text: unreached.error_text,
            },
        };
        // 🔴 `binding_superseded` can only reach this branch through the
        // Operated mint call above (teardown.rs's identical string is the
        // only sibling producer, and that path never runs here). A
        // superseded binding cannot become valid again by itself -- only an
        // owner's new consent mints a new one -- so retrying it hourly,
        // forever, teaches the scheduler nothing and costs the broker a
        // refused mint every time. Clear local state the same way an
        // explicit `journal backup off` already does on this exact reason
        // (teardown.rs), so the next scheduled run finds nothing configured
        // and skips cleanly instead of repeating a doomed mint.
        let result = if result.status == "error"
            && result.error_reason.as_deref() == Some("binding_superseded")
        {
            match clear_backup_config(&resolved_journal)
                .and_then(|()| delete_hosted_binding(&resolved_journal))
            {
                Ok(()) => BackupResult {
                    status: "cleared_superseded".into(),
                    snapshot_id: None,
                    error_reason: Some("binding_superseded".into()),
                    linked_folders: Vec::new(),
                    unreadable: None,
                    detail: None,
                    error_text: None,
                },
                // Clearing failed -- keep the original error so the run is
                // retried rather than silently going quiet on a state we
                // never actually cleared.
                Err(_) => result,
            }
        } else {
            result
        };
        record_backup(
            &resolved_journal,
            services.clock,
            &result,
            setup_fingerprint.as_deref(),
        );
        result
    }

    /// Consume the capability and record a tool-resolution failure at its resolved journal.
    pub fn record_tool_error(self, clock: &dyn Clock, error: ClosedToolError) -> BackupResult {
        let (reason, detail) = match error {
            ClosedToolError::ResticUnavailable { detail, .. } => ("restic_unavailable", detail),
            ClosedToolError::RcloneUnavailable { detail, .. } => ("rclone_unavailable", detail),
        };
        let result = BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some(reason.into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: Some(detail),
            error_text: None,
        };
        record_backup(
            &self.resolved_journal,
            clock,
            &result,
            self.setup_fingerprint.as_deref(),
        );
        result
    }
}

pub fn run_backup(journal: &Path, services: &BackupServices<'_>) -> BackupResult {
    match prepare(journal, services.clock) {
        Ok(capability) => capability.execute(services),
        Err(result) => result,
    }
}

#[cfg(target_os = "ios")]
fn without_ios_append_only(mut runtime: Runtime) -> Runtime {
    runtime.backend_env.remove("SOLSTONE_APPEND_ONLY");
    runtime
}

/// Deletes old backups by the owner's rules, and then the data only they used.
///
/// It stops before it touches the backup while the check has found damage there:
/// it would delete backups, fail at the damaged file before it frees any space,
/// and do the same again the next day.
pub fn run_prune(journal: &Path, services: &BackupServices<'_>) -> PruneResult {
    let started = Instant::now();
    let skipped = |reason: Option<&str>| PruneResult {
        status: "skipped".into(),
        error_reason: reason.map(str::to_owned),
        error_text: None,
    };
    let failed = |unreached: Unreached| {
        let result = PruneResult {
            status: "error".into(),
            error_reason: Some(unreached.reason),
            error_text: unreached.error_text,
        };
        record_prune(journal, services.clock, &result);
        result
    };
    let _turn = match storage_use::clean_up_turn(journal) {
        Ok(turn) => turn,
        Err(StorageUseRefusal::Held) => return skipped(Some(CHECKING)),
        Err(StorageUseRefusal::Unavailable) => return failed("failed".into()),
    };
    let _storage = match storage_use::share(journal) {
        Ok(storage) => storage,
        Err(StorageUseRefusal::Held) => return skipped(Some(TURNING_OFF)),
        Err(StorageUseRefusal::Unavailable) => return failed("failed".into()),
    };
    let Ok(config) = get_backup_config(journal) else {
        return failed("failed".into());
    };
    let in_use = read_setup_in_use(journal, &config).storage;
    if part_to_read_again(&config, in_use.as_deref()).is_some()
        && !matches!(resolve_runtime(journal), Ok(RuntimeResolution::Skip))
    {
        return skipped(Some(DAMAGED));
    }
    let (runtime, storage) = runtime_and_storage(journal, services, "maintenance");
    let runtime = match runtime {
        Ok(None) => return skipped(None),
        Ok(Some(runtime)) => runtime,
        Err(unreached) => return failed(unreached),
    };
    unlock(services, &runtime);
    if config.get("mode") == Some(&Value::String("operated".into())) {
        neutralize_operated_key_labels(journal, services, &runtime, &config);
    }
    let retention = config
        .get("retention")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut args: Vec<String> = vec![
        "forget".into(),
        "--keep-hourly".into(),
        retention
            .get("hourly")
            .and_then(Value::as_u64)
            .unwrap_or(24)
            .to_string(),
        "--keep-daily".into(),
        retention
            .get("daily")
            .and_then(Value::as_u64)
            .unwrap_or(7)
            .to_string(),
        "--keep-weekly".into(),
        retention
            .get("weekly")
            .and_then(Value::as_u64)
            .unwrap_or(4)
            .to_string(),
        "--keep-monthly".into(),
        retention
            .get("monthly")
            .and_then(Value::as_u64)
            .unwrap_or(12)
            .to_string(),
        "--keep-tag".into(),
        ARCHIVE_TAG.into(),
        "--keep-tag".into(),
        OFFLOAD_ARCHIVE_TAG.into(),
    ];
    // iOS's linked restic takes exactly the two tags above, and an iOS
    // restore never tags, so only the desktop prune names the third.
    if !cfg!(target_os = "ios") {
        args.extend(["--keep-tag".into(), KEPT_BEFORE_RESTORE_TAG.into()]);
    }
    args.extend([
        // A repository holds one journal, so rotation spans every machine name
        // and journal path its snapshots were taken under. restic's default
        // host+paths grouping leaves an older name's or path's snapshots in a
        // group that is never rotated again.
        "--group-by".into(),
        "tags".into(),
        "--prune".into(),
    ]);
    let output = match restic(
        services,
        &runtime,
        args,
        false,
        PRUNE_TIMEOUT_SECONDS,
        Some(PRUNE_MAX_REPACK_SIZE),
    ) {
        Ok(output) => output,
        Err(reason) => return failed(reason.as_str().into()),
    };
    if output.returncode != 0 {
        let result = failed(Unreached {
            reason: reason_for_returncode(output.returncode).into(),
            error_text: output.error_text,
        });
        if let Some(part) = crate::check_verdict::part_to_look_at(&output.stderr) {
            let left = PRUNE_AND_CHECK.saturating_sub(started.elapsed());
            check_after_prune(journal, services, &runtime, storage.as_deref(), &part, left);
        }
        return result;
    }
    let result = PruneResult {
        status: "ok".into(),
        error_reason: None,
        error_text: None,
    };
    record_prune(journal, services.clock, &result);
    result
}

/// Clean-up failed at a file in `part`. If the check finds damage there too, that
/// goes on record, and the next clean-up stops for it. Anything else the check
/// says is dropped: it isn't the weekly one.
fn check_after_prune(
    journal: &Path,
    services: &BackupServices<'_>,
    runtime: &Runtime,
    storage: Option<&str>,
    part: &str,
    left: Duration,
) {
    if left < SHORTEST_CHECK {
        return;
    }
    let found = check_part(
        services,
        runtime,
        part,
        left.as_secs().min(VERIFY_TIMEOUT_SECONDS),
    );
    if found.reason.as_deref() == Some("integrity_failed") {
        record_verify(journal, services.clock, storage, &[(&found, Some(part))]);
    }
}

/// Prune holds the one credential that can delete, so it carries every operated
/// repository's key files to the neutral label. A failure leaves the repository
/// as it was and the next daily prune tries again; it never fails the prune.
fn neutralize_operated_key_labels(
    journal: &Path,
    services: &BackupServices<'_>,
    runtime: &Runtime,
    config: &Map<String, Value>,
) {
    let (Ok(Some(keys)), Ok(restic_path)) =
        (keys_from_backup_config(config), services.restic_path())
    else {
        return;
    };
    crate::repo::log_key_label_outcome(crate::repo::neutralize_key_labels(
        services.runner,
        &runtime.destination,
        &keys.daily_key,
        &keys.recovery_key,
        restic_path,
        Some(Duration::from_secs(KEY_LABEL_TIMEOUT_SECONDS)),
    ));
    // Bring existing hosted repositories forward on normal maintenance, using
    // the key after any label rewrite. Backup retention runs independently.
    if let Some(binding) = &runtime.verifier_binding
        && let Ok(root) = solstone_core_journal_io::JournalRoot::open(journal)
    {
        let origin = std::env::var("SERVICES_PORTAL_URL")
            .unwrap_or_else(|_| "https://services.solstone.app".to_owned());
        crate::recovery_verifier::register_if_available(
            &root,
            services,
            binding,
            &runtime.destination,
            &keys.recovery_key,
            &origin,
        );
    }
}

pub fn verification_subset_for_week(week: u8) -> String {
    format!("{}/52", ((week.saturating_sub(1) % 52) + 1))
}
fn verify_reason(output: &crate::runner::ResticResult) -> String {
    // However the check then ended: storage that went away later undoes nothing.
    if crate::check_verdict::proves_damage(&output.stderr, true) {
        return "integrity_failed".into();
    }
    match output.returncode {
        // It couldn't tell. Offload goes on until the last good check is too old.
        1 | 3 => "failed",
        code => reason_for_returncode(code),
    }
    .into()
}

/// Reads one part of the backup's data, and everything that says where it is.
fn check_part(
    services: &BackupServices<'_>,
    runtime: &Runtime,
    part: &str,
    timeout: u64,
) -> VerificationResult {
    let args = vec!["check".into(), "--read-data-subset".into(), part.into()];
    let (reason, error_text) = match restic(services, runtime, args, false, timeout, None) {
        Ok(output) if output.returncode == 0 => (None, None),
        Ok(output) => (Some(verify_reason(&output)), output.error_text),
        Err(reason) => (Some(reason), None),
    };
    VerificationResult {
        status: if reason.is_none() { "ok" } else { "error" }.into(),
        checked_subset: reason.is_none().then(|| part.to_owned()),
        reason,
        error_text,
    }
}

/// A check that didn't get its turn, at the storage it was for. A clean-up that
/// runs that long is to the owner what the repository's own lock is.
fn without_a_turn(
    journal: &Path,
    refused: StorageUseRefusal,
) -> (Result<Option<Runtime>, Unreached>, Option<String>) {
    if matches!(resolve_runtime(journal), Ok(RuntimeResolution::Skip)) {
        return (Ok(None), None);
    }
    let reason = match refused {
        StorageUseRefusal::Held => "locked",
        StorageUseRefusal::Unavailable => "failed",
    };
    let storage = get_backup_config(journal)
        .ok()
        .and_then(|config| read_setup_in_use(journal, &config).storage);
    (Err(reason.into()), storage)
}

pub fn run_verification(
    journal: &Path,
    services: &BackupServices<'_>,
    clock: &dyn Clock,
) -> VerificationResult {
    let stopped = || {
        let cancellation = services.runner.cancellation();
        cancellation.is_some_and(ArchiveCancellation::is_cancelled)
    };
    let turn = storage_use::check_turn(journal, &stopped);
    let _storage = match storage_use::share(journal) {
        Ok(storage) => storage,
        Err(StorageUseRefusal::Held) => {
            return VerificationResult {
                status: "skipped".into(),
                reason: Some(TURNING_OFF.into()),
                checked_subset: None,
                error_text: None,
            };
        }
        Err(StorageUseRefusal::Unavailable) => {
            let result = VerificationResult {
                status: "error".into(),
                reason: Some("failed".into()),
                checked_subset: None,
                error_text: None,
            };
            record_verify(journal, clock, None, &[(&result, None)]);
            return result;
        }
    };
    let (runtime, storage) = match &turn {
        Ok(_) => runtime_and_storage(journal, services, "backup"),
        Err(refused) => without_a_turn(journal, *refused),
    };
    let runtime = match runtime {
        Ok(None) => {
            return VerificationResult {
                status: "skipped".into(),
                reason: None,
                checked_subset: None,
                error_text: None,
            };
        }
        Ok(Some(runtime)) => runtime,
        Err(unreached) => {
            let result = VerificationResult {
                status: "error".into(),
                reason: Some(unreached.reason),
                checked_subset: None,
                error_text: unreached.error_text,
            };
            record_verify(journal, clock, storage.as_deref(), &[(&result, None)]);
            return result;
        }
    };
    let read = |part: &str| check_part(services, &runtime, part, VERIFY_TIMEOUT_SECONDS);
    let record = |results: &[(&VerificationResult, Option<&str>)]| {
        record_verify(journal, clock, storage.as_deref(), results);
    };
    let this_week = verification_subset_for_week(clock.iso_week());
    // Another part passing says nothing about the damaged one.
    let damaged = get_backup_config(journal)
        .ok()
        .and_then(|config| part_to_read_again(&config, storage.as_deref()).map(str::to_owned))
        .filter(|part| *part != this_week);
    if let Some(part) = damaged {
        let again = read(&part);
        if again.status != "ok" {
            record(&[(&again, Some(&part))]);
            return again;
        }
        // Nor does the damaged one say anything about this week's, which may be
        // damaged too. Until that one is read, the damage stays on record.
        let result = read(&this_week);
        let this_week = (&result, Some(this_week.as_str()));
        if result.finished() {
            record(&[(&again, Some(&part)), this_week]);
        } else {
            record(&[this_week]);
        }
        return result;
    }
    let result = read(&this_week);
    record(&[(&result, Some(&this_week))]);
    result
}

/// Why a pinned archive operation could not proceed. No tool output or secrets
/// are carried into this public error boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchiveError {
    NotConfigured,
    ConfigurationUnavailable,
    ConfigurationChanged,
    ActivityBusy,
    UnresolvedActivity,
    ActivityUnavailable,
    JournalIdentityChanged,
    ToolUnavailable,
    CredentialsUnavailable {
        reason: HostedCredsReason,
    },
    InvalidCredentialExpiry,
    CredentialsExpired,
    DeadlineExceeded,
    ClockChanged,
    Cancelled,
    RepositoryIdentityInvalid,
    RepositoryIdentityChanged,
    ToolFailed {
        reason: &'static str,
    },
    NativeStart {
        status: i32,
        stage: Option<solstone_core_backup::archive_admission::NativeArchiveStartStage>,
    },
    InvalidSelection,
    SourceUnavailable,
    SnapshotIdentityInvalid,
    Readback(ReadbackError),
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self {
            Self::NotConfigured => "archive backup is not configured",
            Self::ConfigurationUnavailable => "archive configuration could not be read",
            Self::ConfigurationChanged => "archive configuration changed",
            Self::ActivityBusy => "another backup or restore operation is already running",
            Self::UnresolvedActivity => "your journal still has unfinished backup or restore work",
            Self::ActivityUnavailable => "backup or restore work could not be prepared",
            Self::JournalIdentityChanged => "your journal could not be confirmed",
            Self::ToolUnavailable => "an archive tool is unavailable",
            Self::CredentialsUnavailable { reason } => reason.code(),
            Self::ToolFailed { reason } => reason,
            Self::NativeStart { status, .. } => {
                return write!(formatter, "archive start refused (status {status})");
            }
            Self::InvalidCredentialExpiry => "archive credentials have an invalid expiry",
            Self::CredentialsExpired => "archive credentials expired",
            Self::DeadlineExceeded => "the archive operation deadline was reached",
            Self::ClockChanged => "the archive clock moved backward",
            Self::Cancelled => "the archive operation was cancelled",
            Self::RepositoryIdentityInvalid => "the backup could not be identified",
            Self::RepositoryIdentityChanged => "the backup no longer matches",
            Self::InvalidSelection => {
                "archive sources must be a nonempty selection of absolute paths"
            }
            Self::SourceUnavailable => "the prepared archive files could not be confirmed",
            Self::SnapshotIdentityInvalid => "the archive did not return a full snapshot identity",
            Self::Readback(error) => return error.fmt(formatter),
        };
        formatter.write_str(reason)
    }
}

impl std::error::Error for ArchiveError {}

impl From<AdmissionError> for ArchiveError {
    fn from(error: AdmissionError) -> Self {
        match error {
            AdmissionError::ConfigurationUnavailable => Self::ConfigurationUnavailable,
            AdmissionError::ConfigurationChanged => Self::ConfigurationChanged,
            AdmissionError::ActivityBusy => Self::ActivityBusy,
            AdmissionError::UnresolvedActivity => Self::UnresolvedActivity,
            AdmissionError::ActivityUnavailable => Self::ActivityUnavailable,
            AdmissionError::JournalIdentityChanged => Self::JournalIdentityChanged,
            AdmissionError::DeadlineExceeded => Self::DeadlineExceeded,
            AdmissionError::ClockChanged => Self::ClockChanged,
            AdmissionError::CredentialsExpired => Self::CredentialsExpired,
            AdmissionError::Cancelled => Self::Cancelled,
        }
    }
}

/// Remote effects observed on a refused archive. An attempted request may have
/// written remotely even when no snapshot identity was returned.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArchiveRemoteEffects {
    NotAttempted,
    Attempted {
        returncode: Option<i32>,
        observed_snapshot_id: Option<String>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchiveFailure {
    pub diagnostic: Option<solstone_core_backup::archive_readback::ArchiveCommandDiagnostic>,
    pub error: ArchiveError,
    pub remote_effects: ArchiveRemoteEffects,
}

impl ArchiveFailure {
    #[cfg(any(target_os = "ios", test))]
    pub(crate) fn native_start(
        status: i32,
        stage: Option<solstone_core_backup::archive_admission::NativeArchiveStartStage>,
    ) -> Self {
        Self {
            diagnostic: None,
            error: ArchiveError::NativeStart { status, stage },
            remote_effects: ArchiveRemoteEffects::NotAttempted,
        }
    }
}

impl From<solstone_core_backup::archive_readback::DirectArchiveFailure> for ArchiveFailure {
    fn from(failure: solstone_core_backup::archive_readback::DirectArchiveFailure) -> Self {
        Self {
            diagnostic: failure.diagnostic,
            error: match failure.reason {
                ReadbackError::Admission(reason) => reason.into(),
                ReadbackError::NativeFailure => ArchiveError::SourceUnavailable,
                ReadbackError::InvalidSelection => ArchiveError::InvalidSelection,
                ReadbackError::RepositoryIdentityChanged => ArchiveError::RepositoryIdentityChanged,
                ReadbackError::SnapshotNodeUnavailable => ArchiveError::SnapshotIdentityInvalid,
                reason => ArchiveError::Readback(reason),
            },
            remote_effects: match failure.effects {
                DirectArchiveEffects::NotAttempted => ArchiveRemoteEffects::NotAttempted,
                DirectArchiveEffects::Attempted {
                    returncode,
                    observed_snapshot_id,
                } => ArchiveRemoteEffects::Attempted {
                    returncode,
                    observed_snapshot_id,
                },
            },
        }
    }
}

impl fmt::Display for ArchiveFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(formatter)
    }
}

impl std::error::Error for ArchiveFailure {}

/// A successful archive command's identities, not a content-verification claim.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchiveSnapshot {
    pub repository_id: String,
    pub snapshot_id: String,
}

// Keep the existing broker protocol while bounding its request by this operation.
struct ArchiveAdmissionHttp<'operation> {
    inner: &'operation dyn HttpTransport,
    operation: &'operation PreparedArchiveOperation,
}

impl HttpTransport for ArchiveAdmissionHttp<'_> {
    fn execute(
        &self,
        request: &crate::hosted_runtime::HttpRequest,
    ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError> {
        self.operation
            .revalidate()
            .map_err(|_| crate::hosted_runtime::HttpError::Timeout)?;
        let remaining = self
            .operation
            .budget()
            .remaining(self.operation.clock())
            .map_err(|_| crate::hosted_runtime::HttpError::Timeout)?;
        let mut request = request.clone();
        request.timeout = request.timeout.min(remaining);
        match self.operation.budget().cancellation() {
            Some(cancellation) => self.inner.execute_cancellable(&request, cancellation),
            None => self
                .inner
                .execute_cancellable(&request, &ArchiveCancellation::new()),
        }
    }
}

fn full_archive_id(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Actual attempted admission calls, independently of later retained ownership.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ArchiveAdmissionEffects {
    pub broker_requested: bool,
    pub write_repository_requested: bool,
    pub read_repository_requested: bool,
}

#[must_use = "Retain every original admission owner after refusal"]
pub struct OwnedArchiveAdmissionFailure {
    inner: Box<OwnedArchiveAdmissionFailureInner>,
}
struct OwnedArchiveAdmissionFailureInner {
    error: ArchiveError,
    effects: ArchiveAdmissionEffects,
    owned: ClosedArchiveAdmissionOwner,
}
enum ClosedArchiveAdmissionOwner {
    Prepared(Box<OwnedPreparedArchiveHold>),
    Readback(Box<OwnedReadbackAdmissionError>),
    Retired(Box<OwnedUnusedArchiveRetirement>),
}
impl OwnedArchiveAdmissionFailure {
    pub fn unused_retirement(&self) -> Option<&OwnedUnusedArchiveRetirement> {
        match &self.inner.owned {
            ClosedArchiveAdmissionOwner::Retired(retirement) => Some(retirement),
            _ => None,
        }
    }
    #[cfg(all(windows, feature = "test-support"))]
    #[doc(hidden)]
    pub fn from_readback_refusal_for_test(readback: OwnedReadbackAdmissionError) -> Self {
        Self {
            inner: Box::new(OwnedArchiveAdmissionFailureInner {
                error: ArchiveError::Readback(readback.reason()),
                effects: ArchiveAdmissionEffects {
                    read_repository_requested: true,
                    ..ArchiveAdmissionEffects::default()
                },
                owned: ClosedArchiveAdmissionOwner::Readback(Box::new(readback)),
            }),
        }
    }

    pub fn error(&self) -> ArchiveError {
        self.inner.error
    }
    /// What the backup tool said, when it was the one that refused.
    pub fn last_words(&self) -> Option<&str> {
        match &self.inner.owned {
            ClosedArchiveAdmissionOwner::Readback(readback) => readback.last_words(),
            _ => None,
        }
    }
    pub fn effects(&self) -> &ArchiveAdmissionEffects {
        &self.inner.effects
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        match &self.inner.owned {
            ClosedArchiveAdmissionOwner::Prepared(operation) => operation.journal_root(),
            ClosedArchiveAdmissionOwner::Readback(readback) => readback.journal_root(),
            ClosedArchiveAdmissionOwner::Retired(retirement) => retirement.journal_root(),
        }
    }
    pub fn carrier(&self) -> Option<&Arc<solstone_core_journal_io::media::RootActivityCarrier>> {
        match &self.inner.owned {
            ClosedArchiveAdmissionOwner::Prepared(operation) => Some(operation.carrier()),
            ClosedArchiveAdmissionOwner::Readback(readback) => Some(readback.carrier()),
            ClosedArchiveAdmissionOwner::Retired(_) => None,
        }
    }
    pub fn owned_clock(&self) -> Option<&Arc<dyn Clock + Send + Sync>> {
        match &self.inner.owned {
            ClosedArchiveAdmissionOwner::Prepared(operation) => Some(operation.owned_clock()),
            ClosedArchiveAdmissionOwner::Readback(readback) => Some(readback.owned_clock()),
            ClosedArchiveAdmissionOwner::Retired(retirement) => Some(retirement.owned_clock()),
        }
    }
    /// Nothing of this admission is running and it wrote no archive.
    pub fn quiescent(&self) -> bool {
        match &self.inner.owned {
            ClosedArchiveAdmissionOwner::Prepared(_) | ClosedArchiveAdmissionOwner::Retired(_) => {
                true
            }
            ClosedArchiveAdmissionOwner::Readback(readback) => readback.quiescent(),
        }
    }

    /// End a refused admission that leaves nothing running or written. Its
    /// broker request already returned; a read whose children are not all
    /// known reaped still holds.
    pub fn release(self) -> Result<(), Box<Self>> {
        let OwnedArchiveAdmissionFailureInner {
            error,
            effects,
            owned,
        } = *self.inner;
        let held = |owned| {
            Box::new(Self {
                inner: Box::new(OwnedArchiveAdmissionFailureInner {
                    error,
                    effects,
                    owned,
                }),
            })
        };
        match owned {
            ClosedArchiveAdmissionOwner::Prepared(operation) => {
                operation.retire_unused().map_err(|retirement| {
                    held(ClosedArchiveAdmissionOwner::Retired(Box::new(retirement)))
                })
            }
            ClosedArchiveAdmissionOwner::Readback(readback) => {
                readback.release_retained().map_err(|refusal| {
                    held(match refusal {
                        UnusedArchiveRelease::Held(readback) => {
                            ClosedArchiveAdmissionOwner::Readback(readback)
                        }
                        UnusedArchiveRelease::Retired(retirement) => {
                            ClosedArchiveAdmissionOwner::Retired(Box::new(retirement))
                        }
                    })
                })
            }
            ClosedArchiveAdmissionOwner::Retired(retirement) => {
                Err(held(ClosedArchiveAdmissionOwner::Retired(retirement)))
            }
        }
    }
}

fn capture_byo_archive_pair(
    config: &solstone_core_backup::archive_admission::ArchiveConfiguration,
    keys: BackupKeys,
) -> Result<(Runtime, Runtime), ArchiveError> {
    if config.mode() != Some("byo") {
        return Err(ArchiveError::NotConfigured);
    }
    let destination = config.destination().ok_or(ArchiveError::NotConfigured)?;
    let backend_env = value_env(&destination).ok_or(ArchiveError::ConfigurationUnavailable)?;
    let read = Runtime {
        verifier_binding: None,
        destination: destination.clone(),
        password: keys.daily_key.clone(),
        backend_env: backend_env.clone(),
        global_options: vec![],
    };
    let write = Runtime {
        verifier_binding: None,
        destination,
        password: keys.daily_key,
        backend_env,
        global_options: vec![],
    };
    Ok((write, read))
}

/// One broker session, bounded by the operation: the writer reaches operated
/// storage only through the append-only rclone transport, and the reader reads
/// the same repository directly. Returns the credential expiry to cap by.
fn capture_operated_archive_pair(
    operation: &PreparedArchiveOperation,
    binding: &HostedBinding,
    keys: BackupKeys,
    http: &dyn HttpTransport,
    version: &str,
    rclone: Option<&Path>,
    effects: &mut ArchiveAdmissionEffects,
) -> Result<(Runtime, Runtime, i64), ArchiveError> {
    let http = ArchiveAdmissionHttp {
        inner: http,
        operation,
    };
    effects.broker_requested = true;
    let credentials = fetch_hosted_credentials(&http, binding, "operated", version);
    operation.revalidate()?;
    let credentials = credentials.map_err(|error| ArchiveError::CredentialsUnavailable {
        reason: error.reason,
    })?;
    let expiry = solstone_core_time::parse_rfc3339(&credentials.expires_at)
        .map_err(|_| ArchiveError::InvalidCredentialExpiry)?
        .timestamp()
        .as_second();
    let rclone = rclone.ok_or(ArchiveError::ToolUnavailable)?;
    let write = hosted_append_only_session(binding, &credentials, rclone)
        .map_err(|_| ArchiveError::ToolUnavailable)?;
    let read = hosted_session(binding, &credentials)
        .map_err(|_| ArchiveError::ConfigurationUnavailable)?;
    let runtime = |session: crate::hosted_runtime::HostedResticSession| Runtime {
        verifier_binding: None,
        destination: session.destination,
        password: keys.daily_key.clone(),
        backend_env: session
            .backend_env
            .into_iter()
            .map(|(key, value)| (key, Some(value)))
            .collect(),
        global_options: session.global_options,
    };
    Ok((runtime(write), runtime(read), expiry))
}

/// Operated iOS archive reaches storage through the linked create-only session.
/// Both legs are the same hosted session. An rclone path is not required.
#[cfg(target_os = "ios")]
fn capture_linked_operated_pair(
    operation: &PreparedArchiveOperation,
    binding: &HostedBinding,
    keys: BackupKeys,
    http: &dyn HttpTransport,
    version: &str,
    effects: &mut ArchiveAdmissionEffects,
) -> Result<(Runtime, Runtime, i64), ArchiveError> {
    let http = ArchiveAdmissionHttp {
        inner: http,
        operation,
    };
    effects.broker_requested = true;
    let credentials = fetch_hosted_credentials(&http, binding, "operated", version);
    operation.revalidate()?;
    let credentials = credentials.map_err(|error| ArchiveError::CredentialsUnavailable {
        reason: error.reason,
    })?;
    let expiry = solstone_core_time::parse_rfc3339(&credentials.expires_at)
        .map_err(|_| ArchiveError::InvalidCredentialExpiry)?
        .timestamp()
        .as_second();
    let write = hosted_session(binding, &credentials)
        .map_err(|_| ArchiveError::ConfigurationUnavailable)?;
    let read = hosted_session(binding, &credentials)
        .map_err(|_| ArchiveError::ConfigurationUnavailable)?;
    let runtime = |session: crate::hosted_runtime::HostedResticSession| Runtime {
        verifier_binding: None,
        destination: session.destination,
        password: keys.daily_key.clone(),
        backend_env: session
            .backend_env
            .into_iter()
            .map(|(key, value)| (key, Some(value)))
            .collect(),
        global_options: session.global_options,
    };
    Ok((runtime(write), runtime(read), expiry))
}

#[cfg(target_os = "ios")]
fn discover_linked_repository_id(
    authority: &crate::ios_callable::AdmittedIosBackupAuthority,
    runtime: &Runtime,
    operation: &OwnedPreparedArchiveOperation,
) -> Result<String, ArchiveError> {
    if operation
        .budget()
        .cancellation()
        .is_some_and(ArchiveCancellation::is_cancelled)
    {
        return Err(ArchiveError::Cancelled);
    }
    let timeout = operation
        .budget()
        .remaining(operation.owned_clock().as_ref())?;
    let env = if runtime.backend_env.is_empty() {
        None
    } else {
        Some(&runtime.backend_env)
    };
    crate::ios_callable::open_repository_id(
        authority,
        &runtime.destination.repository,
        &runtime.password,
        env,
        Some(timeout),
        operation.budget().cancellation(),
    )
}

struct CapturedArchiveRead {
    restic_path: PathBuf,
    destination: Destination,
    password: String,
    credential_expiry: Option<i64>,
    #[cfg(target_os = "ios")]
    native: Option<Arc<solstone_core_backup::archive_readback::ios::IosReadContext>>,
}

fn capture_archive_read(
    operation: &PreparedArchiveOperation,
    expected_repository_id: Option<&str>,
    http: &dyn HttpTransport,
    restic_path: Option<&Path>,
    version: &str,
    effects: &mut ArchiveAdmissionEffects,
) -> Result<CapturedArchiveRead, ArchiveError> {
    if expected_repository_id.is_some_and(|id| !full_archive_id(id)) {
        return Err(ArchiveError::RepositoryIdentityInvalid);
    }
    operation.revalidate()?;
    let config = operation.configuration();
    if !config.enabled() {
        return Err(ArchiveError::NotConfigured);
    }
    let keys = config.keys()?.ok_or(ArchiveError::NotConfigured)?;
    let restic_path = restic_path
        .ok_or(ArchiveError::ToolUnavailable)?
        .to_path_buf();
    let (destination, credential_expiry) = if let Some(binding) = config.binding() {
        let http = ArchiveAdmissionHttp {
            inner: http,
            operation,
        };
        effects.broker_requested = true;
        let credentials = fetch_hosted_credentials(&http, binding, "operated", version);
        operation.revalidate()?;
        let credentials = credentials.map_err(|error| ArchiveError::CredentialsUnavailable {
            reason: error.reason,
        })?;
        let expiry = solstone_core_time::parse_rfc3339(&credentials.expires_at)
            .map_err(|_| ArchiveError::InvalidCredentialExpiry)?
            .timestamp()
            .as_second();
        let session = hosted_session(binding, &credentials)
            .map_err(|_| ArchiveError::ConfigurationUnavailable)?;
        (session.destination, Some(expiry))
    } else {
        if config.mode() != Some("byo") {
            return Err(ArchiveError::NotConfigured);
        }
        (
            config.destination().ok_or(ArchiveError::NotConfigured)?,
            None,
        )
    };
    Ok(CapturedArchiveRead {
        restic_path,
        destination,
        password: keys.daily_key,
        credential_expiry,
        #[cfg(target_os = "ios")]
        native: None,
    })
}

#[cfg(target_os = "ios")]
fn capture_linked_archive_read(
    operation: &OwnedPreparedArchiveOperation,
    expected_repository_id: Option<&str>,
    authority: &crate::ios_callable::AdmittedIosBackupAuthority,
    http: &dyn HttpTransport,
    version: &str,
    effects: &mut ArchiveAdmissionEffects,
) -> Result<CapturedArchiveRead, ArchiveError> {
    if expected_repository_id.is_some_and(|id| !full_archive_id(id)) {
        return Err(ArchiveError::RepositoryIdentityInvalid);
    }
    operation.revalidate()?;
    authority
        .revalidate_archive_root(operation.carrier().journal_root())
        .map_err(|_| ArchiveError::JournalIdentityChanged)?;
    let config = operation.configuration();
    if !config.enabled() {
        return Err(ArchiveError::NotConfigured);
    }
    let keys = config.keys()?.ok_or(ArchiveError::NotConfigured)?;
    let (read, expiry) = if let Some(binding) = config.binding() {
        if config.mode() != Some("operated") {
            return Err(ArchiveError::NotConfigured);
        }
        // This maintained native pair derives both legs from the same single
        // ordinary hosted session. No writer or new grant is requested here.
        let (_, read, expiry) = capture_linked_operated_pair(
            operation.as_prepared(),
            binding,
            keys,
            http,
            version,
            effects,
        )?;
        (read, Some(expiry))
    } else {
        if config.mode() != Some("byo") || config.destination().is_none_or(|d| d.backend != "s3") {
            return Err(ArchiveError::Readback(ReadbackError::UnsupportedBackend));
        }
        let (_, read) = capture_byo_archive_pair(config, keys)?;
        (read, None)
    };
    operation.revalidate()?;
    let context = authority
        .archive_read_context(&read.destination, &read.password, &read.backend_env)
        .map_err(ArchiveError::Readback)?;
    Ok(CapturedArchiveRead {
        destination: read.destination,
        password: read.password,
        credential_expiry: expiry,
        native: Some(context),
        // Legacy executable field is unused when the actual native context is
        // selected; no path is resolved or accepted as callable authority.
        restic_path: PathBuf::new(),
    })
}

pub fn admit_prepared_archive_owned_read_installed<'a>(
    operation: OwnedPreparedArchiveOperation,
    expected_repository_id: String,
    restic: impl Into<crate::runner::ResticInvocation<'a>>,
    version: &str,
    http: &UreqHttpTransport,
) -> Result<OwnedInstalledArchiveRead, OwnedArchiveAdmissionFailure> {
    admit_prepared_archive_owned_read_installed_with(
        operation,
        Some(expected_repository_id),
        restic.into(),
        version,
        http,
    )
}

pub fn admit_prepared_archive_owned_current_read_installed<'a>(
    operation: OwnedPreparedArchiveOperation,
    restic: impl Into<crate::runner::ResticInvocation<'a>>,
    version: &str,
    http: &UreqHttpTransport,
) -> Result<OwnedInstalledArchiveRead, OwnedArchiveAdmissionFailure> {
    admit_prepared_archive_owned_read_installed_with(operation, None, restic.into(), version, http)
}

fn admit_prepared_archive_owned_read_installed_with(
    mut operation: OwnedPreparedArchiveOperation,
    expected_repository_id: Option<String>,
    restic: crate::runner::ResticInvocation<'_>,
    version: &str,
    http: &UreqHttpTransport,
) -> Result<OwnedInstalledArchiveRead, OwnedArchiveAdmissionFailure> {
    let clock = Arc::clone(operation.owned_clock());
    let carrier = Arc::clone(operation.carrier());
    let operated = operation.configuration().binding().is_some();
    let mut effects = ArchiveAdmissionEffects::default();
    let admission = match restic {
        crate::runner::ResticInvocation::Executable(path) => capture_archive_read(
            operation.as_prepared(),
            expected_repository_id.as_deref(),
            http,
            Some(path),
            version,
            &mut effects,
        ),
        #[cfg(target_os = "ios")]
        crate::runner::ResticInvocation::Callable(authority) => capture_linked_archive_read(
            &operation,
            expected_repository_id.as_deref(),
            authority,
            http,
            version,
            &mut effects,
        ),
    }
    .and_then(|captured| {
        if let Some(expiry) = captured.credential_expiry {
            operation.cap_credential_expiry(expiry);
            operation.revalidate()?;
        }
        Ok(captured)
    });
    let captured = match admission {
        Ok(captured) => captured,
        Err(error) => {
            return Err(OwnedArchiveAdmissionFailure {
                inner: Box::new(OwnedArchiveAdmissionFailureInner {
                    error,
                    effects,
                    owned: ClosedArchiveAdmissionOwner::Prepared(Box::new(
                        operation.into_owned_hold(),
                    )),
                }),
            });
        }
    };
    #[cfg(target_os = "ios")]
    let native = captured.native;
    let input = match expected_repository_id {
        Some(id) => operation.bind_read(
            captured.destination,
            captured.password,
            id,
            captured.restic_path,
        ),
        None => operation.capture_current_read(
            captured.destination,
            captured.password,
            captured.restic_path,
        ),
    };
    #[cfg(target_os = "ios")]
    let input = match native {
        Some(context) => input.with_ios_context(context),
        None => input,
    };
    effects.read_repository_requested = true;
    #[cfg(unix)]
    let read = input.admit();
    #[cfg(windows)]
    let read = input.admit(Some(Arc::new(crate::runner::SystemToolRunner)));
    let read = read.map_err(|readback| OwnedArchiveAdmissionFailure {
        inner: Box::new(OwnedArchiveAdmissionFailureInner {
            error: ArchiveError::Readback(readback.reason()),
            effects,
            owned: ClosedArchiveAdmissionOwner::Readback(Box::new(readback)),
        }),
    })?;
    #[cfg(feature = "test-support")]
    crate::test_support::after_owned_read_admission();
    Ok(OwnedInstalledArchiveRead {
        read,
        finish: DirectReadFinishOwner {
            carrier,
            clock,
            broker: if operated {
                DirectBrokerCompletion::JoinedOperated
            } else {
                DirectBrokerCompletion::CapturedByo
            },
        },
    })
}

#[must_use = "Keep the original finish owner outside the consuming actor"]
pub struct OwnedInstalledArchiveRead {
    read: OwnedReadOperation,
    finish: DirectReadFinishOwner,
}
impl OwnedInstalledArchiveRead {
    pub fn into_parts(self) -> (OwnedReadOperation, DirectReadFinishOwner) {
        (self.read, self.finish)
    }
    pub fn into_owned_hold(self) -> (OwnedDirectReadHold, DirectReadFinishOwner) {
        (self.read.into_owned_hold(), self.finish)
    }
}

#[derive(Clone, Copy)]
enum DirectBrokerCompletion {
    CapturedByo,
    JoinedOperated,
}

/// Outside custody for the actual root/carrier and original owned clock.
#[must_use = "Keep this owner outside the actor unwind boundary"]
pub struct DirectReadFinishOwner {
    carrier: Arc<solstone_core_journal_io::media::RootActivityCarrier>,
    clock: Arc<dyn Clock + Send + Sync>,
    broker: DirectBrokerCompletion,
}
impl DirectReadFinishOwner {
    pub fn carrier(&self) -> &Arc<solstone_core_journal_io::media::RootActivityCarrier> {
        &self.carrier
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.carrier.journal_root()
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        &self.clock
    }

    /// Actor unwind leaves lost resources unresolved; this value can never retire.
    pub fn into_unknown(self) -> OwnedDirectReadFinish {
        OwnedDirectReadFinish {
            inner: Box::new(OwnedDirectReadFinishInner::Unknown(self)),
        }
    }

    fn validate_identity(
        &self,
        carrier: &Arc<solstone_core_journal_io::media::RootActivityCarrier>,
        clock: &Arc<dyn Clock + Send + Sync>,
    ) -> Result<(), ReadbackError> {
        if !Arc::ptr_eq(&self.carrier, carrier) || !Arc::ptr_eq(&self.clock, clock) {
            return Err(ReadbackError::NativeFailure);
        }
        Ok(())
    }

    pub fn finish_owned(self, settled: OwnedSettledDirectRead) -> OwnedDirectReadFinish {
        let validation = self
            .validate_identity(settled.carrier(), settled.owned_clock())
            .and_then(|()| settled.revalidate());
        if let Err(reason) = validation {
            return OwnedDirectReadFinish {
                inner: Box::new(OwnedDirectReadFinishInner::BeforeRelease {
                    owner: self,
                    _read: Box::new(settled.into_owned_hold()),
                    reason,
                }),
            };
        }
        self.finish_released(settled.release())
    }

    fn finish_released(self, completion: DirectReadCompletion) -> OwnedDirectReadFinish {
        if let Err(reason) = completion.revalidate() {
            return OwnedDirectReadFinish {
                inner: Box::new(OwnedDirectReadFinishInner::Shared {
                    owner: self,
                    _completion: completion,
                    reason,
                }),
            };
        }
        let Self {
            carrier,
            clock,
            broker,
        } = self;
        let inner = match Arc::try_unwrap(carrier) {
            Err(carrier) => OwnedDirectReadFinishInner::Shared {
                owner: Self {
                    carrier,
                    clock,
                    broker,
                },
                _completion: completion,
                reason: ReadbackError::NativeFailure,
            },
            Ok(carrier) => {
                let retirement = carrier.retire_after_settlement();
                let lifetime_failure = completion.revalidate().err();
                OwnedDirectReadFinishInner::Retired {
                    retirement,
                    clock,
                    _broker: broker,
                    _completion: completion,
                    lifetime_failure,
                }
            }
        };
        OwnedDirectReadFinish {
            inner: Box::new(inner),
        }
    }

    /// After its operation was released with nothing outstanding, retire the
    /// carrier if no other owner shares it. Anything left is retired by the
    /// next admission.
    pub fn release_unused(self) {
        if let Ok(carrier) = Arc::try_unwrap(self.carrier) {
            drop(carrier.retire_after_settlement());
        }
    }

    /// Retire the empty carrier left by a refused read whose children were all
    /// reaped. The caller has removed its own stages. This never completes.
    pub fn finish_refused(self, read: RefusedDirectRead) -> OwnedDirectReadFinish {
        let reason = read.reason();
        if !Arc::ptr_eq(self.carrier.journal_root(), read.journal_root())
            || !Arc::ptr_eq(&self.clock, read.owned_clock())
        {
            return OwnedDirectReadFinish {
                inner: Box::new(OwnedDirectReadFinishInner::Refused {
                    owner: self,
                    _read: read,
                    reason,
                }),
            };
        }
        let Self {
            carrier,
            clock,
            broker,
        } = self;
        let inner = match Arc::try_unwrap(carrier) {
            Err(carrier) => OwnedDirectReadFinishInner::Refused {
                owner: Self {
                    carrier,
                    clock,
                    broker,
                },
                _read: read,
                reason,
            },
            Ok(carrier) => OwnedDirectReadFinishInner::Released {
                retirement: carrier.retire_after_settlement(),
                clock,
                _broker: broker,
                _read: read,
                reason,
            },
        };
        OwnedDirectReadFinish {
            inner: Box::new(inner),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectReadFinishState {
    Completed,
    Held,
    Unknown,
}

#[must_use = "Closed owning custody; state observation does not release it"]
pub struct OwnedDirectReadFinish {
    inner: Box<OwnedDirectReadFinishInner>,
}
enum OwnedDirectReadFinishInner {
    Unknown(DirectReadFinishOwner),
    BeforeRelease {
        owner: DirectReadFinishOwner,
        _read: Box<OwnedDirectReadHold>,
        reason: ReadbackError,
    },
    Shared {
        owner: DirectReadFinishOwner,
        _completion: DirectReadCompletion,
        reason: ReadbackError,
    },
    Retired {
        retirement: solstone_core_journal_io::media::ActivityCarrierRetirement<
            solstone_core_journal_io::media::RootActivityCarrier,
        >,
        clock: Arc<dyn Clock + Send + Sync>,
        _broker: DirectBrokerCompletion,
        _completion: DirectReadCompletion,
        lifetime_failure: Option<ReadbackError>,
    },
    Refused {
        owner: DirectReadFinishOwner,
        _read: RefusedDirectRead,
        reason: ReadbackError,
    },
    Released {
        retirement: solstone_core_journal_io::media::ActivityCarrierRetirement<
            solstone_core_journal_io::media::RootActivityCarrier,
        >,
        clock: Arc<dyn Clock + Send + Sync>,
        _broker: DirectBrokerCompletion,
        _read: RefusedDirectRead,
        reason: ReadbackError,
    },
}
impl OwnedDirectReadFinish {
    pub fn state(&self) -> DirectReadFinishState {
        use solstone_core_journal_io::media::{
            ActivityCarrierRetirementEffect, Confirmation, Durability,
        };
        match &*self.inner {
            OwnedDirectReadFinishInner::Unknown(_) => DirectReadFinishState::Unknown,
            OwnedDirectReadFinishInner::Retired {
                retirement,
                lifetime_failure: None,
                ..
            } if retirement.receipt.effect() == ActivityCarrierRetirementEffect::Removed
                && retirement.receipt.root_durability()
                    == if cfg!(windows) {
                        Durability::Unproven
                    } else {
                        Durability::Synced
                    }
                && retirement.receipt.confirmation() == Confirmation::Confirmed
                && retirement.receipt.failures().is_empty() =>
            {
                DirectReadFinishState::Completed
            }
            _ => DirectReadFinishState::Held,
        }
    }
    /// A refused read ended and its carrier removal was confirmed. This is
    /// never completion; it only means nothing of this operation remains.
    pub fn released(&self) -> bool {
        use solstone_core_journal_io::media::{
            ActivityCarrierRetirementEffect, Confirmation, Durability,
        };
        matches!(&*self.inner, OwnedDirectReadFinishInner::Released { retirement, .. }
            if retirement.receipt.effect() == ActivityCarrierRetirementEffect::Removed
                && retirement.receipt.root_durability()
                    == if cfg!(windows) { Durability::Unproven } else { Durability::Synced }
                && retirement.receipt.confirmation() == Confirmation::Confirmed
                && retirement.receipt.failures().is_empty())
    }
    /// What kept it from ending well. Being asked to stop is nothing that went
    /// wrong.
    pub fn said(&self) -> Option<String> {
        if self.state() == DirectReadFinishState::Completed || self.released() {
            return None;
        }
        let failures = self
            .retirement()
            .map(|retirement| retirement.receipt.failures());
        solstone_core_backup::system_error(&failures).or_else(|| {
            let stopped = ReadbackError::Admission(AdmissionError::Cancelled);
            Some(self.reason().filter(|error| *error != stopped)?.to_string())
        })
    }
    pub fn reason(&self) -> Option<ReadbackError> {
        match &*self.inner {
            OwnedDirectReadFinishInner::BeforeRelease { reason, .. } => Some(*reason),
            OwnedDirectReadFinishInner::Shared { reason, .. } => Some(*reason),
            OwnedDirectReadFinishInner::Refused { reason, .. }
            | OwnedDirectReadFinishInner::Released { reason, .. } => Some(*reason),
            OwnedDirectReadFinishInner::Retired {
                lifetime_failure: Some(reason),
                ..
            } => Some(*reason),
            OwnedDirectReadFinishInner::Retired { .. }
                if self.state() == DirectReadFinishState::Held =>
            {
                Some(ReadbackError::NativeFailure)
            }
            _ => None,
        }
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        match &*self.inner {
            OwnedDirectReadFinishInner::Unknown(owner)
            | OwnedDirectReadFinishInner::BeforeRelease { owner, .. }
            | OwnedDirectReadFinishInner::Shared { owner, .. }
            | OwnedDirectReadFinishInner::Refused { owner, .. } => owner.journal_root(),
            OwnedDirectReadFinishInner::Retired { retirement, .. }
            | OwnedDirectReadFinishInner::Released { retirement, .. } => {
                retirement.owned.journal_root()
            }
        }
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        match &*self.inner {
            OwnedDirectReadFinishInner::Unknown(owner)
            | OwnedDirectReadFinishInner::BeforeRelease { owner, .. }
            | OwnedDirectReadFinishInner::Shared { owner, .. }
            | OwnedDirectReadFinishInner::Refused { owner, .. } => owner.owned_clock(),
            OwnedDirectReadFinishInner::Retired { clock, .. }
            | OwnedDirectReadFinishInner::Released { clock, .. } => clock,
        }
    }
    pub fn retirement(
        &self,
    ) -> Option<
        &solstone_core_journal_io::media::ActivityCarrierRetirement<
            solstone_core_journal_io::media::RootActivityCarrier,
        >,
    > {
        match &*self.inner {
            OwnedDirectReadFinishInner::Retired { retirement, .. }
            | OwnedDirectReadFinishInner::Released { retirement, .. } => Some(retirement),
            _ => None,
        }
    }
}

struct ArchiveCaptureFacts {
    effects: ArchiveAdmissionEffects,
    write_repository_id: Option<String>,
    read_repository_id: Option<String>,
    repository_id: Option<String>,
    archives: Vec<ArchiveWriterObservation>,
}
fn capture_archive_predecessor(
    restic_path: PathBuf,
    write: Runtime,
    read: Runtime,
    facts: ArchiveCaptureFacts,
) -> ArchivePredecessorCapture {
    let endpoint = |runtime: Runtime| ArchiveEndpointCapture {
        destination: runtime.destination,
        password: runtime.password,
        backend_env: runtime.backend_env,
        global_options: runtime.global_options,
    };
    ArchivePredecessorCapture {
        restic_path,
        write: endpoint(write),
        read: endpoint(read),
        broker_requested: facts.effects.broker_requested,
        write_repository_requested: facts.effects.write_repository_requested,
        read_repository_requested: facts.effects.read_repository_requested,
        write_repository_id: facts.write_repository_id,
        read_repository_id: facts.read_repository_id,
        repository_id: facts.repository_id,
        archives: facts.archives,
        #[cfg(target_os = "android")]
        android_writer: Some(crate::resolve::android_archive_writer_authority()),
        #[cfg(target_os = "ios")]
        linked: false,
    }
}

#[must_use = "Closed archive custody cannot execute or reopen the operation"]
pub struct OwnedAdmittedArchiveHold {
    read: Box<OwnedDirectReadHold>,
}
impl OwnedAdmittedArchiveHold {
    pub fn carrier(&self) -> &Arc<solstone_core_journal_io::media::RootActivityCarrier> {
        self.read.carrier()
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.carrier().journal_root()
    }
    pub fn owned_clock(&self) -> &Arc<dyn Clock + Send + Sync> {
        self.read.owned_clock()
    }
    /// End an admitted creator that never submitted an archive writer and whose
    /// every child was reaped.
    pub fn release_unused(self) -> Result<(), Box<Self>> {
        (*self.read)
            .release_unused()
            .map_err(|read| Box::new(Self { read }))
    }

    /// Return a quiescent refused direct read to its original finish owner.
    pub fn release_refused(self) -> Result<RefusedDirectRead, Box<Self>> {
        (*self.read)
            .release_refused()
            .map_err(|read| Box::new(Self { read }))
    }
}

#[must_use = "Keep the original finish owner outside the creation actor"]
pub struct OwnedInstalledArchiveCreator {
    archive: OwnedAdmittedArchive,
    finish: DirectReadFinishOwner,
}
impl OwnedInstalledArchiveCreator {
    pub fn into_parts(self) -> (OwnedAdmittedArchive, DirectReadFinishOwner) {
        (self.archive, self.finish)
    }
    pub fn into_owned_hold(self) -> (OwnedAdmittedArchiveHold, DirectReadFinishOwner) {
        (self.archive.into_owned_hold(), self.finish)
    }
}

#[must_use = "Consume the same creator into read handoff or closed custody"]
pub struct OwnedAdmittedArchive {
    creator: OwnedArchiveCreator,
    #[cfg(target_os = "ios")]
    linked_authority: Option<crate::ios_callable::AdmittedIosBackupAuthority>,
}
impl OwnedAdmittedArchive {
    pub fn prepared_operation(&self) -> &PreparedArchiveOperation {
        self.creator.prepared_operation()
    }
    pub fn carrier(&self) -> &Arc<solstone_core_journal_io::media::RootActivityCarrier> {
        self.creator.carrier()
    }
    pub fn activity(&self) -> &Arc<solstone_core_journal_io::activity::ActivityLease> {
        self.creator.activity()
    }
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.creator.journal_root()
    }
    pub fn repository_id(&self) -> &str {
        self.creator.repository_id()
    }
    #[cfg(target_os = "ios")]
    pub(crate) fn linked_creator(
        &self,
    ) -> &solstone_core_backup::archive_readback::OwnedArchiveCreator {
        &self.creator
    }
    #[cfg(target_os = "ios")]
    pub(crate) fn linked_creator_mut(
        &mut self,
    ) -> &mut solstone_core_backup::archive_readback::OwnedArchiveCreator {
        &mut self.creator
    }
    pub fn current_time(&self) -> Result<i64, ArchiveError> {
        self.creator.current_time().map_err(ArchiveError::Readback)
    }
    pub fn revalidate_local(&self) -> Result<(), ArchiveError> {
        self.creator
            .revalidate_local()
            .map_err(ArchiveError::Readback)
    }
    pub fn archive_owned(
        &mut self,
        sources: &[ArchiveSource<'_>],
    ) -> Result<ArchiveSnapshot, ArchiveFailure> {
        #[cfg(target_os = "ios")]
        if let Some(authority) = self.linked_authority.clone() {
            // One stable logical directory in the snapshot; source basenames,
            // identities and bytes still come from the retained staging owner.
            return self.archive_retained_sources(&authority, "archive", sources);
        }
        self.creator
            .archive_owned(sources)
            .map(|snapshot| ArchiveSnapshot {
                repository_id: snapshot.repository_id,
                snapshot_id: snapshot.snapshot_id,
            })
            .map_err(ArchiveFailure::from)
    }
    pub fn into_read_operation(self) -> Result<OwnedReadOperation, OwnedArchiveAdmissionFailure> {
        self.creator
            .into_read_operation()
            .map_err(creator_admission_failure)
    }
    pub fn into_owned_hold(self) -> OwnedAdmittedArchiveHold {
        OwnedAdmittedArchiveHold {
            read: Box::new(self.creator.into_owned_hold()),
        }
    }
}

fn creator_admission_failure(
    readback: OwnedReadbackAdmissionError,
) -> OwnedArchiveAdmissionFailure {
    let (write_repository_requested, read_repository_requested) = readback
        .archive_admission_effects()
        .unwrap_or((false, false));
    OwnedArchiveAdmissionFailure {
        inner: Box::new(OwnedArchiveAdmissionFailureInner {
            error: ArchiveError::Readback(readback.reason()),
            effects: ArchiveAdmissionEffects {
                broker_requested: readback.archive_broker_requested(),
                write_repository_requested,
                read_repository_requested,
            },
            owned: ClosedArchiveAdmissionOwner::Readback(Box::new(readback)),
        }),
    }
}

/// Operated journals also pass the installed rclone, the only operated writer
/// transport, and the broker transport that issues this operation's session.
/// A linked iOS authority is admitted without an rclone executable. Existing
/// executable paths stay executable-only.
pub fn admit_prepared_archive_owned_creator_installed<'a>(
    mut operation: OwnedPreparedArchiveOperation,
    restic: impl Into<crate::runner::ResticInvocation<'a>>,
    rclone_path: Option<&Path>,
    version: &str,
    http: &UreqHttpTransport,
) -> Result<OwnedInstalledArchiveCreator, OwnedArchiveAdmissionFailure> {
    let invocation = restic.into();
    #[cfg(target_os = "ios")]
    let linked_authority = match invocation {
        crate::runner::ResticInvocation::Callable(authority) => Some(authority.clone()),
        crate::runner::ResticInvocation::Executable(_) => None,
    };
    let mut effects = ArchiveAdmissionEffects::default();
    let operated = operation.configuration().binding().is_some();
    let captured = (|| {
        operation.revalidate()?;
        #[cfg(target_os = "ios")]
        if let Some(authority) = &linked_authority {
            authority
                .revalidate_archive_root(operation.carrier().journal_root())
                .map_err(|_| ArchiveError::JournalIdentityChanged)?;
        }
        let config = operation.configuration();
        // A paused backup admits no archive write.
        if !config.enabled() || config.paused() {
            return Err(ArchiveError::NotConfigured);
        }
        let keys = config.keys()?.ok_or(ArchiveError::NotConfigured)?;
        crate::check_archive_creator_support(
            operation.carrier().journal_root(),
            config,
            invocation,
            rclone_path,
        )?;
        #[cfg(not(target_os = "ios"))]
        let restic_owned = invocation
            .executable_path()
            .ok_or(ArchiveError::ToolUnavailable)?
            .to_path_buf();
        #[cfg(target_os = "ios")]
        let (restic_owned, linked) = match invocation {
            crate::runner::ResticInvocation::Executable(path) => (path.to_path_buf(), None),
            crate::runner::ResticInvocation::Callable(authority) => {
                (PathBuf::new(), Some(authority))
            }
        };
        if let Some(binding) = config.binding() {
            #[cfg(target_os = "ios")]
            if let Some(authority) = linked {
                let (write, read, expiry) = capture_linked_operated_pair(
                    operation.as_prepared(),
                    binding,
                    keys,
                    http,
                    version,
                    &mut effects,
                )?;
                operation.cap_credential_expiry(expiry);
                operation.revalidate()?;
                let repository_id = discover_linked_repository_id(authority, &read, &operation)?;
                operation.revalidate()?;
                return Ok((restic_owned, write, read, Some(repository_id), true));
            }
            // The shared support check has admitted the append-only transport
            // before this first broker request.
            let (write, read, expiry) = capture_operated_archive_pair(
                operation.as_prepared(),
                binding,
                keys,
                http,
                version,
                rclone_path,
                &mut effects,
            )?;
            operation.cap_credential_expiry(expiry);
            operation.revalidate()?;
            return Ok((restic_owned, write, read, None, false));
        }
        #[cfg(target_os = "ios")]
        if let Some(authority) = linked {
            let (write, read) = capture_byo_archive_pair(config, keys)?;
            let repository_id = discover_linked_repository_id(authority, &read, &operation)?;
            operation.revalidate()?;
            return Ok((restic_owned, write, read, Some(repository_id), true));
        }
        let (write, read) = capture_byo_archive_pair(config, keys)?;
        Ok((restic_owned, write, read, None, false))
    })();
    let (restic_owned, write, read, repository_id, linked) = match captured {
        Ok(admitted) => admitted,
        Err(error) => {
            return Err(OwnedArchiveAdmissionFailure {
                inner: Box::new(OwnedArchiveAdmissionFailureInner {
                    error,
                    effects,
                    owned: ClosedArchiveAdmissionOwner::Prepared(Box::new(
                        operation.into_owned_hold(),
                    )),
                }),
            });
        }
    };
    let clock = Arc::clone(operation.owned_clock());
    let carrier = Arc::clone(operation.carrier());
    #[cfg(target_os = "ios")]
    let linked_read_context = match linked_authority.as_ref() {
        Some(authority) => match authority.archive_read_context(
            &read.destination,
            &read.password,
            &read.backend_env,
        ) {
            Ok(context) => Some(context),
            Err(reason) => {
                return Err(OwnedArchiveAdmissionFailure {
                    inner: Box::new(OwnedArchiveAdmissionFailureInner {
                        error: ArchiveError::Readback(reason),
                        effects,
                        owned: ClosedArchiveAdmissionOwner::Prepared(Box::new(
                            operation.into_owned_hold(),
                        )),
                    }),
                });
            }
        },
        None => None,
    };
    let capture = capture_archive_predecessor(
        restic_owned,
        write,
        read,
        ArchiveCaptureFacts {
            effects,
            write_repository_id: None,
            read_repository_id: None,
            repository_id,
            archives: Vec::new(),
        },
    );
    #[cfg(target_os = "ios")]
    let mut capture = capture;
    #[cfg(target_os = "ios")]
    {
        capture.linked = linked;
    }
    #[cfg(not(target_os = "ios"))]
    let _ = linked;
    let admission = operation.bind_archive_creator(capture);
    #[cfg(target_os = "ios")]
    let admission = match linked_read_context {
        Some(context) => admission.with_ios_context(context),
        None => admission,
    };
    #[cfg(unix)]
    let creator = admission.admit().map_err(creator_admission_failure)?;
    #[cfg(windows)]
    let creator = admission
        .admit(Some(Arc::new(crate::runner::SystemToolRunner)))
        .map_err(creator_admission_failure)?;
    Ok(OwnedInstalledArchiveCreator {
        archive: OwnedAdmittedArchive {
            creator,
            #[cfg(target_os = "ios")]
            linked_authority,
        },
        finish: DirectReadFinishOwner {
            carrier,
            clock,
            broker: if operated {
                DirectBrokerCompletion::JoinedOperated
            } else {
                DirectBrokerCompletion::CapturedByo
            },
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hosted_runtime::{HttpError, HttpRequest, HttpResponse};
    use crate::runner::{ToolOutput, ToolRequest};
    use std::cell::{Cell, RefCell};
    #[cfg(unix)]
    use std::collections::BTreeMap;
    use std::collections::VecDeque;
    use std::io;
    use std::rc::Rc;
    use std::sync::{LazyLock, Mutex};
    use std::time::Duration;

    #[test]
    fn native_archive_refusal_keeps_status_in_the_existing_report_boundary() {
        // Both a known busy code and an unknown code survive the same
        // content-free projection used by the retained archive report.
        for status in [6, -173] {
            let failure = ArchiveFailure::native_start(status, None);
            assert_eq!(
                failure.error,
                ArchiveError::NativeStart {
                    status,
                    stage: None
                }
            );
            assert_eq!(failure.remote_effects, ArchiveRemoteEffects::NotAttempted);
            let report = json!({"reason":failure.error.to_string()});
            assert!(
                report["reason"]
                    .as_str()
                    .unwrap()
                    .contains(&status.to_string())
            );
        }
    }

    #[test]
    fn closed_archive_custody_is_send_static() {
        fn check<T: Send + 'static>() {}
        check::<DirectReadFinishOwner>();
        check::<OwnedDirectReadFinish>();
        check::<OwnedArchiveAdmissionFailure>();
        check::<OwnedPreparedArchiveHold>();
        check::<solstone_core_backup::archive_activity::OwnedArchivePreparationFailure>();
        check::<OwnedDirectReadHold>();
        check::<OwnedReadbackAdmissionError>();
        check::<solstone_core_backup::archive_readback::OwnedHeldDirectRead>();
        check::<OwnedSettledDirectRead>();
    }

    static CURRENT_DIRECTORY: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

    struct CurrentDirectoryGuard(PathBuf);

    impl CurrentDirectoryGuard {
        fn change_to(path: &Path) -> Self {
            let original = std::env::current_dir().expect("working directory reads");
            std::env::set_current_dir(path).expect("working directory sets");
            Self(original)
        }
    }

    impl Drop for CurrentDirectoryGuard {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.0);
        }
    }

    const TEST_DAILY_KEY: &str = "synthetic-daily-backup-key";

    struct Script {
        outputs: RefCell<VecDeque<ToolOutput>>,
        commands: RefCell<Vec<Vec<String>>>,
    }
    impl ToolRunner for Script {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            if let Some(out) = crate::test_support::dumped_settings(request) {
                return Ok(out);
            }
            self.commands.borrow_mut().push(
                request
                    .argv
                    .iter()
                    .map(|value| value.to_string_lossy().into_owned())
                    .collect(),
            );
            Ok(self.outputs.borrow_mut().pop_front().expect("output"))
        }
    }
    struct ObservedScript {
        outputs: RefCell<VecDeque<ToolOutput>>,
        requests: RefCell<Vec<ObservedRequest>>,
        after_unlock: RefCell<Option<Box<dyn FnOnce()>>>,
    }
    struct ObservedRequest {
        argv: Vec<String>,
        #[cfg(unix)]
        env: BTreeMap<String, String>,
        timeout: Option<Duration>,
    }
    impl ToolRunner for ObservedScript {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            if let Some(out) = crate::test_support::dumped_settings(request) {
                return Ok(out);
            }
            let is_unlock = request.argv.iter().any(|argument| argument == "unlock");
            self.requests.borrow_mut().push(ObservedRequest {
                argv: request
                    .argv
                    .iter()
                    .map(|value| value.to_string_lossy().into_owned())
                    .collect(),
                #[cfg(unix)]
                env: request
                    .env
                    .iter()
                    .map(|(key, value)| {
                        (
                            key.to_string_lossy().into_owned(),
                            value.to_string_lossy().into_owned(),
                        )
                    })
                    .collect(),
                timeout: request.timeout,
            });
            if is_unlock && let Some(hook) = self.after_unlock.borrow_mut().take() {
                hook();
            }
            Ok(self.outputs.borrow_mut().pop_front().expect("output"))
        }
    }
    struct Http;
    impl HttpTransport for Http {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            panic!("BYO must not fetch broker credentials")
        }
    }
    struct PanicHttp;
    impl HttpTransport for PanicHttp {
        fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
            panic!("HTTP must not be reached")
        }
    }
    struct PanicRunner;
    impl ToolRunner for PanicRunner {
        fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            panic!("runner must not be reached")
        }
    }
    struct ScriptedHttp {
        responses: RefCell<VecDeque<Result<HttpResponse, HttpError>>>,
        requests: RefCell<Vec<HttpRequest>>,
    }
    impl HttpTransport for ScriptedHttp {
        fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, HttpError> {
            self.requests.borrow_mut().push(request.clone());
            self.responses.borrow_mut().pop_front().expect("response")
        }
        fn execute_cancellable(
            &self,
            request: &HttpRequest,
            cancellation: &ArchiveCancellation,
        ) -> Result<HttpResponse, HttpError> {
            assert!(!cancellation.is_cancelled());
            self.execute(request)
        }
    }
    struct FixedClock;
    impl Clock for FixedClock {
        fn now_unix(&self) -> i64 {
            50
        }
        fn iso_week(&self) -> u8 {
            7
        }
    }
    #[test]
    fn admitted_tool_failure_keeps_original_setup_after_replacement() {
        let journal = configured_journal();
        let config = get_backup_config(journal.path()).unwrap();
        let original = solstone_core_backup::backup_setup_fingerprint(&config, None).unwrap();
        let capability = prepare(journal.path(), &FixedClock).unwrap();
        let mut replacement = solstone_core_backup::get_destination(journal.path())
            .unwrap()
            .unwrap();
        replacement.repository = "s3:replacement".into();
        solstone_core_backup::set_destination(journal.path(), &replacement).unwrap();
        capability.record_tool_error(
            &FixedClock,
            ClosedToolError::ResticUnavailable {
                guidance: "synthetic guidance".into(),
                detail: "synthetic tool failure".into(),
            },
        );
        let result = get_backup_config(journal.path()).unwrap()["last_backup"].clone();
        assert_eq!(result["setup_fingerprint"], original);
        assert_eq!(result["error_reason"], "restic_unavailable");
    }

    struct MutableClock(Rc<Cell<i64>>);
    impl Clock for MutableClock {
        fn now_unix(&self) -> i64 {
            self.0.get()
        }
        fn iso_week(&self) -> u8 {
            7
        }
    }
    struct Maintenance;

    #[test]
    fn restore_requests_one_scan_without_waiting_for_the_index_writer() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("imports/fixture/summary.md");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(source, "restored kestrel").unwrap();
        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(root.path()),
            Default::default(),
        )
        .unwrap();
        NativeJournalMaintenance.full_scan(root.path()).unwrap();
        assert_eq!(
            solstone_core_indexer_store::todo::inspect(root.path())
                .unwrap()
                .keys,
            ["@scan-full"]
        );
        assert!(!solstone_core_indexer_store::db::db_path(root.path()).exists());
        drop(lease);
        assert_eq!(
            solstone_core_indexer_store::todo::drain(root.path(), Default::default())
                .unwrap()
                .failed,
            0
        );
        let conn = solstone_core_indexer_store::open_index_reader(root.path()).unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE chunks MATCH 'kestrel'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(count > 0);
        let check = solstone_core_indexer_store::scan::scan_journal(root.path(), false).unwrap();
        assert_eq!((check.indexed, check.removed), (0, 0));
    }
    impl JournalMaintenance for Maintenance {
        fn full_scan(&self, _: &Path) -> Result<(), JournalMaintenanceError> {
            Ok(())
        }
    }
    fn output(code: i32, stdout: &str) -> ToolOutput {
        ToolOutput {
            returncode: code,
            stdout: stdout.as_bytes().to_vec(),
            stderr: vec![],
        }
    }
    fn without_exclude_file(args: &[String]) -> Vec<String> {
        let mut result = Vec::new();
        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            if arg == "--exclude-file" {
                iter.next();
            } else {
                result.push(arg.clone());
            }
        }
        result
    }

    fn json_backup_args(resolved_journal: &Path) -> Vec<String> {
        let mut args = backup_args(resolved_journal);
        args.extend(["--retry-lock".into(), "30m".into(), "--json".into()]);
        args
    }
    fn configure_journal(journal: &Path) {
        let destination = Destination {
            repository: "s3:repo".into(),
            backend: "s3".into(),
            credentials: serde_json::json!({"access_key_id":"access","secret_access_key":"secret"})
                .as_object()
                .unwrap()
                .clone(),
        };
        solstone_core_backup::set_destination(journal, &destination).unwrap();
        solstone_core_backup::generate_and_store_keys(journal).unwrap();
        solstone_core_backup::set_enabled(journal, true).unwrap();
    }
    fn configured_journal() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        configure_journal(journal.path());
        journal
    }
    fn services<'a>(
        runner: &'a dyn ToolRunner,
        http: &'a dyn HttpTransport,
        clock: &'a dyn Clock,
        maintenance: &'a Maintenance,
    ) -> BackupServices<'a> {
        BackupServices {
            runner,
            http,
            clock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: None,
            version: "test",
            journal_maintenance: maintenance,
        }
    }
    #[test]
    fn custody_linked_photo_selection_tracks_recording_formats() {
        let go = include_str!("../../../distribution/mobile/backup-bridge/snapshot_selection.go");
        let media = include_str!("../../solstone-core-processing-record/src/media.rs");
        for line in media
            .lines()
            .filter(|line| line.trim_start().starts_with("(\"") && line.contains("MediaKind::"))
        {
            let ext = line.split('"').nth(1).unwrap();
            let path = format!("sample.{ext}");
            assert_eq!(
                go.contains(&format!("\".{ext}\"")),
                solstone_core_processing_record::media::independent_recording(Path::new(&path))
            );
        }
        for name in [
            "audio.jsonl",
            "screen.jsonl",
            "_audio.jsonl",
            "_screen.jsonl",
        ] {
            assert!(go.contains(&format!("\"{name}\"")));
            assert!(solstone_core_processing_record::media::independent_recording(Path::new(name)));
        }
    }

    #[cfg(unix)]
    #[test]
    fn custody_linked_snapshot_admits_the_actual_journal_selection() {
        use crate::ios_linked_command::command::{Operation, decode};
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let mixed = root.join("chronicle/20261212/photos/120000");
        fs::create_dir_all(&mixed).unwrap();
        fs::write(
            mixed.join("library_photo_result.json"),
            solstone_core_journal_io::copy_excludes::PENDING_LIBRARY_PHOTO_TAG,
        )
        .unwrap();
        fs::write(mixed.join("recording.flac"), b"sample").unwrap();
        let mut prepared = prepare_backup_for(root, true).unwrap();
        prepared
            .args
            .extend(retry_lock(Duration::from_secs(BACKUP_TIMEOUT_SECONDS)));
        let Operation::Snapshot {
            source,
            exclusions,
            exclude_file,
        } = decode(&prepared.args).unwrap().operation
        else {
            panic!("expected snapshot")
        };
        assert_eq!(source, root);
        assert!(exclusions.iter().any(|p| p == "pds"));
        assert!(!exclusions.iter().any(|p| p == "config/journal.json"));
        assert!(exclude_file.unwrap().is_file());
    }

    #[test]
    fn database_selection_preserves_directories_and_keeps_argv_bounded() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        fs::create_dir_all(root.join("imports/health-dedupe.sqlite")).unwrap();
        fs::create_dir_all(root.join("chronicle/20260000/indexer/indexer.sqlite")).unwrap();
        let small = prepare_backup_args(root).unwrap();
        let argv_size: usize = small.args.iter().map(String::len).sum();
        drop(small);
        for day in 20260000..20260500 {
            fs::create_dir_all(root.join(format!("chronicle/{day}/indexer"))).unwrap();
        }
        let prepared = prepare_backup_args(root).unwrap();
        let policy = fs::read_to_string(prepared._exclude_file.path()).unwrap();
        // The database slots, and one runtime-log shape.
        assert_eq!(policy.lines().count(), 8 + 500 * 8 - 2 + 1);
        assert!(
            !policy
                .lines()
                .any(|line| line.ends_with("/imports/health-dedupe.sqlite"))
        );
        assert!(
            !policy
                .lines()
                .any(|line| line.ends_with("/chronicle/20260000/indexer/indexer.sqlite"))
        );
        assert!(
            policy.lines().any(
                |line| line.ends_with("/chronicle/20260499/indexer/transcripts.sqlite-journal")
            )
        );
        assert_eq!(prepared.args.len(), backup_args(root).len() + 2);
        assert_eq!(
            prepared.args.iter().map(String::len).sum::<usize>(),
            argv_size
        );
        let private_path = prepared._exclude_file.path().to_owned();
        drop(prepared);
        assert!(!private_path.exists());
    }

    #[test]
    fn day_database_slots_follow_the_indexer_directory() {
        use solstone_core_journal_io::copy_excludes::{
            BODY_DATABASES, LEGACY_DAY_DATABASES, SQLITE_SUFFIXES,
        };
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        fs::create_dir_all(root.join("chronicle/20250101/indexer")).unwrap();
        fs::write(
            root.join("chronicle/20250101/indexer/transcripts.sqlite"),
            b"legacy",
        )
        .unwrap();
        let policy = |root: &Path| {
            let prepared = prepare_backup_args(root).unwrap();
            fs::read_to_string(prepared._exclude_file.path()).unwrap()
        };
        let before = policy(root);
        for day in 20240000..20240300 {
            fs::create_dir_all(root.join(format!("chronicle/{day}/photos"))).unwrap();
        }
        let after = policy(root);
        assert_eq!(after.lines().count(), before.lines().count());
        let day_lines: Vec<_> = after
            .lines()
            .filter(|line| line.contains("/indexer/"))
            .collect();
        assert_eq!(day_lines.len(), 8, "{after}");
        assert_eq!(
            after
                .lines()
                .filter(|line| line.contains("oplog--"))
                .count(),
            1
        );
        for (parent, names) in [
            ("chronicle/20250101/indexer", LEGACY_DAY_DATABASES),
            ("imports", BODY_DATABASES),
        ] {
            for name in names {
                for suffix in SQLITE_SUFFIXES {
                    let member = format!("/{parent}/{name}{suffix}");
                    assert!(
                        after.lines().any(|line| line.ends_with(&member)),
                        "{member} missing"
                    );
                }
            }
        }
    }

    #[test]
    fn a_file_named_indexer_holds_no_day_databases() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        fs::create_dir_all(root.join("chronicle/20250101")).unwrap();
        fs::write(root.join("chronicle/20250101/indexer"), b"owner file").unwrap();
        let prepared = prepare_backup_args(root).unwrap();
        let policy = fs::read_to_string(prepared._exclude_file.path()).unwrap();
        assert!(!policy.contains("/chronicle/20250101/"), "{policy}");
    }

    #[test]
    fn database_metadata_failure_does_not_invoke_restic_even_for_unlock() {
        let journal = configured_journal();
        fs::write(journal.path().join("chronicle"), b"invalid namespace").unwrap();
        let fingerprint = solstone_core_backup::backup_setup_fingerprint(
            &get_backup_config(journal.path()).unwrap(),
            None,
        )
        .unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let result = run_backup(
            journal.path(),
            &services(&runner, &Http, &FixedClock, &Maintenance),
        );
        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("failed"));
        assert!(runner.commands.borrow().is_empty());
        assert_eq!(
            get_backup_config(journal.path()).unwrap()["last_backup"]["setup_fingerprint"],
            fingerprint
        );
    }

    #[test]
    fn database_exclude_file_lives_through_the_child_and_is_removed_on_terminal_results() {
        struct ReadsPolicy {
            returncode: Option<i32>,
            path: RefCell<Option<PathBuf>>,
        }
        impl ToolRunner for ReadsPolicy {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                if let Some(out) = crate::test_support::dumped_settings(request) {
                    return Ok(out);
                }
                if request.argv.iter().any(|arg| arg == "unlock") {
                    return Ok(output(0, ""));
                }
                let index = request
                    .argv
                    .iter()
                    .position(|arg| arg == "--exclude-file")
                    .unwrap();
                let path = PathBuf::from(&request.argv[index + 1]);
                let text = fs::read_to_string(&path).expect("policy readable while restic runs");
                assert!(
                    text.lines()
                        .any(|line| line.ends_with("/imports/health-dedupe.sqlite"))
                );
                *self.path.borrow_mut() = Some(path);
                match self.returncode {
                    Some(code) => Ok(output(
                        code,
                        "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}",
                    )),
                    None => Err(io::Error::other("synthetic tool failure")),
                }
            }
        }
        for code in [Some(0), Some(1), None] {
            let journal = configured_journal();
            let runner = ReadsPolicy {
                returncode: code,
                path: RefCell::new(None),
            };
            let result = run_backup(
                journal.path(),
                &services(&runner, &Http, &FixedClock, &Maintenance),
            );
            assert_eq!(result.status, if code == Some(0) { "ok" } else { "error" });
            assert!(
                !runner
                    .path
                    .borrow()
                    .as_ref()
                    .expect("backup invoked")
                    .exists()
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn unrepresentable_exclude_file_root_fails_before_runner_invocation() {
        let parent = tempfile::tempdir().unwrap();
        let journal = parent.path().join("journal\nowner");
        fs::create_dir(&journal).unwrap();
        configure_journal(&journal);
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        assert_eq!(
            run_backup(
                &journal,
                &services(&runner, &Http, &FixedClock, &Maintenance)
            )
            .status,
            "error"
        );
        assert!(runner.commands.borrow().is_empty());
    }

    fn valid_backup_section(destination: Value) -> Value {
        json!({
            "enabled": true,
            "mode": "byo",
            "daily_key": TEST_DAILY_KEY,
            "recovery_key": "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ",
            "destination": destination,
        })
    }
    fn valid_destination() -> Value {
        json!({
            "repository": "s3:repo",
            "backend": "s3",
            "credentials": {"access_key_id": "access", "secret_access_key": "secret"},
        })
    }
    fn write_backup_section(journal: &Path, backup: Value) {
        let path = journal.join("config/journal.json");
        fs::create_dir_all(path.parent().expect("config parent")).expect("config parent creates");
        fs::write(
            path,
            serde_json::to_vec(&json!({"backup": backup})).expect("config encodes"),
        )
        .expect("config writes");
    }
    fn hosted_binding(endpoint: &str) -> HostedBinding {
        HostedBinding {
            broker_endpoint: endpoint.into(),
            account_id: "account".into(),
            instance_id: "instance".into(),
            bucket: "bucket".into(),
            prefix: "prefix".into(),
            broker_token: "token".into(),
        }
    }
    fn credentials_response() -> HttpResponse {
        HttpResponse {
            status: 200,
            headers: vec![],
            body: serde_json::to_vec(&serde_json::json!({
                "access_key_id": "access",
                "secret_access_key": "secret",
                "session_token": "session",
                "endpoint": "https://s3.example",
                "expires_at": "later",
            }))
            .expect("credentials encode"),
        }
    }

    #[cfg(feature = "full-tests")]
    mod running_archive;

    fn assert_one_resolution_attempt() {
        assert_eq!(backup_path_resolution_attempts(), 1);
    }

    fn prepare_error(result: Result<AdmittedCapability, BackupResult>) -> BackupResult {
        match result {
            Ok(_) => panic!("backup unexpectedly admitted"),
            Err(result) => result,
        }
    }
    #[test]
    #[cfg(unix)]
    fn custody_does_not_follow_linked_settings_even_if_restic_would_succeed() {
        for name in ["config", "config/journal.json"] {
            let journal = configured_journal();
            let admitted = prepare(journal.path(), &FixedClock).unwrap();
            let held = tempfile::tempdir().unwrap();
            let outside = held.path().join("settings");
            let inside = journal.path().join(name);
            fs::rename(&inside, &outside).unwrap();
            std::os::unix::fs::symlink(outside, inside).unwrap();
            let runner = ObservedScript {
                outputs: RefCell::new(VecDeque::from([
                    output(0, ""),
                    output(0, r#"{"message_type":"summary","snapshot_id":"no-key"}"#),
                ])),
                requests: RefCell::new(vec![]),
                after_unlock: RefCell::new(None),
            };
            assert_eq!(
                admitted
                    .execute(&services(&runner, &Http, &FixedClock, &Maintenance))
                    .status,
                "error"
            );
            assert!(runner.requests.borrow().is_empty());
        }
    }

    #[test]
    fn custody_refuses_exit_zero_when_the_snapshot_lacks_the_key() {
        let journal = configured_journal();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(0, r#"{"message_type":"summary","snapshot_id":"omitted"}"#),
                output(0, "{}"),
            ])),
            requests: RefCell::new(vec![]),
            after_unlock: RefCell::new(None),
        };
        let result = prepare(journal.path(), &FixedClock)
            .unwrap()
            .execute(&services(&runner, &Http, &FixedClock, &Maintenance));
        assert_eq!(result.status, "error");
        assert_eq!(
            get_backup_config(journal.path()).unwrap()["last_backup"]["status"],
            "error"
        );
    }

    #[test]
    fn partial_snapshot_without_the_key_is_not_a_success() {
        let journal = configured_journal();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(3, r#"{"message_type":"summary","snapshot_id":"partial"}"#),
                output(0, "{}"),
            ])),
            requests: RefCell::new(vec![]),
            after_unlock: RefCell::new(None),
        };
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        let result = prepare(journal.path(), &FixedClock)
            .unwrap()
            .execute(&services);
        assert_eq!(result.status, "error");
        assert!(result.snapshot_id.is_none());
    }
    /// restic exit 3 wrote a snapshot and could not read every source file.
    ///
    /// 🔴 That is a backup with a caveat, not a failed backup, and the
    /// distinction is owner-visible: `status` is what drives the backup panel's
    /// copy key, so reporting `error` made a run that genuinely backed the
    /// owner's data up read as "failed".
    #[test]
    fn a_partial_backup_keeps_its_snapshot_and_reports_success_with_a_caveat() {
        let journal = configured_journal();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(
                    3,
                    concat!(
                        r#"[{"message_type":"error","item":"/journal/b.txt","#,
                        r#""error":{"message":"open /journal/b.txt: permission denied"}},"#,
                        r#"{"message_type":"error","item":"/journal/c.txt","#,
                        r#""error":{"message":"open /journal/c.txt: permission denied"}},"#,
                        r#"{"message_type":"summary","snapshot_id":"partial"}]"#
                    ),
                ),
            ])),
            requests: RefCell::new(Vec::new()),
            after_unlock: RefCell::new(None),
        };
        runner.outputs.borrow_mut().push_back(output(
            0,
            &std::fs::read_to_string(journal.path().join("config/journal.json")).unwrap(),
        ));
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        let result = prepare(journal.path(), &FixedClock)
            .unwrap()
            .execute(&services);
        assert_eq!(result.status, "ok");
        assert_eq!(result.snapshot_id.as_deref(), Some("partial"));
        assert_eq!(result.error_reason.as_deref(), Some("incomplete"));
        // ✅ restic's own per-file reasons are carried, not discarded: the owner
        // line must not have to guess at a cause the tool already reported.
        let unreadable = result.unreadable.expect("restic's read failures");
        assert_eq!(unreadable.count, 2);
        assert_eq!(
            unreadable.first_reason.as_deref(),
            Some("open /journal/b.txt: permission denied")
        );
    }

    /// 🔴 restic writes its per-file error records to stderr and only the
    /// summary to stdout. Reading stdout alone told the owner "some files
    /// couldn't be read" with no count and no reason, on every partial run.
    #[test]
    fn a_partial_backup_counts_the_read_failures_restic_writes_to_stderr() {
        let journal = configured_journal();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                ToolOutput {
                    returncode: 3,
                    stdout: concat!(
                        r#"{"message_type":"status","percent_done":1}"#,
                        "\n",
                        r#"{"message_type":"summary","snapshot_id":"partial"}"#,
                        "\n"
                    )
                    .as_bytes()
                    .to_vec(),
                    stderr: concat!(
                        r#"{"message_type":"error","error":{"message":"open C:\\j\\b.log: "#,
                        r#"The file is in use by another process."},"#,
                        r#""during":"archival","item":"C:\\j\\b.log"}"#,
                        "\n",
                        "a plain warning line that is not JSON\n",
                        r#"{"message_type":"error","error":{"message":"open C:\\j\\c.log: denied"},"#,
                        r#""during":"archival","item":"C:\\j\\c.log"}"#,
                        "\n"
                    )
                    .as_bytes()
                    .to_vec(),
                },
            ])),
            requests: RefCell::new(Vec::new()),
            after_unlock: RefCell::new(None),
        };
        runner.outputs.borrow_mut().push_back(output(
            0,
            &std::fs::read_to_string(journal.path().join("config/journal.json")).unwrap(),
        ));
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        let result = prepare(journal.path(), &FixedClock)
            .unwrap()
            .execute(&services);
        assert_eq!(result.status, "ok");
        assert_eq!(result.snapshot_id.as_deref(), Some("partial"));
        let unreadable = result.unreadable.expect("restic's read failures on stderr");
        assert_eq!(unreadable.count, 2);
        assert_eq!(
            unreadable.first_reason.as_deref(),
            Some("open C:\\j\\b.log: The file is in use by another process.")
        );
    }

    /// ⛔ The inverse: exit 3 with no snapshot is not a backup at all.
    #[test]
    fn a_partial_run_that_wrote_no_snapshot_is_still_an_error() {
        let journal = configured_journal();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([output(0, ""), output(3, "")])),
            requests: RefCell::new(Vec::new()),
            after_unlock: RefCell::new(None),
        };
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        let result = prepare(journal.path(), &FixedClock)
            .unwrap()
            .execute(&services);
        assert_eq!(result.status, "error");
        assert_eq!(result.snapshot_id, None);
        assert_eq!(result.error_reason.as_deref(), Some("incomplete"));
    }

    #[test]
    fn prune_keeps_every_snapshot_that_can_hold_the_only_copy_of_media() {
        let journal = configured_journal();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([output(0, ""), output(0, "")])),
            requests: RefCell::new(Vec::new()),
            after_unlock: RefCell::new(None),
        };
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        assert_eq!(run_prune(journal.path(), &services).status, "ok");
        let requests = runner.requests.borrow();
        let forget = requests
            .iter()
            .find(|request| request.argv.iter().any(|arg| arg == "forget"))
            .expect("prune runs forget");
        for tag in [ARCHIVE_TAG, OFFLOAD_ARCHIVE_TAG, KEPT_BEFORE_RESTORE_TAG] {
            assert!(
                forget
                    .argv
                    .windows(2)
                    .any(|pair| pair == ["--keep-tag", tag]),
                "{tag} snapshots must survive rotation: {:?}",
                forget.argv
            );
        }
        assert!(
            forget
                .argv
                .windows(2)
                .any(|pair| pair == ["--group-by", "tags"]),
            "rotation must not split one journal's snapshots by machine name or path: {:?}",
            forget.argv
        );
    }

    #[test]
    fn repository_operations_wait_for_native_locks_within_existing_deadlines() {
        let journal = configured_journal();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(0, r#"{"message_type":"summary","snapshot_id":"snap"}"#),
                output(0, ""),
                output(0, ""),
                output(0, ""),
            ])),
            requests: RefCell::new(Vec::new()),
            after_unlock: RefCell::new(None),
        };
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        assert_eq!(
            prepare(journal.path(), &FixedClock)
                .unwrap()
                .execute(&services)
                .status,
            "ok"
        );
        assert_eq!(run_prune(journal.path(), &services).status, "ok");
        assert_eq!(
            run_verification(journal.path(), &services, &FixedClock).status,
            "ok"
        );
        let requests = runner.requests.borrow();
        assert_eq!(requests.len(), 5);
        let mut operations = Vec::new();
        for request in requests.iter() {
            let waits: Vec<_> = request
                .argv
                .windows(2)
                .filter(|args| args[0] == "--retry-lock")
                .collect();
            if request.argv.iter().any(|arg| arg == "unlock") {
                assert!(waits.is_empty());
                assert_eq!(
                    request.timeout,
                    Some(Duration::from_secs(UNLOCK_TIMEOUT_SECONDS))
                );
                continue;
            }
            assert_eq!(waits.len(), 1, "{:?}", request.argv);
            assert_eq!(waits[0][1], "30m");
            let (operation, timeout) = if request.argv.iter().any(|arg| arg == "forget") {
                ("prune", PRUNE_TIMEOUT_SECONDS)
            } else if request.argv.iter().any(|arg| arg == "check") {
                ("verify", VERIFY_TIMEOUT_SECONDS)
            } else {
                ("backup", INITIAL_BACKUP_TIMEOUT_SECONDS)
            };
            assert_eq!(request.timeout, Some(Duration::from_secs(timeout)));
            operations.push(operation);
        }
        assert_eq!(operations, ["backup", "prune", "verify"]);
        assert!(runner.outputs.borrow().is_empty());
    }

    #[test]
    fn excludes_are_exact_and_keep_durable_health() {
        assert!(!solstone_core_journal_io::copy_excludes::copy_excluded(
            "health/retention.log"
        ));
        assert!(!solstone_core_journal_io::copy_excludes::copy_excluded(
            "config/journal.json"
        ));
    }
    const EXPECTED_MCP_ENDPOINT_EXCLUDES: &[&str] = &[
        "mcp-endpoint/**/*.sock",
        "mcp-endpoint/**/*.lock",
        "mcp-endpoint/**/*.tmp",
        "mcp-endpoint/**/.tmp*",
        "mcp-endpoint/local-door-state.json",
        "mcp-endpoint/lan-door-state.json",
        "mcp-endpoint/byo-door-state.json",
        "mcp-endpoint/owner-state.json",
        "mcp-endpoint/owner-state.display.json",
        "mcp-endpoint/sme-account-replace.json",
    ];

    #[test]
    fn backup_excludes_endpoint_runtime_and_sign_in_material_by_resolved_path() {
        let journal = Path::new("/journal");
        let args = backup_args(journal);
        let root = crate::restic_filesystem_path(journal);
        let root = if cfg!(windows) {
            root.replace('\\', "/")
        } else {
            root
        };
        let endpoint = format!("{root}/mcp-endpoint");
        let sign_in = format!("{root}/config/*-sign-in.json*");
        assert!(
            !args
                .windows(2)
                .any(|pair| pair[0] == "--exclude"
                    && (pair[1] == endpoint || pair[1] == "mcp-endpoint")),
            "durable mcp-endpoint directory must not be blanket-excluded: {args:?}"
        );
        for pattern in EXPECTED_MCP_ENDPOINT_EXCLUDES {
            let expected = format!("{root}/{pattern}");
            assert!(
                args.windows(2)
                    .any(|pair| pair[0] == "--exclude" && pair[1] == expected),
                "missing {expected} in {args:?}"
            );
        }
        assert!(
            args.windows(2)
                .any(|pair| pair[0] == "--exclude" && pair[1] == sign_in),
            "{args:?}"
        );
    }
    #[test]
    fn verification_bucket_wraps_reference_weeks() {
        assert_eq!(verification_subset_for_week(1), "1/52");
        assert_eq!(verification_subset_for_week(52), "52/52");
        assert_eq!(verification_subset_for_week(53), "1/52");
    }
    #[test]
    fn daily_backup_learns_existing_offload_storage_only_until_it_succeeds() {
        let journal = configured_journal();
        std::fs::create_dir_all(journal.path().join("health/offload")).unwrap();
        for (read, known) in [
            (Some(output(1, "")), false),
            (
                Some(output(
                    0,
                    &serde_json::json!({"id":"a".repeat(64)}).to_string(),
                )),
                true,
            ),
            (None, true),
        ] {
            let mut outputs = VecDeque::from([
                output(0, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ]);
            outputs.extend(read);
            let runner = Script {
                outputs: RefCell::new(outputs),
                commands: RefCell::new(vec![]),
            };
            let result = run_backup(
                journal.path(),
                &services(&runner, &Http, &FixedClock, &Maintenance),
            );
            assert_eq!(result.status, "ok");
            assert!(runner.outputs.borrow().is_empty());
            assert_eq!(
                solstone_core_backup::observed_repository(journal.path()),
                known.then(|| "a".repeat(64))
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn linked_folders_are_named_when_chronicle_stops_backup_before_restic() {
        let journal = configured_journal();
        let root = journal.path();
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), root.join("chronicle")).unwrap();
        let runner = Script {
            outputs: RefCell::default(),
            commands: RefCell::default(),
        };
        let result = run_backup(root, &services(&runner, &Http, &FixedClock, &Maintenance));
        assert_eq!(result.status, "error");
        assert!(result.snapshot_id.is_none());
        assert!(runner.commands.borrow().is_empty());
        let attempt = &get_backup_config(root).unwrap()["last_backup"];
        assert_eq!(attempt["error_reason"], "linked_chronicle");
        assert!(attempt["snapshot_id"].is_null());
    }

    #[cfg(unix)]
    #[test]
    fn linked_folders_are_named_on_the_saved_copy() {
        use std::os::unix::fs::symlink;
        for (name, available) in [
            ("chronicle/20250101", true),
            ("chronicle/20250102", false),
            ("facets", true),
            ("facets", false),
        ] {
            let journal = configured_journal();
            let root = journal.path();
            let outside = tempfile::tempdir().unwrap();
            let link = root.join(name);
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            let target = outside.path().join("moved");
            if available {
                fs::create_dir(&target).unwrap();
            }
            symlink(&target, &link).unwrap();
            fs::write(root.join("AGENTS.md"), b"").unwrap();
            symlink("AGENTS.md", root.join("other-file")).unwrap();
            symlink("AGENTS.md", root.join("CLAUDE.md")).unwrap();
            symlink("missing", root.join("GEMINI.md")).unwrap();
            for expected in [json!([name]), Value::Null] {
                let runner = Script {
                    outputs: RefCell::new(VecDeque::from([
                        output(11, ""),
                        output(0, r#"{"message_type":"summary","snapshot_id":"snap"}"#),
                    ])),
                    commands: RefCell::new(vec![]),
                };
                let result = run_backup(root, &services(&runner, &Http, &FixedClock, &Maintenance));
                assert_eq!(result.status, "ok", "{result:?}");
                assert!(result.error_reason.is_none());
                let attempt = &get_backup_config(root).unwrap()["last_backup"];
                assert_eq!(attempt["snapshot_id"], "snap");
                assert_eq!(attempt["last_success"]["linked_folders"], expected);
                if link.is_symlink() {
                    fs::remove_file(&link).unwrap();
                }
            }
        }
    }

    #[test]
    fn backup_unlocks_unconditionally_then_records_snapshot_success() {
        let journal = configured_journal();
        reset_backup_path_resolution_attempts();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        let capability = prepare(journal.path(), &clock).expect("backup admits");
        assert!(matches!(&capability.mode, AdmittedBackupMode::Byo { .. }));
        let result = capability.execute(&services(&runner, &http, &clock, &maintenance));
        assert_eq!(result.status, "ok", "{result:?}");
        let commands = runner.commands.borrow();
        assert_eq!(commands[0][0], "unlock");
        assert_eq!(commands[1][0], "backup");
        assert!(
            commands[1]
                .windows(2)
                .any(|pair| pair[0] == "--exclude" && pair[1].ends_with("/**/.removing_*"))
        );
        assert!(
            commands[1]
                .windows(2)
                .any(|pair| pair[0] == "--exclude" && pair[1].ends_with("/health/sync"))
        );
        assert!(
            !commands[1]
                .windows(2)
                .any(|pair| pair == ["--exclude", "health"])
        );
        assert_one_resolution_attempt();
    }
    #[test]
    fn a_repository_without_its_backend_prefix_is_refused_before_restic_runs() {
        // restic would read the bare name as a folder in the journal, and every
        // run would then copy that folder into itself.
        let journal = configured_journal();
        let mut destination = solstone_core_backup::get_destination(journal.path())
            .unwrap()
            .unwrap();
        destination.repository = "solstone-backup".into();
        solstone_core_backup::set_destination(journal.path(), &destination).unwrap();
        reset_backup_path_resolution_attempts();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        let result = run_backup(
            journal.path(),
            &services(&runner, &http, &clock, &maintenance),
        );
        assert_eq!(result.status, "error");
        assert_eq!(
            result.error_reason.as_deref(),
            Some("repository_unsupported")
        );
        assert!(runner.commands.borrow().is_empty());
        let recorded = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(
            recorded["last_backup"]["error_reason"],
            "repository_unsupported"
        );
    }
    #[test]
    fn backup_argv_uses_one_resolved_path_for_source_and_endpoint_exclusion() {
        let journal = configured_journal();
        reset_backup_path_resolution_attempts();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;

        assert_eq!(
            run_backup(
                journal.path(),
                &services(&runner, &http, &clock, &maintenance)
            )
            .status,
            "ok"
        );

        let resolved = fs::canonicalize(journal.path()).expect("configured journal resolves");
        let commands = runner.commands.borrow();
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[0], ["unlock"]);
        assert_eq!(
            without_exclude_file(&commands[1]),
            json_backup_args(&resolved)
        );
        assert_eq!(commands[1][1], crate::restic_filesystem_path(&resolved));
        let resolved_root = {
            let root = crate::restic_filesystem_path(&resolved);
            if cfg!(windows) {
                root.replace('\\', "/")
            } else {
                root
            }
        };
        assert!(
            !commands[1].windows(2).any(|pair| pair[0] == "--exclude"
                && (pair[1] == format!("{resolved_root}/mcp-endpoint")
                    || pair[1] == "mcp-endpoint")),
            "mcp-endpoint must not be blanket-excluded"
        );
        for pattern in EXPECTED_MCP_ENDPOINT_EXCLUDES {
            let expected = format!("{resolved_root}/{pattern}");
            assert!(
                commands[1]
                    .windows(2)
                    .any(|pair| pair[0] == "--exclude" && pair[1] == expected),
                "missing resolved endpoint runtime exclude {expected}"
            );
        }
        assert!(
            commands[1].windows(2).any(|pair| pair[0] == "--exclude"
                && pair[1] == format!("{resolved_root}/config/*-sign-in.json*")),
            "missing resolved sign-in credential exclude"
        );
        assert_one_resolution_attempt();
    }

    #[cfg(unix)]
    #[test]
    fn backup_argv_keeps_a_symlink_operand_bound_to_its_original_resolution() {
        use std::os::unix::fs::symlink;

        let source = configured_journal();
        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let link = sandbox.path().join("journal-link");
        symlink(source.path(), &link).expect("journal link creates");
        let replacement = tempfile::tempdir().expect("replacement journal creates");
        let replacement_path = replacement.path().to_path_buf();
        let callback_link = link.clone();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        reset_backup_path_resolution_attempts();

        let result = run_with_backup_journal_resolved_hook(
            move || {
                fs::remove_file(&callback_link).expect("original journal link removes");
                symlink(&replacement_path, &callback_link).expect("journal link retargets");
            },
            || run_backup(&link, &services(&runner, &http, &clock, &maintenance)),
        );

        assert_eq!(result.status, "ok");
        let original = fs::canonicalize(source.path()).expect("source journal resolves");
        assert_eq!(
            without_exclude_file(&runner.commands.borrow()[1]),
            json_backup_args(&original)
        );
        assert_one_resolution_attempt();
    }

    #[cfg(unix)]
    #[test]
    fn backup_argv_keeps_a_relative_operand_bound_after_the_working_directory_changes() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let journal = sandbox.path().join("journal");
        fs::create_dir(&journal).expect("journal directory creates");
        configure_journal(&journal);
        let other = sandbox.path().join("other");
        fs::create_dir(&other).expect("other directory creates");
        let _directory = CurrentDirectoryGuard::change_to(sandbox.path());
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        reset_backup_path_resolution_attempts();

        let result = run_with_backup_journal_resolved_hook(
            move || {
                std::env::set_current_dir(&other).expect("working directory changes mid-run");
            },
            || {
                run_backup(
                    Path::new("journal"),
                    &services(&runner, &http, &clock, &maintenance),
                )
            },
        );

        assert_eq!(result.status, "ok");
        let resolved = fs::canonicalize(&journal).expect("journal resolves");
        assert_eq!(
            without_exclude_file(&runner.commands.borrow()[1]),
            json_backup_args(&resolved)
        );
        assert_one_resolution_attempt();
    }

    #[cfg(unix)]
    #[test]
    fn enabled_journal_path_resolution_failure_does_not_invoke_the_runner() {
        use std::os::unix::fs::symlink;

        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let link = sandbox.path().join("journal-link");
        symlink("missing-journal", &link).expect("dangling journal link creates");
        let clock = FixedClock;
        reset_backup_path_resolution_attempts();

        let result = prepare_error(prepare(&link, &clock));

        assert_eq!(result.status, "error");
        assert_eq!(
            result.error_reason.as_deref(),
            Some("journal_path_unresolved")
        );
        assert!(
            !sandbox.path().join("missing-journal").exists(),
            "a dangling journal path must not create its missing target"
        );
        assert_one_resolution_attempt();
    }

    #[test]
    fn disabled_backup_resolves_journal_before_skipping() {
        let journal = tempfile::tempdir().expect("test journal creates");
        let clock = FixedClock;
        reset_backup_path_resolution_attempts();

        let result = run_with_backup_journal_resolved_hook(
            || {},
            || prepare_error(prepare(journal.path(), &clock)),
        );

        assert_eq!(result.status, "skipped");
        assert_eq!(result.error_reason, None);
        assert_one_resolution_attempt();
    }

    #[test]
    fn unresolved_relative_and_absolute_journals_do_not_reach_runtime_dependencies() {
        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let _directory = CurrentDirectoryGuard::change_to(sandbox.path());
        let absolute_missing = sandbox.path().join("missing");
        let relative_missing = Path::new("missing-relative");
        let runner = PanicRunner;
        let http = PanicHttp;
        let clock = FixedClock;
        let maintenance = Maintenance;

        for journal in [&absolute_missing, relative_missing] {
            reset_backup_path_resolution_attempts();
            let result = run_backup(journal, &services(&runner, &http, &clock, &maintenance));
            assert_eq!(result.status, "error");
            assert_eq!(
                result.error_reason.as_deref(),
                Some("journal_path_unresolved")
            );
            assert_one_resolution_attempt();
            assert!(
                !absolute_missing.exists(),
                "an unresolved absolute journal must not gain config artifacts"
            );
        }
        assert!(
            !relative_missing.exists(),
            "an unresolved relative journal must not gain config artifacts"
        );
    }

    // Regression coverage for non-directory journal roots (regular file, FIFO, Unix
    // socket) lives in `tests/backup_runtime_process.rs` — binding a Unix socket trips
    // the routine unit harness's hard-boundary ("network") topology check, so that case
    // runs in the crate's `test-hooks`-gated integration harness instead.

    #[test]
    fn admission_skip_boundaries_do_not_reach_runtime_dependencies() {
        let mut missing_daily = valid_backup_section(valid_destination());
        missing_daily
            .as_object_mut()
            .expect("backup object")
            .remove("daily_key");
        let mut missing_recovery = valid_backup_section(valid_destination());
        missing_recovery
            .as_object_mut()
            .expect("backup object")
            .remove("recovery_key");
        let mut missing_binding = valid_backup_section(valid_destination());
        missing_binding["mode"] = Value::String("operated".into());
        let mut missing_destination = valid_backup_section(valid_destination());
        missing_destination
            .as_object_mut()
            .expect("backup object")
            .remove("destination");
        let mut missing_repository = valid_backup_section(valid_destination());
        missing_repository["destination"]
            .as_object_mut()
            .expect("destination object")
            .remove("repository");
        let mut missing_backend = valid_backup_section(valid_destination());
        missing_backend["destination"]
            .as_object_mut()
            .expect("destination object")
            .remove("backend");
        let cases = vec![
            ("disabled", serde_json::json!({"enabled": false})),
            ("missing_daily_key", missing_daily),
            ("missing_recovery_key", missing_recovery),
            ("missing_operated_binding", missing_binding),
            ("missing_destination", missing_destination),
            ("missing_repository", missing_repository),
            ("missing_backend", missing_backend),
            (
                "non_object_destination",
                valid_backup_section(Value::String("no".into())),
            ),
            (
                "non_string_repository",
                valid_backup_section(serde_json::json!({
                    "repository": 7,
                    "backend": "s3",
                    "credentials": {},
                })),
            ),
            (
                "non_string_backend",
                valid_backup_section(serde_json::json!({
                    "repository": "repo",
                    "backend": 7,
                    "credentials": {},
                })),
            ),
            (
                "null_credentials",
                valid_backup_section(serde_json::json!({
                    "repository": "repo",
                    "backend": "s3",
                    "credentials": null,
                })),
            ),
            (
                "scalar_credentials",
                valid_backup_section(serde_json::json!({
                    "repository": "repo",
                    "backend": "s3",
                    "credentials": "oops",
                })),
            ),
        ];

        for (name, backup) in cases {
            let journal = tempfile::tempdir().expect("test journal creates");
            write_backup_section(journal.path(), backup);
            let clock = FixedClock;
            reset_backup_path_resolution_attempts();

            let result = prepare_error(prepare(journal.path(), &clock));

            assert_eq!(result.status, "skipped", "{name}");
            assert_eq!(result.error_reason, None, "{name}");
            assert_one_resolution_attempt();
        }
    }

    #[test]
    fn a_paused_backup_skips_every_destination_routine_before_any_tool() {
        let journal = tempfile::tempdir().expect("test journal creates");
        let mut backup = valid_backup_section(valid_destination());
        backup["paused_at"] = json!(1_769_990_400);
        write_backup_section(journal.path(), backup);
        let clock = FixedClock;

        let result = prepare_error(prepare(journal.path(), &clock));
        assert_eq!(result.status, "skipped");
        assert_eq!(result.detail.as_deref(), Some("paused"));

        let maintenance = Maintenance;
        let services = services(&PanicRunner, &PanicHttp, &clock, &maintenance);
        assert_eq!(run_prune(journal.path(), &services).status, "skipped");
        assert_eq!(
            run_verification(journal.path(), &services, &clock).status,
            "skipped"
        );
        assert!(backup_paused(journal.path()));
        // Nothing was recorded: a pause is not a failed or skipped attempt.
        let config = get_backup_config(journal.path()).unwrap();
        for key in ["last_backup", "last_prune", "last_verification"] {
            assert!(
                config[key].get("status").is_none_or(Value::is_null),
                "{key}"
            );
        }
    }

    #[test]
    fn omitted_byo_credentials_are_admitted_then_fail_without_runner() {
        let journal = tempfile::tempdir().expect("test journal creates");
        write_backup_section(
            journal.path(),
            valid_backup_section(serde_json::json!({
                "repository": "s3:repo",
                "backend": "s3",
            })),
        );
        let runner = PanicRunner;
        let http = PanicHttp;
        let clock = FixedClock;
        let maintenance = Maintenance;
        reset_backup_path_resolution_attempts();

        let capability = prepare(journal.path(), &clock).expect("BYO admits");
        assert!(matches!(&capability.mode, AdmittedBackupMode::Byo { .. }));
        let result = capability.execute(&services(&runner, &http, &clock, &maintenance));

        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("failed"));
        assert_one_resolution_attempt();
        assert_eq!(
            solstone_core_backup::get_backup_config(journal.path()).expect("state reads")["last_backup"]
                ["error_reason"],
            "failed"
        );
    }

    #[test]
    fn empty_string_byo_credentials_are_admitted_then_reach_the_runner() {
        let journal = tempfile::tempdir().expect("test journal creates");
        write_backup_section(
            journal.path(),
            valid_backup_section(serde_json::json!({
                "repository": "s3:repo",
                "backend": "s3",
                "credentials": {"access_key_id": "", "secret_access_key": ""},
            })),
        );
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([output(11, ""), output(1, "")])),
            commands: RefCell::new(vec![]),
        };
        let http = PanicHttp;
        let clock = FixedClock;
        let maintenance = Maintenance;
        reset_backup_path_resolution_attempts();

        let capability = prepare(journal.path(), &clock).expect("blank credentials admit");
        assert!(matches!(&capability.mode, AdmittedBackupMode::Byo { .. }));
        let result = capability.execute(&services(&runner, &http, &clock, &maintenance));

        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("failed"));
        assert_eq!(runner.commands.borrow().len(), 2);
        assert_eq!(runner.commands.borrow()[1][0], "backup");
        assert_one_resolution_attempt();
    }

    #[test]
    fn corrupt_or_unreadable_config_says_so_without_runner() {
        let journal = tempfile::tempdir().expect("test journal creates");
        let config = journal.path().join("config/journal.json");
        fs::create_dir_all(config.parent().expect("config parent")).expect("config parent creates");
        fs::write(&config, b"{not json").expect("corrupt config writes");
        let before_bytes = fs::read(&config).expect("config reads");
        let before_metadata = fs::metadata(&config).expect("metadata reads");
        let clock = FixedClock;
        reset_backup_path_resolution_attempts();

        let result = prepare_error(prepare(journal.path(), &clock));

        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("failed"));
        assert_eq!(
            result.error_text.as_deref(),
            Some("the settings file isn't valid")
        );
        assert_one_resolution_attempt();
        assert_eq!(fs::read(&config).expect("config rereads"), before_bytes);
        let after_metadata = fs::metadata(&config).expect("metadata rereads");
        assert_eq!(after_metadata.len(), before_metadata.len());
        assert_eq!(
            after_metadata.permissions().readonly(),
            before_metadata.permissions().readonly()
        );

        let unreadable = tempfile::tempdir().expect("unreadable journal creates");
        fs::create_dir_all(unreadable.path().join("config/journal.json"))
            .expect("config path directory creates");
        reset_backup_path_resolution_attempts();
        let result = prepare_error(prepare(unreadable.path(), &clock));
        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("failed"));
        let said = result.error_text.expect("what went wrong");
        assert!(
            said.starts_with("the settings file wasn't read: "),
            "{said}"
        );
        assert_one_resolution_attempt();
    }

    #[test]
    fn malformed_keys_say_so_and_record_at_the_resolved_journal() {
        let cases = [
            (
                "daily_type",
                Value::Number(7.into()),
                Value::String(
                    "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ".into(),
                ),
            ),
            (
                "recovery_type",
                Value::String("daily".into()),
                Value::Number(7.into()),
            ),
            (
                "recovery_short",
                Value::String("daily".into()),
                Value::String("short".into()),
            ),
            (
                "recovery_invalid_character",
                Value::String("daily".into()),
                Value::String("!".repeat(64)),
            ),
        ];
        for (name, daily_key, recovery_key) in cases {
            let journal = tempfile::tempdir().expect("test journal creates");
            let mut backup = valid_backup_section(valid_destination());
            backup["daily_key"] = daily_key;
            backup["recovery_key"] = recovery_key;
            write_backup_section(journal.path(), backup);
            let clock = FixedClock;
            reset_backup_path_resolution_attempts();

            let result = prepare_error(prepare(journal.path(), &clock));

            assert_eq!(result.status, "error", "{name}");
            assert_eq!(result.error_reason.as_deref(), Some("failed"), "{name}");
            assert_eq!(
                result.error_text.as_deref(),
                Some("the backup's keys in the settings file aren't usable"),
                "{name}"
            );
            assert_one_resolution_attempt();
            assert_eq!(
                solstone_core_backup::get_backup_config(journal.path()).expect("state reads")["last_backup"]
                    ["error_reason"],
                "failed",
                "{name}"
            );
        }
    }

    #[test]
    fn valid_operated_backup_reaches_broker_and_runner() {
        let journal = tempfile::tempdir().expect("test journal creates");
        let mut backup = valid_backup_section(valid_destination());
        backup["mode"] = Value::String("operated".into());
        write_backup_section(journal.path(), backup);
        solstone_core_backup::save_hosted_binding(
            journal.path(),
            &hosted_binding("https://broker"),
        )
        .expect("binding writes");
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            commands: RefCell::new(vec![]),
        };
        let http = ScriptedHttp {
            responses: RefCell::new(VecDeque::from([Ok(credentials_response())])),
            requests: RefCell::new(vec![]),
        };
        let clock = FixedClock;
        let maintenance = Maintenance;
        let mut services = services(&runner, &http, &clock, &maintenance);
        services.rclone_path = Some(Path::new("/fixture/bin/rclone"));
        reset_backup_path_resolution_attempts();

        let capability = prepare(journal.path(), &clock).expect("operated backup admits");
        assert!(matches!(
            &capability.mode,
            AdmittedBackupMode::Operated { .. }
        ));
        let result = capability.execute(&services);

        assert_eq!(result.status, "ok");
        assert_eq!(http.requests.borrow().len(), 1);
        assert_eq!(runner.commands.borrow()[1][0], "-o");
        assert_one_resolution_attempt();
    }

    #[test]
    fn scheduled_run_on_a_superseded_binding_clears_local_state_instead_of_retrying() {
        for bound in [false, true] {
            check_superseded_custody(bound);
        }
    }
    fn check_superseded_custody(bound: bool) {
        let journal = tempfile::tempdir().expect("test journal creates");
        let mut backup = valid_backup_section(valid_destination());
        backup["mode"] = Value::String("operated".into());
        backup["confirmed_recovery_key"] = Value::Bool(true);
        let key = backup["recovery_key"].clone();
        if bound {
            let live = journal.path().join("pds/live");
            std::fs::create_dir_all(&live).unwrap();
            std::fs::write(
                live.join("control.json"),
                br#"{"recovery":"did:key:synthetic"}"#,
            )
            .unwrap();
        }
        write_backup_section(journal.path(), backup);
        solstone_core_backup::save_hosted_binding(
            journal.path(),
            &hosted_binding("https://broker"),
        )
        .expect("binding writes");
        // The scheduled run must never touch restic once the broker has
        // refused the mint -- a superseded binding can never produce
        // credentials to back up with.
        let runner = PanicRunner;
        let http = ScriptedHttp {
            responses: RefCell::new(VecDeque::from([Ok(HttpResponse {
                status: 401,
                headers: vec![],
                body: br#"{"error":"binding_superseded"}"#.to_vec(),
            })])),
            requests: RefCell::new(vec![]),
        };
        let clock = FixedClock;
        let maintenance = Maintenance;
        let mut mint_services = services(&runner, &http, &clock, &maintenance);
        mint_services.rclone_path = Some(Path::new("/fixture/bin/rclone"));
        reset_backup_path_resolution_attempts();

        let result = prepare(journal.path(), &clock)
            .expect("operated backup admits")
            .execute(&mint_services);

        assert_eq!(result.status, "cleared_superseded");
        assert_eq!(result.error_reason.as_deref(), Some("binding_superseded"));
        assert_eq!(http.requests.borrow().len(), 1);
        assert!(
            solstone_core_backup::load_hosted_binding(journal.path()).is_none(),
            "the superseded binding must be deleted, not just reported"
        );
        let config = solstone_core_backup::get_backup_config(journal.path()).expect("config reads");
        assert_eq!(config["recovery_key"], key);
        assert_eq!(config["confirmed_recovery_key"], true);
        assert!(config["daily_key"].is_null());
        assert_eq!(
            config["enabled"],
            Value::Bool(false),
            "local backup settings must be cleared to their defaults, matching an explicit teardown"
        );
        assert_eq!(
            config["last_backup"]["status"],
            Value::String("cleared_superseded".into())
        );

        // A second scheduled run against the now-cleared config finds
        // nothing configured and skips -- it never asks the broker again.
        let quiet_runner = PanicRunner;
        let quiet_http = ScriptedHttp {
            responses: RefCell::new(VecDeque::new()),
            requests: RefCell::new(vec![]),
        };
        let quiet_services = services(&quiet_runner, &quiet_http, &clock, &maintenance);
        let second_result = run_backup(journal.path(), &quiet_services);
        assert_eq!(second_result.status, "skipped");
        assert_eq!(quiet_http.requests.borrow().len(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn admitted_operated_run_stays_bound_to_original_alias_after_retargets() {
        use std::os::unix::fs::symlink;

        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        let source = tempfile::tempdir().expect("source journal creates");
        let mut source_backup = valid_backup_section(valid_destination());
        source_backup["mode"] = Value::String("operated".into());
        source_backup["last_backup"] = serde_json::json!({"status": "ok", "snapshot_id": "old"});
        write_backup_section(source.path(), source_backup);
        solstone_core_backup::save_hosted_binding(
            source.path(),
            &hosted_binding("https://source-broker"),
        )
        .expect("source binding writes");
        let replacement = tempfile::tempdir().expect("replacement journal creates");
        write_backup_section(replacement.path(), serde_json::json!({"enabled": false}));
        let later = tempfile::tempdir().expect("later journal creates");
        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let alias = sandbox.path().join("journal");
        symlink(source.path(), &alias).expect("alias creates");
        let replacement_path = replacement.path().to_path_buf();
        let later_path = later.path().to_path_buf();
        let hook_alias = alias.clone();
        let after_unlock_alias = alias.clone();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            requests: RefCell::new(vec![]),
            after_unlock: RefCell::new(Some(Box::new(move || {
                fs::remove_file(&after_unlock_alias).expect("retargeted alias removes");
                symlink(&later_path, &after_unlock_alias).expect("later alias creates");
                std::env::set_current_dir("/").expect("working directory changes");
            }))),
        };
        let http = ScriptedHttp {
            responses: RefCell::new(VecDeque::from([Ok(credentials_response())])),
            requests: RefCell::new(vec![]),
        };
        let clock = FixedClock;
        let maintenance = Maintenance;
        let mut services = services(&runner, &http, &clock, &maintenance);
        services.rclone_path = Some(Path::new("/fixture/bin/rclone"));
        let _directory = CurrentDirectoryGuard::change_to(sandbox.path());
        reset_backup_path_resolution_attempts();

        let result = run_with_backup_journal_resolved_hook(
            move || {
                fs::remove_file(&hook_alias).expect("source alias removes");
                symlink(&replacement_path, &hook_alias).expect("replacement alias creates");
            },
            || {
                prepare(Path::new("journal"), &clock)
                    .expect("operated backup admits")
                    .execute(&services)
            },
        );

        assert_eq!(result.status, "ok");
        let source_path = fs::canonicalize(source.path()).expect("source resolves");
        let requests = runner.requests.borrow();
        assert_eq!(requests.len(), 2);
        let backup_index = requests[1]
            .argv
            .iter()
            .position(|argument| argument == "backup")
            .expect("backup argument present");
        assert_eq!(
            without_exclude_file(&requests[1].argv[backup_index..]),
            json_backup_args(&source_path)
        );
        assert_eq!(
            requests[1].timeout,
            Some(Duration::from_secs(BACKUP_TIMEOUT_SECONDS))
        );
        assert_eq!(
            requests[1].env.get("RCLONE_CONFIG_SPB_ACCESS_KEY_ID"),
            Some(&"access".to_owned())
        );
        assert_eq!(
            http.requests.borrow()[0].url,
            "https://source-broker/backup/credentials"
        );
        assert_eq!(
            solstone_core_backup::get_backup_config(source.path()).expect("source state reads")["last_backup"]
                ["snapshot_id"],
            "snap"
        );
        let replacement_raw: Value = serde_json::from_slice(
            &fs::read(replacement.path().join("config/journal.json"))
                .expect("replacement config reads"),
        )
        .expect("replacement config parses");
        assert!(replacement_raw["backup"].get("last_backup").is_none());
        assert_one_resolution_attempt();
    }

    #[cfg(unix)]
    #[test]
    fn operated_credential_failure_after_alias_retarget_records_only_original_journal() {
        use std::os::unix::fs::symlink;

        let source = tempfile::tempdir().expect("source journal creates");
        let mut source_backup = valid_backup_section(valid_destination());
        source_backup["mode"] = Value::String("operated".into());
        write_backup_section(source.path(), source_backup);
        solstone_core_backup::save_hosted_binding(
            source.path(),
            &hosted_binding("https://source-broker"),
        )
        .expect("source binding writes");
        let replacement = tempfile::tempdir().expect("replacement journal creates");
        write_backup_section(replacement.path(), serde_json::json!({"enabled": false}));
        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let alias = sandbox.path().join("journal");
        symlink(source.path(), &alias).expect("alias creates");
        let replacement_path = replacement.path().to_path_buf();
        let hook_alias = alias.clone();
        let runner = PanicRunner;
        let http = ScriptedHttp {
            responses: RefCell::new(VecDeque::from([Err(HttpError::Unreachable)])),
            requests: RefCell::new(vec![]),
        };
        let clock = FixedClock;
        let maintenance = Maintenance;
        let mut services = services(&runner, &http, &clock, &maintenance);
        services.rclone_path = Some(Path::new("/fixture/bin/rclone"));
        reset_backup_path_resolution_attempts();

        let result = run_with_backup_journal_resolved_hook(
            move || {
                fs::remove_file(&hook_alias).expect("source alias removes");
                symlink(&replacement_path, &hook_alias).expect("replacement alias creates");
            },
            || {
                prepare(&alias, &clock)
                    .expect("operated backup admits")
                    .execute(&services)
            },
        );

        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("broker_unreachable"));
        assert_eq!(
            http.requests.borrow()[0].url,
            "https://source-broker/backup/credentials"
        );
        assert_eq!(
            solstone_core_backup::get_backup_config(source.path()).expect("source state reads")["last_backup"]
                ["error_reason"],
            "broker_unreachable"
        );
        let replacement_raw: Value = serde_json::from_slice(
            &fs::read(replacement.path().join("config/journal.json"))
                .expect("replacement config reads"),
        )
        .expect("replacement config parses");
        assert!(replacement_raw["backup"].get("last_backup").is_none());
        assert_one_resolution_attempt();
    }

    #[cfg(unix)]
    #[test]
    fn runner_failure_after_alias_retarget_records_only_original_journal() {
        use std::os::unix::fs::symlink;

        let source = configured_journal();
        let replacement = tempfile::tempdir().expect("replacement journal creates");
        write_backup_section(replacement.path(), serde_json::json!({"enabled": false}));
        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let alias = sandbox.path().join("journal");
        symlink(source.path(), &alias).expect("alias creates");
        let replacement_path = replacement.path().to_path_buf();
        let hook_alias = alias.clone();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([output(11, ""), output(1, "")])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        reset_backup_path_resolution_attempts();

        let result = run_with_backup_journal_resolved_hook(
            move || {
                fs::remove_file(&hook_alias).expect("source alias removes");
                symlink(&replacement_path, &hook_alias).expect("replacement alias creates");
            },
            || run_backup(&alias, &services(&runner, &http, &clock, &maintenance)),
        );

        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("failed"));
        let source_path = fs::canonicalize(source.path()).expect("source resolves");
        assert_eq!(
            without_exclude_file(&runner.commands.borrow()[1]),
            json_backup_args(&source_path)
        );
        assert_eq!(
            solstone_core_backup::get_backup_config(source.path()).expect("source state reads")["last_backup"]
                ["error_reason"],
            "failed"
        );
        let replacement_raw: Value = serde_json::from_slice(
            &fs::read(replacement.path().join("config/journal.json"))
                .expect("replacement config reads"),
        )
        .expect("replacement config parses");
        assert!(replacement_raw["backup"].get("last_backup").is_none());
        assert_one_resolution_attempt();
    }

    #[test]
    fn dropping_admitted_capability_does_not_mutate_or_reresolve() {
        let journal = configured_journal();
        let config = journal.path().join("config/journal.json");
        let before = fs::read(&config).expect("config reads");
        let clock = FixedClock;
        reset_backup_path_resolution_attempts();

        let capability = prepare(journal.path(), &clock).expect("backup admits");
        assert_one_resolution_attempt();
        drop(capability);

        assert_eq!(fs::read(&config).expect("config rereads"), before);
        assert_one_resolution_attempt();
    }

    #[cfg(unix)]
    #[test]
    fn capability_tool_error_records_at_original_alias_without_reresolution() {
        use std::os::unix::fs::symlink;

        let _lock = CURRENT_DIRECTORY
            .lock()
            .expect("working directory lock holds");
        let source = configured_journal();
        let replacement = tempfile::tempdir().expect("replacement journal creates");
        write_backup_section(replacement.path(), serde_json::json!({"enabled": false}));
        let sandbox = tempfile::tempdir().expect("test sandbox creates");
        let alias = sandbox.path().join("journal");
        symlink(source.path(), &alias).expect("alias creates");
        let replacement_path = replacement.path().to_path_buf();
        let hook_alias = alias.clone();
        let clock = FixedClock;
        let _directory = CurrentDirectoryGuard::change_to(sandbox.path());
        reset_backup_path_resolution_attempts();

        let capability = run_with_backup_journal_resolved_hook(
            move || {
                fs::remove_file(&hook_alias).expect("source alias removes");
                symlink(&replacement_path, &hook_alias).expect("replacement alias creates");
            },
            || prepare(Path::new("journal"), &clock).expect("backup admits"),
        );
        std::env::set_current_dir("/").expect("working directory changes after admission");
        let replacement_before = fs::read(replacement.path().join("config/journal.json"))
            .expect("replacement config reads");
        let result = capability.record_tool_error(
            &clock,
            ClosedToolError::ResticUnavailable {
                detail: "missing".into(),
                guidance: solstone_core_installed_payload::guidance::MANIFEST_MISSING.into(),
            },
        );

        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("restic_unavailable"));
        assert_eq!(result.detail.as_deref(), Some("missing"));
        assert_eq!(
            solstone_core_backup::get_backup_config(source.path()).expect("source state reads")["last_backup"]
                ["error_reason"],
            "restic_unavailable"
        );
        assert_eq!(
            solstone_core_backup::get_backup_config(source.path()).expect("source state reads")["last_backup"]
                ["detail"],
            "missing"
        );
        assert_eq!(
            fs::read(replacement.path().join("config/journal.json"))
                .expect("replacement config rereads"),
            replacement_before
        );
        assert_one_resolution_attempt();
    }

    #[test]
    fn record_backup_without_failure_hook_records_normally() {
        let journal = configured_journal();
        let clock = FixedClock;
        let result = BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some("restic_unavailable".into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        };

        record_backup(journal.path(), &clock, &result, None);

        let config =
            solstone_core_backup::get_backup_config(journal.path()).expect("backup config reads");
        assert_eq!(config["last_backup"]["status"], "error");
        assert_eq!(config["last_backup"]["error_reason"], "restic_unavailable");
    }

    #[test]
    fn backup_record_failure_hook_rejects_wrong_target_and_normal_recording_recovers() {
        let expected = configured_journal();
        let actual = configured_journal();
        let clock = FixedClock;
        let result = BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some("restic_unavailable".into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        };
        arm_backup_record_failure_hook(expected.path().to_path_buf());

        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            record_backup(actual.path(), &clock, &result, None);
        }))
        .expect_err("wrong record target rejects");
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .expect("panic message is text");
        assert!(message.contains("backup record failure hook target mismatch"));
        assert!(message.contains(&expected.path().display().to_string()));
        assert!(message.contains(&actual.path().display().to_string()));

        clear_backup_record_failure_hook();
        record_backup(actual.path(), &clock, &result, None);
        let config =
            solstone_core_backup::get_backup_config(actual.path()).expect("backup config reads");
        assert_eq!(config["last_backup"]["status"], "error");
    }

    #[cfg(feature = "test-hooks")]
    #[test]
    fn backup_record_failure_hook_is_one_shot_and_resettable() {
        let journal = configured_journal();
        let clock = FixedClock;
        let result = BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: Some("restic_unavailable".into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        };
        reset_backup_record_failure_hook();
        install_backup_record_failure_hook(journal.path().to_path_buf());

        record_backup(journal.path(), &clock, &result, None);

        assert!(!backup_record_failure_hook_armed());
        assert_eq!(
            backup_record_failure_hook_consumed_target().as_deref(),
            Some(journal.path())
        );
        record_backup(journal.path(), &clock, &result, None);
        let config =
            solstone_core_backup::get_backup_config(journal.path()).expect("backup config reads");
        assert_eq!(config["last_backup"]["status"], "error");

        install_backup_record_failure_hook(journal.path().to_path_buf());
        assert!(backup_record_failure_hook_armed());
        reset_backup_record_failure_hook();
        assert!(!backup_record_failure_hook_armed());
        assert_eq!(backup_record_failure_hook_consumed_target(), None);
    }

    #[cfg(unix)]
    #[test]
    fn record_tool_error_preserves_result_when_recording_fails() {
        use std::os::unix::fs::symlink;

        let journal = configured_journal();
        let config = journal.path().join("config/journal.json");
        let before = fs::read(&config).expect("config reads");
        let sentinel = journal.path().join("sentinel");
        fs::write(&sentinel, b"sentinel").expect("sentinel writes");
        let clock = FixedClock;
        reset_backup_path_resolution_attempts();
        let capability = prepare(journal.path(), &clock).expect("backup admits");
        let lock = journal.path().join("config/journal.json.lock");
        fs::remove_file(&lock).expect("admission lock releases");
        symlink(&sentinel, &lock).expect("lock sentinel links");

        let result = capability.record_tool_error(
            &clock,
            ClosedToolError::ResticUnavailable {
                detail: "missing".into(),
                guidance: solstone_core_installed_payload::guidance::MANIFEST_MISSING.into(),
            },
        );

        assert_eq!(result.status, "error");
        assert_eq!(result.snapshot_id, None);
        assert_eq!(result.error_reason.as_deref(), Some("restic_unavailable"));
        assert_eq!(fs::read(&config).expect("config rereads"), before);
        assert_one_resolution_attempt();
    }

    #[test]
    fn insufficient_or_unsupported_byo_destination_fails_without_restic() {
        let cases = [
            (
                "insufficient",
                serde_json::json!({
                    "repository": "s3:repo",
                    "backend": "s3",
                    "credentials": {"access_key_id": "access"},
                }),
            ),
            (
                "empty",
                serde_json::json!({
                    "repository": "s3:repo",
                    "backend": "s3",
                    "credentials": {},
                }),
            ),
            (
                "unsupported",
                serde_json::json!({
                    "repository": "wat:repo",
                    "backend": "wat",
                    "credentials": {},
                }),
            ),
        ];
        for (name, destination) in cases {
            let journal = tempfile::tempdir().expect("test journal creates");
            write_backup_section(journal.path(), valid_backup_section(destination));
            let runner = PanicRunner;
            let http = PanicHttp;
            let clock = FixedClock;
            let maintenance = Maintenance;
            reset_backup_path_resolution_attempts();

            let capability = prepare(journal.path(), &clock).expect("BYO admits");
            assert!(matches!(&capability.mode, AdmittedBackupMode::Byo { .. }));
            let result = capability.execute(&services(&runner, &http, &clock, &maintenance));

            assert_eq!(result.status, "error", "{name}");
            assert_eq!(result.error_reason.as_deref(), Some("failed"), "{name}");
            assert_one_resolution_attempt();
        }
    }

    #[test]
    fn admitted_backup_uses_one_snapshot_until_a_fresh_run() {
        let journal = tempfile::tempdir().expect("test journal creates");
        let config = journal.path().join("config/journal.json");
        fs::create_dir_all(config.parent().expect("config parent")).expect("config parent creates");
        fs::write(
            &config,
            serde_json::to_vec(&serde_json::json!({
                "outside": {"keep": true},
                "backup": valid_backup_section(valid_destination()),
            }))
            .expect("config encodes"),
        )
        .expect("config writes");
        solstone_core_backup::save_hosted_binding(
            journal.path(),
            &hosted_binding("https://before"),
        )
        .expect("initial binding writes");
        let journal_path = journal.path().to_path_buf();
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            requests: RefCell::new(vec![]),
            after_unlock: RefCell::new(Some(Box::new(move || {
                let mut replacement = valid_backup_section(serde_json::json!({
                    "repository": "b2:repo",
                    "backend": "b2",
                    "credentials": {"account_id": "next", "account_key": "next"},
                }));
                replacement["enabled"] = Value::Bool(false);
                replacement["mode"] = Value::String("operated".into());
                replacement["daily_key"] = Value::String("next-daily".into());
                replacement["recovery_key"] = Value::String(
                    "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ".into(),
                );
                replacement["last_backup"] = serde_json::json!({
                    "status": "ok",
                    "snapshot_id": "next",
                });
                let config = journal_path.join("config/journal.json");
                fs::write(
                    config,
                    serde_json::to_vec(&serde_json::json!({
                        "outside": {"keep": true},
                        "backup": replacement,
                    }))
                    .expect("replacement config encodes"),
                )
                .expect("replacement config writes");
                solstone_core_backup::save_hosted_binding(
                    &journal_path,
                    &hosted_binding("https://after"),
                )
                .expect("replacement binding writes");
            }))),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        reset_backup_path_resolution_attempts();

        let result = run_backup(
            journal.path(),
            &services(&runner, &http, &clock, &maintenance),
        );

        assert_eq!(result.status, "ok");
        assert_eq!(
            runner.requests.borrow()[1].timeout,
            Some(Duration::from_secs(INITIAL_BACKUP_TIMEOUT_SECONDS))
        );
        let raw: Value = serde_json::from_slice(&fs::read(&config).expect("config reads"))
            .expect("config parses");
        assert_eq!(raw["outside"]["keep"], true);
        assert_eq!(raw["backup"]["enabled"], false);
        assert_eq!(raw["backup"]["last_backup"]["snapshot_id"], "snap");
        assert_one_resolution_attempt();

        let fresh_runner = PanicRunner;
        let fresh_http = PanicHttp;
        reset_backup_path_resolution_attempts();
        let fresh = run_backup(
            journal.path(),
            &services(&fresh_runner, &fresh_http, &clock, &maintenance),
        );
        assert_eq!(fresh.status, "skipped");
        assert_one_resolution_attempt();
    }

    #[test]
    fn backup_records_with_the_clock_value_at_consumption_time() {
        let journal = configured_journal();
        let clock_value = Rc::new(Cell::new(50));
        let callback_clock = Rc::clone(&clock_value);
        let runner = ObservedScript {
            outputs: RefCell::new(VecDeque::from([
                output(11, ""),
                output(0, "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}"),
            ])),
            requests: RefCell::new(vec![]),
            after_unlock: RefCell::new(Some(Box::new(move || callback_clock.set(99)))),
        };
        let http = Http;
        let clock = MutableClock(clock_value);
        let maintenance = Maintenance;
        reset_backup_path_resolution_attempts();

        let result = run_backup(
            journal.path(),
            &services(&runner, &http, &clock, &maintenance),
        );

        assert_eq!(result.status, "ok");
        assert_eq!(
            solstone_core_backup::get_backup_config(journal.path()).expect("state reads")["last_backup"]
                ["time"],
            99
        );
        assert_one_resolution_attempt();
    }

    #[cfg(unix)]
    #[test]
    fn record_uses_consumption_time_and_lock_failures_preserve_runner_results() {
        use std::os::unix::fs::symlink;

        for (returncode, stdout, status, reason) in [
            (
                0,
                "{\"message_type\":\"summary\",\"snapshot_id\":\"snap\"}",
                "ok",
                None,
            ),
            (1, "", "error", Some("failed")),
        ] {
            let journal = tempfile::tempdir().expect("test journal creates");
            let config = journal.path().join("config/journal.json");
            fs::create_dir_all(config.parent().expect("config parent"))
                .expect("config parent creates");
            fs::write(
                &config,
                serde_json::to_vec(&serde_json::json!({
                    "outside": "keep",
                    "backup": valid_backup_section(valid_destination()),
                }))
                .expect("config encodes"),
            )
            .expect("config writes");
            let before = fs::read(&config).expect("config reads");
            let clock_value = Rc::new(Cell::new(50));
            let callback_clock = Rc::clone(&clock_value);
            let lock = journal.path().join("config/journal.json.lock");
            let sentinel = journal.path().join("sentinel");
            fs::write(&sentinel, b"sentinel").expect("sentinel writes");
            let runner = ObservedScript {
                outputs: RefCell::new(VecDeque::from([output(11, ""), output(returncode, stdout)])),
                requests: RefCell::new(vec![]),
                after_unlock: RefCell::new(Some(Box::new(move || {
                    callback_clock.set(99);
                    symlink(&sentinel, &lock).expect("lock sentinel links");
                }))),
            };
            let http = Http;
            let clock = MutableClock(clock_value);
            let maintenance = Maintenance;
            reset_backup_path_resolution_attempts();

            let result = run_backup(
                journal.path(),
                &services(&runner, &http, &clock, &maintenance),
            );

            assert_eq!(result.status, status);
            assert_eq!(result.error_reason.as_deref(), reason);
            assert_eq!(clock.0.get(), 99);
            assert_eq!(fs::read(&config).expect("config rereads"), before);
            assert_eq!(
                serde_json::from_slice::<Value>(&fs::read(&config).expect("config rereads"))
                    .expect("config parses")["outside"],
                "keep"
            );
            assert_eq!(runner.requests.borrow().len(), 2);
            assert_one_resolution_attempt();
        }
    }
    #[test]
    fn absent_restic_path_records_existing_unavailable_reason_without_runner_call() {
        let journal = configured_journal();
        reset_backup_path_resolution_attempts();
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        let mut services = services(&runner, &http, &clock, &maintenance);
        services.restic = None;

        let result = run_backup(journal.path(), &services);

        assert_eq!(result.status, "error");
        assert_eq!(result.error_reason.as_deref(), Some("restic_unavailable"));
        assert!(runner.commands.borrow().is_empty());
        assert_one_resolution_attempt();
    }
    #[test]
    fn the_weekly_check_calls_only_proved_damage_damage() {
        let damage = include_str!("../fixtures/restic-check/flipped-data.txt");
        let outage = include_str!("../fixtures/restic-check/outage-mid-check.txt");
        for (returncode, stderr, reason) in [
            (1, damage, "integrity_failed"),
            // The storage went away for good after the damage was found.
            (130, damage, "integrity_failed"),
            // Its time ran out.
            (124, damage, "integrity_failed"),
            (124, outage, "timeout"),
            (1, outage, "failed"),
            (1, "", "failed"),
            (3, "", "failed"),
            (10, "", "repo_missing"),
            (11, "", "locked"),
            (12, "", "auth_failed"),
        ] {
            let journal = configured_journal();
            let mut check = output(returncode, "");
            check.stderr = stderr.as_bytes().to_vec();
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([check])),
                commands: RefCell::new(vec![]),
            };
            let (http, clock, maintenance) = (Http, FixedClock, Maintenance);
            let result = run_verification(
                journal.path(),
                &services(&runner, &http, &clock, &maintenance),
                &clock,
            );
            assert_eq!(result.status, "error");
            assert_eq!(result.reason.as_deref(), Some(reason), "{returncode}");
        }
    }

    #[test]
    fn verification_replaces_even_a_later_last_ok_and_clears_on_error() {
        let journal = configured_journal();
        solstone_core_backup::record_verification_result(
            journal.path(),
            "ok",
            serde_json::json!(999),
            Value::Null,
            serde_json::json!("old"),
            None,
        )
        .unwrap();
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([output(0, "")])),
            commands: RefCell::new(vec![]),
        };
        let http = Http;
        let clock = FixedClock;
        let maintenance = Maintenance;
        let result = run_verification(
            journal.path(),
            &services(&runner, &http, &clock, &maintenance),
            &clock,
        );
        assert_eq!(result.checked_subset, Some("7/52".into()));
        let state = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(state["last_verification"]["last_ok_time"], 50);
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([output(1, "")])),
            commands: RefCell::new(vec![]),
        };
        let result = run_verification(
            journal.path(),
            &services(&runner, &http, &clock, &maintenance),
            &clock,
        );
        assert_eq!(result.status, "error");
        let state = solstone_core_backup::get_backup_config(journal.path()).unwrap();
        assert_eq!(state["last_verification"]["last_ok_time"], 50);
        assert!(state["last_verification"]["checked_subset"].is_null());
    }

    #[test]
    fn a_failure_keeps_what_the_tool_said_without_a_key_or_what_it_read() {
        let journal = configured_journal();
        let recorded = |name: &str| {
            let state = get_backup_config(journal.path()).unwrap();
            state[name]["error_text"].as_str().map(str::to_owned)
        };
        let key = get_backup_config(journal.path()).unwrap()["daily_key"]
            .as_str()
            .unwrap()
            .to_owned();
        let failed = |code| ToolOutput {
            returncode: code,
            stdout: b"what a file in the journal says".to_vec(),
            stderr: format!("Fatal: the key {key} doesn't open it\n").into_bytes(),
        };
        let (http, clock, maintenance) = (Http, FixedClock, Maintenance);
        let run = |outputs: Vec<ToolOutput>, what: &dyn Fn(&BackupServices<'_>)| {
            let runner = Script {
                outputs: RefCell::new(outputs.into()),
                commands: RefCell::new(vec![]),
            };
            what(&services(&runner, &http, &clock, &maintenance));
            assert!(runner.outputs.borrow().is_empty());
        };
        let back_up = |services: &BackupServices<'_>| {
            run_backup(journal.path(), services);
        };
        let check = |services: &BackupServices<'_>| {
            run_verification(journal.path(), services, &clock);
        };
        let clean_up = |services: &BackupServices<'_>| {
            run_prune(journal.path(), services);
        };
        run(vec![output(0, ""), failed(12)], &back_up);
        run(vec![failed(12)], &check);
        run(vec![output(0, ""), failed(12)], &clean_up);
        for record in ["last_backup", "last_verification", "last_prune"] {
            assert_eq!(
                recorded(record).as_deref(),
                Some("Fatal: the key [redacted] doesn't open it"),
                "{record}"
            );
        }
        // Partly copied: it worked, and still says which file it couldn't read.
        let summary = r#"{"message_type":"summary","snapshot_id":"snap"}"#;
        let mut partly = output(3, summary);
        partly.stderr =
            br#"{"message_type":"error","error":{"message":"open /b: denied"},"item":"/b"}"#
                .to_vec();
        run(vec![output(0, ""), partly], &back_up);
        assert_eq!(recorded("last_backup").as_deref(), Some("open /b: denied"));
        run(vec![output(0, ""), output(0, summary)], &back_up);
        assert_eq!(recorded("last_backup"), None);
        let settings = std::fs::read_to_string(journal.path().join("config/journal.json"));
        assert!(
            !settings
                .unwrap()
                .contains("what a file in the journal says")
        );
    }

    #[test]
    fn a_failure_says_what_the_hosted_service_or_its_storage_answered() {
        let refused = Ok(HttpResponse {
            status: 503,
            headers: vec![],
            body: b"what the service said".to_vec(),
        });
        for (response, outputs, reason, said) in [
            (refused, vec![], "broker_error", "HTTP 503"),
            (
                Ok(credentials_response()),
                vec![output(0, ""), {
                    let mut failed = output(1, "");
                    failed.stderr = b"Fatal: unexpected HTTP response (500)".to_vec();
                    failed
                }],
                "failed",
                "Fatal: unexpected HTTP response (500)",
            ),
        ] {
            let journal = hosted_journal(&hosted_binding("https://broker"));
            let runner = Script {
                outputs: RefCell::new(outputs.into()),
                commands: RefCell::new(vec![]),
            };
            let http = ScriptedHttp {
                responses: RefCell::new(VecDeque::from([response])),
                requests: RefCell::new(vec![]),
            };
            let (clock, maintenance) = (FixedClock, Maintenance);
            let mut services = services(&runner, &http, &clock, &maintenance);
            services.rclone_path = Some(Path::new("/fixture/bin/rclone"));
            run_backup(journal.path(), &services);
            let record = &get_backup_config(journal.path()).unwrap()["last_backup"];
            assert_eq!(record["error_reason"], reason);
            assert_eq!(record["error_text"], said);
        }
    }

    #[test]
    fn a_damaged_part_is_read_every_week_until_it_passes() {
        struct Week(u8);
        impl Clock for Week {
            fn now_unix(&self) -> i64 {
                i64::from(self.0)
            }
            fn iso_week(&self) -> u8 {
                self.0
            }
        }
        let journal = configured_journal();
        let mut damaged = output(1, "");
        damaged.stderr = b"unexpected pack id 0123456789abcdef".to_vec();
        let (passed, unsure) = (output(0, ""), output(1, ""));
        // What each week's reads answered, which parts they read, and where the
        // damage on record is after them.
        for (week, answers, read, damage) in [
            (10, vec![&damaged], vec!["10/52"], Some("10/52")),
            (11, vec![&damaged], vec!["10/52"], Some("10/52")),
            (12, vec![&unsure], vec!["10/52"], Some("10/52")),
            // Repaired, but this week's part couldn't be read. Then it's damaged too.
            (
                13,
                vec![&passed, &unsure],
                vec!["10/52", "13/52"],
                Some("10/52"),
            ),
            (
                14,
                vec![&passed, &damaged],
                vec!["10/52", "14/52"],
                Some("14/52"),
            ),
            // Its own week again, a year on: read once.
            (14, vec![&damaged], vec!["14/52"], Some("14/52")),
            (15, vec![&passed, &passed], vec!["14/52", "15/52"], None),
            (16, vec![&passed], vec!["16/52"], None),
        ] {
            let runner = Script {
                outputs: RefCell::new(answers.into_iter().cloned().collect()),
                commands: RefCell::new(vec![]),
            };
            let (http, clock, maintenance) = (Http, Week(week), Maintenance);
            let services = services(&runner, &http, &clock, &maintenance);
            let result = run_verification(journal.path(), &services, &clock);
            let commands = runner.commands.borrow();
            let parts = commands
                .iter()
                .map(|words| words.iter().find(|word| word.ends_with("/52")).unwrap())
                .collect::<Vec<_>>();
            assert_eq!(parts, read, "week {week}");
            let state = solstone_core_backup::get_backup_config(journal.path()).unwrap();
            let record = &state["last_verification"];
            assert_eq!(record["damaged_part"].as_str(), damage, "week {week}");
            assert_eq!(record["status"] == "ok", damage.is_none(), "week {week}");
            assert_eq!(result.status == "ok", damage.is_none(), "week {week}");
        }
    }

    const CLEAN_UP_AT_DAMAGE: &str = include_str!("../fixtures/restic-cleanup/flipped-data.txt");
    /// The file named there starts with bd.
    const ITS_PART: &str = "34/52";

    fn said(returncode: i32, stderr: &str) -> ToolOutput {
        ToolOutput {
            stderr: stderr.as_bytes().to_vec(),
            ..output(returncode, "")
        }
    }

    /// Runs clean-up against these answers. Returns what it says and what it ran.
    fn clean_up(journal: &Path, answers: &[ToolOutput]) -> (String, Option<String>, Vec<String>) {
        let runner = Script {
            outputs: RefCell::new(answers.iter().cloned().collect()),
            commands: RefCell::new(vec![]),
        };
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        let result = run_prune(journal, &services);
        let commands = runner.commands.into_inner();
        let ran = commands.iter().map(|words| {
            let known = |word: &&String| ["unlock", "forget", "check"].contains(&word.as_str());
            let command = words.iter().find(known).expect("a known command");
            match words.iter().find(|word| word.ends_with("/52")) {
                Some(part) => format!("{command} {part}"),
                None => command.clone(),
            }
        });
        (result.status, result.error_reason, ran.collect())
    }

    /// A result on record, or null when there is none.
    fn saved(journal: &Path, name: &str) -> Value {
        let record = get_backup_config(journal).unwrap()[name].take();
        if record["status"].is_null() {
            Value::Null
        } else {
            record
        }
    }

    fn save_check(journal: &Path, record: Value) {
        let path = journal.join("config/journal.json");
        let mut settings: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        settings["backup"]["last_verification"] = record;
        fs::write(&path, settings.to_string()).unwrap();
    }

    fn damage_here() -> Value {
        json!({"status": "error", "reason": "integrity_failed", "time": 40,
            "storage": own_storage("s3:repo"), "damaged_part": "7/52"})
    }

    #[test]
    fn damage_that_clean_up_meets_stops_the_next_one() {
        let damage = include_str!("../fixtures/restic-check/flipped-data.txt");
        // Each may run out of time after it said what is wrong.
        for (returncode, why) in [(1, "failed"), (124, "timeout")] {
            let journal = configured_journal();
            let answers = [
                output(0, ""),
                said(returncode, CLEAN_UP_AT_DAMAGE),
                said(returncode, damage),
            ];
            let (status, reason, ran) = clean_up(journal.path(), &answers);
            assert_eq!((status.as_str(), reason.as_deref()), ("error", Some(why)));
            assert_eq!(ran, ["unlock", "forget", &format!("check {ITS_PART}")]);
            let found = saved(journal.path(), "last_verification");
            assert_eq!(found["reason"], "integrity_failed");
            assert_eq!(found["damaged_part"], ITS_PART);
            assert_eq!(found["storage"], own_storage("s3:repo"));
            // Its own result is what it was.
            let before = saved(journal.path(), "last_prune");
            assert_eq!(before["error_reason"], why);
            assert!(
                before["error_text"]
                    .as_str()
                    .unwrap()
                    .contains("ciphertext")
            );

            let (status, reason, ran) = clean_up(journal.path(), &[]);
            assert_eq!(
                (status.as_str(), reason.as_deref()),
                ("skipped", Some(DAMAGED))
            );
            assert!(ran.is_empty());
            assert_eq!(saved(journal.path(), "last_prune"), before);
        }
    }

    #[test]
    fn clean_up_that_failed_for_another_reason_checks_nothing() {
        let journal = configured_journal();
        for stderr in [
            "Fatal: unable to create lock in backend: repository is already locked\n",
            "List(data) returned error, retrying after 1s: connection refused\n",
            "",
        ] {
            let (_, _, ran) = clean_up(journal.path(), &[output(0, ""), said(1, stderr)]);
            assert_eq!(ran, ["unlock", "forget"], "{stderr}");
            assert!(saved(journal.path(), "last_verification").is_null());
        }
    }

    #[test]
    fn a_check_after_clean_up_that_proves_nothing_leaves_no_trace() {
        let outage = include_str!("../fixtures/restic-check/outage-mid-check.txt");
        for (check, what) in [
            (said(1, outage), "storage went away"),
            (said(11, ""), "locked"),
            (said(12, ""), "a refused key"),
            (output(0, ""), "it read clean"),
        ] {
            let journal = configured_journal();
            let answers = [output(0, ""), said(1, CLEAN_UP_AT_DAMAGE), check];
            let (status, reason, _) = clean_up(journal.path(), &answers);
            assert_eq!(
                (status.as_str(), reason.as_deref()),
                ("error", Some("failed"))
            );
            assert!(
                saved(journal.path(), "last_verification").is_null(),
                "{what}"
            );
            assert_eq!(
                saved(journal.path(), "last_prune")["error_reason"],
                "failed"
            );
        }
    }

    #[test]
    fn a_check_after_clean_up_fits_in_the_time_that_is_left() {
        let journal = configured_journal();
        let runtime = runtime_and_storage(
            journal.path(),
            &services(&PanicRunner, &Http, &FixedClock, &Maintenance),
            "maintenance",
        )
        .0
        .ok()
        .flatten()
        .unwrap();
        for (left, given) in [
            (Duration::from_secs(4 * 60), None),
            (Duration::from_secs(20 * 60), Some(20 * 60)),
            (PRUNE_AND_CHECK, Some(60 * 60)),
        ] {
            let runner = ObservedScript {
                outputs: RefCell::new(VecDeque::from([output(0, "")])),
                requests: RefCell::new(Vec::new()),
                after_unlock: RefCell::new(None),
            };
            let services = services(&runner, &Http, &FixedClock, &Maintenance);
            check_after_prune(journal.path(), &services, &runtime, None, "1/52", left);
            let requests = runner.requests.borrow();
            let timeout = requests
                .first()
                .map(|request| request.timeout.unwrap().as_secs());
            assert_eq!(timeout, given);
        }
        // Its longest run and the longest check fit in the schedule's three hours.
        assert!(PRUNE_AND_CHECK < Duration::from_secs(3 * 60 * 60));
        assert!(Duration::from_secs(PRUNE_TIMEOUT_SECONDS) + SHORTEST_CHECK < PRUNE_AND_CHECK);
    }

    #[test]
    fn only_damage_proved_at_the_storage_in_use_stops_clean_up() {
        let here = own_storage("s3:repo");
        let damage = damage_here();
        let but = |field: &str, value: Value| {
            let mut record = damage.clone();
            record[field] = value;
            record
        };
        for (record, runs, what) in [
            (damage.clone(), false, "damage"),
            (
                but(
                    "unfinished",
                    json!({"storage": here, "since": 41, "time": 45, "reason": "timeout"}),
                ),
                false,
                "damage, and a later check that couldn't finish",
            ),
            (
                json!({"status": "error", "reason": "integrity_failed", "time": 40}),
                true,
                "an older version's record",
            ),
            (
                but("storage", json!(own_storage("s3:before"))),
                true,
                "damage at storage since replaced",
            ),
            (but("reason", json!("auth_failed")), true, "a refused key"),
            (
                but("reason", json!("repo_missing")),
                true,
                "no backup there",
            ),
            (
                but("reason", json!("timeout")),
                true,
                "a check that couldn't finish",
            ),
            (but("status", json!("ok")), true, "a check that passed"),
        ] {
            let journal = configured_journal();
            save_check(journal.path(), record);
            let answers = [output(0, ""), output(0, "")];
            let (status, reason, ran) = clean_up(journal.path(), &answers);
            assert_eq!(ran.is_empty(), !runs, "{what}");
            assert_eq!(status == "ok", runs, "{what}");
            assert_eq!(reason.as_deref(), (!runs).then_some(DAMAGED), "{what}");
            assert_eq!(
                saved(journal.path(), "last_prune").is_null(),
                !runs,
                "{what}"
            );
        }
    }

    #[test]
    fn clean_up_goes_on_once_the_damaged_part_reads_clean() {
        let journal = configured_journal();
        save_check(journal.path(), but_part(damage_here(), "3/52"));
        let check = |answers: Vec<ToolOutput>| {
            let runner = Script {
                outputs: RefCell::new(answers.into()),
                commands: RefCell::new(vec![]),
            };
            let services = services(&runner, &Http, &FixedClock, &Maintenance);
            let _ = run_verification(journal.path(), &services, &FixedClock);
        };
        // Repaired, but this week's part couldn't be read, so it isn't known to be fine.
        check(vec![output(0, ""), output(1, "")]);
        assert_eq!(clean_up(journal.path(), &[]).1.as_deref(), Some(DAMAGED));
        check(vec![output(0, ""), output(0, "")]);
        assert_eq!(
            clean_up(journal.path(), &[output(0, ""), output(0, "")]).0,
            "ok"
        );
    }

    fn but_part(mut record: Value, part: &str) -> Value {
        record["damaged_part"] = part.into();
        record
    }

    #[test]
    fn a_backup_that_is_off_has_nothing_to_clean_up_whatever_is_on_record() {
        let journal = configured_journal();
        save_check(journal.path(), damage_here());
        solstone_core_backup::set_enabled(journal.path(), false).unwrap();
        let (status, reason, ran) = clean_up(journal.path(), &[]);
        assert_eq!((status.as_str(), reason, ran.len()), ("skipped", None, 0));
    }

    #[test]
    fn clean_up_runs_no_tool_when_the_settings_cannot_be_read() {
        let journal = configured_journal();
        fs::write(journal.path().join("config/journal.json"), "{").unwrap();
        let (status, reason, ran) = clean_up(journal.path(), &[]);
        assert_eq!(
            (status.as_str(), reason.as_deref()),
            ("error", Some("failed"))
        );
        assert!(ran.is_empty());
    }

    #[test]
    fn clean_up_leaves_it_for_its_next_run_while_a_check_has_the_turn() {
        let journal = configured_journal();
        // The check finds damage, and only then would clean-up read the record.
        let turn = storage_use::check_turn(journal.path(), &|| false)
            .ok()
            .unwrap();
        let (status, reason, ran) = clean_up(journal.path(), &[]);
        assert_eq!(
            (status.as_str(), reason.as_deref()),
            ("skipped", Some(CHECKING))
        );
        assert!(ran.is_empty() && saved(journal.path(), "last_prune").is_null());
        save_check(journal.path(), damage_here());
        drop(turn);
        assert_eq!(clean_up(journal.path(), &[]).1.as_deref(), Some(DAMAGED));
        save_check(journal.path(), Value::Null);
        assert_eq!(
            clean_up(journal.path(), &[output(0, ""), output(0, "")]).0,
            "ok"
        );
    }

    /// Hosted backup, set up with this link.
    fn hosted_journal(binding: &HostedBinding) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        let mut backup = valid_backup_section(valid_destination());
        backup["mode"] = "operated".into();
        write_backup_section(journal.path(), backup);
        solstone_core_backup::save_hosted_binding(journal.path(), binding).unwrap();
        journal
    }

    #[test]
    fn a_check_names_the_storage_it_read_when_that_is_replaced_meanwhile() {
        struct Meanwhile<'a>(&'a dyn Fn());
        impl ToolRunner for Meanwhile<'_> {
            fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                if let Some(settings) = crate::test_support::dumped_settings(request) {
                    return Ok(settings);
                }
                (self.0)();
                let damage = include_str!("../fixtures/restic-check/flipped-data.txt");
                Ok(said(1, damage))
            }
        }
        let check = |journal: &Path, replace: &dyn Fn(), http: &dyn HttpTransport| {
            let runner = Meanwhile(replace);
            let (clock, maintenance) = (FixedClock, Maintenance);
            let mut services = services(&runner, http, &clock, &maintenance);
            services.rclone_path = Some(Path::new("/fixture/bin/rclone"));
            run_verification(journal, &services, &clock);
            let record = saved(journal, "last_verification");
            assert_eq!(record["reason"], "integrity_failed", "{record}");
            record["storage"].clone()
        };

        let own = configured_journal();
        let replace = || {
            let mut elsewhere = valid_destination();
            elsewhere["repository"] = "s3:elsewhere".into();
            write_backup_section(own.path(), valid_backup_section(elsewhere));
        };
        assert_eq!(check(own.path(), &replace, &Http), own_storage("s3:repo"));

        let binding = hosted_binding("https://broker");
        let hosted = hosted_journal(&binding);
        let replace = || {
            let mut elsewhere = binding.clone();
            elsewhere.prefix = "elsewhere".into();
            solstone_core_backup::save_hosted_binding(hosted.path(), &elsewhere).unwrap();
        };
        let http = ScriptedHttp {
            responses: RefCell::new(VecDeque::from([Ok(credentials_response())])),
            requests: RefCell::new(vec![]),
        };
        assert_eq!(
            check(hosted.path(), &replace, &http),
            hosted_storage(&binding)
        );
    }

    #[test]
    fn a_hosted_check_that_gets_no_credentials_names_its_storage() {
        let binding = hosted_binding("https://broker");
        let journal = hosted_journal(&binding);
        let refused = HttpResponse {
            status: 503,
            headers: vec![],
            body: vec![],
        };
        let http = ScriptedHttp {
            responses: RefCell::new(VecDeque::from([Ok(refused)])),
            requests: RefCell::new(vec![]),
        };
        let services = services(&PanicRunner, &http, &FixedClock, &Maintenance);
        run_verification(journal.path(), &services, &FixedClock);
        let record = saved(journal.path(), "last_verification");
        assert_eq!(record["reason"], "broker_error");
        assert_eq!(record["storage"], hosted_storage(&binding));
        assert_eq!(record["unfinished"]["storage"], hosted_storage(&binding));
    }

    #[test]
    fn damage_at_hosted_storage_stops_clean_up_and_never_an_erase() {
        let binding = hosted_binding("https://broker");
        let journal = hosted_journal(&binding);
        let mut damage = damage_here();
        damage["storage"] = hosted_storage(&binding).into();
        save_check(journal.path(), damage.clone());
        // This service refuses to be asked for credentials.
        let (status, reason, ran) = clean_up(journal.path(), &[]);
        assert_eq!(
            (status.as_str(), reason.as_deref()),
            ("skipped", Some(DAMAGED))
        );
        assert!(ran.is_empty());

        let http = ScriptedHttp {
            responses: RefCell::new(VecDeque::from([Ok(credentials_response())])),
            requests: RefCell::new(vec![]),
        };
        let mut hosted = services(&PanicRunner, &http, &FixedClock, &Maintenance);
        hosted.rclone_path = Some(Path::new("/fixture/bin/rclone"));
        let opened = crate::erase_paths::open(journal.path(), &hosted).unwrap();
        assert!(opened.is_some_and(|backup| backup.operated()));

        let own = configured_journal();
        save_check(own.path(), damage_here());
        let to_own = services(&PanicRunner, &Http, &FixedClock, &Maintenance);
        let opened = crate::erase_paths::open(own.path(), &to_own).unwrap();
        assert!(opened.is_some());
    }

    /// Anywhere but at the storage, what the helper says can name what was erased.
    #[test]
    fn an_erase_keeps_what_the_storage_said_and_nothing_that_can_name_a_file() {
        const FORGETTING: &str =
            "snapshot 0a1b2c3d: forgetting a replaced one: client.RemoveObject: Access Denied";
        struct Helper(i32, &'static str, &'static str);
        impl ToolRunner for Helper {
            fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                Ok(ToolOutput {
                    returncode: self.0,
                    stdout: self.1.as_bytes().to_vec(),
                    stderr: self.2.as_bytes().to_vec(),
                })
            }
        }
        let journal = configured_journal();
        let nowhere = Path::new("/nowhere");
        let erase = |code, answer, said| {
            let runner = Helper(code, answer, said);
            let services = services(&runner, &Http, &FixedClock, &Maintenance);
            let backup = crate::erase_paths::open(journal.path(), &services).unwrap();
            let erased = backup.unwrap().erase(&services, nowhere, nowhere, nowhere);
            match erased {
                Ok(erased) => erased.stopped_by,
                Err(unreached) => Some(unreached),
            }
        };
        let kept = |reason: &str, said: Option<&str>| {
            Some(crate::erase_paths::Unreached {
                reason: reason.to_owned(),
                error_text: said.map(str::to_owned),
            })
        };
        let said = "Fatal: 20260101/_default/110000_001/audio.flac: Access Denied";
        for phase in ["open", "delete_refused", "residue"] {
            let answer: &'static str = format!(r#"{{"ok":false,"reason":"{phase}"}}"#).leak();
            assert_eq!(
                erase(1, answer, said),
                kept("access", Some(said)),
                "{phase}"
            );
        }
        for phase in ["find", "rewrite", "list", "lock", "something new"] {
            let answer: &'static str = format!(r#"{{"ok":false,"reason":"{phase}"}}"#).leak();
            assert_eq!(erase(1, answer, said), kept("access", None), "{phase}");
        }
        // Refused while it lets go of a backup it replaced: that one is still there.
        let runner = Helper(1, r#"{"ok":false,"reason":"rewrite"}"#, FORGETTING);
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        let backup = crate::erase_paths::open(journal.path(), &services).unwrap();
        let erased = backup
            .unwrap()
            .erase(&services, nowhere, nowhere, nowhere)
            .unwrap();
        assert_eq!(erased.result["reason"], crate::erase_paths::FORGET_REFUSED);
        assert_eq!(erased.stopped_by, kept("access", Some(FORGETTING)));
        // Storage it never reached isn't storage that can't be used.
        let away = "Fatal: unable to open config file: dial tcp: connect: no route to host";
        let open = r#"{"ok":false,"reason":"open"}"#;
        assert_eq!(erase(1, open, away), kept("unreachable", Some(away)));
        assert_eq!(
            erase(12, open, "wrong password"),
            kept("auth_failed", Some("wrong password"))
        );
        assert_eq!(erase(0, r#"{"ok":true}"#, "a warning"), None);
        // It never said where it was.
        assert_eq!(erase(1, "", said), kept("access", None));
        assert_eq!(erase(124, "", ""), kept("timeout", None));
    }

    #[test]
    fn a_check_that_gets_no_turn_could_not_tell() {
        struct Stopped(ArchiveCancellation);
        impl ToolRunner for Stopped {
            fn run(&self, _: &ToolRequest<'_>) -> io::Result<ToolOutput> {
                panic!("no tool runs")
            }
            fn cancellation(&self) -> Option<&ArchiveCancellation> {
                Some(&self.0)
            }
        }
        let runner = Stopped(ArchiveCancellation::new());
        runner.0.cancel();
        let journal = configured_journal();
        let run = || {
            let services = services(&runner, &Http, &FixedClock, &Maintenance);
            run_verification(journal.path(), &services, &FixedClock)
        };
        let _turn = storage_use::clean_up_turn(journal.path()).ok().unwrap();
        let result = run();
        assert_eq!(
            (result.status.as_str(), result.reason.as_deref()),
            ("error", Some("locked"))
        );
        let record = saved(journal.path(), "last_verification");
        assert_eq!(record["unfinished"]["storage"], own_storage("s3:repo"));
        // Turned off meanwhile: nothing to say.
        solstone_core_backup::set_enabled(journal.path(), false).unwrap();
        assert_eq!(run().status, "skipped");
        assert_eq!(saved(journal.path(), "last_verification"), record);
    }

    #[test]
    fn a_turn_that_cannot_be_taken_is_a_failed_clean_up() {
        let journal = configured_journal();
        let health = journal.path().join("health");
        let _ = fs::remove_dir_all(&health);
        fs::write(&health, "not a folder").unwrap();
        let (status, reason, ran) = clean_up(journal.path(), &[]);
        assert_eq!(
            (status.as_str(), reason.as_deref()),
            ("error", Some("failed"))
        );
        assert!(ran.is_empty());
        assert_eq!(
            saved(journal.path(), "last_prune")["error_reason"],
            "failed"
        );
    }

    #[test]
    fn damage_on_record_does_not_stop_a_backup() {
        let journal = configured_journal();
        save_check(journal.path(), damage_here());
        let settings = fs::read_to_string(journal.path().join("config/journal.json")).unwrap();
        let summary = r#"{"message_type":"summary","snapshot_id":"snap"}"#;
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(0, summary),
                output(0, &settings),
            ])),
            commands: RefCell::new(vec![]),
        };
        let services = services(&runner, &Http, &FixedClock, &Maintenance);
        let result = prepare(journal.path(), &FixedClock)
            .unwrap()
            .execute(&services);
        assert_eq!(result.status, "ok");
    }

    fn seed_test_ca(journal: &Path) -> String {
        let ca = solstone_core_sol_link::ca::generate_ca().expect("test CA generates");
        let instance_id =
            solstone_core_sol_link::ca::jid_from_spki(ca.spki_der()).expect("JID derives");
        let ca_dir = journal.join("link/ca");
        fs::create_dir_all(&ca_dir).unwrap();
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            journal.join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();
        instance_id
    }

    fn write_legacy_binding_json(journal: &Path, binding: &HostedBinding) {
        let dir = journal.join("backup/hosted");
        fs::create_dir_all(&dir).unwrap();
        // Raw 6-field pre-upgrade JSON without "excluded_from_backup".
        fs::write(
            dir.join("binding.json"),
            serde_json::to_vec(&serde_json::json!({
                "broker_endpoint": binding.broker_endpoint,
                "account_id": binding.account_id,
                "instance_id": binding.instance_id,
                "bucket": binding.bucket,
                "prefix": binding.prefix,
                "broker_token": binding.broker_token,
            }))
            .unwrap(),
        )
        .unwrap();
    }

    fn operated_test_journal(token: &str) -> (tempfile::TempDir, HostedBinding) {
        let journal = configured_journal();
        let instance_id = seed_test_ca(journal.path());
        solstone_core_backup::set_mode(journal.path(), "operated").unwrap();
        let binding = HostedBinding {
            broker_endpoint: "https://broker.example.invalid".into(),
            account_id: "acct-1".into(),
            instance_id,
            bucket: "bucket".into(),
            prefix: "prefix/".into(),
            broker_token: token.into(),
        };
        (journal, binding)
    }

    #[test]
    fn legacy_binding_auto_rotates_once_on_backup_and_skips_rotation_on_second_run() {
        use std::sync::Mutex;
        struct UpgradeBroker {
            calls: Mutex<Vec<(String, String)>>,
        }
        impl HttpTransport for UpgradeBroker {
            fn execute(
                &self,
                request: &crate::hosted_runtime::HttpRequest,
            ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError>
            {
                let auth = request
                    .headers
                    .iter()
                    .find(|(k, _)| k == "Authorization")
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default();
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                let scope = body["scope"].as_str().unwrap().to_owned();
                self.calls.lock().unwrap().push((scope.clone(), auth));
                if scope == "rotate-token" {
                    return Ok(crate::hosted_runtime::HttpResponse {
                        status: 200,
                        headers: vec![],
                        body: br#"{"broker_token":"T2_UPGRADED"}"#.to_vec(),
                    });
                }
                Ok(crate::hosted_runtime::HttpResponse {
                    status: 200,
                    headers: vec![],
                    body: serde_json::to_vec(&serde_json::json!({
                        "access_key_id": "ACCESS",
                        "secret_access_key": "SECRET",
                        "session_token": "SESSION",
                        "endpoint": "https://s3.example.invalid",
                        "expires_at": "2099-01-01T00:00:00Z"
                    }))
                    .unwrap(),
                })
            }
        }
        let (journal, legacy) = operated_test_journal("T1_LEGACY");
        write_legacy_binding_json(journal.path(), &legacy);
        let settings = fs::read_to_string(journal.path().join("config/journal.json")).unwrap();
        let summary = r#"{"message_type":"summary","snapshot_id":"snap-upgrade-1"}"#;
        let broker = UpgradeBroker {
            calls: Mutex::new(vec![]),
        };
        let rclone = Path::new("/fixture/bin/rclone");
        let run_once = || {
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, ""),
                    output(0, summary),
                    output(0, &settings),
                ])),
                commands: RefCell::new(vec![]),
            };
            let svc = BackupServices {
                runner: &runner,
                http: &broker,
                clock: &FixedClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: Some(rclone),
                version: "test",
                journal_maintenance: &Maintenance,
            };
            prepare(journal.path(), &FixedClock).unwrap().execute(&svc)
        };

        let first = run_once();
        assert_eq!(first.status, "ok");
        let stored = solstone_core_backup::load_hosted_binding_stored(journal.path()).unwrap();
        assert_eq!(stored.binding.broker_token, "T2_UPGRADED");
        assert!(stored.excluded_from_backup);
        #[cfg(unix)]
        assert_eq!(
            std::os::unix::fs::MetadataExt::mode(
                &fs::metadata(journal.path().join("backup/hosted/binding.json")).unwrap()
            ) & 0o777,
            0o600
        );
        let cfg = get_backup_config(journal.path()).unwrap();
        let expected_fp =
            solstone_core_backup::backup_setup_fingerprint(&cfg, Some(&stored.binding)).unwrap();
        assert_eq!(cfg["last_backup"]["setup_fingerprint"], expected_fp);

        // Second backup immediately afterward makes zero rotate-token calls.
        let second = run_once();
        assert_eq!(second.status, "ok");
        assert_eq!(
            *broker.calls.lock().unwrap(),
            vec![
                ("rotate-token".into(), "Bearer T1_LEGACY".into()),
                ("operated".into(), "Bearer T2_UPGRADED".into()),
                ("operated".into(), "Bearer T2_UPGRADED".into()),
            ]
        );
    }

    #[test]
    fn upgrade_rotation_records_new_fingerprint_when_activation_fails_and_retry_uses_saved_token() {
        use std::sync::Mutex;
        for (fail_resp, expected_reason) in [
            (
                Ok(crate::hosted_runtime::HttpResponse {
                    status: 402,
                    headers: vec![],
                    body: br#"{"error":"needs_subscription"}"#.to_vec(),
                }),
                "hosted_entitlement_inactive",
            ),
            (
                Ok(crate::hosted_runtime::HttpResponse {
                    status: 401,
                    headers: vec![],
                    body: br#"{"error":"invalid_token"}"#.to_vec(),
                }),
                "binding_invalid",
            ),
            (
                Err(crate::hosted_runtime::HttpError::Unreachable),
                "broker_unreachable",
            ),
        ] {
            struct FailAfterRotate {
                fail_operated: Mutex<
                    Option<
                        Result<
                            crate::hosted_runtime::HttpResponse,
                            crate::hosted_runtime::HttpError,
                        >,
                    >,
                >,
                calls: Mutex<Vec<(String, String)>>,
            }
            impl HttpTransport for FailAfterRotate {
                fn execute(
                    &self,
                    request: &crate::hosted_runtime::HttpRequest,
                ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError>
                {
                    let auth = request
                        .headers
                        .iter()
                        .find(|(k, _)| k == "Authorization")
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default();
                    let body: Value = serde_json::from_slice(&request.body).unwrap();
                    let scope = body["scope"].as_str().unwrap().to_owned();
                    self.calls.lock().unwrap().push((scope.clone(), auth));
                    if scope == "rotate-token" {
                        return Ok(crate::hosted_runtime::HttpResponse {
                            status: 200,
                            headers: vec![],
                            body: br#"{"broker_token":"T2_SAVED"}"#.to_vec(),
                        });
                    }
                    if let Some(err_resp) = self.fail_operated.lock().unwrap().take() {
                        return err_resp;
                    }
                    Ok(crate::hosted_runtime::HttpResponse {
                        status: 200,
                        headers: vec![],
                        body: serde_json::to_vec(&serde_json::json!({
                            "access_key_id": "ACCESS",
                            "secret_access_key": "SECRET",
                            "session_token": "SESSION",
                            "endpoint": "https://s3.example.invalid",
                            "expires_at": "2099-01-01T00:00:00Z"
                        }))
                        .unwrap(),
                    })
                }
            }
            let (journal, legacy) = operated_test_journal("T1_OLD");
            write_legacy_binding_json(journal.path(), &legacy);
            let broker = FailAfterRotate {
                fail_operated: Mutex::new(Some(fail_resp)),
                calls: Mutex::new(vec![]),
            };
            let runner = Script {
                outputs: RefCell::new(VecDeque::new()),
                commands: RefCell::new(vec![]),
            };
            let svc = BackupServices {
                runner: &runner,
                http: &broker,
                clock: &FixedClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: Some(Path::new("/fixture/bin/rclone")),
                version: "test",
                journal_maintenance: &Maintenance,
            };
            let failed = prepare(journal.path(), &FixedClock).unwrap().execute(&svc);
            assert_eq!(failed.status, "error");
            assert_eq!(failed.error_reason.as_deref(), Some(expected_reason));
            // Outer setup_fingerprint must already match T2_SAVED (never T1_OLD),
            // so backup_answer classifies this at Current setup (not EarlierSetup).
            let stored = solstone_core_backup::load_hosted_binding_stored(journal.path()).unwrap();
            assert_eq!(stored.binding.broker_token, "T2_SAVED");
            assert!(stored.excluded_from_backup);
            let cfg = get_backup_config(journal.path()).unwrap();
            let t2_fp = solstone_core_backup::backup_setup_fingerprint(&cfg, Some(&stored.binding))
                .unwrap();
            assert_eq!(cfg["last_backup"]["setup_fingerprint"], t2_fp);
            let in_use = read_setup_in_use(journal.path(), &cfg);
            let ans = solstone_core_backup::backup_answer(&cfg, &in_use, 1000);
            assert_ne!(ans.state, solstone_core_backup::BackupState::EarlierSetup);

            // Subsequent run sends operated(T2_SAVED) with zero rotate-token calls.
            let settings = fs::read_to_string(journal.path().join("config/journal.json")).unwrap();
            let retry_runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, ""),
                    output(0, r#"{"message_type":"summary","snapshot_id":"snap-2"}"#),
                    output(0, &settings),
                ])),
                commands: RefCell::new(vec![]),
            };
            let retry_svc = BackupServices {
                runner: &retry_runner,
                http: &broker,
                clock: &FixedClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: Some(Path::new("/fixture/bin/rclone")),
                version: "test",
                journal_maintenance: &Maintenance,
            };
            let ok = prepare(journal.path(), &FixedClock)
                .unwrap()
                .execute(&retry_svc);
            assert_eq!(ok.status, "ok");
            assert_eq!(
                *broker.calls.lock().unwrap(),
                vec![
                    ("rotate-token".into(), "Bearer T1_OLD".into()),
                    ("operated".into(), "Bearer T2_SAVED".into()),
                    ("operated".into(), "Bearer T2_SAVED".into()),
                ]
            );
        }
    }

    #[test]
    fn upgrade_rotation_defers_on_pending_revocation_or_invalid_scope_and_keeps_settings_on_401() {
        use std::sync::Mutex;
        struct ScopeBroker {
            rotate_response: crate::hosted_runtime::HttpResponse,
            calls: Mutex<Vec<String>>,
        }
        impl HttpTransport for ScopeBroker {
            fn execute(
                &self,
                request: &crate::hosted_runtime::HttpRequest,
            ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError>
            {
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                let scope = body["scope"].as_str().unwrap().to_owned();
                self.calls.lock().unwrap().push(scope.clone());
                if scope == "rotate-token" {
                    return Ok(self.rotate_response.clone());
                }
                Ok(crate::hosted_runtime::HttpResponse {
                    status: 200,
                    headers: vec![],
                    body: serde_json::to_vec(&serde_json::json!({
                        "access_key_id": "ACCESS",
                        "secret_access_key": "SECRET",
                        "session_token": "SESSION",
                        "endpoint": "https://s3.example.invalid",
                        "expires_at": "2099-01-01T00:00:00Z"
                    }))
                    .unwrap(),
                })
            }
        }

        // 1. 400 invalid_scope defers upgrade rotation cleanly and leaves excluded_from_backup absent.
        let (journal, legacy) = operated_test_journal("T1_COMPAT");
        write_legacy_binding_json(journal.path(), &legacy);
        let settings = fs::read_to_string(journal.path().join("config/journal.json")).unwrap();
        let compat_broker = ScopeBroker {
            rotate_response: crate::hosted_runtime::HttpResponse {
                status: 400,
                headers: vec![],
                body: br#"{"error":"invalid_scope"}"#.to_vec(),
            },
            calls: Mutex::new(vec![]),
        };
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(0, r#"{"message_type":"summary","snapshot_id":"snap-c"}"#),
                output(0, &settings),
            ])),
            commands: RefCell::new(vec![]),
        };
        let svc = BackupServices {
            runner: &runner,
            http: &compat_broker,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        assert_eq!(
            prepare(journal.path(), &FixedClock)
                .unwrap()
                .execute(&svc)
                .status,
            "ok"
        );
        let stored = solstone_core_backup::load_hosted_binding_stored(journal.path()).unwrap();
        assert_eq!(stored.binding.broker_token, "T1_COMPAT");
        assert!(!stored.excluded_from_backup);
        assert_eq!(
            *compat_broker.calls.lock().unwrap(),
            vec!["rotate-token", "operated"]
        );

        // 2. pending_key_revocation skips rotate-token altogether.
        let (journal_p, legacy_p) = operated_test_journal("T1_PEND");
        write_legacy_binding_json(journal_p.path(), &legacy_p);
        let cfg_path = journal_p.path().join("config/journal.json");
        let mut cfg_val: Value = serde_json::from_slice(&fs::read(&cfg_path).unwrap()).unwrap();
        cfg_val["backup"]["pending_key_revocation"] = serde_json::json!({"original_key_id": "old"});
        fs::write(&cfg_path, serde_json::to_vec(&cfg_val).unwrap()).unwrap();
        let settings_p = fs::read_to_string(&cfg_path).unwrap();
        let pend_broker = ScopeBroker {
            rotate_response: crate::hosted_runtime::HttpResponse {
                status: 500,
                headers: vec![],
                body: vec![],
            },
            calls: Mutex::new(vec![]),
        };
        let runner_p = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(0, r#"{"message_type":"summary","snapshot_id":"snap-p"}"#),
                output(0, &settings_p),
            ])),
            commands: RefCell::new(vec![]),
        };
        let svc_p = BackupServices {
            runner: &runner_p,
            http: &pend_broker,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        assert_eq!(
            prepare(journal_p.path(), &FixedClock)
                .unwrap()
                .execute(&svc_p)
                .status,
            "ok"
        );
        assert_eq!(*pend_broker.calls.lock().unwrap(), vec!["operated"]);

        // 3. 401 invalid_token preserves config, daily_key and binding.json (never clears settings).
        let (journal_r, legacy_r) = operated_test_journal("T1_STOLEN");
        write_legacy_binding_json(journal_r.path(), &legacy_r);
        let keys_before = solstone_core_backup::get_keys(journal_r.path())
            .unwrap()
            .unwrap();
        let refused_broker = ScopeBroker {
            rotate_response: crate::hosted_runtime::HttpResponse {
                status: 401,
                headers: vec![],
                body: br#"{"error":"invalid_token"}"#.to_vec(),
            },
            calls: Mutex::new(vec![]),
        };
        let empty_runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let svc_r = BackupServices {
            runner: &empty_runner,
            http: &refused_broker,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        let refused = prepare(journal_r.path(), &FixedClock)
            .unwrap()
            .execute(&svc_r);
        assert_eq!(refused.status, "error");
        assert_eq!(refused.error_reason.as_deref(), Some("binding_invalid"));
        assert_eq!(
            solstone_core_backup::get_keys(journal_r.path())
                .unwrap()
                .unwrap()
                .daily_key,
            keys_before.daily_key
        );
        assert_eq!(
            solstone_core_backup::load_hosted_binding(journal_r.path()),
            Some(legacy_r)
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn concurrent_upgrade_backup_and_key_rotation_serialize_without_bricking() {
        use std::sync::{Arc, Mutex};
        struct StatefulBroker {
            state: Mutex<(String, Option<String>, usize)>,
            entered_rotate: std::sync::mpsc::Sender<()>,
            release_rotate: Mutex<Option<std::sync::mpsc::Receiver<()>>>,
        }
        impl HttpTransport for StatefulBroker {
            fn execute(
                &self,
                request: &crate::hosted_runtime::HttpRequest,
            ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError>
            {
                let auth = request
                    .headers
                    .iter()
                    .find(|(k, _)| k == "Authorization")
                    .map(|(_, v)| v.strip_prefix("Bearer ").unwrap_or("").to_owned())
                    .unwrap_or_default();
                let body: Value = serde_json::from_slice(&request.body).unwrap();
                let scope = body["scope"].as_str().unwrap();
                if scope == "rotate-token" {
                    let next = {
                        let mut guard = self.state.lock().unwrap();
                        if guard.1.as_deref() == Some(auth.as_str()) {
                            guard.0 = auth.clone();
                            guard.1 = None;
                        }
                        if guard.0 != auth {
                            return Ok(crate::hosted_runtime::HttpResponse {
                                status: 401,
                                headers: vec![],
                                body: br#"{"error":"invalid_token"}"#.to_vec(),
                            });
                        }
                        guard.2 += 1;
                        let next = format!("TOKEN_GEN_{}", guard.2);
                        guard.1 = Some(next.clone());
                        next
                    };
                    if let Some(rx) = self.release_rotate.lock().unwrap().take() {
                        let _ = self.entered_rotate.send(());
                        let _ = rx.recv_timeout(Duration::from_secs(5));
                    }
                    return Ok(crate::hosted_runtime::HttpResponse {
                        status: 200,
                        headers: vec![],
                        body: serde_json::to_vec(&serde_json::json!({ "broker_token": next }))
                            .unwrap(),
                    });
                }
                let mut guard = self.state.lock().unwrap();
                if guard.1.as_deref() == Some(auth.as_str()) {
                    guard.0 = auth.clone();
                    guard.1 = None;
                }
                if guard.0 != auth {
                    return Ok(crate::hosted_runtime::HttpResponse {
                        status: 401,
                        headers: vec![],
                        body: br#"{"error":"invalid_token"}"#.to_vec(),
                    });
                }
                Ok(crate::hosted_runtime::HttpResponse {
                    status: 200,
                    headers: vec![],
                    body: serde_json::to_vec(&serde_json::json!({
                        "access_key_id": "ACCESS",
                        "secret_access_key": "SECRET",
                        "session_token": "SESSION",
                        "endpoint": "https://s3.example.invalid",
                        "expires_at": "2099-01-01T00:00:00Z"
                    }))
                    .unwrap(),
                })
            }
        }

        // Case A: two overlapping AdmittedCapability::execute runs on legacy T1.
        let (journal_a, legacy_a) = operated_test_journal("TOKEN_GEN_0");
        write_legacy_binding_json(journal_a.path(), &legacy_a);
        let settings_a = fs::read_to_string(journal_a.path().join("config/journal.json")).unwrap();
        let (tx_a, rx_a) = std::sync::mpsc::channel();
        let (rel_tx_a, rel_rx_a) = std::sync::mpsc::channel();
        let broker_a = Arc::new(StatefulBroker {
            state: Mutex::new(("TOKEN_GEN_0".into(), None, 0)),
            entered_rotate: tx_a,
            release_rotate: Mutex::new(Some(rel_rx_a)),
        });
        let cap1 = prepare(journal_a.path(), &FixedClock).unwrap();
        let cap2 = prepare(journal_a.path(), &FixedClock).unwrap();
        let broker1 = Arc::clone(&broker_a);
        let s1 = settings_a.clone();
        let t1 = std::thread::spawn(move || {
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, ""),
                    output(0, r#"{"message_type":"summary","snapshot_id":"snap-a1"}"#),
                    output(0, &s1),
                ])),
                commands: RefCell::new(vec![]),
            };
            let svc = BackupServices {
                runner: &runner,
                http: broker1.as_ref(),
                clock: &FixedClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: Some(Path::new("/fixture/bin/rclone")),
                version: "test",
                journal_maintenance: &Maintenance,
            };
            cap1.execute(&svc)
        });
        rx_a.recv_timeout(Duration::from_secs(5)).unwrap();
        let broker2 = Arc::clone(&broker_a);
        let s2 = settings_a;
        let t2 = std::thread::spawn(move || {
            let runner = Script {
                outputs: RefCell::new(VecDeque::from([
                    output(0, ""),
                    output(0, r#"{"message_type":"summary","snapshot_id":"snap-a2"}"#),
                    output(0, &s2),
                ])),
                commands: RefCell::new(vec![]),
            };
            let svc = BackupServices {
                runner: &runner,
                http: broker2.as_ref(),
                clock: &FixedClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: Some(Path::new("/fixture/bin/rclone")),
                version: "test",
                journal_maintenance: &Maintenance,
            };
            cap2.execute(&svc)
        });
        std::thread::sleep(Duration::from_millis(50));
        rel_tx_a.send(()).unwrap();
        assert_eq!(t1.join().unwrap().status, "ok");
        assert_eq!(t2.join().unwrap().status, "ok");
        assert_eq!(
            broker_a.state.lock().unwrap().2,
            1,
            "only one rotate-token call"
        );
        assert_eq!(
            solstone_core_backup::load_hosted_binding(journal_a.path())
                .unwrap()
                .broker_token,
            "TOKEN_GEN_1"
        );

        // Case B: upgrade execute overlapping fresh rotate_recovery_key.
        // Hold tb1 inside its restic backup invocation while tb2 completes so
        // tb1's post-backup record_backup write doesn't race tb2's config CAS.
        struct PausingRunner {
            inner: Script,
            release: Mutex<Option<std::sync::mpsc::Receiver<()>>>,
        }
        impl ToolRunner for PausingRunner {
            fn run(&self, request: &ToolRequest<'_>) -> std::io::Result<ToolOutput> {
                if let Some(rx) = self.release.lock().unwrap().take() {
                    let _ = rx.recv_timeout(Duration::from_secs(5));
                }
                self.inner.run(request)
            }
            fn run_cancellable(
                &self,
                request: &ToolRequest<'_>,
                _cancel: &solstone_core_backup::archive_admission::ArchiveCancellation,
            ) -> std::io::Result<ToolOutput> {
                if let Some(rx) = self.release.lock().unwrap().take() {
                    let _ = rx.recv_timeout(Duration::from_secs(5));
                }
                self.inner.run(request)
            }
        }
        let (journal_b, legacy_b) = operated_test_journal("TOKEN_GEN_0");
        write_legacy_binding_json(journal_b.path(), &legacy_b);
        let settings_b = fs::read_to_string(journal_b.path().join("config/journal.json")).unwrap();
        let (tx_b, rx_b) = std::sync::mpsc::channel();
        let (rel_tx_b, rel_rx_b) = std::sync::mpsc::channel();
        let (restic_rel_tx, restic_rel_rx) = std::sync::mpsc::channel();
        let broker_b = Arc::new(StatefulBroker {
            state: Mutex::new(("TOKEN_GEN_0".into(), None, 0)),
            entered_rotate: tx_b,
            release_rotate: Mutex::new(Some(rel_rx_b)),
        });
        let cap_b = prepare(journal_b.path(), &FixedClock).unwrap();
        let broker_b1 = Arc::clone(&broker_b);
        let tb1 = std::thread::spawn(move || {
            let runner = PausingRunner {
                inner: Script {
                    outputs: RefCell::new(VecDeque::from([
                        output(0, ""),
                        output(0, r#"{"message_type":"summary","snapshot_id":"snap-b1"}"#),
                        output(0, &settings_b),
                    ])),
                    commands: RefCell::new(vec![]),
                },
                release: Mutex::new(Some(restic_rel_rx)),
            };
            let svc = BackupServices {
                runner: &runner,
                http: broker_b1.as_ref(),
                clock: &FixedClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: Some(Path::new("/fixture/bin/rclone")),
                version: "test",
                journal_maintenance: &Maintenance,
            };
            cap_b.execute(&svc)
        });
        rx_b.recv_timeout(Duration::from_secs(5)).unwrap();
        let broker_b2 = Arc::clone(&broker_b);
        let path_b = journal_b.path().to_path_buf();
        let tb2 = std::thread::spawn(move || {
            let runner = PausingRunner {
                inner: Script {
                    outputs: RefCell::new(VecDeque::from([
                        output(0, r#"[{"id":"old","current":true}]"#),
                        output(0, ""),
                        output(0, ""),
                        output(0, ""),
                    ])),
                    commands: RefCell::new(vec![]),
                },
                release: Mutex::new(None),
            };
            let svc = BackupServices {
                runner: &runner,
                http: broker_b2.as_ref(),
                clock: &FixedClock,
                restic: Some((Path::new("/fixture/bin/restic")).into()),
                rclone_path: Some(Path::new("/fixture/bin/rclone")),
                version: "test",
                journal_maintenance: &Maintenance,
            };
            crate::rotation::rotate_recovery_key(&path_b, &svc)
        });
        std::thread::sleep(Duration::from_millis(50));
        rel_tx_b.send(()).unwrap();
        let tb2_res = tb2.join().unwrap();
        assert_eq!(tb2_res.status, "ok", "tb2={tb2_res:?}");
        restic_rel_tx.send(()).unwrap();
        let tb1_res = tb1.join().unwrap();
        assert_eq!(tb1_res.status, "ok", "tb1={tb1_res:?}");
        assert_eq!(broker_b.state.lock().unwrap().2, 2);
        assert_eq!(
            solstone_core_backup::load_hosted_binding(journal_b.path())
                .unwrap()
                .broker_token,
            "TOKEN_GEN_2"
        );
    }

    #[test]
    fn legacy_upgrade_reports_binding_invalid_on_identity_mismatch_and_fails_closed_on_unreadable_config()
     {
        struct NeverCalledHttp;
        impl HttpTransport for NeverCalledHttp {
            fn execute(
                &self,
                _: &crate::hosted_runtime::HttpRequest,
            ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError>
            {
                panic!("broker must not be called when identity mismatches or config is unreadable")
            }
        }
        let runner = Script {
            outputs: RefCell::new(VecDeque::new()),
            commands: RefCell::new(vec![]),
        };
        let svc = BackupServices {
            runner: &runner,
            http: &NeverCalledHttp,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };

        // Case 1: legacy binding instance_id disagrees with link/ca -> binding_invalid.
        let (journal_mismatch, legacy) = operated_test_journal("T_OLD");
        let mismatched = HostedBinding {
            instance_id: "00000000-0000-0000-0000-000000000000".into(),
            ..legacy
        };
        write_legacy_binding_json(journal_mismatch.path(), &mismatched);
        let cap_mismatch = prepare(journal_mismatch.path(), &FixedClock).unwrap();
        let res = cap_mismatch.execute(&svc);
        assert_eq!(res.status, "error");
        assert_eq!(res.error_reason.as_deref(), Some("binding_invalid"));

        // Case 2: unreadable/corrupt config/journal.json after prepare fails closed (no rotate-token).
        let (journal_corrupt, legacy_corrupt) = operated_test_journal("T_OLD_2");
        write_legacy_binding_json(journal_corrupt.path(), &legacy_corrupt);
        let cap_corrupt = prepare(journal_corrupt.path(), &FixedClock).unwrap();
        fs::write(
            journal_corrupt.path().join("config/journal.json"),
            b"{not valid json",
        )
        .unwrap();
        let res = cap_corrupt.execute(&svc);
        assert_eq!(res.status, "error");
        assert_eq!(res.error_reason.as_deref(), Some("failed"));
    }

    #[test]
    fn post_upgrade_execute_and_hosted_runtime_retry_once_only_when_same_coordinates_rotated() {
        use std::sync::Mutex;
        struct AcceptOnly {
            expected_token: String,
            calls: Mutex<Vec<String>>,
        }
        impl HttpTransport for AcceptOnly {
            fn execute(
                &self,
                request: &crate::hosted_runtime::HttpRequest,
            ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError>
            {
                let auth = request
                    .headers
                    .iter()
                    .find(|(k, _)| k == "Authorization")
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default();
                self.calls.lock().unwrap().push(auth.clone());
                if auth == format!("Bearer {}", self.expected_token) {
                    Ok(crate::hosted_runtime::HttpResponse {
                        status: 200,
                        headers: vec![],
                        body: serde_json::to_vec(&serde_json::json!({
                            "access_key_id": "ACCESS",
                            "secret_access_key": "SECRET",
                            "session_token": "SESSION",
                            "endpoint": "https://s3.example.invalid",
                            "expires_at": "2099-01-01T00:00:00Z",
                            "recovery_verifier_protocol": 1
                        }))
                        .unwrap(),
                    })
                } else {
                    Ok(crate::hosted_runtime::HttpResponse {
                        status: 401,
                        headers: vec![],
                        body: br#"{"error":"invalid_token"}"#.to_vec(),
                    })
                }
            }
        }

        // Positive: post-upgrade execute prepared with T2, concurrent rotation writes T3 with same coordinates.
        let (journal, b2) = operated_test_journal("T2_POST");
        solstone_core_backup::save_hosted_binding(journal.path(), &b2).unwrap();
        let cap = prepare(journal.path(), &FixedClock).unwrap();
        let b3 = HostedBinding {
            broker_token: "T3_POST".into(),
            ..b2.clone()
        };
        solstone_core_backup::save_hosted_binding(journal.path(), &b3).unwrap();
        let settings = fs::read_to_string(journal.path().join("config/journal.json")).unwrap();
        let broker = AcceptOnly {
            expected_token: "T3_POST".into(),
            calls: Mutex::new(vec![]),
        };
        let runner = Script {
            outputs: RefCell::new(VecDeque::from([
                output(0, ""),
                output(0, r#"{"message_type":"summary","snapshot_id":"snap-r"}"#),
                output(0, &settings),
            ])),
            commands: RefCell::new(vec![]),
        };
        let svc = BackupServices {
            runner: &runner,
            http: &broker,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        assert_eq!(cap.execute(&svc).status, "ok");
        assert_eq!(
            *broker.calls.lock().unwrap(),
            vec!["Bearer T2_POST", "Bearer T3_POST"]
        );
        let cfg = get_backup_config(journal.path()).unwrap();
        assert_eq!(
            cfg["last_backup"]["setup_fingerprint"],
            solstone_core_backup::backup_setup_fingerprint(&cfg, Some(&b3)).unwrap()
        );

        // Positive hosted_runtime: BindingInvalid retries once with T3 and passes T3 to verifier_binding.
        let broker_rt = AcceptOnly {
            expected_token: "T3_POST".into(),
            calls: Mutex::new(vec![]),
        };
        let svc_rt = BackupServices {
            runner: &runner,
            http: &broker_rt,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        let runtime = hosted_runtime(journal.path(), &svc_rt, "maintenance", b2.clone()).unwrap();
        assert_eq!(runtime.verifier_binding, Some(b3.clone()));
        assert_eq!(
            *broker_rt.calls.lock().unwrap(),
            vec!["Bearer T2_POST", "Bearer T3_POST"]
        );

        // Negative twin: different bucket/prefix on disk MUST NOT retry.
        let foreign = HostedBinding {
            bucket: "other-bucket".into(),
            broker_token: "T4_FOREIGN".into(),
            ..b2.clone()
        };
        solstone_core_backup::save_hosted_binding(journal.path(), &foreign).unwrap();
        let broker_foreign = AcceptOnly {
            expected_token: "T4_FOREIGN".into(),
            calls: Mutex::new(vec![]),
        };
        let svc_foreign = BackupServices {
            runner: &runner,
            http: &broker_foreign,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        let err = hosted_runtime(journal.path(), &svc_foreign, "maintenance", b2.clone())
            .err()
            .unwrap();
        assert_eq!(err.reason, "binding_invalid");
        assert_eq!(
            *broker_foreign.calls.lock().unwrap(),
            vec!["Bearer T2_POST"]
        );

        // Negative twin for execute: foreign coordinates on disk after prepare must fail closed.
        solstone_core_backup::save_hosted_binding(journal.path(), &b2).unwrap();
        let cap_foreign = prepare(journal.path(), &FixedClock).unwrap();
        solstone_core_backup::save_hosted_binding(journal.path(), &foreign).unwrap();
        let broker_exec_foreign = AcceptOnly {
            expected_token: "T4_FOREIGN".into(),
            calls: Mutex::new(vec![]),
        };
        let svc_exec_foreign = BackupServices {
            runner: &runner,
            http: &broker_exec_foreign,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        let failed = cap_foreign.execute(&svc_exec_foreign);
        assert_eq!(failed.status, "error");
        assert_eq!(failed.error_reason.as_deref(), Some("binding_invalid"));
        assert_eq!(
            *broker_exec_foreign.calls.lock().unwrap(),
            vec!["Bearer T2_POST"]
        );

        // Negative twin: unchanged broker_token on disk MUST NOT retry (avoids doubling 401 alerts).
        solstone_core_backup::save_hosted_binding(journal.path(), &b2).unwrap();
        let broker_rt_same = AcceptOnly {
            expected_token: "T_REVOKED_ELSEWHERE".into(),
            calls: Mutex::new(vec![]),
        };
        let svc_rt_same = BackupServices {
            runner: &runner,
            http: &broker_rt_same,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        let err = hosted_runtime(journal.path(), &svc_rt_same, "maintenance", b2.clone())
            .err()
            .unwrap();
        assert_eq!(err.reason, "binding_invalid");
        assert_eq!(
            *broker_rt_same.calls.lock().unwrap(),
            vec!["Bearer T2_POST"]
        );

        let cap_same = prepare(journal.path(), &FixedClock).unwrap();
        let broker_exec_same = AcceptOnly {
            expected_token: "T_REVOKED_ELSEWHERE".into(),
            calls: Mutex::new(vec![]),
        };
        let svc_exec_same = BackupServices {
            runner: &runner,
            http: &broker_exec_same,
            clock: &FixedClock,
            restic: Some((Path::new("/fixture/bin/restic")).into()),
            rclone_path: Some(Path::new("/fixture/bin/rclone")),
            version: "test",
            journal_maintenance: &Maintenance,
        };
        let failed_same = cap_same.execute(&svc_exec_same);
        assert_eq!(failed_same.status, "error");
        assert_eq!(failed_same.error_reason.as_deref(), Some("binding_invalid"));
        assert_eq!(
            *broker_exec_same.calls.lock().unwrap(),
            vec!["Bearer T2_POST"]
        );
    }
}

#[cfg(test)]
#[path = "engine_credential_exclusion_tests.rs"]
mod credential_exclusion_tests;

#[cfg(all(test, feature = "full-tests"))]
#[path = "engine_copy_tests.rs"]
mod copy_tests;
