// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop host speech-pack adapter bridging spoken-language routing/control contracts to
//! `solstone-core-speech-packs`, with acyclic lock ordering, pre-shutdown worker handoff,
//! bidirectional startup reconciliation, and fail-closed corrupt-config handling.

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak, mpsc};
use std::thread;
use std::time::Duration;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender};
use solstone_core_installation_identity::{
    OwnerBase, PlatformTag, load_installation_binding, namespace_name, owner_base,
    root_token_from_path,
};
use solstone_core_journal::resolve_identity_root_from_executable_dir;
use solstone_core_journal_config::speech_language::{
    ActiveSpeechLane, CanonicalizeOutcome, JournalSpeechPackPolicy, OfferState, ReleaseCatalog,
    SpeechSelectionInput, TRANSCRIBE_SPEECH_PACKS_KEY, apply_journal_speech_pack_policy,
    canonicalize_speech_language, catalog_with_optional_journal_pilots, resolve_speech_language,
};
use solstone_core_journal_config::{read_journal_config, read_journal_config_bound};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::whole_journal_restore::{
    TargetUseOwner, begin_target_use, whole_journal_restore_blocks,
};
use solstone_core_speech_packs as sp;
use tokio::sync::Notify;

use super::intent::{
    claimant_id_for, list_intents, segment_dir_for_unit, segment_is_tombstoned, source_is_analyzed,
    source_is_exhausted_failed,
};
use super::readiness::{
    GenerationLease, HostPackReadinessState, HostPackSnapshot, HostSpeechPackControl,
    HostSpeechReadiness, InstalledPackGeneration, MeteredConnectionState, PackDemand,
    PackTransferEstimate, PackUpdateStatus, PendingColdCancelReceipt, SpeechPackCancelResult,
    SpeechPackControlError, SpeechPackNoticeBundle, SpeechPackRemoveResult,
};
use super::wake::{CallosumSpeechWakeSink, SpeechWakeCoordinator, SpeechWakeSink, WakeReport};
use super::{
    HostedSpeechCapabilities, SpeechRouteDecision, active_speech_lane_from_config,
    evaluate_speech_route, hold_speech_pack_policy_lock_bound,
    read_journal_speech_pack_policy_strict,
};

/// Callosum tract used by short-lived transcribe workers to notify Convey of new local pack demand.
pub const SPEECH_PACK_DEMAND_TRACT: &str = "speech";
/// Callosum event name emitted on [`SPEECH_PACK_DEMAND_TRACT`] after committing pending demand.
pub const SPEECH_PACK_DEMAND_EVENT: &str = "pack_demand";

const WAKE_BRIDGE_CALLOSUM_TIMEOUT: Duration = Duration::from_millis(250);
const DEMAND_SIGNAL_CALLOSUM_TIMEOUT: Duration = Duration::from_millis(500);
const EXE_FALLBACK_DOMAIN: &[u8] = b"solstone-speech-pack-exe-v1\0";

/// Emit a best-effort content-free `speech.pack_demand` hint on `health/callosum.sock` so a
/// running Convey coordinator picks up a worker-committed durable demand immediately.
pub fn emit_speech_pack_demand(journal_root: &Path, demand: &PackDemand) -> Result<(), String> {
    let envelope = CallosumEnvelope {
        tract: SPEECH_PACK_DEMAND_TRACT.to_owned(),
        event: SPEECH_PACK_DEMAND_EVENT.to_owned(),
        ts: None,
        extra: Map::from_iter([
            ("language_tag".to_owned(), json!(demand.language_tag)),
            ("family_id".to_owned(), json!(demand.family_id)),
            ("profile_id".to_owned(), json!(demand.profile_id)),
        ]),
    };
    let mut line = serde_json::to_string(&envelope).map_err(|error| error.to_string())?;
    line.push('\n');
    let sender = CallosumOneShotSender::new(
        journal_root.join("health/callosum.sock"),
        DEMAND_SIGNAL_CALLOSUM_TIMEOUT,
    );
    sender.send_line(&line).map_err(|error| error.to_string())
}

/// Derive the opaque host-local `installation_id` for the currently executing binary so Convey,
/// embedded desktop hosts, and spawned transcribe workers share one consistent `JournalScope`.
#[must_use]
pub fn derive_speech_pack_installation_id() -> String {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    derive_speech_pack_installation_id_for_executable_dir(&exe_dir, None)
}

/// Pure, testable `installation_id` derivation from an explicit executable directory and optional
/// [`OwnerBase`] override. Never emits raw filesystem paths.
#[must_use]
pub fn derive_speech_pack_installation_id_for_executable_dir(
    executable_dir: &Path,
    owner_base_override: Option<&OwnerBase>,
) -> String {
    let identity_root = resolve_identity_root_from_executable_dir(executable_dir).or_else(|| {
        executable_dir
            .ancestors()
            .find(|path| path.join("pyproject.toml").is_file())
            .map(Path::to_path_buf)
    });

    if let Some(root) = identity_root
        && let Ok(root_token) = root_token_from_path(&root)
    {
        let resolved_owner = owner_base_override.cloned().or_else(|| owner_base().ok());
        if let Some(owner) = resolved_owner
            && let Ok(binding) = load_installation_binding(&owner, &root_token)
        {
            return binding.id.as_hex();
        }
        return format!(
            "root:{}",
            namespace_name(PlatformTag::current(), &root_token).as_hex()
        );
    }

    let canonical_dir =
        fs::canonicalize(executable_dir).unwrap_or_else(|_| executable_dir.to_path_buf());
    let mut hasher = Sha256::new();
    hasher.update(EXE_FALLBACK_DOMAIN);
    hasher.update(std::env::consts::OS.as_bytes());
    hasher.update(b"\0");
    hasher.update(std::env::consts::ARCH.as_bytes());
    hasher.update(b"\0");
    hasher.update(canonical_dir.as_os_str().as_encoded_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    format!("exe:{hex}")
}

/// Fail-closed pre-runtime readiness probe used until the signed native speech worker verifier is
/// wired. Ensures no staged pack ever publishes as `Ready` without runtime binary verification.
#[derive(Clone, Copy, Debug, Default)]
pub struct DarkRuntimeReadinessProbe;

impl sp::PackReadinessProbe for DarkRuntimeReadinessProbe {
    fn verify_staged(
        &self,
        _descriptor: &sp::FamilyDescriptor,
        _staged_dir: &Path,
    ) -> Result<(), String> {
        Err("optional speech runtime verifier is not available in this build".to_owned())
    }
}

/// Acyclic, L1-fenced wake bridge invoked by `HostSpeechPackManager` after atomic generation
/// publication (while `install.lock` may still be held).
///
/// Strictly avoids acquiring L2 (`health/speech-pack-policy.lock`) or any `install.lock` path,
/// uses a bounded Callosum wake sink, returns `Err` when restore is active or delivery fails (so
/// `notified_epoch` does not advance prematurely), and signals `wake_retry_notify` so the Convey
/// coordinator retries outside installer locks.
struct SpeechPackWakeBridge {
    manager: Mutex<Weak<sp::HostSpeechPackManager>>,
    journal_root: PathBuf,
    scope: sp::JournalScope,
    catalog: ReleaseCatalog,
    hosted_caps: HostedSpeechCapabilities,
    wake_coordinator: Arc<SpeechWakeCoordinator>,
    wake_sink: Arc<dyn SpeechWakeSink>,
    wake_retry_notify: Arc<Notify>,
    os: &'static str,
    arch: &'static str,
}

impl SpeechPackWakeBridge {
    fn attach_manager(&self, manager: &Arc<sp::HostSpeechPackManager>) {
        *self.manager.lock().expect("lock wake bridge manager") = Arc::downgrade(manager);
    }
}

impl sp::WakeSink for SpeechPackWakeBridge {
    fn notify_route_ready(&self, event: &sp::WakeEvent) -> Result<(), String> {
        if event.scope != self.scope {
            return Ok(());
        }
        if whole_journal_restore_blocks(&self.journal_root) {
            self.wake_retry_notify.notify_one();
            return Err("restore_in_progress".to_owned());
        }
        let target_use = match begin_target_use(&self.journal_root) {
            Ok(guard) => guard,
            Err(_) => {
                self.wake_retry_notify.notify_one();
                return Err("restore_in_progress".to_owned());
            }
        };
        let Some(manager) = self
            .manager
            .lock()
            .expect("lock wake bridge manager")
            .upgrade()
        else {
            return Err("manager_dropped".to_owned());
        };
        let root = target_use.root();
        let config_read = match read_journal_config_bound(root.as_ref()) {
            Ok(read) => read,
            Err(_) => {
                return Err("corrupt_journal_config".to_owned());
            }
        };
        let policy = match config_read.config.as_ref() {
            Some(map) => match read_journal_speech_pack_policy_strict(map) {
                Ok(policy) => policy,
                Err(_) => return Err("corrupt_journal_config".to_owned()),
            },
            None => JournalSpeechPackPolicy::default(),
        };
        let ro_readiness = ReadOnlyManagerReadiness {
            manager,
            policy,
            corrupt_config: false,
        };
        let report = self.wake_coordinator.wake_runnable(
            &self.journal_root,
            config_read.config.as_ref(),
            &self.catalog,
            &ro_readiness,
            &self.hosted_caps,
            self.wake_sink.as_ref(),
            self.os,
            self.arch,
        );
        drop(target_use);
        if !report.errors.is_empty() {
            self.wake_retry_notify.notify_one();
            return Err("wake_delivery_failed".to_owned());
        }
        Ok(())
    }
}

/// Lightweight read-only readiness view used inside `SpeechPackWakeBridge` and
/// `reconcile_journal_speech_state` Step D so wake scans never acquire L2 or `install.lock`.
struct ReadOnlyManagerReadiness {
    manager: Arc<sp::HostSpeechPackManager>,
    policy: JournalSpeechPackPolicy,
    corrupt_config: bool,
}

impl HostSpeechReadiness for ReadOnlyManagerReadiness {
    fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
        if self.corrupt_config {
            return corrupt_config_snapshot();
        }
        let intent = sp::JournalSpeechIntent {
            auto_download: self.policy.auto_download,
            opted_out: self.policy.is_suppressed(&demand.language_tag),
        };
        convert_snapshot(self.manager.probe(&to_2a_demand(demand), intent), None)
    }

    fn ensure_demand(&self, demand: &PackDemand, _claimant_id: &str) -> HostPackSnapshot {
        self.probe(demand)
    }

    fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
        self.manager
            .withdraw_demand(&to_2a_demand(demand), claimant_id);
    }

    fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot> {
        Err(self.probe(demand))
    }

    fn total_disk_used_bytes(&self) -> u64 {
        self.manager.total_disk_used_bytes().unwrap_or(0)
    }
}

/// Summary returned by [`reconcile_journal_speech_state`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpeechPackReconcileReport {
    pub skipped_read_only: bool,
    pub skipped_restore: bool,
    pub aborted_corrupt_config: bool,
    pub materialized_cold_cancels: usize,
    pub removed_suppressed_claims: usize,
    pub startup_reconcile_wakes: usize,
    pub resumed_pending_transfers: usize,
    pub started_waiting_intents: usize,
    pub wake_report: WakeReport,
}

/// Desktop host service wrapping [`sp::HostSpeechPackManager`] and implementing both
/// [`HostSpeechReadiness`] and [`HostSpeechPackControl`] for one bound journal.
pub struct LiveHostSpeechPackService {
    journal_root: PathBuf,
    scope: sp::JournalScope,
    catalog: ReleaseCatalog,
    hosted_caps: HostedSpeechCapabilities,
    manager: Arc<sp::HostSpeechPackManager>,
    fetch_authority: Arc<dyn sp::FetchAuthority>,
    wake_coordinator: Arc<SpeechWakeCoordinator>,
    wake_sink: Arc<dyn SpeechWakeSink>,
    wake_retry_notify: Arc<Notify>,
    worker_mode: bool,
    read_only: bool,
    os: &'static str,
    arch: &'static str,
}

impl LiveHostSpeechPackService {
    /// Construct the long-lived Convey host service (read-write or `--read-only`), using
    /// account-scoped host paths, the compiled speech-pack catalog, `ProductionFetchAuthority`,
    /// and the fail-closed [`DarkRuntimeReadinessProbe`].
    pub fn production_host(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        read_only: bool,
    ) -> io::Result<Arc<Self>> {
        let paths = sp::SpeechPackPaths::for_current_account()?;
        let installation_id = derive_speech_pack_installation_id();
        let scope = sp::JournalScope::from_journal_path(installation_id, &journal_root)?;
        let pack_catalog = sp::SpeechPackCatalog::compiled()
            .map_err(|error| io::Error::other(error.to_string()))?;
        let mut config = sp::HostSpeechPackConfig::new(paths, scope, pack_catalog);
        config.fetch_authority = Arc::new(sp::ProductionFetchAuthority);
        config.fetch_transport = Arc::new(sp::ProductionFetchTransport);
        config.readiness_probe = Arc::new(DarkRuntimeReadinessProbe);
        let wake_sink: Arc<dyn SpeechWakeSink> =
            Arc::new(CallosumSpeechWakeSink::for_journal_with_timeout(
                &journal_root,
                WAKE_BRIDGE_CALLOSUM_TIMEOUT,
            ));
        Ok(Self::with_config(
            journal_root,
            catalog,
            HostedSpeechCapabilities::production_default(),
            Arc::new(SpeechWakeCoordinator::new()),
            wake_sink,
            config,
            read_only,
        ))
    }

    /// Construct the short-lived transcribe-worker handoff service.
    ///
    /// Calls `manager.shutdown_and_join()` once at construction so `ensure_demand` still
    /// fast-binds already-sealed local packs (zero network) and commits durable
    /// `pending_target_digest` claims, while its spawned worker thread exits before touching
    /// `cache_root`, `install.lock`, `job.json`, or `.fetch/`. The worker then joins that thread
    /// and emits `speech.pack_demand` to Convey.
    pub fn production_worker(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
    ) -> io::Result<Arc<Self>> {
        let paths = sp::SpeechPackPaths::for_current_account()?;
        let installation_id = derive_speech_pack_installation_id();
        let scope = sp::JournalScope::from_journal_path(installation_id, &journal_root)?;
        let pack_catalog = sp::SpeechPackCatalog::compiled()
            .map_err(|error| io::Error::other(error.to_string()))?;
        let mut config = sp::HostSpeechPackConfig::new(paths, scope, pack_catalog);
        config.fetch_authority = Arc::new(sp::ProductionFetchAuthority);
        config.fetch_transport = Arc::new(sp::ProductionFetchTransport);
        config.readiness_probe = Arc::new(DarkRuntimeReadinessProbe);
        let wake_sink: Arc<dyn SpeechWakeSink> =
            Arc::new(CallosumSpeechWakeSink::for_journal_with_timeout(
                &journal_root,
                WAKE_BRIDGE_CALLOSUM_TIMEOUT,
            ));
        Ok(Self::with_worker_config(
            journal_root,
            catalog,
            HostedSpeechCapabilities::production_default(),
            Arc::new(SpeechWakeCoordinator::new()),
            wake_sink,
            config,
        ))
    }

    /// Construct a host service from explicit injected configuration and wake plumbing.
    pub fn with_config(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        hosted_caps: HostedSpeechCapabilities,
        wake_coordinator: Arc<SpeechWakeCoordinator>,
        wake_sink: Arc<dyn SpeechWakeSink>,
        mut config: sp::HostSpeechPackConfig,
        read_only: bool,
    ) -> Arc<Self> {
        let scope = config.scope.clone();
        let fetch_authority = Arc::clone(&config.fetch_authority);
        let wake_retry_notify = Arc::new(Notify::new());
        let wake_bridge = Arc::new(SpeechPackWakeBridge {
            manager: Mutex::new(Weak::new()),
            journal_root: journal_root.clone(),
            scope: scope.clone(),
            catalog: catalog.clone(),
            hosted_caps: hosted_caps.clone(),
            wake_coordinator: Arc::clone(&wake_coordinator),
            wake_sink: Arc::clone(&wake_sink),
            wake_retry_notify: Arc::clone(&wake_retry_notify),
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        });
        config.wake_sink = Arc::clone(&wake_bridge) as Arc<dyn sp::WakeSink>;
        let manager = Arc::new(sp::HostSpeechPackManager::new(config));
        wake_bridge.attach_manager(&manager);
        Arc::new(Self {
            journal_root,
            scope,
            catalog,
            hosted_caps,
            manager,
            fetch_authority,
            wake_coordinator,
            wake_sink,
            wake_retry_notify,
            worker_mode: false,
            read_only,
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        })
    }

    /// Construct a worker-handoff service from explicit injected configuration.
    pub fn with_worker_config(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        hosted_caps: HostedSpeechCapabilities,
        wake_coordinator: Arc<SpeechWakeCoordinator>,
        wake_sink: Arc<dyn SpeechWakeSink>,
        config: sp::HostSpeechPackConfig,
    ) -> Arc<Self> {
        let scope = config.scope.clone();
        let fetch_authority = Arc::clone(&config.fetch_authority);
        let wake_retry_notify = Arc::new(Notify::new());
        let manager = Arc::new(sp::HostSpeechPackManager::new(config));
        // Pre-shutdown the manager BEFORE any demand is processed so `run_install_job_inner`
        // exits on its first line (before `create_dir_all`, `install.lock`, `job.json`, or
        // `.fetch/`) while `try_bind_already_sealed_local` and `commit_pending_claim` still run.
        manager.shutdown_and_join();
        Arc::new(Self {
            journal_root,
            scope,
            catalog,
            hosted_caps,
            manager,
            fetch_authority,
            wake_coordinator,
            wake_sink,
            wake_retry_notify,
            worker_mode: true,
            read_only: false,
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        })
    }

    #[must_use]
    pub fn journal_root(&self) -> &Path {
        &self.journal_root
    }

    #[must_use]
    pub fn journal_binding_id(&self) -> &str {
        &self.scope.journal_id
    }

    #[must_use]
    pub fn installation_id(&self) -> &str {
        &self.scope.installation_id
    }

    #[must_use]
    pub fn scope(&self) -> &sp::JournalScope {
        &self.scope
    }

    #[must_use]
    pub fn catalog(&self) -> &ReleaseCatalog {
        &self.catalog
    }

    #[must_use]
    pub fn hosted_caps(&self) -> &HostedSpeechCapabilities {
        &self.hosted_caps
    }

    #[must_use]
    pub fn manager(&self) -> &Arc<sp::HostSpeechPackManager> {
        &self.manager
    }

    #[must_use]
    pub fn wake_coordinator(&self) -> &Arc<SpeechWakeCoordinator> {
        &self.wake_coordinator
    }

    #[must_use]
    pub fn wake_sink(&self) -> &Arc<dyn SpeechWakeSink> {
        &self.wake_sink
    }

    #[must_use]
    pub fn wake_retry_notify(&self) -> Arc<Notify> {
        Arc::clone(&self.wake_retry_notify)
    }

    #[must_use]
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    #[must_use]
    pub fn is_worker_mode(&self) -> bool {
        self.worker_mode
    }

    /// Pure read-only check whether this journal currently has an unnotified published wake or an
    /// `OfflineRetrying` / pending transfer that benefits from bounded coordinator backoff retries.
    #[must_use]
    pub fn has_pending_retry_or_wake(&self) -> bool {
        if self.read_only || !self.manager.paths().state_file().exists() {
            return false;
        }
        let Ok(state) = sp::policy::read_state_read_only(self.manager.paths()) else {
            return false;
        };
        let Some(journal) = state.journal(&self.scope) else {
            return false;
        };
        let has_pending_wake = journal.families.iter().any(|(family_id, fam)| {
            journal.has_desired_claim_for_family(family_id)
                && fam.published_epoch > fam.notified_epoch
        });
        let has_offline_error = journal.families.values().any(|fam| {
            fam.last_install_error
                .as_ref()
                .is_some_and(|err| err.state == sp::HostPackReadinessState::OfflineRetrying)
        });
        let has_pending_claim = journal
            .claims
            .values()
            .any(|claim| claim.desired && claim.pending_target_digest.is_some());
        has_pending_wake || has_offline_error || has_pending_claim
    }

    /// Signal background transfers to stop at a resumable boundary and wait up to `timeout` for
    /// worker threads to join. Preserves `.part` checkpoints and `pending_target_digest`.
    /// Returns `true` if all workers joined within `timeout`.
    pub fn shutdown_and_join_bounded(&self, timeout: Duration) -> bool {
        let manager = Arc::clone(&self.manager);
        let (tx, rx) = mpsc::sync_channel::<()>(1);
        let spawn_result = thread::Builder::new()
            .name("speech-pack-shutdown".to_owned())
            .spawn(move || {
                manager.shutdown_and_join();
                let _ = tx.send(());
            });
        match spawn_result {
            Ok(_) => rx.recv_timeout(timeout).is_ok(),
            Err(_) => {
                self.manager.shutdown_and_join();
                true
            }
        }
    }

    fn check_binding(&self, journal_binding_id: &str) -> Result<(), SpeechPackControlError> {
        if journal_binding_id != self.scope.journal_id {
            return Err(SpeechPackControlError::JournalBindingMismatch);
        }
        Ok(())
    }

    fn read_policy_strict(&self) -> Result<JournalSpeechPackPolicy, &'static str> {
        let read = read_journal_config(&self.journal_root).map_err(|_| "corrupt_journal_config")?;
        match read.config.as_ref() {
            Some(map) => read_journal_speech_pack_policy_strict(map),
            None => Ok(JournalSpeechPackPolicy::default()),
        }
    }

    fn read_intent_strict(
        &self,
        language_tag: &str,
    ) -> Result<sp::JournalSpeechIntent, &'static str> {
        let policy = self.read_policy_strict()?;
        Ok(sp::JournalSpeechIntent {
            auto_download: policy.auto_download,
            opted_out: policy.is_suppressed(language_tag),
        })
    }

    fn preflight_explicit_install(
        &self,
        demand_2a: &sp::PackDemand,
    ) -> Result<(), SpeechPackControlError> {
        let Some(family) = self.manager.catalog().family(&demand_2a.family_id) else {
            return Err(SpeechPackControlError::UnsupportedLanguage);
        };
        if family
            .profile_for_demand(&demand_2a.profile_id, &demand_2a.language_tag)
            .is_none()
        {
            return Err(SpeechPackControlError::UnsupportedLanguage);
        }
        if !self.manager.catalog().is_descriptor_admitted(family) {
            return Err(SpeechPackControlError::UnsupportedLanguage);
        }
        // Verify fetch mintability BEFORE checking disk headroom so dark/withdrawn/unmintable
        // packs return `UnsupportedLanguage` even on a low-disk computer.
        for member in &family.members {
            self.fetch_authority
                .mint_member(&family.unit, member)
                .map_err(|err| redact_speech_pack_error(&err))?;
        }
        // Skip disk preflight when the exact target generation is already structurally complete
        // locally (allowing zero-network fast-bind on a low-disk or metered machine).
        let already_sealed = family.to_artifact_generation().ok().is_some_and(|inv| {
            let gen_dir = inv.directory(&self.manager.paths().generations_root());
            sp::disk::generation_structurally_complete_for_inventory(&inv, &gen_dir)
        });
        if !already_sealed {
            let plan = self
                .manager
                .plan(demand_2a)
                .map_err(|err| redact_speech_pack_error(&err))?;
            if !plan.has_enough_disk_space() {
                return Err(SpeechPackControlError::LowDisk {
                    free_space_bytes: plan.free_space_bytes,
                    required_space_bytes: Some(plan.required_space_bytes),
                });
            }
        }
        Ok(())
    }

    fn start_explicit_install(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        self.check_binding(journal_binding_id)?;
        if self.read_only {
            return Err(SpeechPackControlError::Unavailable("read_only".to_owned()));
        }
        let demand_2a = to_2a_demand(demand);
        self.preflight_explicit_install(&demand_2a)?;
        let metered = if allow_metered {
            sp::MeteredOverride::AllowOnce
        } else {
            sp::MeteredOverride::DeferOnMetered
        };
        let snap = self
            .manager
            .start_install(&demand_2a, metered)
            .map_err(|err| redact_speech_pack_error(&err))?;
        let claim_epoch = sp::policy::read_state_read_only(self.manager.paths())
            .ok()
            .and_then(|st| {
                st.journal(&self.scope)
                    .and_then(|j| j.claims.get(&demand.language_tag))
                    .map(|c| c.claim_epoch)
            })
            .or_else(|| snap.operation_id.as_ref().map(|_| snap.operation_epoch));
        Ok(convert_snapshot(snap, claim_epoch))
    }

    fn has_pending_target_for_language(&self, language_tag: &str) -> bool {
        sp::policy::read_state_read_only(self.manager.paths())
            .ok()
            .and_then(|st| {
                st.journal(&self.scope)
                    .and_then(|j| j.claims.get(language_tag))
                    .map(|c| c.desired && c.pending_target_digest.is_some())
            })
            .unwrap_or(false)
    }

    /// Test-only builder exposing a controlled loopback `LiveHostSpeechPackService` to downstream
    /// crate integration tests without requiring those crates to depend directly on
    /// `solstone-core-speech-packs`.
    #[cfg(feature = "runtime-fetch-test")]
    #[allow(clippy::too_many_arguments)]
    pub fn for_loopback_test(
        journal_root: PathBuf,
        cache_root: PathBuf,
        state_root: PathBuf,
        installation_id: impl Into<String>,
        catalog: ReleaseCatalog,
        pack_catalog_toml: &str,
        base_url: impl Into<String>,
        allow_mint: bool,
        use_dark_runtime_probe: bool,
        free_space_bytes: Option<u64>,
        metered_state: MeteredConnectionState,
        worker_mode: bool,
        read_only: bool,
        wake_coordinator: Arc<SpeechWakeCoordinator>,
        wake_sink: Arc<dyn SpeechWakeSink>,
    ) -> Arc<Self> {
        let descriptor = sp::FamilyDescriptor::from_toml_str(pack_catalog_toml)
            .expect("valid test speech pack descriptor");
        let pack_catalog = sp::SpeechPackCatalog::from_families(vec![descriptor])
            .expect("valid test speech pack catalog");
        let scope = sp::JournalScope::from_journal_path(installation_id, &journal_root)
            .expect("journal scope for loopback test");
        let paths = sp::SpeechPackPaths::new(cache_root, state_root);
        let mut config = sp::HostSpeechPackConfig::new(paths, scope, pack_catalog);
        config.headroom_bytes = 0;
        config.fetch_authority = if allow_mint {
            Arc::new(sp::FixtureFetchAuthority::allow_all())
        } else {
            Arc::new(sp::ProductionFetchAuthority)
        };
        config.fetch_transport = Arc::new(sp::LoopbackFetchTransport::new(base_url));
        config.readiness_probe = if use_dark_runtime_probe {
            Arc::new(DarkRuntimeReadinessProbe)
        } else {
            Arc::new(sp::StructuralNoticeProbe)
        };
        config.metered_provider = Arc::new(sp::StaticMeteredProvider(match metered_state {
            MeteredConnectionState::Unmetered => sp::MeteredConnectionState::Unmetered,
            MeteredConnectionState::Metered => sp::MeteredConnectionState::Metered,
            MeteredConnectionState::Unknown => sp::MeteredConnectionState::Unknown,
        }));
        if let Some(free) = free_space_bytes {
            config.disk_provider = Arc::new(StaticTestDiskProvider { available: free });
        }
        if worker_mode {
            Self::with_worker_config(
                journal_root,
                catalog,
                HostedSpeechCapabilities::production_default(),
                wake_coordinator,
                wake_sink,
                config,
            )
        } else {
            Self::with_config(
                journal_root,
                catalog,
                HostedSpeechCapabilities::production_default(),
                wake_coordinator,
                wake_sink,
                config,
                read_only,
            )
        }
    }
}

#[cfg(feature = "runtime-fetch-test")]
struct StaticTestDiskProvider {
    available: u64,
}

#[cfg(feature = "runtime-fetch-test")]
impl sp::DiskSpaceProvider for StaticTestDiskProvider {
    fn available_bytes(&self, _path: &Path) -> io::Result<u64> {
        Ok(self.available)
    }

    fn same_volume(&self, _a: &Path, _b: &Path) -> io::Result<bool> {
        Ok(true)
    }
}

impl HostSpeechReadiness for LiveHostSpeechPackService {
    fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
        let intent = match self.read_intent_strict(&demand.language_tag) {
            Ok(intent) => intent,
            Err(_) => return corrupt_config_snapshot(),
        };
        convert_snapshot(self.manager.probe(&to_2a_demand(demand), intent), None)
    }

    fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
        if self.read_only || whole_journal_restore_blocks(&self.journal_root) {
            return self.probe(demand);
        }
        let Ok(target_use) = begin_target_use(&self.journal_root) else {
            return self.probe(demand);
        };
        let root = target_use.root();
        let Ok(policy_lock) = hold_speech_pack_policy_lock_bound(&root, LockOptions::default())
        else {
            return self.probe(demand);
        };

        // Step 1: Materialize pending unacknowledged cold-cancel receipts BEFORE automatic demand.
        if materialize_pending_cold_cancel_receipts_locked(&root, self, LockOptions::default())
            .is_err()
        {
            drop(policy_lock);
            drop(target_use);
            return self.probe(demand);
        }

        // Step 2: Re-read bound config strictly (fail closed on corrupt config with zero writes).
        let config_read = match read_journal_config_bound(root.as_ref()) {
            Ok(read) => read,
            Err(_) => {
                drop(policy_lock);
                drop(target_use);
                return corrupt_config_snapshot();
            }
        };
        let policy = match config_read.config.as_ref() {
            Some(map) => match read_journal_speech_pack_policy_strict(map) {
                Ok(policy) => policy,
                Err(_) => {
                    drop(policy_lock);
                    drop(target_use);
                    return corrupt_config_snapshot();
                }
            },
            None => JournalSpeechPackPolicy::default(),
        };
        let intent = sp::JournalSpeechIntent {
            auto_download: policy.auto_download,
            opted_out: policy.is_suppressed(&demand.language_tag),
        };
        let demand_2a = to_2a_demand(demand);
        let mut snap = self.manager.ensure_demand(&demand_2a, intent, claimant_id);

        if self.worker_mode {
            // Wait for the pre-shutdown worker thread's immediate line-1 exit so Convey never
            // observes a transient in-flight worker state, then re-probe for a deterministic
            // post-join snapshot.
            self.manager.join_background_workers();
            snap = self.manager.probe(&demand_2a, intent);
        }

        let should_signal_convey = self.worker_mode
            && snap.usable_generation.is_none()
            && self.has_pending_target_for_language(&demand.language_tag);

        drop(policy_lock);
        drop(target_use);

        if should_signal_convey {
            let _ = emit_speech_pack_demand(&self.journal_root, demand);
        }
        convert_snapshot(snap, None)
    }

    fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
        self.manager
            .withdraw_demand(&to_2a_demand(demand), claimant_id);
    }

    fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot> {
        if whole_journal_restore_blocks(&self.journal_root) {
            return Err(unknown_snapshot_with_reason("restore_in_progress"));
        }
        match self.manager.pending_cold_cancel_receipts() {
            Ok(pending) => {
                if pending
                    .iter()
                    .any(|r| r.language_tag == demand.language_tag)
                {
                    return Err(suppressed_snapshot("suppressed_by_pending_cancel"));
                }
            }
            Err(_) => return Err(self.probe(demand)),
        }
        let intent = match self.read_intent_strict(&demand.language_tag) {
            Ok(intent) => intent,
            Err(_) => return Err(corrupt_config_snapshot()),
        };
        match self
            .manager
            .acquire_generation_lease(&to_2a_demand(demand), intent)
        {
            Ok(lease) => {
                let (generation, guard) = lease.into_parts();
                Ok(GenerationLease::new(convert_generation(generation), guard))
            }
            Err(snap) => Err(convert_snapshot(snap, None)),
        }
    }

    fn total_disk_used_bytes(&self) -> u64 {
        self.manager.total_disk_used_bytes().unwrap_or(0)
    }
}

impl HostSpeechPackControl for LiveHostSpeechPackService {
    fn install(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        self.start_explicit_install(journal_binding_id, demand, allow_metered)
    }

    fn cancel(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        expected_operation_id: &str,
    ) -> Result<SpeechPackCancelResult, SpeechPackControlError> {
        self.check_binding(journal_binding_id)?;
        if self.read_only {
            return Err(SpeechPackControlError::Unavailable("read_only".to_owned()));
        }
        let demand_2a = to_2a_demand(demand);
        let outcome = self
            .manager
            .cancel_download_by_operation_id(&demand_2a, expected_operation_id, None)
            .map_err(|err| redact_speech_pack_error(&err))?;

        let (cancelled_update_only, idempotent_replay, operation_epoch) = match outcome {
            sp::CancelOutcome::CancelledColdDownload(receipt) => {
                (false, false, Some(receipt.operation_epoch))
            }
            sp::CancelOutcome::CancelledUpdate(receipt) => {
                (true, false, Some(receipt.operation_epoch))
            }
            sp::CancelOutcome::DuplicateReceipt(receipt) => (
                receipt.kept_usable_active,
                true,
                Some(receipt.operation_epoch),
            ),
            sp::CancelOutcome::StaleOperation { .. } => {
                return Err(SpeechPackControlError::StaleOperation);
            }
        };

        let auto_download = self
            .read_policy_strict()
            .map(|p| p.auto_download)
            .unwrap_or(true);
        let post_intent = sp::JournalSpeechIntent {
            auto_download,
            opted_out: !cancelled_update_only,
        };
        let snapshot = convert_snapshot(self.manager.probe(&demand_2a, post_intent), None);
        Ok(SpeechPackCancelResult {
            snapshot,
            cancelled_update_only,
            idempotent_replay,
            operation_epoch,
        })
    }

    fn retry(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        self.start_explicit_install(journal_binding_id, demand, allow_metered)
    }

    fn remove(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
    ) -> Result<SpeechPackRemoveResult, SpeechPackControlError> {
        self.check_binding(journal_binding_id)?;
        if self.read_only {
            return Err(SpeechPackControlError::Unavailable("read_only".to_owned()));
        }
        let report = self
            .manager
            .remove_pack(&to_2a_demand(demand))
            .map_err(|err| redact_speech_pack_error(&err))?;
        Ok(SpeechPackRemoveResult {
            reclaimed_bytes: report.reclaimed_unique_bytes,
            deferred_reclaim: report.deferred_reclaim,
            suppressed: true,
        })
    }

    fn rollback(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        self.check_binding(journal_binding_id)?;
        if self.read_only {
            return Err(SpeechPackControlError::Unavailable("read_only".to_owned()));
        }
        let intent = self
            .read_intent_strict(&demand.language_tag)
            .map_err(|code| SpeechPackControlError::Unavailable(code.to_owned()))?;
        let snap = self
            .manager
            .rollback_family(&to_2a_demand(demand), intent)
            .map_err(|err| redact_speech_pack_error(&err))?;
        Ok(convert_snapshot(snap, None))
    }

    fn read_notices(
        &self,
        demand: &PackDemand,
    ) -> Result<SpeechPackNoticeBundle, SpeechPackControlError> {
        let doc = self
            .manager
            .read_notices(&to_2a_demand(demand))
            .map_err(|err| match err {
                sp::SpeechPackError::UnknownPack { .. } | sp::SpeechPackError::Withdrawn { .. } => {
                    SpeechPackControlError::NoticesUnavailable
                }
                sp::SpeechPackError::Integrity(_)
                | sp::SpeechPackError::Store(_)
                | sp::SpeechPackError::Io(_) => {
                    SpeechPackControlError::Unavailable("notices_integrity_failed".to_owned())
                }
                other => redact_speech_pack_error(&other),
            })?;

        let generation_id = if doc.source == sp::NoticeSource::InstalledGeneration {
            sp::policy::read_state_read_only(self.manager.paths())
                .ok()
                .and_then(|st| {
                    st.journal(&self.scope)
                        .and_then(|j| j.families.get(&demand.family_id))
                        .and_then(|f| f.active.as_ref())
                        .map(|a| a.generation_key.clone())
                })
        } else {
            None
        };

        Ok(SpeechPackNoticeBundle {
            tag: doc.language_tag,
            family_id: doc.family_id.clone(),
            generation_id,
            title: format!("{} speech pack attribution notices", doc.family_id),
            text: doc.text,
        })
    }

    fn on_auto_download_changed(&self, journal_binding_id: &str, auto_download: bool) {
        if self.read_only || journal_binding_id != self.scope.journal_id || auto_download {
            return;
        }
        // Never create `state_root` or `state.json.lock` on a clean journal that has never
        // downloaded an optional speech pack.
        if !self.manager.paths().state_file().exists() {
            return;
        }
        let Ok(state) = sp::policy::read_state_read_only(self.manager.paths()) else {
            return;
        };
        let pending_demands: Vec<sp::PackDemand> = state
            .journal(&self.scope)
            .map(|journal| {
                journal
                    .claims
                    .iter()
                    .filter(|(_, claim)| claim.desired && claim.pending_target_digest.is_some())
                    .map(|(lang, claim)| {
                        sp::PackDemand::new(lang, &claim.family_id, &claim.profile_id)
                    })
                    .collect()
            })
            .unwrap_or_default();
        for demand in pending_demands {
            let _ = self.manager.pause_automatic_family(&demand);
        }
    }

    fn pending_cold_cancel_receipts(
        &self,
        journal_binding_id: &str,
    ) -> Result<Vec<PendingColdCancelReceipt>, SpeechPackControlError> {
        self.check_binding(journal_binding_id)?;
        let receipts = self
            .manager
            .pending_cold_cancel_receipts()
            .map_err(|err| redact_speech_pack_error(&err))?;
        Ok(receipts
            .into_iter()
            .map(|r| PendingColdCancelReceipt {
                language_tag: r.language_tag,
                operation_id: sp::format_operation_id(r.operation_epoch),
                operation_epoch: r.operation_epoch,
            })
            .collect())
    }

    fn acknowledge_cancel_receipt(
        &self,
        journal_binding_id: &str,
        language_tag: &str,
        operation_epoch: u64,
    ) -> Result<(), SpeechPackControlError> {
        self.check_binding(journal_binding_id)?;
        if self.read_only {
            return Err(SpeechPackControlError::Unavailable("read_only".to_owned()));
        }
        let _ = self
            .manager
            .acknowledge_cancel_receipt(language_tag, operation_epoch)
            .map_err(|err| redact_speech_pack_error(&err))?;
        Ok(())
    }

    fn rollback_uncommitted_install(
        &self,
        journal_binding_id: &str,
        demand: &PackDemand,
        admitted: &HostPackSnapshot,
        pre_existing_usable: bool,
    ) {
        if self.read_only || journal_binding_id != self.scope.journal_id {
            return;
        }
        let demand_2a = to_2a_demand(demand);
        if pre_existing_usable {
            if let Some(op_id) = admitted.operation_id.as_deref() {
                let _ = self.manager.cancel_download_by_operation_id(
                    &demand_2a,
                    op_id,
                    Some(sp::OperationKind::Update),
                );
            }
            return;
        }

        let check_fast_publish_remove = if let Some(op_id) = admitted.operation_id.as_deref() {
            match self.manager.cancel_download_by_operation_id(
                &demand_2a,
                op_id,
                Some(sp::OperationKind::Install),
            ) {
                Ok(sp::CancelOutcome::CancelledColdDownload(receipt)) => {
                    // Acknowledge immediately so a transient config-write error on a previously
                    // unsuppressed journal never creates a permanent ghost opt-out.
                    let _ = self
                        .manager
                        .acknowledge_cancel_receipt(&demand.language_tag, receipt.operation_epoch);
                    false
                }
                Ok(sp::CancelOutcome::StaleOperation { .. }) => true,
                _ => false,
            }
        } else {
            true
        };

        if check_fast_publish_remove
            && let Some(admitted_epoch) = admitted.claim_epoch
            && let Ok(state) = sp::policy::read_state_read_only(self.manager.paths())
            && state
                .journal(&self.scope)
                .and_then(|j| j.claims.get(&demand.language_tag))
                .is_some_and(|claim| {
                    claim.claim_epoch == admitted_epoch && claim.pending_target_digest.is_none()
                })
        {
            let _ = self.manager.remove_pack(&demand_2a);
        }
    }
}

/// Materialize any pending unacknowledged cold-cancel receipts for `service` into portable
/// `config/journal.json` (`transcribe.speech_packs.suppressed_languages`) under L1 + L2, then
/// acknowledge those receipts in `state.json`.
pub fn materialize_pending_cold_cancel_receipts(
    service: &LiveHostSpeechPackService,
    target_use: Option<&TargetUseOwner>,
    lock_options: LockOptions,
) -> Result<usize, String> {
    if service.read_only || whole_journal_restore_blocks(&service.journal_root) {
        return Ok(0);
    }
    let guard = match target_use {
        Some(owner) => owner.begin(),
        None => begin_target_use(&service.journal_root),
    }
    .map_err(|_| "restore_in_progress".to_owned())?;
    let root = guard.root();
    let _policy_lock =
        hold_speech_pack_policy_lock_bound(&root, lock_options).map_err(|_| "busy".to_owned())?;
    materialize_pending_cold_cancel_receipts_locked(&root, service, lock_options)
}

fn materialize_pending_cold_cancel_receipts_locked(
    root: &Arc<JournalRoot>,
    service: &LiveHostSpeechPackService,
    lock_options: LockOptions,
) -> Result<usize, String> {
    let pending = service
        .manager
        .pending_cold_cancel_receipts()
        .map_err(|err| err.error_code().to_owned())?;
    if pending.is_empty() {
        return Ok(0);
    }

    // Validate portable config strictly BEFORE opening any config mutation lock.
    let read = read_journal_config_bound(root.as_ref())
        .map_err(|_| "corrupt_journal_config".to_owned())?;
    if let Some(map) = read.config.as_ref() {
        read_journal_speech_pack_policy_strict(map).map_err(|code| code.to_owned())?;
    }

    let pending_tags: Vec<String> = pending
        .iter()
        .filter_map(|r| match canonicalize_speech_language(&r.language_tag) {
            CanonicalizeOutcome::Known {
                canonical,
                is_baseline: false,
                ..
            } => Some(canonical.to_owned()),
            _ => None,
        })
        .collect();

    if !pending_tags.is_empty() {
        let root_for_checkpoint = Arc::clone(root);
        let checkpoint = move || {
            root_for_checkpoint
                .revalidate_canonical_binding()
                .map_err(|_| "journal_binding_mismatch".to_owned())
        };
        let tx = mutate_journal_config_at_root_checked(root, lock_options, &checkpoint, |config| {
            let mut policy = match read_journal_speech_pack_policy_strict(config) {
                Ok(policy) => policy,
                Err(code) => {
                    return JournalConfigMutation {
                        changed: false,
                        value: Err(code),
                    };
                }
            };
            for tag in &pending_tags {
                policy.suppress(tag);
            }
            let transcribe = config
                .entry("transcribe".to_owned())
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .expect("transcribe checked as object");
            if let Some(sp_val) = transcribe.get(TRANSCRIBE_SPEECH_PACKS_KEY)
                && !sp_val.is_object()
                && !sp_val.is_null()
            {
                return JournalConfigMutation {
                    changed: false,
                    value: Err("corrupt_journal_config"),
                };
            }
            let changed = apply_journal_speech_pack_policy(transcribe, &policy);
            JournalConfigMutation {
                changed,
                value: Ok(()),
            }
        })
        .map_err(|_| "config_mutation_failed".to_owned())?;
        tx.value.map_err(|code| code.to_owned())?;
    }

    root.revalidate_canonical_binding()
        .map_err(|_| "journal_binding_mismatch".to_owned())?;

    let mut acked = 0_usize;
    for receipt in &pending {
        if service
            .manager
            .acknowledge_cancel_receipt(&receipt.language_tag, receipt.operation_epoch)
            .is_ok()
        {
            acked += 1;
        }
    }
    Ok(acked)
}

/// Lock-ordered bidirectional startup & coordinator convergence for one bound journal:
///
/// - Skips unconditionally on `--read-only` or active whole-journal restore.
/// - **Step A (L1 + L2):** Validates `config/journal.json` strictly FIRST (aborting fail-closed
///   before touching `state.json` or `job.json`), materializes pending cold-cancel receipts, and
///   removes lingering host `desired: true` claims for languages already suppressed in portable
///   config.
/// - **Step B (L1 only — L2 dropped):** Runs `manager.reconcile_startup()` so stale `job.json` and
///   stale `pending_allow_metered_once` clear and pending published wakes run without holding L2.
/// - **Step C (L1 + L2):** Resumes interrupted upgrades / manual installs via `start_install`
///   (non-fatal per language) and cold automatic transfers / waiting `config/speech-intent/` files
///   via `ensure_demand`, skipping already-active jobs to preserve `operation_epoch`.
/// - **Step D (L1 only — L2 dropped):** Wakes runnable intents via `wake_coordinator`.
pub fn reconcile_journal_speech_state(
    service: &LiveHostSpeechPackService,
    target_use: Option<&TargetUseOwner>,
    lock_options: LockOptions,
) -> Result<SpeechPackReconcileReport, String> {
    let mut report = SpeechPackReconcileReport::default();
    if service.read_only {
        report.skipped_read_only = true;
        return Ok(report);
    }
    if whole_journal_restore_blocks(&service.journal_root) {
        report.skipped_restore = true;
        return Ok(report);
    }

    let guard = match target_use {
        Some(owner) => owner.begin(),
        None => begin_target_use(&service.journal_root),
    };
    let Ok(guard) = guard else {
        report.skipped_restore = true;
        return Ok(report);
    };
    let root = guard.root();

    // -------------------------------------------------------------------------
    // Step A (L1 + L2): fail-closed config validation -> outbox -> suppressed-claim cleanup
    // -------------------------------------------------------------------------
    {
        let _policy_lock = hold_speech_pack_policy_lock_bound(&root, lock_options)
            .map_err(|_| "policy_lock_failed".to_owned())?;
        root.revalidate_canonical_binding()
            .map_err(|_| "journal_binding_mismatch".to_owned())?;

        // Strictly validate portable config BEFORE any host state mutation (Step B included).
        let initial_read = match read_journal_config_bound(root.as_ref()) {
            Ok(read) => read,
            Err(_) => {
                report.aborted_corrupt_config = true;
                return Ok(report);
            }
        };
        if let Some(map) = initial_read.config.as_ref()
            && read_journal_speech_pack_policy_strict(map).is_err()
        {
            report.aborted_corrupt_config = true;
            return Ok(report);
        }

        report.materialized_cold_cancels =
            materialize_pending_cold_cancel_receipts_locked(&root, service, lock_options)?;

        let post_outbox_read = match read_journal_config_bound(root.as_ref()) {
            Ok(read) => read,
            Err(_) => {
                report.aborted_corrupt_config = true;
                return Ok(report);
            }
        };
        let policy = match post_outbox_read.config.as_ref() {
            Some(map) => match read_journal_speech_pack_policy_strict(map) {
                Ok(policy) => policy,
                Err(_) => {
                    report.aborted_corrupt_config = true;
                    return Ok(report);
                }
            },
            None => JournalSpeechPackPolicy::default(),
        };

        if let Ok(state) = sp::policy::read_state_read_only(service.manager.paths())
            && let Some(journal) = state.journal(&service.scope)
        {
            let suppressed_claims: Vec<sp::PackDemand> = journal
                .claims
                .iter()
                .filter(|(lang, claim)| claim.desired && policy.is_suppressed(lang))
                .map(|(lang, claim)| sp::PackDemand::new(lang, &claim.family_id, &claim.profile_id))
                .collect();
            for demand in suppressed_claims {
                if service.manager.remove_pack(&demand).is_ok() {
                    report.removed_suppressed_claims += 1;
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Step B (L1 held, L2 dropped): host startup cleanup + pending published wakes
    // -------------------------------------------------------------------------
    let startup = service
        .manager
        .reconcile_startup()
        .map_err(|err| err.error_code().to_owned())?;
    report.startup_reconcile_wakes = startup.wakes_emitted.len();

    // -------------------------------------------------------------------------
    // Step C (L1 + L2): resume interrupted transfers / upgrades and waiting auto intents
    // -------------------------------------------------------------------------
    {
        let _policy_lock = hold_speech_pack_policy_lock_bound(&root, lock_options)
            .map_err(|_| "policy_lock_failed".to_owned())?;
        root.revalidate_canonical_binding()
            .map_err(|_| "journal_binding_mismatch".to_owned())?;

        let config_read = match read_journal_config_bound(root.as_ref()) {
            Ok(read) => read,
            Err(_) => {
                report.aborted_corrupt_config = true;
                return Ok(report);
            }
        };
        let policy = match config_read.config.as_ref() {
            Some(map) => match read_journal_speech_pack_policy_strict(map) {
                Ok(policy) => policy,
                Err(_) => {
                    report.aborted_corrupt_config = true;
                    return Ok(report);
                }
            },
            None => JournalSpeechPackPolicy::default(),
        };

        let effective_catalog =
            catalog_with_optional_journal_pilots(&service.catalog, config_read.config.as_ref());
        let active_lane =
            active_speech_lane_from_config(config_read.config.as_ref(), service.os, service.arch);

        if active_lane == ActiveSpeechLane::Local {
            // 3b: Interrupted / pending transfers (including interrupted upgrades over active r1
            // and interrupted explicit manual installs under `auto_download: false`).
            if let Ok(state) = sp::policy::read_state_read_only(service.manager.paths())
                && let Some(journal) = state.journal(&service.scope)
            {
                let pending_claims: Vec<(String, String, String, bool)> = journal
                    .claims
                    .iter()
                    .filter(|(lang, claim)| {
                        claim.desired
                            && claim.pending_target_digest.is_some()
                            && !policy.is_suppressed(lang)
                    })
                    .map(|(lang, claim)| {
                        let has_active_incumbent = journal
                            .families
                            .get(&claim.family_id)
                            .and_then(|f| f.active.as_ref())
                            .is_some();
                        (
                            lang.clone(),
                            claim.family_id.clone(),
                            claim.profile_id.clone(),
                            has_active_incumbent,
                        )
                    })
                    .collect();

                for (lang, family_id, profile_id, has_active_incumbent) in pending_claims {
                    let Some(avail) = effective_catalog.evaluate(
                        &lang,
                        service.os,
                        service.arch,
                        active_lane,
                        false,
                    ) else {
                        continue;
                    };
                    if !avail.target_eligible
                        || !matches!(
                            avail.offer_state,
                            OfferState::PilotEnrolled | OfferState::Ga
                        )
                        || avail.family_id.is_none()
                    {
                        continue;
                    }
                    let demand_2a = sp::PackDemand::new(&lang, &family_id, &profile_id);
                    let intent = sp::JournalSpeechIntent {
                        auto_download: policy.auto_download,
                        opted_out: false,
                    };
                    let current = service.manager.probe(&demand_2a, intent);
                    // Preserve active operation_epoch for in-flight transfers.
                    if matches!(
                        current.state,
                        sp::HostPackReadinessState::Downloading
                            | sp::HostPackReadinessState::Verifying
                    ) || (current.usable_generation.is_some()
                        && current.update_status == sp::PackUpdateStatus::Downloading)
                    {
                        continue;
                    }
                    if has_active_incumbent || !policy.auto_download {
                        // Interrupted upgrade or explicit manual install: resume via start_install
                        // (non-fatal per language so Step D still wakes r1-runnable intents).
                        if service
                            .manager
                            .start_install(&demand_2a, sp::MeteredOverride::DeferOnMetered)
                            .is_ok()
                        {
                            report.resumed_pending_transfers += 1;
                        }
                    } else {
                        // Cold automatic transfer: resume via ensure_demand so JobOrigin stays
                        // AutomaticDemand and toggling auto_download OFF pauses cleanly.
                        let resume_claimant =
                            format!("reconcile:{}:{lang}", service.scope.journal_id);
                        let snap =
                            service
                                .manager
                                .ensure_demand(&demand_2a, intent, &resume_claimant);
                        if matches!(
                            snap.state,
                            sp::HostPackReadinessState::Downloading
                                | sp::HostPackReadinessState::Verifying
                                | sp::HostPackReadinessState::Ready
                        ) {
                            report.resumed_pending_transfers += 1;
                        }
                    }
                }
            }

            // 3c: Waiting automatic intents in `config/speech-intent/`.
            if policy.auto_download {
                let (records, _) = list_intents(&service.journal_root);
                let ro_probe = ReadOnlyManagerReadiness {
                    manager: Arc::clone(&service.manager),
                    policy: policy.clone(),
                    corrupt_config: false,
                };
                for record in records {
                    let Ok(unit_id) = record.unit_id() else {
                        continue;
                    };
                    if policy.is_suppressed(&record.language) {
                        continue;
                    }
                    let Some(segment_dir) =
                        segment_dir_for_unit(&service.journal_root, &record.unit)
                    else {
                        continue;
                    };
                    if segment_is_tombstoned(&segment_dir) {
                        continue;
                    }
                    let raw_path = segment_dir.join(&record.raw_name);
                    let Ok(meta) = fs::symlink_metadata(&raw_path) else {
                        continue;
                    };
                    if !meta.file_type().is_file() || meta.len() != record.input_size {
                        continue;
                    }
                    if source_is_analyzed(&segment_dir, &record.raw_name, meta.len())
                        || source_is_exhausted_failed(&segment_dir, &record.raw_name, meta.len())
                    {
                        continue;
                    }
                    let resolved = resolve_speech_language(SpeechSelectionInput {
                        existing_bound_intent: Some((record.language.as_str(), record.origin)),
                        ..Default::default()
                    });
                    let route = evaluate_speech_route(
                        &effective_catalog,
                        &resolved,
                        active_lane,
                        service.os,
                        service.arch,
                        &policy,
                        &ro_probe,
                        &service.hosted_caps,
                        true,
                    );
                    if let SpeechRouteDecision::Wait(wait) = route
                        && wait.eligible_for_local_demand
                        && matches!(
                            wait.state,
                            HostPackReadinessState::NotInstalledAuto
                                | HostPackReadinessState::OfflineRetrying
                        )
                        && let Some(demand) = wait.demand
                    {
                        let demand_2a = to_2a_demand(&demand);
                        let intent = sp::JournalSpeechIntent {
                            auto_download: true,
                            opted_out: false,
                        };
                        let claimant = claimant_id_for(&service.journal_root, &unit_id);
                        let snap = service.manager.ensure_demand(&demand_2a, intent, &claimant);
                        if matches!(
                            snap.state,
                            sp::HostPackReadinessState::Downloading
                                | sp::HostPackReadinessState::Verifying
                                | sp::HostPackReadinessState::Ready
                        ) {
                            report.started_waiting_intents += 1;
                        }
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Step D (L1 held only, L2 dropped): wake runnable intents
    // -------------------------------------------------------------------------
    root.revalidate_canonical_binding()
        .map_err(|_| "journal_binding_mismatch".to_owned())?;
    let final_read = match read_journal_config_bound(root.as_ref()) {
        Ok(read) => read,
        Err(_) => {
            report.aborted_corrupt_config = true;
            return Ok(report);
        }
    };
    let final_policy = match final_read.config.as_ref() {
        Some(map) => match read_journal_speech_pack_policy_strict(map) {
            Ok(policy) => policy,
            Err(_) => {
                report.aborted_corrupt_config = true;
                return Ok(report);
            }
        },
        None => JournalSpeechPackPolicy::default(),
    };
    let ro_readiness = ReadOnlyManagerReadiness {
        manager: Arc::clone(&service.manager),
        policy: final_policy,
        corrupt_config: false,
    };
    report.wake_report = service.wake_coordinator.wake_runnable(
        &service.journal_root,
        final_read.config.as_ref(),
        &service.catalog,
        &ro_readiness,
        &service.hosted_caps,
        service.wake_sink.as_ref(),
        service.os,
        service.arch,
    );
    drop(guard);
    Ok(report)
}

fn to_2a_demand(demand: &PackDemand) -> sp::PackDemand {
    sp::PackDemand::new(&demand.language_tag, &demand.family_id, &demand.profile_id)
}

fn convert_state(state: sp::HostPackReadinessState) -> HostPackReadinessState {
    match state {
        sp::HostPackReadinessState::Ready => HostPackReadinessState::Ready,
        sp::HostPackReadinessState::NotInstalledAuto => HostPackReadinessState::NotInstalledAuto,
        sp::HostPackReadinessState::NotInstalledManual => {
            HostPackReadinessState::NotInstalledManual
        }
        sp::HostPackReadinessState::Downloading => HostPackReadinessState::Downloading,
        sp::HostPackReadinessState::Verifying => HostPackReadinessState::Verifying,
        sp::HostPackReadinessState::OfflineRetrying => HostPackReadinessState::OfflineRetrying,
        sp::HostPackReadinessState::MeteredHold => HostPackReadinessState::MeteredHold,
        sp::HostPackReadinessState::Suppressed => HostPackReadinessState::Suppressed,
        sp::HostPackReadinessState::LowDisk => HostPackReadinessState::LowDisk,
        sp::HostPackReadinessState::FailedIntegrity => HostPackReadinessState::FailedIntegrity,
        sp::HostPackReadinessState::FailedRuntime => HostPackReadinessState::FailedRuntime,
        sp::HostPackReadinessState::HostedUnavailable => HostPackReadinessState::HostedUnavailable,
        sp::HostPackReadinessState::TargetUnsupported => HostPackReadinessState::TargetUnsupported,
        sp::HostPackReadinessState::LaneDisabled => HostPackReadinessState::LaneDisabled,
        sp::HostPackReadinessState::Unknown => HostPackReadinessState::Unknown,
    }
}

fn convert_update_status(status: sp::PackUpdateStatus) -> PackUpdateStatus {
    match status {
        sp::PackUpdateStatus::None => PackUpdateStatus::None,
        sp::PackUpdateStatus::Downloading => PackUpdateStatus::Downloading,
        sp::PackUpdateStatus::Failed => PackUpdateStatus::Failed,
        sp::PackUpdateStatus::MeteredHold => PackUpdateStatus::MeteredHold,
    }
}

fn convert_metered(state: sp::MeteredConnectionState) -> MeteredConnectionState {
    match state {
        sp::MeteredConnectionState::Unknown => MeteredConnectionState::Unknown,
        sp::MeteredConnectionState::Unmetered => MeteredConnectionState::Unmetered,
        sp::MeteredConnectionState::Metered => MeteredConnectionState::Metered,
    }
}

fn convert_transfer(t: sp::PackTransferEstimate) -> PackTransferEstimate {
    PackTransferEstimate {
        model_bytes: t.model_bytes,
        runtime_bytes: t.runtime_bytes,
        notices_bytes: t.notices_bytes,
        incremental_bytes: t.incremental_bytes,
        bytes_received: t.bytes_received,
        bytes_total: t.bytes_total,
        total_bytes_complete: t.total_bytes_complete,
        resumable_bytes: t.resumable_bytes,
        free_space_bytes: t.free_space_bytes,
        required_space_bytes: t.required_space_bytes,
    }
    .normalized()
}

fn convert_generation(generation: sp::InstalledPackGeneration) -> InstalledPackGeneration {
    InstalledPackGeneration {
        generation_id: generation.generation_id,
        family_id: generation.family_id,
        profile_id: generation.profile_id,
        host_bundle_path: generation.host_bundle_path,
    }
}

fn convert_snapshot(s: sp::HostPackSnapshot, claim_epoch: Option<u64>) -> HostPackSnapshot {
    HostPackSnapshot {
        state: convert_state(s.state),
        usable_generation: s.usable_generation.map(convert_generation),
        predecessor_usable: s.predecessor_usable,
        update_status: convert_update_status(s.update_status),
        upgrade_error_code: s.upgrade_error_code,
        metered_connection: convert_metered(s.metered_connection),
        metered_detection_supported: s.metered_detection_supported,
        transfer: convert_transfer(s.transfer),
        disk_used_bytes: s.disk_used_bytes,
        reclaimable_bytes: s.reclaimable_bytes,
        peak_install_bytes: (s.peak_install_bytes > 0).then_some(s.peak_install_bytes),
        shared_with_other_journals: s.shared_with_other_journals,
        rollback_available: s.rollback_available,
        notices_available: s.notices_available,
        operation_id: s.operation_id,
        operation_epoch: s.operation_epoch,
        claim_epoch,
        reason_code: s.reason_code,
    }
}

fn redact_speech_pack_error(err: &sp::SpeechPackError) -> SpeechPackControlError {
    match err {
        sp::SpeechPackError::UnknownPack { .. }
        | sp::SpeechPackError::Withdrawn { .. }
        | sp::SpeechPackError::MintRefused(_)
        | sp::SpeechPackError::MintPinMismatch { .. } => {
            SpeechPackControlError::UnsupportedLanguage
        }
        sp::SpeechPackError::InvalidOperationId(_) => SpeechPackControlError::InvalidOperationId,
        sp::SpeechPackError::MeteredBlocked => SpeechPackControlError::MeteredHold,
        sp::SpeechPackError::LowDisk {
            required,
            available,
        } => SpeechPackControlError::LowDisk {
            free_space_bytes: Some(*available),
            required_space_bytes: Some(*required),
        },
        sp::SpeechPackError::NoCompatiblePredecessor { .. } => {
            SpeechPackControlError::RollbackUnavailable
        }
        sp::SpeechPackError::Busy(_) => SpeechPackControlError::Busy,
        other => SpeechPackControlError::Unavailable(other.error_code().to_owned()),
    }
}

fn corrupt_config_snapshot() -> HostPackSnapshot {
    unknown_snapshot_with_reason("corrupt_journal_config")
}

fn unknown_snapshot_with_reason(reason: &'static str) -> HostPackSnapshot {
    HostPackSnapshot {
        state: HostPackReadinessState::Unknown,
        usable_generation: None,
        predecessor_usable: false,
        update_status: PackUpdateStatus::None,
        upgrade_error_code: None,
        metered_connection: MeteredConnectionState::Unknown,
        metered_detection_supported: false,
        transfer: PackTransferEstimate::default(),
        disk_used_bytes: 0,
        reclaimable_bytes: 0,
        peak_install_bytes: None,
        shared_with_other_journals: false,
        rollback_available: false,
        notices_available: false,
        operation_id: None,
        operation_epoch: 0,
        claim_epoch: None,
        reason_code: Some(reason.to_owned()),
    }
}

fn suppressed_snapshot(reason: &'static str) -> HostPackSnapshot {
    HostPackSnapshot {
        state: HostPackReadinessState::Suppressed,
        usable_generation: None,
        predecessor_usable: false,
        update_status: PackUpdateStatus::None,
        upgrade_error_code: None,
        metered_connection: MeteredConnectionState::Unknown,
        metered_detection_supported: false,
        transfer: PackTransferEstimate::default(),
        disk_used_bytes: 0,
        reclaimable_bytes: 0,
        peak_install_bytes: None,
        shared_with_other_journals: false,
        rollback_available: false,
        notices_available: false,
        operation_id: None,
        operation_epoch: 0,
        claim_epoch: None,
        reason_code: Some(reason.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    use solstone_core_installation_identity::{
        ArtifactBindingEvidence, LegacyManifestEvidence, SetupAdmissionRequest, admit_setup,
        journal_token_from_path,
    };
    use tempfile::TempDir;

    use crate::speech_routing::intent::journal_binding_id_for;
    use crate::speech_routing::wake::SpeechWakeEnvelope;

    struct RecordingWakeSink {
        fail: AtomicBool,
        envelopes: Mutex<Vec<SpeechWakeEnvelope>>,
    }

    impl RecordingWakeSink {
        fn new(fail: bool) -> Self {
            Self {
                fail: AtomicBool::new(fail),
                envelopes: Mutex::new(Vec::new()),
            }
        }

        #[cfg(all(feature = "full-tests", feature = "runtime-fetch-test"))]
        fn set_fail(&self, fail: bool) {
            self.fail.store(fail, Ordering::Release);
        }

        #[cfg(all(feature = "full-tests", feature = "runtime-fetch-test"))]
        fn count(&self) -> usize {
            self.envelopes.lock().expect("lock envelopes").len()
        }
    }

    impl SpeechWakeSink for RecordingWakeSink {
        fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
            if self.fail.load(Ordering::Acquire) {
                return Err("sink_failed".to_owned());
            }
            self.envelopes
                .lock()
                .expect("lock envelopes")
                .push(envelope.clone());
            Ok(())
        }
    }

    fn setup_journal(dir: &Path, config_json: Option<&str>) {
        fs::create_dir_all(dir.join("config")).expect("create config dir");
        fs::create_dir_all(dir.join("health")).expect("create health dir");
        if let Some(body) = config_json {
            fs::write(dir.join("config/journal.json"), body).expect("write journal.json");
        }
    }

    #[cfg(all(feature = "full-tests", feature = "runtime-fetch-test"))]
    fn seed_waiting_intent(journal_root: &Path, raw_name: &str, lang: &str) {
        use crate::speech_routing::intent::{
            bind_intent_at_admission, hash_raw_file, unit_for_segment_raw,
        };
        use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
        let seg_dir = journal_root.join("chronicle/20261208/field/090000_300");
        fs::create_dir_all(&seg_dir).expect("create seg dir");
        let raw_path = seg_dir.join(raw_name);
        fs::write(&raw_path, b"RIFF0000WAVEfmt ").expect("write raw wav");
        let digest = hash_raw_file(&raw_path).expect("hash raw wav");
        let unit = unit_for_segment_raw("20261208", "field", "090000_300", raw_name, false)
            .expect("unit for segment raw");
        let _ = bind_intent_at_admission(
            journal_root,
            &unit,
            raw_name,
            &digest.sha256,
            digest.size,
            lang,
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .expect("bind speech intent");
    }

    fn te_demand() -> PackDemand {
        PackDemand {
            language_tag: "te".to_owned(),
            family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
        }
    }

    fn test_pilot_catalog() -> ReleaseCatalog {
        ReleaseCatalog::with_telugu_local_pilot(
            solstone_core_journal_config::speech_language::PilotAdmission::Enrolled,
        )
    }

    #[test]
    fn ac1_installation_id_and_journal_scope_parity() {
        let tmp = TempDir::new().expect("tempdir");
        let home = tmp.path().join("home");
        let prefix = tmp.path().join("prefix");
        let version_bin = prefix.join("versions/2.0.105/bin");
        fs::create_dir_all(&home).expect("home");
        fs::create_dir_all(&version_bin).expect("version bin");
        #[cfg(unix)]
        std::os::unix::fs::symlink(prefix.join("versions/2.0.105"), prefix.join("current"))
            .expect("symlink current");

        let owner = OwnerBase::at_home(home, PlatformTag::current()).expect("owner base");

        // Unadopted versioned prefix: literal current/bin and dereferenced versions/.../bin match
        // and carry zero raw path text.
        let unadopted_version =
            derive_speech_pack_installation_id_for_executable_dir(&version_bin, Some(&owner));
        assert!(unadopted_version.starts_with("root:"));
        assert!(!unadopted_version.contains(&prefix.to_string_lossy().to_string()));
        #[cfg(unix)]
        {
            let unadopted_current = derive_speech_pack_installation_id_for_executable_dir(
                &prefix.join("current/bin"),
                Some(&owner),
            );
            assert_eq!(unadopted_current, unadopted_version);
        }

        // Distinct unadopted prefix yields distinct root:<hex>.
        let prefix_b = tmp.path().join("prefix-b");
        let version_b_bin = prefix_b.join("versions/2.0.105/bin");
        fs::create_dir_all(&version_b_bin).expect("version b bin");
        #[cfg(unix)]
        std::os::unix::fs::symlink(prefix_b.join("versions/2.0.105"), prefix_b.join("current"))
            .expect("symlink current b");
        let unadopted_b =
            derive_speech_pack_installation_id_for_executable_dir(&version_b_bin, Some(&owner));
        assert_ne!(unadopted_b, unadopted_version);

        // Adopted binding returns exact 32-hex binding.id.as_hex() for both current/bin and version/bin.
        let j_a = tmp.path().join("journal-a");
        let j_b = tmp.path().join("journal-b");
        fs::create_dir_all(&j_a).expect("ja");
        fs::create_dir_all(&j_b).expect("jb");
        let root_token = root_token_from_path(&prefix).expect("root token");
        let j_token = journal_token_from_path(&j_a).expect("journal token");
        let admission = admit_setup(SetupAdmissionRequest {
            owner: owner.clone(),
            root_token,
            journal_token: j_token,
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: LegacyManifestEvidence::Absent,
            artifacts: ArtifactBindingEvidence::Fresh,
        })
        .expect("admit setup");
        let expected_hex = admission.binding().id.as_hex();
        drop(admission);
        assert_eq!(expected_hex.len(), 32);

        let adopted_version =
            derive_speech_pack_installation_id_for_executable_dir(&version_bin, Some(&owner));
        assert_eq!(adopted_version, expected_hex);
        #[cfg(unix)]
        {
            let adopted_current = derive_speech_pack_installation_id_for_executable_dir(
                &prefix.join("current/bin"),
                Some(&owner),
            );
            assert_eq!(adopted_current, expected_hex);
        }

        // Isolated exe fallback yields opaque exe:<64-hex> without raw path.
        let isolated = tmp.path().join("isolated-bin");
        fs::create_dir_all(&isolated).expect("isolated");
        let exe_id = derive_speech_pack_installation_id_for_executable_dir(&isolated, Some(&owner));
        assert!(exe_id.starts_with("exe:"));
        assert_eq!(exe_id.len(), 4 + 64);

        // Two journals share installation_id and match 1B journal_binding_id_for bit-for-bit.
        let scope_a = sp::JournalScope::from_journal_path(&adopted_version, &j_a).expect("scope a");
        let scope_b = sp::JournalScope::from_journal_path(&adopted_version, &j_b).expect("scope b");
        assert_eq!(scope_a.installation_id, scope_b.installation_id);
        assert_ne!(scope_a.journal_id, scope_b.journal_id);
        assert_eq!(scope_a.journal_id, journal_binding_id_for(&j_a));
        assert_eq!(scope_b.journal_id, journal_binding_id_for(&j_b));
    }

    #[test]
    fn ac2_corrupt_config_fails_closed_before_host_mutation() {
        let cases = [
            "{not-valid-json",
            "[]",
            r#"{"transcribe": "bad"}"#,
            r#"{"transcribe": {"speech_packs": "bad"}}"#,
            r#"{"transcribe": {"speech_packs": {"auto_download": "false"}}}"#,
            r#"{"transcribe": {"speech_packs": {"suppressed_languages": "te"}}}"#,
            r#"{"transcribe": {"speech_packs": {"suppressed_languages": [123]}}}"#,
            r#"{"transcribe": {"speech_packs": {"auto_download": "bad", "suppressed_languages": ["te"]}}}"#,
        ];

        for (idx, body) in cases.iter().enumerate() {
            let tmp = TempDir::new().expect("tempdir");
            let journal = tmp.path().join("journal");
            setup_journal(&journal, Some(body));
            let cache_root = tmp.path().join("cache");
            let state_root = tmp.path().join("state");
            let paths = sp::SpeechPackPaths::new(cache_root.clone(), state_root.clone());
            let scope = sp::JournalScope::from_journal_path("inst-test", &journal).expect("scope");

            // Seed a stale `pending_allow_metered_once: true` and `job.json` to prove Step A aborts
            // BEFORE Step B (`reconcile_startup`) touches `state.json` or `job.json`.
            fs::create_dir_all(&cache_root).expect("cache");
            fs::create_dir_all(&state_root).expect("state");
            let mut st = sp::RegistryState::default();
            st.journal_mut(&scope).claims.insert(
                "te".to_owned(),
                sp::LanguageClaim {
                    family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                    profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
                    desired: true,
                    pending_target_digest: Some("deadbeef".to_owned()),
                    operation_epoch: 1,
                    pending_allow_metered_once: true,
                    claim_epoch: 1,
                },
            );
            let state_bytes_before = serde_json::to_vec_pretty(&st).expect("serialize state");
            fs::write(paths.state_file(), &state_bytes_before).expect("write state");
            fs::write(
                paths.job_file(),
                r#"{"family_id":"indic-600m-ext2","descriptor_digest":"deadbeef","phase":"downloading","pid":999999}"#,
            )
            .expect("write stale job");

            let pack_catalog = sp::SpeechPackCatalog::compiled().expect("compiled catalog");
            let config = sp::HostSpeechPackConfig::new(paths.clone(), scope, pack_catalog);
            let sink = Arc::new(RecordingWakeSink::new(false));
            let service = LiveHostSpeechPackService::with_config(
                journal.clone(),
                test_pilot_catalog(),
                HostedSpeechCapabilities::production_default(),
                Arc::new(SpeechWakeCoordinator::new()),
                sink,
                config,
                false,
            );

            let demand = te_demand();
            let snap = service.probe(&demand);
            assert_eq!(snap.state, HostPackReadinessState::Unknown, "case {idx}");
            assert_eq!(
                snap.reason_code.as_deref(),
                Some("corrupt_journal_config"),
                "case {idx}"
            );

            // Even mixed-validity config must NOT mask into Suppressed inside evaluate_speech_route!
            let resolved = resolve_speech_language(SpeechSelectionInput {
                explicit_transcribe_language: Some("te"),
                ..Default::default()
            });
            let permissive_policy = JournalSpeechPackPolicy {
                auto_download: true,
                suppressed_languages: ["te".to_owned()].into_iter().collect(),
            };
            let route = evaluate_speech_route(
                &test_pilot_catalog(),
                &resolved,
                ActiveSpeechLane::Local,
                std::env::consts::OS,
                std::env::consts::ARCH,
                &permissive_policy,
                service.as_ref(),
                &HostedSpeechCapabilities::production_default(),
                true,
            );
            match route {
                SpeechRouteDecision::Wait(wait) => {
                    assert_eq!(wait.state, HostPackReadinessState::Unknown, "case {idx}");
                    assert_eq!(wait.reason_code, "corrupt_journal_config", "case {idx}");
                    assert!(!wait.eligible_for_local_demand, "case {idx}");
                }
                other => panic!("case {idx}: expected corrupt Wait, got {other:?}"),
            }

            // ensure_demand & acquire_generation_lease & rollback fail closed.
            let ensure = service.ensure_demand(&demand, "claimant-1");
            assert_eq!(ensure.state, HostPackReadinessState::Unknown, "case {idx}");
            let lease_err = service
                .acquire_generation_lease(&demand)
                .expect_err("lease must fail closed");
            assert_eq!(
                lease_err.state,
                HostPackReadinessState::Unknown,
                "case {idx}"
            );
            assert_eq!(
                service.rollback(service.journal_binding_id(), &demand),
                Err(SpeechPackControlError::Unavailable(
                    "corrupt_journal_config".to_owned()
                )),
                "case {idx}"
            );

            // reconcile_journal_speech_state must abort BEFORE mutating state.json or job.json!
            let rec = reconcile_journal_speech_state(&service, None, LockOptions::default())
                .expect("reconcile returns Ok(aborted)");
            assert!(rec.aborted_corrupt_config, "case {idx}");
            assert_eq!(
                fs::read(paths.state_file()).expect("read state"),
                state_bytes_before,
                "case {idx}: state.json must be untouched"
            );
            assert!(
                paths.job_file().exists(),
                "case {idx}: job.json must be untouched"
            );
            assert_eq!(
                fs::read_to_string(journal.join("config/journal.json")).expect("read config"),
                *body,
                "case {idx}: corrupt journal.json must never be overwritten"
            );
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(feature = "runtime-fetch-test")]
    mod loopback_tests {
        use super::*;
        use std::collections::BTreeMap;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::AtomicUsize;
        use std::time::Instant;

        use solstone_core_journal_io::whole_journal_restore::{
            WholeJournalRestoreSource, clear_whole_journal_restore, publish_whole_journal_restore,
        };

        struct MiniOriginServer {
            base_url: String,
            request_count: Arc<AtomicUsize>,
            stalled: Arc<AtomicBool>,
            stop: Arc<AtomicBool>,
            handle: Option<thread::JoinHandle<()>>,
        }

        impl MiniOriginServer {
            fn start(files: BTreeMap<String, Vec<u8>>, stalled: bool) -> Self {
                let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
                listener.set_nonblocking(true).expect("nonblocking");
                let addr = listener.local_addr().expect("local addr");
                let request_count = Arc::new(AtomicUsize::new(0));
                let stalled_flag = Arc::new(AtomicBool::new(stalled));
                let stop = Arc::new(AtomicBool::new(false));

                let rc = Arc::clone(&request_count);
                let sf = Arc::clone(&stalled_flag);
                let st = Arc::clone(&stop);
                let handle = thread::spawn(move || {
                    while !st.load(Ordering::Acquire) {
                        match listener.accept() {
                            Ok((mut stream, _)) => {
                                let files_clone = files.clone();
                                let rc_c = Arc::clone(&rc);
                                let sf_c = Arc::clone(&sf);
                                let st_c = Arc::clone(&st);
                                thread::spawn(move || {
                                    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                                    let mut buf = [0u8; 4096];
                                    let Ok(n) = stream.read(&mut buf) else {
                                        return;
                                    };
                                    let req = String::from_utf8_lossy(&buf[..n]);
                                    let first_line = req.lines().next().unwrap_or("");
                                    let path = first_line
                                        .split_whitespace()
                                        .nth(1)
                                        .unwrap_or("/")
                                        .trim_start_matches('/')
                                        .to_owned();
                                    let range_start: usize = req
                                        .lines()
                                        .find_map(|line| {
                                            let lower = line.to_ascii_lowercase();
                                            lower
                                                .strip_prefix("range: bytes=")
                                                .and_then(|rest| rest.split('-').next())
                                                .and_then(|s| s.trim().parse::<usize>().ok())
                                        })
                                        .unwrap_or(0);
                                    rc_c.fetch_add(1, Ordering::AcqRel);
                                    let Some(body) = files_clone.get(&path) else {
                                        let _ = stream.write_all(
                                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                        );
                                        return;
                                    };
                                    if sf_c.load(Ordering::Acquire) {
                                        // Send partial bytes and hold open until stopped/stalled cleared.
                                        let partial_len = (body.len() / 2).max(1);
                                        let header = format!(
                                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                            body.len()
                                        );
                                        let _ = stream.write_all(header.as_bytes());
                                        let _ = stream.write_all(&body[..partial_len]);
                                        let _ = stream.flush();
                                        while sf_c.load(Ordering::Acquire)
                                            && !st_c.load(Ordering::Acquire)
                                        {
                                            thread::sleep(Duration::from_millis(20));
                                        }
                                        return;
                                    }
                                    if range_start > 0 && range_start < body.len() {
                                        let slice = &body[range_start..];
                                        let header = format!(
                                            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {}-{}/{}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                            range_start,
                                            body.len() - 1,
                                            body.len(),
                                            slice.len()
                                        );
                                        let _ = stream.write_all(header.as_bytes());
                                        let _ = stream.write_all(slice);
                                    } else {
                                        let header = format!(
                                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                                            body.len()
                                        );
                                        let _ = stream.write_all(header.as_bytes());
                                        let _ = stream.write_all(body);
                                    }
                                    let _ = stream.flush();
                                });
                            }
                            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                                thread::sleep(Duration::from_millis(10));
                            }
                            Err(_) => break,
                        }
                    }
                });

                Self {
                    base_url: format!("http://127.0.0.1:{}", addr.port()),
                    request_count,
                    stalled: stalled_flag,
                    stop,
                    handle: Some(handle),
                }
            }

            fn requests(&self) -> usize {
                self.request_count.load(Ordering::Acquire)
            }
        }

        impl Drop for MiniOriginServer {
            fn drop(&mut self) {
                self.stop.store(true, Ordering::Release);
                self.stalled.store(false, Ordering::Release);
                if let Some(h) = self.handle.take() {
                    let _ = h.join();
                }
            }
        }

        fn sha256_hex(bytes: &[u8]) -> String {
            format!("{:x}", Sha256::digest(bytes))
        }

        fn make_test_recipe(revision: &str, weights: &[u8]) -> (String, BTreeMap<String, Vec<u8>>) {
            let notice = sp::INDIC_600M_EXT2_R1_NOTICE_BYTES.to_vec();
            let tokens = b"0 <blk>\n1 a\n".to_vec();
            let graph = format!("graph-{revision}").into_bytes();
            let unit = "speech-pack-indic-600m-ext2";
            let mut files = BTreeMap::new();
            files.insert(
                format!("assets/{unit}/{revision}/weights.bin"),
                weights.to_vec(),
            );
            files.insert(format!("assets/{unit}/{revision}/te.onnx"), graph.clone());
            files.insert(
                format!("assets/{unit}/{revision}/tokens.txt"),
                tokens.clone(),
            );
            files.insert(
                format!("assets/{unit}/{revision}/NOTICE.txt"),
                notice.clone(),
            );

            let toml = format!(
                r#"
schema = 1
unit = "{unit}"
family_id = "indic-600m-ext2"
revision = "{revision}"
upstream_repo = "example/indic"
upstream_revision = "rev-{revision}"
adapter = "sherpa-nemo-ctc-v1"
helper_protocol = "speech-worker-v1"
sample_rate_hz = 16000
max_window_samples = 480000

[[profiles]]
profile_id = "indic-600m-ext2-r1-te"
language_tag = "te"
graph_member = "te.onnx"

[[members]]
filename = "weights.bin"
role = "weights"
origin_key = "assets/{unit}/{revision}/weights.bin"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "te.onnx"
role = "model_graph"
origin_key = "assets/{unit}/{revision}/te.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "tokens.txt"
role = "tokenizer"
origin_key = "assets/{unit}/{revision}/tokens.txt"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "NOTICE.txt"
role = "notice"
origin_key = "assets/{unit}/{revision}/NOTICE.txt"
size_bytes = {}
sha256 = "{}"
"#,
                weights.len(),
                sha256_hex(weights),
                graph.len(),
                sha256_hex(&graph),
                tokens.len(),
                sha256_hex(&tokens),
                notice.len(),
                sha256_hex(&notice),
            );
            (toml, files)
        }

        #[allow(clippy::too_many_arguments)]
        fn build_service(
            journal: &Path,
            cache_root: &Path,
            state_root: &Path,
            recipe_toml: &str,
            base_url: &str,
            dark_probe: bool,
            metered: MeteredConnectionState,
            worker_mode: bool,
            read_only: bool,
            sink: Arc<RecordingWakeSink>,
        ) -> Arc<LiveHostSpeechPackService> {
            LiveHostSpeechPackService::for_loopback_test(
                journal.to_path_buf(),
                cache_root.to_path_buf(),
                state_root.to_path_buf(),
                "inst-loopback",
                test_pilot_catalog(),
                recipe_toml,
                base_url,
                true,
                dark_probe,
                Some(1024 * 1024 * 1024),
                metered,
                worker_mode,
                read_only,
                Arc::new(SpeechWakeCoordinator::new()),
                sink,
            )
        }

        #[test]
        fn ac3_dark_runtime_probe_fails_closed_end_to_end() {
            let tmp = TempDir::new().expect("tempdir");
            let journal = tmp.path().join("journal");
            setup_journal(
                &journal,
                Some(r#"{"transcribe":{"language":"te","pilots":["te"]}}"#),
            );
            let (toml, files) = make_test_recipe("r1", b"weights-r1-payload-0123456789");
            let server = MiniOriginServer::start(files, false);
            let sink = Arc::new(RecordingWakeSink::new(false));
            let service = build_service(
                &journal,
                &tmp.path().join("cache"),
                &tmp.path().join("state"),
                &toml,
                &server.base_url,
                true,
                MeteredConnectionState::Unmetered,
                false,
                false,
                sink,
            );

            let demand = te_demand();
            let _ = service
                .install(service.journal_binding_id(), &demand, false)
                .expect("start install");
            service.manager().join_background_workers();

            let snap = service.probe(&demand);
            assert_eq!(snap.state, HostPackReadinessState::FailedRuntime);
            assert!(snap.usable_generation.is_none());
        }

        #[test]
        fn ac4_outbox_convergence_negative_twin_and_suppressed_claim_cleanup() {
            let tmp = TempDir::new().expect("tempdir");
            let (toml, files) = make_test_recipe("r1", b"weights-ac4-payload-0123456789");
            let server = MiniOriginServer::start(files, false);

            // Journal 1: unacknowledged cold-cancel receipt + waiting intent -> suppresses, 0 download.
            let j1 = tmp.path().join("j1");
            setup_journal(
                &j1,
                Some(r#"{"transcribe":{"language":"te","pilots":["te"]}}"#),
            );
            seed_waiting_intent(&j1, "clip1.wav", "te");
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let sink1 = Arc::new(RecordingWakeSink::new(false));
            let svc1 = build_service(
                &j1,
                &cache,
                &state,
                &toml,
                &server.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::clone(&sink1),
            );
            // Seed unacknowledged cold-cancel receipt in state.json for j1.
            let mut st = sp::RegistryState {
                epoch: 5,
                ..Default::default()
            };
            let rec = st.journal_mut(svc1.scope());
            rec.last_operation_epochs.insert("te".to_owned(), 5);
            rec.last_cancel_receipts.insert(
                "te".to_owned(),
                sp::CancelReceipt {
                    operation_epoch: 5,
                    language_tag: "te".to_owned(),
                    family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                    kept_usable_active: false,
                    cancelled_shared_transfer: true,
                    portable_policy_acked: false,
                },
            );
            fs::create_dir_all(&state).expect("state dir");
            fs::write(
                svc1.manager().paths().state_file(),
                serde_json::to_vec_pretty(&st).unwrap(),
            )
            .expect("write state");

            // Read-only reconcile skips without touching anything.
            let svc1_ro = build_service(
                &j1,
                &cache,
                &state,
                &toml,
                &server.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                true,
                Arc::clone(&sink1),
            );
            let ro_rep =
                reconcile_journal_speech_state(&svc1_ro, None, LockOptions::default()).unwrap();
            assert!(ro_rep.skipped_read_only);
            assert_eq!(server.requests(), 0);

            // Real reconcile materializes suppression, acknowledges receipt, starts 0 downloads.
            let rep1 = reconcile_journal_speech_state(&svc1, None, LockOptions::default()).unwrap();
            assert_eq!(rep1.materialized_cold_cancels, 1);
            assert_eq!(rep1.started_waiting_intents, 0);
            assert_eq!(server.requests(), 0);
            let cfg1 = read_journal_config(&j1).unwrap().config.unwrap();
            assert!(
                read_journal_speech_pack_policy_strict(&cfg1)
                    .unwrap()
                    .is_suppressed("te")
            );
            assert!(
                svc1.pending_cold_cancel_receipts(svc1.journal_binding_id())
                    .unwrap()
                    .is_empty()
            );

            // Negative twin (Journal 2): identical waiting intent WITHOUT cold-cancel receipt DOES download & wake!
            let j2 = tmp.path().join("j2");
            setup_journal(
                &j2,
                Some(r#"{"transcribe":{"language":"te","pilots":["te"]}}"#),
            );
            seed_waiting_intent(&j2, "clip2.wav", "te");
            let sink2 = Arc::new(RecordingWakeSink::new(false));
            let svc2 = build_service(
                &j2,
                &cache,
                &state,
                &toml,
                &server.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::clone(&sink2),
            );
            let rep2 = reconcile_journal_speech_state(&svc2, None, LockOptions::default()).unwrap();
            assert_eq!(rep2.started_waiting_intents, 1);
            svc2.manager().join_background_workers();
            assert_eq!(
                svc2.probe(&te_demand()).state,
                HostPackReadinessState::Ready
            );
            assert!(server.requests() > 0);
            assert_eq!(sink2.count(), 1);

            // Suppressed-claim cleanup (AC4.2): j1 gets a ghost desired claim while suppressed on disk,
            // reconcile removes j1's claim while preserving j2's shared pack!
            let _ = sp::policy::update_state(svc1.manager().paths(), |s| {
                s.journal_mut(svc1.scope()).claims.insert(
                    "te".to_owned(),
                    sp::LanguageClaim {
                        family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                        profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
                        desired: true,
                        pending_target_digest: Some("abc".to_owned()),
                        operation_epoch: 10,
                        pending_allow_metered_once: false,
                        claim_epoch: 10,
                    },
                );
                Ok(())
            });
            let rep_clean =
                reconcile_journal_speech_state(&svc1, None, LockOptions::default()).unwrap();
            assert_eq!(rep_clean.removed_suppressed_claims, 1);
            assert_eq!(
                svc1.probe(&te_demand()).state,
                HostPackReadinessState::Suppressed
            );
            // j2 stays completely intact and Ready!
            assert_eq!(
                svc2.probe(&te_demand()).state,
                HostPackReadinessState::Ready
            );
        }

        #[test]
        fn ac5_worker_handoff_zero_artifacts_convey_resume_and_interrupt_upgrade_and_restore_fence()
        {
            let tmp = TempDir::new().expect("tempdir");
            let j1 = tmp.path().join("j1");
            setup_journal(
                &j1,
                Some(r#"{"transcribe":{"language":"te","pilots":["te"]}}"#),
            );
            seed_waiting_intent(&j1, "clip1.wav", "te");

            let (toml_r1, files_r1) = make_test_recipe("r1", &vec![b'A'; 4096]);
            let server_r1 = MiniOriginServer::start(files_r1, false);
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let sink = Arc::new(RecordingWakeSink::new(false));

            // 1. Pre-shutdown worker handoff creates ZERO cache_root / install.lock / job.json / .fetch/
            let worker = build_service(
                &j1,
                &cache,
                &state,
                &toml_r1,
                &server_r1.base_url,
                false,
                MeteredConnectionState::Unmetered,
                true,
                false,
                Arc::clone(&sink),
            );
            let demand = te_demand();
            let w_snap = worker.ensure_demand(&demand, "claimant-w1");
            assert!(w_snap.usable_generation.is_none());
            assert!(
                !cache.exists(),
                "worker mode must not create cache_root or install.lock"
            );
            assert!(worker.has_pending_target_for_language("te"));
            assert_eq!(server_r1.requests(), 0);

            // 2. Convey reconciles, picks up pending demand, downloads r1, and wakes clip1.wav!
            let convey = build_service(
                &j1,
                &cache,
                &state,
                &toml_r1,
                &server_r1.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::clone(&sink),
            );
            let rep =
                reconcile_journal_speech_state(&convey, None, LockOptions::default()).unwrap();
            assert_eq!(rep.resumed_pending_transfers, 1);
            convey.manager().join_background_workers();
            assert_eq!(convey.probe(&demand).state, HostPackReadinessState::Ready);
            assert_eq!(sink.count(), 1);

            // 3. Second journal uses worker_mode against ALREADY-SEALED local pack: 0 HTTP requests!
            let reqs_before = server_r1.requests();
            let j2 = tmp.path().join("j2");
            setup_journal(
                &j2,
                Some(r#"{"transcribe":{"language":"te","pilots":["te"]}}"#),
            );
            let worker_j2 = build_service(
                &j2,
                &cache,
                &state,
                &toml_r1,
                &server_r1.base_url,
                false,
                MeteredConnectionState::Unmetered,
                true,
                false,
                Arc::new(RecordingWakeSink::new(false)),
            );
            let fast_snap = worker_j2.ensure_demand(&demand, "claimant-j2");
            assert_eq!(fast_snap.state, HostPackReadinessState::Ready);
            assert_eq!(server_r1.requests(), reqs_before);

            // 4. Lease defers reclaim; multi-journal GC preserves j2 when j1 removes.
            let lease_j2 = worker_j2
                .acquire_generation_lease(&demand)
                .expect("lease j2");
            let rem_j1 = convey
                .remove(convey.journal_binding_id(), &demand)
                .expect("remove j1");
            assert_eq!(rem_j1.reclaimed_bytes, 0);
            assert!(!rem_j1.deferred_reclaim);
            assert_eq!(
                worker_j2.probe(&demand).state,
                HostPackReadinessState::Ready
            );
            let rem_j2 = worker_j2
                .remove(worker_j2.journal_binding_id(), &demand)
                .expect("remove j2 while leased");
            assert_eq!(rem_j2.reclaimed_bytes, 0);
            assert!(rem_j2.deferred_reclaim);
            drop(lease_j2);

            // 5. Interrupted upgrade under auto_download: true (r1 active + r2 pending) resumes
            // and publishes r2 (retaining r1 as predecessor) AND on metered host still wakes r1!
            let j3 = tmp.path().join("j3");
            setup_journal(
                &j3,
                Some(r#"{"transcribe":{"language":"te","pilots":["te"]}}"#),
            );
            let sink_j3 = Arc::new(RecordingWakeSink::new(false));
            let convey_j3_r1 = build_service(
                &j3,
                &cache,
                &state,
                &toml_r1,
                &server_r1.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::clone(&sink_j3),
            );
            let _ = convey_j3_r1
                .install(convey_j3_r1.journal_binding_id(), &demand, false)
                .expect("install r1 on j3");
            convey_j3_r1.manager().join_background_workers();
            assert_eq!(
                convey_j3_r1.probe(&demand).state,
                HostPackReadinessState::Ready
            );

            let (toml_r2, files_r2) = make_test_recipe("r2", &vec![b'B'; 4096]);
            let desc_r2 = sp::FamilyDescriptor::from_toml_str(&toml_r2).unwrap();
            let digest_r2 = desc_r2.descriptor_digest();
            let server_r2 = MiniOriginServer::start(files_r2, false);

            // Inject pending r2 digest into j3's claim alongside active r1.
            let _ = sp::policy::update_state(convey_j3_r1.manager().paths(), |s| {
                s.journal_mut(convey_j3_r1.scope())
                    .claims
                    .get_mut("te")
                    .unwrap()
                    .pending_target_digest = Some(digest_r2.clone());
                Ok(())
            });
            seed_waiting_intent(&j3, "clip_r1_metered.wav", "te");

            // Metered reconcile: r2 upgrade is MeteredBlocked (non-fatal!), yet Step D STILL wakes
            // clip_r1_metered.wav on active r1!
            let convey_j3_metered = build_service(
                &j3,
                &cache,
                &state,
                &toml_r2,
                &server_r2.base_url,
                false,
                MeteredConnectionState::Metered,
                false,
                false,
                Arc::clone(&sink_j3),
            );
            let rep_metered =
                reconcile_journal_speech_state(&convey_j3_metered, None, LockOptions::default())
                    .expect("metered upgrade error must be non-fatal");
            assert_eq!(rep_metered.resumed_pending_transfers, 0);
            assert_eq!(rep_metered.wake_report.dispatched_files, 1);

            // Unmetered reconcile resumes interrupted r2 upgrade and publishes r2 keeping r1 rollback!
            let convey_j3_r2 = build_service(
                &j3,
                &cache,
                &state,
                &toml_r2,
                &server_r2.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::clone(&sink_j3),
            );
            let rep_r2 =
                reconcile_journal_speech_state(&convey_j3_r2, None, LockOptions::default())
                    .unwrap();
            assert_eq!(rep_r2.resumed_pending_transfers, 1);
            convey_j3_r2.manager().join_background_workers();
            let snap_r2 = convey_j3_r2.probe(&demand);
            assert_eq!(snap_r2.state, HostPackReadinessState::Ready);
            assert!(snap_r2.rollback_available);
            assert_eq!(
                snap_r2.usable_generation.as_ref().unwrap().generation_id,
                digest_r2
            );

            // Verified notices carry installed generation_id and fail closed on tamper.
            let notices = convey_j3_r2.read_notices(&demand).expect("notices");
            assert!(notices.generation_id.is_some());
            assert!(!notices.text.is_empty());

            // 6. Active restore fences reconcile & wake bridge cleanly.
            let restore_source = WholeJournalRestoreSource::Byo {
                repository: "/tmp/test-repo".to_owned(),
                backend: "local".to_owned(),
            };
            let restore = publish_whole_journal_restore(
                &j3,
                &restore_source,
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "/journal",
            )
            .expect("publish restore");
            let rep_restore =
                reconcile_journal_speech_state(&convey_j3_r2, None, LockOptions::default())
                    .unwrap();
            assert!(rep_restore.skipped_restore);
            assert!(convey_j3_r2.acquire_generation_lease(&demand).is_err());
            clear_whole_journal_restore(&j3, &restore).expect("clear restore");
        }

        #[test]
        fn ac5_bounded_shutdown_stalled_resume_and_wake_retry() {
            let tmp = TempDir::new().expect("tempdir");
            let j = tmp.path().join("j-stall");
            setup_journal(
                &j,
                Some(r#"{"transcribe":{"language":"te","pilots":["te"]}}"#),
            );
            seed_waiting_intent(&j, "clip_stall.wav", "te");

            let (toml, files) = make_test_recipe("r1", &vec![b'Z'; 65_536]);
            let server = MiniOriginServer::start(files, true);
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let sink = Arc::new(RecordingWakeSink::new(true));

            let svc = build_service(
                &j,
                &cache,
                &state,
                &toml,
                &server.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::clone(&sink),
            );
            let demand = te_demand();
            let _ = svc
                .install(svc.journal_binding_id(), &demand, false)
                .expect("start stalled install");
            thread::sleep(Duration::from_millis(120));

            let started = Instant::now();
            let joined = svc.shutdown_and_join_bounded(Duration::from_millis(500));
            assert!(
                !joined,
                "stalled transfer should trigger bounded timeout rather than blocking forever"
            );
            assert!(
                started.elapsed() < Duration::from_millis(1500),
                "shutdown_and_join_bounded must return promptly"
            );

            // Release the stalled mock socket so the simulated old process finishes exiting and
            // releases `install.lock`, confirming `pending_target_digest` survived shutdown.
            server.stalled.store(false, Ordering::Release);
            let wait_deadline = Instant::now() + Duration::from_secs(3);
            while solstone_core_journal_io::lock_is_held(
                svc.manager().paths().install_lock_target(),
            )
            .unwrap_or(false)
                && Instant::now() < wait_deadline
            {
                thread::sleep(Duration::from_millis(20));
            }
            assert!(
                !solstone_core_journal_io::lock_is_held(
                    svc.manager().paths().install_lock_target()
                )
                .unwrap_or(false),
                "old worker should release install.lock once stalled socket closes"
            );
            assert!(svc.has_pending_target_for_language("te"));

            // Restart service with failing wake sink first -> publishes r1,
            // leaves notified_epoch unadvanced, signals wake_retry_notify.
            let svc2 = build_service(
                &j,
                &cache,
                &state,
                &toml,
                &server.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::clone(&sink),
            );
            let _ = reconcile_journal_speech_state(&svc2, None, LockOptions::default()).unwrap();
            svc2.manager().join_background_workers();
            assert_eq!(svc2.probe(&demand).state, HostPackReadinessState::Ready);
            assert_eq!(sink.count(), 0);
            let st_before = sp::policy::read_state_read_only(svc2.manager().paths()).unwrap();
            let fam_before = st_before
                .journal(svc2.scope())
                .unwrap()
                .families
                .get(sp::INDIC_600M_EXT2_FAMILY_ID)
                .unwrap();
            assert!(fam_before.published_epoch > fam_before.notified_epoch);

            // Now clear sink failure and reconcile -> delivers wake once and advances notified_epoch!
            sink.set_fail(false);
            let rep = reconcile_journal_speech_state(&svc2, None, LockOptions::default()).unwrap();
            assert_eq!(rep.startup_reconcile_wakes, 1);
            assert_eq!(sink.count(), 1);
            let st_after = sp::policy::read_state_read_only(svc2.manager().paths()).unwrap();
            let fam_after = st_after
                .journal(svc2.scope())
                .unwrap()
                .families
                .get(sp::INDIC_600M_EXT2_FAMILY_ID)
                .unwrap();
            assert_eq!(fam_after.notified_epoch, fam_after.published_epoch);

            // Clean-journal on_auto_download_changed(false) creates zero files under state_root.
            let clean_tmp = TempDir::new().expect("clean tmp");
            let clean_j = clean_tmp.path().join("clean-j");
            setup_journal(&clean_j, Some(r#"{"transcribe":{"language":"en"}}"#));
            let clean_state = clean_tmp.path().join("clean-state");
            let clean_svc = build_service(
                &clean_j,
                &clean_tmp.path().join("clean-cache"),
                &clean_state,
                &toml,
                &server.base_url,
                false,
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(RecordingWakeSink::new(false)),
            );
            clean_svc.on_auto_download_changed(clean_svc.journal_binding_id(), false);
            assert!(!clean_state.exists());
        }
    }
}
