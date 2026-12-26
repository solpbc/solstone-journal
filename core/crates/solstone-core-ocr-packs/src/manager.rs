// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Account-scoped regional OCR pack manager: resumable verified downloads from
//! the pinned asset origin, RAII generation use leases, metered-network hold,
//! disk-space guard, offline attribution reads, cancellation, safe removal,
//! and startup reconciliation.
//!
//! ## Lock ordering (acyclic)
//!
//! 1. `install.lock` (serializes installs, GC, and partial reclaim)
//! 2. `state.json.lock` (short-lived atomic mutations of `state.json` ONLY)
//! 3. `hold_use` / `hold_write` (generation directory locks)
//!
//! `state.json.lock` is NEVER held across `install.lock`, `hold_use`/`hold_write`,
//! network I/O, or full SHA-256 verification.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sha2::{Digest, Sha256};
use solstone_core_artifact_download::generation::{Generation, hold_use, hold_write};
use solstone_core_artifact_download::{
    ArchiveError, download_runtime_fetch_cancellable, retained_prefix_bytes,
};
use solstone_core_assets::{
    FetchMintError, RuntimeFetchHandle, RuntimeFetchQuery, mint_runtime_fetch,
};
use solstone_core_journal_config::ocr_packs::JournalOcrPackPolicy;
use solstone_core_journal_io::disk_space::{available_disk_bytes, same_filesystem_volume};
use solstone_core_journal_io::{LockError, LockOptions, hold_lock, lock_is_held};
use thiserror::Error;

use crate::catalog::{
    OcrPackCatalog, OcrPackDescriptor, OcrPackMember, embedded_apache_license_bytes,
    embedded_notice_bytes,
};
use crate::paths::OcrPackPaths;
use crate::store::{
    FailureKind, FailureRecord, JobPhase, JobRecord, StoreError, read_job_read_only,
    read_state_read_only, remove_job, update_state, write_job,
};
use crate::types::{
    CancelPackOutcome, GenerationUseLease, InstalledOcrPack, JournalScope, MeteredConnectionState,
    NoticeSource, OcrPackNoticeDocument, OcrPackSnapshot, OcrPackState, ReconcileReport,
    RemovePackReport, format_operation_id,
};

/// Conservative safety headroom beyond staged + destination pack bytes (16 MiB).
pub const DEFAULT_OCR_HEADROOM_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum OcrPackError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("unknown or dormant OCR pack {pack_id:?}")]
    UnknownOrDormantPack { pack_id: String },
    #[error("OCR pack fetch is not admitted on this target: {0}")]
    MintRefused(FetchMintError),
    #[error("minted fetch handle pin mismatch for {origin_key}")]
    MintPinMismatch { origin_key: String },
    #[error("OCR pack is opted out by journal policy")]
    OptedOut,
    #[error("metered network blocks automatic download without one-shot override")]
    MeteredHold,
    #[error("insufficient disk space: requires {required} bytes, {available:?} available")]
    LowDisk {
        required: u64,
        available: Option<u64>,
    },
    #[error("another OCR pack operation holds the install lock: {0}")]
    Busy(String),
    #[error("OCR pack download cancelled")]
    Cancelled,
    #[error("OCR pack integrity failure: {0}")]
    Integrity(String),
    #[error("corrupt or tampered sealed OCR pack generation for {pack_id}: {detail}")]
    CorruptGeneration { pack_id: String, detail: String },
    #[error("download failed for {filename}: {detail}")]
    Download { filename: String, detail: String },
    #[error("OCR pack I/O error: {0}")]
    Io(#[from] io::Error),
}

impl OcrPackError {
    #[must_use]
    pub fn reason_code(&self) -> &'static str {
        match self {
            Self::Store(StoreError::UnsupportedFutureSchema(_)) => "unsupported_schema",
            Self::Store(StoreError::CorruptState { .. }) => "corrupt_state",
            Self::Store(_) => "state_io_error",
            Self::UnknownOrDormantPack { .. } => "unknown_pack",
            Self::MintRefused(_) => "target_unsupported",
            Self::MintPinMismatch { .. } => "mint_pin_mismatch",
            Self::OptedOut => "journal_opted_out",
            Self::MeteredHold => "metered_hold",
            Self::LowDisk { .. } => "low_disk",
            Self::Busy(_) => "busy",
            Self::Cancelled => "cancelled",
            Self::Integrity(_) | Self::CorruptGeneration { .. } => "hash_mismatch",
            Self::Download { .. } => "download_failed",
            Self::Io(_) => "io_error",
        }
    }
}

/// Authority that mints pinned `RuntimeFetchHandle`s for OCR pack members.
pub trait FetchAuthority: Send + Sync {
    fn mint_member(
        &self,
        unit: &str,
        member: &OcrPackMember,
    ) -> Result<RuntimeFetchHandle, OcrPackError>;
}

/// Default production authority backed strictly by `solstone_core_assets::mint_runtime_fetch`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProductionFetchAuthority;

impl FetchAuthority for ProductionFetchAuthority {
    fn mint_member(
        &self,
        unit: &str,
        member: &OcrPackMember,
    ) -> Result<RuntimeFetchHandle, OcrPackError> {
        let handle = mint_runtime_fetch(&RuntimeFetchQuery {
            origin_key: Some(&member.origin_key),
            ..RuntimeFetchQuery::default()
        })
        .map_err(OcrPackError::MintRefused)?;
        if handle.unit() != unit
            || handle.origin_key() != member.origin_key
            || handle.sha256() != member.sha256
            || handle.size_bytes() != member.size_bytes
        {
            return Err(OcrPackError::MintPinMismatch {
                origin_key: member.origin_key.clone(),
            });
        }
        Ok(handle)
    }
}

/// Test-only fetch authority minting handles via `solstone_core_assets::runtime_fetch_handle_fixture`.
#[cfg(feature = "runtime-fetch-test")]
#[derive(Clone, Debug, Default)]
pub struct FixtureFetchAuthority;

#[cfg(feature = "runtime-fetch-test")]
impl FetchAuthority for FixtureFetchAuthority {
    fn mint_member(
        &self,
        unit: &str,
        member: &OcrPackMember,
    ) -> Result<RuntimeFetchHandle, OcrPackError> {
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

/// Production transport fetching strictly from the pinned asset origin.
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

/// Test-only loopback transport bound to a local HTTP fixture server.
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

/// Injectable metered-network detector.
pub trait MeteredProvider: Send + Sync {
    fn state(&self) -> MeteredConnectionState;
}

/// Static metered-network provider for deterministic testing and fallback wiring.
#[derive(Clone, Copy, Debug, Default)]
pub struct StaticMeteredProvider(pub MeteredConnectionState);

impl MeteredProvider for StaticMeteredProvider {
    fn state(&self) -> MeteredConnectionState {
        self.0
    }
}

/// Injectable filesystem capacity and volume check.
pub trait DiskSpaceProvider: Send + Sync {
    fn available_bytes(&self, path: &Path) -> io::Result<u64>;
    fn same_volume(&self, a: &Path, b: &Path) -> io::Result<bool>;
}

/// Production disk-space provider backed by `solstone-core-journal-io::disk_space`.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsDiskSpaceProvider;

impl DiskSpaceProvider for OsDiskSpaceProvider {
    fn available_bytes(&self, path: &Path) -> io::Result<u64> {
        let anchor = existing_ancestor(path).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("no existing ancestor for {}", path.display()),
            )
        })?;
        available_disk_bytes(anchor)
    }

    fn same_volume(&self, a: &Path, b: &Path) -> io::Result<bool> {
        let Some(aa) = existing_ancestor(a) else {
            return Ok(false);
        };
        let Some(bb) = existing_ancestor(b) else {
            return Ok(false);
        };
        same_filesystem_volume(aa, bb)
    }
}

fn existing_ancestor(path: &Path) -> Option<&Path> {
    let mut current = Some(path);
    while let Some(candidate) = current {
        if candidate.is_dir() {
            return Some(candidate);
        }
        current = candidate.parent();
    }
    None
}

/// Account-scoped host manager for on-demand regional OCR packs.
pub struct HostOcrPackManager {
    paths: OcrPackPaths,
    catalog: OcrPackCatalog,
    authority: Arc<dyn FetchAuthority>,
    transport: Arc<dyn FetchTransport>,
    metered: Arc<dyn MeteredProvider>,
    disk: Arc<dyn DiskSpaceProvider>,
    headroom_bytes: u64,
    active_cancels: Mutex<BTreeMap<String, Arc<AtomicBool>>>,
}

impl HostOcrPackManager {
    /// Construct a production manager using the pinned asset origin and OS providers.
    pub fn production(
        paths: OcrPackPaths,
        metered: Arc<dyn MeteredProvider>,
    ) -> Result<Self, crate::CatalogError> {
        Ok(Self::new(
            paths,
            OcrPackCatalog::load()?,
            Arc::new(ProductionFetchAuthority),
            Arc::new(ProductionFetchTransport),
            metered,
            Arc::new(OsDiskSpaceProvider),
        ))
    }

    /// Construct a manager with explicit injectable dependencies.
    #[must_use]
    pub fn new(
        paths: OcrPackPaths,
        catalog: OcrPackCatalog,
        authority: Arc<dyn FetchAuthority>,
        transport: Arc<dyn FetchTransport>,
        metered: Arc<dyn MeteredProvider>,
        disk: Arc<dyn DiskSpaceProvider>,
    ) -> Self {
        Self {
            paths,
            catalog,
            authority,
            transport,
            metered,
            disk,
            headroom_bytes: DEFAULT_OCR_HEADROOM_BYTES,
            active_cancels: Mutex::new(BTreeMap::new()),
        }
    }

    #[must_use]
    pub fn with_headroom_bytes(mut self, headroom_bytes: u64) -> Self {
        self.headroom_bytes = headroom_bytes;
        self
    }

    #[must_use]
    pub fn paths(&self) -> &OcrPackPaths {
        &self.paths
    }

    #[must_use]
    pub fn catalog(&self) -> &OcrPackCatalog {
        &self.catalog
    }

    /// Strictly read-only acquisition of a sealed, verified regional OCR pack with a
    /// held shared OS `hold_use` lease.
    ///
    /// - When the pack generation directory is absent on disk, returns `Ok(None)` with
    ///   zero directory/file creation and zero network I/O.
    /// - When `state.json` is corrupt or `schema_version > 1`, fails closed with `Err(Store)`.
    /// - Acquires `hold_use(&gen_dir)` BEFORE `Generation::is_sealed(&gen_dir)` to close
    ///   the TOCTOU race with concurrent removal/retirement.
    /// - When a sealed generation was tampered with (including same-size byte flips),
    ///   returns `Err(OcrPackError::CorruptGeneration)` rather than silently returning `Ok(None)`.
    pub fn acquire_installed_pack(
        &self,
        pack_id: &str,
    ) -> Result<Option<InstalledOcrPack>, OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        let state = read_state_read_only(&self.paths)?;
        let generation = pack.to_artifact_generation()?;
        let gen_key = generation.key();
        let gen_dir = generation.directory(&self.paths.generations_root());

        if !gen_dir.is_dir() {
            if let Some(rec) = state.packs.get(pack_id)
                && rec
                    .last_failure
                    .as_ref()
                    .is_some_and(|f| f.kind == FailureKind::Integrity)
            {
                return Err(OcrPackError::CorruptGeneration {
                    pack_id: pack_id.to_owned(),
                    detail: "recorded integrity failure; retry required".into(),
                });
            }
            return Ok(None);
        }

        let lock = hold_use(&gen_dir)?;
        if generation.is_sealed(&gen_dir) {
            return Ok(Some(InstalledOcrPack {
                pack_id: pack.pack_id.clone(),
                generation_dir: gen_dir.clone(),
                recognizer_sha256: pack.recognizer.sha256.clone(),
                dictionary_sha256: pack.dictionary.sha256.clone(),
                routing_mode: pack.routing_mode,
                route_scripts: pack.route_scripts.clone(),
                lease: GenerationUseLease::new(gen_dir, lock),
            }));
        }

        let claimed_sealed = gen_dir.join(".generation.json").exists()
            || state
                .packs
                .get(pack_id)
                .and_then(|rec| rec.active_generation_key.as_deref())
                == Some(gen_key.as_str());
        if claimed_sealed {
            return Err(OcrPackError::CorruptGeneration {
                pack_id: pack_id.to_owned(),
                detail: "sealed generation failed digest or inventory verification".into(),
            });
        }
        Ok(None)
    }

    /// Strictly read-only status projection for Convey Settings & Health.
    ///
    /// Never creates directories, lock files, or network connections.
    pub fn probe(
        &self,
        scope: &JournalScope,
        pack_id: &str,
        policy: &JournalOcrPackPolicy,
    ) -> Result<OcrPackSnapshot, OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        let total_bytes = pack.total_bytes();
        let metered_connection = self.metered.state();

        let state_file = match read_state_read_only(&self.paths) {
            Ok(state) => state,
            Err(err) => {
                let reason_code = match &err {
                    StoreError::UnsupportedFutureSchema(_) => "unsupported_schema",
                    StoreError::CorruptState { .. } => "corrupt_state",
                    _ => "state_io_error",
                };
                return Ok(OcrPackSnapshot {
                    pack_id: pack.pack_id.clone(),
                    unit: pack.unit.clone(),
                    revision: pack.revision.clone(),
                    state: OcrPackState::Unavailable,
                    operation_id: None,
                    downloaded_bytes: 0,
                    total_bytes,
                    resumable_bytes: 0,
                    disk_used_bytes: 0,
                    required_bytes: None,
                    available_bytes: None,
                    claimed_by_journal: false,
                    shared_with_other_journals: false,
                    reclaimable_bytes: 0,
                    journal_binding_id: scope.journal_binding_id.clone(),
                    metered_connection,
                    notices_available: embedded_notice_bytes(&pack.pack_id, &pack.revision)
                        .is_some(),
                    reason_code: Some(reason_code.to_owned()),
                });
            }
        };

        let record = state_file.packs.get(pack_id);
        let claimed_by_journal = record.is_some_and(|rec| rec.claims.contains(scope));
        let shared_with_other_journals =
            record.is_some_and(|rec| rec.claims.iter().any(|claim| claim != scope));
        let generation = pack.to_artifact_generation()?;
        let gen_key = generation.key();
        let gen_dir = generation.directory(&self.paths.generations_root());
        let resumable_bytes = self.retained_resumable_bytes(pack);

        // Check active in-flight job paired with install.lock liveness.
        let install_live = lock_is_held(self.paths.install_lock_target()).unwrap_or(false);
        // Portable opt-out takes precedence over absent, shared, or another journal's in-flight transfer.
        if policy.is_disabled(pack_id) {
            return Ok(OcrPackSnapshot {
                pack_id: pack.pack_id.clone(),
                unit: pack.unit.clone(),
                revision: pack.revision.clone(),
                state: OcrPackState::Removed,
                operation_id: None,
                downloaded_bytes: 0,
                total_bytes,
                resumable_bytes,
                disk_used_bytes: 0,
                required_bytes: None,
                available_bytes: None,
                claimed_by_journal,
                shared_with_other_journals,
                reclaimable_bytes: 0,
                journal_binding_id: scope.journal_binding_id.clone(),
                metered_connection,
                notices_available: true,
                reason_code: None,
            });
        }

        let active_job = if install_live {
            read_job_read_only(&self.paths).filter(|job| job.pack_id == pack_id)
        } else {
            None
        };

        if let Some(job) = active_job {
            let state = match job.phase {
                JobPhase::Downloading => OcrPackState::Downloading,
                JobPhase::Verifying => OcrPackState::Verifying,
            };
            return Ok(OcrPackSnapshot {
                pack_id: pack.pack_id.clone(),
                unit: pack.unit.clone(),
                revision: pack.revision.clone(),
                state,
                operation_id: Some(job.operation_id),
                downloaded_bytes: job.downloaded_bytes.max(resumable_bytes).min(total_bytes),
                total_bytes,
                resumable_bytes,
                disk_used_bytes: 0,
                required_bytes: None,
                available_bytes: None,
                claimed_by_journal,
                shared_with_other_journals,
                reclaimable_bytes: 0,
                journal_binding_id: scope.journal_binding_id.clone(),
                metered_connection,
                notices_available: true,
                reason_code: None,
            });
        }

        // Check sealed generation on disk (100% read-only).
        if gen_dir.is_dir() {
            if generation.is_sealed(&gen_dir) {
                let reclaimable_bytes = if shared_with_other_journals {
                    0
                } else {
                    total_bytes
                };
                return Ok(OcrPackSnapshot {
                    pack_id: pack.pack_id.clone(),
                    unit: pack.unit.clone(),
                    revision: pack.revision.clone(),
                    state: OcrPackState::Ready,
                    operation_id: None,
                    downloaded_bytes: total_bytes,
                    total_bytes,
                    resumable_bytes: 0,
                    disk_used_bytes: total_bytes,
                    required_bytes: None,
                    available_bytes: None,
                    claimed_by_journal,
                    shared_with_other_journals,
                    reclaimable_bytes,
                    journal_binding_id: scope.journal_binding_id.clone(),
                    metered_connection,
                    notices_available: true,
                    reason_code: None,
                });
            }

            let claimed_sealed = gen_dir.join(".generation.json").exists()
                || record.and_then(|rec| rec.active_generation_key.as_deref())
                    == Some(gen_key.as_str());
            if claimed_sealed {
                return Ok(OcrPackSnapshot {
                    pack_id: pack.pack_id.clone(),
                    unit: pack.unit.clone(),
                    revision: pack.revision.clone(),
                    state: OcrPackState::Failed,
                    operation_id: None,
                    downloaded_bytes: 0,
                    total_bytes,
                    resumable_bytes,
                    disk_used_bytes: 0,
                    required_bytes: None,
                    available_bytes: None,
                    claimed_by_journal,
                    shared_with_other_journals,
                    reclaimable_bytes: 0,
                    journal_binding_id: scope.journal_binding_id.clone(),
                    metered_connection,
                    notices_available: true,
                    reason_code: Some("hash_mismatch".to_owned()),
                });
            }
        }

        // Surface durable recorded failures distinctly, except a stale MeteredHold once the
        // host is no longer on a metered connection (so unmetered recovery is never pinned).
        if let Some(failure) = record.and_then(|rec| rec.last_failure.as_ref())
            && !(failure.kind == FailureKind::MeteredHold
                && metered_connection != MeteredConnectionState::Metered)
        {
            let (state, required_bytes, available_bytes) = match failure.kind {
                FailureKind::MeteredHold => (OcrPackState::WaitingMetered, None, None),
                FailureKind::Offline => (OcrPackState::Offline, None, None),
                FailureKind::LowDisk => (
                    OcrPackState::LowDisk,
                    failure.required_bytes,
                    failure.available_bytes,
                ),
                FailureKind::Integrity => (OcrPackState::Failed, None, None),
            };
            return Ok(OcrPackSnapshot {
                pack_id: pack.pack_id.clone(),
                unit: pack.unit.clone(),
                revision: pack.revision.clone(),
                state,
                operation_id: None,
                downloaded_bytes: resumable_bytes,
                total_bytes,
                resumable_bytes,
                disk_used_bytes: 0,
                required_bytes,
                available_bytes,
                claimed_by_journal,
                shared_with_other_journals,
                reclaimable_bytes: 0,
                journal_binding_id: scope.journal_binding_id.clone(),
                metered_connection,
                notices_available: true,
                reason_code: Some(failure.reason_code.clone()),
            });
        }

        // Live metered hold if automatic download would be paused right now.
        if policy.auto_download && metered_connection == MeteredConnectionState::Metered {
            return Ok(OcrPackSnapshot {
                pack_id: pack.pack_id.clone(),
                unit: pack.unit.clone(),
                revision: pack.revision.clone(),
                state: OcrPackState::WaitingMetered,
                operation_id: None,
                downloaded_bytes: resumable_bytes,
                total_bytes,
                resumable_bytes,
                disk_used_bytes: 0,
                required_bytes: None,
                available_bytes: None,
                claimed_by_journal,
                shared_with_other_journals,
                reclaimable_bytes: 0,
                journal_binding_id: scope.journal_binding_id.clone(),
                metered_connection,
                notices_available: true,
                reason_code: Some("metered_hold".to_owned()),
            });
        }

        Ok(OcrPackSnapshot {
            pack_id: pack.pack_id.clone(),
            unit: pack.unit.clone(),
            revision: pack.revision.clone(),
            state: OcrPackState::NotInstalled,
            operation_id: None,
            downloaded_bytes: resumable_bytes,
            total_bytes,
            resumable_bytes,
            disk_used_bytes: 0,
            required_bytes: None,
            available_bytes: None,
            claimed_by_journal,
            shared_with_other_journals,
            reclaimable_bytes: 0,
            journal_binding_id: scope.journal_binding_id.clone(),
            metered_connection,
            notices_available: true,
            reason_code: None,
        })
    }

    /// Zero-network claim registration for a journal sharing an already-sealed or
    /// currently-transferring pack on this OS account. Serializes against `remove_pack`
    /// and `reconcile_startup` via `install.lock` so a sealed generation can never be
    /// retired concurrently with a claim.
    pub fn ensure_claim(&self, scope: &JournalScope, pack_id: &str) -> Result<bool, OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        // Fail closed on corrupt/future state.json BEFORE creating any lock or directory.
        let _ = read_state_read_only(&self.paths)?;
        let generation = pack.to_artifact_generation()?;
        let gen_key = generation.key();
        let gen_dir = generation.directory(&self.paths.generations_root());
        match self.try_acquire_install_lock() {
            Ok(_install_lock) => {
                if !(gen_dir.is_dir() && generation.is_sealed(&gen_dir)) {
                    return Ok(false);
                }
                update_state(&self.paths, |state| {
                    let rec = state.packs.entry(pack.pack_id.clone()).or_default();
                    rec.active_generation_key = Some(gen_key.clone());
                    let inserted = rec.claims.insert(scope.clone());
                    rec.deferred_gc_keys.remove(&gen_key);
                    rec.last_cancel_operation_id = None;
                    Ok(inserted)
                })
                .map_err(Into::into)
            }
            Err(OcrPackError::Busy(_)) => {
                // `install.lock` is held: inside `state.json.lock`, re-verify that an active
                // transfer for THIS exact pack and operation_id is live (never a stale job
                // or concurrent retirement/GC) before recording a shared claim.
                update_state(&self.paths, |state| {
                    let Some(job) = read_job_read_only(&self.paths) else {
                        return Ok(false);
                    };
                    if job.pack_id != pack.pack_id {
                        return Ok(false);
                    }
                    let Some(rec) = state.packs.get_mut(&pack.pack_id) else {
                        return Ok(false);
                    };
                    if rec.active_operation_id.as_deref() != Some(job.operation_id.as_str()) {
                        return Ok(false);
                    }
                    let inserted = rec.claims.insert(scope.clone());
                    rec.deferred_gc_keys.remove(&gen_key);
                    rec.last_cancel_operation_id = None;
                    Ok(inserted)
                })
                .map_err(Into::into)
            }
            Err(err) => Err(err),
        }
    }

    /// Synchronous pre-flight metered and disk-headroom check before spawning an async transfer.
    pub fn preflight_install_check(
        &self,
        pack_id: &str,
        allow_metered: bool,
    ) -> Result<(), OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        let _ = read_state_read_only(&self.paths)?;
        let generation = pack.to_artifact_generation()?;
        let gen_dir = generation.directory(&self.paths.generations_root());
        if gen_dir.is_dir() && generation.is_sealed(&gen_dir) {
            return Ok(());
        }
        if !allow_metered && self.metered.state() == MeteredConnectionState::Metered {
            return Err(OcrPackError::MeteredHold);
        }
        let required_bytes = self.required_install_bytes(pack);
        let available_bytes = self.disk.available_bytes(&self.paths.cache_root).ok();
        let enough_space = available_bytes.is_some_and(|avail| avail >= required_bytes);
        if !enough_space {
            let _ = self.record_failure(
                &pack.pack_id,
                FailureRecord {
                    kind: FailureKind::LowDisk,
                    reason_code: "low_disk".into(),
                    required_bytes: Some(required_bytes),
                    available_bytes,
                },
            );
            return Err(OcrPackError::LowDisk {
                required: required_bytes,
                available: available_bytes,
            });
        }
        Ok(())
    }

    /// Download, verify, and seal an active regional OCR pack from the pinned asset origin
    /// (resuming any verified `.part` files), then register this journal's claim.
    ///
    /// Respects metered holds unless `allow_metered` is `true` (one-shot override that expires
    /// on completion, failure, cancellation, or crash recovery).
    pub fn install_or_resume(
        &self,
        scope: &JournalScope,
        pack_id: &str,
        allow_metered: bool,
    ) -> Result<OcrPackSnapshot, OcrPackError> {
        self.install_or_resume_with_job_signal(scope, pack_id, allow_metered, None)
    }

    /// Like [`Self::install_or_resume`], invoking `on_job_started` immediately after `job.json`
    /// and `active_operation_id` are published on disk so callers never rely on blind sleeps.
    pub fn install_or_resume_with_job_signal(
        &self,
        scope: &JournalScope,
        pack_id: &str,
        allow_metered: bool,
        on_job_started: Option<&dyn Fn()>,
    ) -> Result<OcrPackSnapshot, OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        // Fail closed on corrupt/future state.json BEFORE creating any directories or locks.
        let _ = read_state_read_only(&self.paths)?;

        let generation = pack.to_artifact_generation()?;
        let gen_key = generation.key();
        let gen_dir = generation.directory(&self.paths.generations_root());

        fs::create_dir_all(&self.paths.cache_root)?;
        let _install_lock = self.try_acquire_install_lock()?;

        // Fast-path: if already sealed and valid on disk, simply claim for this journal.
        if gen_dir.is_dir() && generation.is_sealed(&gen_dir) {
            update_state(&self.paths, |state| {
                let rec = state.packs.entry(pack.pack_id.clone()).or_default();
                rec.active_generation_key = Some(gen_key.clone());
                rec.claims.insert(scope.clone());
                rec.active_operation_id = None;
                rec.last_cancel_operation_id = None;
                rec.one_shot_metered_override = false;
                rec.last_failure = None;
                rec.deferred_gc_keys.remove(&gen_key);
                Ok(())
            })?;
            if let Some(signal) = on_job_started {
                signal();
            }
            return self.probe(scope, pack_id, &JournalOcrPackPolicy::default());
        }

        // Metered check before allocating or transferring.
        if !allow_metered && self.metered.state() == MeteredConnectionState::Metered {
            self.record_failure(
                pack_id,
                FailureRecord {
                    kind: FailureKind::MeteredHold,
                    reason_code: "metered_hold".into(),
                    required_bytes: None,
                    available_bytes: None,
                },
            )?;
            return Err(OcrPackError::MeteredHold);
        }

        // Disk-space check before transferring (fails closed if available_bytes errors).
        let required_bytes = self.required_install_bytes(pack);
        let available_bytes = self.disk.available_bytes(&self.paths.cache_root).ok();
        let enough_space = available_bytes.is_some_and(|avail| avail >= required_bytes);
        if !enough_space {
            self.record_failure(
                pack_id,
                FailureRecord {
                    kind: FailureKind::LowDisk,
                    reason_code: "low_disk".into(),
                    required_bytes: Some(required_bytes),
                    available_bytes,
                },
            )?;
            return Err(OcrPackError::LowDisk {
                required: required_bytes,
                available: available_bytes,
            });
        }

        // Mint pinned RuntimeFetchHandles for all 4 members upfront (fails closed on dark targets).
        let mut handles = Vec::with_capacity(4);
        for member in pack.members() {
            let handle = self.authority.mint_member(&pack.unit, member)?;
            handles.push((member, handle));
        }

        // Record active operation epoch & claim in state.json (short lock, released immediately).
        let operation_id = update_state(&self.paths, |state| {
            let rec = state.packs.entry(pack.pack_id.clone()).or_default();
            rec.operation_epoch = rec.operation_epoch.saturating_add(1).max(1);
            let op_id = format_operation_id(rec.operation_epoch);
            rec.active_operation_id = Some(op_id.clone());
            rec.last_cancel_operation_id = None;
            rec.one_shot_metered_override = allow_metered;
            rec.claims.insert(scope.clone());
            rec.last_failure = None;
            Ok(op_id)
        })?;

        let cancel_flag = Arc::new(AtomicBool::new(false));
        {
            let mut cancels = self
                .active_cancels
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            cancels.insert(pack.pack_id.clone(), Arc::clone(&cancel_flag));
        }

        let result = self.execute_transfer_and_seal(
            scope,
            pack,
            &generation,
            &gen_key,
            &gen_dir,
            &handles,
            &operation_id,
            allow_metered,
            &cancel_flag,
            on_job_started,
        );

        // Always clear in-memory cancel registration, advisory job.json, active_operation_id,
        // and one-shot metered override on exit (success, error, or cancellation).
        {
            let mut cancels = self
                .active_cancels
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            cancels.remove(&pack.pack_id);
        }
        remove_job(&self.paths);
        let _ = update_state(&self.paths, |state| {
            if let Some(rec) = state.packs.get_mut(&pack.pack_id) {
                rec.active_operation_id = None;
                rec.one_shot_metered_override = false;
            }
            Ok(())
        });

        result?;
        self.probe(scope, pack_id, &JournalOcrPackPolicy::default())
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_transfer_and_seal(
        &self,
        _scope: &JournalScope,
        pack: &OcrPackDescriptor,
        generation: &Generation,
        gen_key: &str,
        gen_dir: &Path,
        handles: &[(&OcrPackMember, RuntimeFetchHandle)],
        operation_id: &str,
        allow_metered: bool,
        cancel_flag: &Arc<AtomicBool>,
        on_job_started: Option<&dyn Fn()>,
    ) -> Result<(), OcrPackError> {
        let total_bytes = pack.total_bytes();
        let mut completed_prefix_bytes = 0_u64;
        let mut staged_sources = Vec::with_capacity(handles.len());

        let _ = write_job(
            &self.paths,
            &JobRecord {
                pack_id: pack.pack_id.clone(),
                operation_id: operation_id.to_owned(),
                phase: JobPhase::Downloading,
                downloaded_bytes: self.retained_resumable_bytes(pack),
                total_bytes,
            },
        );
        if let Some(signal) = on_job_started {
            signal();
        }

        let metered_tripped = Arc::new(AtomicBool::new(false));
        for (member, handle) in handles {
            let dest = self
                .paths
                .fetch_member_destination(&member.sha256, &member.filename);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }

            let metered_ref = Arc::clone(&self.metered);
            let metered_tripped_ref = Arc::clone(&metered_tripped);
            let cancel_ref = Arc::clone(cancel_flag);
            let check_cancel = move || -> bool {
                if cancel_ref.load(Ordering::Acquire) {
                    return true;
                }
                if !allow_metered && metered_ref.state() == MeteredConnectionState::Metered {
                    metered_tripped_ref.store(true, Ordering::Release);
                    return true;
                }
                false
            };

            let paths = &self.paths;
            let pack_id = &pack.pack_id;
            let base_bytes = completed_prefix_bytes;
            let mut progress = |received: u64, _total: Option<u64>| {
                let _ = write_job(
                    paths,
                    &JobRecord {
                        pack_id: pack_id.clone(),
                        operation_id: operation_id.to_owned(),
                        phase: JobPhase::Downloading,
                        downloaded_bytes: base_bytes.saturating_add(received).min(total_bytes),
                        total_bytes,
                    },
                );
            };

            match self
                .transport
                .download_cancellable(handle, &dest, &mut progress, &check_cancel)
            {
                Ok(_) => {
                    completed_prefix_bytes =
                        completed_prefix_bytes.saturating_add(member.size_bytes);
                    staged_sources.push((*member, dest));
                }
                Err(err) => {
                    if metered_tripped.load(Ordering::Acquire) {
                        self.record_failure(
                            &pack.pack_id,
                            FailureRecord {
                                kind: FailureKind::MeteredHold,
                                reason_code: "metered_hold".into(),
                                required_bytes: None,
                                available_bytes: None,
                            },
                        )?;
                        return Err(OcrPackError::MeteredHold);
                    }
                    if cancel_flag.load(Ordering::Acquire) || is_interrupted_archive_error(&err) {
                        return Err(OcrPackError::Cancelled);
                    }
                    let is_integrity = matches!(
                        err,
                        ArchiveError::DigestMismatch { .. }
                            | ArchiveError::SizeMismatch { .. }
                            | ArchiveError::PathEscape(_)
                    );
                    if is_integrity {
                        self.record_failure(
                            &pack.pack_id,
                            FailureRecord {
                                kind: FailureKind::Integrity,
                                reason_code: "hash_mismatch".into(),
                                required_bytes: None,
                                available_bytes: None,
                            },
                        )?;
                        return Err(OcrPackError::Integrity(err.to_string()));
                    }
                    self.record_failure(
                        &pack.pack_id,
                        FailureRecord {
                            kind: FailureKind::Offline,
                            reason_code: "download_failed".into(),
                            required_bytes: None,
                            available_bytes: None,
                        },
                    )?;
                    return Err(OcrPackError::Download {
                        filename: member.filename.clone(),
                        detail: err.to_string(),
                    });
                }
            }
        }

        // Transition to verifying phase and assemble the immutable generation directory.
        let _ = write_job(
            &self.paths,
            &JobRecord {
                pack_id: pack.pack_id.clone(),
                operation_id: operation_id.to_owned(),
                phase: JobPhase::Verifying,
                downloaded_bytes: total_bytes,
                total_bytes,
            },
        );

        fs::create_dir_all(self.paths.generations_root())?;
        // Hold exclusive hold_write across the ENTIRE cleanup, creation, member staging,
        // and seal window so concurrent readers (read_pack_notices / acquire_installed_pack)
        // never observe a half-populated generation directory.
        let _write_lock = hold_write(gen_dir)
            .map_err(|err| OcrPackError::Busy(format!("generation in use during seal: {err}")))?;
        if gen_dir.exists() {
            remove_plain_generation_dir(gen_dir)?;
        }
        fs::create_dir_all(gen_dir)?;

        for (member, source_path) in &staged_sources {
            let target = gen_dir.join(&member.filename);
            if target.exists() {
                let _ = fs::remove_file(&target);
            }
            // Prefer hard-link / atomic rename on same volume, fallback to copy across volumes.
            if fs::hard_link(source_path, &target).is_err() {
                fs::copy(source_path, &target)?;
            }
        }

        let seal_result = generation.seal(gen_dir);
        // Drop level-3 `hold_write` BEFORE acquiring level-2 `state.json.lock` via
        // `record_failure` so lock ordering stays strictly acyclic (1 -> 2 -> 3).
        drop(_write_lock);
        if let Err(err) = seal_result {
            let _ = self.record_failure(
                &pack.pack_id,
                FailureRecord {
                    kind: FailureKind::Integrity,
                    reason_code: "hash_mismatch".into(),
                    required_bytes: None,
                    available_bytes: None,
                },
            );
            return Err(OcrPackError::Integrity(format!(
                "seal {}: {err}",
                pack.pack_id
            )));
        }

        // Clean up staged fetch copies once sealed into the immutable generation.
        for (_, source_path) in &staged_sources {
            let _ = fs::remove_file(source_path);
            if let Some(parent) = source_path.parent() {
                let _ = fs::remove_dir(parent);
            }
        }

        update_state(&self.paths, |state| {
            let rec = state.packs.entry(pack.pack_id.clone()).or_default();
            rec.active_generation_key = Some(gen_key.to_owned());
            rec.active_operation_id = None;
            rec.last_cancel_operation_id = None;
            rec.one_shot_metered_override = false;
            rec.last_failure = None;
            rec.deferred_gc_keys.remove(gen_key);
            Ok(())
        })?;

        Ok(())
    }

    /// Fence and cancel an active regional OCR pack download.
    ///
    /// - Rejects mismatched `expected_operation_id` with `StaleOperation` (zero mutation).
    /// - Returns `DuplicateReceipt` on repeated cancel of the same `operation_id` ONLY when
    ///   no new operation or sealed generation has since superseded it.
    /// - If another journal also claims the pack, drops only this journal's claim without
    ///   aborting the shared transfer (`cancelled_shared_transfer: false`).
    /// - Otherwise signals the active transfer to stop promptly while retaining `.part` bytes.
    pub fn cancel(
        &self,
        scope: &JournalScope,
        pack_id: &str,
        expected_operation_id: &str,
    ) -> Result<CancelPackOutcome, OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        let outcome = update_state(&self.paths, |state| {
            let rec = state.packs.entry(pack.pack_id.clone()).or_default();
            if rec.active_operation_id.as_deref() != Some(expected_operation_id) {
                if rec.last_cancel_operation_id.as_deref() == Some(expected_operation_id)
                    && rec.active_operation_id.is_none()
                    && rec.active_generation_key.is_none()
                {
                    return Ok(CancelPackOutcome::DuplicateReceipt {
                        operation_id: expected_operation_id.to_owned(),
                    });
                }
                return Ok(CancelPackOutcome::StaleOperation {
                    expected_operation_id: expected_operation_id.to_owned(),
                    current_operation_id: rec.active_operation_id.clone(),
                });
            }
            rec.claims.remove(scope);
            rec.last_cancel_operation_id = Some(expected_operation_id.to_owned());
            let still_claimed_elsewhere = !rec.claims.is_empty();
            if !still_claimed_elsewhere {
                rec.active_operation_id = None;
                rec.one_shot_metered_override = false;
            }
            Ok(CancelPackOutcome::Cancelled {
                cancelled_shared_transfer: !still_claimed_elsewhere,
                operation_id: expected_operation_id.to_owned(),
            })
        })?;

        if let CancelPackOutcome::Cancelled {
            cancelled_shared_transfer: true,
            ..
        } = &outcome
        {
            self.signal_cancel_in_memory(&pack.pack_id);
        }

        Ok(outcome)
    }

    /// Drop this journal's claim on an in-flight automatic download (e.g. when `identity.language`
    /// switches away from `hi`/`te`/`th`), cancelling the shared transfer ONLY if zero other
    /// journals claim the pack, without removing any already-sealed pack or adding `disabled_packs`.
    pub fn cancel_inflight_if_unclaimed_elsewhere(
        &self,
        scope: &JournalScope,
        pack_id: &str,
    ) -> Result<bool, OcrPackError> {
        let Some(pack) = self.catalog.find_active_pack(pack_id) else {
            return Ok(false);
        };
        let state = read_state_read_only(&self.paths)?;
        let Some(rec) = state.packs.get(&pack.pack_id) else {
            return Ok(false);
        };
        if rec.active_operation_id.is_none() {
            return Ok(false);
        }
        let should_abort = update_state(&self.paths, |state| {
            let Some(rec) = state.packs.get_mut(&pack.pack_id) else {
                return Ok(false);
            };
            if rec.active_operation_id.is_none() {
                return Ok(false);
            }
            // Only drop claim if this pack is not yet sealed on disk.
            if rec.active_generation_key.is_none() {
                rec.claims.remove(scope);
            }
            let others_claim = rec.claims.iter().any(|c| c != scope);
            Ok(!others_claim)
        })?;
        if should_abort {
            self.signal_cancel_in_memory(&pack.pack_id);
        }
        Ok(should_abort)
    }

    /// Remove this journal's claim on `pack_id` and physically retire the generation ONLY
    /// when zero other journals claim it AND exclusive `hold_write` succeeds.
    ///
    /// If an active OCR worker holds a shared `hold_use` lease, removal succeeds immediately
    /// for this journal (`deferred_reclaim: true`, `reclaimed_bytes: 0`) and records the
    /// generation for cleanup on next `reconcile_startup()` or `remove_pack()`.
    pub fn remove_pack(
        &self,
        scope: &JournalScope,
        pack_id: &str,
    ) -> Result<RemovePackReport, OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        let generation = pack.to_artifact_generation()?;
        let gen_key = generation.key();
        let gen_dir = generation.directory(&self.paths.generations_root());

        let (removed_claim, shared_with_other_journals) = update_state(&self.paths, |state| {
            let rec = state.packs.entry(pack.pack_id.clone()).or_default();
            let removed = rec.claims.remove(scope);
            let shared = !rec.claims.is_empty();
            if !shared {
                rec.deferred_gc_keys.insert(gen_key.clone());
                rec.one_shot_metered_override = false;
                rec.last_failure = None;
            }
            Ok((removed, shared))
        })?;

        if shared_with_other_journals {
            return Ok(RemovePackReport {
                removed_claim,
                reclaimed_bytes: 0,
                deferred_reclaim: false,
                shared_with_other_journals: true,
            });
        }

        // Unclaimed by every journal: attempt physical GC under install.lock + hold_write.
        if !gen_dir.exists() {
            let _ = update_state(&self.paths, |state| {
                if let Some(rec) = state.packs.get_mut(&pack.pack_id) {
                    rec.deferred_gc_keys.remove(&gen_key);
                    if rec.active_generation_key.as_deref() == Some(gen_key.as_str()) {
                        rec.active_generation_key = None;
                    }
                }
                Ok(())
            });
            return Ok(RemovePackReport {
                removed_claim,
                reclaimed_bytes: 0,
                deferred_reclaim: false,
                shared_with_other_journals: false,
            });
        }

        let Ok(_install_lock) = self.try_acquire_install_lock() else {
            return Ok(RemovePackReport {
                removed_claim,
                reclaimed_bytes: 0,
                deferred_reclaim: true,
                shared_with_other_journals: false,
            });
        };

        // Re-check state.json strictly AFTER acquiring install.lock (inside state.json.lock)
        // and clear any stale job.json / active_operation_id from a prior crashed transfer so
        // no concurrent `ensure_claim` `Busy` arm can race with retirement.
        if self.paths.job_file().exists() {
            remove_job(&self.paths);
        }
        let (still_unclaimed_for_gc, has_other_claims) = update_state(&self.paths, |state| {
            for rec in state.packs.values_mut() {
                rec.active_operation_id = None;
            }
            let Some(rec) = state.packs.get(&pack.pack_id) else {
                return Ok((false, false));
            };
            let has_claims = !rec.claims.is_empty();
            let unclaimed_for_gc = !has_claims && rec.deferred_gc_keys.contains(&gen_key);
            Ok((unclaimed_for_gc, has_claims))
        })?;
        if !still_unclaimed_for_gc {
            return Ok(RemovePackReport {
                removed_claim,
                reclaimed_bytes: 0,
                deferred_reclaim: false,
                shared_with_other_journals: has_other_claims,
            });
        }

        match self.try_retire_generation(pack, &generation, &gen_dir) {
            Ok(reclaimed_bytes) => {
                let _ = update_state(&self.paths, |state| {
                    if let Some(rec) = state.packs.get_mut(&pack.pack_id) {
                        rec.deferred_gc_keys.remove(&gen_key);
                        if rec.active_generation_key.as_deref() == Some(gen_key.as_str()) {
                            rec.active_generation_key = None;
                        }
                    }
                    Ok(())
                });
                Ok(RemovePackReport {
                    removed_claim,
                    reclaimed_bytes,
                    deferred_reclaim: false,
                    shared_with_other_journals: false,
                })
            }
            Err(_) => Ok(RemovePackReport {
                removed_claim,
                reclaimed_bytes: 0,
                deferred_reclaim: true,
                shared_with_other_journals: false,
            }),
        }
    }

    /// Startup reconciliation: clears stale `job.json`, expires stale `one_shot_metered_override`
    /// flags, completes deferred GC once `hold_use` leases drop, and cleans unsealed staging
    /// dirs / orphaned `.fetch/` partials while preserving unknown owner files.
    pub fn reconcile_startup(&self) -> Result<ReconcileReport, OcrPackError> {
        let mut report = ReconcileReport::default();
        // Do not create host cache/state dirs on clean default-locale startup!
        if !self.paths.cache_root.exists() && !self.paths.state_file().exists() {
            return Ok(report);
        }
        // Fail closed on corrupt/future state.json before touching locks or disk.
        let _ = read_state_read_only(&self.paths)?;

        let _install_lock = match self.try_acquire_install_lock() {
            Ok(lock) => lock,
            Err(OcrPackError::Busy(_)) => return Ok(report),
            Err(err) => return Err(err),
        };

        if self.paths.job_file().exists() {
            remove_job(&self.paths);
            report.cleared_stale_job = true;
        }

        // Expire stale active_operation_id & one-shot metered overrides under install.lock
        // and capture the authoritative post-lock state snapshot for deferred GC below.
        let (expired, post_lock_state) = update_state(&self.paths, |state| {
            let mut count = 0usize;
            for rec in state.packs.values_mut() {
                if rec.active_operation_id.take().is_some() {
                    // Operation did not survive previous process exit.
                }
                if rec.one_shot_metered_override {
                    rec.one_shot_metered_override = false;
                    count += 1;
                }
            }
            Ok((count, state.clone()))
        })?;
        report.expired_metered_overrides = expired;

        // Complete deferred GC for unclaimed generations whose hold_use leases have dropped,
        // re-verifying against post-lock state so a concurrent claim is never retired.
        for (pack_id, rec) in &post_lock_state.packs {
            if !rec.claims.is_empty() || rec.deferred_gc_keys.is_empty() {
                continue;
            }
            let Some(pack) = self.catalog.find_pack(pack_id) else {
                continue;
            };
            let Ok(generation) = pack.to_artifact_generation() else {
                continue;
            };
            for gen_key in &rec.deferred_gc_keys {
                let gen_dir = self.paths.generations_root().join(gen_key);
                if !gen_dir.exists() {
                    let _ = update_state(&self.paths, |s| {
                        if let Some(r) = s.packs.get_mut(pack_id) {
                            r.deferred_gc_keys.remove(gen_key);
                            if r.active_generation_key.as_deref() == Some(gen_key.as_str()) {
                                r.active_generation_key = None;
                            }
                        }
                        Ok(())
                    });
                    continue;
                }
                match self.try_retire_generation(pack, &generation, &gen_dir) {
                    Ok(reclaimed) => {
                        report.gc_reclaimed_bytes =
                            report.gc_reclaimed_bytes.saturating_add(reclaimed);
                        let _ = update_state(&self.paths, |s| {
                            if let Some(r) = s.packs.get_mut(pack_id) {
                                r.deferred_gc_keys.remove(gen_key);
                                if r.active_generation_key.as_deref() == Some(gen_key.as_str()) {
                                    r.active_generation_key = None;
                                }
                            }
                            Ok(())
                        });
                    }
                    Err(_) => {
                        report.gc_deferred_packs += 1;
                    }
                }
            }
        }

        // Clean unsealed staging directories under generations/ (strictly g-<64-hex> with no
        // .generation.json) while preserving any unknown owner files or sealed generations.
        if let Ok(entries) = fs::read_dir(self.paths.generations_root()) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name();
                let Some(name_str) = name.to_str() else {
                    continue;
                };
                if !is_generation_dir_name(name_str) {
                    continue;
                }
                if path.is_dir()
                    && !path.join(".generation.json").exists()
                    && let Ok(_lock) = hold_write(&path)
                    && remove_plain_generation_dir(&path).is_ok()
                {
                    report.cleaned_partials += 1;
                }
            }
        }

        // Clean empty or unknown-digest subdirectories inside .fetch/<12-hex>/ while keeping
        // valid resumable `.part` files for active packs and never touching unknown files.
        let valid_prefixes: std::collections::BTreeSet<&str> = self
            .catalog
            .active_packs()
            .flat_map(|pack| pack.members())
            .map(|m| &m.sha256[..m.sha256.len().min(12)])
            .collect();
        if let Ok(entries) = fs::read_dir(self.paths.fetch_root()) {
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name();
                let Some(name_str) = name.to_str() else {
                    continue;
                };
                if name_str.len() == 12
                    && name_str
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    && !valid_prefixes.contains(name_str)
                    && path.is_dir()
                    && fs::remove_dir_all(&path).is_ok()
                {
                    report.cleaned_partials += 1;
                }
            }
        }

        Ok(report)
    }

    /// Read verified offline attribution (`NOTICE.txt` + `Apache-2.0.txt`) for `pack_id`.
    ///
    /// - When the pack generation directory is present on disk, acquires `hold_use(&gen_dir)`,
    ///   rejects leaf symlinks/reparse points, and verifies exact SHA-256 of both `NOTICE.txt`
    ///   and `Apache-2.0.txt` against `packs.toml` — failing closed on tamper (NEVER falling
    ///   back to embedded bytes when on-disk notices were tampered!).
    /// - When the pack is not installed on disk, serves the verified compiled-in notice and
    ///   license bytes (`NoticeSource::EmbeddedFallback`).
    pub fn read_pack_notices(&self, pack_id: &str) -> Result<OcrPackNoticeDocument, OcrPackError> {
        let pack = self.require_active_pack(pack_id)?;
        let generation = pack.to_artifact_generation()?;
        let gen_dir = generation.directory(&self.paths.generations_root());

        if gen_dir.is_dir() {
            let _lease = hold_use(&gen_dir)?;
            let notice_bytes = read_verified_plain_file(
                &gen_dir.join(&pack.notice.filename),
                pack.notice.size_bytes,
                &pack.notice.sha256,
            )?;
            let license_bytes = read_verified_plain_file(
                &gen_dir.join(&pack.license.filename),
                pack.license.size_bytes,
                &pack.license.sha256,
            )?;
            let notice_text = String::from_utf8(notice_bytes)
                .map_err(|_| OcrPackError::Integrity("NOTICE.txt is not UTF-8".into()))?;
            let license_text = String::from_utf8(license_bytes)
                .map_err(|_| OcrPackError::Integrity("Apache-2.0.txt is not UTF-8".into()))?;
            let combined_text = format!("{notice_text}\n{}\n\n{license_text}", "-".repeat(80));
            return Ok(OcrPackNoticeDocument {
                pack_id: pack.pack_id.clone(),
                source: NoticeSource::InstalledGeneration,
                notice_sha256: pack.notice.sha256.clone(),
                license_sha256: pack.license.sha256.clone(),
                notice_text,
                license_text,
                combined_text,
            });
        }

        let notice_bytes =
            embedded_notice_bytes(&pack.pack_id, &pack.revision).ok_or_else(|| {
                OcrPackError::Integrity(format!(
                    "missing embedded NOTICE.txt for {}-{}",
                    pack.pack_id, pack.revision
                ))
            })?;
        let license_bytes = embedded_apache_license_bytes();
        if notice_bytes.len() as u64 != pack.notice.size_bytes
            || sha256_hex(notice_bytes) != pack.notice.sha256
        {
            return Err(OcrPackError::Integrity(format!(
                "embedded NOTICE.txt digest mismatch for {}",
                pack.pack_id
            )));
        }
        if license_bytes.len() as u64 != pack.license.size_bytes
            || sha256_hex(license_bytes) != pack.license.sha256
        {
            return Err(OcrPackError::Integrity(
                "embedded Apache-2.0.txt digest mismatch".into(),
            ));
        }
        let notice_text = std::str::from_utf8(notice_bytes)
            .map_err(|_| OcrPackError::Integrity("embedded NOTICE.txt is not UTF-8".into()))?
            .to_owned();
        let license_text = std::str::from_utf8(license_bytes)
            .map_err(|_| OcrPackError::Integrity("embedded Apache-2.0.txt is not UTF-8".into()))?
            .to_owned();
        let combined_text = format!("{notice_text}\n{}\n\n{license_text}", "-".repeat(80));
        Ok(OcrPackNoticeDocument {
            pack_id: pack.pack_id.clone(),
            source: NoticeSource::EmbeddedFallback,
            notice_sha256: pack.notice.sha256.clone(),
            license_sha256: pack.license.sha256.clone(),
            notice_text,
            license_text,
            combined_text,
        })
    }

    fn require_active_pack(&self, pack_id: &str) -> Result<&OcrPackDescriptor, OcrPackError> {
        self.catalog
            .find_active_pack(pack_id)
            .ok_or_else(|| OcrPackError::UnknownOrDormantPack {
                pack_id: pack_id.to_owned(),
            })
    }

    fn retained_resumable_bytes(&self, pack: &OcrPackDescriptor) -> u64 {
        pack.members()
            .into_iter()
            .map(|member| {
                let dest = self
                    .paths
                    .fetch_member_destination(&member.sha256, &member.filename);
                retained_prefix_bytes(&dest, &member.sha256, member.size_bytes)
            })
            .fold(0_u64, u64::saturating_add)
    }

    fn required_install_bytes(&self, pack: &OcrPackDescriptor) -> u64 {
        let total = pack.total_bytes();
        let retained = self.retained_resumable_bytes(pack);
        let remaining = total.saturating_sub(retained);
        let same_vol = self
            .disk
            .same_volume(&self.paths.fetch_root(), &self.paths.generations_root())
            .unwrap_or(false);
        if same_vol {
            remaining
                .saturating_add(total)
                .saturating_add(self.headroom_bytes)
        } else {
            total.saturating_mul(2).saturating_add(self.headroom_bytes)
        }
    }

    fn try_acquire_install_lock(&self) -> Result<solstone_core_journal_io::FileLock, OcrPackError> {
        hold_lock(
            self.paths.install_lock_target(),
            LockOptions {
                timeout: Duration::ZERO,
                ..LockOptions::default()
            },
        )
        .map_err(|err| match err {
            LockError::Timeout(_) => OcrPackError::Busy("install lock is held".into()),
            other => OcrPackError::Busy(other.to_string()),
        })
    }

    fn try_retire_generation(
        &self,
        pack: &OcrPackDescriptor,
        generation: &Generation,
        gen_dir: &Path,
    ) -> Result<u64, io::Error> {
        let _write_lock = hold_write(gen_dir)?;
        if generation.retire(gen_dir).is_err() {
            // If tampered/corrupt, Generation::retire intentionally refuses; remove only plain
            // expected member files + manifest/retiring markers inside this generation directory.
            remove_plain_generation_dir(gen_dir)?;
        }
        Ok(pack.total_bytes())
    }

    fn record_failure(&self, pack_id: &str, failure: FailureRecord) -> Result<(), StoreError> {
        update_state(&self.paths, |state| {
            let rec = state.packs.entry(pack_id.to_owned()).or_default();
            rec.last_failure = Some(failure);
            Ok(())
        })
    }

    fn signal_cancel_in_memory(&self, pack_id: &str) {
        let cancels = self
            .active_cancels
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(flag) = cancels.get(pack_id) {
            flag.store(true, Ordering::Release);
        }
    }

    /// Signal every active in-process download on this manager to stop promptly for process
    /// shutdown while preserving verified `.part` checkpoints and all journal claims.
    pub fn signal_all_cancels_for_shutdown(&self) {
        let cancels = self
            .active_cancels
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for flag in cancels.values() {
            flag.store(true, Ordering::Release);
        }
    }
}

fn is_interrupted_archive_error(err: &ArchiveError) -> bool {
    matches!(err, ArchiveError::Io(io_err) if io_err.kind() == io::ErrorKind::Interrupted)
}

fn is_generation_dir_name(name: &str) -> bool {
    let Some(hex) = name.strip_prefix("g-") else {
        return false;
    };
    hex.len() == 64
        && hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_plain_file(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (meta.file_attributes() & 0x0400) != 0 {
            return false;
        }
    }
    true
}

fn is_plain_dir(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if (meta.file_attributes() & 0x0400) != 0 {
            return false;
        }
    }
    true
}

fn read_verified_plain_file(
    path: &Path,
    expected_size: u64,
    expected_sha256: &str,
) -> Result<Vec<u8>, OcrPackError> {
    let meta = fs::symlink_metadata(path)
        .map_err(|err| OcrPackError::Integrity(format!("stat {}: {err}", path.display())))?;
    if !is_plain_file(&meta) {
        return Err(OcrPackError::Integrity(format!(
            "{} is not a plain regular file",
            path.display()
        )));
    }
    if meta.len() != expected_size {
        return Err(OcrPackError::Integrity(format!(
            "{} size {} != expected {}",
            path.display(),
            meta.len(),
            expected_size
        )));
    }
    let bytes = fs::read(path)
        .map_err(|err| OcrPackError::Integrity(format!("read {}: {err}", path.display())))?;
    if bytes.len() as u64 != expected_size || sha256_hex(&bytes) != expected_sha256 {
        return Err(OcrPackError::Integrity(format!(
            "{} sha256 mismatch",
            path.display()
        )));
    }
    Ok(bytes)
}

fn remove_plain_generation_dir(gen_dir: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(gen_dir)?;
    if !is_plain_dir(&meta) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "generation directory is not a plain directory",
        ));
    }
    const KNOWN_ENTRIES: &[&str] = &[
        "recognizer.onnx",
        "dictionary.txt",
        "NOTICE.txt",
        "Apache-2.0.txt",
        ".generation.json",
        ".retiring.json",
    ];
    for entry in fs::read_dir(gen_dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unrecognized non-UTF-8 file in generation directory",
            ));
        };
        if !KNOWN_ENTRIES.contains(&name_str) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("refusing to delete unknown file {name_str:?} in generation directory"),
            ));
        }
        let child = entry.path();
        let child_meta = fs::symlink_metadata(&child)?;
        if child_meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unexpected directory {name_str:?} in generation directory"),
            ));
        }
        fs::remove_file(&child)?;
    }
    fs::remove_dir(gen_dir)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
