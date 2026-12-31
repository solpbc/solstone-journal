// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Recoverable host speech pack installer, per-journal fencing, stale-operation
//! cancel receipts, one-shot metered override, RAII generation leases, offline
//! notice verification, crash reconciliation, repair, and multi-journal GC.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use solstone_core_artifact_download::generation::{
    Generation, Member, collect_with_cancel, hold_use, hold_write, reusable_member_with_cancel,
};
use solstone_core_artifact_download::{
    ArchiveError, download_runtime_fetch_cancellable, retained_prefix_bytes, verify_sha256,
};
use solstone_core_assets::{
    FetchMintError, RuntimeFetchHandle, RuntimeFetchQuery, mint_runtime_fetch,
};
use solstone_core_journal_io::{
    AtomicWriteOptions, FileLock, LockError, LockOptions, hold_lock, hold_lock_checked,
    install_retained_file, is_publication_candidate_name, lock_is_held,
};
use thiserror::Error;

use crate::catalog::{
    FamilyDescriptor, MemberRole, PackMember, SpeechPackCatalog, member_basename,
};
use crate::disk::{
    DEFAULT_HEADROOM_BYTES, DiskSpaceProvider, OsDiskSpaceProvider, PackPlan, compute_pack_plan,
    compute_pack_plan_with_member_resumable, generation_structurally_complete_for_inventory,
};
use crate::paths::SpeechPackPaths;
use crate::policy::{
    InstallFailureRecord, JobRecord, JournalClaimRecord, JournalFamilyRecord, LanguageClaim,
    PublishedGenerationRef, RegistryState, RollbackActivationSnapshot, StoreError,
    UpgradeFailureRecord, lock_state, read_job_read_only, read_state_read_only, remove_job,
    update_state, write_job, write_state_locked,
};
use crate::types::{
    ActiveOperation, CancelOutcome, CancelReceipt, GenerationUseLease, HostPackReadinessState,
    HostPackSnapshot, InstalledPackGeneration, JournalScope, JournalSpeechIntent,
    MeteredConnectionState, MeteredOverride, NoticeSource, OperationKind, PackDemand,
    PackNoticeDocument, PackStorageAccounting, PackTransferEstimate, PackUpdateStatus,
    format_operation_id, parse_operation_id,
};

/// Resolve the descriptor digest a claim had previously activated, including
/// legacy `state.json` claims persisted before `activated_generation_digest` existed.
fn resolve_claim_prior_activated_digest(
    fam: Option<&JournalFamilyRecord>,
    claim: &LanguageClaim,
) -> Option<String> {
    if claim.activated_generation_digest.is_some() {
        return claim.activated_generation_digest.clone();
    }
    if !claim.desired || claim.pending_target_digest.is_some() {
        return None;
    }
    let fam = fam?;
    let active = fam.active.as_ref()?;
    if let Some(pred) = fam.predecessor.as_ref()
        && claim.operation_epoch < active.published_epoch
    {
        return Some(pred.descriptor_digest.clone());
    }
    Some(active.descriptor_digest.clone())
}

/// Record on `journal` that `demand` is served by the sealed generation `active`. Nothing about it
/// waits to be committed, so there is no earlier activation to go back to.
fn insert_installed_claim(
    journal: &mut JournalClaimRecord,
    demand: &PackDemand,
    active: PublishedGenerationRef,
    epoch: u64,
) {
    journal.claims.insert(
        demand.language_tag.clone(),
        LanguageClaim {
            family_id: demand.family_id.clone(),
            profile_id: demand.profile_id.clone(),
            desired: true,
            pending_target_digest: None,
            operation_epoch: epoch,
            pending_allow_metered_once: false,
            claim_epoch: epoch,
            activated_generation_digest: Some(active.descriptor_digest.clone()),
            pending_rollback_activation: None,
        },
    );
    journal
        .last_operation_epochs
        .insert(demand.language_tag.clone(), epoch);
    let family = journal
        .families
        .entry(demand.family_id.clone())
        .or_default();
    // Nothing new arrived, so there is nothing to announce. Left unannounced, it would be tried
    // again every minute for as long as the speech program is missing.
    *family = JournalFamilyRecord {
        active: Some(active),
        published_epoch: epoch,
        notified_epoch: epoch,
        ..JournalFamilyRecord::default()
    };
}

/// Record on `journal` that `demand` waits for the generation `digest`, clearing the last
/// cancellation and any earlier failure.
fn insert_pending_claim<'a>(
    journal: &'a mut JournalClaimRecord,
    demand: &PackDemand,
    digest: &str,
    epoch: u64,
    allow_metered_once: bool,
) -> &'a mut JournalFamilyRecord {
    let fam_snapshot = journal.families.get(&demand.family_id);
    let prior_activated_digest = journal
        .claims
        .get(&demand.language_tag)
        .filter(|c| c.family_id == demand.family_id)
        .and_then(|c| resolve_claim_prior_activated_digest(fam_snapshot, c));
    journal.claims.insert(
        demand.language_tag.clone(),
        LanguageClaim {
            family_id: demand.family_id.clone(),
            profile_id: demand.profile_id.clone(),
            desired: true,
            pending_target_digest: Some(digest.to_owned()),
            operation_epoch: epoch,
            pending_allow_metered_once: allow_metered_once,
            claim_epoch: epoch,
            activated_generation_digest: prior_activated_digest.clone(),
            pending_rollback_activation: Some(RollbackActivationSnapshot {
                for_claim_epoch: epoch,
                prior_activated_digest,
            }),
        },
    );
    journal
        .last_operation_epochs
        .insert(demand.language_tag.clone(), epoch);
    journal.last_cancel_receipts.remove(&demand.language_tag);
    let fam = journal
        .families
        .entry(demand.family_id.clone())
        .or_default();
    fam.last_install_error = None;
    fam.last_upgrade_error = None;
    fam
}

const ABORT_NONE: u8 = 0;
const ABORT_CANCELLED: u8 = 1;
const ABORT_METERED: u8 = 2;

/// Origin of an install job, used to protect explicit owner installs from
/// automatic-mode pause (`pause_automatic_family`) and transient withdrawal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobOrigin {
    AutomaticDemand,
    ExplicitInstall,
}

/// Idempotent local wake event emitted only AFTER atomic state publication.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WakeEvent {
    pub scope: JournalScope,
    pub family_id: String,
    pub generation_key: String,
    pub descriptor_digest: String,
    pub published_epoch: u64,
}

/// Summary returned by [`HostSpeechPackManager::remove_pack`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovePackReport {
    pub language_tag: String,
    pub family_id: String,
    pub remaining_languages_on_journal: usize,
    pub remaining_journals_claiming_family: usize,
    pub shared_with_other_languages: bool,
    pub shared_with_other_journals: bool,
    pub reclaimed_unique_bytes: u64,
    /// `true` when zero journals retain the family, yet physical deletion was
    /// deferred because `install.lock` or a live `GenerationUseLease` was held.
    pub deferred_reclaim: bool,
}

/// Summary returned by [`HostSpeechPackManager::gc`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GcReport {
    pub retired_generations: Vec<PathBuf>,
    pub reclaimed_unique_bytes: u64,
    pub skipped_busy_generations: usize,
}

/// Summary returned by [`HostSpeechPackManager::reclaim_failed_partials`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartialReclaimReport {
    pub removed_files: Vec<PathBuf>,
    pub reclaimed_bytes: u64,
}

/// Summary returned by [`HostSpeechPackManager::reconcile_startup`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconcileReport {
    pub cleared_stale_job: bool,
    pub cleared_stale_metered_overrides: usize,
    pub wakes_emitted: Vec<WakeEvent>,
    pub wakes_failed: usize,
}

/// Errors returned by host speech pack operations.
#[derive(Debug, Error)]
pub enum SpeechPackError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("unknown speech pack family {family_id} or profile {profile_id}")]
    UnknownPack {
        family_id: String,
        profile_id: String,
    },
    #[error("speech pack {family_id} revision {revision} is withdrawn in this release")]
    Withdrawn { family_id: String, revision: String },
    #[error("speech pack fetch is not admitted on this target: {0}")]
    MintRefused(FetchMintError),
    #[error("minted fetch handle pin mismatch for {origin_key}")]
    MintPinMismatch { origin_key: String },
    #[error("speech pack is opted out by journal intent")]
    Suppressed,
    #[error("metered network blocks transfer without one-shot override")]
    MeteredBlocked,
    #[error("insufficient disk space: needs {required} bytes, {available} available")]
    LowDisk { required: u64, available: u64 },
    #[error("another speech pack operation or active reader holds the lock: {0}")]
    Busy(String),
    #[error("operation cancelled")]
    Cancelled,
    #[error("speech pack integrity failure: {0}")]
    Integrity(String),
    #[error("speech pack readiness probe failed: {0}")]
    ProbeFailed(String),
    #[error("download failed for {filename}: {detail}")]
    Download { filename: String, detail: String },
    #[error("no compatible predecessor generation is available for {family_id}")]
    NoCompatiblePredecessor { family_id: String },
    #[error("invalid operation_id: {0}")]
    InvalidOperationId(String),
    #[error("speech pack I/O error: {0}")]
    Io(#[from] io::Error),
}

impl SpeechPackError {
    #[must_use]
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::Store(StoreError::UnsupportedFutureSchema(_)) => "unsupported_schema",
            Self::Store(StoreError::CorruptState { .. }) => "corrupt_state",
            Self::Store(_) => "state_io_error",
            Self::UnknownPack { .. } => "unknown_pack",
            Self::Withdrawn { .. } => "pack_withdrawn",
            Self::MintRefused(_) => "target_unsupported",
            Self::MintPinMismatch { .. } => "mint_pin_mismatch",
            Self::Suppressed => "journal_opted_out",
            Self::MeteredBlocked => "metered_connection",
            Self::LowDisk { .. } => "low_disk",
            Self::Busy(_) => "busy",
            Self::Cancelled => "cancelled",
            Self::Integrity(_) => "hash_mismatch",
            Self::ProbeFailed(_) => "readiness_probe_failed",
            Self::Download { .. } => "download_failed",
            Self::NoCompatiblePredecessor { .. } => "no_compatible_predecessor",
            Self::InvalidOperationId(_) => "invalid_request_value",
            Self::Io(_) => "io_error",
        }
    }

    #[must_use]
    fn to_readiness_state(&self) -> HostPackReadinessState {
        match self {
            Self::Integrity(_) | Self::MintPinMismatch { .. } => {
                HostPackReadinessState::FailedIntegrity
            }
            Self::ProbeFailed(_) => HostPackReadinessState::FailedRuntime,
            Self::LowDisk { .. } => HostPackReadinessState::LowDisk,
            Self::MeteredBlocked => HostPackReadinessState::MeteredHold,
            Self::Download { .. } | Self::Io(_) => HostPackReadinessState::OfflineRetrying,
            Self::Withdrawn { .. } | Self::MintRefused(_) | Self::UnknownPack { .. } => {
                HostPackReadinessState::TargetUnsupported
            }
            Self::Suppressed => HostPackReadinessState::Suppressed,
            _ => HostPackReadinessState::Unknown,
        }
    }
}

/// Authority that mints `RuntimeFetchHandle`s for catalog members.
pub trait FetchAuthority: Send + Sync {
    fn mint_member(
        &self,
        unit: &str,
        member: &PackMember,
    ) -> Result<RuntimeFetchHandle, SpeechPackError>;
}

/// Default production authority backed strictly by `solstone_core_assets::mint_runtime_fetch`.
/// Fails closed with `FetchMintError::NotFetched` when a pack is dark / uncataloged.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProductionFetchAuthority;

impl FetchAuthority for ProductionFetchAuthority {
    fn mint_member(
        &self,
        unit: &str,
        member: &PackMember,
    ) -> Result<RuntimeFetchHandle, SpeechPackError> {
        let handle = mint_runtime_fetch(&RuntimeFetchQuery {
            origin_key: Some(&member.origin_key),
            ..RuntimeFetchQuery::default()
        })
        .map_err(SpeechPackError::MintRefused)?;
        if handle.unit() != unit
            || handle.origin_key() != member.origin_key
            || handle.sha256() != member.sha256
            || handle.size_bytes() != member.size_bytes
        {
            return Err(SpeechPackError::MintPinMismatch {
                origin_key: member.origin_key.clone(),
            });
        }
        Ok(handle)
    }
}

/// Test-only fetch authority minting handles via `solstone_core_assets::runtime_fetch_handle_fixture`.
#[cfg(feature = "runtime-fetch-test")]
#[derive(Clone, Debug, Default)]
pub struct FixtureFetchAuthority {
    admitted_origin_keys: Option<BTreeSet<String>>,
}

#[cfg(feature = "runtime-fetch-test")]
impl FixtureFetchAuthority {
    #[must_use]
    pub fn allow_all() -> Self {
        Self {
            admitted_origin_keys: None,
        }
    }

    #[must_use]
    pub fn allow_only(keys: impl IntoIterator<Item = String>) -> Self {
        Self {
            admitted_origin_keys: Some(keys.into_iter().collect()),
        }
    }
}

#[cfg(feature = "runtime-fetch-test")]
impl FetchAuthority for FixtureFetchAuthority {
    fn mint_member(
        &self,
        unit: &str,
        member: &PackMember,
    ) -> Result<RuntimeFetchHandle, SpeechPackError> {
        if let Some(allowed) = &self.admitted_origin_keys
            && !allowed.contains(&member.origin_key)
        {
            return Err(SpeechPackError::MintRefused(FetchMintError::NotFetched));
        }
        let unit_s: &'static str = Box::leak(unit.to_owned().into_boxed_str());
        let key_s: &'static str = Box::leak(member.origin_key.clone().into_boxed_str());
        let sha_s: &'static str = Box::leak(member.sha256.clone().into_boxed_str());
        Ok(solstone_core_assets::runtime_fetch_handle_fixture(
            unit_s,
            key_s,
            sha_s,
            member.size_bytes,
        ))
    }
}

/// Transport invoking `solstone_core_artifact_download::download_runtime_fetch_cancellable`.
pub trait FetchTransport: Send + Sync {
    fn download_cancellable(
        &self,
        handle: &RuntimeFetchHandle,
        destination: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, ArchiveError>;
}

/// Production transport calling `download_runtime_fetch_cancellable` directly.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProductionFetchTransport;

impl FetchTransport for ProductionFetchTransport {
    fn download_cancellable(
        &self,
        handle: &RuntimeFetchHandle,
        destination: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, ArchiveError> {
        download_runtime_fetch_cancellable(handle, destination, progress, cancelled)
    }
}

/// Test-only loopback transport that propagates owned `RuntimeFetchLoopback`
/// into every calling thread (including background worker threads spawned by
/// `ensure_demand` / `start_install`).
#[cfg(feature = "runtime-fetch-test")]
#[derive(Clone, Debug)]
pub struct LoopbackFetchTransport {
    loopback: solstone_core_artifact_download::RuntimeFetchLoopback,
}

#[cfg(feature = "runtime-fetch-test")]
impl LoopbackFetchTransport {
    #[must_use]
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            loopback: solstone_core_artifact_download::RuntimeFetchLoopback {
                base_url: base_url.into(),
                allowed_hosts: vec!["127.0.0.1".to_owned()],
                allow_http: true,
            },
        }
    }
}

#[cfg(feature = "runtime-fetch-test")]
impl FetchTransport for LoopbackFetchTransport {
    fn download_cancellable(
        &self,
        handle: &RuntimeFetchHandle,
        destination: &Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, ArchiveError> {
        solstone_core_artifact_download::with_runtime_fetch_loopback(self.loopback.clone(), || {
            download_runtime_fetch_cancellable(handle, destination, progress, cancelled)
        })
    }
}

/// Staged generation verification probe executed before sealing and publishing.
pub trait PackReadinessProbe: Send + Sync {
    fn verify_staged(&self, descriptor: &FamilyDescriptor, staged_dir: &Path)
    -> Result<(), String>;
}

/// Default structural & notice probe verifying `NOTICE.txt` and declared members.
#[derive(Clone, Copy, Debug, Default)]
pub struct StructuralNoticeProbe;

impl PackReadinessProbe for StructuralNoticeProbe {
    fn verify_staged(
        &self,
        descriptor: &FamilyDescriptor,
        staged_dir: &Path,
    ) -> Result<(), String> {
        if descriptor.notice_is_compiled_in() {
            return Ok(());
        }
        let notice = descriptor
            .members
            .iter()
            .find(|m| m.role == MemberRole::Notice && m.filename == "NOTICE.txt")
            .ok_or_else(|| "descriptor missing NOTICE.txt".to_owned())?;
        let notice_path = staged_dir.join(&notice.filename);
        let meta = fs::symlink_metadata(&notice_path)
            .map_err(|err| format!("missing NOTICE.txt: {err}"))?;
        if !meta.is_file() || meta.file_type().is_symlink() || meta.len() != notice.size_bytes {
            return Err("NOTICE.txt size or file type mismatch".to_owned());
        }
        verify_sha256(&notice_path, &notice.sha256)
            .map_err(|err| format!("NOTICE.txt digest mismatch: {err}"))?;
        Ok(())
    }
}

/// Idempotent local wake callback triggered ONLY after durable state publication.
pub trait WakeSink: Send + Sync {
    fn notify_route_ready(&self, event: &WakeEvent) -> Result<(), String>;
}

/// No-op wake sink used when no routing wake subscriber is attached.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopWakeSink;

impl WakeSink for NoopWakeSink {
    fn notify_route_ready(&self, _event: &WakeEvent) -> Result<(), String> {
        Ok(())
    }
}

/// Live OS metered-network observer injected by the host OS adapter.
pub trait NetworkMeteredProvider: Send + Sync {
    fn metered_state(&self) -> MeteredConnectionState;
    fn metered_detection_supported(&self) -> bool {
        self.metered_state() != MeteredConnectionState::Unknown
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StaticMeteredProvider(pub MeteredConnectionState);

impl Default for StaticMeteredProvider {
    fn default() -> Self {
        Self(MeteredConnectionState::Unknown)
    }
}

impl NetworkMeteredProvider for StaticMeteredProvider {
    fn metered_state(&self) -> MeteredConnectionState {
        self.0
    }
}

/// Injectable filesystem staging primitives (allowing tests to exercise hard-link
/// `Unsupported` fallback and deterministic mid-write `StorageFull` faults).
pub trait FileStageOps: Send + Sync {
    fn hard_links_proved(&self) -> bool {
        false
    }
    fn hard_link(&self, src: &Path, dst: &Path) -> io::Result<()> {
        fs::hard_link(src, dst)
    }
    /// The copy is on disk when this returns: what it was made from may be deleted next.
    fn copy_file(&self, src: &Path, dst: &Path) -> io::Result<u64> {
        let copied = fs::copy(src, dst)?;
        // Windows flushes only a file opened for writing.
        fs::OpenOptions::new().write(true).open(dst)?.sync_all()?;
        Ok(copied)
    }
    fn move_retained(&self, src: &Path, dst: &Path) -> io::Result<()> {
        install_retained_file(src, dst, AtomicWriteOptions::default())
            .map_err(|err| io::Error::other(err.to_string()))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OsFileStageOps;

impl FileStageOps for OsFileStageOps {}

/// Builder/configuration for [`HostSpeechPackManager`].
pub struct HostSpeechPackConfig {
    pub paths: SpeechPackPaths,
    pub scope: JournalScope,
    pub catalog: SpeechPackCatalog,
    pub runtime_bytes: Option<u64>,
    pub headroom_bytes: u64,
    pub install_lock_timeout: Duration,
    pub fetch_authority: Arc<dyn FetchAuthority>,
    pub fetch_transport: Arc<dyn FetchTransport>,
    pub readiness_probe: Arc<dyn PackReadinessProbe>,
    pub wake_sink: Arc<dyn WakeSink>,
    pub metered_provider: Arc<dyn NetworkMeteredProvider>,
    pub disk_provider: Arc<dyn DiskSpaceProvider>,
    pub stage_ops: Arc<dyn FileStageOps>,
}

impl HostSpeechPackConfig {
    #[must_use]
    pub fn new(paths: SpeechPackPaths, scope: JournalScope, catalog: SpeechPackCatalog) -> Self {
        Self {
            paths,
            scope,
            catalog,
            runtime_bytes: None,
            headroom_bytes: DEFAULT_HEADROOM_BYTES,
            install_lock_timeout: Duration::from_secs(600),
            fetch_authority: Arc::new(ProductionFetchAuthority),
            fetch_transport: Arc::new(ProductionFetchTransport),
            readiness_probe: Arc::new(StructuralNoticeProbe),
            wake_sink: Arc::new(NoopWakeSink),
            metered_provider: Arc::new(StaticMeteredProvider(MeteredConnectionState::Unknown)),
            disk_provider: Arc::new(OsDiskSpaceProvider),
            stage_ops: Arc::new(OsFileStageOps),
        }
    }
}

/// Cadence for advisory `<cache_root>/job.json` persistence during active transfers.
/// In-process observers read live memory progress on every chunk, while disk checkpoints
/// flush at job start, member boundaries, genuine prefix resets, phase transitions, and
/// at most once per second mid-member.
pub(crate) const JOB_PROGRESS_PERSIST_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub(crate) struct JobProgressTracker {
    interval: Duration,
    last_attempt_at: Instant,
    last_persisted_bytes: Option<u64>,
    last_write_failed: bool,
}

impl JobProgressTracker {
    pub(crate) fn new(
        interval: Duration,
        now: Instant,
        initial_bytes: u64,
        initial_write_ok: bool,
    ) -> Self {
        Self {
            interval,
            last_attempt_at: now,
            last_persisted_bytes: initial_write_ok.then_some(initial_bytes),
            last_write_failed: !initial_write_ok,
        }
    }

    #[must_use]
    pub(crate) fn should_persist(
        &self,
        now: Instant,
        current_bytes: u64,
        member_complete: bool,
    ) -> bool {
        let elapsed = now.saturating_duration_since(self.last_attempt_at);
        if self.last_write_failed {
            // Back off after an advisory write failure (including at job start or on a
            // prefix-drop reset) so transient filesystem contention cannot trigger a
            // per-chunk retry storm, then retry once `interval` elapses or on member completion.
            return member_complete || elapsed >= self.interval;
        }
        let Some(last_bytes) = self.last_persisted_bytes else {
            return member_complete || elapsed >= self.interval;
        };
        if current_bytes == last_bytes {
            return false;
        }
        if current_bytes < last_bytes {
            // Genuine prefix loss (for example, an HTTP 200 OK fallback after Range):
            // persist immediately once so cross-process observers do not stay pinned at
            // a stale higher byte count.
            return true;
        }
        member_complete || elapsed >= self.interval
    }

    pub(crate) fn record_attempt(&mut self, now: Instant, current_bytes: u64, write_ok: bool) {
        self.last_attempt_at = now;
        if write_ok {
            self.last_persisted_bytes = Some(current_bytes);
            self.last_write_failed = false;
        } else {
            self.last_write_failed = true;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActiveJobPhase {
    Downloading,
    Verifying,
}

impl ActiveJobPhase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Downloading => "downloading",
            Self::Verifying => "verifying",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ActiveJobProgress {
    pub(crate) phase: ActiveJobPhase,
    pub(crate) bytes_received: Option<u64>,
}

pub(crate) struct ActiveJob {
    origin: Mutex<JobOrigin>,
    cancel: AtomicBool,
    progress: Mutex<ActiveJobProgress>,
    result: Mutex<Option<Result<HostPackSnapshot, SpeechPackError>>>,
    done_cv: Condvar,
}

impl ActiveJob {
    pub(crate) fn new(origin: JobOrigin) -> Self {
        Self {
            origin: Mutex::new(origin),
            cancel: AtomicBool::new(false),
            progress: Mutex::new(ActiveJobProgress {
                phase: ActiveJobPhase::Downloading,
                bytes_received: None,
            }),
            result: Mutex::new(None),
            done_cv: Condvar::new(),
        }
    }

    pub(crate) fn set_downloading(&self, bytes_received: u64) {
        let mut guard = self.progress.lock().expect("lock job progress");
        guard.phase = ActiveJobPhase::Downloading;
        guard.bytes_received = Some(bytes_received);
    }

    pub(crate) fn set_verifying(&self, bytes_received: u64) {
        let mut guard = self.progress.lock().expect("lock job progress");
        guard.phase = ActiveJobPhase::Verifying;
        guard.bytes_received = Some(bytes_received);
    }

    #[must_use]
    pub(crate) fn snapshot_progress(&self) -> ActiveJobProgress {
        *self.progress.lock().expect("lock job progress")
    }

    fn upgrade_origin(&self, origin: JobOrigin) {
        if origin == JobOrigin::ExplicitInstall {
            *self.origin.lock().expect("lock job origin") = JobOrigin::ExplicitInstall;
        }
    }

    fn current_origin(&self) -> JobOrigin {
        *self.origin.lock().expect("lock job origin")
    }

    fn complete(&self, outcome: Result<HostPackSnapshot, SpeechPackError>) {
        let mut guard = self.result.lock().expect("lock job result");
        *guard = Some(outcome);
        self.done_cv.notify_all();
    }

    fn wait(&self) -> Result<HostPackSnapshot, SpeechPackError> {
        let mut guard = self.result.lock().expect("lock job result");
        while guard.is_none() {
            guard = self.done_cv.wait(guard).expect("wait job condvar");
        }
        match guard.as_ref().expect("result set") {
            Ok(snapshot) => Ok(snapshot.clone()),
            Err(err) => Err(clone_error(err)),
        }
    }
}

fn clone_error(err: &SpeechPackError) -> SpeechPackError {
    match err {
        SpeechPackError::Store(StoreError::UnsupportedFutureSchema(v)) => {
            SpeechPackError::Store(StoreError::UnsupportedFutureSchema(*v))
        }
        SpeechPackError::Store(StoreError::CorruptState { path, detail }) => {
            SpeechPackError::Store(StoreError::CorruptState {
                path: path.clone(),
                detail: detail.clone(),
            })
        }
        SpeechPackError::Store(StoreError::Lock(s)) => {
            SpeechPackError::Store(StoreError::Lock(s.clone()))
        }
        SpeechPackError::Store(StoreError::Io(e)) => {
            SpeechPackError::Store(StoreError::Io(io::Error::new(e.kind(), e.to_string())))
        }
        SpeechPackError::UnknownPack {
            family_id,
            profile_id,
        } => SpeechPackError::UnknownPack {
            family_id: family_id.clone(),
            profile_id: profile_id.clone(),
        },
        SpeechPackError::Withdrawn {
            family_id,
            revision,
        } => SpeechPackError::Withdrawn {
            family_id: family_id.clone(),
            revision: revision.clone(),
        },
        SpeechPackError::MintRefused(e) => SpeechPackError::MintRefused(*e),
        SpeechPackError::MintPinMismatch { origin_key } => SpeechPackError::MintPinMismatch {
            origin_key: origin_key.clone(),
        },
        SpeechPackError::Suppressed => SpeechPackError::Suppressed,
        SpeechPackError::MeteredBlocked => SpeechPackError::MeteredBlocked,
        SpeechPackError::LowDisk {
            required,
            available,
        } => SpeechPackError::LowDisk {
            required: *required,
            available: *available,
        },
        SpeechPackError::Busy(s) => SpeechPackError::Busy(s.clone()),
        SpeechPackError::Cancelled => SpeechPackError::Cancelled,
        SpeechPackError::Integrity(s) => SpeechPackError::Integrity(s.clone()),
        SpeechPackError::ProbeFailed(s) => SpeechPackError::ProbeFailed(s.clone()),
        SpeechPackError::Download { filename, detail } => SpeechPackError::Download {
            filename: filename.clone(),
            detail: detail.clone(),
        },
        SpeechPackError::NoCompatiblePredecessor { family_id } => {
            SpeechPackError::NoCompatiblePredecessor {
                family_id: family_id.clone(),
            }
        }
        SpeechPackError::InvalidOperationId(s) => SpeechPackError::InvalidOperationId(s.clone()),
        SpeechPackError::Io(e) => SpeechPackError::Io(io::Error::new(e.kind(), e.to_string())),
    }
}

/// What [`HostSpeechPackManager::admit_demand`] does once a claim is durable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AfterClaim {
    StartTransfer,
    LeaveToHost,
}

type ClaimantMap = BTreeMap<JournalScope, BTreeMap<String, BTreeMap<String, BTreeSet<String>>>>;

#[cfg(all(test, feature = "full-tests", feature = "runtime-fetch-test"))]
pub(crate) type JobWriteObserver = Arc<dyn Fn(&JobRecord) -> Option<io::Error> + Send + Sync>;

struct ManagerShared {
    paths: SpeechPackPaths,
    catalog: SpeechPackCatalog,
    runtime_bytes: Option<u64>,
    headroom_bytes: u64,
    install_lock_timeout: Duration,
    fetch_authority: Arc<dyn FetchAuthority>,
    fetch_transport: Arc<dyn FetchTransport>,
    readiness_probe: Arc<dyn PackReadinessProbe>,
    wake_sink: Arc<dyn WakeSink>,
    metered_provider: Arc<dyn NetworkMeteredProvider>,
    disk_provider: Arc<dyn DiskSpaceProvider>,
    stage_ops: Arc<dyn FileStageOps>,
    claimants: Mutex<ClaimantMap>,
    active_jobs: Mutex<HashMap<(String, String), Arc<ActiveJob>>>,
    worker_threads: Mutex<Vec<thread::JoinHandle<()>>>,
    cleanup_attempted: AtomicBool,
    shutting_down: AtomicBool,
    #[cfg(feature = "runtime-fetch-test")]
    after_spawn_hook: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    #[cfg(all(test, feature = "full-tests", feature = "runtime-fetch-test"))]
    job_write_observer: Mutex<Option<JobWriteObserver>>,
}

/// Host speech pack lifecycle manager (`Send + Sync` on Unix and Windows).
///
/// Bound to one opaque [`JournalScope`]; call [`with_journal_scope`](Self::with_journal_scope)
/// to create a sibling handle for another journal in the same process sharing
/// in-process transfer deduplication while fencing all durable claims, generation
/// pointers, operation epochs, and wake watermarks independently.
///
/// Construction, [`probe`](Self::probe), [`plan`](Self::plan),
/// [`storage_accounting`](Self::storage_accounting),
/// [`total_disk_used_bytes`](Self::total_disk_used_bytes), and
/// [`read_notices`](Self::read_notices) perform zero filesystem mutations.
#[derive(Clone)]
pub struct HostSpeechPackManager {
    shared: Arc<ManagerShared>,
    scope: JournalScope,
}

impl HostSpeechPackManager {
    /// Construct a manager without touching the filesystem or network.
    #[must_use]
    pub fn new(config: HostSpeechPackConfig) -> Self {
        Self {
            shared: Arc::new(ManagerShared {
                paths: config.paths,
                catalog: config.catalog,
                runtime_bytes: config.runtime_bytes,
                headroom_bytes: config.headroom_bytes,
                install_lock_timeout: config.install_lock_timeout,
                fetch_authority: config.fetch_authority,
                fetch_transport: config.fetch_transport,
                readiness_probe: config.readiness_probe,
                wake_sink: config.wake_sink,
                metered_provider: config.metered_provider,
                disk_provider: config.disk_provider,
                stage_ops: config.stage_ops,
                claimants: Mutex::new(BTreeMap::new()),
                active_jobs: Mutex::new(HashMap::new()),
                worker_threads: Mutex::new(Vec::new()),
                cleanup_attempted: AtomicBool::new(false),
                shutting_down: AtomicBool::new(false),
                #[cfg(feature = "runtime-fetch-test")]
                after_spawn_hook: Mutex::new(None),
                #[cfg(all(test, feature = "full-tests", feature = "runtime-fetch-test"))]
                job_write_observer: Mutex::new(None),
            }),
            scope: config.scope,
        }
    }

    /// Return a handle sharing the same underlying host cache/active-job pool
    /// fenced to a different `(installation_id, journal_id)` scope.
    #[must_use]
    pub fn with_journal_scope(&self, scope: JournalScope) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
            scope,
        }
    }

    #[must_use]
    pub fn paths(&self) -> &SpeechPackPaths {
        &self.shared.paths
    }

    #[must_use]
    pub fn scope(&self) -> &JournalScope {
        &self.scope
    }

    #[must_use]
    pub fn catalog(&self) -> &SpeechPackCatalog {
        &self.shared.catalog
    }

    /// Count active in-process transient claimants registered by THIS journal for `(family_id, profile_id)`.
    #[must_use]
    pub fn active_claimant_count(&self, family_id: &str, profile_id: &str) -> usize {
        self.shared
            .claimants
            .lock()
            .expect("lock claimants")
            .get(&self.scope)
            .and_then(|fams| fams.get(family_id))
            .and_then(|profiles| profiles.get(profile_id))
            .map_or(0, BTreeSet::len)
    }

    /// Count active in-process transient claimants registered by THIS journal across all profiles of `family_id`.
    #[must_use]
    pub fn active_family_claimant_count(&self, family_id: &str) -> usize {
        self.shared
            .claimants
            .lock()
            .expect("lock claimants")
            .get(&self.scope)
            .and_then(|fams| fams.get(family_id))
            .map_or(0, |profiles| profiles.values().map(BTreeSet::len).sum())
    }

    /// Pure read-only, offline plan calculation (never mutates `state_root` or `cache_root`).
    pub fn plan(&self, demand: &PackDemand) -> Result<PackPlan, SpeechPackError> {
        let descriptor = self.resolve_descriptor(demand)?;
        Ok(compute_pack_plan(
            &self.shared.paths,
            descriptor,
            self.shared.runtime_bytes,
            self.shared.headroom_bytes,
            self.shared.stage_ops.hard_links_proved(),
            self.shared.disk_provider.as_ref(),
            None,
        ))
    }

    /// Pure read-only storage and sharing accounting for one language on THIS journal.
    ///
    /// Unclaimed journals always see `installed_bytes == 0`, `reclaimable_bytes == 0`,
    /// `shared_with_other_languages == false`, `shared_with_other_journals == false`,
    /// and `rollback_available == false` (zero foreign journal disclosure).
    pub fn storage_accounting(
        &self,
        demand: &PackDemand,
    ) -> Result<PackStorageAccounting, SpeechPackError> {
        let state = read_state_read_only(&self.shared.paths)?;
        let descriptor = self.resolve_descriptor(demand)?;
        let plan = compute_pack_plan(
            &self.shared.paths,
            descriptor,
            self.shared.runtime_bytes,
            self.shared.headroom_bytes,
            self.shared.stage_ops.hard_links_proved(),
            self.shared.disk_provider.as_ref(),
            None,
        );
        Ok(self.compute_storage_accounting(demand, descriptor, &state, &plan))
    }

    /// Pure read-only total unique physical disk bytes held by THIS journal across
    /// all claimed speech-pack families (deduplicated across shared weights).
    pub fn total_disk_used_bytes(&self) -> Result<u64, SpeechPackError> {
        let state = read_state_read_only(&self.shared.paths)?;
        let Some(journal) = state.journal(&self.scope) else {
            return Ok(0);
        };
        let mut unique_members: BTreeSet<(String, u64)> = BTreeSet::new();
        for (family_id, fam_rec) in &journal.families {
            if !journal.has_desired_claim_for_family(family_id) {
                continue;
            }
            self.collect_journal_family_members(fam_rec, &mut unique_members);
        }
        Ok(unique_members.iter().map(|(_, sz)| *sz).sum())
    }

    /// Pure read-only offline attribution and license notice reader.
    ///
    /// When THIS journal claims `demand.language_tag` and holds an admitted active
    /// generation, reads `<gen_dir>/NOTICE.txt` (plain non-symlink file) and
    /// verifies its exact size and SHA-256 against the active generation's pinned
    /// inventory (failing closed with `Integrity` on any modification). When not
    /// installed on this journal, returns the catalog's embedded `NOTICE.txt`.
    pub fn read_notices(&self, demand: &PackDemand) -> Result<PackNoticeDocument, SpeechPackError> {
        let state = read_state_read_only(&self.shared.paths)?;
        let descriptor = self.resolve_descriptor(demand)?;

        if !descriptor.notice_is_compiled_in()
            && let Some(journal) = state.journal(&self.scope)
            && journal.has_desired_claim_for_language(&demand.language_tag, &demand.family_id)
            && let Some(active) = journal
                .families
                .get(&demand.family_id)
                .and_then(|fam| fam.active.as_ref())
            && !self.shared.catalog.is_withdrawn(
                &active.family_id,
                &active.revision,
                &active.descriptor_digest,
            )
        {
            let inv = active.to_artifact_generation()?;
            let gen_dir = inv.directory(&self.shared.paths.generations_root());
            let notice_member = active
                .members
                .iter()
                .find(|m| m.file == "NOTICE.txt")
                .ok_or_else(|| {
                    SpeechPackError::Integrity(
                        "installed generation inventory missing NOTICE.txt".to_owned(),
                    )
                })?;
            let notice_path = gen_dir.join(&notice_member.file);
            let meta = fs::symlink_metadata(&notice_path).map_err(|err| {
                SpeechPackError::Integrity(format!("installed NOTICE.txt unreadable: {err}"))
            })?;
            if !meta.is_file()
                || meta.file_type().is_symlink()
                || meta.len() != notice_member.size_bytes
            {
                return Err(SpeechPackError::Integrity(
                    "installed NOTICE.txt size or file type mismatch".to_owned(),
                ));
            }
            verify_sha256(&notice_path, &notice_member.sha256).map_err(|err| {
                SpeechPackError::Integrity(format!("installed NOTICE.txt digest mismatch: {err}"))
            })?;
            let text = fs::read_to_string(&notice_path).map_err(|err| {
                SpeechPackError::Integrity(format!("installed NOTICE.txt invalid UTF-8: {err}"))
            })?;
            return Ok(PackNoticeDocument {
                language_tag: demand.language_tag.clone(),
                family_id: demand.family_id.clone(),
                source: NoticeSource::InstalledGeneration,
                sha256: notice_member.sha256.clone(),
                size_bytes: notice_member.size_bytes,
                text,
            });
        }

        let embedded = crate::catalog::SpeechPackCatalog::embedded_notice_bytes(&demand.family_id)
            .ok_or_else(|| {
                SpeechPackError::Integrity(
                    "embedded catalog NOTICE.txt missing for family".to_owned(),
                )
            })?;
        let embedded_sha = {
            use sha2::{Digest, Sha256};
            let digest = Sha256::digest(embedded);
            let mut hex = String::with_capacity(64);
            for byte in digest {
                use std::fmt::Write as _;
                let _ = write!(&mut hex, "{byte:02x}");
            }
            hex
        };
        let agrees = descriptor.notice_is_compiled_in()
            || descriptor.members.iter().any(|m| {
                m.role == MemberRole::Notice
                    && m.filename == "NOTICE.txt"
                    && m.size_bytes == embedded.len() as u64
                    && m.sha256 == embedded_sha
            });
        if !agrees {
            return Err(SpeechPackError::Integrity(
                "embedded catalog NOTICE.txt does not match descriptor pin".to_owned(),
            ));
        }
        let text = String::from_utf8(embedded.to_vec()).map_err(|err| {
            SpeechPackError::Integrity(format!("embedded NOTICE.txt invalid UTF-8: {err}"))
        })?;
        Ok(PackNoticeDocument {
            language_tag: demand.language_tag.clone(),
            family_id: demand.family_id.clone(),
            source: NoticeSource::CatalogEmbedded,
            sha256: embedded_sha,
            size_bytes: embedded.len() as u64,
            text,
        })
    }

    /// Pure read-only host readiness probe.
    ///
    /// NEVER creates `state_root`, `cache_root`, or any `.lock` sidecars, NEVER
    /// mutates host state, NEVER initiates downloads, and NEVER hashes
    /// multi-hundred-MB payloads on GET paths.
    #[must_use]
    pub fn probe(&self, demand: &PackDemand, intent: JournalSpeechIntent) -> HostPackSnapshot {
        let metered = self.shared.metered_provider.metered_state();
        let metered_supported = self.shared.metered_provider.metered_detection_supported();
        // Linearization order: snapshot in-process `active_jobs` FIRST, then read
        // `state.json` SECOND. Because `run_install_job_and_finalize` commits terminal
        // `state.json` (clearing `pending_target_digest`) BEFORE removing from
        // `active_jobs`, this guarantees we never miss an active job AND never
        // project a stale `Downloading` state over a committed terminal result.
        let in_process_jobs = self.snapshot_in_process_jobs();
        let state = match read_state_read_only(&self.shared.paths) {
            Ok(state) => state,
            Err(StoreError::UnsupportedFutureSchema(_)) => {
                return self.unknown_snapshot(
                    metered,
                    metered_supported,
                    "unsupported_future_schema",
                    self.try_offline_transfer(demand, None),
                );
            }
            Err(_) => {
                return self.unknown_snapshot(
                    metered,
                    metered_supported,
                    "corrupt_state",
                    self.try_offline_transfer(demand, None),
                );
            }
        };

        self.build_snapshot_from_state(
            demand,
            intent,
            &state,
            &in_process_jobs,
            metered,
            metered_supported,
        )
    }

    /// Non-blocking first-use automatic demand: admit it, then start or join the transfer.
    ///
    /// For a long-lived host. A process that may exit before a transfer finishes uses
    /// [`claim_demand`](Self::claim_demand).
    pub fn ensure_demand(
        &self,
        demand: &PackDemand,
        intent: JournalSpeechIntent,
        claimant_id: &str,
    ) -> HostPackSnapshot {
        self.admit_demand(demand, intent, claimant_id, AfterClaim::StartTransfer)
    }

    /// Admit automatic demand exactly as [`ensure_demand`](Self::ensure_demand) does, but leave
    /// the transfer to a long-lived host.
    ///
    /// For an eligible demand, saves THIS journal's claim and pending target digest, and a host's
    /// next reconcile starts the transfer. If the save fails, the snapshot can read the same as
    /// a success, so a caller that needs to know checks for the pending claim. An already sealed
    /// generation is bound locally. Never creates a job or a thread and never uses the network.
    pub fn claim_demand(
        &self,
        demand: &PackDemand,
        intent: JournalSpeechIntent,
        claimant_id: &str,
    ) -> HostPackSnapshot {
        self.admit_demand(demand, intent, claimant_id, AfterClaim::LeaveToHost)
    }

    /// The one admission path for automatic demand.
    ///
    /// Evaluates all admission gates (`intent.opted_out`, `intent.auto_download`,
    /// `metered`, `low_disk`, `target_unsupported`, already-`Ready`, corrupt/future
    /// `state.json`) BEFORE registering any claimant or writing to disk.
    ///
    /// When the exact target generation is already sealed on disk locally (e.g.
    /// from another journal or sibling language), binds THIS journal's durable
    /// claim under `install.lock` with zero network traffic (even on a metered
    /// network). Otherwise synchronously commits THIS journal's durable claim, and only
    /// then, for [`AfterClaim::StartTransfer`], spawns/attaches a non-blocking background
    /// transfer job.
    fn admit_demand(
        &self,
        demand: &PackDemand,
        intent: JournalSpeechIntent,
        claimant_id: &str,
        after_claim: AfterClaim,
    ) -> HostPackSnapshot {
        let metered = self.shared.metered_provider.metered_state();
        let metered_supported = self.shared.metered_provider.metered_detection_supported();
        let in_process_jobs = self.snapshot_in_process_jobs();
        let state = match read_state_read_only(&self.shared.paths) {
            Ok(state) => state,
            Err(StoreError::UnsupportedFutureSchema(_)) => {
                return self.unknown_snapshot(
                    metered,
                    metered_supported,
                    "unsupported_future_schema",
                    self.try_offline_transfer(demand, None),
                );
            }
            Err(_) => {
                return self.unknown_snapshot(
                    metered,
                    metered_supported,
                    "corrupt_state",
                    self.try_offline_transfer(demand, None),
                );
            }
        };

        let snapshot = self.build_snapshot_from_state(
            demand,
            intent,
            &state,
            &in_process_jobs,
            metered,
            metered_supported,
        );
        match snapshot.state {
            // Already usable on this journal, or refused by intent/target/disk/metering/error:
            // leave zero phantom claimants and perform zero disk writes.
            HostPackReadinessState::Ready
            | HostPackReadinessState::Suppressed
            | HostPackReadinessState::NotInstalledManual
            | HostPackReadinessState::MeteredHold
            | HostPackReadinessState::LowDisk
            | HostPackReadinessState::TargetUnsupported
            | HostPackReadinessState::LaneDisabled
            | HostPackReadinessState::HostedUnavailable
            | HostPackReadinessState::FailedIntegrity
            | HostPackReadinessState::FailedRuntime
            | HostPackReadinessState::Unknown => return snapshot,
            HostPackReadinessState::Downloading | HostPackReadinessState::Verifying => {
                self.register_claimant_in_memory(demand, claimant_id);
                return snapshot;
            }
            HostPackReadinessState::NotInstalledAuto | HostPackReadinessState::OfflineRetrying => {}
        }

        let Ok(descriptor) = self.resolve_descriptor(demand) else {
            return snapshot;
        };
        if !self.shared.catalog.is_descriptor_admitted(descriptor) {
            return snapshot;
        }
        let digest = descriptor.descriptor_digest();

        // Never auto-re-upgrade to the exact revision this journal explicitly rolled back from.
        if state
            .journal(&self.scope)
            .and_then(|j| j.families.get(&descriptor.family_id))
            .and_then(|f| f.rolled_back_from_digest.as_deref())
            == Some(digest.as_str())
        {
            return snapshot;
        }

        if !self.can_mint_all_members(descriptor) {
            return self.build_snapshot_from_state(
                demand,
                intent,
                &state,
                &in_process_jobs,
                metered,
                metered_supported,
            );
        }

        // Local-already-sealed fast bind (0 network bytes, TOCTOU-safe under `install.lock`).
        if let Ok(gen_inv) = descriptor.to_artifact_generation() {
            let gen_dir = gen_inv.directory(&self.shared.paths.generations_root());
            if gen_dir.is_dir() {
                match self.try_bind_already_sealed_local(demand, descriptor, &digest) {
                    Ok(Some(_)) => return self.probe(demand, intent),
                    Ok(None) => {
                        // Local directory existed structurally or partially, yet failed full
                        // cryptographic/probe verification; if metered, refuse cleanly with 0 network.
                        if metered == MeteredConnectionState::Metered {
                            return self.failed_snapshot(
                                demand,
                                HostPackReadinessState::MeteredHold,
                                "metered_connection",
                            );
                        }
                    }
                    Err(_) => return self.probe(demand, intent),
                }
            }
        }

        if metered == MeteredConnectionState::Metered {
            return self.failed_snapshot(
                demand,
                HostPackReadinessState::MeteredHold,
                "metered_connection",
            );
        }

        // All admission gates passed: register claimant idempotently, synchronously
        // commit THIS journal's durable claim + pending target digest BEFORE any transfer.
        self.register_claimant_in_memory(demand, claimant_id);
        let Ok(_op_epoch) =
            self.commit_pending_claim(demand, &digest, MeteredOverride::DeferOnMetered, false)
        else {
            return self.probe(demand, intent);
        };

        if after_claim == AfterClaim::StartTransfer {
            let _job = self.spawn_or_attach_background_job(
                demand.clone(),
                descriptor.clone(),
                digest,
                JobOrigin::AutomaticDemand,
            );
        }

        // Project strictly from the atomic persisted claim + linearized in-process job map:
        // if a transfer is running this reports Downloading + operation_id; if it already
        // published or failed fast before probe(), this returns the true terminal state; if
        // none was started, the claim alone reads as not installed yet.
        self.probe(demand, intent)
    }

    /// Withdraw one transient in-process claimant (`claimant_id`) for THIS journal.
    ///
    /// Idempotent (no underflow on unknown/repeated withdrawals). Conservatively
    /// never cancels a shared or potentially cross-process transfer: verified cache
    /// transfers finish and recheck durable claims at publication, while explicit
    /// `cancel_download` / `remove_pack` take effect promptly across processes.
    pub fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
        let mut guard = self.shared.claimants.lock().expect("lock claimants");
        if let Some(fams) = guard.get_mut(&self.scope) {
            if let Some(profiles) = fams.get_mut(&demand.family_id) {
                if let Some(set) = profiles.get_mut(&demand.profile_id) {
                    set.remove(claimant_id);
                    if set.is_empty() {
                        profiles.remove(&demand.profile_id);
                    }
                }
                if profiles.is_empty() {
                    fams.remove(&demand.family_id);
                }
            }
            if fams.is_empty() {
                guard.remove(&self.scope);
            }
        }
    }

    /// Unified non-blocking explicit Convey Settings install / pre-download /
    /// download-anyway (`MeteredOverride::AllowOnce`) / retry-repair starter.
    ///
    /// - Works regardless of `auto_download == false` (manual mode).
    /// - If THIS journal's active generation directory exists and is damaged,
    ///   acquires `install.lock` + exclusive `hold_write(&gen_dir)` (failing fast
    ///   with `Busy` if leased) and quarantines ONLY the damaged directory before
    ///   re-fetching; intact usable predecessors during upgrades are preserved.
    /// - Commits THIS journal's durable claim + bumped `operation_epoch`
    ///   synchronously under `state.json.lock` BEFORE spawning the background
    ///   worker and returning `Downloading`, so paired clients can disconnect
    ///   immediately and rapid `cancel_download` calls cannot be overwritten.
    pub fn start_install(
        &self,
        demand: &PackDemand,
        metered: MeteredOverride,
    ) -> Result<HostPackSnapshot, SpeechPackError> {
        self.start_install_with_claim_epoch(demand, metered)
            .map(|(snap, _)| snap)
    }

    /// Start an explicit install/upgrade and return BOTH the post-admission snapshot AND
    /// the exact `claim_epoch` minted by THIS call's `state.json.lock` transaction.
    ///
    /// Even if the background transfer fast-publishes, fast-fails, or is superseded by a
    /// newer admission before `probe()` runs, the returned `claim_epoch` identifies strictly
    /// THIS admission so [`compensate_uncommitted_install`](Self::compensate_uncommitted_install)
    /// can fence cleanup atomically under `state.json.lock`.
    pub fn start_install_with_claim_epoch(
        &self,
        demand: &PackDemand,
        metered: MeteredOverride,
    ) -> Result<(HostPackSnapshot, u64), SpeechPackError> {
        let (descriptor, digest, already_ready, claim_epoch) =
            self.prepare_explicit_install(demand, metered)?;
        if already_ready {
            return Ok((
                self.probe(demand, JournalSpeechIntent::default()),
                claim_epoch,
            ));
        }

        let _job = self.spawn_or_attach_background_job(
            demand.clone(),
            descriptor,
            digest,
            JobOrigin::ExplicitInstall,
        );

        // Project strictly from atomic persisted claim + linearized active_jobs so a fast
        // publish or fast failure before probe() never fabricates phantom Downloading / operation_id.
        Ok((
            self.probe(demand, JournalSpeechIntent::default()),
            claim_epoch,
        ))
    }

    /// Atomically undo an uncommitted explicit install/upgrade admitted with `expected_claim_epoch`
    /// under a single `state.json.lock` transaction, writing **zero** owner-cancel outbox receipts.
    ///
    /// Used when persisting portable journal preferences fails after host admission:
    /// - If `demand.language_tag`'s current claim is absent or has `claim_epoch != expected_claim_epoch`
    ///   (superseded by a newer admission, removal, cancellation, or rollback), returns `Ok(false)`
    ///   with zero state mutation and leaves the newer operation intact.
    /// - If `claim_epoch == expected_claim_epoch` and `pre_existing_usable` is `false` (cold
    ///   install — whether still in flight, fast-published, or fast-failed), atomically removes
    ///   ONLY this journal's claim, clears family state if no sibling language on this journal
    ///   still claims the family, cancels the shared transfer only if no other journal wants it,
    ///   and never records a `CancelReceipt` (so a crash or restart never creates a ghost opt-out).
    /// - If `claim_epoch == expected_claim_epoch` and `pre_existing_usable` is `true` (upgrade or
    ///   reinstall over a usable predecessor), clears only the uncommitted upgrade target (or
    ///   restores the retained predecessor if the upgrade fast-published under this admission),
    ///   keeping the usable generation pinned and recording zero `CancelReceipt`s.
    pub fn compensate_uncommitted_install(
        &self,
        demand: &PackDemand,
        expected_claim_epoch: u64,
        pre_existing_usable: bool,
    ) -> Result<bool, SpeechPackError> {
        let descriptor = self.resolve_descriptor(demand)?;
        let metered_now = self.shared.metered_provider.metered_state();
        let mut cancel_target: Option<String> = None;

        let (compensated, run_gc) = update_state(&self.shared.paths, |state| {
            let matches_epoch = state
                .journal(&self.scope)
                .and_then(|j| j.claims.get(&demand.language_tag))
                .is_some_and(|c| {
                    c.desired
                        && c.family_id == demand.family_id
                        && c.claim_epoch == expected_claim_epoch
                });
            if !matches_epoch {
                return Ok((false, false));
            }

            let new_epoch = state.bump_epoch();
            let journal = state.journal_mut(&self.scope);
            journal
                .last_operation_epochs
                .insert(demand.language_tag.clone(), new_epoch);
            // Never emit an owner-cancel outbox receipt for internal failed-save compensation.
            journal.last_cancel_receipts.remove(&demand.language_tag);

            let mut target_digest: Option<String> = None;
            let mut should_gc = false;

            let active_info = journal
                .families
                .get(&demand.family_id)
                .and_then(|f| f.active.as_ref())
                .map(|a| (a.descriptor_digest.clone(), a.published_epoch));
            let active_digest = active_info.as_ref().map(|(d, _)| d.clone());
            let active_published_by_attempt = active_info
                .as_ref()
                .is_some_and(|(_, pub_epoch)| *pub_epoch >= expected_claim_epoch);
            let pred_digest = journal
                .families
                .get(&demand.family_id)
                .and_then(|f| f.predecessor.as_ref())
                .map(|p| p.descriptor_digest.clone());
            let fam_before_mutation = journal.families.get(&demand.family_id).cloned();

            if pre_existing_usable {
                if let Some(claim) = journal.claims.get_mut(&demand.language_tag) {
                    target_digest = claim.pending_target_digest.take();
                    claim.pending_allow_metered_once = false;
                    let rollback_snapshot = claim
                        .pending_rollback_activation
                        .take()
                        .filter(|snap| snap.for_claim_epoch == expected_claim_epoch);
                    let restored_activated = if let Some(snap) = rollback_snapshot {
                        snap.prior_activated_digest
                    } else if target_digest.is_none() && active_published_by_attempt {
                        // Legacy/snapshot-less fallback when this attempt published `active`.
                        pred_digest.clone().or_else(|| active_digest.clone())
                    } else {
                        // Unpublished pending attempt or rebind without snapshot: preserve
                        // existing committed activation (or infer from legacy state.json).
                        claim.activated_generation_digest.clone().or_else(|| {
                            resolve_claim_prior_activated_digest(
                                fam_before_mutation.as_ref(),
                                claim,
                            )
                        })
                    };
                    claim.activated_generation_digest = restored_activated;
                    claim.operation_epoch = new_epoch;
                    claim.claim_epoch = new_epoch;
                }
            } else {
                let removed = journal.claims.remove(&demand.language_tag);
                target_digest = removed.and_then(|c| c.pending_target_digest);
            }

            // After restoring/removing THIS language's claim, check whether ANY desired
            // language on this journal still holds an active commitment to `fam.active`.
            let any_lang_still_activated_active = active_digest.as_deref().is_some_and(|act| {
                journal.claims.values().any(|c| {
                    c.desired
                        && c.family_id == demand.family_id
                        && resolve_claim_prior_activated_digest(fam_before_mutation.as_ref(), c)
                            .as_deref()
                            == Some(act)
                })
            });

            if pre_existing_usable {
                if let Some(fam) = journal.families.get_mut(&demand.family_id) {
                    if target_digest.is_none() && fam.predecessor.is_some() {
                        let deferred_matches_active = active_digest.as_deref().is_some_and(|act| {
                            fam.deferred_uncommitted_revert_digest.as_deref() == Some(act)
                        });
                        if !any_lang_still_activated_active
                            && (active_published_by_attempt || deferred_matches_active)
                        {
                            fam.active = fam.predecessor.take();
                            fam.deferred_uncommitted_revert_digest = None;
                        } else if any_lang_still_activated_active && active_published_by_attempt {
                            // This uncommitted attempt published `fam.active`, but a sibling
                            // language still retains an activation on it; remember this digest
                            // so a sequential sibling compensation can still revert to
                            // `predecessor` once no desired language commits `active`.
                            fam.deferred_uncommitted_revert_digest = active_digest.clone();
                        }
                    }
                    if !any_lang_still_activated_active
                        || fam
                            .last_upgrade_error
                            .as_ref()
                            .is_some_and(|e| e.failed_epoch >= expected_claim_epoch)
                    {
                        fam.last_upgrade_error = None;
                    }
                }
            } else {
                let remaining_on_journal = journal
                    .claims
                    .values()
                    .filter(|c| c.desired && c.family_id == demand.family_id)
                    .count();
                if remaining_on_journal == 0
                    && let Some(fam) = journal.families.get_mut(&demand.family_id)
                {
                    fam.active = None;
                    fam.predecessor = None;
                    fam.last_install_error = None;
                    fam.last_upgrade_error = None;
                    fam.active_integrity_failed_digest = None;
                    fam.rolled_back_from_digest = None;
                    fam.deferred_uncommitted_revert_digest = None;
                } else if let Some(fam) = journal.families.get_mut(&demand.family_id)
                    && target_digest.is_none()
                    && fam.predecessor.is_some()
                {
                    let deferred_matches_active = active_digest.as_deref().is_some_and(|act| {
                        fam.deferred_uncommitted_revert_digest.as_deref() == Some(act)
                    });
                    if !any_lang_still_activated_active
                        && (active_published_by_attempt || deferred_matches_active)
                    {
                        // An uncommitted cold/suppressed sibling install fast-published a newer
                        // generation over an existing sibling's active predecessor; revert so
                        // the surviving sibling stays on its committed generation.
                        fam.active = fam.predecessor.take();
                        fam.last_upgrade_error = None;
                        fam.deferred_uncommitted_revert_digest = None;
                    } else if any_lang_still_activated_active && active_published_by_attempt {
                        fam.deferred_uncommitted_revert_digest = active_digest.clone();
                    }
                }
                should_gc = state
                    .all_journals()
                    .filter(|(_, j)| j.has_desired_claim_for_family(&demand.family_id))
                    .count()
                    == 0;
            }

            let check_digest = target_digest.unwrap_or_else(|| descriptor.descriptor_digest());
            if !state.any_journal_wants_pending_target(
                &demand.family_id,
                &check_digest,
                metered_now,
            ) {
                cancel_target = Some(check_digest);
            }

            Ok((true, should_gc))
        })?;

        if let Some(digest) = cancel_target {
            self.trip_local_job_cancel(&demand.family_id, &digest);
        }
        if compensated && run_gc {
            let _ = self.gc_with_timeout(Duration::from_millis(75), false);
        }
        Ok(compensated)
    }

    /// Synchronous blocking equivalent of [`start_install`](Self::start_install)
    /// for CLI parity and deterministic tests.
    pub fn install_blocking(
        &self,
        demand: &PackDemand,
        metered: MeteredOverride,
    ) -> Result<HostPackSnapshot, SpeechPackError> {
        let (descriptor, digest, already_ready, _claim_epoch) =
            self.prepare_explicit_install(demand, metered)?;
        if already_ready {
            return Ok(self.probe(demand, JournalSpeechIntent::default()));
        }

        let (job, is_owner) = self.get_or_create_active_job(
            &descriptor.family_id,
            &digest,
            JobOrigin::ExplicitInstall,
        );
        if !is_owner {
            return job.wait();
        }

        Self::run_install_job_and_finalize(
            Arc::clone(&self.shared),
            self.scope.clone(),
            demand,
            &descriptor,
            &digest,
            Arc::clone(&job),
        )
    }

    /// Cancel an active operation by opaque wire `expected_operation_id` (`"op:<epoch>"`).
    ///
    /// Rejects blank or malformed IDs with [`SpeechPackError::InvalidOperationId`]
    /// before touching `state.json`. Optionally validates `expected_kind` (`Install`
    /// vs `Update`) atomically under `state.json.lock` alongside the epoch check.
    pub fn cancel_download_by_operation_id(
        &self,
        demand: &PackDemand,
        expected_operation_id: &str,
        expected_kind: Option<OperationKind>,
    ) -> Result<CancelOutcome, SpeechPackError> {
        let trimmed = expected_operation_id.trim();
        let Some(expected_epoch) = parse_operation_id(trimmed) else {
            return Err(SpeechPackError::InvalidOperationId(
                expected_operation_id.to_owned(),
            ));
        };
        self.cancel_download_inner(demand, Some(expected_epoch), expected_kind)
    }

    /// Explicitly cancel an in-flight download or update for `demand` on THIS journal,
    /// fenced by `expected_operation_epoch`.
    ///
    /// - Acquires ONLY `state.json.lock` (never `install.lock`), taking effect
    ///   promptly across processes even during a large transfer.
    /// - **Stale-operation guard:** if `expected_operation_epoch` is `Some(exp)`
    ///   and does not match THIS journal's current `operation_epoch` for
    ///   `demand.language_tag` (e.g. a newer job started or the pack already
    ///   published), returns [`CancelOutcome::StaleOperation`] with zero state
    ///   mutation (caller MUST NOT mutate portable policy).
    /// - **Exact duplicate retry:** if `expected_operation_epoch` matches the
    ///   already-recorded cancel receipt for the current `operation_epoch`,
    ///   returns [`CancelOutcome::DuplicateReceipt`] with zero mutation.
    /// - **Update-cancel vs cold-cancel:** if THIS journal holds an intact,
    ///   non-withdrawn usable active generation (`r1`), keeps `r1` active,
    ///   claimed (`desired == true`), unsuppressed, and GC-protected, clearing
    ///   only `pending_target_digest` and returning [`CancelOutcome::CancelledUpdate`]
    ///   (`kept_usable_active == true`). Otherwise drops THIS journal's claim,
    ///   retains `.part` prefix, and returns [`CancelOutcome::CancelledColdDownload`]
    ///   (`kept_usable_active == false`).
    /// - **Multi-journal & metered fencing:** never cancels the shared physical
    ///   transfer while another journal (or sibling language on this journal)
    ///   still wants the same target digest under the current metered posture.
    pub fn cancel_download(
        &self,
        demand: &PackDemand,
        expected_operation_epoch: Option<u64>,
    ) -> Result<CancelOutcome, SpeechPackError> {
        self.cancel_download_inner(demand, expected_operation_epoch, None)
    }

    fn cancel_download_inner(
        &self,
        demand: &PackDemand,
        expected_operation_epoch: Option<u64>,
        expected_kind: Option<OperationKind>,
    ) -> Result<CancelOutcome, SpeechPackError> {
        let descriptor = self.resolve_descriptor(demand)?;
        // Fail closed on corrupt/future schema BEFORE taking any lock sidecar.
        let _ = read_state_read_only(&self.shared.paths)?;
        let metered_now = self.shared.metered_provider.metered_state();
        let mut cancel_digest: Option<String> = None;

        let outcome = {
            let lock = lock_state(&self.shared.paths)?;
            let mut state = read_state_read_only(&self.shared.paths)?;
            let current_epoch = state
                .journal(&self.scope)
                .map_or(0, |j| j.current_operation_epoch(&demand.language_tag));

            if let Some(expected) = expected_operation_epoch {
                if expected != current_epoch {
                    return Ok(CancelOutcome::StaleOperation {
                        expected_epoch: expected,
                        current_epoch,
                    });
                }
                if let Some(existing_receipt) = state
                    .journal(&self.scope)
                    .and_then(|j| j.last_cancel_receipts.get(&demand.language_tag))
                    .filter(|r| r.operation_epoch == expected)
                    .cloned()
                {
                    let receipt_kind = if existing_receipt.kept_usable_active {
                        OperationKind::Update
                    } else {
                        OperationKind::Install
                    };
                    if expected_kind.is_some_and(|exp| exp != receipt_kind) {
                        return Ok(CancelOutcome::StaleOperation {
                            expected_epoch: expected,
                            current_epoch,
                        });
                    }
                    return Ok(CancelOutcome::DuplicateReceipt(existing_receipt));
                }
                let has_pending_target = state
                    .journal(&self.scope)
                    .and_then(|j| j.claims.get(&demand.language_tag))
                    .is_some_and(|c| {
                        c.desired
                            && c.family_id == demand.family_id
                            && c.pending_target_digest.is_some()
                    });
                if !has_pending_target {
                    return Ok(CancelOutcome::StaleOperation {
                        expected_epoch: expected,
                        current_epoch,
                    });
                }
            }

            let target_digest = state
                .journal(&self.scope)
                .and_then(|j| j.claims.get(&demand.language_tag))
                .and_then(|c| c.pending_target_digest.clone())
                .unwrap_or_else(|| descriptor.descriptor_digest());

            let has_usable_active = state
                .journal(&self.scope)
                .and_then(|j| j.families.get(&demand.family_id))
                .and_then(|fam| {
                    let active = fam.active.as_ref()?;
                    if self.shared.catalog.is_withdrawn(
                        &active.family_id,
                        &active.revision,
                        &active.descriptor_digest,
                    ) || fam.active_integrity_failed_digest.as_deref()
                        == Some(active.descriptor_digest.as_str())
                    {
                        return None;
                    }
                    let inv = active.to_artifact_generation().ok()?;
                    let dir = inv.directory(&self.shared.paths.generations_root());
                    generation_structurally_complete_for_inventory(&inv, &dir).then_some(active)
                })
                .is_some();

            let actual_kind = if has_usable_active {
                OperationKind::Update
            } else {
                OperationKind::Install
            };
            if let Some(exp_kind) = expected_kind
                && exp_kind != actual_kind
            {
                return Ok(CancelOutcome::StaleOperation {
                    expected_epoch: expected_operation_epoch.unwrap_or(current_epoch),
                    current_epoch,
                });
            }

            let journal = state.journal_mut(&self.scope);
            let op_epoch = journal.current_operation_epoch(&demand.language_tag);
            journal
                .last_operation_epochs
                .insert(demand.language_tag.clone(), op_epoch);

            if has_usable_active {
                // Update-only cancel: keep active predecessor pinned, claimed,
                // unsuppressed, and GC-protected; clear ONLY pending upgrade target.
                if let Some(claim) = journal.claims.get_mut(&demand.language_tag) {
                    claim.pending_target_digest = None;
                    claim.pending_allow_metered_once = false;
                    claim.pending_rollback_activation = None;
                }
                if let Some(fam) = journal.families.get_mut(&demand.family_id) {
                    fam.last_upgrade_error = None;
                }
            } else {
                // Cold-download cancel: drop THIS journal's claim for this language
                // (leaving sibling languages on this journal and other journals intact).
                journal.claims.remove(&demand.language_tag);
                if !journal.has_desired_claim_for_family(&demand.family_id)
                    && let Some(fam) = journal.families.get_mut(&demand.family_id)
                {
                    fam.last_install_error = None;
                }
            }

            let still_wanted_by_any = state.any_journal_wants_pending_target(
                &demand.family_id,
                &target_digest,
                metered_now,
            );
            let cancelled_shared_transfer = !still_wanted_by_any;
            if cancelled_shared_transfer {
                cancel_digest = Some(target_digest);
            }

            let receipt = CancelReceipt {
                operation_epoch: op_epoch,
                language_tag: demand.language_tag.clone(),
                family_id: demand.family_id.clone(),
                kept_usable_active: has_usable_active,
                cancelled_shared_transfer,
                portable_policy_acked: has_usable_active,
            };
            state
                .journal_mut(&self.scope)
                .last_cancel_receipts
                .insert(demand.language_tag.clone(), receipt.clone());

            write_state_locked(&self.shared.paths, &lock, &state)?;

            if has_usable_active {
                CancelOutcome::CancelledUpdate(receipt)
            } else {
                CancelOutcome::CancelledColdDownload(receipt)
            }
        };

        if let Some(digest) = cancel_digest {
            self.trip_local_job_cancel(&demand.family_id, &digest);
        }
        Ok(outcome)
    }

    /// Pure read-only list of unfinished cold-download cancel receipts for THIS
    /// journal (`self.scope`) that have not yet been acknowledged as written to
    /// portable `config/journal.json` AND have not been superseded by a newer
    /// operation (explicit install, retry, rollback, or remove).
    ///
    /// Called during startup reconciliation BEFORE automatic `ensure_demand` so
    /// a crash between host cold-cancel and portable suppression converges even
    /// without a paired-phone retry, while newer explicit installs always win
    /// and acknowledged historical receipts never re-suppress on restart.
    pub fn pending_cold_cancel_receipts(&self) -> Result<Vec<CancelReceipt>, SpeechPackError> {
        let state = read_state_read_only(&self.shared.paths)?;
        let Some(journal) = state.journal(&self.scope) else {
            return Ok(Vec::new());
        };
        let mut pending = Vec::new();
        for (lang, receipt) in &journal.last_cancel_receipts {
            if !receipt.kept_usable_active
                && !receipt.portable_policy_acked
                && journal.current_operation_epoch(lang) == receipt.operation_epoch
            {
                pending.push(receipt.clone());
            }
        }
        Ok(pending)
    }

    /// Acknowledge that a cold-download [`CancelReceipt`] for `(language_tag, operation_epoch)`
    /// has been durably applied to portable `config/journal.json`.
    ///
    /// Returns `Ok(true)` if the matching receipt was marked acknowledged, or
    /// `Ok(false)` (with zero mutation) if a newer operation already superseded
    /// `operation_epoch` or no matching receipt exists.
    pub fn acknowledge_cancel_receipt(
        &self,
        language_tag: &str,
        operation_epoch: u64,
    ) -> Result<bool, SpeechPackError> {
        let initial = read_state_read_only(&self.shared.paths)?;
        let needs_ack = initial.journal(&self.scope).is_some_and(|j| {
            j.current_operation_epoch(language_tag) == operation_epoch
                && j.last_cancel_receipts.get(language_tag).is_some_and(|r| {
                    r.operation_epoch == operation_epoch && !r.portable_policy_acked
                })
        });
        if !needs_ack {
            return Ok(false);
        }
        let lock = lock_state(&self.shared.paths)?;
        let mut state = read_state_read_only(&self.shared.paths)?;
        let Some(journal) = state
            .installations
            .get_mut(&self.scope.installation_id)
            .and_then(|inst| inst.journals.get_mut(&self.scope.journal_id))
        else {
            return Ok(false);
        };
        if journal.current_operation_epoch(language_tag) != operation_epoch {
            return Ok(false);
        }
        let Some(receipt) = journal.last_cancel_receipts.get_mut(language_tag) else {
            return Ok(false);
        };
        if receipt.operation_epoch != operation_epoch || receipt.portable_policy_acked {
            return Ok(false);
        }
        receipt.portable_policy_acked = true;
        write_state_locked(&self.shared.paths, &lock, &state)?;
        Ok(true)
    }

    /// Pause an in-flight `AutomaticDemand` transfer at a resumable `.part` boundary
    /// when the owner toggles `auto_download` OFF (not an opt-out).
    ///
    /// Never cancels an `ExplicitInstall` job and never cancels a shared transfer
    /// still wanted by another journal or sibling language. Returns `true` if a
    /// pending automatic transfer was paused.
    pub fn pause_automatic_family(&self, demand: &PackDemand) -> Result<bool, SpeechPackError> {
        let descriptor = self.resolve_descriptor(demand)?;
        let digest = descriptor.descriptor_digest();
        // Fail closed on corrupt/future schema before creating any lock sidecar.
        let _ = read_state_read_only(&self.shared.paths)?;

        // Never cancel an explicit owner pre-download / download-anyway / retry job.
        {
            let guard = self.shared.active_jobs.lock().expect("lock active_jobs");
            if let Some(job) = guard.get(&(demand.family_id.clone(), digest.clone()))
                && job.current_origin() == JobOrigin::ExplicitInstall
            {
                return Ok(false);
            }
        }

        let metered_now = self.shared.metered_provider.metered_state();
        let paused_target: Option<String> = {
            let lock = lock_state(&self.shared.paths)?;
            let mut state = read_state_read_only(&self.shared.paths)?;
            let can_pause = state
                .journal(&self.scope)
                .and_then(|j| j.claims.get(&demand.language_tag))
                .is_some_and(|claim| {
                    claim.family_id == demand.family_id
                        && claim.pending_target_digest.is_some()
                        && !claim.pending_allow_metered_once
                });
            if !can_pause {
                return Ok(false);
            }

            let new_epoch = state.bump_epoch();
            let journal = state.journal_mut(&self.scope);
            let target = journal
                .claims
                .get_mut(&demand.language_tag)
                .and_then(|claim| {
                    claim.operation_epoch = new_epoch;
                    claim.pending_target_digest.take()
                });
            journal
                .last_operation_epochs
                .insert(demand.language_tag.clone(), new_epoch);
            if journal
                .families
                .get(&demand.family_id)
                .and_then(|f| f.active.as_ref())
                .is_none()
            {
                journal.claims.remove(&demand.language_tag);
            }

            write_state_locked(&self.shared.paths, &lock, &state)?;

            target.filter(|target_digest| {
                !state.any_journal_wants_pending_target(
                    &demand.family_id,
                    target_digest,
                    metered_now,
                )
            })
        };

        if let Some(target_digest) = paused_target {
            self.trip_local_job_cancel(&demand.family_id, &target_digest);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Remove THIS journal's claim for `demand.language_tag`, reclaiming unreferenced
    /// physical cache bytes ONLY when zero journals on the host still claim the family.
    ///
    /// - Never cancels another journal's in-flight transfer or evicts another
    ///   journal's shared pack, even on the SAME `installation_id`.
    /// - Clears THIS journal's `active`/`predecessor`/errors when zero desired
    ///   claims remain on THIS journal for the family so `rollback_family` cannot
    ///   resurrect a removed pack.
    /// - If zero journals retain the family yet `install.lock` is busy or a live
    ///   `GenerationUseLease` is held, returns `Ok` with `reclaimed_unique_bytes == 0`
    ///   and `deferred_reclaim == true` (never fails post-mutation).
    pub fn remove_pack(&self, demand: &PackDemand) -> Result<RemovePackReport, SpeechPackError> {
        let descriptor = self.resolve_descriptor(demand)?;
        let metered_now = self.shared.metered_provider.metered_state();
        let mut cancel_target: Option<String> = None;

        let (remaining_on_journal, remaining_journals, shared_lang, shared_other_journal) =
            update_state(&self.shared.paths, |state| {
                let new_epoch = state.bump_epoch();
                let removed_claim = state
                    .installations
                    .get_mut(&self.scope.installation_id)
                    .and_then(|inst| inst.journals.get_mut(&self.scope.journal_id))
                    .and_then(|j| j.claims.remove(&demand.language_tag));

                let journal = state.journal_mut(&self.scope);
                journal
                    .last_operation_epochs
                    .insert(demand.language_tag.clone(), new_epoch);
                journal.last_cancel_receipts.remove(&demand.language_tag);

                let remaining_on_journal = journal
                    .claims
                    .values()
                    .filter(|c| c.desired && c.family_id == demand.family_id)
                    .count();

                if remaining_on_journal == 0
                    && let Some(fam) = journal.families.get_mut(&demand.family_id)
                {
                    fam.active = None;
                    fam.predecessor = None;
                    fam.last_install_error = None;
                    fam.last_upgrade_error = None;
                    fam.active_integrity_failed_digest = None;
                    fam.rolled_back_from_digest = None;
                    fam.deferred_uncommitted_revert_digest = None;
                }

                let remaining_journals = state
                    .all_journals()
                    .filter(|(_, j)| j.has_desired_claim_for_family(&demand.family_id))
                    .count();
                let shared_other_journal =
                    state.any_other_journal_desires_family(&self.scope, &demand.family_id);

                let target_digest = removed_claim
                    .and_then(|c| c.pending_target_digest)
                    .unwrap_or_else(|| descriptor.descriptor_digest());
                if !state.any_journal_wants_pending_target(
                    &demand.family_id,
                    &target_digest,
                    metered_now,
                ) {
                    cancel_target = Some(target_digest);
                }

                Ok((
                    remaining_on_journal,
                    remaining_journals,
                    remaining_on_journal > 0,
                    shared_other_journal,
                ))
            })?;

        if let Some(target_digest) = cancel_target {
            self.trip_local_job_cancel(&demand.family_id, &target_digest);
        }

        let (reclaimed_unique_bytes, deferred_reclaim) = if remaining_journals == 0 {
            match self.gc_with_timeout(Duration::from_millis(75), true) {
                Ok(report) => (
                    report.reclaimed_unique_bytes,
                    report.skipped_busy_generations > 0,
                ),
                Err(SpeechPackError::Busy(_)) => (0, true),
                Err(_) => (0, true),
            }
        } else {
            (0, false)
        };

        Ok(RemovePackReport {
            language_tag: demand.language_tag.clone(),
            family_id: demand.family_id.clone(),
            remaining_languages_on_journal: remaining_on_journal,
            remaining_journals_claiming_family: remaining_journals,
            shared_with_other_languages: shared_lang,
            shared_with_other_journals: shared_other_journal,
            reclaimed_unique_bytes,
            deferred_reclaim,
        })
    }

    /// Seal `family_id` from what this computer already has: the files of other sealed packs, and
    /// the notice compiled into the app. It downloads nothing.
    ///
    /// `None` only when a file is known to be missing or damaged. One that can't be read just now
    /// is an error, because the caller lets go of the old pack on `None`.
    ///
    /// Nothing claims the sealed pack yet, so any cleanup may take it once the returned lease is
    /// dropped. Hold that until [`Self::replace_families`] has written the claim.
    ///
    /// Whether the speech program is here too is not asked: that is checked when the pack is used.
    /// Every file is read in full, so don't call this while holding a lock others wait for.
    pub fn seal_from_installed(
        &self,
        family_id: &str,
    ) -> Result<Option<FileLock>, SpeechPackError> {
        let Some(family) = self.shared.catalog.family(family_id) else {
            return Ok(None);
        };
        let generation = family.to_artifact_generation()?;
        let gen_dir = generation.directory(&self.shared.paths.generations_root());
        let _install_lock = self.hold_install_lock(Duration::from_secs(10))?;
        if generation.is_sealed(&gen_dir) {
            return Ok(Some(hold_use(&gen_dir)?));
        }

        let packs = sealed_generations(&self.shared.paths.generations_root())?;
        let gen_write_lock = hold_write(&gen_dir)
            .map_err(|err| SpeechPackError::Busy(format!("generation write lock: {err}")))?;
        let sealed: Result<bool, SpeechPackError> = (|| {
            clear_interrupted_writes(&gen_dir)?;
            for member in &family.members {
                if !self.put_local_member(&packs, family, member, &gen_dir)? {
                    return Ok(false);
                }
            }
            generation.seal(&gen_dir).map_err(map_stage_io_error)?;
            Ok(true)
        })();
        if !matches!(sealed, Ok(true)) && !gen_dir.join(".generation.json").exists() {
            generation.discard_unsealed(&gen_dir);
        }
        if !sealed? {
            return Ok(None);
        }
        // Cleanup needs the install lock, so it can't come between these two.
        drop(gen_write_lock);
        Ok(Some(hold_use(&gen_dir)?))
    }

    /// Put an intact copy of `member` in `gen_dir`, from `packs` alone. `false` when there is none.
    /// Each file is linked or copied before it is read, so a full disk is found first.
    fn put_local_member(
        &self,
        packs: &[(PathBuf, Generation)],
        family: &FamilyDescriptor,
        member: &PackMember,
        gen_dir: &Path,
    ) -> Result<bool, SpeechPackError> {
        let shared = &self.shared;
        let dst = gen_dir.join(&member.filename);
        // Left by a start that was cut short. It may be the only good one.
        if is_intact(&dst, member)? {
            return Ok(true);
        }
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        // Never written over: the old file may be a link that another pack shares.
        let clear = || match fs::remove_file(&dst) {
            Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        };
        // Under its own name, since sealing refuses any other. Cut short, it fails `is_intact`.
        let write = |bytes: &[u8]| {
            clear()?;
            let mut file = fs::File::create_new(&dst)?;
            file.write_all(bytes)?;
            file.sync_all()
        };
        let is_member = |bytes: &[u8]| {
            format!("{:x}", Sha256::digest(bytes)) == member.sha256.to_ascii_lowercase()
        };
        if member.role == MemberRole::Notice
            && let Some(notice) = SpeechPackCatalog::embedded_notice_bytes(&family.family_id)
            && is_member(notice)
        {
            write(notice)?;
            return Ok(true);
        }

        let mut unreadable = None;
        for (dir, record) in packs {
            let Some(held) = record
                .files
                .iter()
                .find(|file| file.file == member.filename && file.size_bytes == member.size_bytes)
                .filter(|_| dir != gen_dir)
            else {
                continue;
            };
            let source = dir.join(&held.file);
            let found = if held.sha256 == member.sha256 {
                match plain_file_len(&source) {
                    Ok(Some(len)) if len == member.size_bytes => {
                        clear()?;
                        link_or_copy(shared, &source, &dst, member, true)?;
                        let found = is_intact(&dst, member);
                        if !matches!(found, Ok(true)) {
                            clear()?;
                        }
                        found
                    }
                    Ok(_) => Ok(false),
                    Err(err) => Err(err),
                }
            } else if member.role == MemberRole::Tokenizer {
                match fs::read_to_string(&source) {
                    Ok(tokens) => {
                        let tokens = exchange_korean_and_vietnamese(&tokens);
                        let found = is_member(tokens.as_bytes());
                        if found {
                            write(tokens.as_bytes())?;
                        }
                        Ok(found)
                    }
                    // Gone, or damaged so that it isn't text any more.
                    Err(err)
                        if matches!(
                            err.kind(),
                            io::ErrorKind::NotFound | io::ErrorKind::InvalidData
                        ) =>
                    {
                        Ok(false)
                    }
                    Err(err) => Err(err),
                }
            } else {
                Ok(false)
            };
            match found {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(err) => unreadable = Some(err),
            }
        }
        unreadable.map_or(Ok(false), |err| Err(err.into()))
    }

    fn hold_install_lock(&self, timeout: Duration) -> Result<FileLock, SpeechPackError> {
        hold_lock(
            self.shared.paths.install_lock_target(),
            LockOptions {
                timeout,
                ..LockOptions::default()
            },
        )
        .map_err(|err| SpeechPackError::Busy(err.to_string()))
    }

    /// Take THIS journal off families it no longer uses, in one write of `state.json`: their
    /// claims and family records go. Each of `installed` becomes a claim on a pack
    /// [`Self::seal_from_installed`] has sealed and the caller holds a lease on, in place of a
    /// request for that pack if there is one. Each of `requests` becomes a pending claim unless its
    /// language already has a claim. Frees no files; the next startup reconcile does that for any
    /// generation no journal still claims.
    pub fn replace_families(
        &self,
        family_ids: &[String],
        installed: &[PackDemand],
        requests: &[PackDemand],
    ) -> Result<(), SpeechPackError> {
        let mut pending = Vec::with_capacity(requests.len());
        for demand in requests {
            let descriptor = self.resolve_descriptor(demand)?;
            pending.push((demand, descriptor.descriptor_digest()));
        }
        let generations_root = self.shared.paths.generations_root();
        let mut sealed = Vec::with_capacity(installed.len());
        for demand in installed {
            let descriptor = self.resolve_descriptor(demand)?;
            let generation = descriptor.to_artifact_generation()?;
            if !generation.is_structurally_sealed(&generation.directory(&generations_root)) {
                return Err(SpeechPackError::Busy(format!(
                    "{} is no longer sealed",
                    descriptor.family_id
                )));
            }
            sealed.push((demand, descriptor));
        }
        update_state(&self.shared.paths, |state| {
            let epoch = state.bump_epoch();
            let journal = state.journal_mut(&self.scope);
            let dropped: Vec<String> = journal
                .claims
                .iter()
                .filter(|(_, claim)| family_ids.contains(&claim.family_id))
                .map(|(language_tag, _)| language_tag.clone())
                .collect();
            for language_tag in dropped {
                journal.claims.remove(&language_tag);
                journal.last_cancel_receipts.remove(&language_tag);
                journal.last_operation_epochs.insert(language_tag, epoch);
            }
            journal
                .families
                .retain(|family_id, _| !family_ids.contains(family_id));
            for (demand, descriptor) in &sealed {
                if journal
                    .claims
                    .get(&demand.language_tag)
                    .is_none_or(|claim| claim.family_id == demand.family_id)
                {
                    let active = PublishedGenerationRef::from_descriptor(descriptor, epoch)?;
                    insert_installed_claim(journal, demand, active, epoch);
                }
            }
            for (demand, digest) in &pending {
                if !journal.claims.contains_key(&demand.language_tag) {
                    insert_pending_claim(journal, demand, digest, epoch, false);
                }
            }
            Ok(())
        })?;
        // An earlier pass, when the move had to wait, may have used up this process's cleanup.
        self.shared
            .cleanup_attempted
            .store(false, Ordering::Release);
        Ok(())
    }

    /// Acquire a non-serializable RAII use lease on the currently admitted,
    /// cryptographically verified generation for `demand` on THIS journal.
    ///
    /// Strict acquire-and-recheck protocol:
    /// 1. Refuse `Suppressed` immediately if `intent.opted_out == true`.
    /// 2. Validate state.json read-only BEFORE taking any lock sidecar.
    /// 3. Snapshot THIS journal's claim + active ref under `state.json.lock` (drop).
    /// 4. Acquire shared OS generation lock via `generation::hold_use(&gen_dir)`.
    /// 5. Recheck under `state.json.lock` that THIS journal still claims
    ///    `demand.language_tag` and `active` is unchanged & non-withdrawn.
    /// 6. Run full cryptographic `Generation::is_sealed` verification; on tamper
    ///    (e.g. same-size byte modification), record `active_integrity_failed_digest`
    ///    so subsequent read-only `probe()` surfaces `FailedIntegrity` cleanly.
    #[allow(
        clippy::result_large_err,
        reason = "matches the host readiness contract returning HostPackSnapshot directly on lease refusal"
    )]
    pub fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
        intent: JournalSpeechIntent,
    ) -> Result<GenerationUseLease, HostPackSnapshot> {
        if intent.opted_out {
            return Err(self.probe(demand, intent));
        }
        let Ok(_catalog_desc) = self.resolve_descriptor(demand) else {
            return Err(self.probe(demand, intent));
        };
        if read_state_read_only(&self.shared.paths).is_err() {
            return Err(self.probe(demand, intent));
        }

        for _attempt in 0..4 {
            let candidate = {
                let Ok(_state_lock) = lock_state(&self.shared.paths) else {
                    return Err(self.probe(demand, intent));
                };
                let Ok(state) = read_state_read_only(&self.shared.paths) else {
                    return Err(self.probe(demand, intent));
                };
                let Some(journal) = state.journal(&self.scope) else {
                    return Err(self.probe(demand, intent));
                };
                if !journal.has_desired_claim_for_language(&demand.language_tag, &demand.family_id)
                {
                    return Err(self.probe(demand, intent));
                }
                let Some(active) = journal
                    .families
                    .get(&demand.family_id)
                    .and_then(|fam| fam.active.clone())
                else {
                    return Err(self.probe(demand, intent));
                };
                if self.shared.catalog.is_withdrawn(
                    &active.family_id,
                    &active.revision,
                    &active.descriptor_digest,
                ) {
                    return Err(self.failed_snapshot(
                        demand,
                        HostPackReadinessState::TargetUnsupported,
                        "pack_withdrawn",
                    ));
                }
                active
            };

            let Ok(inventory) = candidate.to_artifact_generation() else {
                return Err(self.failed_snapshot(
                    demand,
                    HostPackReadinessState::FailedIntegrity,
                    "invalid_generation_inventory",
                ));
            };
            let gen_dir = inventory.directory(&self.shared.paths.generations_root());
            if !gen_dir.is_dir() {
                return Err(self.failed_snapshot(
                    demand,
                    HostPackReadinessState::FailedIntegrity,
                    "generation_directory_missing",
                ));
            }

            let Ok(use_lock) = hold_use(&gen_dir) else {
                return Err(self.failed_snapshot(
                    demand,
                    HostPackReadinessState::Unknown,
                    "generation_lock_failed",
                ));
            };

            let still_admitted = {
                let Ok(_state_lock) = lock_state(&self.shared.paths) else {
                    return Err(self.probe(demand, intent));
                };
                let Ok(state) = read_state_read_only(&self.shared.paths) else {
                    return Err(self.probe(demand, intent));
                };
                state.journal(&self.scope).is_some_and(|journal| {
                    journal.has_desired_claim_for_language(&demand.language_tag, &demand.family_id)
                        && journal
                            .families
                            .get(&demand.family_id)
                            .and_then(|fam| fam.active.as_ref())
                            .is_some_and(|cur| {
                                cur.descriptor_digest == candidate.descriptor_digest
                                    && cur.generation_key == candidate.generation_key
                                    && !self.shared.catalog.is_withdrawn(
                                        &cur.family_id,
                                        &cur.revision,
                                        &cur.descriptor_digest,
                                    )
                            })
                })
            };

            if !still_admitted {
                drop(use_lock);
                continue;
            }

            if !inventory.is_sealed(&gen_dir) {
                drop(use_lock);
                // Persist integrity fault marker so subsequent read-only `probe()`
                // immediately surfaces `FailedIntegrity` instead of looping green.
                let _ = update_state(&self.shared.paths, |st| {
                    if let Some(fam) = st
                        .installations
                        .get_mut(&self.scope.installation_id)
                        .and_then(|inst| inst.journals.get_mut(&self.scope.journal_id))
                        .and_then(|j| j.families.get_mut(&demand.family_id))
                        && fam
                            .active
                            .as_ref()
                            .is_some_and(|a| a.descriptor_digest == candidate.descriptor_digest)
                    {
                        fam.active_integrity_failed_digest =
                            Some(candidate.descriptor_digest.clone());
                    }
                    Ok(())
                });
                return Err(self.failed_snapshot(
                    demand,
                    HostPackReadinessState::FailedIntegrity,
                    "generation_integrity_failed",
                ));
            }

            let installed = InstalledPackGeneration {
                generation_id: candidate.descriptor_digest,
                family_id: demand.family_id.clone(),
                profile_id: demand.profile_id.clone(),
                host_bundle_ref: gen_dir.to_str().map(str::to_owned),
                host_bundle_path: Some(gen_dir.clone()),
            };
            return Ok(GenerationUseLease::new(installed, gen_dir, use_lock));
        }

        Err(self.probe(demand, intent))
    }

    /// Explicit full cryptographic verification of the currently installed generation on THIS journal.
    pub fn verify_generation(&self, demand: &PackDemand) -> Result<bool, SpeechPackError> {
        let state = read_state_read_only(&self.shared.paths)?;
        let Some(journal) = state.journal(&self.scope) else {
            return Ok(false);
        };
        if !journal.has_desired_claim_for_language(&demand.language_tag, &demand.family_id) {
            return Ok(false);
        }
        let Some(active) = journal
            .families
            .get(&demand.family_id)
            .and_then(|fam| fam.active.as_ref())
        else {
            return Ok(false);
        };
        if self.shared.catalog.is_withdrawn(
            &active.family_id,
            &active.revision,
            &active.descriptor_digest,
        ) {
            return Ok(false);
        }
        let inventory = active.to_artifact_generation()?;
        let gen_dir = inventory.directory(&self.shared.paths.generations_root());
        Ok(inventory.is_sealed(&gen_dir))
    }

    /// Explicitly roll back `demand.family_id` on THIS journal to its compatible,
    /// sealed, non-withdrawn predecessor generation.
    ///
    /// Lock-ordered (`state.json.lock` snapshot → drop → `generation::hold_use` +
    /// cryptographic `is_sealed` → reacquire `state.json.lock` → recheck & commit),
    /// refuses `intent.opted_out == true` and post-`remove_pack`, records
    /// `rolled_back_from_digest` so automatic `ensure_demand` does not immediately
    /// auto-re-upgrade to the rolled-back digest, bumps `published_epoch` &
    /// `operation_epoch`, and emits THIS journal's `WakeEvent`.
    pub fn rollback_family(
        &self,
        demand: &PackDemand,
        intent: JournalSpeechIntent,
    ) -> Result<HostPackSnapshot, SpeechPackError> {
        if intent.opted_out {
            return Err(SpeechPackError::Suppressed);
        }
        // Fail closed on corrupt/future schema before creating any locks.
        let initial_state = read_state_read_only(&self.shared.paths)?;
        let Some(journal) = initial_state.journal(&self.scope) else {
            return Err(SpeechPackError::NoCompatiblePredecessor {
                family_id: demand.family_id.clone(),
            });
        };
        if !journal.has_desired_claim_for_language(&demand.language_tag, &demand.family_id) {
            return Err(SpeechPackError::NoCompatiblePredecessor {
                family_id: demand.family_id.clone(),
            });
        }
        let predecessor = journal
            .families
            .get(&demand.family_id)
            .and_then(|fam| fam.predecessor.clone())
            .ok_or_else(|| SpeechPackError::NoCompatiblePredecessor {
                family_id: demand.family_id.clone(),
            })?;

        if self.shared.catalog.is_withdrawn(
            &predecessor.family_id,
            &predecessor.revision,
            &predecessor.descriptor_digest,
        ) {
            return Err(SpeechPackError::Withdrawn {
                family_id: predecessor.family_id,
                revision: predecessor.revision,
            });
        }

        let inventory = predecessor.to_artifact_generation()?;
        let gen_dir = inventory.directory(&self.shared.paths.generations_root());
        if !gen_dir.is_dir() {
            return Err(SpeechPackError::Integrity(
                "predecessor generation directory is missing".to_owned(),
            ));
        }

        // Hold shared use lock OUTSIDE `state.json.lock` across cryptographic SHA-256 verification.
        let _use_lock = hold_use(&gen_dir)
            .map_err(|err| SpeechPackError::Busy(format!("predecessor use lock: {err}")))?;
        if !inventory.is_sealed(&gen_dir) {
            return Err(SpeechPackError::Integrity(
                "predecessor generation failed integrity verification".to_owned(),
            ));
        }

        let wake_event = update_state(&self.shared.paths, |state| {
            let new_epoch = state.bump_epoch();
            let journal = state.journal_mut(&self.scope);
            if !journal.has_desired_claim_for_language(&demand.language_tag, &demand.family_id) {
                return Err(StoreError::Io(io::Error::other(
                    "claim removed during rollback",
                )));
            }
            let fam = journal
                .families
                .entry(demand.family_id.clone())
                .or_default();
            if fam
                .predecessor
                .as_ref()
                .is_none_or(|p| p.descriptor_digest != predecessor.descriptor_digest)
            {
                return Err(StoreError::Io(io::Error::other(
                    "predecessor changed during rollback",
                )));
            }
            let rolled_back_from = fam.active.as_ref().map(|a| a.descriptor_digest.clone());
            fam.active = Some(predecessor.clone());
            fam.predecessor = None;
            fam.published_epoch = new_epoch;
            fam.last_install_error = None;
            fam.last_upgrade_error = None;
            fam.active_integrity_failed_digest = None;
            fam.rolled_back_from_digest = rolled_back_from;
            fam.deferred_uncommitted_revert_digest = None;

            for (lang, claim) in &mut journal.claims {
                if claim.family_id == demand.family_id && claim.desired {
                    claim.pending_target_digest = None;
                    claim.pending_allow_metered_once = false;
                    claim.operation_epoch = new_epoch;
                    claim.claim_epoch = new_epoch;
                    claim.activated_generation_digest = Some(predecessor.descriptor_digest.clone());
                    claim.pending_rollback_activation = None;
                    journal
                        .last_operation_epochs
                        .insert(lang.clone(), new_epoch);
                    journal.last_cancel_receipts.remove(lang);
                }
            }

            Ok(WakeEvent {
                scope: self.scope.clone(),
                family_id: demand.family_id.clone(),
                generation_key: predecessor.generation_key.clone(),
                descriptor_digest: predecessor.descriptor_digest.clone(),
                published_epoch: new_epoch,
            })
        })?;
        drop(_use_lock);

        if self
            .shared
            .wake_sink
            .notify_route_ready(&wake_event)
            .is_ok()
        {
            let _ = self.advance_notified_epoch(
                &self.scope,
                &demand.family_id,
                wake_event.published_epoch,
            );
        }

        Ok(self.probe(demand, intent))
    }

    /// Multi-installation / multi-journal garbage collection across ALL units on disk.
    pub fn gc(&self) -> Result<GcReport, SpeechPackError> {
        self.gc_with_timeout(Duration::from_secs(10), true)
    }

    fn gc_with_timeout(
        &self,
        lock_timeout: Duration,
        report_bytes: bool,
    ) -> Result<GcReport, SpeechPackError> {
        // Validate state.json BEFORE creating any directories or acquiring install.lock.
        let _initial_state = read_state_read_only(&self.shared.paths)?;
        let generations_root = self.shared.paths.generations_root();
        if !plain_directory(&self.shared.paths.cache_root) || !plain_directory(&generations_root) {
            return Ok(GcReport {
                retired_generations: Vec::new(),
                reclaimed_unique_bytes: 0,
                skipped_busy_generations: 0,
            });
        }

        let _install_lock = hold_lock(
            self.shared.paths.install_lock_target(),
            LockOptions {
                timeout: lock_timeout,
                ..LockOptions::default()
            },
        )
        .map_err(|err| SpeechPackError::Busy(err.to_string()))?;
        remove_job(&self.shared.paths);

        // Snapshot state under short state.json.lock, then immediately release
        // state.json.lock before touching generation locks in collect_with_cancel.
        let state = {
            let _state_lock = crate::policy::lock_state_for(&self.shared.paths, lock_timeout)?;
            read_state_read_only(&self.shared.paths)?
        };

        let mut protected: Vec<Generation> = Vec::new();
        for (_, journal) in state.all_journals() {
            for (family_id, fam_rec) in &journal.families {
                // What a journal has stays until the journal lets go of it. A language has one
                // claim, and that may already ask for the pack that replaces this one.
                let predecessor = fam_rec
                    .predecessor
                    .as_ref()
                    .filter(|_| journal.has_desired_claim_for_family(family_id));
                for candidate in fam_rec.active.as_ref().into_iter().chain(predecessor) {
                    if self.shared.catalog.is_withdrawn(
                        &candidate.family_id,
                        &candidate.revision,
                        &candidate.descriptor_digest,
                    ) {
                        continue;
                    }
                    if let Ok(gen_inv) = candidate.to_artifact_generation()
                        && !protected.contains(&gen_inv)
                    {
                        protected.push(gen_inv);
                    }
                }
            }
        }

        let pre_sealed = scan_sealed_generations(&generations_root);
        // A crash between sealing and switching the active pointer leaves only
        // the pending claim. The other installation may have a different catalog.
        for record in pre_sealed.values() {
            if let Some(family) = record.identity["family_id"].as_str()
                && let Some(digest) = record.identity["descriptor_digest"].as_str()
                && state.any_journal_wants_pending_target_any_network(family, digest)
                && !protected.contains(record)
            {
                protected.push(record.clone());
            }
        }
        let mut units: BTreeSet<String> = pre_sealed
            .values()
            .map(|record| record.unit.clone())
            .collect();
        for family in self.shared.catalog.families() {
            units.insert(family.unit.clone());
        }

        let mut retired_paths = Vec::new();
        for unit in &units {
            let removed = collect_with_cancel(&generations_root, unit, &protected, false, None)?;
            retired_paths.extend(removed);
        }

        // Startup and rollback discard the report. Don't hash downloads or
        // acquire generation locks a second time just for accounting.
        if !report_bytes {
            return Ok(GcReport {
                retired_generations: retired_paths,
                reclaimed_unique_bytes: 0,
                skipped_busy_generations: 0,
            });
        }
        let post_sealed = scan_sealed_generations(&generations_root);

        let mut surviving_members: BTreeSet<(String, u64)> = BTreeSet::new();
        for record in post_sealed.values() {
            for m in &record.files {
                surviving_members.insert((m.sha256.clone(), m.size_bytes));
            }
        }
        if !retired_paths.is_empty() {
            collect_fetch_member_digests(&self.shared.paths.fetch_root(), &mut surviving_members);
        }

        let mut unique_freed_members: BTreeSet<(String, u64)> = BTreeSet::new();
        for retired_dir in &retired_paths {
            if let Some(record) = pre_sealed.get(retired_dir) {
                for m in &record.files {
                    let key = (m.sha256.clone(), m.size_bytes);
                    if !surviving_members.contains(&key) {
                        unique_freed_members.insert(key);
                    }
                }
            }
        }
        let reclaimed_unique_bytes: u64 = unique_freed_members.iter().map(|(_, sz)| *sz).sum();

        let mut skipped_busy_generations = 0_usize;
        for (dir, record) in &post_sealed {
            if !protected.contains(record) && hold_write(dir).is_err() {
                skipped_busy_generations += 1;
            }
        }

        Ok(GcReport {
            retired_generations: retired_paths,
            reclaimed_unique_bytes,
            skipped_busy_generations,
        })
    }

    /// Reclaim recognized pinned `.part`/`.part.json` transfer checkpoints,
    /// abandoned verified files left in `.fetch/`, and crashed unsealed
    /// generation staging directories containing only recognized member names.
    pub fn reclaim_failed_partials(&self) -> Result<PartialReclaimReport, SpeechPackError> {
        let _state = read_state_read_only(&self.shared.paths)?;
        if !plain_directory(&self.shared.paths.cache_root) {
            return Ok(PartialReclaimReport {
                removed_files: Vec::new(),
                reclaimed_bytes: 0,
            });
        }

        let _install_lock = hold_lock(
            self.shared.paths.install_lock_target(),
            LockOptions {
                timeout: Duration::from_millis(150),
                ..LockOptions::default()
            },
        )
        .map_err(|err| SpeechPackError::Busy(err.to_string()))?;

        let mut removed_files = Vec::new();
        let mut reclaimed_bytes = 0_u64;

        // Retryable failures can outlive the claim. Protect the whole family
        // across catalog revisions and shared members across families.
        let state = {
            let _lock =
                crate::policy::lock_state_for(&self.shared.paths, Duration::from_millis(75))?;
            read_state_read_only(&self.shared.paths)?
        };
        let wanted = |family: &FamilyDescriptor| {
            state.all_journals().any(|(_, journal)| {
                journal.claims.values().any(|claim| {
                    claim.family_id == family.family_id && claim.pending_target_digest.is_some()
                }) || journal
                    .families
                    .get(&family.family_id)
                    .is_some_and(|record| {
                        record.last_install_error.is_some() || record.last_upgrade_error.is_some()
                    })
            })
        };
        let mut protected = BTreeSet::new();
        let mut staging = BTreeMap::new();
        for family in self.shared.catalog.families() {
            if wanted(family) {
                for member in &family.members {
                    protected.insert(
                        self.shared
                            .paths
                            .fetch_member_destination(&member.sha256, &member.filename),
                    );
                }
            } else if let Ok(generation) = family.to_artifact_generation() {
                staging.insert(generation.key(), generation);
            }
        }
        let fetch = self.shared.paths.fetch_root();
        for member in self.shared.catalog.families().flat_map(|f| &f.members) {
            let dest = self
                .shared
                .paths
                .fetch_member_destination(&member.sha256, &member.filename);
            let Some(parent) = dest.parent() else {
                continue;
            };
            if protected.contains(&dest) || !plain_directory(&fetch) || !plain_directory(parent) {
                continue;
            }
            let sha_lower = member.sha256.to_ascii_lowercase();
            let partial = parent.join(format!(
                ".{}.{sha_lower}.part",
                member_basename(&member.filename)
            ));
            let partial_meta = partial.with_extension("part.json");

            for candidate in [&partial, &partial_meta, &dest] {
                if let Ok(meta) = fs::symlink_metadata(candidate)
                    && meta.file_type().is_file()
                    && !meta.file_type().is_symlink()
                {
                    let len = meta.len();
                    if fs::remove_file(candidate).is_ok() {
                        removed_files.push(candidate.to_path_buf());
                        reclaimed_bytes = reclaimed_bytes.saturating_add(len);
                    }
                }
            }
            let _ = fs::remove_dir(parent);
        }

        let generations_root = self.shared.paths.generations_root();
        if plain_directory(&generations_root)
            && let Ok(entries) = fs::read_dir(&generations_root)
        {
            for entry in entries.flatten() {
                let dir = entry.path();
                let name = entry.file_name();
                let Some(generation) = name.to_str().and_then(|key| staging.get(key)) else {
                    continue;
                };
                if !plain_directory(&dir) {
                    continue;
                }
                if dir.join(".generation.json").exists() || dir.join(".retiring.json").exists() {
                    continue;
                }
                let Ok(_dir_write_lock) = hold_write(&dir) else {
                    continue;
                };
                if generation.holds_only_members(&dir) {
                    for (file_path, len) in generation.discard_unsealed(&dir) {
                        removed_files.push(file_path);
                        reclaimed_bytes = reclaimed_bytes.saturating_add(len);
                    }
                }
            }
        }

        Ok(PartialReclaimReport {
            removed_files,
            reclaimed_bytes,
        })
    }

    /// Startup crash reconciliation scoped strictly to THIS journal (`self.scope`):
    /// - Clears stale `job.json` AND stale `pending_allow_metered_once` flags if
    ///   `install.lock` is not held (ensuring crashed `download_anyway` overrides
    ///   expire cleanly).
    /// - Re-emits idempotent local wake events ONLY for claimed families on THIS
    ///   journal where `published_epoch > notified_epoch`, advancing
    ///   `notified_epoch = max(notified_epoch, event.published_epoch)` ONLY after
    ///   `WakeSink::notify_route_ready` returns `Ok(())`.
    pub fn reconcile_startup(&self) -> Result<ReconcileReport, SpeechPackError> {
        let mut state = read_state_read_only(&self.shared.paths)?;

        let install_held = self
            .shared
            .paths
            .install_lock_target()
            .with_extension("lock")
            .exists()
            && lock_is_held(self.shared.paths.install_lock_target()).unwrap_or(false);

        let mut cleared_stale_job = false;
        if !install_held && self.shared.paths.job_file().exists() {
            remove_job(&self.shared.paths);
            cleared_stale_job = true;
        }

        let mut cleared_stale_metered_overrides = 0_usize;
        if !install_held
            && state
                .journal(&self.scope)
                .is_some_and(|j| j.claims.values().any(|c| c.pending_allow_metered_once))
        {
            update_state(&self.shared.paths, |st| {
                if let Some(j) = st
                    .installations
                    .get_mut(&self.scope.installation_id)
                    .and_then(|inst| inst.journals.get_mut(&self.scope.journal_id))
                {
                    for claim in j.claims.values_mut() {
                        if claim.pending_allow_metered_once {
                            claim.pending_allow_metered_once = false;
                            cleared_stale_metered_overrides += 1;
                        }
                    }
                }
                Ok(())
            })?;
            state = read_state_read_only(&self.shared.paths)?;
        }

        let pending_wakes: Vec<WakeEvent> = state
            .journal(&self.scope)
            .map(|journal| {
                journal
                    .families
                    .iter()
                    .filter_map(|(family_id, fam)| {
                        if journal.has_desired_claim_for_family(family_id)
                            && fam.published_epoch > fam.notified_epoch
                            && let Some(active) = &fam.active
                        {
                            Some(WakeEvent {
                                scope: self.scope.clone(),
                                family_id: family_id.clone(),
                                generation_key: active.generation_key.clone(),
                                descriptor_digest: active.descriptor_digest.clone(),
                                published_epoch: fam.published_epoch,
                            })
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut wakes_emitted = Vec::new();
        let mut wakes_failed = 0_usize;

        for event in pending_wakes {
            match self.shared.wake_sink.notify_route_ready(&event) {
                Ok(()) => {
                    self.advance_notified_epoch(
                        &self.scope,
                        &event.family_id,
                        event.published_epoch,
                    )?;
                    wakes_emitted.push(event);
                }
                Err(_) => {
                    wakes_failed += 1;
                }
            }
        }

        // The coordinator also reconciles on later wakes. Only the first
        // pass attempts cleanup, and a busy installer can wait until restart.
        if !self.shared.cleanup_attempted.swap(true, Ordering::AcqRel) && !install_held {
            let _ = self.gc_with_timeout(Duration::from_millis(75), false);
            let _ = self.reclaim_failed_partials();
        }

        Ok(ReconcileReport {
            cleared_stale_job,
            cleared_stale_metered_overrides,
            wakes_emitted,
            wakes_failed,
        })
    }

    /// Signal in-process shutdown/cancellation and join all spawned worker threads.
    pub fn shutdown_and_join(&self) {
        self.shared.shutting_down.store(true, Ordering::Release);
        {
            let guard = self.shared.active_jobs.lock().expect("lock active_jobs");
            for job in guard.values() {
                job.cancel.store(true, Ordering::Release);
            }
        }
        self.join_background_workers();
    }

    /// Join all spawned background worker threads without signalling shutdown
    /// (crate-internal / test harness helper).
    pub fn join_background_workers(&self) {
        let handles: Vec<thread::JoinHandle<()>> = {
            let mut guard = self.shared.worker_threads.lock().expect("lock workers");
            std::mem::take(&mut *guard)
        };
        for handle in handles {
            let _ = handle.join();
        }
    }

    // -------------------------------------------------------------------------
    // Internal helpers
    // -------------------------------------------------------------------------

    fn resolve_descriptor(
        &self,
        demand: &PackDemand,
    ) -> Result<&FamilyDescriptor, SpeechPackError> {
        let Some(family) = self.shared.catalog.family(&demand.family_id) else {
            return Err(SpeechPackError::UnknownPack {
                family_id: demand.family_id.clone(),
                profile_id: demand.profile_id.clone(),
            });
        };
        if family
            .profile_for_demand(&demand.profile_id, &demand.language_tag)
            .is_none()
        {
            return Err(SpeechPackError::UnknownPack {
                family_id: demand.family_id.clone(),
                profile_id: demand.profile_id.clone(),
            });
        }
        Ok(family)
    }

    fn mint_all_members(
        &self,
        descriptor: &FamilyDescriptor,
    ) -> Result<Vec<RuntimeFetchHandle>, SpeechPackError> {
        let mut handles = Vec::with_capacity(descriptor.members.len());
        for member in &descriptor.members {
            handles.push(
                self.shared
                    .fetch_authority
                    .mint_member(&descriptor.unit, member)?,
            );
        }
        Ok(handles)
    }

    fn can_mint_all_members(&self, descriptor: &FamilyDescriptor) -> bool {
        self.mint_all_members(descriptor).is_ok()
    }

    fn register_claimant_in_memory(&self, demand: &PackDemand, claimant_id: &str) {
        let mut guard = self.shared.claimants.lock().expect("lock claimants");
        guard
            .entry(self.scope.clone())
            .or_default()
            .entry(demand.family_id.clone())
            .or_default()
            .entry(demand.profile_id.clone())
            .or_default()
            .insert(claimant_id.to_owned());
    }

    fn advance_notified_epoch(
        &self,
        scope: &JournalScope,
        family_id: &str,
        observed_published_epoch: u64,
    ) -> Result<(), SpeechPackError> {
        update_state(&self.shared.paths, |st| {
            if let Some(fam) = st
                .installations
                .get_mut(&scope.installation_id)
                .and_then(|inst| inst.journals.get_mut(&scope.journal_id))
                .and_then(|j| j.families.get_mut(family_id))
            {
                fam.notified_epoch = fam.notified_epoch.max(observed_published_epoch);
            }
            Ok(())
        })?;
        Ok(())
    }

    /// Synchronously commit THIS journal's durable claim + `pending_target_digest`
    /// + bumped `operation_epoch` BEFORE spawning any background worker.
    fn commit_pending_claim(
        &self,
        demand: &PackDemand,
        digest: &str,
        metered: MeteredOverride,
        clear_rollback_suppression: bool,
    ) -> Result<u64, SpeechPackError> {
        let allow_once = metered == MeteredOverride::AllowOnce;
        let op_epoch = update_state(&self.shared.paths, |state| {
            let new_epoch = state.bump_epoch();
            let journal = state.journal_mut(&self.scope);
            let fam = insert_pending_claim(journal, demand, digest, new_epoch, allow_once);
            if clear_rollback_suppression {
                fam.rolled_back_from_digest = None;
            }
            Ok(new_epoch)
        })?;
        Ok(op_epoch)
    }

    /// Shared preparation for `start_install` and `install_blocking`:
    /// validates catalog & mintability, quarantines damaged active generation
    /// (failing `Busy` if leased), handles local-already-sealed zero-network bind,
    /// enforces `MeteredBlocked`, and synchronously commits durable claim + epoch.
    fn prepare_explicit_install(
        &self,
        demand: &PackDemand,
        metered: MeteredOverride,
    ) -> Result<(FamilyDescriptor, String, bool, u64), SpeechPackError> {
        let state = read_state_read_only(&self.shared.paths)?;
        let descriptor = self.resolve_descriptor(demand)?.clone();
        if !self.shared.catalog.is_descriptor_admitted(&descriptor) {
            return Err(SpeechPackError::Withdrawn {
                family_id: descriptor.family_id.clone(),
                revision: descriptor.revision.clone(),
            });
        }
        let digest = descriptor.descriptor_digest();

        // Verify all members mintable BEFORE touching state.json or cache.
        let _ = self.mint_all_members(&descriptor)?;

        // Check whether THIS journal's active generation is damaged (only quarantine
        // damaged dirs; keep intact compatible predecessors alive during upgrades!).
        if let Some(journal) = state.journal(&self.scope)
            && let Some(fam) = journal.families.get(&demand.family_id)
            && let Some(active) = fam.active.as_ref()
            && !self.shared.catalog.is_withdrawn(
                &active.family_id,
                &active.revision,
                &active.descriptor_digest,
            )
            && let Ok(inv) = active.to_artifact_generation()
        {
            let gen_dir = inv.directory(&self.shared.paths.generations_root());
            let marked_faulty = fam.active_integrity_failed_digest.as_deref()
                == Some(active.descriptor_digest.as_str());
            if gen_dir.exists() && (marked_faulty || !inv.is_sealed(&gen_dir)) {
                fs::create_dir_all(&self.shared.paths.cache_root)?;
                let _install_lock = hold_lock(
                    self.shared.paths.install_lock_target(),
                    LockOptions {
                        timeout: Duration::from_secs(10),
                        ..LockOptions::default()
                    },
                )
                .map_err(|err| SpeechPackError::Busy(err.to_string()))?;
                remove_job(&self.shared.paths);

                if gen_dir.exists() && !inv.is_sealed(&gen_dir) {
                    let _write_lock = hold_write(&gen_dir).map_err(|err| {
                        SpeechPackError::Busy(format!(
                            "cannot repair generation while leased: {err}"
                        ))
                    })?;
                    let damaged_root = self.shared.paths.damaged_root();
                    fs::create_dir_all(&damaged_root)?;
                    let epoch = update_state(&self.shared.paths, |st| {
                        let e = st.bump_epoch();
                        if let Some(f) = st
                            .installations
                            .get_mut(&self.scope.installation_id)
                            .and_then(|inst| inst.journals.get_mut(&self.scope.journal_id))
                            .and_then(|j| j.families.get_mut(&demand.family_id))
                        {
                            f.active_integrity_failed_digest = None;
                        }
                        Ok(e)
                    })?;
                    let dest = damaged_root.join(format!("{}-{epoch}", active.generation_key));
                    fs::rename(&gen_dir, &dest)?;
                } else {
                    // False alarm or already repaired; clear stale integrity flag.
                    let _ = update_state(&self.shared.paths, |st| {
                        if let Some(f) = st
                            .installations
                            .get_mut(&self.scope.installation_id)
                            .and_then(|inst| inst.journals.get_mut(&self.scope.journal_id))
                            .and_then(|j| j.families.get_mut(&demand.family_id))
                        {
                            f.active_integrity_failed_digest = None;
                        }
                        Ok(())
                    });
                }
            }
        }

        // Fast-path local bind if exact `digest` is ALREADY sealed on disk (0 network bytes,
        // safe even on a metered connection without needing `AllowOnce`!).
        if let Ok(gen_inv) = descriptor.to_artifact_generation() {
            let gen_dir = gen_inv.directory(&self.shared.paths.generations_root());
            if gen_dir.is_dir()
                && let Some(claim_epoch) =
                    self.try_bind_already_sealed_local(demand, &descriptor, &digest)?
            {
                return Ok((descriptor, digest, true, claim_epoch));
            }
        }

        let metered_now = self.shared.metered_provider.metered_state();
        if metered == MeteredOverride::DeferOnMetered
            && metered_now == MeteredConnectionState::Metered
        {
            return Err(SpeechPackError::MeteredBlocked);
        }

        // Synchronously persist durable claim + pending target + bumped operation_epoch
        // BEFORE spawning any worker so paired-phone disconnect and rapid cancel are safe.
        let claim_epoch = self.commit_pending_claim(demand, &digest, metered, true)?;

        Ok((descriptor, digest, false, claim_epoch))
    }

    /// TOCTOU-safe local bind of an already-sealed generation under `install.lock`.
    /// Returns `Ok(Some(claim_epoch))` if the exact `digest` generation was verified and published
    /// to THIS journal with zero network bytes, or `Ok(None)` if missing/tampered.
    fn try_bind_already_sealed_local(
        &self,
        demand: &PackDemand,
        descriptor: &FamilyDescriptor,
        digest: &str,
    ) -> Result<Option<u64>, SpeechPackError> {
        let generation = descriptor.to_artifact_generation()?;
        let gen_dir = generation.directory(&self.shared.paths.generations_root());
        if !gen_dir.is_dir() {
            return Ok(None);
        }

        fs::create_dir_all(&self.shared.paths.cache_root)?;
        let _install_lock = hold_lock(
            self.shared.paths.install_lock_target(),
            LockOptions {
                timeout: Duration::from_secs(10),
                ..LockOptions::default()
            },
        )
        .map_err(|err| SpeechPackError::Busy(err.to_string()))?;

        if !gen_dir.is_dir()
            || !generation.is_sealed(&gen_dir)
            || self
                .shared
                .readiness_probe
                .verify_staged(descriptor, &gen_dir)
                .is_err()
        {
            return Ok(None);
        }

        let wake_event = update_state(&self.shared.paths, |state| {
            let new_epoch = state.bump_epoch();
            let new_ref = PublishedGenerationRef::from_descriptor(descriptor, new_epoch)?;
            let journal = state.journal_mut(&self.scope);
            let fam_snapshot = journal.families.get(&descriptor.family_id);
            let prior_activated_digest = journal
                .claims
                .get(&demand.language_tag)
                .filter(|c| c.family_id == descriptor.family_id)
                .and_then(|c| resolve_claim_prior_activated_digest(fam_snapshot, c));
            journal.claims.insert(
                demand.language_tag.clone(),
                LanguageClaim {
                    family_id: descriptor.family_id.clone(),
                    profile_id: demand.profile_id.clone(),
                    desired: true,
                    pending_target_digest: None,
                    operation_epoch: new_epoch,
                    pending_allow_metered_once: false,
                    claim_epoch: new_epoch,
                    activated_generation_digest: Some(digest.to_owned()),
                    pending_rollback_activation: Some(RollbackActivationSnapshot {
                        for_claim_epoch: new_epoch,
                        prior_activated_digest,
                    }),
                },
            );
            journal
                .last_operation_epochs
                .insert(demand.language_tag.clone(), new_epoch);
            journal.last_cancel_receipts.remove(&demand.language_tag);

            let fam = journal
                .families
                .entry(descriptor.family_id.clone())
                .or_default();
            let already_active_same = fam
                .active
                .as_ref()
                .is_some_and(|a| a.descriptor_digest == digest);
            if !already_active_same {
                if let Some(prev) = fam.active.take()
                    && !self.shared.catalog.is_withdrawn(
                        &prev.family_id,
                        &prev.revision,
                        &prev.descriptor_digest,
                    )
                {
                    fam.predecessor = Some(prev);
                }
                fam.active = Some(new_ref.clone());
                fam.deferred_uncommitted_revert_digest = None;
            }
            fam.published_epoch = new_epoch;
            fam.last_install_error = None;
            fam.last_upgrade_error = None;
            fam.active_integrity_failed_digest = None;
            fam.rolled_back_from_digest = None;

            Ok(WakeEvent {
                scope: self.scope.clone(),
                family_id: descriptor.family_id.clone(),
                generation_key: new_ref.generation_key,
                descriptor_digest: new_ref.descriptor_digest,
                published_epoch: new_epoch,
            })
        })?;
        drop(_install_lock);

        if self
            .shared
            .wake_sink
            .notify_route_ready(&wake_event)
            .is_ok()
        {
            let _ = self.advance_notified_epoch(
                &self.scope,
                &descriptor.family_id,
                wake_event.published_epoch,
            );
        }

        Ok(Some(wake_event.published_epoch))
    }

    fn get_or_create_active_job(
        &self,
        family_id: &str,
        descriptor_digest: &str,
        origin: JobOrigin,
    ) -> (Arc<ActiveJob>, bool) {
        let mut guard = self.shared.active_jobs.lock().expect("lock active_jobs");
        let key = (family_id.to_owned(), descriptor_digest.to_owned());
        if let Some(existing) = guard.get(&key) {
            existing.upgrade_origin(origin);
            return (Arc::clone(existing), false);
        }
        let job = Arc::new(ActiveJob::new(origin));
        guard.insert(key, Arc::clone(&job));
        (job, true)
    }

    fn spawn_or_attach_background_job(
        &self,
        demand: PackDemand,
        descriptor: FamilyDescriptor,
        digest: String,
        origin: JobOrigin,
    ) -> Arc<ActiveJob> {
        let (job, is_owner) = self.get_or_create_active_job(&descriptor.family_id, &digest, origin);
        if is_owner {
            let shared = Arc::clone(&self.shared);
            let scope = self.scope.clone();
            let job_bg = Arc::clone(&job);
            let digest_bg = digest.clone();
            let handle = thread::spawn(move || {
                let _ = Self::run_install_job_and_finalize(
                    Arc::clone(&shared),
                    scope,
                    &demand,
                    &descriptor,
                    &digest_bg,
                    Arc::clone(&job_bg),
                );
            });
            self.shared
                .worker_threads
                .lock()
                .expect("lock workers")
                .push(handle);
        }

        #[cfg(feature = "runtime-fetch-test")]
        self.invoke_after_spawn_hook();

        job
    }

    fn trip_local_job_cancel(&self, family_id: &str, descriptor_digest: &str) {
        let guard = self.shared.active_jobs.lock().expect("lock active_jobs");
        if let Some(job) = guard.get(&(family_id.to_owned(), descriptor_digest.to_owned())) {
            job.cancel.store(true, Ordering::Release);
        }
    }

    fn try_offline_transfer(
        &self,
        demand: &PackDemand,
        bytes_received: Option<u64>,
    ) -> PackTransferEstimate {
        if let Ok(desc) = self.resolve_descriptor(demand) {
            compute_pack_plan(
                &self.shared.paths,
                desc,
                self.shared.runtime_bytes,
                self.shared.headroom_bytes,
                self.shared.stage_ops.hard_links_proved(),
                self.shared.disk_provider.as_ref(),
                bytes_received,
            )
            .transfer
        } else {
            PackTransferEstimate {
                model_bytes: None,
                runtime_bytes: self.shared.runtime_bytes,
                notices_bytes: None,
                incremental_bytes: None,
                bytes_received,
                bytes_total: None,
                total_bytes_complete: false,
                resumable_bytes: 0,
                free_space_bytes: self
                    .shared
                    .disk_provider
                    .available_bytes(&self.shared.paths.cache_root)
                    .ok(),
                required_space_bytes: None,
            }
        }
    }

    fn unknown_snapshot(
        &self,
        metered: MeteredConnectionState,
        metered_supported: bool,
        reason: &str,
        transfer: PackTransferEstimate,
    ) -> HostPackSnapshot {
        HostPackSnapshot {
            state: HostPackReadinessState::Unknown,
            usable_generation: None,
            predecessor_usable: false,
            update_status: PackUpdateStatus::None,
            upgrade_error_code: None,
            operation_epoch: 0,
            operation_id: None,
            active_operation: None,
            metered_connection: metered,
            metered_detection_supported: metered_supported,
            transfer,
            disk_used_bytes: 0,
            reclaimable_bytes: 0,
            peak_install_bytes: 0,
            shared_with_other_languages: false,
            shared_with_other_journals: false,
            rollback_available: false,
            notices_available: false,
            reason_code: Some(reason.to_owned()),
        }
    }

    fn failed_snapshot(
        &self,
        demand: &PackDemand,
        state: HostPackReadinessState,
        reason: &str,
    ) -> HostPackSnapshot {
        let metered = self.shared.metered_provider.metered_state();
        let metered_supported = self.shared.metered_provider.metered_detection_supported();
        let transfer = self.try_offline_transfer(demand, None);
        let peak_install_bytes = transfer.required_space_bytes.unwrap_or(0);
        let op_epoch = read_state_read_only(&self.shared.paths)
            .ok()
            .and_then(|s| {
                s.journal(&self.scope)
                    .map(|j| j.current_operation_epoch(&demand.language_tag))
            })
            .unwrap_or(0);
        HostPackSnapshot {
            state,
            usable_generation: None,
            predecessor_usable: false,
            update_status: PackUpdateStatus::None,
            upgrade_error_code: None,
            operation_epoch: op_epoch,
            operation_id: None,
            active_operation: None,
            metered_connection: metered,
            metered_detection_supported: metered_supported,
            transfer,
            disk_used_bytes: 0,
            reclaimable_bytes: 0,
            peak_install_bytes,
            shared_with_other_languages: false,
            shared_with_other_journals: false,
            rollback_available: false,
            notices_available: self.resolve_descriptor(demand).is_ok(),
            reason_code: Some(reason.to_owned()),
        }
    }

    fn collect_journal_family_members(
        &self,
        fam_rec: &crate::policy::JournalFamilyRecord,
        out: &mut BTreeSet<(String, u64)>,
    ) {
        for candidate in [fam_rec.active.as_ref(), fam_rec.predecessor.as_ref()]
            .into_iter()
            .flatten()
        {
            if self.shared.catalog.is_withdrawn(
                &candidate.family_id,
                &candidate.revision,
                &candidate.descriptor_digest,
            ) {
                continue;
            }
            if let Ok(inv) = candidate.to_artifact_generation() {
                let dir = inv.directory(&self.shared.paths.generations_root());
                if generation_structurally_complete_for_inventory(&inv, &dir) {
                    for m in &candidate.members {
                        out.insert((m.sha256.clone(), m.size_bytes));
                    }
                }
            }
        }
    }

    fn compute_storage_accounting(
        &self,
        demand: &PackDemand,
        descriptor: &FamilyDescriptor,
        state: &RegistryState,
        plan: &PackPlan,
    ) -> PackStorageAccounting {
        let notices_available = descriptor.notice_is_compiled_in()
            || descriptor
                .members
                .iter()
                .any(|m| m.role == MemberRole::Notice && m.filename == "NOTICE.txt");
        let peak_install_bytes = plan.required_space_bytes;

        let Some(journal) = state.journal(&self.scope) else {
            return PackStorageAccounting {
                installed_bytes: 0,
                reclaimable_bytes: 0,
                peak_install_bytes,
                shared_with_other_languages: false,
                shared_with_other_journals: false,
                rollback_available: false,
                notices_available,
            };
        };

        if !journal.has_desired_claim_for_language(&demand.language_tag, &demand.family_id) {
            return PackStorageAccounting {
                installed_bytes: 0,
                reclaimable_bytes: 0,
                peak_install_bytes,
                shared_with_other_languages: false,
                shared_with_other_journals: false,
                rollback_available: false,
                notices_available,
            };
        }

        let shared_with_other_languages = journal.claims.iter().any(|(lang, c)| {
            lang != &demand.language_tag && c.desired && c.family_id == demand.family_id
        });
        let shared_with_other_journals =
            state.any_other_journal_desires_family(&self.scope, &demand.family_id);

        let mut family_members: BTreeSet<(String, u64)> = BTreeSet::new();
        let mut rollback_available = false;
        if let Some(fam_rec) = journal.families.get(&demand.family_id) {
            self.collect_journal_family_members(fam_rec, &mut family_members);
            rollback_available = fam_rec.predecessor.as_ref().is_some_and(|pred| {
                !self.shared.catalog.is_withdrawn(
                    &pred.family_id,
                    &pred.revision,
                    &pred.descriptor_digest,
                ) && pred.to_artifact_generation().ok().is_some_and(|inv| {
                    let dir = inv.directory(&self.shared.paths.generations_root());
                    generation_structurally_complete_for_inventory(&inv, &dir)
                })
            });
        }

        let installed_bytes: u64 = family_members.iter().map(|(_, sz)| *sz).sum();

        let reclaimable_bytes = if shared_with_other_languages || shared_with_other_journals {
            0
        } else {
            let mut protected_elsewhere: BTreeSet<(String, u64)> = BTreeSet::new();
            for (other_scope, other_journal) in state.all_journals() {
                for (other_fam_id, other_fam_rec) in &other_journal.families {
                    if other_scope == self.scope && other_fam_id == &demand.family_id {
                        continue;
                    }
                    if !other_journal.has_desired_claim_for_family(other_fam_id) {
                        continue;
                    }
                    self.collect_journal_family_members(other_fam_rec, &mut protected_elsewhere);
                }
            }
            family_members
                .iter()
                .filter(|key| !protected_elsewhere.contains(*key))
                .map(|(_, sz)| *sz)
                .sum()
        };

        PackStorageAccounting {
            installed_bytes,
            reclaimable_bytes,
            peak_install_bytes,
            shared_with_other_languages,
            shared_with_other_journals,
            rollback_available,
            notices_available,
        }
    }

    /// Test-only: run `hook` each time a caller launches or attaches to a transfer job.
    #[cfg(feature = "runtime-fetch-test")]
    pub fn set_after_spawn_hook(&self, hook: Option<Arc<dyn Fn() + Send + Sync>>) {
        *self
            .shared
            .after_spawn_hook
            .lock()
            .expect("lock after_spawn_hook") = hook;
    }

    #[cfg(feature = "runtime-fetch-test")]
    fn invoke_after_spawn_hook(&self) {
        let hook = self
            .shared
            .after_spawn_hook
            .lock()
            .expect("lock after_spawn_hook")
            .clone();
        if let Some(cb) = hook {
            cb();
        }
    }

    #[cfg(all(test, feature = "full-tests", feature = "runtime-fetch-test"))]
    pub(crate) fn set_job_write_observer(&self, observer: Option<JobWriteObserver>) {
        *self
            .shared
            .job_write_observer
            .lock()
            .expect("lock job_write_observer") = observer;
    }

    fn persist_job_record(shared: &ManagerShared, record: &JobRecord) -> io::Result<()> {
        #[cfg(all(test, feature = "full-tests", feature = "runtime-fetch-test"))]
        {
            let observer = shared
                .job_write_observer
                .lock()
                .expect("lock job_write_observer")
                .clone();
            if let Some(observer) = observer
                && let Some(injected_err) = observer(record)
            {
                return Err(injected_err);
            }
        }
        write_job(&shared.paths, record)
    }

    fn snapshot_in_process_jobs(&self) -> HashMap<(String, String), ActiveJobProgress> {
        let guard = self.shared.active_jobs.lock().expect("lock active_jobs");
        guard
            .iter()
            .map(|(k, job)| (k.clone(), job.snapshot_progress()))
            .collect()
    }

    fn build_snapshot_from_state(
        &self,
        demand: &PackDemand,
        intent: JournalSpeechIntent,
        state: &RegistryState,
        in_process_jobs: &HashMap<(String, String), ActiveJobProgress>,
        metered: MeteredConnectionState,
        metered_supported: bool,
    ) -> HostPackSnapshot {
        let Ok(descriptor) = self.resolve_descriptor(demand) else {
            return HostPackSnapshot {
                state: HostPackReadinessState::TargetUnsupported,
                usable_generation: None,
                predecessor_usable: false,
                update_status: PackUpdateStatus::None,
                upgrade_error_code: None,
                operation_epoch: 0,
                operation_id: None,
                active_operation: None,
                metered_connection: metered,
                metered_detection_supported: metered_supported,
                transfer: self.try_offline_transfer(demand, None),
                disk_used_bytes: 0,
                reclaimable_bytes: 0,
                peak_install_bytes: 0,
                shared_with_other_languages: false,
                shared_with_other_journals: false,
                rollback_available: false,
                notices_available: false,
                reason_code: Some("unknown_pack".to_owned()),
            };
        };

        let catalog_digest = descriptor.descriptor_digest();
        let journal = state.journal(&self.scope);
        let this_claim = journal
            .and_then(|j| j.claims.get(&demand.language_tag))
            .filter(|c| c.desired && c.family_id == demand.family_id);
        let claimed = this_claim.is_some();
        let fam_rec = journal.and_then(|j| j.families.get(&demand.family_id));
        let op_epoch = journal.map_or(0, |j| j.current_operation_epoch(&demand.language_tag));

        // Observe an active job ONLY when THIS journal's own claim actively targets
        // that exact `(family_id, pending_target_digest)` and is not opted out.
        let active_job_info = if !intent.opted_out {
            this_claim
                .and_then(|c| c.pending_target_digest.as_deref())
                .and_then(|target_digest| {
                    self.observe_active_job_exact(&demand.family_id, target_digest, in_process_jobs)
                })
        } else {
            None
        };

        let mut plan = compute_pack_plan(
            &self.shared.paths,
            descriptor,
            self.shared.runtime_bytes,
            self.shared.headroom_bytes,
            self.shared.stage_ops.hard_links_proved(),
            self.shared.disk_provider.as_ref(),
            active_job_info.as_ref().and_then(|j| j.bytes_received),
        );
        if active_job_info.is_some() && plan.transfer.bytes_received.is_none() {
            plan.transfer.bytes_received = Some(plan.transfer.resumable_bytes);
        }
        let accounting = self.compute_storage_accounting(demand, descriptor, state, &plan);

        let make_snap = |readiness_state: HostPackReadinessState,
                         usable_generation: Option<InstalledPackGeneration>,
                         predecessor_usable: bool,
                         update_status: PackUpdateStatus,
                         upgrade_error_code: Option<String>,
                         reason_code: Option<&str>| {
            let active_operation = if op_epoch > 0 {
                if usable_generation.is_some() && update_status == PackUpdateStatus::Downloading {
                    Some(ActiveOperation {
                        id: format_operation_id(op_epoch),
                        epoch: op_epoch,
                        kind: OperationKind::Update,
                    })
                } else if matches!(
                    readiness_state,
                    HostPackReadinessState::Downloading | HostPackReadinessState::Verifying
                ) {
                    Some(ActiveOperation {
                        id: format_operation_id(op_epoch),
                        epoch: op_epoch,
                        kind: OperationKind::Install,
                    })
                } else {
                    None
                }
            } else {
                None
            };
            let operation_id = active_operation.as_ref().map(|op| op.id.clone());
            HostPackSnapshot {
                state: readiness_state,
                usable_generation,
                predecessor_usable,
                update_status,
                upgrade_error_code,
                operation_epoch: op_epoch,
                operation_id,
                active_operation,
                metered_connection: metered,
                metered_detection_supported: metered_supported,
                transfer: plan.transfer.clone(),
                disk_used_bytes: accounting.installed_bytes,
                reclaimable_bytes: accounting.reclaimable_bytes,
                peak_install_bytes: accounting.peak_install_bytes,
                shared_with_other_languages: accounting.shared_with_other_languages,
                shared_with_other_journals: accounting.shared_with_other_journals,
                rollback_available: accounting.rollback_available,
                notices_available: accounting.notices_available,
                reason_code: reason_code.map(str::to_owned),
            }
        };

        // 1. Portable per-language opt-out ALWAYS takes precedence — even when a sibling
        //    language or another journal keeps the physical generation sealed on disk.
        if intent.opted_out {
            return make_snap(
                HostPackReadinessState::Suppressed,
                None,
                false,
                PackUpdateStatus::None,
                None,
                Some("journal_opted_out"),
            );
        }

        // 2. Usable active generation requires THIS journal's own durable language claim
        //    plus intact, non-withdrawn, non-faulted active generation.
        let usable_active = if claimed {
            fam_rec
                .and_then(|rec| rec.active.as_ref())
                .and_then(|active| {
                    if self.shared.catalog.is_withdrawn(
                        &active.family_id,
                        &active.revision,
                        &active.descriptor_digest,
                    ) {
                        return None;
                    }
                    if fam_rec.and_then(|r| r.active_integrity_failed_digest.as_deref())
                        == Some(active.descriptor_digest.as_str())
                    {
                        return None;
                    }
                    let inv = active.to_artifact_generation().ok()?;
                    let dir = inv.directory(&self.shared.paths.generations_root());
                    if !generation_structurally_complete_for_inventory(&inv, &dir) {
                        return None;
                    }
                    Some((
                        active,
                        InstalledPackGeneration {
                            generation_id: active.descriptor_digest.clone(),
                            family_id: demand.family_id.clone(),
                            profile_id: demand.profile_id.clone(),
                            host_bundle_ref: dir.to_str().map(str::to_owned),
                            host_bundle_path: Some(dir),
                        },
                    ))
                })
        } else {
            None
        };

        if let Some((active_ref, installed_gen)) = usable_active {
            let active_is_predecessor_to_catalog = active_ref.descriptor_digest != catalog_digest;
            let upgrade_err = fam_rec
                .and_then(|rec| rec.last_upgrade_error.as_ref())
                .filter(|err| err.target_descriptor_digest == catalog_digest);

            let (update_status, upgrade_error_code) = if active_job_info
                .as_ref()
                .is_some_and(|j| j.descriptor_digest == catalog_digest)
            {
                (PackUpdateStatus::Downloading, None)
            } else if let Some(err) = upgrade_err {
                (PackUpdateStatus::Failed, Some(err.error_code.clone()))
            } else if active_is_predecessor_to_catalog
                && metered == MeteredConnectionState::Metered
                && fam_rec.and_then(|r| r.rolled_back_from_digest.as_deref())
                    != Some(catalog_digest.as_str())
            {
                (PackUpdateStatus::MeteredHold, None)
            } else {
                (PackUpdateStatus::None, None)
            };

            return make_snap(
                HostPackReadinessState::Ready,
                Some(installed_gen),
                active_is_predecessor_to_catalog || accounting.rollback_available,
                update_status,
                upgrade_error_code,
                None,
            );
        }

        // 3. Withdrawn catalog family.
        if !self.shared.catalog.is_descriptor_admitted(descriptor) {
            return make_snap(
                HostPackReadinessState::TargetUnsupported,
                None,
                false,
                PackUpdateStatus::None,
                None,
                Some("pack_withdrawn"),
            );
        }

        // 4. Damaged or integrity-faulted active generation on THIS claimed journal.
        let has_damaged_active = claimed
            && fam_rec
                .and_then(|rec| rec.active.as_ref())
                .is_some_and(|active| {
                    !self.shared.catalog.is_withdrawn(
                        &active.family_id,
                        &active.revision,
                        &active.descriptor_digest,
                    ) && (fam_rec.and_then(|r| r.active_integrity_failed_digest.as_deref())
                        == Some(active.descriptor_digest.as_str())
                        || active.to_artifact_generation().ok().is_some_and(|inv| {
                            inv.directory(&self.shared.paths.generations_root())
                                .exists()
                        }))
                });
        if has_damaged_active {
            return make_snap(
                HostPackReadinessState::FailedIntegrity,
                None,
                false,
                PackUpdateStatus::None,
                None,
                Some("generation_integrity_failed"),
            );
        }

        // 5. Active download/verifying strictly matching THIS journal's pending claim.
        if let Some(job_info) = active_job_info {
            let phase_state = if job_info.phase == "verifying" {
                HostPackReadinessState::Verifying
            } else {
                HostPackReadinessState::Downloading
            };
            return make_snap(phase_state, None, false, PackUpdateStatus::None, None, None);
        }

        // 6. Persisted async first-install failure (survives paired-phone disconnect / restart).
        if let Some(err) = fam_rec
            .and_then(|rec| rec.last_install_error.as_ref())
            .filter(|err| err.target_descriptor_digest == catalog_digest)
        {
            let still_applies = match err.state {
                HostPackReadinessState::LowDisk => !plan.has_enough_disk_space(),
                HostPackReadinessState::MeteredHold => metered == MeteredConnectionState::Metered,
                _ => true,
            };
            if still_applies {
                return make_snap(
                    err.state,
                    None,
                    false,
                    PackUpdateStatus::None,
                    None,
                    Some(&err.error_code),
                );
            }
        }

        // 7. Fetch authority admission.
        if !self.can_mint_all_members(descriptor) {
            return make_snap(
                HostPackReadinessState::TargetUnsupported,
                None,
                false,
                PackUpdateStatus::None,
                None,
                Some("component_not_fetched"),
            );
        }

        // 8. Portable journal auto_download == false (manual mode).
        if !intent.auto_download {
            return make_snap(
                HostPackReadinessState::NotInstalledManual,
                None,
                false,
                PackUpdateStatus::None,
                None,
                Some("auto_download_disabled"),
            );
        }

        // 9. Live host metered connection (unless zero network bytes remain because
        //    exact generation is already sealed locally on disk).
        if metered == MeteredConnectionState::Metered && plan.model_and_notice_network_bytes > 0 {
            return make_snap(
                HostPackReadinessState::MeteredHold,
                None,
                false,
                PackUpdateStatus::None,
                None,
                Some("metered_connection"),
            );
        }

        // 10. Free disk space check.
        if !plan.has_enough_disk_space() {
            return make_snap(
                HostPackReadinessState::LowDisk,
                None,
                false,
                PackUpdateStatus::None,
                None,
                Some("low_disk"),
            );
        }

        make_snap(
            HostPackReadinessState::NotInstalledAuto,
            None,
            false,
            PackUpdateStatus::None,
            None,
            None,
        )
    }

    fn observe_active_job_exact(
        &self,
        family_id: &str,
        expected_digest: &str,
        in_process_jobs: &HashMap<(String, String), ActiveJobProgress>,
    ) -> Option<ObservedJob> {
        if let Some(&progress) =
            in_process_jobs.get(&(family_id.to_owned(), expected_digest.to_owned()))
        {
            return Some(ObservedJob {
                descriptor_digest: expected_digest.to_owned(),
                phase: progress.phase.as_str().to_owned(),
                bytes_received: progress.bytes_received,
            });
        }
        let rec = read_job_read_only(&self.shared.paths)?;
        if rec.family_id != family_id || rec.descriptor_digest != expected_digest {
            return None;
        }
        if !lock_is_held(self.shared.paths.install_lock_target()).unwrap_or(false) {
            return None;
        }
        Some(ObservedJob {
            descriptor_digest: rec.descriptor_digest,
            phase: rec.phase,
            bytes_received: rec.bytes_received,
        })
    }

    fn run_install_job_and_finalize(
        shared: Arc<ManagerShared>,
        initiating_scope: JournalScope,
        demand: &PackDemand,
        descriptor: &FamilyDescriptor,
        digest: &str,
        job: Arc<ActiveJob>,
    ) -> Result<HostPackSnapshot, SpeechPackError> {
        let exec = Self::run_install_job(
            Arc::clone(&shared),
            &initiating_scope,
            descriptor,
            Arc::clone(&job),
        );

        // Remove in-process active job BEFORE computing the final snapshot so
        // callers and attached waiters never observe stale `Downloading`.
        {
            let mut guard = shared.active_jobs.lock().expect("lock active_jobs");
            let key = (descriptor.family_id.clone(), digest.to_owned());
            if guard.get(&key).is_some_and(|cur| Arc::ptr_eq(cur, &job)) {
                guard.remove(&key);
            }
        }

        let final_outcome = match exec {
            Ok(()) => {
                let manager_view = HostSpeechPackManager {
                    shared: Arc::clone(&shared),
                    scope: initiating_scope,
                };
                Ok(manager_view.probe(demand, JournalSpeechIntent::default()))
            }
            Err(err) => Err(err),
        };

        job.complete(match &final_outcome {
            Ok(snap) => Ok(snap.clone()),
            Err(err) => Err(clone_error(err)),
        });
        final_outcome
    }

    fn run_install_job(
        shared: Arc<ManagerShared>,
        initiating_scope: &JournalScope,
        descriptor: &FamilyDescriptor,
        job: Arc<ActiveJob>,
    ) -> Result<(), SpeechPackError> {
        let digest = descriptor.descriptor_digest();
        let abort_reason = AtomicU8::new(ABORT_NONE);

        let check_abort = || -> u8 {
            if shared.shutting_down.load(Ordering::Acquire)
                || job.cancel.load(Ordering::Acquire)
                || !shared.catalog.is_descriptor_admitted(descriptor)
            {
                abort_reason.store(ABORT_CANCELLED, Ordering::Release);
                return ABORT_CANCELLED;
            }
            let Ok(st) = read_state_read_only(&shared.paths) else {
                abort_reason.store(ABORT_CANCELLED, Ordering::Release);
                return ABORT_CANCELLED;
            };
            let metered_now = shared.metered_provider.metered_state();
            if st.any_journal_wants_pending_target(&descriptor.family_id, &digest, metered_now) {
                return ABORT_NONE;
            }
            if metered_now == MeteredConnectionState::Metered
                && st.any_journal_wants_pending_target_any_network(&descriptor.family_id, &digest)
            {
                abort_reason.store(ABORT_METERED, Ordering::Release);
                return ABORT_METERED;
            }
            abort_reason.store(ABORT_CANCELLED, Ordering::Release);
            ABORT_CANCELLED
        };

        let is_cancelled = || -> bool { check_abort() != ABORT_NONE };

        let result = Self::run_install_job_inner(
            &shared,
            initiating_scope,
            descriptor,
            &digest,
            &job,
            &is_cancelled,
            &abort_reason,
        );

        // On a real transfer failure (Integrity, ProbeFailed, LowDisk, MeteredBlocked,
        // Download, Io): expire one-shot `pending_allow_metered_once`, clear
        // `pending_target_digest`, and persist typed failure state for `probe()`.
        // Do NOT wipe durable claims on `Cancelled` or `Busy` (explicit cancel/remove/pause
        // already updated the calling journal's claim under `state.json.lock`, and in-process
        // `shutdown_and_join` must never erase another process's or surviving journal's claim!).
        if let Err(err) = &result
            && !matches!(err, SpeechPackError::Cancelled | SpeechPackError::Busy(_))
        {
            let _ = update_state(&shared.paths, |st| {
                let failed_epoch = st.bump_epoch();
                for inst in st.installations.values_mut() {
                    for journal in inst.journals.values_mut() {
                        let mut matched_langs = Vec::new();
                        for (lang, claim) in &mut journal.claims {
                            if claim.family_id == descriptor.family_id
                                && claim.pending_target_digest.as_deref() == Some(digest.as_str())
                            {
                                matched_langs.push(lang.clone());
                                claim.pending_allow_metered_once = false;
                                claim.pending_target_digest = None;
                                claim.operation_epoch = failed_epoch;
                            }
                        }
                        if !matched_langs.is_empty() {
                            for lang in &matched_langs {
                                journal
                                    .last_operation_epochs
                                    .insert(lang.clone(), failed_epoch);
                            }
                            let fam = journal
                                .families
                                .entry(descriptor.family_id.clone())
                                .or_default();
                            let has_usable_incumbent = fam.active.as_ref().is_some_and(|inc| {
                                !shared.catalog.is_withdrawn(
                                    &inc.family_id,
                                    &inc.revision,
                                    &inc.descriptor_digest,
                                ) && inc.to_artifact_generation().ok().is_some_and(|inv| {
                                    let dir = inv.directory(&shared.paths.generations_root());
                                    generation_structurally_complete_for_inventory(&inv, &dir)
                                })
                            });
                            let has_different_incumbent = has_usable_incumbent
                                && fam
                                    .active
                                    .as_ref()
                                    .is_some_and(|inc| inc.descriptor_digest != digest);
                            if has_different_incumbent {
                                fam.last_upgrade_error = Some(UpgradeFailureRecord {
                                    target_descriptor_digest: digest.clone(),
                                    error_code: err.error_code().to_owned(),
                                    detail: err.to_string(),
                                    failed_epoch,
                                });
                            } else {
                                fam.last_install_error = Some(InstallFailureRecord {
                                    target_descriptor_digest: digest.clone(),
                                    state: err.to_readiness_state(),
                                    error_code: err.error_code().to_owned(),
                                    detail: err.to_string(),
                                    failed_epoch,
                                });
                                if !has_usable_incumbent {
                                    // Drop failed cold-install claim so it does not falsely
                                    // report shared ownership or block sibling-journal GC.
                                    for lang in &matched_langs {
                                        journal.claims.remove(lang);
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(())
            });
        }

        result
    }

    fn run_install_job_inner(
        shared: &Arc<ManagerShared>,
        initiating_scope: &JournalScope,
        descriptor: &FamilyDescriptor,
        digest: &str,
        job: &Arc<ActiveJob>,
        is_cancelled: &dyn Fn() -> bool,
        abort_reason: &AtomicU8,
    ) -> Result<(), SpeechPackError> {
        let aborted_error = || -> SpeechPackError {
            if abort_reason.load(Ordering::Acquire) == ABORT_METERED {
                SpeechPackError::MeteredBlocked
            } else {
                SpeechPackError::Cancelled
            }
        };

        if is_cancelled() {
            return Err(aborted_error());
        }

        fs::create_dir_all(&shared.paths.cache_root)?;
        let install_lock_checkpoint = || {
            if is_cancelled() {
                Err("speech pack install aborted".to_owned())
            } else {
                Ok(())
            }
        };
        let _install_lock = hold_lock_checked(
            shared.paths.install_lock_target(),
            LockOptions {
                timeout: shared.install_lock_timeout,
                ..LockOptions::default()
            },
            &install_lock_checkpoint,
        )
        .map_err(|err| match err {
            LockError::Io { source, .. } if source.kind() == io::ErrorKind::Interrupted => {
                aborted_error()
            }
            other => SpeechPackError::Busy(other.to_string()),
        })?;

        remove_job(&shared.paths);
        struct JobFileGuard<'a>(&'a SpeechPackPaths);
        impl Drop for JobFileGuard<'_> {
            fn drop(&mut self) {
                remove_job(self.0);
            }
        }
        let _job_guard = JobFileGuard(&shared.paths);

        let generation = descriptor.to_artifact_generation()?;
        let generations_root = shared.paths.generations_root();
        let gen_dir = generation.directory(&generations_root);

        let mut handles = Vec::with_capacity(descriptor.members.len());
        for member in &descriptor.members {
            handles.push(
                shared
                    .fetch_authority
                    .mint_member(&descriptor.unit, member)?,
            );
        }

        let already_sealed = gen_dir.is_dir()
            && generation
                .is_sealed_with_cancel(&gen_dir, Some(is_cancelled))
                .map_err(|err| map_io_or_abort(err, abort_reason))?
            && shared
                .readiness_probe
                .verify_staged(descriptor, &gen_dir)
                .is_ok();

        if !already_sealed {
            let (plan, mut member_bytes) = compute_pack_plan_with_member_resumable(
                &shared.paths,
                descriptor,
                shared.runtime_bytes,
                shared.headroom_bytes,
                shared.stage_ops.hard_links_proved(),
                shared.disk_provider.as_ref(),
                None,
                false,
            );
            if !plan.has_enough_disk_space() {
                return Err(SpeechPackError::LowDisk {
                    required: plan.required_space_bytes,
                    available: plan.free_space_bytes.unwrap_or(0),
                });
            }

            let total_known = shared
                .runtime_bytes
                .map(|rt| descriptor.total_member_bytes().saturating_add(rt));
            let initial_bytes = plan.transfer.resumable_bytes;
            job.set_downloading(initial_bytes);
            let make_job_record = |phase: &str, bytes_received: u64| JobRecord {
                family_id: descriptor.family_id.clone(),
                descriptor_digest: digest.to_owned(),
                phase: phase.to_owned(),
                bytes_received: Some(bytes_received),
                bytes_total: total_known,
                pid: std::process::id(),
            };
            let start_write_ok =
                Self::persist_job_record(shared, &make_job_record("downloading", initial_bytes))
                    .is_ok();
            let mut progress_tracker = JobProgressTracker::new(
                JOB_PROGRESS_PERSIST_INTERVAL,
                Instant::now(),
                initial_bytes,
                start_write_ok,
            );

            enum MemberSource {
                ReuseSealed(PathBuf),
                Fetched(PathBuf),
            }
            let mut staged_sources: Vec<(&PackMember, MemberSource)> =
                Vec::with_capacity(descriptor.members.len());
            let total_members = descriptor.members.len();

            for (idx, (member, handle)) in descriptor.members.iter().zip(handles.iter()).enumerate()
            {
                // Re-check cancellation AND mid-transfer Unmetered -> Metered switch before EVERY member!
                if is_cancelled() {
                    return Err(aborted_error());
                }
                let other_members_bytes = member_bytes
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != idx)
                    .fold(0_u64, |acc, (_, &b)| acc.saturating_add(b));
                let has_following_member = idx + 1 < total_members;

                let gen_member = Member {
                    file: member.filename.clone(),
                    sha256: member.sha256.clone(),
                    size_bytes: member.size_bytes,
                };
                if let Some(reused) =
                    reusable_member_with_cancel(&generations_root, &gen_member, Some(is_cancelled))
                        .map_err(|err| map_archive_error(&member.filename, err, abort_reason))?
                {
                    member_bytes[idx] = member.size_bytes;
                    let completed_total = other_members_bytes.saturating_add(member.size_bytes);
                    job.set_downloading(completed_total);
                    if has_following_member {
                        let now = Instant::now();
                        if progress_tracker.should_persist(now, completed_total, true) {
                            let ok = Self::persist_job_record(
                                shared,
                                &make_job_record("downloading", completed_total),
                            )
                            .is_ok();
                            progress_tracker.record_attempt(Instant::now(), completed_total, ok);
                        }
                    }
                    staged_sources.push((member, MemberSource::ReuseSealed(reused)));
                    continue;
                }

                let fetch_dest = shared
                    .paths
                    .fetch_member_destination(&member.sha256, &member.filename);
                if let Some(parent) = fetch_dest.parent() {
                    fs::create_dir_all(parent)?;
                }

                let mut progress_cb = |received: u64, _total: Option<u64>| {
                    let clamped = received.min(member.size_bytes);
                    let current_total = other_members_bytes.saturating_add(clamped);
                    job.set_downloading(current_total);
                    let member_complete = clamped >= member.size_bytes;
                    let now = Instant::now();
                    if progress_tracker.should_persist(now, current_total, member_complete) {
                        let ok = Self::persist_job_record(
                            shared,
                            &make_job_record("downloading", current_total),
                        )
                        .is_ok();
                        progress_tracker.record_attempt(Instant::now(), current_total, ok);
                    }
                };

                shared
                    .fetch_transport
                    .download_cancellable(handle, &fetch_dest, &mut progress_cb, is_cancelled)
                    .map_err(|err| map_archive_error(&member.filename, err, abort_reason))?;

                if retained_prefix_bytes(&fetch_dest, &member.sha256, member.size_bytes)
                    != member.size_bytes
                {
                    return Err(SpeechPackError::Integrity(format!(
                        "downloaded member {} failed verification",
                        member.filename
                    )));
                }
                member_bytes[idx] = member.size_bytes;
                let completed_total = other_members_bytes.saturating_add(member.size_bytes);
                job.set_downloading(completed_total);
                if has_following_member {
                    let now = Instant::now();
                    if progress_tracker.should_persist(now, completed_total, true) {
                        let ok = Self::persist_job_record(
                            shared,
                            &make_job_record("downloading", completed_total),
                        )
                        .is_ok();
                        progress_tracker.record_attempt(Instant::now(), completed_total, ok);
                    }
                }
                staged_sources.push((member, MemberSource::Fetched(fetch_dest)));
            }

            if is_cancelled() {
                return Err(aborted_error());
            }

            let completed_bytes = member_bytes
                .iter()
                .copied()
                .fold(0_u64, u64::saturating_add);
            job.set_verifying(completed_bytes);
            let _ =
                Self::persist_job_record(shared, &make_job_record("verifying", completed_bytes));

            fs::create_dir_all(&generations_root)?;
            let _gen_write_lock = hold_write(&gen_dir)
                .map_err(|err| SpeechPackError::Busy(format!("generation write lock: {err}")))?;

            if !generation
                .is_sealed_with_cancel(&gen_dir, Some(is_cancelled))
                .map_err(|err| map_io_or_abort(err, abort_reason))?
            {
                fs::create_dir_all(&gen_dir)?;
                let same_vol = shared
                    .disk_provider
                    .same_volume(&shared.paths.fetch_root(), &generations_root)
                    .unwrap_or(false);

                let promote_res: Result<(), SpeechPackError> = (|| {
                    for (member, src) in &staged_sources {
                        if is_cancelled() {
                            return Err(aborted_error());
                        }
                        let dst = gen_dir.join(&member.filename);
                        if let Some(parent) = dst.parent() {
                            fs::create_dir_all(parent)?;
                        }
                        if dst.exists() {
                            if verify_sha256(&dst, &member.sha256).is_ok() {
                                continue;
                            }
                            let _ = fs::remove_file(&dst);
                        }
                        match src {
                            MemberSource::ReuseSealed(reused_path) => {
                                link_or_copy(shared, reused_path, &dst, member, same_vol)?;
                            }
                            MemberSource::Fetched(fetch_path) => {
                                if let Err(err) = shared.stage_ops.move_retained(fetch_path, &dst) {
                                    if is_storage_full(&err) {
                                        return Err(SpeechPackError::LowDisk {
                                            required: member.size_bytes,
                                            available: shared
                                                .disk_provider
                                                .available_bytes(&generations_root)
                                                .unwrap_or(0),
                                        });
                                    }
                                    let avail = shared
                                        .disk_provider
                                        .available_bytes(&generations_root)
                                        .unwrap_or(0);
                                    let needed =
                                        member.size_bytes.saturating_add(shared.headroom_bytes);
                                    if avail < needed {
                                        return Err(SpeechPackError::LowDisk {
                                            required: needed,
                                            available: avail,
                                        });
                                    }
                                    shared
                                        .stage_ops
                                        .copy_file(fetch_path, &dst)
                                        .map_err(map_stage_io_error)?;
                                    let _ = fs::remove_file(fetch_path);
                                }
                                if let Some(parent) = fetch_path.parent() {
                                    let _ = fs::remove_dir(parent);
                                }
                            }
                        }
                    }

                    shared
                        .readiness_probe
                        .verify_staged(descriptor, &gen_dir)
                        .map_err(SpeechPackError::ProbeFailed)?;

                    generation
                        .seal_with_cancel(&gen_dir, Some(is_cancelled))
                        .map_err(|err| map_archive_error("generation", err, abort_reason))?;
                    Ok(())
                })();

                if let Err(err) = promote_res {
                    if !gen_dir.join(".generation.json").exists() {
                        generation.discard_unsealed(&gen_dir);
                    }
                    return Err(err);
                }
            }
        }

        // Atomic publication under short `state.json.lock` (generation lock released).
        // Publishes ONLY to journals whose claim has `desired == true` and
        // `pending_target_digest == Some(digest)` — skipping older-release journals
        // and any journal that cancelled or removed mid-transfer.
        let (published_self_event, any_published) = {
            let state_lock = lock_state(&shared.paths)?;
            let mut state = read_state_read_only(&shared.paths)?;

            if !shared.catalog.is_descriptor_admitted(descriptor) {
                return Err(SpeechPackError::Withdrawn {
                    family_id: descriptor.family_id.clone(),
                    revision: descriptor.revision.clone(),
                });
            }

            let mut self_event: Option<WakeEvent> = None;
            let mut published_count = 0_usize;

            let matching_scopes: Vec<JournalScope> = state
                .all_journals()
                .filter_map(|(sc, j)| {
                    j.has_pending_target_for_family(&descriptor.family_id, digest)
                        .then_some(sc)
                })
                .collect();

            for target_scope in matching_scopes {
                let new_epoch = state.bump_epoch();
                let new_ref = PublishedGenerationRef::from_descriptor(descriptor, new_epoch)?;
                let journal = state.journal_mut(&target_scope);

                let mut matched_langs = Vec::new();
                for (lang, claim) in &mut journal.claims {
                    if claim.desired
                        && claim.family_id == descriptor.family_id
                        && claim.pending_target_digest.as_deref() == Some(digest)
                    {
                        claim.pending_target_digest = None;
                        claim.pending_allow_metered_once = false;
                        claim.operation_epoch = new_epoch;
                        claim.activated_generation_digest = Some(digest.to_owned());
                        matched_langs.push(lang.clone());
                    }
                }
                for lang in matched_langs {
                    journal
                        .last_operation_epochs
                        .insert(lang.clone(), new_epoch);
                    journal.last_cancel_receipts.remove(&lang);
                }

                let fam = journal
                    .families
                    .entry(descriptor.family_id.clone())
                    .or_default();
                if let Some(prev) = fam.active.take()
                    && prev.descriptor_digest != new_ref.descriptor_digest
                    && !shared.catalog.is_withdrawn(
                        &prev.family_id,
                        &prev.revision,
                        &prev.descriptor_digest,
                    )
                {
                    fam.predecessor = Some(prev);
                }
                fam.active = Some(new_ref.clone());
                fam.published_epoch = new_epoch;
                fam.last_install_error = None;
                fam.last_upgrade_error = None;
                fam.active_integrity_failed_digest = None;
                fam.rolled_back_from_digest = None;
                fam.deferred_uncommitted_revert_digest = None;

                published_count += 1;
                if &target_scope == initiating_scope {
                    self_event = Some(WakeEvent {
                        scope: target_scope,
                        family_id: descriptor.family_id.clone(),
                        generation_key: new_ref.generation_key,
                        descriptor_digest: new_ref.descriptor_digest,
                        published_epoch: new_epoch,
                    });
                }
            }

            if published_count > 0 {
                write_state_locked(&shared.paths, &state_lock, &state)?;
            }
            (self_event, published_count > 0)
        };

        if !any_published {
            return Err(SpeechPackError::Cancelled);
        }

        // Emit local wake ONLY for `initiating_scope` (foreign scopes stay at
        // `published_epoch > notified_epoch` for their own `reconcile_startup`),
        // advancing `notified_epoch` via `max(notified_epoch, event.published_epoch)`.
        if let Some(event) = published_self_event {
            if shared.wake_sink.notify_route_ready(&event).is_ok() {
                let _ = update_state(&shared.paths, |st| {
                    if let Some(fam) = st
                        .installations
                        .get_mut(&event.scope.installation_id)
                        .and_then(|inst| inst.journals.get_mut(&event.scope.journal_id))
                        .and_then(|j| j.families.get_mut(&event.family_id))
                    {
                        fam.notified_epoch = fam.notified_epoch.max(event.published_epoch);
                    }
                    Ok(())
                });
            }
            Ok(())
        } else {
            // Another journal was cleanly published while `initiating_scope` itself cancelled/removed.
            Err(SpeechPackError::Cancelled)
        }
    }
}

struct ObservedJob {
    descriptor_digest: String,
    phase: String,
    bytes_received: Option<u64>,
}

fn map_io_or_abort(err: io::Error, abort_reason: &AtomicU8) -> SpeechPackError {
    if err.kind() == io::ErrorKind::Interrupted {
        if abort_reason.load(Ordering::Acquire) == ABORT_METERED {
            SpeechPackError::MeteredBlocked
        } else {
            SpeechPackError::Cancelled
        }
    } else if is_storage_full(&err) {
        SpeechPackError::LowDisk {
            required: 0,
            available: 0,
        }
    } else {
        SpeechPackError::Io(err)
    }
}

/// Put a file another sealed pack holds at `dst`: a hard link, or a copy when there is room.
fn link_or_copy(
    shared: &ManagerShared,
    held: &Path,
    dst: &Path,
    member: &PackMember,
    can_link: bool,
) -> Result<(), SpeechPackError> {
    if can_link && shared.stage_ops.hard_link(held, dst).is_ok() {
        return Ok(());
    }
    let available = shared
        .disk_provider
        .available_bytes(&shared.paths.generations_root())
        .unwrap_or(0);
    let required = member.size_bytes.saturating_add(shared.headroom_bytes);
    if available < required {
        return Err(SpeechPackError::LowDisk {
            required,
            available,
        });
    }
    shared
        .stage_ops
        .copy_file(held, dst)
        .map_err(map_stage_io_error)?;
    Ok(())
}

/// Remove what a write that was cut short left in a pack folder. Sealing refuses such a file. The
/// caller holds the folder's write lock.
fn clear_interrupted_writes(gen_dir: &Path) -> io::Result<()> {
    let entries = match fs::read_dir(gen_dir) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for entry in entries {
        let entry = entry?;
        if is_publication_candidate_name(&entry.file_name()) {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

/// The length of a plain file, `None` when there is none.
fn plain_file_len(path: &Path) -> io::Result<Option<u64>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => Ok(meta.is_file().then_some(meta.len())),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Whether `path` holds exactly `member`. Not being able to read it is an error, never a no.
fn is_intact(path: &Path, member: &PackMember) -> io::Result<bool> {
    if plain_file_len(path)? != Some(member.size_bytes) {
        return Ok(false);
    }
    match verify_sha256(path, &member.sha256) {
        Ok(_) => Ok(true),
        Err(ArchiveError::DigestMismatch { .. }) => Ok(false),
        Err(ArchiveError::Io(err)) => Err(err),
        Err(err) => Err(io::Error::other(err)),
    }
}

/// [`scan_sealed_generations`] for a caller that would act on a pack missing from the list: one
/// whose record can't be read just now is an error. A damaged record isn't a sealed pack.
fn sealed_generations(root: &Path) -> io::Result<Vec<(PathBuf, Generation)>> {
    let mut found = Vec::new();
    let entries = match fs::read_dir(root) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(found),
        entries => entries?,
    };
    for entry in entries {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let dir = entry.path();
        let manifest = dir.join(".generation.json");
        if matches!(plain_file_len(&manifest)?, Some(len) if len <= 65_536)
            && let Ok(record) = serde_json::from_slice(&fs::read(&manifest)?)
        {
            found.push((dir, record));
        }
    }
    Ok(found)
}

/// The Vietnamese pack that came before `cohere-nano-ext` had these two labels exchanged, and
/// nothing else, because its speech program could only ask for Korean.
fn exchange_korean_and_vietnamese(tokens: &str) -> String {
    let parts: Vec<String> = tokens
        .split("<|ko|>")
        .map(|part| part.replace("<|vi|>", "<|ko|>"))
        .collect();
    parts.join("<|vi|>")
}

fn map_stage_io_error(err: io::Error) -> SpeechPackError {
    if is_storage_full(&err) {
        SpeechPackError::LowDisk {
            required: 0,
            available: 0,
        }
    } else {
        SpeechPackError::Io(err)
    }
}

fn map_archive_error(
    filename: &str,
    err: ArchiveError,
    abort_reason: &AtomicU8,
) -> SpeechPackError {
    match err {
        ArchiveError::Io(io_err) if io_err.kind() == io::ErrorKind::Interrupted => {
            if abort_reason.load(Ordering::Acquire) == ABORT_METERED {
                SpeechPackError::MeteredBlocked
            } else {
                SpeechPackError::Cancelled
            }
        }
        ArchiveError::Io(io_err) if is_storage_full(&io_err) => SpeechPackError::LowDisk {
            required: 0,
            available: 0,
        },
        ArchiveError::DigestMismatch { expected, actual } => SpeechPackError::Integrity(format!(
            "{filename}: sha256 mismatch expected {expected}, got {actual}"
        )),
        ArchiveError::SizeMismatch { expected, actual } => SpeechPackError::Integrity(format!(
            "{filename}: size mismatch expected {expected}, got {actual}"
        )),
        other => SpeechPackError::Download {
            filename: filename.to_owned(),
            detail: other.to_string(),
        },
    }
}

fn is_storage_full(err: &io::Error) -> bool {
    if err.kind() == io::ErrorKind::StorageFull {
        return true;
    }
    #[cfg(unix)]
    {
        if err.raw_os_error() == Some(28) {
            return true;
        }
    }
    #[cfg(windows)]
    {
        if matches!(err.raw_os_error(), Some(39) | Some(112)) {
            return true;
        }
    }
    false
}

fn plain_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                return false;
            }
        }
        meta.is_dir()
    })
}

fn scan_sealed_generations(generations_root: &Path) -> BTreeMap<PathBuf, Generation> {
    let mut found = BTreeMap::new();
    let Ok(entries) = fs::read_dir(generations_root) else {
        return found;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let manifest = dir.join(".generation.json");
        let Ok(meta) = fs::symlink_metadata(&manifest) else {
            continue;
        };
        if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 65_536 {
            continue;
        }
        let Ok(bytes) = fs::read(&manifest) else {
            continue;
        };
        if let Ok(record) = serde_json::from_slice::<Generation>(&bytes) {
            found.insert(dir, record);
        }
    }
    found
}

fn collect_fetch_member_digests(fetch_root: &Path, out: &mut BTreeSet<(String, u64)>) {
    if !plain_directory(fetch_root) {
        return;
    }
    let Ok(buckets) = fs::read_dir(fetch_root) else {
        return;
    };
    for bucket in buckets.flatten() {
        let bucket_path = bucket.path();
        if !plain_directory(&bucket_path) {
            continue;
        }
        let Ok(files) = fs::read_dir(&bucket_path) else {
            continue;
        };
        for file in files.flatten() {
            let name = file.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            let path = file.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_file()
                && !meta.file_type().is_symlink()
                && let Ok(sha) =
                    solstone_core_artifact_download::sha256_file_with_cancel(&path, None)
            {
                out.insert((sha, meta.len()));
            }
        }
    }
}

/// Expose internal family record reader for test diagnostics.
#[cfg(all(test, feature = "full-tests", feature = "runtime-fetch-test"))]
pub(crate) fn read_family_record(
    paths: &SpeechPackPaths,
    scope: &JournalScope,
    family_id: &str,
) -> Option<JournalFamilyRecord> {
    read_state_read_only(paths)
        .ok()?
        .journal(scope)?
        .families
        .get(family_id)
        .cloned()
}
