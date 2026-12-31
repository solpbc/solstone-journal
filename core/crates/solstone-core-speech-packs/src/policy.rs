// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable host-local physical claim registry, per-`(installation_id, journal_id)`
//! generation inventories, operation epochs, cancel receipts, persisted async
//! install/upgrade/integrity fault records, conservative future/corrupt schema
//! refusal, and advisory `job.json` state.
//!
//! Authoritative owner intent (`auto_download`, per-language opt-outs) does NOT
//! live here — it travels with each journal's portable configuration.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use solstone_core_artifact_download::generation::{Generation, Member};
use solstone_core_journal_io::{
    AtomicWriteOptions, FileLock, LockOptions, atomic_replace, hold_lock,
};
use thiserror::Error;

use crate::catalog::FamilyDescriptor;
use crate::paths::SpeechPackPaths;
use crate::types::{CancelReceipt, HostPackReadinessState, JournalScope, MeteredConnectionState};

/// Current durable host-local state schema version.
pub const REGISTRY_SCHEMA_VERSION: u32 = 1;

/// Snapshot of a claim's prior committed activation recorded when an explicit
/// install/upgrade admission starts (`claim_epoch = for_claim_epoch`), so
/// `compensate_uncommitted_install` can restore the exact pre-attempt activation
/// even if the attempt bound an already-active generation or published a new one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollbackActivationSnapshot {
    pub for_claim_epoch: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prior_activated_digest: Option<String>,
}

/// One durable logical-language physical claim owned by a specific `(installation_id, journal_id)`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageClaim {
    pub family_id: String,
    pub profile_id: String,
    /// Durable ownership/GC retention of THIS language on THIS journal.
    pub desired: bool,
    /// Target descriptor digest currently requested for an in-flight/pending
    /// transfer or upgrade, separate from `active` retention.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_target_digest: Option<String>,
    /// Per-`(installation_id, journal_id, language_tag)` monotonic operation epoch
    /// bumped on fresh job start, publication, rollback, and removal.
    #[serde(default)]
    pub operation_epoch: u64,
    /// Ephemeral one-shot metered authorization strictly for THIS pending operation;
    /// cleared automatically on publish, failure, cancel, and startup reconciliation.
    #[serde(default)]
    pub pending_allow_metered_once: bool,
    pub claim_epoch: u64,
    /// Descriptor digest of the generation actually activated by THIS language claim
    /// (written only on bind, publication, rollback, or compensation — never on pending
    /// admission — so failed-save compensation can distinguish a sibling language that
    /// activated an upgrade from one that only warm-bound the predecessor).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_generation_digest: Option<String>,
    /// Pre-attempt activation snapshot scoped to `for_claim_epoch`, used strictly by
    /// `compensate_uncommitted_install` to restore this claim's prior committed
    /// activation without mislabeling committed generations on failed saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_rollback_activation: Option<RollbackActivationSnapshot>,
}

/// Persisted full generation inventory so multi-journal GC can protect
/// older-release generations even after a newer catalog drops that revision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishedGenerationRef {
    pub descriptor_digest: String,
    pub generation_key: String,
    pub unit: String,
    pub family_id: String,
    pub revision: String,
    pub published_epoch: u64,
    pub members: Vec<Member>,
}

impl PublishedGenerationRef {
    pub fn from_descriptor(
        descriptor: &FamilyDescriptor,
        published_epoch: u64,
    ) -> io::Result<Self> {
        let generation = descriptor.to_artifact_generation()?;
        Ok(Self {
            descriptor_digest: descriptor.descriptor_digest(),
            generation_key: generation.key(),
            unit: descriptor.unit.clone(),
            family_id: descriptor.family_id.clone(),
            revision: descriptor.revision.clone(),
            published_epoch,
            members: generation.files,
        })
    }

    pub fn to_artifact_generation(&self) -> io::Result<Generation> {
        // Accepts flat packs too, and gives them the same key as the flat constructor.
        let mut generation = Generation::nested(&self.unit, self.members.clone())?;
        generation.identity = serde_json::json!({
            "family_id": self.family_id,
            "revision": self.revision,
            "descriptor_digest": self.descriptor_digest,
        });
        Ok(generation)
    }
}

/// Persisted failure of a cold first-install async operation so `probe()` surfaces
/// truthful failure states after a paired client disconnects or restarts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallFailureRecord {
    pub target_descriptor_digest: String,
    pub state: HostPackReadinessState,
    pub error_code: String,
    pub detail: String,
    pub failed_epoch: u64,
}

/// Recorded failure of an attempted upgrade while an incumbent generation remains usable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpgradeFailureRecord {
    pub target_descriptor_digest: String,
    pub error_code: String,
    pub detail: String,
    pub failed_epoch: u64,
}

/// Per-`(installation_id, journal_id, family_id)` generation pointers, wake
/// watermarks, fault markers, and rollback suppression.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalFamilyRecord {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<PublishedGenerationRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predecessor: Option<PublishedGenerationRef>,
    #[serde(default)]
    pub published_epoch: u64,
    #[serde(default)]
    pub notified_epoch: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_install_error: Option<InstallFailureRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_upgrade_error: Option<UpgradeFailureRecord>,
    /// Set when cryptographic lease verification detects same-size tamper on
    /// `active`, so read-only `probe()` surfaces `FailedIntegrity` immediately.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_integrity_failed_digest: Option<String>,
    /// Descriptor digest explicitly rolled back from on this journal so automatic
    /// `ensure_demand` does not immediately auto-re-upgrade to the broken revision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rolled_back_from_digest: Option<String>,
    /// Set when an uncommitted admission published `active` and failed its Settings save,
    /// while a sibling language on this journal still held an activation on that same
    /// `active` digest; allows a sequential second sibling compensation to revert `active`
    /// to `predecessor` once no desired language retains an activation on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deferred_uncommitted_revert_digest: Option<String>,
}

/// All durable physical speech-pack claims, generation bindings, and operation
/// receipts for ONE journal on ONE installation.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalClaimRecord {
    #[serde(default)]
    pub claims: BTreeMap<String, LanguageClaim>,
    #[serde(default)]
    pub families: BTreeMap<String, JournalFamilyRecord>,
    /// Latest monotonic `operation_epoch` per `language_tag` (retained across cold
    /// cancel/remove so stale cancel actions cannot mutate newer jobs or packs).
    #[serde(default)]
    pub last_operation_epochs: BTreeMap<String, u64>,
    /// Stable receipt of the last cancel per `language_tag`, keyed to `operation_epoch`.
    #[serde(default)]
    pub last_cancel_receipts: BTreeMap<String, CancelReceipt>,
}

impl JournalClaimRecord {
    #[must_use]
    pub fn has_desired_claim_for_family(&self, family_id: &str) -> bool {
        self.claims
            .values()
            .any(|claim| claim.desired && claim.family_id == family_id)
    }

    #[must_use]
    pub fn has_desired_claim_for_language(&self, language_tag: &str, family_id: &str) -> bool {
        self.claims
            .get(language_tag)
            .is_some_and(|claim| claim.desired && claim.family_id == family_id)
    }

    #[must_use]
    pub fn has_pending_target_for_family(&self, family_id: &str, digest: &str) -> bool {
        self.claims.values().any(|claim| {
            claim.desired
                && claim.family_id == family_id
                && claim.pending_target_digest.as_deref() == Some(digest)
        })
    }

    #[must_use]
    pub fn current_operation_epoch(&self, language_tag: &str) -> u64 {
        self.last_operation_epochs
            .get(language_tag)
            .copied()
            .or_else(|| self.claims.get(language_tag).map(|c| c.operation_epoch))
            .unwrap_or(0)
    }
}

/// All independently fenced journals hosted under one `installation_id`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallationRecord {
    #[serde(default)]
    pub journals: BTreeMap<String, JournalClaimRecord>,
}

/// Complete host-local speech pack claim and receipt state at `<state_root>/state.json`.
///
/// Strictly free of authoritative account-level owner intent (`auto_download`,
/// per-language opt-outs, or sticky metered flags).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryState {
    pub schema_version: u32,
    #[serde(default)]
    pub epoch: u64,
    #[serde(default)]
    pub installations: BTreeMap<String, InstallationRecord>,
}

impl Default for RegistryState {
    fn default() -> Self {
        Self {
            schema_version: REGISTRY_SCHEMA_VERSION,
            epoch: 0,
            installations: BTreeMap::new(),
        }
    }
}

impl RegistryState {
    pub fn bump_epoch(&mut self) -> u64 {
        self.epoch = self.epoch.saturating_add(1);
        self.epoch
    }

    #[must_use]
    pub fn journal(&self, scope: &JournalScope) -> Option<&JournalClaimRecord> {
        self.installations
            .get(&scope.installation_id)
            .and_then(|inst| inst.journals.get(&scope.journal_id))
    }

    pub fn journal_mut(&mut self, scope: &JournalScope) -> &mut JournalClaimRecord {
        self.installations
            .entry(scope.installation_id.clone())
            .or_default()
            .journals
            .entry(scope.journal_id.clone())
            .or_default()
    }

    /// Iterate over every `(JournalScope, &JournalClaimRecord)` on this host.
    pub fn all_journals(&self) -> impl Iterator<Item = (JournalScope, &JournalClaimRecord)> {
        self.installations.iter().flat_map(|(inst_id, inst)| {
            inst.journals.iter().map(move |(journal_id, rec)| {
                (JournalScope::new(inst_id.clone(), journal_id.clone()), rec)
            })
        })
    }

    /// Whether ANY journal on this host holds a desired claim on `family_id`.
    #[must_use]
    pub fn any_journal_desires_family(&self, family_id: &str) -> bool {
        self.all_journals()
            .any(|(_, j)| j.has_desired_claim_for_family(family_id))
    }

    /// Whether ANY journal OTHER than `scope` holds a desired claim on `family_id`.
    #[must_use]
    pub fn any_other_journal_desires_family(&self, scope: &JournalScope, family_id: &str) -> bool {
        self.all_journals()
            .any(|(other, j)| &other != scope && j.has_desired_claim_for_family(family_id))
    }

    /// Whether ANY journal currently wants an active/pending transfer of the
    /// exact `(family_id, target_digest)` under the current metered posture.
    ///
    /// When `metered == MeteredConnectionState::Metered`, only claims carrying
    /// an active one-shot `pending_allow_metered_once == true` authorize
    /// continuing the transfer.
    #[must_use]
    pub fn any_journal_wants_pending_target(
        &self,
        family_id: &str,
        target_digest: &str,
        metered: MeteredConnectionState,
    ) -> bool {
        self.all_journals().any(|(_, j)| {
            j.claims.values().any(|claim| {
                claim.desired
                    && claim.family_id == family_id
                    && claim.pending_target_digest.as_deref() == Some(target_digest)
                    && (metered != MeteredConnectionState::Metered
                        || claim.pending_allow_metered_once)
            })
        })
    }

    /// Whether ANY journal wants `target_digest` ignoring metered posture (used
    /// to distinguish `MeteredBlocked` pause from explicit user cancellation).
    #[must_use]
    pub fn any_journal_wants_pending_target_any_network(
        &self,
        family_id: &str,
        target_digest: &str,
    ) -> bool {
        self.any_journal_wants_pending_target(
            family_id,
            target_digest,
            MeteredConnectionState::Unmetered,
        )
    }
}

/// Advisory progress record written to `<cache_root>/job.json` while `install.lock` is held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRecord {
    pub family_id: String,
    pub descriptor_digest: String,
    pub phase: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_received: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_total: Option<u64>,
    pub pid: u32,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("unsupported future speech pack state schema version {0}")]
    UnsupportedFutureSchema(u32),
    #[error("corrupt or unreadable speech pack state file {path}: {detail}")]
    CorruptState { path: String, detail: String },
    #[error("failed to acquire speech pack state lock: {0}")]
    Lock(String),
    #[error("speech pack state I/O error: {0}")]
    Io(#[from] io::Error),
}

/// Schema peek struct deliberately omitting `deny_unknown_fields` so a future
/// `schema_version: 2` containing brand-new fields classifies cleanly as
/// `StoreError::UnsupportedFutureSchema(2)` rather than `CorruptState`.
#[derive(Deserialize)]
struct SchemaProbe {
    schema_version: u32,
}

/// Read `state.json` strictly read-only without creating directories or lock sidecars.
///
/// Missing file returns `Ok(RegistryState::default())`. Empty, malformed,
/// unreadable, or `schema_version > 1` files fail closed so host claims and
/// generation inventories are never silently reset.
pub fn read_state_read_only(paths: &SpeechPackPaths) -> Result<RegistryState, StoreError> {
    let state_path = paths.state_file();
    let bytes = match read_bytes_with_windows_retry(&state_path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(RegistryState::default()),
        Err(err) => {
            return Err(StoreError::CorruptState {
                path: state_path.display().to_string(),
                detail: err.to_string(),
            });
        }
    };
    parse_state_bytes(&state_path, &bytes)
}

pub fn parse_state_bytes(path: &Path, bytes: &[u8]) -> Result<RegistryState, StoreError> {
    if bytes.is_empty() {
        return Err(StoreError::CorruptState {
            path: path.display().to_string(),
            detail: "state file is empty".to_owned(),
        });
    }
    let probe: SchemaProbe =
        serde_json::from_slice(bytes).map_err(|err| StoreError::CorruptState {
            path: path.display().to_string(),
            detail: err.to_string(),
        })?;
    if probe.schema_version > REGISTRY_SCHEMA_VERSION {
        return Err(StoreError::UnsupportedFutureSchema(probe.schema_version));
    }
    if probe.schema_version != REGISTRY_SCHEMA_VERSION {
        return Err(StoreError::CorruptState {
            path: path.display().to_string(),
            detail: format!("invalid schema_version {}", probe.schema_version),
        });
    }
    serde_json::from_slice::<RegistryState>(bytes).map_err(|err| StoreError::CorruptState {
        path: path.display().to_string(),
        detail: err.to_string(),
    })
}

pub fn lock_state(paths: &SpeechPackPaths) -> Result<FileLock, StoreError> {
    lock_state_for(paths, LockOptions::default().timeout)
}

pub(crate) fn lock_state_for(
    paths: &SpeechPackPaths,
    timeout: Duration,
) -> Result<FileLock, StoreError> {
    if let Some(parent) = paths.state_file().parent() {
        fs::create_dir_all(parent)?;
    }
    hold_lock(
        paths.state_file(),
        LockOptions {
            timeout,
            ..LockOptions::default()
        },
    )
    .map_err(|err| StoreError::Lock(err.to_string()))
}

pub fn write_state_locked(
    paths: &SpeechPackPaths,
    _lock: &FileLock,
    state: &RegistryState,
) -> Result<(), StoreError> {
    if state.schema_version != REGISTRY_SCHEMA_VERSION {
        return Err(StoreError::UnsupportedFutureSchema(state.schema_version));
    }
    if let Some(parent) = paths.state_file().parent() {
        fs::create_dir_all(parent)?;
    }
    let mut bytes = serde_json::to_vec_pretty(state)
        .map_err(|err| io::Error::other(format!("serialize state: {err}")))?;
    bytes.push(b'\n');
    atomic_replace(paths.state_file(), &bytes, AtomicWriteOptions::default())
        .map_err(|err| io::Error::other(err.to_string()))?;
    Ok(())
}

/// Atomically mutate `state.json` under its short sidecar lock.
/// Refuses without writing if the existing file is corrupt or a newer schema.
pub fn update_state<T>(
    paths: &SpeechPackPaths,
    mutate: impl FnOnce(&mut RegistryState) -> Result<T, StoreError>,
) -> Result<T, StoreError> {
    // Check existing state BEFORE creating `state_root` or any lock sidecar so
    // corrupt/future schema files fail closed with zero disk mutations.
    let _ = read_state_read_only(paths)?;
    let lock = lock_state(paths)?;
    let mut state = read_state_read_only(paths)?;
    let value = mutate(&mut state)?;
    write_state_locked(paths, &lock, &state)?;
    Ok(value)
}

/// Read `<cache_root>/job.json` strictly read-only without creating files.
#[must_use]
pub fn read_job_read_only(paths: &SpeechPackPaths) -> Option<JobRecord> {
    let bytes = read_bytes_with_windows_retry(&paths.job_file()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn write_job(paths: &SpeechPackPaths, job: &JobRecord) -> io::Result<()> {
    fs::create_dir_all(&paths.cache_root)?;
    let mut bytes = serde_json::to_vec_pretty(job).map_err(io::Error::other)?;
    bytes.push(b'\n');
    atomic_replace(paths.job_file(), &bytes, AtomicWriteOptions::default())
        .map_err(|err| io::Error::other(err.to_string()))
}

pub fn remove_job(paths: &SpeechPackPaths) {
    let _ = fs::remove_file(paths.job_file());
}

fn read_bytes_with_windows_retry(path: &Path) -> io::Result<Vec<u8>> {
    #[cfg(windows)]
    {
        for attempt in 0..6 {
            match fs::read(path) {
                Ok(bytes) => return Ok(bytes),
                Err(err)
                    if attempt < 5
                        && matches!(err.raw_os_error(), Some(32) | Some(33) | Some(5)) =>
                {
                    thread::sleep(Duration::from_millis(2));
                }
                Err(err) => return Err(err),
            }
        }
        fs::read(path)
    }
    #[cfg(not(windows))]
    {
        let _ = (thread::yield_now, Duration::ZERO);
        fs::read(path)
    }
}
