// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Authenticated on-demand speech component installer with per-claimant
//! admission, in-process shared-demand coalescing, cooperative cancellation,
//! cross-process locking, crash recovery, and atomic publication.

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::collections::{BTreeMap, HashMap};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::fs;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::io;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::sync::{Condvar, Mutex};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::thread::{self, JoinHandle};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use solstone_core_artifact_download::{
    ArchiveError, download_runtime_fetch_cancellable, retained_prefix_bytes_with_cancel,
    verify_sha256_with_cancel,
};
use solstone_core_assets::RuntimeFetchHandle;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use solstone_core_journal_io::{LockError, LockOptions, hold_lock, hold_lock_checked};
use solstone_core_speech_wire::VerifiedComponent;
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use solstone_core_speech_wire::{verify_disjoint_roots, verify_installed_component};

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::extract::{ExtractError, extract_and_verify_archive};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::inspect::{ComponentDiskSpaceProvider, OsDiskSpaceProvider, verify_manifest_raw_bytes};
use crate::inspect::{
    ComponentInspectStatus, ComponentInstallPlan, ComponentUseLease, acquire_use_lease,
    inspect_component, plan_component_install,
};
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
use crate::paths::{
    check_existing_plain_dir, ensure_owned_plain_dir, fetch_archive_path, fetch_root,
    has_staging_orphans, install_lock_path, is_reparse_or_symlink,
    remove_dir_all_clearing_readonly, staging_root, sync_dir_best_effort, use_lock_path,
    validate_roots_and_ancestors,
};
use crate::spec::SpeechComponentSpec;

/// Progress phase reported during component installation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentInstallPhase {
    Downloading,
    VerifyingArchive,
    Extracting,
    VerifyingInstalled,
    Publishing,
}

/// Truthful progress snapshot emitted during component acquisition.
///
/// `bytes_downloaded` is the cumulative on-disk verified/received archive byte
/// offset (`resumed_bytes..=archive_bytes` on `206` resume, `0..=archive_bytes`
/// on cold `200` or `200 OK` fallback), strictly monotonic per attempt and
/// bounded by `archive_bytes`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ComponentInstallProgress {
    pub phase: ComponentInstallPhase,
    pub bytes_downloaded: u64,
    pub archive_bytes: u64,
    pub resumed_bytes: u64,
}

/// Callback invoked with live component acquisition progress snapshots.
pub type ComponentProgressCallback = Arc<dyn Fn(ComponentInstallProgress) + Send + Sync>;

/// Caller request to ensure a pinned speech component is installed and verified.
pub struct ComponentInstallRequest {
    pub data_root: PathBuf,
    pub cache_root: PathBuf,
    pub spec: SpeechComponentSpec,
    pub fetch_handle: RuntimeFetchHandle,
    /// Caller-evaluated network metering posture. When `is_metered && !allow_metered`
    /// and wire transfer is required, fails with `MeteredBlocked` before coalescing.
    pub is_metered: bool,
    pub allow_metered: bool,
    /// `false` for automatic first-use / restart resume (fails closed on damaged
    /// on-disk directories). `true` solely for explicit owner-authorized repair
    /// on recoverable on-disk integrity failures.
    pub repair_corrupt: bool,
    /// Model disk bytes required on `cache_root`; combined with component disk
    /// requirement when `data_root` and `cache_root` share a volume or when the
    /// volume relationship cannot be determined.
    pub additional_same_volume_disk_bytes: u64,
    /// Per-claimant cooperative cancellation flag.
    pub cancel: Arc<AtomicBool>,
    /// Optional progress callback invoked outside all internal locks.
    pub on_progress: Option<ComponentProgressCallback>,
}

/// Terminal outcome of [`SpeechComponentInstaller::ensure_installed`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComponentInstallOutcome {
    Installed {
        verified: Box<VerifiedComponent>,
        cache_hit: bool,
        network_bytes_transferred: u64,
    },
    MeteredBlocked,
    LowDisk {
        free_space_bytes: Option<u64>,
        required_space_bytes: u64,
    },
    Offline(&'static str),
    Cancelled,
    /// Explicit repair refused because an active worker holds `C2` or OS sharing lock.
    Busy,
    Failed(&'static str),
}

/// Wire accounting receipt returned by [`ComponentFetchTransport`].
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DownloadReceipt {
    pub downloaded_from_network: bool,
    pub resumed_bytes: u64,
    pub wire_bytes_transferred: u64,
}

/// Injectable desktop transport abstraction backed by `download_runtime_fetch_cancellable`.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub trait ComponentFetchTransport: Send + Sync {
    fn download_cancellable(
        &self,
        handle: &RuntimeFetchHandle,
        destination: &Path,
        on_progress: &mut dyn FnMut(u64, u64),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<DownloadReceipt, ArchiveError>;
}

/// Production transport using `solstone_core_artifact_download::download_runtime_fetch_cancellable`.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct ProductionFetchTransport;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl ComponentFetchTransport for ProductionFetchTransport {
    fn download_cancellable(
        &self,
        handle: &RuntimeFetchHandle,
        destination: &Path,
        on_progress: &mut dyn FnMut(u64, u64),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<DownloadReceipt, ArchiveError> {
        run_artifact_download_with_accounting(handle, destination, on_progress, cancelled)
    }
}

/// Loopback transport for `runtime-fetch-test` that binds `RuntimeFetchLoopback`
/// inside the executing worker thread (bridging `thread::spawn` TLS isolation).
#[cfg(all(
    feature = "runtime-fetch-test",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
#[derive(Clone, Debug)]
pub struct LoopbackFetchTransport {
    loopback: solstone_core_artifact_download::RuntimeFetchLoopback,
}

#[cfg(all(
    feature = "runtime-fetch-test",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
impl LoopbackFetchTransport {
    #[must_use]
    pub fn new(loopback: solstone_core_artifact_download::RuntimeFetchLoopback) -> Self {
        Self { loopback }
    }
}

#[cfg(all(
    feature = "runtime-fetch-test",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
impl ComponentFetchTransport for LoopbackFetchTransport {
    fn download_cancellable(
        &self,
        handle: &RuntimeFetchHandle,
        destination: &Path,
        on_progress: &mut dyn FnMut(u64, u64),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<DownloadReceipt, ArchiveError> {
        solstone_core_artifact_download::with_runtime_fetch_loopback(self.loopback.clone(), || {
            run_artifact_download_with_accounting(handle, destination, on_progress, cancelled)
        })
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn partial_file_path(destination: &Path, sha256: &str) -> Option<PathBuf> {
    let parent = destination.parent()?;
    let name = destination.file_name()?.to_str()?;
    let sha_lower = sha256.to_ascii_lowercase();
    Some(parent.join(format!(".{name}.{sha_lower}.part")))
}

/// Invoke `download_runtime_fetch_cancellable` and determine exact wire bytes
/// across cold `200`, `206` resume, `200 OK` fallback (including when the prior
/// partial equals the 64 KiB read buffer), and complete-`.part` offline publish.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn run_artifact_download_with_accounting(
    handle: &RuntimeFetchHandle,
    destination: &Path,
    on_progress: &mut dyn FnMut(u64, u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<DownloadReceipt, ArchiveError> {
    let expected_size = handle.size_bytes();
    let pre_resumed = retained_prefix_bytes_with_cancel(
        destination,
        handle.sha256(),
        expected_size,
        Some(cancelled),
    )?
    .min(expected_size);
    let partial_path = partial_file_path(destination, handle.sha256());

    let saw_progress = AtomicBool::new(false);
    let saw_200_truncate = AtomicBool::new(false);
    let progress_calls = AtomicU64::new(0);
    let observed_resumed = AtomicU64::new(pre_resumed);
    let last_received = AtomicU64::new(0);
    let wire_bytes = AtomicU64::new(0);

    // `resume.rs` truncates `.part` to 0 on a `200 OK` fallback and checks
    // `cancelled()` before reading the first body chunk, whereas a `206` resume
    // emits `progress(prefix)` first without truncating `.part`.
    let wrapped_cancelled = || -> bool {
        if pre_resumed > 0
            && !saw_progress.load(Ordering::Acquire)
            && !saw_200_truncate.load(Ordering::Acquire)
            && let Some(ref p) = partial_path
            && fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_file() && m.len() == 0)
        {
            saw_200_truncate.store(true, Ordering::Release);
        }
        cancelled()
    };

    let progress_cb = |received: u64, _total: Option<u64>| {
        let clamped = received.min(expected_size);
        let call_idx = progress_calls.fetch_add(1, Ordering::AcqRel);
        saw_progress.store(true, Ordering::Release);
        let resumed_now = if call_idx == 0 {
            if pre_resumed > 0
                && !saw_200_truncate.load(Ordering::Acquire)
                && clamped == pre_resumed
            {
                observed_resumed.store(pre_resumed, Ordering::Release);
                last_received.store(clamped, Ordering::Release);
                pre_resumed
            } else {
                observed_resumed.store(0, Ordering::Release);
                last_received.store(clamped, Ordering::Release);
                wire_bytes.store(clamped, Ordering::Release);
                0
            }
        } else {
            let prev = last_received.swap(clamped, Ordering::AcqRel);
            if clamped >= prev {
                let delta = clamped - prev;
                wire_bytes.fetch_add(delta, Ordering::AcqRel);
                observed_resumed.load(Ordering::Acquire)
            } else {
                observed_resumed.store(0, Ordering::Release);
                wire_bytes.fetch_add(clamped, Ordering::AcqRel);
                0
            }
        };
        on_progress(clamped, resumed_now);
    };

    let downloaded =
        download_runtime_fetch_cancellable(handle, destination, progress_cb, &wrapped_cancelled)?;

    let calls = progress_calls.load(Ordering::Acquire);
    let wire = wire_bytes.load(Ordering::Acquire);
    if !downloaded || calls == 0 || wire == 0 {
        return Ok(DownloadReceipt {
            downloaded_from_network: false,
            resumed_bytes: expected_size,
            wire_bytes_transferred: 0,
        });
    }

    Ok(DownloadReceipt {
        downloaded_from_network: true,
        resumed_bytes: observed_resumed.load(Ordering::Acquire),
        wire_bytes_transferred: wire,
    })
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
type ActiveJobKey = (PathBuf, String, String, String, u64, bool, bool);

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
struct JobState {
    claimants: BTreeMap<u64, (Arc<AtomicBool>, Option<ComponentProgressCallback>)>,
    outcome: Option<ComponentInstallOutcome>,
    primary_bytes_claimed: bool,
    worker_exited: bool,
    join_handle: Option<JoinHandle<()>>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
struct ActiveJob {
    state: Mutex<JobState>,
    condvar: Condvar,
    physical_cancel: Arc<AtomicBool>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl ActiveJob {
    fn is_cancelled(&self) -> bool {
        if self.physical_cancel.load(Ordering::Acquire) {
            return true;
        }
        let guard = self.state.lock().expect("lock job state");
        let all_cancelled = guard.claimants.is_empty()
            || guard
                .claimants
                .values()
                .all(|(cancel, _)| cancel.load(Ordering::Acquire));
        if all_cancelled {
            self.physical_cancel.store(true, Ordering::Release);
        }
        all_cancelled
    }

    fn emit_progress(&self, progress: ComponentInstallProgress) {
        // Clone callbacks and drop the job mutex BEFORE invoking caller code so
        // re-entrant `plan()`, `inspect()`, or cancel calls can never deadlock.
        let callbacks: Vec<ComponentProgressCallback> = {
            let guard = self.state.lock().expect("lock job state");
            guard
                .claimants
                .values()
                .filter_map(|(_, cb)| cb.as_ref().map(Arc::clone))
                .collect()
        };
        for cb in callbacks {
            cb(progress);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
struct InstallerShared {
    transport: Arc<dyn ComponentFetchTransport>,
    disk_space: Arc<dyn ComponentDiskSpaceProvider>,
    active_jobs: Mutex<HashMap<ActiveJobKey, Arc<ActiveJob>>>,
    next_id: AtomicU64,
}

/// Process-reusable handle for inspecting, planning, leasing, and installing
/// optional native speech components.
#[derive(Clone)]
pub struct SpeechComponentInstaller {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    shared: Arc<InstallerShared>,
}

impl Default for SpeechComponentInstaller {
    fn default() -> Self {
        Self::new()
    }
}

impl SpeechComponentInstaller {
    /// Construct a production installer backed by origin-pinned HTTPS transport and OS disk checks.
    #[must_use]
    pub fn new() -> Self {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        {
            Self::with_providers(
                Arc::new(ProductionFetchTransport),
                Arc::new(OsDiskSpaceProvider),
            )
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            Self {}
        }
    }

    /// Construct an installer with explicit fetch transport and disk-space providers.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    #[must_use]
    pub fn with_providers(
        transport: Arc<dyn ComponentFetchTransport>,
        disk_space: Arc<dyn ComponentDiskSpaceProvider>,
    ) -> Self {
        Self {
            shared: Arc::new(InstallerShared {
                transport,
                disk_space,
                active_jobs: Mutex::new(HashMap::new()),
                next_id: AtomicU64::new(1),
            }),
        }
    }

    /// Construct a test installer bound to a controlled loopback server.
    #[cfg(all(
        feature = "runtime-fetch-test",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    ))]
    #[must_use]
    pub fn with_loopback(loopback: solstone_core_artifact_download::RuntimeFetchLoopback) -> Self {
        Self::with_providers(
            Arc::new(LoopbackFetchTransport::new(loopback)),
            Arc::new(OsDiskSpaceProvider),
        )
    }

    /// Construct a test installer bound to both a controlled loopback server and
    /// a custom deterministic disk-space provider.
    #[cfg(all(
        feature = "runtime-fetch-test",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    ))]
    #[must_use]
    pub fn with_loopback_and_disk_space(
        loopback: solstone_core_artifact_download::RuntimeFetchLoopback,
        disk_space: Arc<dyn ComponentDiskSpaceProvider>,
    ) -> Self {
        Self::with_providers(Arc::new(LoopbackFetchTransport::new(loopback)), disk_space)
    }

    /// Read-only inspection creating zero directories and zero lock files.
    #[must_use]
    pub fn inspect(
        &self,
        data_root: &Path,
        spec: &SpeechComponentSpec,
        cache_root: Option<&Path>,
    ) -> ComponentInspectStatus {
        inspect_component(data_root, spec, cache_root)
    }

    /// Read-only transfer and disk-space plan creating zero directories and zero lock files.
    #[must_use]
    pub fn plan(
        &self,
        data_root: &Path,
        spec: &SpeechComponentSpec,
        fetch_handle: Option<&RuntimeFetchHandle>,
        cache_root: Option<&Path>,
    ) -> ComponentInstallPlan {
        #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
        {
            plan_component_install(
                data_root,
                spec,
                fetch_handle,
                cache_root,
                self.shared.disk_space.as_ref(),
            )
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            plan_component_install(data_root, spec, fetch_handle, cache_root)
        }
    }

    /// Acquire a shared `C2` use lease and verify the installed component once under
    /// the held lock so `C2` remains held continuously through worker exit.
    pub fn acquire_use_lease(
        &self,
        data_root: &Path,
        spec: &SpeechComponentSpec,
        cache_root: Option<&Path>,
    ) -> Result<(VerifiedComponent, ComponentUseLease), &'static str> {
        acquire_use_lease(data_root, spec, cache_root)
    }

    /// Ensure the pinned speech component is downloaded, verified, and atomically published.
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    pub fn ensure_installed(&self, request: ComponentInstallRequest) -> ComponentInstallOutcome {
        if request.cancel.load(Ordering::Acquire) {
            return ComponentInstallOutcome::Cancelled;
        }
        if let Err(code) = request.spec.validate_fetch_handle(&request.fetch_handle) {
            return ComponentInstallOutcome::Failed(code);
        }

        // Per-claimant authority enforcement strictly BEFORE coalescing or locking.
        let plan = self.plan(
            &request.data_root,
            &request.spec,
            Some(&request.fetch_handle),
            Some(&request.cache_root),
        );
        match plan.status {
            ComponentInspectStatus::Installed(verified) => {
                return ComponentInstallOutcome::Installed {
                    verified,
                    cache_hit: true,
                    network_bytes_transferred: 0,
                };
            }
            ComponentInspectStatus::Invalid {
                code,
                repairable: false,
            } => return ComponentInstallOutcome::Failed(code),
            ComponentInspectStatus::Invalid {
                code,
                repairable: true,
            } if !request.repair_corrupt => return ComponentInstallOutcome::Failed(code),
            ComponentInspectStatus::Absent
            | ComponentInspectStatus::Invalid {
                repairable: true, ..
            } => {}
        }

        // Enforce metering per claimant before coalescing (offline completion from an
        // already-complete verified archive/.part requires 0 wire bytes and is allowed).
        let allow_network = !(request.is_metered && !request.allow_metered);
        let needs_network = plan.incremental_network_bytes != Some(0);
        if !allow_network && needs_network {
            return ComponentInstallOutcome::MeteredBlocked;
        }

        // Fail-closed disk headroom check (`None` treated as insufficient).
        // Defer early refusal only if `.staging/` holds un-published crash orphans
        // whose cleanup under `C1` may reclaim the required headroom.
        let effective_required = effective_required_disk(
            plan.required_disk_bytes,
            request.additional_same_volume_disk_bytes,
            plan.same_volume_as_cache,
        );
        let enough_disk = plan
            .free_space_bytes
            .is_some_and(|free| free >= effective_required);
        if !enough_disk && !has_staging_orphans(&request.data_root) {
            return ComponentInstallOutcome::LowDisk {
                free_space_bytes: plan.free_space_bytes,
                required_space_bytes: effective_required,
            };
        }

        let normalized_root =
            match validate_roots_and_ancestors(&request.data_root, Some(&request.cache_root)) {
                Ok(root) => root,
                Err(code) => return ComponentInstallOutcome::Failed(code),
            };
        let key: ActiveJobKey = (
            normalized_root.clone(),
            request.spec.manifest_sha256().to_owned(),
            request.fetch_handle.sha256().to_owned(),
            request.fetch_handle.origin_key().to_owned(),
            request.fetch_handle.size_bytes(),
            request.repair_corrupt,
            allow_network,
        );
        let claimant_id = self.shared.next_id.fetch_add(1, Ordering::AcqRel);

        // Lock order: ALWAYS `active_jobs` -> `job.state`, never inverted.
        let on_progress = request.on_progress.clone();
        let job = {
            let mut jobs = self.shared.active_jobs.lock().expect("lock active_jobs");
            // If disk headroom is currently insufficient, only defer refusal for true
            // crash orphans. If any live job is already running under `normalized_root`,
            // its `.staging/` entry is live work—never coalesce past this claimant's disk budget.
            if !enough_disk
                && jobs.iter().any(|(existing_key, existing_job)| {
                    existing_key.0 == normalized_root
                        && !existing_job
                            .state
                            .lock()
                            .expect("lock job state")
                            .worker_exited
                })
            {
                return ComponentInstallOutcome::LowDisk {
                    free_space_bytes: plan.free_space_bytes,
                    required_space_bytes: effective_required,
                };
            }
            if let Some(existing) = jobs.get(&key) {
                let job = Arc::clone(existing);
                let mut state = job.state.lock().expect("lock job state");
                let has_live_claimant = state
                    .claimants
                    .values()
                    .any(|(cancel, _)| !cancel.load(Ordering::Acquire));
                if !state.worker_exited
                    && state.outcome.is_none()
                    && !job.physical_cancel.load(Ordering::Acquire)
                    && has_live_claimant
                {
                    state
                        .claimants
                        .insert(claimant_id, (Arc::clone(&request.cancel), on_progress));
                    drop(state);
                    drop(jobs);
                    job
                } else {
                    drop(state);
                    match self.spawn_job_locked(
                        &mut jobs,
                        key.clone(),
                        claimant_id,
                        on_progress,
                        &request,
                    ) {
                        Ok(fresh) => {
                            drop(jobs);
                            fresh
                        }
                        Err(code) => return ComponentInstallOutcome::Failed(code),
                    }
                }
            } else {
                match self.spawn_job_locked(
                    &mut jobs,
                    key.clone(),
                    claimant_id,
                    on_progress,
                    &request,
                ) {
                    Ok(fresh) => {
                        drop(jobs);
                        fresh
                    }
                    Err(code) => return ComponentInstallOutcome::Failed(code),
                }
            }
        };

        self.wait_for_job(&key, &job, claimant_id, &request.cancel)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    pub fn ensure_installed(&self, _request: ComponentInstallRequest) -> ComponentInstallOutcome {
        ComponentInstallOutcome::Failed("speech_runtime_target_mismatch")
    }

    #[cfg(all(
        test,
        feature = "full-tests",
        feature = "runtime-fetch-test",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    ))]
    pub(crate) fn active_job_count(&self) -> usize {
        self.shared.active_jobs.lock().expect("active_jobs").len()
    }

    #[cfg(all(
        test,
        feature = "full-tests",
        feature = "runtime-fetch-test",
        any(target_os = "linux", target_os = "macos", target_os = "windows")
    ))]
    pub(crate) fn max_active_job_claimants(&self) -> usize {
        let jobs = self.shared.active_jobs.lock().expect("active_jobs");
        jobs.values()
            .map(|j| j.state.lock().expect("job state").claimants.len())
            .max()
            .unwrap_or(0)
    }

    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    fn spawn_job_locked(
        &self,
        jobs: &mut HashMap<ActiveJobKey, Arc<ActiveJob>>,
        key: ActiveJobKey,
        claimant_id: u64,
        on_progress: Option<ComponentProgressCallback>,
        request: &ComponentInstallRequest,
    ) -> Result<Arc<ActiveJob>, &'static str> {
        let mut claimants = BTreeMap::new();
        claimants.insert(claimant_id, (Arc::clone(&request.cancel), on_progress));
        let physical_cancel = Arc::new(AtomicBool::new(false));
        let job = Arc::new(ActiveJob {
            state: Mutex::new(JobState {
                claimants,
                outcome: None,
                primary_bytes_claimed: false,
                worker_exited: false,
                join_handle: None,
            }),
            condvar: Condvar::new(),
            physical_cancel: Arc::clone(&physical_cancel),
        });
        jobs.insert(key.clone(), Arc::clone(&job));

        let shared = Arc::clone(&self.shared);
        let worker_job = Arc::clone(&job);
        let worker_key = key.clone();
        let data_root = request.data_root.clone();
        let cache_root = request.cache_root.clone();
        let spec = request.spec.clone();
        let fetch_handle = request.fetch_handle.clone();
        let repair_corrupt = request.repair_corrupt;
        let allow_network = !(request.is_metered && !request.allow_metered);
        let additional_disk = request.additional_same_volume_disk_bytes;

        let handle = match thread::Builder::new()
            .name("speech-comp-inst".to_owned())
            .spawn(move || {
                struct WorkerFinishGuard {
                    shared: Arc<InstallerShared>,
                    key: ActiveJobKey,
                    job: Arc<ActiveJob>,
                    recorded_outcome: Option<ComponentInstallOutcome>,
                }

                impl Drop for WorkerFinishGuard {
                    fn drop(&mut self) {
                        // Strict lock order: lock `active_jobs` FIRST, evict, drop;
                        // THEN lock `job.state`, publish outcome + worker_exited, notify.
                        {
                            let mut jobs =
                                self.shared.active_jobs.lock().expect("lock active_jobs");
                            if let Some(current) = jobs.get(&self.key)
                                && Arc::ptr_eq(current, &self.job)
                            {
                                jobs.remove(&self.key);
                            }
                        }
                        let final_outcome = self.recorded_outcome.take().unwrap_or(
                            ComponentInstallOutcome::Failed("speech_runtime_installer_panicked"),
                        );
                        let mut state = self.job.state.lock().expect("lock job state");
                        if state.outcome.is_none() {
                            state.outcome = Some(final_outcome);
                        }
                        state.worker_exited = true;
                        self.job.condvar.notify_all();
                    }
                }

                let mut guard = WorkerFinishGuard {
                    shared: Arc::clone(&shared),
                    key: worker_key,
                    job: Arc::clone(&worker_job),
                    recorded_outcome: None,
                };

                let res = catch_unwind(AssertUnwindSafe(|| {
                    run_physical_install(
                        &shared,
                        &worker_job,
                        &data_root,
                        &cache_root,
                        &spec,
                        &fetch_handle,
                        repair_corrupt,
                        allow_network,
                        additional_disk,
                    )
                }));
                guard.recorded_outcome = Some(match res {
                    Ok(outcome) => outcome,
                    Err(_) => ComponentInstallOutcome::Failed("speech_runtime_installer_panicked"),
                });
            }) {
            Ok(handle) => handle,
            Err(_) => {
                jobs.remove(&key);
                return Err("speech_runtime_install_failed");
            }
        };

        job.state.lock().expect("lock job state").join_handle = Some(handle);
        Ok(job)
    }

    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    fn wait_for_job(
        &self,
        key: &ActiveJobKey,
        job: &Arc<ActiveJob>,
        claimant_id: u64,
        cancel: &AtomicBool,
    ) -> ComponentInstallOutcome {
        let mut state = job.state.lock().expect("lock job state");
        loop {
            if let Some(raw_outcome) = state.outcome.clone() {
                state.claimants.remove(&claimant_id);
                let adjusted = match raw_outcome {
                    ComponentInstallOutcome::Installed {
                        verified,
                        cache_hit,
                        network_bytes_transferred,
                    } => {
                        if cache_hit {
                            ComponentInstallOutcome::Installed {
                                verified,
                                cache_hit: true,
                                network_bytes_transferred: 0,
                            }
                        } else if !state.primary_bytes_claimed {
                            state.primary_bytes_claimed = true;
                            ComponentInstallOutcome::Installed {
                                verified,
                                cache_hit: false,
                                network_bytes_transferred,
                            }
                        } else {
                            ComponentInstallOutcome::Installed {
                                verified,
                                cache_hit: false,
                                network_bytes_transferred: 0,
                            }
                        }
                    }
                    other => other,
                };
                while !state.worker_exited {
                    state = job.condvar.wait(state).expect("wait worker exit");
                }
                let join = state.join_handle.take();
                drop(state);
                if let Some(handle) = join {
                    let _ = handle.join();
                }
                return adjusted;
            }

            if cancel.load(Ordering::Acquire) {
                // Drop `job.state` BEFORE acquiring `active_jobs` to enforce strict lock order.
                drop(state);
                let should_wait_worker = {
                    let mut jobs = self.shared.active_jobs.lock().expect("lock active_jobs");
                    let mut st = job.state.lock().expect("lock job state");
                    st.claimants.remove(&claimant_id);
                    let is_last = st.claimants.is_empty();
                    if is_last {
                        // Atomically evict the dying job before tripping `physical_cancel`
                        // so an immediate Retry starts fresh and serializes on `C1`.
                        if let Some(current) = jobs.get(key)
                            && Arc::ptr_eq(current, job)
                        {
                            jobs.remove(key);
                        }
                        job.physical_cancel.store(true, Ordering::Release);
                    }
                    drop(st);
                    drop(jobs);
                    is_last
                };

                if should_wait_worker {
                    let mut st = job.state.lock().expect("lock job state");
                    while !st.worker_exited {
                        st = job.condvar.wait(st).expect("wait cancelled worker exit");
                    }
                    let join = st.join_handle.take();
                    drop(st);
                    if let Some(handle) = join {
                        let _ = handle.join();
                    }
                }
                return ComponentInstallOutcome::Cancelled;
            }

            let (next_state, _) = job
                .condvar
                .wait_timeout(state, Duration::from_millis(25))
                .expect("wait job condvar");
            state = next_state;
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn effective_required_disk(
    component_required: u64,
    additional_same_volume: u64,
    same_volume: Option<bool>,
) -> u64 {
    if same_volume == Some(false) {
        component_required
    } else {
        component_required.saturating_add(additional_same_volume)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
struct StagingCleanupGuard {
    path: Option<PathBuf>,
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl StagingCleanupGuard {
    fn new(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    fn disarm(&mut self) {
        self.path = None;
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
impl Drop for StagingCleanupGuard {
    fn drop(&mut self) {
        if let Some(ref p) = self.path {
            let _ = remove_dir_all_clearing_readonly(p);
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
pub(crate) fn is_busy_io_error(err: &io::Error) -> bool {
    if err.kind() == io::ErrorKind::WouldBlock {
        return true;
    }
    #[cfg(windows)]
    {
        if err.kind() == io::ErrorKind::PermissionDenied
            || matches!(err.raw_os_error(), Some(5 | 32 | 33))
        {
            return true;
        }
    }
    false
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn rename_staging_to_target(staging: &Path, target: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        for attempt in 0..5u8 {
            match fs::rename(staging, target) {
                Ok(()) => return Ok(()),
                Err(err) if is_busy_io_error(&err) && attempt < 4 => {
                    thread::sleep(Duration::from_millis(25));
                }
                Err(err) => return Err(err),
            }
        }
        unreachable!("windows rename loop always returns")
    }
    #[cfg(not(windows))]
    {
        fs::rename(staging, target)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn sweep_staging_orphans(data_root: &Path) {
    let staging = staging_root(data_root);
    let Ok(meta) = fs::symlink_metadata(&staging) else {
        return;
    };
    if !meta.file_type().is_dir() || is_reparse_or_symlink(&meta) {
        return;
    }
    let Ok(entries) = fs::read_dir(&staging) else {
        return;
    };
    for entry in entries.flatten() {
        let _ = remove_dir_all_clearing_readonly(&entry.path());
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn unique_suffix(shared: &InstallerShared) -> String {
    let seq = shared.next_id.fetch_add(1, Ordering::AcqRel);
    let pid = std::process::id();
    let epoch_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{epoch_ms}-{pid}-{seq}")
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn map_archive_error(err: ArchiveError) -> ComponentInstallOutcome {
    match err {
        ArchiveError::Io(io_err) if io_err.kind() == io::ErrorKind::Interrupted => {
            ComponentInstallOutcome::Cancelled
        }
        ArchiveError::DigestMismatch { .. } | ArchiveError::SizeMismatch { .. } => {
            ComponentInstallOutcome::Failed("speech_runtime_archive_mismatch")
        }
        ArchiveError::HostRefused { .. }
        | ArchiveError::InsecureScheme { .. }
        | ArchiveError::UrlUserinfoRefused { .. }
        | ArchiveError::RedirectHopLimitExceeded { .. } => {
            ComponentInstallOutcome::Failed("speech_runtime_origin_refused")
        }
        ArchiveError::PathEscape(_) => {
            ComponentInstallOutcome::Failed("speech_runtime_archive_corrupt")
        }
        ArchiveError::OriginUnavailable { .. }
        | ArchiveError::Download(_)
        | ArchiveError::Io(_) => {
            ComponentInstallOutcome::Offline("speech_runtime_download_offline")
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
enum OfflineArchiveOutcome {
    Ready(DownloadReceipt),
    Cancelled,
    MeteredBlocked,
}

/// Strictly offline archive resolution for `allow_network == false` (metered, no override).
/// Never invokes network transport; succeeds ONLY when a complete, exact-size, SHA-256-verified
/// `archive_dest` or bound complete `.part` already exists on disk under `C1`.
#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn resolve_offline_archive_only(
    archive_dest: &Path,
    archive_sha: &str,
    archive_size: u64,
    is_cancelled: &dyn Fn() -> bool,
) -> OfflineArchiveOutcome {
    if is_cancelled() {
        return OfflineArchiveOutcome::Cancelled;
    }

    // 1. Complete verified `archive.<ext>` already on disk.
    if let Ok(meta) = fs::symlink_metadata(archive_dest)
        && meta.file_type().is_file()
        && !is_reparse_or_symlink(&meta)
        && meta.len() == archive_size
    {
        match verify_sha256_with_cancel(archive_dest, archive_sha, Some(is_cancelled)) {
            Ok(_) => {
                return OfflineArchiveOutcome::Ready(DownloadReceipt {
                    downloaded_from_network: false,
                    resumed_bytes: archive_size,
                    wire_bytes_transferred: 0,
                });
            }
            Err(ArchiveError::Io(err)) if err.kind() == io::ErrorKind::Interrupted => {
                return OfflineArchiveOutcome::Cancelled;
            }
            Err(_) => {}
        }
    }

    // 2. Complete bound `.part` matching `archive_size` and exact `archive_sha`: verify offline
    //    and promote atomically to `archive_dest` with zero network I/O.
    match retained_prefix_bytes_with_cancel(
        archive_dest,
        archive_sha,
        archive_size,
        Some(is_cancelled),
    ) {
        Ok(retained) if retained == archive_size => {}
        Err(ArchiveError::Io(err)) if err.kind() == io::ErrorKind::Interrupted => {
            return OfflineArchiveOutcome::Cancelled;
        }
        _ => return OfflineArchiveOutcome::MeteredBlocked,
    }

    let (Some(parent), Some(name)) = (
        archive_dest.parent(),
        archive_dest.file_name().and_then(|n| n.to_str()),
    ) else {
        return OfflineArchiveOutcome::MeteredBlocked;
    };
    let sha_lower = archive_sha.to_ascii_lowercase();
    let partial = parent.join(format!(".{name}.{sha_lower}.part"));
    let metadata = partial.with_extension("part.json");
    let Ok(part_meta) = fs::symlink_metadata(&partial) else {
        return OfflineArchiveOutcome::MeteredBlocked;
    };
    if !part_meta.file_type().is_file()
        || is_reparse_or_symlink(&part_meta)
        || part_meta.len() != archive_size
    {
        return OfflineArchiveOutcome::MeteredBlocked;
    }
    match verify_sha256_with_cancel(&partial, archive_sha, Some(is_cancelled)) {
        Ok(_) => {}
        Err(ArchiveError::Io(err)) if err.kind() == io::ErrorKind::Interrupted => {
            return OfflineArchiveOutcome::Cancelled;
        }
        Err(_) => return OfflineArchiveOutcome::MeteredBlocked,
    }
    #[cfg(windows)]
    if fs::symlink_metadata(archive_dest).is_ok() {
        let _ = fs::remove_file(archive_dest);
    }
    if fs::rename(&partial, archive_dest).is_err() {
        return OfflineArchiveOutcome::MeteredBlocked;
    }
    let _ = fs::remove_file(&metadata);
    OfflineArchiveOutcome::Ready(DownloadReceipt {
        downloaded_from_network: false,
        resumed_bytes: archive_size,
        wire_bytes_transferred: 0,
    })
}

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
#[allow(clippy::too_many_arguments)]
fn run_physical_install(
    shared: &InstallerShared,
    job: &ActiveJob,
    data_root: &Path,
    cache_root: &Path,
    spec: &SpeechComponentSpec,
    fetch_handle: &RuntimeFetchHandle,
    repair_corrupt: bool,
    allow_network: bool,
    additional_same_volume_disk_bytes: u64,
) -> ComponentInstallOutcome {
    let is_cancelled = || job.is_cancelled();
    if is_cancelled() {
        return ComponentInstallOutcome::Cancelled;
    }

    if let Err(code) = validate_roots_and_ancestors(data_root, Some(cache_root)) {
        return ComponentInstallOutcome::Failed(code);
    }

    if let Err(code) = ensure_owned_plain_dir(data_root, &[".locks"]) {
        return ComponentInstallOutcome::Failed(code);
    }

    // Acquire C1 (`install.lock`) cooperatively so blocked processes cancel cleanly.
    let c1_path = install_lock_path(data_root);
    let _c1_lock = match hold_lock_checked(
        &c1_path,
        LockOptions {
            timeout: Duration::from_secs(1800),
            ..LockOptions::default()
        },
        &|| {
            if is_cancelled() {
                Err("cancelled".to_owned())
            } else {
                Ok(())
            }
        },
    ) {
        Ok(lock) => lock,
        Err(LockError::Io { source, .. })
            if source.kind() == io::ErrorKind::Interrupted && is_cancelled() =>
        {
            return ComponentInstallOutcome::Cancelled;
        }
        Err(_) => return ComponentInstallOutcome::Failed("speech_runtime_install_failed"),
    };

    if is_cancelled() {
        return ComponentInstallOutcome::Cancelled;
    }

    // 1. Re-check under C1: a concurrent process may have published while we waited.
    match inspect_component(data_root, spec, Some(cache_root)) {
        ComponentInspectStatus::Installed(verified) => {
            return ComponentInstallOutcome::Installed {
                verified,
                cache_hit: true,
                network_bytes_transferred: 0,
            };
        }
        ComponentInspectStatus::Invalid {
            code,
            repairable: false,
        } => return ComponentInstallOutcome::Failed(code),
        ComponentInspectStatus::Invalid {
            code,
            repairable: true,
        } => {
            if !repair_corrupt {
                return ComponentInstallOutcome::Failed(code);
            }
            // Fail fast with 0 network bytes if an active worker currently holds C2.
            let c2_path = use_lock_path(data_root, spec.manifest_sha256());
            match hold_lock(
                &c2_path,
                LockOptions {
                    timeout: Duration::ZERO,
                    ..LockOptions::default()
                },
            ) {
                Ok(c2_probe) => drop(c2_probe),
                Err(LockError::Timeout(_)) => return ComponentInstallOutcome::Busy,
                Err(_) => return ComponentInstallOutcome::Failed("speech_runtime_install_failed"),
            }
        }
        ComponentInspectStatus::Absent => {}
    }

    // 2. Restart recovery: verify `.staging` is not a symlink/reparse point, then
    //    sweep any orphaned un-published `.staging/*` directories under exclusive C1
    //    while retaining `.fetch/` partials and `.locks/` sidecars.
    if let Err(code) =
        check_existing_plain_dir(&staging_root(data_root), "speech_runtime_ancestor_symlink")
    {
        return ComponentInstallOutcome::Failed(code);
    }
    sweep_staging_orphans(data_root);

    // 3. Re-check offline-only metering and disk headroom AFTER orphan sweep under C1.
    let post_sweep_plan = plan_component_install(
        data_root,
        spec,
        Some(fetch_handle),
        Some(cache_root),
        shared.disk_space.as_ref(),
    );
    if !allow_network && post_sweep_plan.incremental_network_bytes != Some(0) {
        return ComponentInstallOutcome::MeteredBlocked;
    }
    let effective_required = effective_required_disk(
        post_sweep_plan.required_disk_bytes,
        additional_same_volume_disk_bytes,
        post_sweep_plan.same_volume_as_cache,
    );
    if !post_sweep_plan
        .free_space_bytes
        .is_some_and(|free| free >= effective_required)
    {
        return ComponentInstallOutcome::LowDisk {
            free_space_bytes: post_sweep_plan.free_space_bytes,
            required_space_bytes: effective_required,
        };
    }

    // 4. Resumable authenticated archive acquisition (strictly offline when `!allow_network`).
    let archive_size = fetch_handle.size_bytes();
    let archive_sha = fetch_handle.sha256();
    let archive_dest = fetch_archive_path(data_root, archive_sha, spec.archive_format());

    let fetch_prefix = &archive_sha[..archive_sha.len().min(16)];
    let receipt = if !allow_network {
        let fetch_dir = fetch_root(data_root);
        if let Err(code) = check_existing_plain_dir(&fetch_dir, "speech_runtime_ancestor_symlink")
            .and_then(|()| {
                check_existing_plain_dir(
                    &fetch_dir.join(fetch_prefix),
                    "speech_runtime_ancestor_symlink",
                )
            })
        {
            return ComponentInstallOutcome::Failed(code);
        }
        match resolve_offline_archive_only(&archive_dest, archive_sha, archive_size, &is_cancelled)
        {
            OfflineArchiveOutcome::Ready(receipt) => receipt,
            OfflineArchiveOutcome::Cancelled => return ComponentInstallOutcome::Cancelled,
            OfflineArchiveOutcome::MeteredBlocked => {
                return ComponentInstallOutcome::MeteredBlocked;
            }
        }
    } else {
        if let Err(code) = ensure_owned_plain_dir(data_root, &[".fetch", fetch_prefix]) {
            return ComponentInstallOutcome::Failed(code);
        }
        let mut progress_cb = |bytes_downloaded: u64, resumed_bytes: u64| {
            job.emit_progress(ComponentInstallProgress {
                phase: ComponentInstallPhase::Downloading,
                bytes_downloaded,
                archive_bytes: archive_size,
                resumed_bytes,
            });
        };
        match shared.transport.download_cancellable(
            fetch_handle,
            &archive_dest,
            &mut progress_cb,
            &is_cancelled,
        ) {
            Ok(receipt) => receipt,
            Err(err) => return map_archive_error(err),
        }
    };

    if is_cancelled() {
        return ComponentInstallOutcome::Cancelled;
    }

    // Re-verify archive plainness, exact byte length, and full SHA-256 before extraction.
    job.emit_progress(ComponentInstallProgress {
        phase: ComponentInstallPhase::VerifyingArchive,
        bytes_downloaded: archive_size,
        archive_bytes: archive_size,
        resumed_bytes: receipt.resumed_bytes,
    });
    let archive_meta = match fs::symlink_metadata(&archive_dest) {
        Ok(m) if m.file_type().is_file() && !is_reparse_or_symlink(&m) => m,
        _ => return ComponentInstallOutcome::Failed("speech_runtime_archive_mismatch"),
    };
    if archive_meta.len() != archive_size {
        return ComponentInstallOutcome::Failed("speech_runtime_archive_mismatch");
    }
    if let Err(err) =
        verify_sha256_with_cancel(&archive_dest, fetch_handle.sha256(), Some(&is_cancelled))
    {
        return map_archive_error(err);
    }

    // 5. Private staging & bounded extraction on the same filesystem.
    let staging_leaf = format!("{}-{}", spec.manifest_sha256(), unique_suffix(shared));
    let staging_dir = match ensure_owned_plain_dir(data_root, &[".staging", &staging_leaf]) {
        Ok(dir) => dir,
        Err(code) => return ComponentInstallOutcome::Failed(code),
    };
    let mut staging_guard = StagingCleanupGuard::new(staging_dir.clone());

    job.emit_progress(ComponentInstallProgress {
        phase: ComponentInstallPhase::Extracting,
        bytes_downloaded: archive_size,
        archive_bytes: archive_size,
        resumed_bytes: receipt.resumed_bytes,
    });
    let staged_verified =
        match extract_and_verify_archive(&archive_dest, &staging_dir, spec, &is_cancelled) {
            Ok(v) => v,
            Err(ExtractError::Cancelled) => return ComponentInstallOutcome::Cancelled,
            Err(err) => return ComponentInstallOutcome::Failed(err.as_code()),
        };

    job.emit_progress(ComponentInstallProgress {
        phase: ComponentInstallPhase::VerifyingInstalled,
        bytes_downloaded: archive_size,
        archive_bytes: archive_size,
        resumed_bytes: receipt.resumed_bytes,
    });
    if fs::symlink_metadata(cache_root).is_ok()
        && verify_disjoint_roots(&staged_verified.root, cache_root).is_err()
    {
        return ComponentInstallOutcome::Failed("speech_runtime_roots_overlap");
    }

    if is_cancelled() {
        return ComponentInstallOutcome::Cancelled;
    }

    // 6. Atomic publication into `<components_root>/<manifest_sha256>`.
    job.emit_progress(ComponentInstallProgress {
        phase: ComponentInstallPhase::Publishing,
        bytes_downloaded: archive_size,
        archive_bytes: archive_size,
        resumed_bytes: receipt.resumed_bytes,
    });
    let target_dir = spec.component_dir(data_root);
    let comp_root = crate::paths::components_root(data_root);

    match fs::symlink_metadata(&target_dir) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            if let Err(rename_err) = rename_staging_to_target(&staging_dir, &target_dir) {
                return if cfg!(windows) && is_busy_io_error(&rename_err) {
                    ComponentInstallOutcome::Busy
                } else {
                    ComponentInstallOutcome::Failed("speech_runtime_install_failed")
                };
            }
            staging_guard.disarm();
            let _ = sync_dir_best_effort(&comp_root);
        }
        Ok(_) => {
            if let ComponentInspectStatus::Installed(verified) =
                inspect_component(data_root, spec, Some(cache_root))
            {
                let _ = fs::remove_file(&archive_dest);
                return ComponentInstallOutcome::Installed {
                    verified,
                    cache_hit: true,
                    network_bytes_transferred: 0,
                };
            }
            if !repair_corrupt {
                return ComponentInstallOutcome::Failed("speech_runtime_component_invalid");
            }

            // Acquire non-blocking exclusive C2 before moving damaged target aside.
            let c2_path = use_lock_path(data_root, spec.manifest_sha256());
            let _c2_lock = match hold_lock(
                &c2_path,
                LockOptions {
                    timeout: Duration::ZERO,
                    ..LockOptions::default()
                },
            ) {
                Ok(lock) => lock,
                Err(LockError::Timeout(_)) => return ComponentInstallOutcome::Busy,
                Err(_) => return ComponentInstallOutcome::Failed("speech_runtime_install_failed"),
            };

            let damaged_parent = match ensure_owned_plain_dir(data_root, &[".damaged"]) {
                Ok(dir) => dir,
                Err(code) => return ComponentInstallOutcome::Failed(code),
            };
            let quarantine_dest = damaged_parent.join(format!(
                "{}-{}",
                spec.manifest_sha256(),
                unique_suffix(shared)
            ));
            if let Err(q_err) = fs::rename(&target_dir, &quarantine_dest) {
                return if is_busy_io_error(&q_err) {
                    ComponentInstallOutcome::Busy
                } else {
                    ComponentInstallOutcome::Failed("speech_runtime_install_failed")
                };
            }

            // If publishing the verified staging dir fails after quarantine, the RAII
            // guard cleans `.staging/` while `.fetch/` remains intact for offline retry.
            if let Err(rename_err) = rename_staging_to_target(&staging_dir, &target_dir) {
                return if is_busy_io_error(&rename_err) {
                    ComponentInstallOutcome::Busy
                } else {
                    ComponentInstallOutcome::Failed("speech_runtime_install_failed")
                };
            }
            staging_guard.disarm();
            let _ = sync_dir_best_effort(&comp_root);
        }
        Err(_) => return ComponentInstallOutcome::Failed("speech_runtime_install_failed"),
    }

    // Best-effort remove only the completed compressed payload file; never unlink `.lock` sidecars.
    let _ = fs::remove_file(&archive_dest);

    if let Err(code) = verify_manifest_raw_bytes(&target_dir, spec) {
        return ComponentInstallOutcome::Failed(code);
    }
    match verify_installed_component(&target_dir, spec.manifest()) {
        Ok(verified) => ComponentInstallOutcome::Installed {
            verified: Box::new(verified),
            cache_hit: !receipt.downloaded_from_network,
            network_bytes_transferred: receipt.wire_bytes_transferred,
        },
        Err(_) => ComponentInstallOutcome::Failed("speech_runtime_component_invalid"),
    }
}
