// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop regional OCR pack service, read-only helper resolution, Callosum
//! demand signaling, bound policy locking, and Settings/Health projections.

use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
#[cfg(any(unix, windows))]
use solstone_core_journal_io::{FileLock, JournalRoot, LockError, LockOptions};

/// Callosum tract used by OCR workers to notify Convey of regional pack demand.
pub const OCR_PACK_DEMAND_TRACT: &str = "ocr";
/// Callosum event emitted on [`OCR_PACK_DEMAND_TRACT`] when an active regional pack is absent.
pub const OCR_PACK_DEMAND_EVENT: &str = "pack_demand";
/// Per-journal lock name under `<journal>/health/` serializing `ocr.packs` policy mutations.
pub const OCR_PACK_POLICY_LOCK_NAME: &str = "ocr-pack-policy";

/// Routing mode for a resolved regional OCR pack (unconditional local mirror so
/// non-desktop targets do not depend on desktop-only `solstone-core-ocr-packs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RegionalOcrRoutingMode {
    #[default]
    WholeScreen,
    LineScript,
}

/// Verified, lease-pinned regional OCR pack returned to desktop OCR helpers.
pub struct ResolvedRegionalOcrPack {
    pub pack_id: String,
    pub generation_dir: PathBuf,
    pub recognizer_sha256: String,
    pub dictionary_sha256: String,
    pub routing_mode: RegionalOcrRoutingMode,
    pub route_scripts: Vec<String>,
    pub lease: Arc<dyn Any + Send + Sync>,
}

impl std::fmt::Debug for ResolvedRegionalOcrPack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResolvedRegionalOcrPack")
            .field("pack_id", &self.pack_id)
            .field("generation_dir", &self.generation_dir)
            .field("routing_mode", &self.routing_mode)
            .field("route_scripts", &self.route_scripts)
            .finish_non_exhaustive()
    }
}

/// Errors returned while acquiring the journal-bound `health/ocr-pack-policy.lock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrPolicyLockError {
    JournalBindingMismatch,
    Busy,
    Unavailable,
}

/// Hold `<journal>/health/ocr-pack-policy.lock` bound to an already-validated [`JournalRoot`].
#[cfg(any(unix, windows))]
pub fn hold_ocr_pack_policy_lock_bound(
    root: &Arc<JournalRoot>,
    lock_options: LockOptions,
) -> Result<FileLock, OcrPolicyLockError> {
    use std::ffi::OsStr;

    if root.revalidate_canonical_binding().is_err() {
        return Err(OcrPolicyLockError::JournalBindingMismatch);
    }
    #[cfg(unix)]
    let health_dir = solstone_core_journal_io::create_or_open_flat_directory_bound(
        &**root,
        OsStr::new("health"),
        0o777,
        root.canonical_path(),
    )
    .map_err(|_| {
        if root.revalidate_canonical_binding().is_err() {
            OcrPolicyLockError::JournalBindingMismatch
        } else {
            OcrPolicyLockError::Unavailable
        }
    })?;
    #[cfg(windows)]
    let health_dir = solstone_core_journal_io::create_or_open_windows_flat_directory_bound(
        &**root,
        OsStr::new("health"),
        root.canonical_path(),
    )
    .map_err(|_| {
        if root.revalidate_canonical_binding().is_err() {
            OcrPolicyLockError::JournalBindingMismatch
        } else {
            OcrPolicyLockError::Unavailable
        }
    })?;
    if root.revalidate_canonical_binding().is_err() {
        return Err(OcrPolicyLockError::JournalBindingMismatch);
    }
    let policy_lock_options = LockOptions {
        mode: Some(0o600),
        ..lock_options
    };
    let diagnostic_parent = root.canonical_path().join("health");
    let root_for_checkpoint = Arc::clone(root);
    let checkpoint = move || {
        root_for_checkpoint
            .revalidate_canonical_binding()
            .map_err(|_| "journal_binding_mismatch".to_owned())
    };
    solstone_core_journal_io::hold_lock_bound_checked(
        &health_dir,
        OsStr::new(OCR_PACK_POLICY_LOCK_NAME),
        &diagnostic_parent,
        policy_lock_options,
        false,
        &checkpoint,
    )
    .map_err(|error| {
        if root.revalidate_canonical_binding().is_err() {
            return OcrPolicyLockError::JournalBindingMismatch;
        }
        match error {
            LockError::Timeout(_) => OcrPolicyLockError::Busy,
            _ => OcrPolicyLockError::Unavailable,
        }
    })
}

/// Offline attribution document payload served by `GET /app/settings/api/ocr-packs/notices/{tag}`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrPackNoticePayload {
    pub pack_id: String,
    pub language_tag: String,
    pub source: String,
    pub notice_sha256: String,
    pub license_sha256: String,
    pub text: String,
}

/// Cancel response payload from `POST /app/settings/api/ocr-packs/cancel`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrPackCancelPayload {
    pub pack_id: String,
    pub operation_id: String,
    pub cancelled_shared_transfer: bool,
    pub duplicate: bool,
}

/// Remove response payload from `POST /app/settings/api/ocr-packs/remove`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrPackRemovePayload {
    pub pack_id: String,
    pub removed_claim: bool,
    pub reclaimed_bytes: u64,
    pub deferred_reclaim: bool,
    pub shared_with_other_journals: bool,
}

/// Outcome of one background coordinator reconciliation step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrPackReconcileStepOutcome {
    /// No retry needed (default locale, ready, opted out, or idle).
    IdleOrReady,
    /// Transient offline/network error — coordinator should back off (`5s -> 60s`) and retry.
    TransientOffline,
    /// Non-transient hold/fault (`waiting_metered`, `low_disk`, integrity `failed`, corrupt
    /// `state.json`, or `busy`) — coordinator MUST NOT spin-retry in a timer loop.
    NonTransientHold,
}

/// Typed control errors mapped to redacted HTTP envelopes at the Convey Settings boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OcrPackServiceError {
    ReadOnly,
    UnsupportedPack,
    JournalBindingMismatch,
    StaleOperation,
    OptedOut,
    MeteredHold,
    LowDisk {
        required_bytes: u64,
        available_bytes: Option<u64>,
    },
    Busy,
    Integrity,
    Unavailable,
}

/// Injectable Convey Settings/Health backend for regional OCR packs.
pub trait HostOcrPackBackend: Send + Sync {
    fn is_read_only(&self) -> bool;

    fn journal_binding_id(&self, journal_root: &Path) -> Option<String>;

    /// Resolve a language tag or pack ID to an active `(pack_id, primary_language_tag)`.
    fn resolve_active_pack_id(&self, tag_or_pack_id: &str) -> Option<(String, String)>;

    /// Read-only `GET /app/settings/api/ocr-packs` JSON payload.
    fn probe_settings(&self, journal_root: &Path, config: Option<&Map<String, Value>>) -> Value;

    /// Read-only `GET /app/health/api/ocr-packs` JSON payload.
    fn probe_health(&self, journal_root: &Path, config: Option<&Map<String, Value>>) -> Value;

    /// Read-only offline attribution (`NOTICE.txt` + `Apache-2.0.txt`).
    fn read_notices(
        &self,
        tag_or_pack_id: &str,
    ) -> Result<OcrPackNoticePayload, OcrPackServiceError>;

    /// Start background download/install for `pack_id` (caller clears portable opt-out first).
    fn start_install(
        &self,
        journal_root: &Path,
        pack_id: &str,
        allow_metered: bool,
    ) -> Result<Value, OcrPackServiceError>;

    /// Retry a failed/offline/metered download (caller verifies pack is NOT opted out first).
    fn start_retry(
        &self,
        journal_root: &Path,
        pack_id: &str,
        allow_metered: bool,
    ) -> Result<Value, OcrPackServiceError>;

    /// Fence and cancel an in-flight download by `expected_operation_id`.
    fn cancel_download(
        &self,
        journal_root: &Path,
        pack_id: &str,
        expected_operation_id: &str,
    ) -> Result<OcrPackCancelPayload, OcrPackServiceError>;

    /// Remove this journal's claim and reclaim physical files if unshared and unleased.
    fn remove_pack(
        &self,
        journal_root: &Path,
        pack_id: &str,
    ) -> Result<OcrPackRemovePayload, OcrPackServiceError>;

    /// Notify coordinator after `identity.language` changed in Settings config.
    fn on_language_changed(
        &self,
        journal_root: &Path,
        old_lang: Option<&str>,
        new_lang: Option<&str>,
    );

    /// Notify coordinator after `ocr.packs.auto_download` changed in Settings config.
    fn on_auto_download_changed(&self, journal_root: &Path, auto_download: bool);
}

/// Strictly dark default backend (zero network, zero cache writes, `applicable: false`).
#[derive(Clone, Copy, Debug, Default)]
pub struct DarkHostOcrPackBackend {
    pub read_only: bool,
}

impl HostOcrPackBackend for DarkHostOcrPackBackend {
    fn is_read_only(&self) -> bool {
        self.read_only
    }

    fn journal_binding_id(&self, _journal_root: &Path) -> Option<String> {
        None
    }

    fn resolve_active_pack_id(&self, _tag_or_pack_id: &str) -> Option<(String, String)> {
        None
    }

    fn probe_settings(&self, _journal_root: &Path, _config: Option<&Map<String, Value>>) -> Value {
        json!({
            "applicable": false,
            "read_only": self.read_only,
        })
    }

    fn probe_health(&self, _journal_root: &Path, _config: Option<&Map<String, Value>>) -> Value {
        json!({
            "applicable": false,
            "visible": false,
        })
    }

    fn read_notices(
        &self,
        _tag_or_pack_id: &str,
    ) -> Result<OcrPackNoticePayload, OcrPackServiceError> {
        Err(OcrPackServiceError::UnsupportedPack)
    }

    fn start_install(
        &self,
        _journal_root: &Path,
        _pack_id: &str,
        _allow_metered: bool,
    ) -> Result<Value, OcrPackServiceError> {
        Err(if self.read_only {
            OcrPackServiceError::ReadOnly
        } else {
            OcrPackServiceError::Unavailable
        })
    }

    fn start_retry(
        &self,
        _journal_root: &Path,
        _pack_id: &str,
        _allow_metered: bool,
    ) -> Result<Value, OcrPackServiceError> {
        Err(if self.read_only {
            OcrPackServiceError::ReadOnly
        } else {
            OcrPackServiceError::Unavailable
        })
    }

    fn cancel_download(
        &self,
        _journal_root: &Path,
        _pack_id: &str,
        _expected_operation_id: &str,
    ) -> Result<OcrPackCancelPayload, OcrPackServiceError> {
        Err(if self.read_only {
            OcrPackServiceError::ReadOnly
        } else {
            OcrPackServiceError::Unavailable
        })
    }

    fn remove_pack(
        &self,
        _journal_root: &Path,
        _pack_id: &str,
    ) -> Result<OcrPackRemovePayload, OcrPackServiceError> {
        Err(if self.read_only {
            OcrPackServiceError::ReadOnly
        } else {
            OcrPackServiceError::Unavailable
        })
    }

    fn on_language_changed(
        &self,
        _journal_root: &Path,
        _old_lang: Option<&str>,
        _new_lang: Option<&str>,
    ) {
    }

    fn on_auto_download_changed(&self, _journal_root: &Path, _auto_download: bool) {}
}

/// Resolve an integrity-verified, lease-pinned regional OCR pack for `journal_root`
/// strictly read-only. Returns `None` on default locales, opted-out packs, absent packs
/// (emitting a best-effort non-blocking Callosum `ocr/pack_demand` when auto-download is on),
/// corrupt configs, or non-desktop targets so callers transparently fall back to bundled
/// `PP-OCRv6_tiny`.
pub fn resolve_regional_ocr_pack_for_journal(
    journal_root: &Path,
) -> Option<ResolvedRegionalOcrPack> {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    {
        desktop::resolve_regional_ocr_pack_for_journal_live(journal_root)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = journal_root;
        None
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use desktop::{LiveHostOcrPackService, emit_ocr_pack_demand};

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod desktop {
    use std::collections::HashMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, Instant};

    use serde_json::{Map, Value, json};
    use sha2::{Digest, Sha256};
    use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender};
    use solstone_core_installation_identity::{
        PlatformTag, load_installation_binding, namespace_name, owner_base, root_token_from_path,
    };
    use solstone_core_journal::resolve_identity_root_from_executable_dir;
    use solstone_core_journal_config::ocr_packs::{
        JournalOcrPackPolicy, read_journal_ocr_pack_policy_strict,
    };
    use solstone_core_journal_config::read_journal_config;
    use solstone_core_ocr_packs as op;
    use tokio::sync::Notify;

    use super::{
        HostOcrPackBackend, OCR_PACK_DEMAND_EVENT, OCR_PACK_DEMAND_TRACT, OcrPackCancelPayload,
        OcrPackNoticePayload, OcrPackReconcileStepOutcome, OcrPackRemovePayload,
        OcrPackServiceError, RegionalOcrRoutingMode, ResolvedRegionalOcrPack,
    };

    const DEMAND_SIGNAL_TIMEOUT: Duration = Duration::from_millis(500);
    const EXE_FALLBACK_DOMAIN: &[u8] = b"solstone-ocr-pack-exe-v1\0";

    /// Emit a best-effort non-blocking Callosum `ocr/pack_demand` wake to Convey.
    pub fn emit_ocr_pack_demand(journal_root: &Path, pack_id: &str, language_tag: &str) {
        let envelope = CallosumEnvelope {
            tract: OCR_PACK_DEMAND_TRACT.to_owned(),
            event: OCR_PACK_DEMAND_EVENT.to_owned(),
            ts: None,
            extra: Map::from_iter([
                ("pack_id".to_owned(), json!(pack_id)),
                ("language".to_owned(), json!(language_tag)),
            ]),
        };
        let Ok(mut line) = serde_json::to_string(&envelope) else {
            return;
        };
        line.push('\n');
        let sender = CallosumOneShotSender::new(
            journal_root.join("health").join("callosum.sock"),
            DEMAND_SIGNAL_TIMEOUT,
        );
        let _ = sender.send_line(&line);
    }

    pub(super) fn resolve_regional_ocr_pack_for_journal_live(
        journal_root: &Path,
    ) -> Option<ResolvedRegionalOcrPack> {
        let paths = match op::OcrPackPaths::for_current_account() {
            Ok(paths) => paths,
            Err(err) => {
                log::warn!("regional OCR pack paths unavailable: {err}");
                return None;
            }
        };
        let manager = match op::HostOcrPackManager::production(
            paths,
            Arc::new(op::StaticMeteredProvider(
                op::MeteredConnectionState::Unknown,
            )),
        ) {
            Ok(manager) => manager,
            Err(err) => {
                log::warn!("regional OCR pack catalog failed to load: {err}");
                return None;
            }
        };
        resolve_regional_ocr_pack_with_manager(journal_root, &manager, |root, pack_id, lang| {
            emit_ocr_pack_demand(root, pack_id, lang);
        })
    }

    pub(crate) fn resolve_regional_ocr_pack_with_manager(
        journal_root: &Path,
        manager: &op::HostOcrPackManager,
        mut on_demand: impl FnMut(&Path, &str, &str),
    ) -> Option<ResolvedRegionalOcrPack> {
        let config = match read_journal_config(journal_root) {
            Ok(read) => read.config?,
            Err(err) => {
                log::warn!(
                    "could not read journal config for regional OCR resolution; falling back to bundled OCR: {err}"
                );
                return None;
            }
        };
        let policy = match read_journal_ocr_pack_policy_strict(&config) {
            Ok(policy) => policy,
            Err(err) => {
                log::warn!(
                    "malformed ocr.packs policy in journal config; falling back to bundled OCR: {err}"
                );
                return None;
            }
        };
        let (configured_lang, resolution) = manager
            .catalog()
            .resolve_configured_journal_language(&config)?;
        let pack = match resolution {
            op::OcrPackResolution::ActivePack(pack) => pack,
            op::OcrPackResolution::BundledDefault | op::OcrPackResolution::DormantPack(_) => {
                return None;
            }
        };
        if policy.is_disabled(&pack.pack_id) {
            return None;
        }
        match manager.acquire_installed_pack(&pack.pack_id) {
            Ok(Some(installed)) => Some(ResolvedRegionalOcrPack {
                pack_id: installed.pack_id,
                generation_dir: installed.generation_dir,
                recognizer_sha256: installed.recognizer_sha256,
                dictionary_sha256: installed.dictionary_sha256,
                routing_mode: match installed.routing_mode {
                    op::OcrPackRoutingMode::WholeScreen => RegionalOcrRoutingMode::WholeScreen,
                    op::OcrPackRoutingMode::LineScript => RegionalOcrRoutingMode::LineScript,
                },
                route_scripts: installed.route_scripts,
                lease: installed.lease.into_opaque_guard(),
            }),
            Ok(None) => {
                if policy.auto_download {
                    on_demand(journal_root, &pack.pack_id, configured_lang);
                }
                None
            }
            Err(err) => {
                log::warn!(
                    "regional OCR pack {:?} failed verification ({}); falling back to bundled OCR",
                    pack.pack_id,
                    err
                );
                None
            }
        }
    }

    fn resolve_installation_id() -> String {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        if let Some(root) = resolve_identity_root_from_executable_dir(&exe_dir)
            && let Ok(root_token) = root_token_from_path(&root)
        {
            if let Ok(owner) = owner_base()
                && let Ok(binding) = load_installation_binding(&owner, &root_token)
            {
                return binding.id.as_hex();
            }
            return format!(
                "root:{}",
                namespace_name(PlatformTag::current(), &root_token).as_hex()
            );
        }
        let canonical_dir = fs::canonicalize(&exe_dir).unwrap_or(exe_dir);
        let mut hasher = Sha256::new();
        hasher.update(EXE_FALLBACK_DOMAIN);
        hasher.update(canonical_dir.to_string_lossy().as_bytes());
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(64);
        for byte in digest {
            use std::fmt::Write as _;
            let _ = write!(&mut hex, "{byte:02x}");
        }
        format!("exe:{hex}")
    }

    /// Live desktop Convey service owning [`op::HostOcrPackManager`] plus background
    /// download worker lifecycle and coordinator wake notifications.
    pub struct LiveHostOcrPackService {
        journal_root: PathBuf,
        installation_id: String,
        manager: Arc<op::HostOcrPackManager>,
        read_only: bool,
        wake: Arc<Notify>,
        stopping: Arc<AtomicBool>,
        workers: Mutex<HashMap<String, thread::JoinHandle<()>>>,
    }

    impl LiveHostOcrPackService {
        /// Construct a production desktop service bound to `journal_root` and the current OS account.
        pub fn production_host(
            journal_root: PathBuf,
            read_only: bool,
        ) -> Result<Arc<Self>, String> {
            let paths = op::OcrPackPaths::for_current_account().map_err(|e| e.to_string())?;
            let manager = op::HostOcrPackManager::production(
                paths,
                Arc::new(op::StaticMeteredProvider(
                    op::MeteredConnectionState::Unknown,
                )),
            )
            .map_err(|e| e.to_string())?;
            Ok(Self::with_manager(
                journal_root,
                resolve_installation_id(),
                Arc::new(manager),
                read_only,
            ))
        }

        /// Construct a service with an explicit manager (for deterministic Convey/coordinator tests).
        pub fn with_manager(
            journal_root: PathBuf,
            installation_id: impl Into<String>,
            manager: Arc<op::HostOcrPackManager>,
            read_only: bool,
        ) -> Arc<Self> {
            Arc::new(Self {
                journal_root,
                installation_id: installation_id.into(),
                manager,
                read_only,
                wake: Arc::new(Notify::new()),
                stopping: Arc::new(AtomicBool::new(false)),
                workers: Mutex::new(HashMap::new()),
            })
        }

        pub fn journal_root(&self) -> &Path {
            &self.journal_root
        }

        pub fn is_read_only(&self) -> bool {
            self.read_only
        }

        pub fn wake_notify(&self) -> Arc<Notify> {
            Arc::clone(&self.wake)
        }

        pub fn notify_wake(&self) {
            self.wake.notify_one();
        }

        pub fn manager(&self) -> &Arc<op::HostOcrPackManager> {
            &self.manager
        }

        /// Wait for any currently spawned background download workers to finish (without stopping the service).
        pub fn join_background_workers(&self) {
            let handles: Vec<thread::JoinHandle<()>> = {
                let mut workers = self
                    .workers
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                workers.drain().map(|(_, handle)| handle).collect()
            };
            for handle in handles {
                let _ = handle.join();
            }
        }

        /// Run startup reconciliation (clears stale jobs/metered overrides, finishes deferred GC).
        pub fn reconcile_startup(&self) {
            if self.read_only {
                return;
            }
            if let Err(err) = self.manager.reconcile_startup() {
                log::warn!("OCR pack startup reconciliation skipped/failed: {err}");
            }
        }

        /// Run one bounded reconciliation pass for the journal's configured language.
        ///
        /// Used by `OcrPackCoordinatorGuard` on boot, on `identity.language` changes,
        /// on Callosum `ocr/pack_demand`, and on transient offline backoff retries.
        pub fn reconcile_active_pack_step(&self) -> OcrPackReconcileStepOutcome {
            if self.read_only || self.stopping.load(Ordering::Acquire) {
                return OcrPackReconcileStepOutcome::IdleOrReady;
            }
            let config = match read_journal_config(&self.journal_root) {
                Ok(read) => match read.config {
                    Some(cfg) => cfg,
                    None => return OcrPackReconcileStepOutcome::IdleOrReady,
                },
                Err(_) => return OcrPackReconcileStepOutcome::IdleOrReady,
            };
            let policy = match read_journal_ocr_pack_policy_strict(&config) {
                Ok(policy) => policy,
                Err(_) => return OcrPackReconcileStepOutcome::NonTransientHold,
            };
            let Some((_, op::OcrPackResolution::ActivePack(pack))) = self
                .manager
                .catalog()
                .resolve_configured_journal_language(&config)
            else {
                return OcrPackReconcileStepOutcome::IdleOrReady;
            };
            if policy.is_disabled(&pack.pack_id) {
                return OcrPackReconcileStepOutcome::IdleOrReady;
            }
            let Ok(scope) = self.scope_for(&self.journal_root) else {
                return OcrPackReconcileStepOutcome::NonTransientHold;
            };
            // Inspect read-only state first so non-transient faults NEVER trigger background retries.
            let Ok(snap) = self.manager.probe(&scope, &pack.pack_id, &policy) else {
                return OcrPackReconcileStepOutcome::NonTransientHold;
            };
            match snap.state {
                op::OcrPackState::Ready => {
                    // Register this journal's shared claim even if another journal installed the
                    // pack (or auto_download is off) so removing it elsewhere never deletes files
                    // out from under this journal.
                    if !snap.claimed_by_journal {
                        let _ = self.manager.ensure_claim(&scope, &pack.pack_id);
                    }
                    return OcrPackReconcileStepOutcome::IdleOrReady;
                }
                op::OcrPackState::Downloading | op::OcrPackState::Verifying => {
                    if policy.auto_download && !snap.claimed_by_journal {
                        let _ = self.manager.ensure_claim(&scope, &pack.pack_id);
                    }
                    return OcrPackReconcileStepOutcome::IdleOrReady;
                }
                op::OcrPackState::Removed => return OcrPackReconcileStepOutcome::IdleOrReady,
                op::OcrPackState::WaitingMetered
                | op::OcrPackState::LowDisk
                | op::OcrPackState::Failed
                | op::OcrPackState::Unavailable => {
                    return OcrPackReconcileStepOutcome::NonTransientHold;
                }
                op::OcrPackState::NotInstalled | op::OcrPackState::Offline => {
                    if !policy.auto_download {
                        return OcrPackReconcileStepOutcome::IdleOrReady;
                    }
                }
            }

            match self.manager.install_or_resume(&scope, &pack.pack_id, false) {
                Ok(_) => OcrPackReconcileStepOutcome::IdleOrReady,
                Err(op::OcrPackError::Download { .. } | op::OcrPackError::Io(_)) => {
                    OcrPackReconcileStepOutcome::TransientOffline
                }
                Err(
                    op::OcrPackError::MeteredHold
                    | op::OcrPackError::LowDisk { .. }
                    | op::OcrPackError::Integrity(_)
                    | op::OcrPackError::CorruptGeneration { .. }
                    | op::OcrPackError::Store(_)
                    | op::OcrPackError::Busy(_)
                    | op::OcrPackError::OptedOut
                    | op::OcrPackError::Cancelled
                    | op::OcrPackError::MintRefused(_)
                    | op::OcrPackError::MintPinMismatch { .. }
                    | op::OcrPackError::UnknownOrDormantPack { .. },
                ) => OcrPackReconcileStepOutcome::NonTransientHold,
            }
        }

        /// Request cancellation of active in-process transfers immediately before joining
        /// coordinator tasks so shutdown never stalls waiting on a slow HTTP transfer
        /// (preserving verified `.part` checkpoints and any other journal's claims).
        pub fn request_cancel_for_shutdown(&self) {
            self.stopping.store(true, Ordering::Release);
            self.wake.notify_waiters();
            self.manager.signal_all_cancels_for_shutdown();
        }

        /// Signal active transfers to stop and join background worker threads within `timeout`.
        pub fn shutdown_and_join_bounded(&self, timeout: Duration) -> bool {
            self.request_cancel_for_shutdown();
            let handles: Vec<thread::JoinHandle<()>> = {
                let mut workers = self
                    .workers
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                workers.drain().map(|(_, handle)| handle).collect()
            };
            let deadline = Instant::now() + timeout;
            let mut all_joined = true;
            for handle in handles {
                while !handle.is_finished() && Instant::now() < deadline {
                    thread::sleep(Duration::from_millis(10));
                }
                if handle.is_finished() {
                    let _ = handle.join();
                } else {
                    all_joined = false;
                }
            }
            all_joined
        }

        fn scope_for(&self, journal_root: &Path) -> Result<op::JournalScope, OcrPackServiceError> {
            op::JournalScope::for_journal_path(&self.installation_id, journal_root)
                .map_err(|_| OcrPackServiceError::Unavailable)
        }

        fn spawn_background_install(
            &self,
            scope: op::JournalScope,
            pack_id: String,
            allow_metered: bool,
        ) -> Option<std::sync::mpsc::Receiver<()>> {
            let mut workers = self
                .workers
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            workers.retain(|_, h| !h.is_finished());
            if workers.contains_key(&pack_id) {
                return None;
            }
            let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
            let manager = Arc::clone(&self.manager);
            let wake = Arc::clone(&self.wake);
            let pid = pack_id.clone();
            if let Ok(handle) = thread::Builder::new()
                .name(format!("ocr-pack-{pack_id}"))
                .spawn(move || {
                    let signal = || {
                        let _ = ready_tx.try_send(());
                    };
                    let res = manager.install_or_resume_with_job_signal(
                        &scope,
                        &pid,
                        allow_metered,
                        Some(&signal),
                    );
                    let _ = ready_tx.try_send(());
                    if let Err(op::OcrPackError::Download { .. } | op::OcrPackError::Io(_)) = res {
                        // Wake the coordinator so auto-download mode enters bounded backoff retry.
                        wake.notify_one();
                    }
                })
            {
                workers.insert(pack_id, handle);
                Some(ready_rx)
            } else {
                None
            }
        }

        fn map_pack_error(err: op::OcrPackError) -> OcrPackServiceError {
            match err {
                op::OcrPackError::UnknownOrDormantPack { .. } => {
                    OcrPackServiceError::UnsupportedPack
                }
                op::OcrPackError::OptedOut => OcrPackServiceError::OptedOut,
                op::OcrPackError::MeteredHold => OcrPackServiceError::MeteredHold,
                op::OcrPackError::LowDisk {
                    required,
                    available,
                } => OcrPackServiceError::LowDisk {
                    required_bytes: required,
                    available_bytes: available,
                },
                op::OcrPackError::Busy(_) => OcrPackServiceError::Busy,
                op::OcrPackError::Integrity(_) | op::OcrPackError::CorruptGeneration { .. } => {
                    OcrPackServiceError::Integrity
                }
                _ => OcrPackServiceError::Unavailable,
            }
        }

        fn format_settings_snapshot(
            &self,
            language_tag: &str,
            policy: &JournalOcrPackPolicy,
            snap: &op::OcrPackSnapshot,
        ) -> Value {
            json!({
                "applicable": true,
                "read_only": self.read_only,
                "pack_id": snap.pack_id,
                "language_tag": language_tag,
                "language_name": language_name(language_tag),
                "unit": snap.unit,
                "revision": snap.revision,
                "size_bytes": snap.total_bytes,
                "state": snap.state.as_str(),
                "operation_id": snap.operation_id,
                "downloaded_bytes": snap.downloaded_bytes,
                "total_bytes": snap.total_bytes,
                "resumable_bytes": snap.resumable_bytes,
                "disk_used_bytes": snap.disk_used_bytes,
                "required_bytes": snap.required_bytes,
                "available_bytes": snap.available_bytes,
                "auto_download": policy.auto_download,
                "shared_with_other_journals": snap.shared_with_other_journals,
                "reclaimable_bytes": snap.reclaimable_bytes,
                "notice_available": snap.notices_available,
                "journal_binding_id": snap.journal_binding_id,
                "metered_connection": snap.metered_connection,
                "reason_code": snap.reason_code,
            })
        }
    }

    /// The language's own name, for the pages.
    fn language_name(tag: &str) -> &str {
        solstone_core_journal_config::language(tag).map_or(tag, |language| language.native_name)
    }

    impl HostOcrPackBackend for LiveHostOcrPackService {
        fn is_read_only(&self) -> bool {
            self.read_only
        }

        fn journal_binding_id(&self, journal_root: &Path) -> Option<String> {
            op::journal_binding_id_for_path(journal_root).ok()
        }

        fn resolve_active_pack_id(&self, tag_or_pack_id: &str) -> Option<(String, String)> {
            let pack = self
                .manager
                .catalog()
                .find_active_by_pack_or_language(tag_or_pack_id)?;
            Some((pack.pack_id.clone(), pack.primary_language_tag().to_owned()))
        }

        fn probe_settings(
            &self,
            journal_root: &Path,
            config: Option<&Map<String, Value>>,
        ) -> Value {
            let Some(cfg) = config else {
                return json!({ "applicable": false, "read_only": self.read_only });
            };
            let Some((language_tag, op::OcrPackResolution::ActivePack(pack))) = self
                .manager
                .catalog()
                .resolve_configured_journal_language(cfg)
            else {
                return json!({ "applicable": false, "read_only": self.read_only });
            };
            let policy = match read_journal_ocr_pack_policy_strict(cfg) {
                Ok(p) => p,
                Err(_) => {
                    return json!({
                        "applicable": true,
                        "read_only": self.read_only,
                        "pack_id": pack.pack_id,
                        "language_tag": language_tag,
                        "language_name": language_name(language_tag),
                        "unit": pack.unit,
                        "revision": pack.revision,
                        "size_bytes": pack.total_bytes(),
                        "state": "unavailable",
                        "operation_id": null,
                        "downloaded_bytes": 0,
                        "total_bytes": pack.total_bytes(),
                        "resumable_bytes": 0,
                        "disk_used_bytes": 0,
                        "required_bytes": null,
                        "available_bytes": null,
                        "auto_download": true,
                        "shared_with_other_journals": false,
                        "reclaimable_bytes": 0,
                        "notice_available": true,
                        "journal_binding_id": self.journal_binding_id(journal_root).unwrap_or_default(),
                        "metered_connection": "unknown",
                        "reason_code": "corrupt_config",
                    });
                }
            };
            let Ok(scope) = self.scope_for(journal_root) else {
                return json!({
                    "applicable": true,
                    "read_only": self.read_only,
                    "pack_id": pack.pack_id,
                    "language_tag": language_tag,
                    "language_name": language_name(language_tag),
                    "size_bytes": pack.total_bytes(),
                    "state": "unavailable",
                    "reason_code": "unavailable",
                });
            };
            match self.manager.probe(&scope, &pack.pack_id, &policy) {
                Ok(snap) => self.format_settings_snapshot(language_tag, &policy, &snap),
                Err(err) => json!({
                    "applicable": true,
                    "read_only": self.read_only,
                    "pack_id": pack.pack_id,
                    "language_tag": language_tag,
                    "language_name": language_name(language_tag),
                    "size_bytes": pack.total_bytes(),
                    "state": "unavailable",
                    "journal_binding_id": scope.journal_binding_id,
                    "notice_available": true,
                    "reason_code": err.reason_code(),
                }),
            }
        }

        fn probe_health(&self, journal_root: &Path, config: Option<&Map<String, Value>>) -> Value {
            let Some(cfg) = config else {
                return json!({ "applicable": false, "visible": false });
            };
            let Some((language_tag, op::OcrPackResolution::ActivePack(pack))) = self
                .manager
                .catalog()
                .resolve_configured_journal_language(cfg)
            else {
                return json!({ "applicable": false, "visible": false });
            };
            let policy = match read_journal_ocr_pack_policy_strict(cfg) {
                Ok(p) => p,
                Err(_) => {
                    return json!({
                        "applicable": true,
                        "visible": true,
                        "pack_id": pack.pack_id,
                        "language_tag": language_tag,
                        "language_name": language_name(language_tag),
                        "size_bytes": pack.total_bytes(),
                        "state": "unavailable",
                        "reason_code": "corrupt_config",
                        "settings_href": "/app/settings/#profile",
                    });
                }
            };
            let Ok(scope) = self.scope_for(journal_root) else {
                return json!({
                    "applicable": true,
                    "visible": true,
                    "pack_id": pack.pack_id,
                    "language_tag": language_tag,
                    "language_name": language_name(language_tag),
                    "size_bytes": pack.total_bytes(),
                    "state": "unavailable",
                    "reason_code": "unavailable",
                    "settings_href": "/app/settings/#profile",
                });
            };
            match self.manager.probe(&scope, &pack.pack_id, &policy) {
                Ok(snap) => json!({
                    "applicable": true,
                    "visible": snap.state.is_health_visible(),
                    "pack_id": snap.pack_id,
                    "language_tag": language_tag,
                    "language_name": language_name(language_tag),
                    "size_bytes": snap.total_bytes,
                    "state": snap.state.as_str(),
                    "auto_download": policy.auto_download,
                    "downloaded_bytes": snap.downloaded_bytes,
                    "total_bytes": snap.total_bytes,
                    "resumable_bytes": snap.resumable_bytes,
                    "required_bytes": snap.required_bytes,
                    "available_bytes": snap.available_bytes,
                    "reason_code": snap.reason_code,
                    "settings_href": "/app/settings/#profile",
                }),
                Err(err) => json!({
                    "applicable": true,
                    "visible": true,
                    "pack_id": pack.pack_id,
                    "language_tag": language_tag,
                    "language_name": language_name(language_tag),
                    "size_bytes": pack.total_bytes(),
                    "state": "unavailable",
                    "reason_code": err.reason_code(),
                    "settings_href": "/app/settings/#profile",
                }),
            }
        }

        fn read_notices(
            &self,
            tag_or_pack_id: &str,
        ) -> Result<OcrPackNoticePayload, OcrPackServiceError> {
            let pack = self
                .manager
                .catalog()
                .find_active_by_pack_or_language(tag_or_pack_id)
                .ok_or(OcrPackServiceError::UnsupportedPack)?;
            let doc = self
                .manager
                .read_pack_notices(&pack.pack_id)
                .map_err(Self::map_pack_error)?;
            let source = match doc.source {
                op::NoticeSource::InstalledGeneration => "installed_generation",
                op::NoticeSource::EmbeddedFallback => "embedded_fallback",
            };
            Ok(OcrPackNoticePayload {
                pack_id: doc.pack_id,
                language_tag: pack.primary_language_tag().to_owned(),
                source: source.to_owned(),
                notice_sha256: doc.notice_sha256,
                license_sha256: doc.license_sha256,
                text: doc.combined_text,
            })
        }

        fn start_install(
            &self,
            journal_root: &Path,
            pack_id: &str,
            allow_metered: bool,
        ) -> Result<Value, OcrPackServiceError> {
            if self.read_only {
                return Err(OcrPackServiceError::ReadOnly);
            }
            let pack = self
                .manager
                .catalog()
                .find_active_pack(pack_id)
                .ok_or(OcrPackServiceError::UnsupportedPack)?;
            let scope = self.scope_for(journal_root)?;
            // Pre-flight probe checks metered / corrupt state immediately before spawning async work.
            let policy = read_journal_config(journal_root)
                .ok()
                .and_then(|read| read.config)
                .and_then(|cfg| read_journal_ocr_pack_policy_strict(&cfg).ok())
                .unwrap_or_default();
            let snap = self
                .manager
                .probe(&scope, &pack.pack_id, &policy)
                .map_err(Self::map_pack_error)?;
            if snap.state == op::OcrPackState::Unavailable {
                return Err(OcrPackServiceError::Unavailable);
            }
            if snap.state == op::OcrPackState::Ready {
                // Ensure claim is recorded for this journal synchronously (fast, zero network).
                let updated = self
                    .manager
                    .install_or_resume(&scope, &pack.pack_id, allow_metered)
                    .map_err(Self::map_pack_error)?;
                return Ok(self.format_settings_snapshot(
                    pack.primary_language_tag(),
                    &policy,
                    &updated,
                ));
            }
            if matches!(
                snap.state,
                op::OcrPackState::Downloading | op::OcrPackState::Verifying
            ) {
                let _ = self.manager.ensure_claim(&scope, &pack.pack_id);
                let current = self
                    .manager
                    .probe(&scope, &pack.pack_id, &policy)
                    .map_err(Self::map_pack_error)?;
                return Ok(self.format_settings_snapshot(
                    pack.primary_language_tag(),
                    &policy,
                    &current,
                ));
            }
            // Synchronous pre-flight checks metered hold AND disk space so 409 metered_hold /
            // 409 low_disk return immediately instead of a false 200 OK.
            self.manager
                .preflight_install_check(&pack.pack_id, allow_metered)
                .map_err(Self::map_pack_error)?;
            if let Some(ready_rx) =
                self.spawn_background_install(scope.clone(), pack.pack_id.clone(), allow_metered)
            {
                let _ = ready_rx.recv_timeout(Duration::from_millis(500));
            }
            let after = self
                .manager
                .probe(&scope, &pack.pack_id, &policy)
                .map_err(Self::map_pack_error)?;
            Ok(self.format_settings_snapshot(pack.primary_language_tag(), &policy, &after))
        }

        fn start_retry(
            &self,
            journal_root: &Path,
            pack_id: &str,
            allow_metered: bool,
        ) -> Result<Value, OcrPackServiceError> {
            self.start_install(journal_root, pack_id, allow_metered)
        }

        fn cancel_download(
            &self,
            journal_root: &Path,
            pack_id: &str,
            expected_operation_id: &str,
        ) -> Result<OcrPackCancelPayload, OcrPackServiceError> {
            if self.read_only {
                return Err(OcrPackServiceError::ReadOnly);
            }
            let scope = self.scope_for(journal_root)?;
            match self
                .manager
                .cancel(&scope, pack_id, expected_operation_id)
                .map_err(Self::map_pack_error)?
            {
                op::CancelPackOutcome::Cancelled {
                    cancelled_shared_transfer,
                    operation_id,
                } => Ok(OcrPackCancelPayload {
                    pack_id: pack_id.to_owned(),
                    operation_id,
                    cancelled_shared_transfer,
                    duplicate: false,
                }),
                op::CancelPackOutcome::DuplicateReceipt { operation_id } => {
                    Ok(OcrPackCancelPayload {
                        pack_id: pack_id.to_owned(),
                        operation_id,
                        cancelled_shared_transfer: false,
                        duplicate: true,
                    })
                }
                op::CancelPackOutcome::StaleOperation { .. }
                | op::CancelPackOutcome::NotRunning => Err(OcrPackServiceError::StaleOperation),
            }
        }

        fn remove_pack(
            &self,
            journal_root: &Path,
            pack_id: &str,
        ) -> Result<OcrPackRemovePayload, OcrPackServiceError> {
            if self.read_only {
                return Err(OcrPackServiceError::ReadOnly);
            }
            let scope = self.scope_for(journal_root)?;
            let report = self
                .manager
                .remove_pack(&scope, pack_id)
                .map_err(Self::map_pack_error)?;
            Ok(OcrPackRemovePayload {
                pack_id: pack_id.to_owned(),
                removed_claim: report.removed_claim,
                reclaimed_bytes: report.reclaimed_bytes,
                deferred_reclaim: report.deferred_reclaim,
                shared_with_other_journals: report.shared_with_other_journals,
            })
        }

        fn on_language_changed(
            &self,
            journal_root: &Path,
            old_lang: Option<&str>,
            new_lang: Option<&str>,
        ) {
            if self.read_only {
                return;
            }
            let old_pack =
                old_lang.and_then(|l| match self.manager.catalog().resolve_language(l) {
                    op::OcrPackResolution::ActivePack(p) => Some(p.pack_id.as_str()),
                    _ => None,
                });
            let new_pack =
                new_lang.and_then(|l| match self.manager.catalog().resolve_language(l) {
                    op::OcrPackResolution::ActivePack(p) => Some(p.pack_id.as_str()),
                    _ => None,
                });
            if let Some(old_id) = old_pack
                && new_pack != Some(old_id)
                && let Ok(scope) = self.scope_for(journal_root)
            {
                let _ = self
                    .manager
                    .cancel_inflight_if_unclaimed_elsewhere(&scope, old_id);
            }
            if new_pack.is_some() {
                self.notify_wake();
            }
        }

        fn on_auto_download_changed(&self, _journal_root: &Path, auto_download: bool) {
            if !self.read_only && auto_download {
                self.notify_wake();
            }
        }
    }

    #[cfg(any(test, feature = "test-hooks"))]
    impl LiveHostOcrPackService {
        /// Deterministic in-memory fixture service for Convey router/route integration tests.
        /// Uses a synthetic `te` pack matching the `packs.toml` schema without real network I/O.
        #[allow(clippy::too_many_arguments)]
        pub fn for_fixture_test(
            journal_root: PathBuf,
            cache_root: PathBuf,
            state_root: PathBuf,
            installation_id: impl Into<String>,
            read_only: bool,
            metered: bool,
            available_disk_bytes: u64,
            offline: bool,
        ) -> Arc<Self> {
            use std::collections::BTreeMap;
            use std::io;

            fn fixture_sha256_hex(bytes: &[u8]) -> String {
                let digest = Sha256::digest(bytes);
                let mut out = String::with_capacity(64);
                for byte in digest {
                    use std::fmt::Write as _;
                    let _ = write!(&mut out, "{byte:02x}");
                }
                out
            }

            struct FixtureDisk(u64);
            impl op::DiskSpaceProvider for FixtureDisk {
                fn available_bytes(&self, _path: &Path) -> io::Result<u64> {
                    Ok(self.0)
                }
                fn same_volume(&self, _a: &Path, _b: &Path) -> io::Result<bool> {
                    Ok(true)
                }
            }

            struct FixtureAuth;
            impl op::FetchAuthority for FixtureAuth {
                fn mint_member(
                    &self,
                    _unit: &str,
                    _member: &op::OcrPackMember,
                ) -> Result<solstone_core_assets::RuntimeFetchHandle, op::OcrPackError>
                {
                    solstone_core_assets::mint_runtime_fetch(
                        &solstone_core_assets::RuntimeFetchQuery {
                            origin_key: Some("assets/ocr-ppocrv5-te/r1/NOTICE.txt"),
                            ..Default::default()
                        },
                    )
                    .map_err(op::OcrPackError::MintRefused)
                }
            }

            struct FixtureTransport {
                payloads: BTreeMap<String, Vec<u8>>,
                offline: bool,
            }
            impl op::FetchTransport for FixtureTransport {
                fn download_cancellable(
                    &self,
                    _handle: &solstone_core_assets::RuntimeFetchHandle,
                    destination: &Path,
                    progress: &mut dyn FnMut(u64, Option<u64>),
                    cancelled: &dyn Fn() -> bool,
                ) -> Result<bool, solstone_core_artifact_download::ArchiveError> {
                    if cancelled() {
                        return Ok(false);
                    }
                    if self.offline {
                        return Err(solstone_core_artifact_download::ArchiveError::Download(
                            "offline".into(),
                        ));
                    }
                    let filename = destination
                        .file_name()
                        .and_then(|n| n.to_str())
                        .ok_or_else(|| {
                            solstone_core_artifact_download::ArchiveError::Download(
                                "bad filename".into(),
                            )
                        })?;
                    let prefix = destination
                        .parent()
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .ok_or_else(|| {
                            solstone_core_artifact_download::ArchiveError::Download(
                                "bad prefix".into(),
                            )
                        })?;
                    let bytes = self
                        .payloads
                        .iter()
                        .find(|(k, v)| {
                            k.ends_with(&format!("/{filename}"))
                                && fixture_sha256_hex(v).starts_with(prefix)
                        })
                        .map(|(_, v)| v)
                        .ok_or_else(|| {
                            solstone_core_artifact_download::ArchiveError::Download(
                                "missing fixture".into(),
                            )
                        })?;
                    if let Some(parent) = destination.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::write(destination, bytes)?;
                    progress(bytes.len() as u64, Some(bytes.len() as u64));
                    Ok(true)
                }
            }

            let rec = b"synthetic-te-ppocrv5-onnx-payload".to_vec();
            let dict = "అ\nఆ\n".as_bytes().to_vec();
            let notice =
                include_bytes!("../../../distribution/ocr-packs/te-r1/NOTICE.txt").to_vec();
            let license = include_bytes!("../../../distribution/ocr-packs/Apache-2.0.txt").to_vec();
            let toml = format!(
                r#"
schema_version = 1
[[pack]]
pack_id = "te"
unit = "ocr-ppocrv5-te"
revision = "r1"
enabled = true
language_tags = ["te"]
excluded_language_tags = ["te-Latn"]
upstream_repo = "PaddlePaddle/te_PP-OCRv5_mobile_rec_onnx"
upstream_revision = "f1197c83430241c58c64b0952b3a80366d04eeba"
[pack.recognizer]
filename = "recognizer.onnx"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-te/r1/recognizer.onnx"
[pack.dictionary]
filename = "dictionary.txt"
source_filename = "inference.yml"
source_sha256 = "{}"
size_bytes = {}
sha256 = "{}"
materialized_entries = 2
materialized_final_newline = true
origin_key = "assets/ocr-ppocrv5-te/r1/dictionary.txt"
[pack.notice]
filename = "NOTICE.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-te/r1/NOTICE.txt"
[pack.license]
filename = "Apache-2.0.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt"
"#,
                rec.len(),
                fixture_sha256_hex(&rec),
                fixture_sha256_hex(&rec),
                dict.len(),
                fixture_sha256_hex(&dict),
                notice.len(),
                fixture_sha256_hex(&notice),
                license.len(),
                fixture_sha256_hex(&license),
            );
            let mut payloads = BTreeMap::new();
            payloads.insert("assets/ocr-ppocrv5-te/r1/recognizer.onnx".into(), rec);
            payloads.insert("assets/ocr-ppocrv5-te/r1/dictionary.txt".into(), dict);
            payloads.insert("assets/ocr-ppocrv5-te/r1/NOTICE.txt".into(), notice);
            payloads.insert("assets/ocr-ppocrv5-te/r1/Apache-2.0.txt".into(), license);
            let paths = op::OcrPackPaths::new(cache_root, state_root);
            let metered_state = if metered {
                op::MeteredConnectionState::Metered
            } else {
                op::MeteredConnectionState::Unmetered
            };
            let manager = Arc::new(
                op::HostOcrPackManager::new(
                    paths,
                    op::OcrPackCatalog::from_toml(&toml).expect("fixture catalog parses"),
                    Arc::new(FixtureAuth),
                    Arc::new(FixtureTransport { payloads, offline }),
                    Arc::new(op::StaticMeteredProvider(metered_state)),
                    Arc::new(FixtureDisk(available_disk_bytes)),
                )
                .with_headroom_bytes(1024),
            );
            Self::with_manager(journal_root, installation_id, manager, read_only)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::BTreeMap;
        use std::io;
        use std::sync::Mutex;
        use tempfile::TempDir;

        fn sha256_hex(bytes: &[u8]) -> String {
            let digest = Sha256::digest(bytes);
            let mut out = String::with_capacity(64);
            for byte in digest {
                use std::fmt::Write as _;
                let _ = write!(&mut out, "{byte:02x}");
            }
            out
        }

        struct FakeDisk;
        impl op::DiskSpaceProvider for FakeDisk {
            fn available_bytes(&self, _path: &Path) -> io::Result<u64> {
                Ok(100 * 1024 * 1024)
            }
            fn same_volume(&self, _a: &Path, _b: &Path) -> io::Result<bool> {
                Ok(true)
            }
        }

        struct FakeAuth;
        impl op::FetchAuthority for FakeAuth {
            fn mint_member(
                &self,
                _unit: &str,
                _member: &op::OcrPackMember,
            ) -> Result<solstone_core_assets::RuntimeFetchHandle, op::OcrPackError> {
                solstone_core_assets::mint_runtime_fetch(&solstone_core_assets::RuntimeFetchQuery {
                    origin_key: Some("assets/ocr-ppocrv5-te/r1/NOTICE.txt"),
                    ..Default::default()
                })
                .map_err(op::OcrPackError::MintRefused)
            }
        }

        struct FakeTransport(BTreeMap<String, Vec<u8>>);
        impl op::FetchTransport for FakeTransport {
            fn download_cancellable(
                &self,
                _handle: &solstone_core_assets::RuntimeFetchHandle,
                destination: &Path,
                progress: &mut dyn FnMut(u64, Option<u64>),
                _cancelled: &dyn Fn() -> bool,
            ) -> Result<bool, solstone_core_artifact_download::ArchiveError> {
                let filename = destination.file_name().unwrap().to_str().unwrap();
                let prefix = destination
                    .parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap();
                let bytes = self
                    .0
                    .iter()
                    .find(|(k, v)| {
                        k.ends_with(&format!("/{filename}")) && sha256_hex(v).starts_with(prefix)
                    })
                    .map(|(_, v)| v)
                    .ok_or_else(|| {
                        solstone_core_artifact_download::ArchiveError::Download("offline".into())
                    })?;
                fs::create_dir_all(destination.parent().unwrap())?;
                fs::write(destination, bytes)?;
                progress(bytes.len() as u64, Some(bytes.len() as u64));
                Ok(true)
            }
        }

        fn synthetic_manager(dir: &TempDir) -> Arc<op::HostOcrPackManager> {
            let rec = b"synthetic-te-onnx".to_vec();
            let dict = "అ\nఆ\n".as_bytes().to_vec();
            let notice = b"NOTICE\n".to_vec();
            let license = b"APACHE\n".to_vec();
            let toml = format!(
                r#"
schema_version = 1
[[pack]]
pack_id = "te"
unit = "ocr-ppocrv5-te"
revision = "r1"
enabled = true
language_tags = ["te"]
excluded_language_tags = ["te-Latn"]
upstream_repo = "PaddlePaddle/te_PP-OCRv5_mobile_rec_onnx"
upstream_revision = "f1197c83430241c58c64b0952b3a80366d04eeba"
[pack.recognizer]
filename = "recognizer.onnx"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-te/r1/recognizer.onnx"
[pack.dictionary]
filename = "dictionary.txt"
source_filename = "inference.yml"
source_sha256 = "{}"
size_bytes = {}
sha256 = "{}"
materialized_entries = 2
materialized_final_newline = true
origin_key = "assets/ocr-ppocrv5-te/r1/dictionary.txt"
[pack.notice]
filename = "NOTICE.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-te/r1/NOTICE.txt"
[pack.license]
filename = "Apache-2.0.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-te/r1/Apache-2.0.txt"
"#,
                rec.len(),
                sha256_hex(&rec),
                sha256_hex(&rec),
                dict.len(),
                sha256_hex(&dict),
                notice.len(),
                sha256_hex(&notice),
                license.len(),
                sha256_hex(&license),
            );
            let mut payloads = BTreeMap::new();
            payloads.insert("assets/ocr-ppocrv5-te/r1/recognizer.onnx".into(), rec);
            payloads.insert("assets/ocr-ppocrv5-te/r1/dictionary.txt".into(), dict);
            payloads.insert("assets/ocr-ppocrv5-te/r1/NOTICE.txt".into(), notice);
            payloads.insert("assets/ocr-ppocrv5-te/r1/Apache-2.0.txt".into(), license);
            let paths = op::OcrPackPaths::new(dir.path().join("cache"), dir.path().join("state"));
            Arc::new(
                op::HostOcrPackManager::new(
                    paths,
                    op::OcrPackCatalog::from_toml(&toml).unwrap(),
                    Arc::new(FakeAuth),
                    Arc::new(FakeTransport(payloads)),
                    Arc::new(op::StaticMeteredProvider(
                        op::MeteredConnectionState::Unmetered,
                    )),
                    Arc::new(FakeDisk),
                )
                .with_headroom_bytes(1024),
            )
        }

        fn write_journal_cfg(dir: &Path, body: &str) {
            fs::create_dir_all(dir.join("config")).unwrap();
            fs::write(dir.join("config/journal.json"), body).unwrap();
        }

        #[test]
        fn resolver_honors_default_locales_opt_out_corrupt_config_demand_and_tamper_fallback() {
            let tmp = TempDir::new().unwrap();
            let manager = synthetic_manager(&tmp);
            let journal = tmp.path().join("journal");
            let demands: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
            let record_demand = |_root: &Path, pack_id: &str, lang: &str| {
                demands
                    .lock()
                    .unwrap()
                    .push((pack_id.to_owned(), lang.to_owned()));
            };

            // Resolve against the shipped catalog. The synthetic catalog below only has Telugu.
            let shipped = op::HostOcrPackManager::production(
                manager.paths().clone(),
                Arc::new(op::StaticMeteredProvider(
                    op::MeteredConnectionState::Unmetered,
                )),
            )
            .unwrap();
            // 1. Bundled locales emit zero demand and create zero cache dirs.
            for cfg in [
                r#"{"identity":{"language":"en-US"}}"#,
                r#"{"identity":{"language":"zh-Hans"}}"#,
                r#"{"identity":{"language":"my"},"ocr":{"packs":{"disabled_packs":["burmese"]}}}"#,
            ] {
                write_journal_cfg(&journal, cfg);
                assert!(
                    resolve_regional_ocr_pack_with_manager(&journal, &shipped, record_demand)
                        .is_none()
                );
            }
            assert!(demands.lock().unwrap().is_empty());
            assert!(!shipped.paths().cache_root.exists());

            write_journal_cfg(&journal, r#"{"identity":{"language":"my"}}"#);
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &shipped, record_demand).is_none()
            );
            assert_eq!(
                demands.lock().unwrap().drain(..).collect::<Vec<_>>(),
                vec![("burmese".to_owned(), "my".to_owned())]
            );
            assert!(!shipped.paths().cache_root.exists());

            // 2. Corrupt config/journal.json or malformed ocr.packs falls back cleanly with zero demand.
            write_journal_cfg(&journal, "{not-json");
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            write_journal_cfg(
                &journal,
                r#"{"identity":{"language":"te"},"ocr":{"packs":"bad"}}"#,
            );
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            assert!(demands.lock().unwrap().is_empty());

            // 3. `te` with auto_download=false or disabled_packs emits zero demand.
            write_journal_cfg(
                &journal,
                r#"{"identity":{"language":"te"},"ocr":{"packs":{"auto_download":false,"disabled_packs":[]}}}"#,
            );
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            write_journal_cfg(
                &journal,
                r#"{"identity":{"language":"te"},"ocr":{"packs":{"auto_download":true,"disabled_packs":["te"]}}}"#,
            );
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            assert!(demands.lock().unwrap().is_empty());

            // 4. `te` absent with default auto_download=true emits ocr/pack_demand and falls back.
            write_journal_cfg(&journal, r#"{"identity":{"language":"te"}}"#);
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            assert_eq!(
                *demands.lock().unwrap(),
                vec![("te".to_owned(), "te".to_owned())]
            );

            // 5. After installing `te`, resolver returns regional pack with held lease!
            let scope = op::JournalScope::for_journal_path("inst-1", &journal).unwrap();
            manager.install_or_resume(&scope, "te", false).unwrap();
            let resolved =
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand)
                    .expect("sealed te resolves");
            assert_eq!(resolved.pack_id, "te");
            assert_eq!(resolved.routing_mode, RegionalOcrRoutingMode::WholeScreen);
            assert!(resolved.route_scripts.is_empty());
            let rec_path = resolved.generation_dir.join("recognizer.onnx");
            drop(resolved);

            // 6. Opting out via disabled_packs forces bundled fallback even though pack is on disk!
            write_journal_cfg(
                &journal,
                r#"{"identity":{"language":"te"},"ocr":{"packs":{"auto_download":true,"disabled_packs":["te"]}}}"#,
            );
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );

            // 7. Re-enabling and tampering recognizer.onnx falls back cleanly without crashing OCR,
            //    while LiveHostOcrPackService::probe_settings surfaces `failed`!
            write_journal_cfg(&journal, r#"{"identity":{"language":"te"}}"#);
            let mut bytes = fs::read(&rec_path).unwrap();
            bytes[0] ^= 0xff;
            fs::write(&rec_path, bytes).unwrap();
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            let svc = LiveHostOcrPackService::with_manager(
                journal.clone(),
                "inst-1",
                Arc::clone(&manager),
                false,
            );
            let cfg_map = read_journal_config(&journal).unwrap().config;
            let status = svc.probe_settings(&journal, cfg_map.as_ref());
            assert_eq!(status["state"], "failed");
            assert_eq!(status["reason_code"], "hash_mismatch");
            assert_eq!(status["language_name"], "తెలుగు");
            let health = svc.probe_health(&journal, cfg_map.as_ref());
            assert_eq!(health["language_name"], "తెలుగు");
            // Non-transient integrity fault must NOT return TransientOffline to coordinator!
            assert_eq!(
                svc.reconcile_active_pack_step(),
                OcrPackReconcileStepOutcome::NonTransientHold
            );
        }

        #[test]
        fn multi_journal_reconcile_registers_shared_claim_even_with_auto_download_off() {
            let tmp = TempDir::new().unwrap();
            let manager = synthetic_manager(&tmp);
            let j1 = tmp.path().join("journal-1");
            let j2 = tmp.path().join("journal-2");
            write_journal_cfg(&j1, r#"{"identity":{"language":"te"}}"#);
            write_journal_cfg(
                &j2,
                r#"{"identity":{"language":"te"},"ocr":{"packs":{"auto_download":false}}}"#,
            );

            // Journal 1 installs `te`.
            let svc1 = LiveHostOcrPackService::with_manager(
                j1.clone(),
                "inst-1",
                Arc::clone(&manager),
                false,
            );
            assert_eq!(
                svc1.reconcile_active_pack_step(),
                OcrPackReconcileStepOutcome::IdleOrReady
            );

            // Journal 2 runs reconcile with auto_download=false: registers its shared claim on Ready!
            let svc2 = LiveHostOcrPackService::with_manager(
                j2.clone(),
                "inst-1",
                Arc::clone(&manager),
                false,
            );
            assert_eq!(
                svc2.reconcile_active_pack_step(),
                OcrPackReconcileStepOutcome::IdleOrReady
            );

            // Removing from Journal 1 keeps the shared pack on disk for Journal 2.
            let removed = svc1.remove_pack(&j1, "te").unwrap();
            assert!(removed.removed_claim);
            assert!(removed.shared_with_other_journals);
            assert_eq!(removed.reclaimed_bytes, 0);
            assert!(
                manager.acquire_installed_pack("te").unwrap().is_some(),
                "shared generation must remain intact for journal 2"
            );
        }

        #[test]
        fn line_script_korean_pack_resolves_mode_scripts_demand_opt_out_and_latin_exclusion() {
            let tmp = TempDir::new().unwrap();
            let rec = b"synthetic-ko-onnx".to_vec();
            let dict = "한\n글\n".as_bytes().to_vec();
            let notice = b"KO NOTICE\n".to_vec();
            let license = b"APACHE\n".to_vec();
            let toml = format!(
                r#"
schema_version = 1
[[pack]]
pack_id = "korean"
unit = "ocr-ppocrv5-korean"
revision = "r1"
enabled = true
routing_mode = "line_script"
route_scripts = ["ko_hangul"]
language_tags = ["ko"]
excluded_language_tags = ["ko-Latn"]
upstream_repo = "PaddlePaddle/korean_PP-OCRv5_mobile_rec_onnx"
upstream_revision = "5c6f574b8e2230adf4287b33e736d71b9fabd28e"
[pack.recognizer]
filename = "recognizer.onnx"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-korean/r1/recognizer.onnx"
[pack.dictionary]
filename = "dictionary.txt"
source_filename = "inference.yml"
source_sha256 = "{}"
size_bytes = {}
sha256 = "{}"
materialized_entries = 2
materialized_final_newline = true
origin_key = "assets/ocr-ppocrv5-korean/r1/dictionary.txt"
[pack.notice]
filename = "NOTICE.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-korean/r1/NOTICE.txt"
[pack.license]
filename = "Apache-2.0.txt"
size_bytes = {}
sha256 = "{}"
origin_key = "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt"
"#,
                rec.len(),
                sha256_hex(&rec),
                sha256_hex(&rec),
                dict.len(),
                sha256_hex(&dict),
                notice.len(),
                sha256_hex(&notice),
                license.len(),
                sha256_hex(&license),
            );
            let mut payloads = BTreeMap::new();
            payloads.insert("assets/ocr-ppocrv5-korean/r1/recognizer.onnx".into(), rec);
            payloads.insert("assets/ocr-ppocrv5-korean/r1/dictionary.txt".into(), dict);
            payloads.insert("assets/ocr-ppocrv5-korean/r1/NOTICE.txt".into(), notice);
            payloads.insert(
                "assets/ocr-ppocrv5-korean/r1/Apache-2.0.txt".into(),
                license,
            );
            let paths = op::OcrPackPaths::new(tmp.path().join("cache"), tmp.path().join("state"));
            let manager = Arc::new(
                op::HostOcrPackManager::new(
                    paths.clone(),
                    op::OcrPackCatalog::from_toml(&toml).unwrap(),
                    Arc::new(FakeAuth),
                    Arc::new(FakeTransport(payloads)),
                    Arc::new(op::StaticMeteredProvider(
                        op::MeteredConnectionState::Unmetered,
                    )),
                    Arc::new(FakeDisk),
                )
                .with_headroom_bytes(1024),
            );

            let journal = tmp.path().join("journal-ko");
            let demands: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
            let record_demand = |_root: &Path, pack_id: &str, lang: &str| {
                demands
                    .lock()
                    .unwrap()
                    .push((pack_id.to_owned(), lang.to_owned()));
            };

            // 1. Checked-in shipped catalog emits demand for active `ko` and `ja`, stays quiet when opted out,
            // and a synthetic dormant-`ja` catalog returns None with zero demand and no cache-dir creation.
            let shipped = op::HostOcrPackManager::production(
                paths,
                Arc::new(op::StaticMeteredProvider(
                    op::MeteredConnectionState::Unmetered,
                )),
            )
            .unwrap();
            for cfg in [
                r#"{"identity":{"language":"ko"},"ocr":{"packs":{"disabled_packs":["korean"]}}}"#,
                r#"{"identity":{"language":"ja"},"ocr":{"packs":{"disabled_packs":["japanese"]}}}"#,
            ] {
                write_journal_cfg(&journal, cfg);
                assert!(
                    resolve_regional_ocr_pack_with_manager(&journal, &shipped, record_demand)
                        .is_none()
                );
            }
            assert!(demands.lock().unwrap().is_empty());
            assert!(!shipped.paths().cache_root.exists());

            for (cfg, expected_pack, expected_lang) in [
                (r#"{"identity":{"language":"ko"}}"#, "korean", "ko"),
                (r#"{"identity":{"language":"ja"}}"#, "japanese", "ja"),
            ] {
                write_journal_cfg(&journal, cfg);
                assert!(
                    resolve_regional_ocr_pack_with_manager(&journal, &shipped, record_demand)
                        .is_none()
                );
                assert_eq!(
                    demands.lock().unwrap().drain(..).collect::<Vec<_>>(),
                    vec![(expected_pack.to_owned(), expected_lang.to_owned())]
                );
                assert!(!shipped.paths().cache_root.exists());
            }

            let ja_enabled_block = "pack_id = \"japanese\"\nunit = \"ocr-ppocrv6-japanese\"\nrevision = \"r1\"\nenabled = true";
            let ja_dormant_block = "pack_id = \"japanese\"\nunit = \"ocr-ppocrv6-japanese\"\nrevision = \"r1\"\nenabled = false";
            let dormant_ja_toml = op::PACKS_TOML.replacen(ja_enabled_block, ja_dormant_block, 1);
            assert_ne!(dormant_ja_toml, op::PACKS_TOML);
            let dormant_paths = op::OcrPackPaths::new(
                tmp.path().join("dormant-ja-cache"),
                tmp.path().join("dormant-ja-state"),
            );
            let dormant_mgr = op::HostOcrPackManager::new(
                dormant_paths,
                op::OcrPackCatalog::from_toml(&dormant_ja_toml).unwrap(),
                Arc::new(FakeAuth),
                Arc::new(FakeTransport(BTreeMap::new())),
                Arc::new(op::StaticMeteredProvider(
                    op::MeteredConnectionState::Unmetered,
                )),
                Arc::new(FakeDisk),
            )
            .with_headroom_bytes(1024);
            assert!(matches!(
                dormant_mgr.catalog().resolve_language("ja"),
                op::OcrPackResolution::DormantPack(p) if p.pack_id == "japanese"
            ));
            write_journal_cfg(&journal, r#"{"identity":{"language":"ja"}}"#);
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &dormant_mgr, record_demand)
                    .is_none()
            );
            assert!(demands.lock().unwrap().is_empty());
            assert!(!dormant_mgr.paths().cache_root.exists());

            // 2. Opted out, auto_download=false, and ko-Latn emit zero demand.
            for cfg in [
                r#"{"identity":{"language":"ko"},"ocr":{"packs":{"disabled_packs":["korean"]}}}"#,
                r#"{"identity":{"language":"ko"},"ocr":{"packs":{"auto_download":false}}}"#,
                r#"{"identity":{"language":"ko-Latn"}}"#,
            ] {
                write_journal_cfg(&journal, cfg);
                assert!(
                    resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand)
                        .is_none()
                );
            }
            assert!(demands.lock().unwrap().is_empty());

            // 3. Absent active korean pack with auto_download=true emits demand ("korean", "ko").
            write_journal_cfg(&journal, r#"{"identity":{"language":"ko"}}"#);
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            assert_eq!(
                demands.lock().unwrap().drain(..).collect::<Vec<_>>(),
                vec![("korean".to_owned(), "ko".to_owned())]
            );

            // 4. Installed active korean pack resolves with LineScript + ["ko_hangul"].
            let scope = op::JournalScope::for_journal_path("inst-ko", &journal).unwrap();
            manager.install_or_resume(&scope, "korean", false).unwrap();
            let resolved =
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand)
                    .expect("installed korean resolves");
            assert_eq!(resolved.pack_id, "korean");
            assert_eq!(resolved.routing_mode, RegionalOcrRoutingMode::LineScript);
            assert_eq!(resolved.route_scripts, vec!["ko_hangul".to_owned()]);
            let rec_path = resolved.generation_dir.join("recognizer.onnx");
            drop(resolved);

            // 5. Tampered korean pack falls back cleanly with zero demand.
            let mut bytes = fs::read(&rec_path).unwrap();
            bytes[0] ^= 0xff;
            fs::write(&rec_path, bytes).unwrap();
            assert!(
                resolve_regional_ocr_pack_with_manager(&journal, &manager, record_demand).is_none()
            );
            assert!(demands.lock().unwrap().is_empty());
        }
    }
}
