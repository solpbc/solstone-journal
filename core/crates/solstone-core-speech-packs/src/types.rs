// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared readiness, portable journal intent, journal fencing scope,
//! one-shot metered override, stale-operation cancel receipts, storage
//! accounting, offline notices, and RAII generation lease types.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_installation_identity::journal_token_from_path;
use solstone_core_journal_io::FileLock;

const JOURNAL_SCOPE_DOMAIN: &[u8] = b"solstone-speech-pack-journal-v1\0";

/// Derive the canonical opaque 64-hex `journal_binding_id` for a journal directory.
///
/// Matches 1B's `journal_binding_id_for(root)` bit-for-bit:
/// `canonicalize` (fallback raw path) → `solstone_core_installation_identity::journal_token_from_path`
/// → `SHA-256(b"solstone-speech-pack-journal-v1\0" || token.as_bytes())`.
pub fn journal_binding_id_for_path(journal_path: &Path) -> io::Result<String> {
    let resolved = fs::canonicalize(journal_path).unwrap_or_else(|_| journal_path.to_path_buf());
    let token = journal_token_from_path(&resolved)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err.to_string()))?;
    let mut hasher = Sha256::new();
    hasher.update(JOURNAL_SCOPE_DOMAIN);
    hasher.update(token.as_bytes());
    let digest = hasher.finalize();
    let mut journal_id = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut journal_id, "{byte:02x}");
    }
    Ok(journal_id)
}

/// Format an opaque wire `operation_id` (`"op:<epoch>"`) from a non-zero operation epoch.
#[must_use]
pub fn format_operation_id(epoch: u64) -> String {
    format!("op:{epoch}")
}

/// Parse an opaque wire `operation_id` (`"op:<epoch>"`) into its non-zero operation epoch.
#[must_use]
pub fn parse_operation_id(operation_id: &str) -> Option<u64> {
    let digits = operation_id.strip_prefix("op:")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let epoch = digits.parse::<u64>().ok()?;
    (epoch > 0).then_some(epoch)
}

/// Classification of an active cancellable speech-pack transfer operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    /// Cold first-time installation with no usable predecessor generation.
    Install,
    /// Update over an already-admitted, usable predecessor generation.
    Update,
}

/// Currently active cancellable operation projected on [`HostPackSnapshot`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveOperation {
    pub id: String,
    pub epoch: u64,
    pub kind: OperationKind,
}

/// Opaque host-local claim scope fencing one journal on one installation.
///
/// Two journals running under the SAME `installation_id` carry distinct opaque
/// `journal_id`s so removing or cancelling Journal A can never cancel Journal B's
/// transfer, clear Journal B's generation pointers, or evict Journal B's shared
/// pack. Raw journal paths and display names never enter shared host state.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct JournalScope {
    pub installation_id: String,
    pub journal_id: String,
}

impl JournalScope {
    /// Construct a scope from an installation ID and an already-opaque journal binding ID.
    #[must_use]
    pub fn new(installation_id: impl Into<String>, journal_id: impl Into<String>) -> Self {
        Self {
            installation_id: installation_id.into(),
            journal_id: journal_id.into(),
        }
    }

    /// Derive an opaque 64-hex `journal_id` from a journal directory path via
    /// [`journal_binding_id_for_path`].
    pub fn from_journal_path(
        installation_id: impl Into<String>,
        journal_path: &Path,
    ) -> io::Result<Self> {
        let journal_id = journal_binding_id_for_path(journal_path)?;
        Ok(Self {
            installation_id: installation_id.into(),
            journal_id,
        })
    }
}

/// Portable journal-level owner intent supplied per call from `config/journal.json`.
///
/// Never persisted as authoritative host-account state in `solstone-core-speech-packs`:
/// moving a journal to a clean host carries its `auto_download` and per-language
/// `opted_out` preferences automatically.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JournalSpeechIntent {
    /// Whether this journal permits automatic first-use pack downloads (`true` by default).
    pub auto_download: bool,
    /// Whether this journal explicitly opted out of the queried language.
    pub opted_out: bool,
}

impl Default for JournalSpeechIntent {
    fn default() -> Self {
        Self {
            auto_download: true,
            opted_out: false,
        }
    }
}

/// Per-operation metered-network override for explicit owner install/retry actions.
///
/// `AllowOnce` applies strictly to that single operation and expires automatically
/// on publication, failure, cancellation, or crash recovery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeteredOverride {
    #[default]
    DeferOnMetered,
    AllowOnce,
}

/// Demand identifying one logical spoken-language profile and its backing family.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PackDemand {
    pub language_tag: String,
    pub family_id: String,
    pub profile_id: String,
}

impl PackDemand {
    #[must_use]
    pub fn new(
        language_tag: impl Into<String>,
        family_id: impl Into<String>,
        profile_id: impl Into<String>,
    ) -> Self {
        Self {
            language_tag: language_tag.into(),
            family_id: family_id.into(),
            profile_id: profile_id.into(),
        }
    }
}

/// Admitted installed generation identity returned to routing/worker callers.
///
/// Host-local filesystem references are skipped during serialization so private
/// absolute paths never enter portable journal state or HTTP responses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledPackGeneration {
    /// Full canonical 64-hex descriptor digest identifying the physical generation.
    pub generation_id: String,
    pub family_id: String,
    pub profile_id: String,
    #[serde(skip)]
    pub host_bundle_ref: Option<String>,
    #[serde(skip)]
    pub host_bundle_path: Option<PathBuf>,
}

/// Truthful transfer and disk space estimate for a pack family.
///
/// Whenever `runtime_bytes` is `None`, `incremental_bytes` and `bytes_total`
/// remain `None` and `total_bytes_complete` is `false`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackTransferEstimate {
    pub model_bytes: Option<u64>,
    pub runtime_bytes: Option<u64>,
    pub notices_bytes: Option<u64>,
    pub incremental_bytes: Option<u64>,
    pub bytes_received: Option<u64>,
    pub bytes_total: Option<u64>,
    pub total_bytes_complete: bool,
    pub resumable_bytes: u64,
    pub free_space_bytes: Option<u64>,
    pub required_space_bytes: Option<u64>,
}

/// Host readiness state for an optional speech pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostPackReadinessState {
    Ready,
    NotInstalledAuto,
    NotInstalledManual,
    Downloading,
    Verifying,
    OfflineRetrying,
    MeteredHold,
    Suppressed,
    LowDisk,
    FailedIntegrity,
    FailedRuntime,
    HostedUnavailable,
    TargetUnsupported,
    LaneDisabled,
    Unknown,
}

/// Background/upgrade status independent of whether an incumbent generation is usable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackUpdateStatus {
    None,
    Downloading,
    Failed,
    MeteredHold,
}

/// Observed metered state of the current network connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeteredConnectionState {
    Unmetered,
    Metered,
    Unknown,
}

/// Read-only storage and sharing accounting for one language on the calling journal.
///
/// Unclaimed journals always observe `installed_bytes == 0`, `reclaimable_bytes == 0`,
/// `shared_with_other_languages == false`, `shared_with_other_journals == false`, and
/// `rollback_available == false`, avoiding cross-journal disclosure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackStorageAccounting {
    pub installed_bytes: u64,
    pub reclaimable_bytes: u64,
    pub peak_install_bytes: u64,
    pub shared_with_other_languages: bool,
    pub shared_with_other_journals: bool,
    pub rollback_available: bool,
    pub notices_available: bool,
}

/// Where offline attribution/license notice text was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeSource {
    InstalledGeneration,
    CatalogEmbedded,
}

/// Verified offline attribution and license notice document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackNoticeDocument {
    pub language_tag: String,
    pub family_id: String,
    pub source: NoticeSource,
    pub sha256: String,
    pub size_bytes: u64,
    pub text: String,
}

/// Stable receipt for a completed cancel operation on one `(installation_id, journal_id, language_tag)`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelReceipt {
    pub operation_epoch: u64,
    pub language_tag: String,
    pub family_id: String,
    /// `true` when an admitted compatible active generation stayed pinned and unsuppressed
    /// (update-only cancel); `false` on a cold first-install cancel.
    pub kept_usable_active: bool,
    /// `true` when zero journals on the host still desired the cancelled target digest,
    /// signalling the shared physical transfer to abort promptly.
    pub cancelled_shared_transfer: bool,
    /// Outbox delivery flag set via [`crate::HostSpeechPackManager::acknowledge_cancel_receipt`]
    /// once the caller durably applied a cold cancel to portable `config/journal.json`.
    /// Prevents a historical receipt from re-suppressing on later restarts while enabling
    /// startup recovery if the server crashed between host cancel and portable config write.
    #[serde(default)]
    pub portable_policy_acked: bool,
}

/// Outcome of [`crate::HostSpeechPackManager::cancel_download`], separating update
/// cancellation from cold-download opt-out and guarding against stale/replayed requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CancelOutcome {
    /// Cancelled a cold first-time download (no usable predecessor): caller records portable opt-out.
    CancelledColdDownload(CancelReceipt),
    /// Cancelled ONLY an in-flight update while keeping the admitted active predecessor usable
    /// and unsuppressed: caller MUST NOT record portable opt-out.
    CancelledUpdate(CancelReceipt),
    /// Exact duplicate retry of an already-completed cancel for the same `operation_epoch` with
    /// no newer job started: zero state mutation, stable receipt returned.
    DuplicateReceipt(CancelReceipt),
    /// Stale cancel targeting an older `operation_epoch` after a newer job or publish:
    /// zero state mutation, caller MUST NOT mutate portable policy.
    StaleOperation {
        expected_epoch: u64,
        current_epoch: u64,
    },
}

/// Complete host readiness projection returned by `probe`, `ensure_demand`, and install actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostPackSnapshot {
    pub state: HostPackReadinessState,
    pub usable_generation: Option<InstalledPackGeneration>,
    pub predecessor_usable: bool,
    pub update_status: PackUpdateStatus,
    pub upgrade_error_code: Option<String>,
    /// Per-`(installation_id, journal_id, language_tag)` monotonic operation epoch
    /// used by Convey Settings to fence stale cancel actions.
    pub operation_epoch: u64,
    /// Opaque wire operation correlation token (`"op:<epoch>"`) present whenever
    /// an install or update transfer is active/cancellable, `None` when idle.
    pub operation_id: Option<String>,
    /// Typed active cancellable operation metadata (`Install` vs `Update`), `None` when idle.
    pub active_operation: Option<ActiveOperation>,
    pub metered_connection: MeteredConnectionState,
    pub metered_detection_supported: bool,
    pub transfer: PackTransferEstimate,
    pub disk_used_bytes: u64,
    pub reclaimable_bytes: u64,
    pub peak_install_bytes: u64,
    pub shared_with_other_languages: bool,
    pub shared_with_other_journals: bool,
    pub rollback_available: bool,
    pub notices_available: bool,
    pub reason_code: Option<String>,
}

/// Non-serializable RAII lease pinning an admitted, verified generation for the
/// lifetime of a native decode session so concurrent GC or repair cannot unlink
/// or relocate files mid-inference.
///
/// Wraps `FileLock` inside `Arc<Mutex<FileLock>>` so the lease is `Send + Sync`
/// on both Unix and Windows (where `FileLock` is `Send` but not `Sync`).
pub struct GenerationUseLease {
    pub generation: InstalledPackGeneration,
    generation_dir: PathBuf,
    guard: Arc<dyn Send + Sync>,
}

impl GenerationUseLease {
    pub(crate) fn new(
        generation: InstalledPackGeneration,
        generation_dir: PathBuf,
        lock: FileLock,
    ) -> Self {
        let guard: Arc<dyn Send + Sync> = Arc::new(Mutex::new(lock));
        Self {
            generation,
            generation_dir,
            guard,
        }
    }

    /// Verified immutable directory path pinned by this active use lease.
    #[must_use]
    pub fn generation_dir(&self) -> &Path {
        &self.generation_dir
    }

    /// Extract the owned `(InstalledPackGeneration, Arc<dyn Send + Sync>)` pair
    /// for forwarding into an external `GenerationLease::new(generation, guard)`
    /// constructor without releasing the underlying OS shared lock.
    #[must_use]
    pub fn into_parts(self) -> (InstalledPackGeneration, Arc<dyn Send + Sync>) {
        (self.generation, self.guard)
    }
}

impl fmt::Debug for GenerationUseLease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GenerationUseLease")
            .field("generation", &self.generation)
            .field("generation_dir", &self.generation_dir)
            .finish_non_exhaustive()
    }
}
