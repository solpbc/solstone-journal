// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Injectable host speech-pack readiness, claimant-scoped demand, and RAII generation leases.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use solstone_core_journal_config::speech_language::OfferState;

/// Physical family and logical profile requested from a host speech-pack manager.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackDemand {
    pub language_tag: String,
    pub family_id: String,
    pub profile_id: String,
}

/// Verified sealed member inventory entry carried on a leased [`InstalledPackGeneration`].
/// Never serialized into portable journal state or Convey HTTP responses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedPackMember {
    pub filename: String,
    pub size_bytes: u64,
    pub sha256: String,
}

/// Verified admitted pack generation installed on the host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledPackGeneration {
    pub generation_id: String,
    pub family_id: String,
    pub profile_id: String,
    /// Host-local sealed generation directory path (`PathBuf` for non-UTF-8 Unix safety).
    /// Never serialized into portable journal state or Convey HTTP responses.
    #[serde(skip)]
    pub host_bundle_path: Option<PathBuf>,
    /// Leased pack revision (for example `"r1"`), enabling exact withdrawal checks on both
    /// current and retained predecessor generations. Never serialized on portable wire surfaces.
    #[serde(skip)]
    pub revision: Option<String>,
    /// Verified sealed member inventory for the leased generation. Never serialized on wire.
    #[serde(skip)]
    pub verified_members: Vec<VerifiedPackMember>,
}

impl InstalledPackGeneration {
    /// Host-local sealed generation directory path as a real OS [`Path`].
    pub fn host_bundle_path(&self) -> Option<&Path> {
        self.host_bundle_path.as_deref()
    }

    /// UTF-8 path reference for helper protocols that require UTF-8 paths.
    pub fn host_bundle_ref(&self) -> Option<&str> {
        self.host_bundle_path.as_deref().and_then(Path::to_str)
    }

    /// Convert the host-local bundle path to UTF-8 at the recognizer boundary,
    /// returning a typed local incompatibility reason if missing or non-UTF-8.
    pub fn require_host_bundle_utf8(&self) -> Result<&str, &'static str> {
        let Some(path) = self.host_bundle_path.as_deref() else {
            return Err("speech_pack_bundle_path_missing");
        };
        path.to_str().ok_or("speech_pack_bundle_path_non_utf8")
    }
}

/// Non-serializable RAII lease pinned to an admitted generation for the full lifetime of a
/// recording decode session, preventing concurrent pack reclamation from unlinking files
/// mid-inference.
///
/// A clone shares the same host guard: the generation stays leased until the last clone drops.
#[derive(Clone)]
pub struct GenerationLease {
    pub generation: InstalledPackGeneration,
    _guard: Arc<dyn Send + Sync>,
}

impl GenerationLease {
    /// Wrap an admitted generation with a host-managed lease guard (for example a shared file
    /// lock wrapped in `Mutex<FileLock>` for Windows `Sync` compatibility).
    pub fn new(generation: InstalledPackGeneration, guard: Arc<dyn Send + Sync>) -> Self {
        Self {
            generation,
            _guard: guard,
        }
    }
}

impl fmt::Debug for GenerationLease {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GenerationLease")
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

/// Truthful byte breakdown for an optional speech pack.
///
/// Whenever `runtime_bytes` or `notices_bytes` is unknown (`None`), `total_bytes_complete`
/// is `false` and complete network totals (`incremental_bytes`, `bytes_total`) remain `None`
/// so clients never present a model-only subtotal as the complete transfer denominator.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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

impl PackTransferEstimate {
    /// Model-only subtotal when optional helper or notice sizes are not yet measured.
    pub fn partial_model_only(model_bytes: Option<u64>) -> Self {
        Self {
            model_bytes,
            runtime_bytes: None,
            notices_bytes: None,
            incremental_bytes: None,
            bytes_received: None,
            bytes_total: None,
            total_bytes_complete: false,
            resumable_bytes: 0,
            free_space_bytes: None,
            required_space_bytes: None,
        }
    }

    /// Complete transfer estimate when model, runtime, and notices bytes are all known.
    pub fn complete(
        model_bytes: u64,
        runtime_bytes: u64,
        notices_bytes: u64,
        incremental_bytes: u64,
        bytes_received: Option<u64>,
        bytes_total: Option<u64>,
    ) -> Self {
        Self {
            model_bytes: Some(model_bytes),
            runtime_bytes: Some(runtime_bytes),
            notices_bytes: Some(notices_bytes),
            incremental_bytes: Some(incremental_bytes),
            bytes_received,
            bytes_total,
            total_bytes_complete: true,
            resumable_bytes: 0,
            free_space_bytes: None,
            required_space_bytes: None,
        }
    }

    /// Baseline zero-byte transfer estimate.
    pub fn zero_complete() -> Self {
        Self::complete(0, 0, 0, 0, None, Some(0))
    }

    /// Enforce truthful nullability: never emit complete totals while incomplete.
    pub fn normalized(mut self) -> Self {
        let has_all = self.model_bytes.is_some()
            && self.runtime_bytes.is_some()
            && self.notices_bytes.is_some();
        if !has_all || !self.total_bytes_complete {
            self.total_bytes_complete = false;
            self.incremental_bytes = None;
            self.bytes_total = None;
        }
        self
    }
}

/// Host connection metering status reported by the host OS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeteredConnectionState {
    #[default]
    Unknown,
    Unmetered,
    Metered,
}

impl MeteredConnectionState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Unmetered => "unmetered",
            Self::Metered => "metered",
        }
    }
}

/// Status of an optional background pack upgrade, kept separate from whether an admitted
/// predecessor generation remains usable for transcription right now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackUpdateStatus {
    #[default]
    None,
    Downloading,
    Failed,
    MeteredHold,
}

impl PackUpdateStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Downloading => "downloading",
            Self::Failed => "failed",
            Self::MeteredHold => "metered_hold",
        }
    }
}

/// Physical readiness of an optional speech route.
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
    /// The language's recordings wait because its speech isn't offered to this journal yet.
    NotOfferedYet,
    Unknown,
}

impl HostPackReadinessState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::NotInstalledAuto => "not_installed_auto",
            Self::NotInstalledManual => "not_installed_manual",
            Self::Downloading => "downloading",
            Self::Verifying => "verifying",
            Self::OfflineRetrying => "offline_retrying",
            Self::MeteredHold => "metered_hold",
            Self::Suppressed => "suppressed",
            Self::LowDisk => "low_disk",
            Self::FailedIntegrity => "failed_integrity",
            Self::FailedRuntime => "failed_runtime",
            Self::HostedUnavailable => "hosted_unavailable",
            Self::TargetUnsupported => "target_unsupported",
            Self::LaneDisabled => "lane_disabled",
            Self::NotOfferedYet => "not_offered_yet",
            Self::Unknown => "unknown",
        }
    }

    /// Health/Settings presentation tone. Only `"attention"` and `"unavailable"` surface as
    /// urgent badges; calm and neutral states stay quiet inside Health.
    pub const fn tone(self) -> &'static str {
        match self {
            Self::Ready => "ok",
            Self::Downloading | Self::Verifying => "neutral",
            Self::NotInstalledAuto
            | Self::NotInstalledManual
            | Self::OfflineRetrying
            | Self::MeteredHold
            | Self::Suppressed
            | Self::HostedUnavailable
            | Self::TargetUnsupported
            | Self::LaneDisabled
            | Self::NotOfferedYet => "calm",
            Self::LowDisk | Self::FailedIntegrity | Self::FailedRuntime => "attention",
            Self::Unknown => "unavailable",
        }
    }

    pub const fn is_urgent(self) -> bool {
        matches!(
            self,
            Self::LowDisk | Self::FailedIntegrity | Self::FailedRuntime | Self::Unknown
        )
    }

    pub const fn next_action(self, local_eligible_fallback: bool) -> &'static str {
        match self {
            Self::Ready | Self::TargetUnsupported | Self::NotOfferedYet => "none",
            Self::NotInstalledAuto | Self::OfflineRetrying => "wait_automatic",
            Self::NotInstalledManual
            | Self::MeteredHold
            | Self::Suppressed
            | Self::LowDisk
            | Self::FailedIntegrity
            | Self::FailedRuntime
            | Self::LaneDisabled => "open_settings",
            Self::Downloading | Self::Verifying | Self::Unknown => "open_status",
            Self::HostedUnavailable => {
                if local_eligible_fallback {
                    "open_thinking"
                } else {
                    "none"
                }
            }
        }
    }

    /// Whether nothing the journal does by itself ends this wait: a release has to offer the
    /// language, or the owner has to change a setting, install its pack or retry one that failed.
    /// Downloading, being offline, a metered line or a full disk are work still to be done.
    pub const fn waits_for_a_change(self) -> bool {
        matches!(
            self,
            Self::NotOfferedYet
                | Self::HostedUnavailable
                | Self::Suppressed
                | Self::NotInstalledManual
                | Self::FailedIntegrity
                | Self::FailedRuntime
                | Self::TargetUnsupported
        )
    }

    /// Whether the pack is coming without the owner choosing anything, a full disk or a metered
    /// line aside.
    pub const fn is_on_its_way(self) -> bool {
        matches!(
            self,
            Self::NotInstalledAuto
                | Self::Downloading
                | Self::Verifying
                | Self::OfflineRetrying
                | Self::MeteredHold
                | Self::LowDisk
        )
    }

    /// Content-free deferral reason emitted on `observe.transcribed` / exit-69 waits.
    pub const fn defer_reason(self) -> &'static str {
        match self {
            Self::Ready => "speech_pack_ready",
            Self::NotInstalledAuto => "speech_pack_not_installed_auto",
            Self::NotInstalledManual => "speech_pack_manual_required",
            Self::Downloading => "speech_pack_downloading",
            Self::Verifying => "speech_pack_verifying",
            Self::OfflineRetrying => "speech_pack_offline_retrying",
            Self::MeteredHold => "speech_pack_metered_hold",
            Self::Suppressed => "speech_pack_suppressed",
            Self::LowDisk => "speech_pack_low_disk",
            Self::FailedIntegrity => "speech_pack_failed_integrity",
            Self::FailedRuntime => "speech_pack_failed_runtime",
            Self::HostedUnavailable => "hosted_language_unavailable",
            Self::TargetUnsupported => "speech_target_unsupported",
            Self::LaneDisabled => "speech_lane_disabled",
            Self::NotOfferedYet => "speech_language_not_offered_yet",
            Self::Unknown => "speech_pack_unknown",
        }
    }
}

/// Host-local snapshot returned by [`HostSpeechReadiness`].
///
/// Carries strictly machine-local posture and cache metrics (never journal-portable policy
/// such as `auto_download` or per-language opt-outs, and never foreign journal names or paths).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostPackSnapshot {
    pub state: HostPackReadinessState,
    /// Present whenever an admitted generation is usable right now. Stays `Some(...)` even if a
    /// background upgrade failed so transcription continues on the admitted predecessor.
    pub usable_generation: Option<InstalledPackGeneration>,
    pub predecessor_usable: bool,
    pub update_status: PackUpdateStatus,
    pub upgrade_error_code: Option<String>,
    pub metered_connection: MeteredConnectionState,
    pub metered_detection_supported: bool,
    pub transfer: PackTransferEstimate,
    /// Installed verified bytes on disk for this physical family (`0` when not installed).
    pub disk_used_bytes: u64,
    /// Bytes immediately freed if this journal binding removes its logical claim (`0` when
    /// not installed or shared with another active language or another journal/installation).
    pub reclaimable_bytes: u64,
    /// Peak free space required on the host cache volume during staging/extraction + headroom.
    pub peak_install_bytes: Option<u64>,
    /// True when another language claim on this same journal binding also claims this physical
    /// family (`false` when sibling languages are merely offered and unclaimed).
    pub shared_with_other_languages: bool,
    /// True when another journal binding (either on this same installation or on another
    /// installation under this OS account) also claims this physical family. Strictly boolean:
    /// never discloses foreign journal names or paths.
    pub shared_with_other_journals: bool,
    /// True only when a retained, explicitly compatible, still-admitted predecessor generation is
    /// available for rollback on this host.
    pub rollback_available: bool,
    /// True when bundled offline attribution and licence notices are readable on this host.
    pub notices_available: bool,
    /// Opaque host-issued operation identifier while a cancellable transfer or update is active
    /// (`None` when idle). Required as `expected_operation_id` on `cancel` so a delayed cancel
    /// cannot suppress a newer job.
    pub operation_id: Option<String>,
    /// Monotonic host-local operation epoch (non-wire) used for stale-cancel fencing.
    pub operation_epoch: u64,
    /// Host-local claim epoch captured at admission (non-wire) used to fence Step-4 rollback
    /// strictly to the claim admitted by this install call without disturbing superseding claims.
    pub claim_epoch: Option<u64>,
    pub reason_code: Option<String>,
}

impl HostPackSnapshot {
    /// True only when a verified generation is usable on this host right now.
    pub fn usable_now(&self) -> bool {
        self.usable_generation.is_some()
    }

    /// Effective state presented to surfaces: when a usable admitted predecessor remains in
    /// service despite a pending/failed upgrade, readiness stays `Ready` while `update_status`
    /// and `upgrade_error_code` carry the upgrade condition separately.
    pub fn effective_state(&self) -> HostPackReadinessState {
        if self.usable_generation.is_some() {
            HostPackReadinessState::Ready
        } else {
            self.state
        }
    }

    /// Construct a dark/unsupported snapshot with zero host side effects.
    pub fn dark_unsupported(model_bytes: Option<u64>) -> Self {
        Self {
            state: HostPackReadinessState::TargetUnsupported,
            usable_generation: None,
            predecessor_usable: false,
            update_status: PackUpdateStatus::None,
            upgrade_error_code: None,
            metered_connection: MeteredConnectionState::Unknown,
            metered_detection_supported: false,
            transfer: PackTransferEstimate::partial_model_only(model_bytes),
            disk_used_bytes: 0,
            reclaimable_bytes: 0,
            peak_install_bytes: None,
            shared_with_other_languages: false,
            shared_with_other_journals: false,
            rollback_available: false,
            notices_available: false,
            operation_id: None,
            operation_epoch: 0,
            claim_epoch: None,
            reason_code: None,
        }
    }

    /// Construct a ready snapshot backed by an installed generation.
    pub fn ready(generation: InstalledPackGeneration, transfer: PackTransferEstimate) -> Self {
        let transfer = transfer.normalized();
        let disk_used = transfer.model_bytes.unwrap_or(0);
        Self {
            state: HostPackReadinessState::Ready,
            usable_generation: Some(generation),
            predecessor_usable: false,
            update_status: PackUpdateStatus::None,
            upgrade_error_code: None,
            metered_connection: MeteredConnectionState::Unmetered,
            metered_detection_supported: true,
            transfer,
            disk_used_bytes: disk_used,
            reclaimable_bytes: disk_used,
            peak_install_bytes: None,
            shared_with_other_languages: false,
            shared_with_other_journals: false,
            rollback_available: false,
            notices_available: true,
            operation_id: None,
            operation_epoch: 0,
            claim_epoch: None,
            reason_code: None,
        }
    }
}

/// Thinking `confidential_fallback.local_speech_state` vocabulary.
pub fn thinking_local_speech_state(
    offer_state: OfferState,
    target_eligible: bool,
    snapshot: &HostPackSnapshot,
) -> &'static str {
    if !target_eligible {
        return "unsupported_host";
    }
    match offer_state {
        OfferState::Baseline => "ready",
        OfferState::NotOffered => "unsupported_for_language",
        OfferState::Ga => {
            if snapshot.usable_now() {
                return "ready";
            }
            match snapshot.state {
                HostPackReadinessState::Ready => "unknown",
                HostPackReadinessState::NotInstalledAuto => "will_download_on_first_recording",
                HostPackReadinessState::NotInstalledManual => "manual_install_required",
                HostPackReadinessState::Downloading => "downloading",
                HostPackReadinessState::Verifying => "verifying",
                HostPackReadinessState::OfflineRetrying => "offline_retrying",
                HostPackReadinessState::MeteredHold => "metered_hold",
                HostPackReadinessState::Suppressed => "suppressed_on_host",
                HostPackReadinessState::LowDisk => "low_disk",
                HostPackReadinessState::FailedIntegrity => "failed_integrity",
                HostPackReadinessState::FailedRuntime => "failed_runtime",
                HostPackReadinessState::TargetUnsupported => "unsupported_host",
                HostPackReadinessState::HostedUnavailable
                | HostPackReadinessState::LaneDisabled
                | HostPackReadinessState::NotOfferedYet => "unsupported_for_language",
                HostPackReadinessState::Unknown => "unknown",
            }
        }
    }
}

/// Injectable host-pack readiness and demand contract implemented by the host pack manager
/// and deterministic test doubles.
pub trait HostSpeechReadiness: Send + Sync {
    /// Pure read-only probe. Must never trigger a download or mutate host suppression/policy.
    fn probe(&self, demand: &PackDemand) -> HostPackSnapshot;

    /// Express idempotent local demand on first eligible recording admission.
    ///
    /// `claimant_id` is an opaque SHA-256 key derived from journal and raw-unit identity (never a
    /// path or journal name) so repeated admission never double-counts and withdrawing one unit
    /// never cancels another unit or journal sharing the same physical pack family.
    fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot;

    /// Drop only `claimant_id`'s claim on `demand`. Must never cancel work owned by another
    /// claimant sharing the same profile or physical family.
    fn withdraw_demand(&self, _demand: &PackDemand, _claimant_id: &str) {}

    /// Acquire a pinned RAII lease on the currently admitted usable generation for the full
    /// lifetime of a recording decode session.
    #[allow(clippy::result_large_err)]
    fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot>;

    /// Whether Parakeet's model is on this computer. Where that isn't known, it is taken to be.
    fn parakeet_installed(&self) -> bool {
        true
    }

    /// Whether Parakeet answers right now. Where it has no server of its own, it always would.
    fn parakeet_answers(&self, _journal_root: &Path, _os: &str, _arch: &str) -> bool {
        true
    }

    /// Total deduplicated physical bytes currently occupied across all installed speech packs in
    /// this host account's cache (so shared families such as Hindi + Telugu are never double-counted).
    fn total_disk_used_bytes(&self) -> u64 {
        0
    }
}

/// Default dark production implementation: zero I/O, zero network traffic, never ready.
#[derive(Clone, Copy, Debug, Default)]
pub struct DarkHostSpeechReadiness;

impl HostSpeechReadiness for DarkHostSpeechReadiness {
    fn probe(&self, _demand: &PackDemand) -> HostPackSnapshot {
        HostPackSnapshot::dark_unsupported(None)
    }

    fn ensure_demand(&self, demand: &PackDemand, _claimant_id: &str) -> HostPackSnapshot {
        self.probe(demand)
    }

    fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot> {
        Err(self.probe(demand))
    }
}

/// Bundled offline attribution and licence notice text read from an installed or cataloged
/// generation on the host computer. Never contains host filesystem paths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechPackNoticeBundle {
    pub tag: String,
    pub family_id: String,
    pub generation_id: Option<String>,
    pub title: String,
    pub text: String,
}

/// Unacknowledged durable cold-cancel receipt emitted by the host speech-pack manager when a
/// cold download was cancelled on host before the caller finished persisting portable
/// `suppressed_languages` into `config/journal.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingColdCancelReceipt {
    pub language_tag: String,
    pub operation_id: String,
    pub operation_epoch: u64,
}

/// Result of an accepted or idempotently replayed host speech-pack cancel for one journal binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechPackCancelResult {
    pub snapshot: HostPackSnapshot,
    /// True when the cancelled transfer was an update while an admitted predecessor remained
    /// usable: callers MUST keep the predecessor ready and MUST NOT add the language to portable
    /// `suppressed_languages`.
    pub cancelled_update_only: bool,
    /// True when this request replayed an already-completed cancel for the same
    /// `expected_operation_id` with no newer job started (idempotent `200`, zero further mutation).
    pub idempotent_replay: bool,
    /// Host-committed operation epoch for this cancel receipt, allowing callers to acknowledge
    /// durable outbox receipts after persisting portable `suppressed_languages`.
    pub operation_epoch: Option<u64>,
}

/// Result of an accepted host speech-pack removal for one journal binding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechPackRemoveResult {
    pub reclaimed_bytes: u64,
    #[serde(default)]
    pub deferred_reclaim: bool,
    pub suppressed: bool,
}

/// Typed host-control error mapped cleanly to Convey Settings HTTP status + `ErrorEnvelope.reason_code`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeechPackControlError {
    UnsupportedLanguage,
    InvalidOperationId,
    MeteredHold,
    LowDisk {
        free_space_bytes: Option<u64>,
        required_space_bytes: Option<u64>,
    },
    RollbackUnavailable,
    NoticesUnavailable,
    JournalBindingMismatch,
    StaleOperation,
    Busy,
    Unavailable(String),
}

impl SpeechPackControlError {
    pub const fn reason_code(&self) -> &'static str {
        match self {
            Self::UnsupportedLanguage => "unsupported_language",
            Self::InvalidOperationId => "invalid_request_value",
            Self::MeteredHold => "metered_hold",
            Self::LowDisk { .. } => "low_disk",
            Self::RollbackUnavailable => "rollback_unavailable",
            Self::NoticesUnavailable => "notices_unavailable",
            Self::JournalBindingMismatch => "journal_binding_mismatch",
            Self::StaleOperation => "stale_operation",
            Self::Busy => "busy",
            Self::Unavailable(_) => "speech_pack_unavailable",
        }
    }
}

/// Host-local speech-pack operations invoked under the serving journal's authority (Convey
/// Settings › Transcription and optional headless CLI parity).
///
/// Every mutation takes an opaque `journal_binding_id` from [`super::journal_binding_id_for`] so
/// two journals on one installation hold independent physical claims and operation epochs, and a
/// stale page cannot mutate a newly switched journal. Per-operation `allow_metered` expires with
/// that operation and is never persisted as a permanent host grant.
pub trait HostSpeechPackControl: Send + Sync {
    /// Explicit install, offline pre-download, or one-shot `allow_metered` transfer.
    fn install(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError>;

    /// Cancel an active transfer for `journal_binding_id`, retaining resumable partial bytes and
    /// never cancelling another journal binding's active claim on the same shared family.
    ///
    /// `expected_operation_id` is mandatory (there is no unconditional cancel bypass): an empty
    /// token returns [`SpeechPackControlError::InvalidOperationId`], and a mismatch against the
    /// active/last-cancelled operation returns [`SpeechPackControlError::StaleOperation`] with
    /// zero state or portable-policy mutation. Repeating the exact cancel for the same completed
    /// `expected_operation_id` before any newer job starts returns `idempotent_replay: true`.
    /// Cancelling an update over an already-usable predecessor sets `cancelled_update_only: true`
    /// and preserves the predecessor ready and unsuppressed.
    fn cancel(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        expected_operation_id: &str,
    ) -> Result<SpeechPackCancelResult, SpeechPackControlError>;

    /// Retry or repair a failed transfer, failed update, or damaged generation.
    fn retry(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError>;

    /// Drop `journal_binding_id`'s logical claim and reclaim only unshared verified cache bytes.
    fn remove(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
    ) -> Result<SpeechPackRemoveResult, SpeechPackControlError>;

    /// Roll back `journal_binding_id` to a retained, explicitly compatible admitted predecessor.
    fn rollback(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
    ) -> Result<HostPackSnapshot, SpeechPackControlError>;

    /// Read bundled offline attribution and licence notices without network I/O or host paths.
    fn read_notices(
        &self,
        demand: &PackDemand,
    ) -> Result<SpeechPackNoticeBundle, SpeechPackControlError>;

    /// Notify the host manager that `journal_binding_id`'s portable `auto_download` preference
    /// changed (for example pausing active automatic transfers at a resumable boundary when turned
    /// off while leaving installed verified packs usable offline).
    fn on_auto_download_changed(&self, _journal_binding_id: &str, _auto_download: bool) {}

    /// List durable unacknowledged cold-cancel receipts recorded on host for `journal_binding_id`
    /// so callers can materialize portable `suppressed_languages` into `config/journal.json`
    /// before admitting any subsequent operation or automatic demand.
    fn pending_cold_cancel_receipts(
        &self,
        _journal_binding_id: &str,
    ) -> Result<Vec<PendingColdCancelReceipt>, SpeechPackControlError> {
        Ok(Vec::new())
    }

    /// Acknowledge a durable cold-cancel receipt once portable `suppressed_languages` has been
    /// committed to `config/journal.json`.
    fn acknowledge_cancel_receipt(
        &self,
        _journal_binding_id: &str,
        _language_tag: &str,
        _operation_epoch: u64,
    ) -> Result<(), SpeechPackControlError> {
        Ok(())
    }

    /// Compensate a failed post-install portable config write strictly for the work admitted by
    /// the preceding `install` call on `journal_binding_id`.
    ///
    /// Live host implementations fence cancellation and cleanup to the original journal binding
    /// and admitted `claim_epoch`, acknowledging compensation cold-cancel receipts so a transient
    /// config-write error never creates a ghost opt-out, while preserving any pre-existing usable
    /// pack or superseding claim.
    fn rollback_uncommitted_install(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        admitted: &HostPackSnapshot,
        pre_existing_usable: bool,
    ) {
        let cancel_returned_stale = if let Some(op_id) = admitted.operation_id.as_deref() {
            matches!(
                self.cancel(journal_binding_id, demand, op_id),
                Err(SpeechPackControlError::StaleOperation)
            )
        } else {
            false
        };
        if !pre_existing_usable && (admitted.operation_id.is_none() || cancel_returned_stale) {
            let _ = self.remove(journal_binding_id, demand);
        }
    }
}

/// Default dark production host-control adapter: fails closed with zero I/O or network traffic.
#[derive(Clone, Copy, Debug, Default)]
pub struct DarkHostSpeechPackControl;

impl HostSpeechPackControl for DarkHostSpeechPackControl {
    fn install(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
        _allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        Err(SpeechPackControlError::UnsupportedLanguage)
    }

    fn cancel(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
        expected_operation_id: &str,
    ) -> Result<SpeechPackCancelResult, SpeechPackControlError> {
        if expected_operation_id.trim().is_empty() {
            return Err(SpeechPackControlError::InvalidOperationId);
        }
        Err(SpeechPackControlError::UnsupportedLanguage)
    }

    fn retry(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
        _allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        Err(SpeechPackControlError::UnsupportedLanguage)
    }

    fn remove(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
    ) -> Result<SpeechPackRemoveResult, SpeechPackControlError> {
        Err(SpeechPackControlError::UnsupportedLanguage)
    }

    fn rollback(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        Err(SpeechPackControlError::RollbackUnavailable)
    }

    fn read_notices(
        &self,
        _demand: &PackDemand,
    ) -> Result<SpeechPackNoticeBundle, SpeechPackControlError> {
        Err(SpeechPackControlError::NoticesUnavailable)
    }
}
