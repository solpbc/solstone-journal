// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Public status, scope, lease, notice, cancel, remove, and reconcile types
//! for on-demand regional OCR packs.

use std::any::Any;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_installation_identity::journal_token_from_path;
use solstone_core_journal_io::FileLock;

const JOURNAL_SCOPE_DOMAIN: &[u8] = b"solstone-ocr-pack-journal-v1\0";

/// Derive a canonical opaque 64-hex `journal_binding_id` for a journal directory.
/// Raw journal paths and display names never enter shared host `state.json`.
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

/// Format an opaque wire `operation_id` (`"op:<epoch>"`) from a non-zero epoch.
#[must_use]
pub fn format_operation_id(epoch: u64) -> String {
    format!("op:{epoch}")
}

/// Parse an opaque wire `operation_id` (`"op:<epoch>"`) into its non-zero epoch.
#[must_use]
pub fn parse_operation_id(operation_id: &str) -> Option<u64> {
    let digits = operation_id.strip_prefix("op:")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let epoch = digits.parse::<u64>().ok()?;
    (epoch > 0).then_some(epoch)
}

/// Opaque host-local claim scope fencing one journal on one installation.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct JournalScope {
    pub installation_id: String,
    pub journal_binding_id: String,
}

impl JournalScope {
    #[must_use]
    pub fn new(installation_id: impl Into<String>, journal_binding_id: impl Into<String>) -> Self {
        Self {
            installation_id: installation_id.into(),
            journal_binding_id: journal_binding_id.into(),
        }
    }

    pub fn for_journal_path(
        installation_id: impl Into<String>,
        journal_path: &Path,
    ) -> io::Result<Self> {
        let journal_binding_id = journal_binding_id_for_path(journal_path)?;
        Ok(Self {
            installation_id: installation_id.into(),
            journal_binding_id,
        })
    }
}

/// Host network metered state used to gate automatic downloads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeteredConnectionState {
    Unmetered,
    Metered,
    #[default]
    Unknown,
}

/// Distinct owner-visible readiness states projected by `probe()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OcrPackState {
    Ready,
    Downloading,
    Verifying,
    WaitingMetered,
    Offline,
    LowDisk,
    Failed,
    Unavailable,
    Removed,
    NotInstalled,
}

impl OcrPackState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Downloading => "downloading",
            Self::Verifying => "verifying",
            Self::WaitingMetered => "waiting_metered",
            Self::Offline => "offline",
            Self::LowDisk => "low_disk",
            Self::Failed => "failed",
            Self::Unavailable => "unavailable",
            Self::Removed => "removed",
            Self::NotInstalled => "not_installed",
        }
    }

    /// Whether the state is actively transferring or verifying (polls in UI).
    #[must_use]
    pub const fn is_active_transfer(self) -> bool {
        matches!(self, Self::Downloading | Self::Verifying)
    }

    /// Whether `/app/health/` should surface a calm non-urgent row for this state.
    #[must_use]
    pub const fn is_health_visible(self) -> bool {
        matches!(
            self,
            Self::Downloading
                | Self::Verifying
                | Self::WaitingMetered
                | Self::Offline
                | Self::LowDisk
                | Self::Failed
                | Self::Unavailable
        )
    }
}

/// Read-only status projection returned by [`crate::HostOcrPackManager::probe`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrPackSnapshot {
    pub pack_id: String,
    pub unit: String,
    pub revision: String,
    pub state: OcrPackState,
    pub operation_id: Option<String>,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub resumable_bytes: u64,
    pub disk_used_bytes: u64,
    pub required_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub claimed_by_journal: bool,
    pub shared_with_other_journals: bool,
    pub reclaimable_bytes: u64,
    pub journal_binding_id: String,
    pub metered_connection: MeteredConnectionState,
    pub notices_available: bool,
    pub reason_code: Option<String>,
}

/// Non-serializable RAII lease pinning a sealed regional OCR generation for the
/// lifetime of a helper worker process so concurrent removal or GC cannot unlink
/// files mid-inference.
///
/// Wraps `FileLock` inside `Arc<Mutex<FileLock>>` so the lease is `Send + Sync`
/// on both Unix and Windows (where `FileLock` is `Send` but `!Sync`).
pub struct GenerationUseLease {
    generation_dir: PathBuf,
    guard: Arc<dyn Any + Send + Sync>,
}

impl GenerationUseLease {
    pub(crate) fn new(generation_dir: PathBuf, lock: FileLock) -> Self {
        let guard: Arc<dyn Any + Send + Sync> = Arc::new(Mutex::new(lock));
        Self {
            generation_dir,
            guard,
        }
    }

    #[must_use]
    pub fn generation_dir(&self) -> &Path {
        &self.generation_dir
    }

    /// Extract the opaque `Arc<dyn Any + Send + Sync>` lease holder for passing into
    /// `solstone-core-depict::screen_ocr_helper::ResolvedHelper::with_regional_pack`.
    #[must_use]
    pub fn into_opaque_guard(self) -> Arc<dyn Any + Send + Sync> {
        self.guard
    }
}

impl fmt::Debug for GenerationUseLease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GenerationUseLease")
            .field("generation_dir", &self.generation_dir)
            .finish_non_exhaustive()
    }
}

/// Verified, leased regional OCR pack ready for helper process launch.
#[derive(Debug)]
pub struct InstalledOcrPack {
    pub pack_id: String,
    pub generation_dir: PathBuf,
    pub recognizer_sha256: String,
    pub dictionary_sha256: String,
    pub routing_mode: crate::OcrPackRoutingMode,
    pub route_scripts: Vec<String>,
    pub lease: GenerationUseLease,
}

/// Where offline attribution and license bytes were read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeSource {
    InstalledGeneration,
    EmbeddedFallback,
}

/// Verified offline `NOTICE.txt` + `Apache-2.0.txt` document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrPackNoticeDocument {
    pub pack_id: String,
    pub source: NoticeSource,
    pub notice_sha256: String,
    pub license_sha256: String,
    pub notice_text: String,
    pub license_text: String,
    pub combined_text: String,
}

/// Result of removing a journal's claim (and physically reclaiming when unshared and unleased).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovePackReport {
    pub removed_claim: bool,
    pub reclaimed_bytes: u64,
    pub deferred_reclaim: bool,
    pub shared_with_other_journals: bool,
}

/// Outcome of fencing and cancelling an active regional OCR pack transfer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CancelPackOutcome {
    Cancelled {
        cancelled_shared_transfer: bool,
        operation_id: String,
    },
    DuplicateReceipt {
        operation_id: String,
    },
    StaleOperation {
        expected_operation_id: String,
        current_operation_id: Option<String>,
    },
    NotRunning,
}

/// Summary of startup reconciliation and deferred garbage collection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReconcileReport {
    pub cleared_stale_job: bool,
    pub expired_metered_overrides: usize,
    pub gc_reclaimed_bytes: u64,
    pub gc_deferred_packs: usize,
    pub cleaned_partials: usize,
}
