// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Desktop host speech-pack adapter bridging spoken-language routing/control contracts to
//! `solstone-core-speech-packs`, with acyclic lock ordering, claim-only worker handoff,
//! bidirectional startup reconciliation, and fail-closed corrupt-config handling.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak, mpsc};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_callosum::{CallosumEnvelope, CallosumOneShotSender};
use solstone_core_installation_identity::{
    LifecycleState, OwnerBase, PlatformTag, RootToken, load_installation_binding, namespace_name,
    owner_base, read_installation_journal_census, root_token_from_path,
};
use solstone_core_journal::resolve_identity_root_from_executable_dir;
use solstone_core_journal_config::speech_language::{
    ActiveSpeechLane, JournalSpeechPackPolicy, OfferState, ReleaseCatalog, ReleaseOfferState,
    TRANSCRIBE_SPEECH_PACKS_KEY, apply_journal_speech_pack_policy, canonicalize_speech_language,
    language_is_checked,
};
use solstone_core_journal_config::{read_journal_config, read_journal_config_bound};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::whole_journal_restore::{
    TargetUseOwner, begin_target_use, whole_journal_restore_blocks,
};
use solstone_core_journal_io::{AtomicWriteOptions, FileLock, JournalRoot, hold_lock, write_text};
use solstone_core_speech_packs as sp;
use solstone_core_speech_wire as wire;
use tokio::sync::Notify;

use super::intent::{
    claimant_id_for, journal_binding_id_for, list_intents, segment_dir_for_unit,
    segment_is_tombstoned, source_is_analyzed, source_is_exhausted_failed,
};
use super::native_runtime::{
    ComponentInstallOutcome, ComponentInstallPhase, ComponentInstallProgress,
    ComponentInstallRequest, NativeSpeechRuntimeProbe, SpeechComponentStatus,
    SpeechRuntimeVerifyError, is_reparse_or_symlink, runs_in_bundled_helper,
    speech_component_data_root,
};
use super::readiness::{
    GenerationLease, HostPackReadinessState, HostPackSnapshot, HostSpeechPackControl,
    HostSpeechReadiness, InstalledPackGeneration, MeteredConnectionState, PackDemand,
    PackTransferEstimate, PackUpdateStatus, PendingColdCancelReceipt, SpeechPackCancelResult,
    SpeechPackControlError, SpeechPackNoticeBundle, SpeechPackRemoveResult, VerifiedPackMember,
};
use super::spoken_check::{LanguageCheck, check_spoken_language};
use super::wake::{CallosumSpeechWakeSink, SpeechWakeCoordinator, SpeechWakeSink, WakeReport};
use super::{
    HostedSpeechCapabilities, SpeechRouteDecision, SpeechRouter,
    hold_speech_pack_policy_lock_bound, pack_demand_for_language, parakeet_answers_here,
    parakeet_installed_here, read_journal_speech_pack_policy_strict, setup_is_complete,
    speech_lane,
};

/// Callosum tract used by short-lived transcribe workers to notify Convey of new local pack demand.
pub const SPEECH_PACK_DEMAND_TRACT: &str = "speech";
/// Callosum event name emitted on [`SPEECH_PACK_DEMAND_TRACT`] after committing pending demand.
pub const SPEECH_PACK_DEMAND_EVENT: &str = "pack_demand";

const WAKE_BRIDGE_CALLOSUM_TIMEOUT: Duration = Duration::from_millis(250);
const DEMAND_SIGNAL_CALLOSUM_TIMEOUT: Duration = Duration::from_millis(500);
const EXE_FALLBACK_DOMAIN: &[u8] = b"solstone-speech-pack-exe-v1\0";
const COMPONENT_INTENTS_FILENAME: &str = "speech-component-intents.json";
const COMPONENT_INTENTS_LOCK_NAME: &str = "speech-component-intents";
const COMPONENT_INTENTS_SCHEMA: u32 = 1;
const MAX_GENERATION_JSON_BYTES: u64 = 65_536;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct ComponentIntentStore {
    schema: u32,
    next_epoch: u64,
    #[serde(default)]
    journals: BTreeMap<String, JournalComponentIntents>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct JournalComponentIntents {
    #[serde(default)]
    families: BTreeMap<String, DurableComponentIntent>,
    #[serde(default)]
    pending_cold_cancels: BTreeMap<String, PendingComponentCancelReceipt>,
}

fn component_intent_key(family_id: &str, language_tag: &str) -> String {
    format!("{family_id}::{language_tag}")
}

impl JournalComponentIntents {
    fn get_for(&self, family_id: &str, language_tag: &str) -> Option<&DurableComponentIntent> {
        let key = component_intent_key(family_id, language_tag);
        if let Some(ent) = self.families.get(&key) {
            return Some(ent);
        }
        self.families
            .get(family_id)
            .filter(|ent| ent.language_tag == language_tag)
    }

    fn get_mut_for(
        &mut self,
        family_id: &str,
        language_tag: &str,
    ) -> Option<&mut DurableComponentIntent> {
        let key = component_intent_key(family_id, language_tag);
        if self.families.contains_key(&key) {
            return self.families.get_mut(&key);
        }
        if self
            .families
            .get(family_id)
            .is_some_and(|ent| ent.language_tag == language_tag)
        {
            return self.families.get_mut(family_id);
        }
        None
    }

    fn insert_for(&mut self, intent: DurableComponentIntent) {
        if self
            .families
            .get(&intent.family_id)
            .is_some_and(|ent| ent.language_tag == intent.language_tag)
        {
            self.families.remove(&intent.family_id);
        }
        let key = component_intent_key(&intent.family_id, &intent.language_tag);
        self.families.insert(key, intent);
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct PendingComponentCancelReceipt {
    language_tag: String,
    operation_id: String,
    operation_epoch: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct DurableComponentIntent {
    language_tag: String,
    family_id: String,
    profile_id: String,
    operation_id: String,
    operation_epoch: u64,
    claim_epoch: u64,
    explicit_install: bool,
    allow_metered: bool,
    repair_corrupt: bool,
    cancelled: bool,
    completed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    manifest_sha256: Option<String>,
    #[serde(default)]
    wake_pending: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    terminal_state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    terminal_reason: Option<String>,
}

fn intent_matches_active_pin(
    ent: &DurableComponentIntent,
    runtime_probe: Option<&NativeSpeechRuntimeProbe>,
) -> bool {
    match (
        ent.manifest_sha256.as_deref(),
        runtime_probe.and_then(|probe| probe.pin_for_family(&ent.family_id)),
    ) {
        (Some(intent_sha), Some(pin)) => intent_sha == pin.manifest_sha256(),
        _ => true,
    }
}

fn is_descriptor_sealed_locally(
    manager: &sp::HostSpeechPackManager,
    desc: &sp::FamilyDescriptor,
) -> bool {
    desc.to_artifact_generation().ok().is_some_and(|inv| {
        let gen_dir = inv.directory(&manager.paths().generations_root());
        sp::disk::generation_structurally_complete_for_inventory(&inv, &gen_dir)
    })
}

fn scope_intent_key(scope: &sp::JournalScope) -> String {
    format!("{}:{}", scope.installation_id, scope.journal_id)
}

fn format_component_operation_id(journal_id: &str, epoch: u64) -> String {
    let prefix: String = journal_id.chars().take(12).collect();
    format!("comp:{prefix}:{epoch}")
}

fn is_component_operation_id(op_id: &str) -> bool {
    op_id.starts_with("comp:")
}

fn component_intents_path(state_root: &Path) -> PathBuf {
    state_root.join(COMPONENT_INTENTS_FILENAME)
}

fn component_intents_lock_target(state_root: &Path) -> PathBuf {
    state_root.join(COMPONENT_INTENTS_LOCK_NAME)
}

/// A store that can't be read counts as empty.
fn read_component_intent_store_read_only(state_root: &Path) -> ComponentIntentStore {
    read_component_intent_store_strict(state_root).unwrap_or_else(|_| empty_component_intents())
}

fn read_component_intent_store_strict(
    state_root: &Path,
) -> Result<ComponentIntentStore, &'static str> {
    match fs::read(component_intents_path(state_root)) {
        Ok(bytes) => serde_json::from_slice::<ComponentIntentStore>(&bytes)
            .ok()
            .filter(|st| st.schema == COMPONENT_INTENTS_SCHEMA)
            .ok_or("component_intent_store_corrupt"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(empty_component_intents()),
        Err(_) => Err("component_intent_store_io"),
    }
}

fn empty_component_intents() -> ComponentIntentStore {
    ComponentIntentStore {
        schema: COMPONENT_INTENTS_SCHEMA,
        ..Default::default()
    }
}

fn mutate_component_intent_store<T>(
    state_root: &Path,
    mutate: impl FnOnce(&mut ComponentIntentStore) -> T,
) -> Result<T, &'static str> {
    fs::create_dir_all(state_root).map_err(|_| "component_intent_store_io")?;
    let _lock = hold_lock(
        component_intents_lock_target(state_root),
        LockOptions::default(),
    )
    .map_err(|_| "component_intent_store_locked")?;
    let mut store = read_component_intent_store_read_only(state_root);
    store.schema = COMPONENT_INTENTS_SCHEMA;
    let out = mutate(&mut store);
    let encoded = serde_json::to_string_pretty(&store).map_err(|_| "component_intent_store_io")?;
    write_text(
        component_intents_path(state_root),
        &encoded,
        AtomicWriteOptions::default(),
    )
    .map_err(|_| "component_intent_store_io")?;
    Ok(out)
}

#[derive(Clone)]
struct ActiveComponentJob {
    operation_id: String,
    operation_epoch: u64,
    claim_epoch: u64,
    explicit_install: bool,
    repair_corrupt: bool,
    cancel: Arc<AtomicBool>,
    progress: Arc<Mutex<ComponentInstallProgress>>,
}

#[derive(Default)]
struct ComponentJobCoordinator {
    active: Mutex<HashMap<(String, String), ActiveComponentJob>>,
    threads: Mutex<Vec<thread::JoinHandle<()>>>,
}

impl ComponentJobCoordinator {
    fn active_for_demand(&self, family_id: &str, language_tag: &str) -> Option<ActiveComponentJob> {
        self.active
            .lock()
            .expect("lock component jobs")
            .get(&(family_id.to_owned(), language_tag.to_owned()))
            .cloned()
    }

    fn insert_active(
        &self,
        family_id: String,
        language_tag: String,
        job: ActiveComponentJob,
    ) -> Option<ActiveComponentJob> {
        self.active
            .lock()
            .expect("lock component jobs")
            .insert((family_id, language_tag), job)
    }

    fn mark_explicit(&self, family_id: &str, language_tag: &str, operation_id: &str) {
        let mut guard = self.active.lock().expect("lock component jobs");
        if let Some(job) = guard.get_mut(&(family_id.to_owned(), language_tag.to_owned()))
            && job.operation_id == operation_id
        {
            job.explicit_install = true;
        }
    }

    fn remove_if_op(
        &self,
        family_id: &str,
        language_tag: &str,
        operation_id: &str,
    ) -> Option<ActiveComponentJob> {
        let key = (family_id.to_owned(), language_tag.to_owned());
        let mut guard = self.active.lock().expect("lock component jobs");
        if guard
            .get(&key)
            .is_some_and(|job| job.operation_id == operation_id)
        {
            guard.remove(&key)
        } else {
            None
        }
    }

    fn cancel_matching(&self, family_id: &str, language_tag: &str, operation_id: &str) -> bool {
        if let Some(job) = self.remove_if_op(family_id, language_tag, operation_id) {
            job.cancel.store(true, Ordering::Release);
            true
        } else {
            false
        }
    }

    fn cancel_auto_for(&self, family_id: &str, language_tag: &str) -> Option<String> {
        let key = (family_id.to_owned(), language_tag.to_owned());
        let mut guard = self.active.lock().expect("lock component jobs");
        if guard.get(&key).is_some_and(|job| !job.explicit_install) {
            let job = guard.remove(&key).expect("checked above");
            job.cancel.store(true, Ordering::Release);
            Some(job.operation_id)
        } else {
            None
        }
    }

    fn cancel_all(&self) {
        let jobs: Vec<ActiveComponentJob> = self
            .active
            .lock()
            .expect("lock component jobs")
            .drain()
            .map(|(_, j)| j)
            .collect();
        for job in jobs {
            job.cancel.store(true, Ordering::Release);
        }
    }

    fn push_thread(&self, handle: thread::JoinHandle<()>) {
        self.threads
            .lock()
            .expect("lock component threads")
            .push(handle);
    }

    fn join_all(&self) {
        let handles: Vec<thread::JoinHandle<()>> =
            std::mem::take(&mut *self.threads.lock().expect("lock component threads"));
        for handle in handles {
            let _ = handle.join();
        }
    }
}

/// Emit a best-effort content-free `speech.pack_demand` hint on `health/callosum.sock` so a
/// running Convey coordinator picks up a worker-committed durable demand immediately.
pub fn emit_speech_pack_demand(journal_root: &Path, demand: &PackDemand) -> Result<(), String> {
    send_pack_demand_hint(
        journal_root,
        Map::from_iter([
            ("language_tag".to_owned(), json!(demand.language_tag)),
            ("family_id".to_owned(), json!(demand.family_id)),
            ("profile_id".to_owned(), json!(demand.profile_id)),
        ]),
    )
}

/// Have a running Convey coordinator look at every waiting recording again, because where this
/// journal's audio is transcribed has changed. It asks for the packs they need and wakes those
/// that can run. Best effort: starting the journal does the same.
pub fn ask_to_recheck_waiting_speech(journal_root: &Path) -> Result<(), String> {
    send_pack_demand_hint(journal_root, Map::new())
}

fn send_pack_demand_hint(journal_root: &Path, extra: Map<String, Value>) -> Result<(), String> {
    let envelope = CallosumEnvelope {
        tract: SPEECH_PACK_DEMAND_TRACT.to_owned(),
        event: SPEECH_PACK_DEMAND_EVENT.to_owned(),
        ts: None,
        extra,
    };
    let mut line = serde_json::to_string(&envelope).map_err(|error| error.to_string())?;
    line.push('\n');
    let sender = CallosumOneShotSender::new(
        journal_root.join("health").join("callosum.sock"),
        DEMAND_SIGNAL_CALLOSUM_TIMEOUT,
    );
    sender.send_line(&line).map_err(|error| error.to_string())
}

/// Derive the opaque host-local `installation_id` for the currently executing binary so Convey,
/// embedded desktop hosts, and spawned transcribe workers share one consistent `JournalScope`.
#[must_use]
pub fn derive_speech_pack_installation_id() -> String {
    derive_speech_pack_installation_id_for_executable_dir(&running_from(), None)
}

fn running_from() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Pure, testable `installation_id` derivation from an explicit executable directory and optional
/// [`OwnerBase`] override. Never emits raw filesystem paths.
#[must_use]
pub fn derive_speech_pack_installation_id_for_executable_dir(
    executable_dir: &Path,
    owner_base_override: Option<&OwnerBase>,
) -> String {
    installation_id_with(executable_dir, owner_base_override, |owner, root| {
        let binding = load_installation_binding(owner, root).ok()?;
        Some(binding.id.as_hex())
    })
}

/// The same `installation_id`, without waiting for a setup that is running. Setup holds the
/// installation's lock while it waits for children that ask about speech, so a question asked
/// with the lock would never be answered.
fn installation_id_without_waiting(
    executable_dir: &Path,
    owner_base_override: Option<&OwnerBase>,
) -> String {
    installation_id_with(executable_dir, owner_base_override, |owner, root| {
        let record = read_installation_journal_census(owner, root, false)
            .ok()?
            .root_record?;
        (record.lifecycle == LifecycleState::Adopted).then(|| record.id.as_hex())
    })
}

fn installation_id_with(
    executable_dir: &Path,
    owner_base_override: Option<&OwnerBase>,
    adopted_id: impl FnOnce(&OwnerBase, &RootToken) -> Option<String>,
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
            && let Some(id) = adopted_id(&owner, &root_token)
        {
            return id;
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
    disk_provider: Arc<dyn sp::DiskSpaceProvider>,
    runtime_probe: Option<Arc<NativeSpeechRuntimeProbe>>,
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
        // Pre-wake native runtime verification: if tampered or missing, fail closed WITHOUT
        // calling `wake_retry_notify.notify_one()` (preventing a zero-delay spin loop while
        // `has_pending_retry_or_wake()` drives Convey's bounded 5-60s exponential backoff).
        if let Some(probe) = self.runtime_probe.as_ref() {
            let Some(descriptor) = manager.catalog().family(&event.family_id) else {
                return Err("speech_runtime_unavailable".to_owned());
            };
            let gen_dir = manager
                .paths()
                .generations_root()
                .join(&event.generation_key);
            if probe
                .verify_runtime_for_family(descriptor, &gen_dir)
                .is_err()
            {
                return Err("speech_runtime_unavailable".to_owned());
            }
        }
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
            scope: self.scope.clone(),
            policy,
            corrupt_config: false,
            parakeet_installed: parakeet_installed_here(&self.journal_root, self.os, self.arch),
            disk_provider: Arc::clone(&self.disk_provider),
            runtime_probe: self.runtime_probe.clone(),
            component_jobs: None,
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
    scope: sp::JournalScope,
    policy: JournalSpeechPackPolicy,
    corrupt_config: bool,
    parakeet_installed: bool,
    disk_provider: Arc<dyn sp::DiskSpaceProvider>,
    runtime_probe: Option<Arc<NativeSpeechRuntimeProbe>>,
    component_jobs: Option<Arc<ComponentJobCoordinator>>,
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
        let raw = self.manager.probe(&to_2a_demand(demand), intent);
        finalize_host_snapshot(
            &self.manager,
            &self.scope,
            Some(self.disk_provider.as_ref()),
            self.runtime_probe.as_deref(),
            self.component_jobs.as_deref(),
            demand,
            &self.policy,
            convert_snapshot(raw, None),
        )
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

    fn parakeet_installed(&self) -> bool {
        self.parakeet_installed
    }

    fn parakeet_answers(&self, journal_root: &Path, os: &str, arch: &str) -> bool {
        parakeet_answers_here(journal_root, os, arch)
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
    /// Whether this journal came off a speech pack another one has replaced.
    pub left_superseded_pack: bool,
    /// Whether the speech program only replaced packs ran in was removed.
    pub removed_retired_program: bool,
    /// Why one of those two didn't finish. The next reconcile tries again.
    pub superseded_pack_error: Option<&'static str>,
    /// Whether the pack this journal's own language uses was asked for before any recording was.
    pub asked_for_journal_language: bool,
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
    metered_provider: Arc<dyn sp::NetworkMeteredProvider>,
    disk_provider: Arc<dyn sp::DiskSpaceProvider>,
    runtime_probe: Option<Arc<NativeSpeechRuntimeProbe>>,
    component_jobs: Arc<ComponentJobCoordinator>,
    wake_coordinator: Arc<SpeechWakeCoordinator>,
    wake_sink: Arc<dyn SpeechWakeSink>,
    wake_retry_notify: Arc<Notify>,
    worker_mode: bool,
    read_only: bool,
    /// Whether the last look into the journal's spoken language has to be done again.
    language_check_unfinished: AtomicBool,
    os: &'static str,
    arch: &'static str,
}

impl LiveHostSpeechPackService {
    /// Construct the long-lived Convey host service (read-write or `--read-only`), using
    /// account-scoped host paths, the compiled speech-pack catalog, `ProductionFetchAuthority`,
    /// and the fail-closed [`NativeSpeechRuntimeProbe::production`] (dark on `main`).
    pub fn production_host(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        read_only: bool,
    ) -> io::Result<Arc<Self>> {
        let paths = sp::SpeechPackPaths::for_current_account()?;
        let data_root = speech_component_data_root(&paths);
        let installation_id = derive_speech_pack_installation_id();
        let scope = sp::JournalScope::from_journal_path(installation_id, &journal_root)?;
        let pack_catalog = sp::SpeechPackCatalog::compiled()
            .map_err(|error| io::Error::other(error.to_string()))?;
        let runtime_probe = Arc::new(NativeSpeechRuntimeProbe::production(data_root));
        let mut config = sp::HostSpeechPackConfig::new(paths, scope, pack_catalog);
        config.fetch_authority = Arc::new(sp::ProductionFetchAuthority);
        config.fetch_transport = Arc::new(sp::ProductionFetchTransport);
        config.runtime_bytes = None;
        let wake_sink: Arc<dyn SpeechWakeSink> =
            Arc::new(CallosumSpeechWakeSink::for_journal_with_timeout(
                &journal_root,
                WAKE_BRIDGE_CALLOSUM_TIMEOUT,
            ));
        Ok(Self::with_config_and_runtime_probe(
            journal_root,
            catalog,
            HostedSpeechCapabilities::production_default(),
            Arc::new(SpeechWakeCoordinator::new()),
            wake_sink,
            config,
            Some(runtime_probe),
            read_only,
        ))
    }

    /// Construct the short-lived transcribe-worker handoff service.
    ///
    /// Its `ensure_demand` still fast-binds already-sealed local packs (zero network) and commits
    /// durable `pending_target_digest` claims, but never starts a transfer: this process may exit
    /// before one finishes. It emits `speech.pack_demand` so Convey starts the transfer instead.
    pub fn production_worker(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
    ) -> io::Result<Arc<Self>> {
        Self::short_lived(journal_root, catalog, derive_speech_pack_installation_id())
    }

    /// Like [`Self::production_worker`], for questions only. It never waits for a running setup.
    pub(super) fn production_reader(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
    ) -> io::Result<Arc<Self>> {
        let installation_id = installation_id_without_waiting(&running_from(), None);
        Self::short_lived(journal_root, catalog, installation_id)
    }

    fn short_lived(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        installation_id: String,
    ) -> io::Result<Arc<Self>> {
        let paths = sp::SpeechPackPaths::for_current_account()?;
        let data_root = speech_component_data_root(&paths);
        let scope = sp::JournalScope::from_journal_path(installation_id, &journal_root)?;
        let pack_catalog = sp::SpeechPackCatalog::compiled()
            .map_err(|error| io::Error::other(error.to_string()))?;
        let runtime_probe = Arc::new(NativeSpeechRuntimeProbe::production(data_root));
        let mut config = sp::HostSpeechPackConfig::new(paths, scope, pack_catalog);
        config.fetch_authority = Arc::new(sp::ProductionFetchAuthority);
        config.fetch_transport = Arc::new(sp::ProductionFetchTransport);
        config.runtime_bytes = None;
        let wake_sink: Arc<dyn SpeechWakeSink> =
            Arc::new(CallosumSpeechWakeSink::for_journal_with_timeout(
                &journal_root,
                WAKE_BRIDGE_CALLOSUM_TIMEOUT,
            ));
        Ok(Self::with_worker_config_and_runtime_probe(
            journal_root,
            catalog,
            HostedSpeechCapabilities::production_default(),
            Arc::new(SpeechWakeCoordinator::new()),
            wake_sink,
            config,
            Some(runtime_probe),
        ))
    }

    /// Construct a host service from explicit injected configuration and wake plumbing.
    pub fn with_config(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        hosted_caps: HostedSpeechCapabilities,
        wake_coordinator: Arc<SpeechWakeCoordinator>,
        wake_sink: Arc<dyn SpeechWakeSink>,
        config: sp::HostSpeechPackConfig,
        read_only: bool,
    ) -> Arc<Self> {
        Self::with_config_and_runtime_probe(
            journal_root,
            catalog,
            hosted_caps,
            wake_coordinator,
            wake_sink,
            config,
            None,
            read_only,
        )
    }

    /// Construct a host service with an optional sealed [`NativeSpeechRuntimeProbe`] wired
    /// pre-construction into both `HostSpeechPackManager` and all host snapshot/mutation gates.
    #[allow(clippy::too_many_arguments)]
    pub fn with_config_and_runtime_probe(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        hosted_caps: HostedSpeechCapabilities,
        wake_coordinator: Arc<SpeechWakeCoordinator>,
        wake_sink: Arc<dyn SpeechWakeSink>,
        mut config: sp::HostSpeechPackConfig,
        runtime_probe: Option<Arc<NativeSpeechRuntimeProbe>>,
        read_only: bool,
    ) -> Arc<Self> {
        let scope = config.scope.clone();
        let fetch_authority = Arc::clone(&config.fetch_authority);
        let metered_provider = Arc::clone(&config.metered_provider);
        let disk_provider = Arc::clone(&config.disk_provider);
        if let Some(probe) = runtime_probe.as_ref() {
            config.readiness_probe = Arc::clone(probe) as Arc<dyn sp::PackReadinessProbe>;
            // Keep 2A's static `runtime_bytes` unset so live transfer vs disk sizing reflects
            // actual verified-cached (`0 B`) / resumable-partial / cold-missing states.
            config.runtime_bytes = None;
        }
        let wake_retry_notify = Arc::new(Notify::new());
        let wake_bridge = Arc::new(SpeechPackWakeBridge {
            manager: Mutex::new(Weak::new()),
            journal_root: journal_root.clone(),
            scope: scope.clone(),
            catalog: catalog.clone(),
            hosted_caps: hosted_caps.clone(),
            disk_provider: Arc::clone(&disk_provider),
            runtime_probe: runtime_probe.clone(),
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
            metered_provider,
            disk_provider,
            runtime_probe,
            component_jobs: Arc::new(ComponentJobCoordinator::default()),
            wake_coordinator,
            wake_sink,
            wake_retry_notify,
            worker_mode: false,
            read_only,
            language_check_unfinished: AtomicBool::new(false),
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
        Self::with_worker_config_and_runtime_probe(
            journal_root,
            catalog,
            hosted_caps,
            wake_coordinator,
            wake_sink,
            config,
            None,
        )
    }

    /// Construct a worker-handoff service with an optional [`NativeSpeechRuntimeProbe`] wired
    /// pre-construction.
    pub fn with_worker_config_and_runtime_probe(
        journal_root: PathBuf,
        catalog: ReleaseCatalog,
        hosted_caps: HostedSpeechCapabilities,
        wake_coordinator: Arc<SpeechWakeCoordinator>,
        wake_sink: Arc<dyn SpeechWakeSink>,
        mut config: sp::HostSpeechPackConfig,
        runtime_probe: Option<Arc<NativeSpeechRuntimeProbe>>,
    ) -> Arc<Self> {
        let scope = config.scope.clone();
        let fetch_authority = Arc::clone(&config.fetch_authority);
        let metered_provider = Arc::clone(&config.metered_provider);
        let disk_provider = Arc::clone(&config.disk_provider);
        if let Some(probe) = runtime_probe.as_ref() {
            config.readiness_probe = Arc::clone(probe) as Arc<dyn sp::PackReadinessProbe>;
            config.runtime_bytes = None;
        }
        let wake_retry_notify = Arc::new(Notify::new());
        let manager = Arc::new(sp::HostSpeechPackManager::new(config));
        Arc::new(Self {
            journal_root,
            scope,
            catalog,
            hosted_caps,
            manager,
            fetch_authority,
            metered_provider,
            disk_provider,
            runtime_probe,
            component_jobs: Arc::new(ComponentJobCoordinator::default()),
            wake_coordinator,
            wake_sink,
            wake_retry_notify,
            worker_mode: true,
            read_only: false,
            language_check_unfinished: AtomicBool::new(false),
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

    /// Wake the recordings that wait for words and can have them now. Unlike
    /// [`reconcile_journal_speech_state`], this starts no download. `false` means the look did not
    /// finish, and what it missed is still waiting at the next one.
    pub fn wake_waiting_recordings(&self) -> bool {
        if self.read_only {
            return true;
        }
        let outcome = deliver_post_component_wake(
            &self.manager,
            &self.journal_root,
            &self.scope,
            &self.catalog,
            &self.hosted_caps,
            &self.disk_provider,
            self.runtime_probe.as_ref(),
            Some(&self.component_jobs),
            &self.wake_coordinator,
            self.wake_sink.as_ref(),
            self.os,
            self.arch,
        );
        matches!(outcome, PostComponentWakeOutcome::Delivered)
    }

    #[must_use]
    pub fn wake_retry_notify(&self) -> Arc<Notify> {
        Arc::clone(&self.wake_retry_notify)
    }

    #[must_use]
    pub fn runtime_probe(&self) -> Option<&Arc<NativeSpeechRuntimeProbe>> {
        self.runtime_probe.as_ref()
    }

    /// Wait for all in-process background component→model coordinator threads to exit.
    pub fn join_component_workers(&self) {
        self.component_jobs.join_all();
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
    /// So do a language check that couldn't finish and a recording that waits for Parakeet.
    #[must_use]
    pub fn has_pending_retry_or_wake(&self) -> bool {
        if self.read_only {
            return false;
        }
        if self.language_check_unfinished.load(Ordering::Acquire)
            || self.wake_coordinator.waits_for_parakeet()
        {
            return true;
        }
        let has_component_intent = {
            let store = read_component_intent_store_read_only(&self.manager.paths().state_root);
            let cache_root = &self.manager.paths().cache_root;
            store
                .journals
                .get(&scope_intent_key(&self.scope))
                .is_some_and(|j| {
                    !j.pending_cold_cancels.is_empty()
                        || j.families.values().any(|f| {
                            if f.cancelled {
                                return false;
                            }
                            let current_verified = self.runtime_probe.as_deref().is_some_and(|p| {
                                self.manager
                                    .catalog()
                                    .family(&f.family_id)
                                    .is_some_and(|desc| {
                                        p.inspect_component_status(desc, Some(cache_root))
                                            .runnable_root()
                                            .is_ok()
                                    })
                            });
                            if f.wake_pending {
                                return intent_matches_active_pin(f, self.runtime_probe.as_deref())
                                    || current_verified;
                            }
                            !f.completed
                                && matches!(
                                    f.terminal_state.as_deref(),
                                    None | Some("offline_retrying")
                                )
                                && intent_matches_active_pin(f, self.runtime_probe.as_deref())
                                && !current_verified
                        })
                })
        };
        if has_component_intent {
            return true;
        }
        if !self.manager.paths().state_file().exists() {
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
        self.component_jobs.cancel_all();
        let manager = Arc::clone(&self.manager);
        let component_jobs = Arc::clone(&self.component_jobs);
        let (tx, rx) = mpsc::sync_channel::<()>(1);
        let spawn_result = thread::Builder::new()
            .name("speech-pack-shutdown".to_owned())
            .spawn(move || {
                component_jobs.join_all();
                manager.shutdown_and_join();
                let _ = tx.send(());
            });
        match spawn_result {
            Ok(_) => rx.recv_timeout(timeout).is_ok(),
            Err(_) => {
                self.component_jobs.join_all();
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

    fn preflight_catalog_and_mint(
        &self,
        demand_2a: &sp::PackDemand,
    ) -> Result<sp::FamilyDescriptor, SpeechPackControlError> {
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
        // Verify fetch mintability BEFORE checking disk headroom or component state so
        // dark/withdrawn/unmintable packs return `UnsupportedLanguage` even on low-disk hosts.
        for member in &family.members {
            self.fetch_authority
                .mint_member(&family.unit, member)
                .map_err(|err| redact_speech_pack_error(&err))?;
        }
        Ok(family.clone())
    }

    fn model_disk_plan_for(
        &self,
        demand_2a: &sp::PackDemand,
        family: &sp::FamilyDescriptor,
    ) -> Result<(bool, sp::PackPlan), SpeechPackControlError> {
        let already_sealed = family.to_artifact_generation().ok().is_some_and(|inv| {
            let gen_dir = inv.directory(&self.manager.paths().generations_root());
            sp::disk::generation_structurally_complete_for_inventory(&inv, &gen_dir)
        });
        let plan = self
            .manager
            .plan(demand_2a)
            .map_err(|err| redact_speech_pack_error(&err))?;
        Ok((already_sealed, plan))
    }

    fn check_combined_disk_headroom(
        &self,
        data_root: &Path,
        model_already_sealed: bool,
        model_plan: &sp::PackPlan,
        helper_disk_required_bytes: u64,
    ) -> Result<u64, SpeechPackControlError> {
        let model_req = if model_already_sealed {
            0
        } else {
            model_plan.required_space_bytes
        };
        let cache_root = &self.manager.paths().cache_root;
        let same_vol = self
            .disk_provider
            .same_volume(data_root, cache_root)
            .unwrap_or(true);
        let combined = if same_vol {
            model_req.saturating_add(helper_disk_required_bytes)
        } else {
            model_req.max(helper_disk_required_bytes)
        };
        if same_vol {
            let free = model_plan
                .free_space_bytes
                .or_else(|| self.disk_provider.available_bytes(cache_root).ok())
                .or_else(|| self.disk_provider.available_bytes(data_root).ok());
            if let Some(free_bytes) = free
                && free_bytes < combined
            {
                return Err(SpeechPackControlError::LowDisk {
                    free_space_bytes: Some(free_bytes),
                    required_space_bytes: Some(combined),
                });
            }
        } else {
            if !model_already_sealed && !model_plan.has_enough_disk_space() {
                return Err(SpeechPackControlError::LowDisk {
                    free_space_bytes: model_plan.free_space_bytes,
                    required_space_bytes: Some(model_req),
                });
            }
            if helper_disk_required_bytes > 0
                && let Ok(free_comp) = self.disk_provider.available_bytes(data_root)
                && free_comp < helper_disk_required_bytes
            {
                return Err(SpeechPackControlError::LowDisk {
                    free_space_bytes: Some(free_comp),
                    required_space_bytes: Some(helper_disk_required_bytes),
                });
            }
        }
        Ok(model_req)
    }

    #[allow(clippy::too_many_arguments)]
    fn launch_component_then_model_job(
        &self,
        demand: &PackDemand,
        descriptor: &sp::FamilyDescriptor,
        probe: &Arc<NativeSpeechRuntimeProbe>,
        explicit_install: bool,
        allow_metered: bool,
        repair_corrupt: bool,
        claimant_id: Option<String>,
        archive_bytes: Option<u64>,
        resumable_bytes: u64,
        model_disk_required_bytes: u64,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        let (Some(pin), Some(data_root), Some(installer)) = (
            probe.pin_for_family(&demand.family_id).cloned(),
            probe.data_root().map(Path::to_path_buf),
            probe.installer().cloned(),
        ) else {
            return Err(SpeechPackControlError::Unavailable(
                "speech_runtime_installer_unavailable".to_owned(),
            ));
        };

        // Check if THIS journal already has an active uncancelled in-process component job for
        // this `(family_id, language_tag)` with matching repair posture (or upgrading auto -> explicit).
        if let Some(mut existing) = self
            .component_jobs
            .active_for_demand(&demand.family_id, &demand.language_tag)
            && !existing.cancel.load(Ordering::Acquire)
            && existing.repair_corrupt == repair_corrupt
        {
            if explicit_install && !existing.explicit_install {
                let scope_key = scope_intent_key(&self.scope);
                mutate_component_intent_store(&self.manager.paths().state_root, |st| {
                    if let Some(j) = st.journals.get_mut(&scope_key) {
                        j.pending_cold_cancels.remove(&demand.language_tag);
                        if let Some(ent) = j.get_mut_for(&demand.family_id, &demand.language_tag)
                            && ent.operation_id == existing.operation_id
                        {
                            ent.explicit_install = true;
                            ent.allow_metered |= allow_metered;
                        }
                    }
                })
                .map_err(|code| SpeechPackControlError::Unavailable(code.to_owned()))?;
                self.component_jobs.mark_explicit(
                    &demand.family_id,
                    &demand.language_tag,
                    &existing.operation_id,
                );
                existing.explicit_install = true;
            }
            let policy = self.read_policy_strict().unwrap_or_default();
            return Ok(self.build_active_component_snapshot(
                demand,
                descriptor,
                &policy,
                &existing,
                resumable_bytes,
                archive_bytes,
            ));
        }

        // Durably commit journal-bound operation_id + claim_epoch BEFORE spawning helper I/O.
        let scope_key = scope_intent_key(&self.scope);
        let journal_id = self.scope.journal_id.clone();
        let pin_manifest_sha256 = pin.manifest_sha256().to_owned();
        let intent_record = mutate_component_intent_store(&self.manager.paths().state_root, |st| {
            st.next_epoch = st.next_epoch.saturating_add(1).max(1);
            let epoch = st.next_epoch;
            let op_id = format_component_operation_id(&journal_id, epoch);
            let rec = DurableComponentIntent {
                language_tag: demand.language_tag.clone(),
                family_id: demand.family_id.clone(),
                profile_id: demand.profile_id.clone(),
                operation_id: op_id,
                operation_epoch: epoch,
                claim_epoch: epoch,
                explicit_install,
                allow_metered,
                repair_corrupt,
                cancelled: false,
                completed: false,
                manifest_sha256: Some(pin_manifest_sha256.clone()),
                wake_pending: false,
                terminal_state: None,
                terminal_reason: None,
            };
            let j = st.journals.entry(scope_key.clone()).or_default();
            if explicit_install {
                j.pending_cold_cancels.remove(&demand.language_tag);
            }
            j.insert_for(rec.clone());
            rec
        })
        .map_err(|code| SpeechPackControlError::Unavailable(code.to_owned()))?;

        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(Mutex::new(ComponentInstallProgress {
            phase: ComponentInstallPhase::Downloading,
            bytes_downloaded: resumable_bytes,
            archive_bytes,
            resumed_bytes: resumable_bytes,
        }));
        let active_job = ActiveComponentJob {
            operation_id: intent_record.operation_id.clone(),
            operation_epoch: intent_record.operation_epoch,
            claim_epoch: intent_record.claim_epoch,
            explicit_install,
            repair_corrupt,
            cancel: Arc::clone(&cancel),
            progress: Arc::clone(&progress),
        };
        if let Some(prev) = self.component_jobs.insert_active(
            demand.family_id.clone(),
            demand.language_tag.clone(),
            active_job.clone(),
        ) {
            // Supersede any prior in-process caller for THIS language on THIS journal immediately.
            prev.cancel.store(true, Ordering::Release);
        }

        let policy_for_snap = self.read_policy_strict().unwrap_or_default();
        let immediate_snap = self.build_active_component_snapshot(
            demand,
            descriptor,
            &policy_for_snap,
            &active_job,
            resumable_bytes,
            archive_bytes,
        );

        // Spawn non-blocking background coordinator thread holding ZERO L1-L5 locks during transfer!
        let bg_manager = Arc::clone(&self.manager);
        let bg_probe = Arc::clone(probe);
        let bg_jobs = Arc::clone(&self.component_jobs);
        let bg_journal_root = self.journal_root.clone();
        let bg_scope = self.scope.clone();
        let bg_demand = demand.clone();
        let bg_descriptor = descriptor.clone();
        let bg_state_root = self.manager.paths().state_root.clone();
        let bg_cache_root = self.manager.paths().cache_root.clone();
        let bg_metered =
            self.metered_provider.metered_state() == sp::MeteredConnectionState::Metered;
        let bg_op_id = intent_record.operation_id.clone();
        let bg_claim_epoch = intent_record.claim_epoch;
        let bg_progress = Arc::clone(&progress);
        let bg_cancel = Arc::clone(&cancel);
        let bg_wake_coordinator = Arc::clone(&self.wake_coordinator);
        let bg_wake_sink = Arc::clone(&self.wake_sink);
        let bg_wake_retry_notify = Arc::clone(&self.wake_retry_notify);
        let bg_catalog = self.catalog.clone();
        let bg_hosted_caps = self.hosted_caps.clone();
        let bg_disk_provider = Arc::clone(&self.disk_provider);
        let bg_os = self.os;
        let bg_arch = self.arch;
        let bg_claimant = claimant_id.unwrap_or_else(|| {
            format!(
                "component:{}:{}",
                bg_scope.journal_id, bg_demand.language_tag
            )
        });

        let handle = thread::Builder::new()
            .name(format!("speech-comp-{}", bg_demand.language_tag))
            .spawn(move || {
                let on_progress: Arc<dyn Fn(ComponentInstallProgress) + Send + Sync> =
                    Arc::new(move |ev| {
                        *bg_progress.lock().expect("lock component progress") = ev;
                    });
                let outcome = installer.ensure_installed(ComponentInstallRequest {
                    pin,
                    data_root,
                    cache_root: bg_cache_root.clone(),
                    is_metered: bg_metered,
                    allow_metered,
                    repair_corrupt,
                    additional_same_volume_disk_bytes: model_disk_required_bytes,
                    cancel: Arc::clone(&bg_cancel),
                    on_progress: Some(on_progress),
                });

                let _ =
                    bg_jobs.remove_if_op(&bg_demand.family_id, &bg_demand.language_tag, &bg_op_id);
                let bg_scope_key = scope_intent_key(&bg_scope);

                match outcome {
                    ComponentInstallOutcome::Installed { .. } => {
                        // Mandatory pre-660MB-model recheck (`L1 -> L2` acquired briefly ONLY
                        // AFTER helper transfer finishes, never during transfer, so any in-flight
                        // Step-3 config write, Step-4 rollback, or Settings cancel has settled):
                        // verify NOT cancelled, NOT restoring, NO journal switch, exact matching
                        // durable `(operation_id, claim_epoch, !cancelled)`, strict portable policy
                        // allows proceeding, AND verified component on disk — proving a cancelled,
                        // superseded, or switched operation can NEVER start the 660 MB transfer!
                        if bg_cancel.load(Ordering::Acquire)
                            || whole_journal_restore_blocks(&bg_journal_root)
                        {
                            return;
                        }
                        let Ok(target_use) = begin_target_use(&bg_journal_root) else {
                            return;
                        };
                        let root = target_use.root();
                        let Ok(policy_lock) =
                            hold_speech_pack_policy_lock_bound(&root, LockOptions::default())
                        else {
                            return;
                        };
                        if bg_cancel.load(Ordering::Acquire)
                            || root.revalidate_canonical_binding().is_err()
                            || journal_binding_id_for(&bg_journal_root) != bg_scope.journal_id
                        {
                            return;
                        }
                        let durable = read_component_intent_store_read_only(&bg_state_root);
                        let current_intent = durable
                            .journals
                            .get(&bg_scope_key)
                            .and_then(|j| j.get_for(&bg_demand.family_id, &bg_demand.language_tag))
                            .cloned();
                        let Some(cur) = current_intent else {
                            return;
                        };
                        if cur.operation_id != bg_op_id
                            || cur.claim_epoch != bg_claim_epoch
                            || cur.cancelled
                            || cur.completed
                        {
                            return;
                        }
                        let Ok(cfg_read) = read_journal_config_bound(root.as_ref()) else {
                            return;
                        };
                        let policy = match cfg_read.config.as_ref() {
                            Some(map) => match read_journal_speech_pack_policy_strict(map) {
                                Ok(p) => p,
                                Err(_) => return,
                            },
                            None => JournalSpeechPackPolicy::default(),
                        };
                        if policy.is_suppressed(&bg_demand.language_tag)
                            || (!cur.explicit_install && !policy.auto_download)
                        {
                            return;
                        }
                        if bg_probe
                            .verify_component_for_descriptor(&bg_descriptor, Some(&bg_cache_root))
                            .is_err()
                        {
                            let _ = mutate_component_intent_store(&bg_state_root, |st| {
                                if let Some(ent) =
                                    st.journals.get_mut(&bg_scope_key).and_then(|j| {
                                        j.get_mut_for(&bg_demand.family_id, &bg_demand.language_tag)
                                    })
                                    && ent.operation_id == bg_op_id
                                {
                                    ent.terminal_state = Some("failed_runtime".to_owned());
                                    ent.terminal_reason =
                                        Some("speech_runtime_component_invalid".to_owned());
                                }
                            });
                            return;
                        }
                        let demand_2a = to_2a_demand(&bg_demand);
                        let intent_2a = sp::JournalSpeechIntent {
                            auto_download: policy.auto_download,
                            opted_out: false,
                        };
                        let was_already_ready = !cur.explicit_install
                            && bg_manager.probe(&demand_2a, intent_2a).state
                                == sp::HostPackReadinessState::Ready;
                        // Mark component phase completed atomically ONLY if still current.
                        // If the model generation was already active in 2A before this automatic
                        // helper upgrade, mark `wake_pending = true` so transient wake faults
                        // remain retryable across coordinator backoff ticks.
                        let still_owned = mutate_component_intent_store(&bg_state_root, |st| {
                            if let Some(ent) = st.journals.get_mut(&bg_scope_key).and_then(|j| {
                                j.get_mut_for(&bg_demand.family_id, &bg_demand.language_tag)
                            }) && ent.operation_id == bg_op_id
                                && ent.claim_epoch == bg_claim_epoch
                                && !ent.cancelled
                            {
                                ent.completed = true;
                                if was_already_ready {
                                    ent.wake_pending = true;
                                }
                                true
                            } else {
                                false
                            }
                        })
                        .unwrap_or(false);
                        drop(policy_lock);
                        drop(target_use);
                        if !still_owned || bg_cancel.load(Ordering::Acquire) {
                            return;
                        }
                        if cur.explicit_install {
                            let metered = if cur.allow_metered {
                                sp::MeteredOverride::AllowOnce
                            } else {
                                sp::MeteredOverride::DeferOnMetered
                            };
                            let _ = bg_manager.start_install(&demand_2a, metered);
                        } else {
                            let after =
                                bg_manager.ensure_demand(&demand_2a, intent_2a, &bg_claimant);
                            if was_already_ready {
                                let outcome = if after.state == sp::HostPackReadinessState::Ready {
                                    deliver_post_component_wake(
                                        &bg_manager,
                                        &bg_journal_root,
                                        &bg_scope,
                                        &bg_catalog,
                                        &bg_hosted_caps,
                                        &bg_disk_provider,
                                        Some(&bg_probe),
                                        None,
                                        &bg_wake_coordinator,
                                        bg_wake_sink.as_ref(),
                                        bg_os,
                                        bg_arch,
                                    )
                                } else {
                                    PostComponentWakeOutcome::PermanentStop
                                };
                                match outcome {
                                    PostComponentWakeOutcome::Delivered
                                    | PostComponentWakeOutcome::PermanentStop => {
                                        let _ =
                                            mutate_component_intent_store(&bg_state_root, |st| {
                                                if let Some(ent) = st
                                                    .journals
                                                    .get_mut(&bg_scope_key)
                                                    .and_then(|j| {
                                                        j.get_mut_for(
                                                            &bg_demand.family_id,
                                                            &bg_demand.language_tag,
                                                        )
                                                    })
                                                    && ent.operation_id == bg_op_id
                                                {
                                                    ent.wake_pending = false;
                                                }
                                            });
                                    }
                                    PostComponentWakeOutcome::TransientRetry => {
                                        bg_wake_retry_notify.notify_one();
                                    }
                                }
                            }
                        }
                    }
                    ComponentInstallOutcome::Cancelled => {
                        let _ = mutate_component_intent_store(&bg_state_root, |st| {
                            if let Some(ent) = st.journals.get_mut(&bg_scope_key).and_then(|j| {
                                j.get_mut_for(&bg_demand.family_id, &bg_demand.language_tag)
                            }) && ent.operation_id == bg_op_id
                            {
                                ent.cancelled = true;
                            }
                        });
                    }
                    other => {
                        let (t_state, t_reason) = match other {
                            ComponentInstallOutcome::MeteredBlocked => {
                                ("metered_hold", "metered_connection")
                            }
                            ComponentInstallOutcome::LowDisk { .. } => {
                                ("low_disk", "insufficient_disk_space")
                            }
                            ComponentInstallOutcome::Offline(code) => ("offline_retrying", code),
                            ComponentInstallOutcome::Busy => {
                                ("failed_runtime", "speech_runtime_busy")
                            }
                            ComponentInstallOutcome::Failed(code) => ("failed_runtime", code),
                            ComponentInstallOutcome::Installed { .. }
                            | ComponentInstallOutcome::Cancelled => unreachable!(),
                        };
                        let _ = mutate_component_intent_store(&bg_state_root, |st| {
                            if let Some(ent) = st.journals.get_mut(&bg_scope_key).and_then(|j| {
                                j.get_mut_for(&bg_demand.family_id, &bg_demand.language_tag)
                            }) && ent.operation_id == bg_op_id
                                && !ent.cancelled
                            {
                                ent.terminal_state = Some(t_state.to_owned());
                                ent.terminal_reason = Some(t_reason.to_owned());
                            }
                        });
                    }
                }
            })
            .map_err(|_| {
                SpeechPackControlError::Unavailable("component_worker_spawn_failed".to_owned())
            })?;
        self.component_jobs.push_thread(handle);
        Ok(immediate_snap)
    }

    fn build_active_component_snapshot(
        &self,
        demand: &PackDemand,
        descriptor: &sp::FamilyDescriptor,
        policy: &JournalSpeechPackPolicy,
        job: &ActiveComponentJob,
        resumable_bytes: u64,
        archive_bytes: Option<u64>,
    ) -> HostPackSnapshot {
        let intent = sp::JournalSpeechIntent {
            auto_download: policy.auto_download,
            opted_out: false,
        };
        let mut snap = convert_snapshot(
            self.manager.probe(&to_2a_demand(demand), intent),
            Some(job.claim_epoch),
        );
        let prog = *job.progress.lock().expect("lock component progress");
        let model_total = descriptor.total_member_bytes();
        let arch = prog.archive_bytes.or(archive_bytes);
        let state = match prog.phase {
            ComponentInstallPhase::Downloading => HostPackReadinessState::Downloading,
            ComponentInstallPhase::VerifyingArchive
            | ComponentInstallPhase::Extracting
            | ComponentInstallPhase::VerifyingInstalled
            | ComponentInstallPhase::Publishing => HostPackReadinessState::Verifying,
        };
        snap.state = state;
        snap.usable_generation = None;
        snap.predecessor_usable = false;
        snap.rollback_available = false;
        snap.update_status = PackUpdateStatus::None;
        snap.upgrade_error_code = None;
        snap.operation_id = Some(job.operation_id.clone());
        snap.operation_epoch = job.operation_epoch;
        snap.claim_epoch = Some(job.claim_epoch);
        snap.reason_code = None;
        let model_already_sealed = is_descriptor_sealed_locally(&self.manager, descriptor);
        if let Some(a) = arch {
            if model_already_sealed {
                let helper_resumed = resumable_bytes.min(a);
                let helper_rem = a.saturating_sub(prog.bytes_downloaded.max(helper_resumed));
                snap.transfer.runtime_bytes = Some(a);
                snap.transfer.resumable_bytes = helper_resumed;
                snap.transfer.bytes_received = Some(prog.bytes_downloaded);
                snap.transfer.bytes_total = Some(a);
                snap.transfer.incremental_bytes = Some(helper_rem);
                snap.transfer.total_bytes_complete = true;
            } else {
                let model_rem = model_total.saturating_sub(snap.transfer.resumable_bytes);
                let helper_rem = a.saturating_sub(prog.bytes_downloaded.max(resumable_bytes));
                snap.transfer.runtime_bytes = Some(a);
                snap.transfer.bytes_received = Some(prog.bytes_downloaded);
                snap.transfer.bytes_total = Some(model_total.saturating_add(a));
                snap.transfer.incremental_bytes = Some(model_rem.saturating_add(helper_rem));
                snap.transfer.total_bytes_complete = true;
            }
            snap.transfer = snap.transfer.clone().normalized();
        }
        snap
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
        let family = self.preflight_catalog_and_mint(&demand_2a)?;
        let (already_sealed, model_plan) = self.model_disk_plan_for(&demand_2a, &family)?;

        if let Some(probe) = self.runtime_probe.as_ref() {
            let cache_root = &self.manager.paths().cache_root;
            match probe.inspect_component_status(&family, Some(cache_root)) {
                SpeechComponentStatus::Verified(_) | SpeechComponentStatus::Bundled(_) => {
                    // A helper already here contributes 0 B network and 0 B extra disk!
                    if !already_sealed && !model_plan.has_enough_disk_space() {
                        return Err(SpeechPackControlError::LowDisk {
                            free_space_bytes: model_plan.free_space_bytes,
                            required_space_bytes: Some(model_plan.required_space_bytes),
                        });
                    }
                }
                SpeechComponentStatus::EligibleMissing {
                    archive_bytes,
                    resumable_bytes,
                    disk_required_bytes,
                } => {
                    if probe.installer().is_none() {
                        return Err(SpeechPackControlError::Unavailable(
                            "speech_runtime_installer_unavailable".to_owned(),
                        ));
                    }
                    if !allow_metered
                        && self.metered_provider.metered_state()
                            == sp::MeteredConnectionState::Metered
                    {
                        return Err(SpeechPackControlError::MeteredHold);
                    }
                    let data_root = probe.data_root().ok_or_else(|| {
                        SpeechPackControlError::Unavailable("speech_runtime_not_pinned".to_owned())
                    })?;
                    let model_req = self.check_combined_disk_headroom(
                        data_root,
                        already_sealed,
                        &model_plan,
                        disk_required_bytes,
                    )?;
                    return self.launch_component_then_model_job(
                        demand,
                        &family,
                        probe,
                        true,
                        allow_metered,
                        false,
                        None,
                        archive_bytes,
                        resumable_bytes,
                        model_req,
                    );
                }
                SpeechComponentStatus::IntegrityFailed { code, repairable } => {
                    if !repairable || probe.installer().is_none() {
                        return Err(SpeechPackControlError::Unavailable(code.to_owned()));
                    }
                    let pin = probe
                        .pin_for_family(&demand.family_id)
                        .ok_or_else(|| SpeechPackControlError::Unavailable(code.to_owned()))?;
                    let data_root = probe
                        .data_root()
                        .ok_or_else(|| SpeechPackControlError::Unavailable(code.to_owned()))?;
                    let plan = probe
                        .installer()
                        .expect("checked above")
                        .inspect_missing(pin, data_root);
                    if !allow_metered
                        && self.metered_provider.metered_state()
                            == sp::MeteredConnectionState::Metered
                    {
                        return Err(SpeechPackControlError::MeteredHold);
                    }
                    let model_req = self.check_combined_disk_headroom(
                        data_root,
                        already_sealed,
                        &model_plan,
                        plan.disk_required_bytes,
                    )?;
                    return self.launch_component_then_model_job(
                        demand,
                        &family,
                        probe,
                        true,
                        allow_metered,
                        true,
                        None,
                        pin.runtime_transfer_bytes(),
                        plan.resumable_bytes,
                        model_req,
                    );
                }
                SpeechComponentStatus::Unpinned(code) => {
                    return Err(SpeechPackControlError::Unavailable(code.to_owned()));
                }
            }
        } else if !already_sealed && !model_plan.has_enough_disk_space() {
            return Err(SpeechPackControlError::LowDisk {
                free_space_bytes: model_plan.free_space_bytes,
                required_space_bytes: Some(model_plan.required_space_bytes),
            });
        }

        let metered = if allow_metered {
            sp::MeteredOverride::AllowOnce
        } else {
            sp::MeteredOverride::DeferOnMetered
        };
        let (snap, admitted_claim_epoch) = self
            .manager
            .start_install_with_claim_epoch(&demand_2a, metered)
            .map_err(|err| redact_speech_pack_error(&err))?;
        let policy = self.read_policy_strict().unwrap_or_default();
        Ok(finalize_host_snapshot(
            &self.manager,
            &self.scope,
            Some(self.disk_provider.as_ref()),
            self.runtime_probe.as_deref(),
            Some(&self.component_jobs),
            demand,
            &policy,
            convert_snapshot(snap, Some(admitted_claim_epoch)),
        ))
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
        Self::for_loopback_test_with_runtime_probe(
            journal_root,
            cache_root,
            state_root,
            installation_id,
            catalog,
            pack_catalog_toml,
            base_url,
            allow_mint,
            use_dark_runtime_probe,
            None,
            free_space_bytes,
            metered_state,
            worker_mode,
            read_only,
            wake_coordinator,
            wake_sink,
        )
    }

    /// Loopback test builder accepting an optional [`NativeSpeechRuntimeProbe`] (with or without
    /// a [`HostSpeechComponentInstaller`]) so downstream crates do not need a direct
    /// `solstone-core-speech-wire` dependency.
    #[cfg(feature = "runtime-fetch-test")]
    #[allow(clippy::too_many_arguments)]
    pub fn for_loopback_test_with_runtime_probe(
        journal_root: PathBuf,
        cache_root: PathBuf,
        state_root: PathBuf,
        installation_id: impl Into<String>,
        catalog: ReleaseCatalog,
        pack_catalog_toml: &str,
        base_url: impl Into<String>,
        allow_mint: bool,
        use_dark_runtime_probe: bool,
        runtime_probe: Option<Arc<NativeSpeechRuntimeProbe>>,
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
        if runtime_probe.is_none() {
            config.readiness_probe = if use_dark_runtime_probe {
                Arc::new(DarkRuntimeReadinessProbe)
            } else {
                Arc::new(sp::StructuralNoticeProbe)
            };
        }
        config.metered_provider = Arc::new(sp::StaticMeteredProvider(match metered_state {
            MeteredConnectionState::Unmetered => sp::MeteredConnectionState::Unmetered,
            MeteredConnectionState::Metered => sp::MeteredConnectionState::Metered,
            MeteredConnectionState::Unknown => sp::MeteredConnectionState::Unknown,
        }));
        if let Some(free) = free_space_bytes {
            config.disk_provider = Arc::new(StaticTestDiskProvider { available: free });
        }
        if worker_mode {
            Self::with_worker_config_and_runtime_probe(
                journal_root,
                catalog,
                HostedSpeechCapabilities::production_default(),
                wake_coordinator,
                wake_sink,
                config,
                runtime_probe,
            )
        } else {
            Self::with_config_and_runtime_probe(
                journal_root,
                catalog,
                HostedSpeechCapabilities::production_default(),
                wake_coordinator,
                wake_sink,
                config,
                runtime_probe,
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
    fn parakeet_installed(&self) -> bool {
        parakeet_installed_here(&self.journal_root, self.os, self.arch)
    }

    fn parakeet_answers(&self, journal_root: &Path, os: &str, arch: &str) -> bool {
        parakeet_answers_here(journal_root, os, arch)
    }

    fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
        let policy = match self.read_policy_strict() {
            Ok(policy) => policy,
            Err(_) => return corrupt_config_snapshot(),
        };
        let intent = sp::JournalSpeechIntent {
            auto_download: policy.auto_download,
            opted_out: policy.is_suppressed(&demand.language_tag),
        };
        let raw = self.manager.probe(&to_2a_demand(demand), intent);
        finalize_host_snapshot(
            &self.manager,
            &self.scope,
            Some(self.disk_provider.as_ref()),
            self.runtime_probe.as_deref(),
            Some(&self.component_jobs),
            demand,
            &policy,
            convert_snapshot(raw, None),
        )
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

        // Pre-mutation native runtime check for admitted/mintable uninstalled auto-download packs
        // AND for already-sealed model packs whose newly pinned helper generation is EligibleMissing
        // (clean/dark/unmintable/manual/suppressed paths perform zero component mutations!).
        if policy.auto_download && !policy.is_suppressed(&demand.language_tag) {
            let ro_2a = self.manager.probe(&demand_2a, intent);
            let eligible_for_component_gate = (ro_2a.usable_generation.is_none()
                && matches!(
                    ro_2a.state,
                    sp::HostPackReadinessState::NotInstalledAuto
                        | sp::HostPackReadinessState::OfflineRetrying
                ))
                || (ro_2a.usable_generation.is_some()
                    && ro_2a.state == sp::HostPackReadinessState::Ready);
            if eligible_for_component_gate
                && let Ok(family) = self.preflight_catalog_and_mint(&demand_2a)
                && let Some(probe) = self.runtime_probe.as_ref()
            {
                let cache_root = &self.manager.paths().cache_root;
                match probe.inspect_component_status(&family, Some(cache_root)) {
                    SpeechComponentStatus::Verified(_) | SpeechComponentStatus::Bundled(_) => {}
                    SpeechComponentStatus::EligibleMissing {
                        archive_bytes,
                        resumable_bytes,
                        disk_required_bytes,
                    } => {
                        if probe.installer().is_none() {
                            let out = failed_runtime_snapshot(
                                convert_snapshot(ro_2a, None),
                                "speech_runtime_missing",
                            );
                            drop(policy_lock);
                            drop(target_use);
                            return out;
                        }
                        if self.worker_mode && ro_2a.usable_generation.is_none() {
                            // Short-lived transcribe workers NEVER download or extract the helper!
                            // Fall through to 2A's `claim_demand` to commit durable pending
                            // demand and emit `speech.pack_demand` to the host coordinator.
                        } else {
                            let metered = self.metered_provider.metered_state();
                            if metered == sp::MeteredConnectionState::Metered {
                                let mut out = finalize_host_snapshot(
                                    &self.manager,
                                    &self.scope,
                                    Some(self.disk_provider.as_ref()),
                                    self.runtime_probe.as_deref(),
                                    Some(&self.component_jobs),
                                    demand,
                                    &policy,
                                    convert_snapshot(ro_2a, None),
                                );
                                out.state = HostPackReadinessState::MeteredHold;
                                out.reason_code = Some("metered_connection".to_owned());
                                drop(policy_lock);
                                drop(target_use);
                                return out;
                            }
                            let Ok((already_sealed, model_plan)) =
                                self.model_disk_plan_for(&demand_2a, &family)
                            else {
                                drop(policy_lock);
                                drop(target_use);
                                return self.probe(demand);
                            };
                            let Some(data_root) = probe.data_root() else {
                                drop(policy_lock);
                                drop(target_use);
                                return failed_runtime_snapshot(
                                    convert_snapshot(ro_2a, None),
                                    "speech_runtime_not_pinned",
                                );
                            };
                            match self.check_combined_disk_headroom(
                                data_root,
                                already_sealed,
                                &model_plan,
                                disk_required_bytes,
                            ) {
                                Ok(model_req) => {
                                    // Drop L2 and L1 BEFORE emitting bus demand or launching helper thread.
                                    drop(policy_lock);
                                    drop(target_use);
                                    if self.worker_mode {
                                        let _ = emit_speech_pack_demand(&self.journal_root, demand);
                                        return finalize_host_snapshot(
                                            &self.manager,
                                            &self.scope,
                                            Some(self.disk_provider.as_ref()),
                                            self.runtime_probe.as_deref(),
                                            Some(&self.component_jobs),
                                            demand,
                                            &policy,
                                            convert_snapshot(ro_2a, None),
                                        );
                                    }
                                    return match self.launch_component_then_model_job(
                                        demand,
                                        &family,
                                        probe,
                                        false,
                                        false,
                                        false,
                                        Some(claimant_id.to_owned()),
                                        archive_bytes,
                                        resumable_bytes,
                                        model_req,
                                    ) {
                                        Ok(snap) => snap,
                                        Err(SpeechPackControlError::Unavailable(code)) => {
                                            failed_runtime_snapshot(
                                                convert_snapshot(ro_2a, None),
                                                &code,
                                            )
                                        }
                                        Err(_) => self.probe(demand),
                                    };
                                }
                                Err(SpeechPackControlError::LowDisk {
                                    free_space_bytes,
                                    required_space_bytes,
                                }) => {
                                    let mut out = finalize_host_snapshot(
                                        &self.manager,
                                        &self.scope,
                                        Some(self.disk_provider.as_ref()),
                                        self.runtime_probe.as_deref(),
                                        Some(&self.component_jobs),
                                        demand,
                                        &policy,
                                        convert_snapshot(ro_2a, None),
                                    );
                                    out.state = HostPackReadinessState::LowDisk;
                                    out.transfer.free_space_bytes = free_space_bytes;
                                    out.transfer.required_space_bytes = required_space_bytes;
                                    out.reason_code = Some("insufficient_disk_space".to_owned());
                                    drop(policy_lock);
                                    drop(target_use);
                                    return out;
                                }
                                Err(_) => {
                                    drop(policy_lock);
                                    drop(target_use);
                                    return self.probe(demand);
                                }
                            }
                        }
                    }
                    SpeechComponentStatus::IntegrityFailed { code, .. }
                    | SpeechComponentStatus::Unpinned(code) => {
                        // Fail closed in BOTH host and worker_mode: never silently repair corrupt
                        // runtime bytes in the background, commit phantom claims, or emit demand.
                        let mut out = finalize_host_snapshot(
                            &self.manager,
                            &self.scope,
                            Some(self.disk_provider.as_ref()),
                            self.runtime_probe.as_deref(),
                            Some(&self.component_jobs),
                            demand,
                            &policy,
                            convert_snapshot(ro_2a, None),
                        );
                        out = failed_runtime_snapshot(out, code);
                        drop(policy_lock);
                        drop(target_use);
                        return out;
                    }
                }
            }
        }

        let snap = if self.worker_mode {
            self.manager.claim_demand(&demand_2a, intent, claimant_id)
        } else {
            self.manager.ensure_demand(&demand_2a, intent, claimant_id)
        };

        let should_signal_convey = self.worker_mode
            && snap.usable_generation.is_none()
            && self.has_pending_target_for_language(&demand.language_tag);

        drop(policy_lock);
        drop(target_use);

        if should_signal_convey {
            let _ = emit_speech_pack_demand(&self.journal_root, demand);
        }
        finalize_host_snapshot(
            &self.manager,
            &self.scope,
            Some(self.disk_provider.as_ref()),
            self.runtime_probe.as_deref(),
            Some(&self.component_jobs),
            demand,
            &policy,
            convert_snapshot(snap, None),
        )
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
        match self.pending_cold_cancel_receipts(&self.scope.journal_id) {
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
        let policy = match self.read_policy_strict() {
            Ok(policy) => policy,
            Err(_) => return Err(corrupt_config_snapshot()),
        };
        let intent = sp::JournalSpeechIntent {
            auto_download: policy.auto_download,
            opted_out: policy.is_suppressed(&demand.language_tag),
        };
        match self
            .manager
            .acquire_generation_lease(&to_2a_demand(demand), intent)
        {
            Ok(lease) => {
                let (generation_2a, guard) = lease.into_parts();
                let mut installed = convert_generation(generation_2a);
                let Some(gen_dir) = installed.host_bundle_path.as_deref() else {
                    drop(guard);
                    return Err(failed_integrity_snapshot(
                        self.probe(demand),
                        "speech_pack_bundle_path_missing",
                    ));
                };
                // Resolve leased `(revision, verified_members)` TOCTOU-free while `guard` pins
                // `gen_dir` with a shared OS lock.
                let Some((revision, verified_members)) = resolve_leased_generation_metadata(
                    &self.manager,
                    &self.scope,
                    &demand.family_id,
                    &installed.generation_id,
                    gen_dir,
                ) else {
                    drop(guard);
                    return Err(failed_integrity_snapshot(
                        self.probe(demand),
                        "speech_pack_generation_metadata_invalid",
                    ));
                };
                installed.revision = Some(revision);
                installed.verified_members = verified_members;

                // Post-install native runtime verification BEFORE handing out the lease.
                if let Some(probe) = self.runtime_probe.as_ref() {
                    let Some(descriptor) = self.manager.catalog().family(&demand.family_id) else {
                        drop(guard);
                        return Err(failed_runtime_snapshot(
                            self.probe(demand),
                            "speech_runtime_unknown_family",
                        ));
                    };
                    if let Err(err) = probe.verify_runtime_for_family(descriptor, gen_dir) {
                        drop(guard);
                        let base = self.probe(demand);
                        return match err {
                            SpeechRuntimeVerifyError::RuntimeInvalid(code) => {
                                if code == "speech_runtime_missing" && probe.installer().is_some() {
                                    Err(base)
                                } else {
                                    Err(failed_runtime_snapshot(base, code))
                                }
                            }
                            SpeechRuntimeVerifyError::GenerationMissingOrInvalid(code) => {
                                Err(failed_integrity_snapshot(base, code))
                            }
                        };
                    }
                }
                Ok(GenerationLease::new(installed, guard))
            }
            Err(snap) => Err(finalize_host_snapshot(
                &self.manager,
                &self.scope,
                Some(self.disk_provider.as_ref()),
                self.runtime_probe.as_deref(),
                Some(&self.component_jobs),
                demand,
                &policy,
                convert_snapshot(snap, None),
            )),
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
        if is_component_operation_id(expected_operation_id) {
            let scope_key = scope_intent_key(&self.scope);
            let cancel_res =
                mutate_component_intent_store(&self.manager.paths().state_root, |st| {
                    let Some(j) = st.journals.get_mut(&scope_key) else {
                        return Err(SpeechPackControlError::StaleOperation);
                    };
                    let Some(ent) = j.get_mut_for(&demand.family_id, &demand.language_tag) else {
                        return Err(SpeechPackControlError::StaleOperation);
                    };
                    if ent.language_tag != demand.language_tag
                        || ent.operation_id != expected_operation_id
                        || ent.completed
                    {
                        return Err(SpeechPackControlError::StaleOperation);
                    }
                    if ent.cancelled {
                        return Ok((true, ent.operation_epoch));
                    }
                    ent.cancelled = true;
                    let op_id = ent.operation_id.clone();
                    let op_epoch = ent.operation_epoch;
                    j.pending_cold_cancels.insert(
                        demand.language_tag.clone(),
                        PendingComponentCancelReceipt {
                            language_tag: demand.language_tag.clone(),
                            operation_id: op_id,
                            operation_epoch: op_epoch,
                        },
                    );
                    Ok((false, op_epoch))
                })
                .map_err(|code| SpeechPackControlError::Unavailable(code.to_owned()))?;
            let (idempotent_replay, op_epoch) = cancel_res?;
            let _ = self.component_jobs.cancel_matching(
                &demand.family_id,
                &demand.language_tag,
                expected_operation_id,
            );
            let mut post_policy = self.read_policy_strict().unwrap_or_default();
            post_policy.suppress(&demand.language_tag);
            let post_intent = sp::JournalSpeechIntent {
                auto_download: post_policy.auto_download,
                opted_out: true,
            };
            let snapshot = finalize_host_snapshot(
                &self.manager,
                &self.scope,
                Some(self.disk_provider.as_ref()),
                self.runtime_probe.as_deref(),
                Some(&self.component_jobs),
                demand,
                &post_policy,
                convert_snapshot(self.manager.probe(&demand_2a, post_intent), None),
            );
            return Ok(SpeechPackCancelResult {
                snapshot,
                cancelled_update_only: false,
                idempotent_replay,
                operation_epoch: Some(op_epoch),
            });
        }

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

        let mut post_policy = self.read_policy_strict().unwrap_or_default();
        if !cancelled_update_only {
            post_policy.suppress(&demand.language_tag);
        }
        let post_intent = sp::JournalSpeechIntent {
            auto_download: post_policy.auto_download,
            opted_out: !cancelled_update_only,
        };
        let snapshot = finalize_host_snapshot(
            &self.manager,
            &self.scope,
            Some(self.disk_provider.as_ref()),
            self.runtime_probe.as_deref(),
            Some(&self.component_jobs),
            demand,
            &post_policy,
            convert_snapshot(self.manager.probe(&demand_2a, post_intent), None),
        );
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
        // Cancel any active or pending component install for this `(family_id, language_tag)` on THIS journal.
        if let Some(active) = self
            .component_jobs
            .active_for_demand(&demand.family_id, &demand.language_tag)
        {
            let _ = self.component_jobs.cancel_matching(
                &demand.family_id,
                &demand.language_tag,
                &active.operation_id,
            );
        }
        let scope_key = scope_intent_key(&self.scope);
        if component_intents_path(&self.manager.paths().state_root).exists() {
            let _ = mutate_component_intent_store(&self.manager.paths().state_root, |st| {
                if let Some(j) = st.journals.get_mut(&scope_key) {
                    if let Some(ent) = j.get_mut_for(&demand.family_id, &demand.language_tag) {
                        ent.cancelled = true;
                    }
                    j.pending_cold_cancels.remove(&demand.language_tag);
                }
            });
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
        let policy = self
            .read_policy_strict()
            .map_err(|code| SpeechPackControlError::Unavailable(code.to_owned()))?;
        let intent = sp::JournalSpeechIntent {
            auto_download: policy.auto_download,
            opted_out: policy.is_suppressed(&demand.language_tag),
        };
        let demand_2a = to_2a_demand(demand);
        if intent.opted_out {
            return Err(SpeechPackControlError::RollbackUnavailable);
        }

        // Check desired claim and `fam.predecessor.is_some()` FIRST so there is zero component I/O
        // and truthful `RollbackUnavailable` (HTTP 409) when there is nothing to roll back to.
        let predecessor_key: Option<String> =
            sp::policy::read_state_read_only(self.manager.paths())
                .ok()
                .and_then(|st| {
                    let journal = st.journal(&self.scope)?;
                    let has_claim = journal
                        .claims
                        .get(&demand.language_tag)
                        .is_some_and(|c| c.desired);
                    if !has_claim {
                        return None;
                    }
                    journal
                        .families
                        .get(&demand.family_id)
                        .and_then(|f| f.predecessor.as_ref())
                        .map(|p| p.generation_key.clone())
                });
        let Some(predecessor_key) = predecessor_key else {
            return Err(SpeechPackControlError::RollbackUnavailable);
        };

        // Pre-mutation native runtime gate: require Verified component BEFORE mutating state.json
        // (never downloads or repairs during rollback).
        if let Some(probe) = self.runtime_probe.as_ref() {
            let Some(descriptor) = self.manager.catalog().family(&demand.family_id) else {
                return Err(SpeechPackControlError::UnsupportedLanguage);
            };
            let status =
                probe.inspect_component_status(descriptor, Some(&self.manager.paths().cache_root));
            let component_root = status
                .runnable_root()
                .map_err(|code| SpeechPackControlError::Unavailable(code.to_owned()))?;
            let pred_dir = self
                .manager
                .paths()
                .generations_root()
                .join(&predecessor_key);
            // If sealed predecessor dir exists on disk, check disjointness; if deleted/missing on
            // disk, delegate to `manager.rollback_family` so it returns integrity/unavailable
            // rather than misclassifying a missing model dir as `speech_runtime_roots_overlap`.
            if let Some(root) = component_root
                && fs::symlink_metadata(&pred_dir).is_ok()
                && wire::verify_disjoint_roots(root, &pred_dir).is_err()
            {
                return Err(SpeechPackControlError::Unavailable(
                    "speech_runtime_roots_overlap".to_owned(),
                ));
            }
        }

        let snap = self
            .manager
            .rollback_family(&demand_2a, intent)
            .map_err(|err| redact_speech_pack_error(&err))?;
        Ok(finalize_host_snapshot(
            &self.manager,
            &self.scope,
            Some(self.disk_provider.as_ref()),
            self.runtime_probe.as_deref(),
            Some(&self.component_jobs),
            demand,
            &policy,
            convert_snapshot(snap, None),
        ))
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
        // Pause any non-explicit automatic component installs on THIS journal without touching
        // explicit installs or sibling journals.
        let store = read_component_intent_store_read_only(&self.manager.paths().state_root);
        let scope_key = scope_intent_key(&self.scope);
        let auto_intents: Vec<(String, String)> = store
            .journals
            .get(&scope_key)
            .map(|j| {
                j.families
                    .values()
                    .filter(|f| !f.explicit_install && !f.cancelled && !f.completed)
                    .map(|f| (f.family_id.clone(), f.language_tag.clone()))
                    .collect()
            })
            .unwrap_or_default();
        for (family_id, language_tag) in auto_intents {
            let _ = self
                .component_jobs
                .cancel_auto_for(&family_id, &language_tag);
            let _ = mutate_component_intent_store(&self.manager.paths().state_root, |st| {
                if let Some(ent) = st
                    .journals
                    .get_mut(&scope_key)
                    .and_then(|j| j.get_mut_for(&family_id, &language_tag))
                    && !ent.explicit_install
                    && !ent.completed
                {
                    ent.cancelled = true;
                }
            });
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
        let mut out: Vec<PendingColdCancelReceipt> = receipts
            .into_iter()
            .map(|r| PendingColdCancelReceipt {
                language_tag: r.language_tag,
                operation_id: sp::format_operation_id(r.operation_epoch),
                operation_epoch: r.operation_epoch,
            })
            .collect();
        let store = read_component_intent_store_read_only(&self.manager.paths().state_root);
        if let Some(j) = store.journals.get(&scope_intent_key(&self.scope)) {
            for r in j.pending_cold_cancels.values() {
                out.push(PendingColdCancelReceipt {
                    language_tag: r.language_tag.clone(),
                    operation_id: r.operation_id.clone(),
                    operation_epoch: r.operation_epoch,
                });
            }
        }
        Ok(out)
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
        let store = read_component_intent_store_read_only(&self.manager.paths().state_root);
        let scope_key = scope_intent_key(&self.scope);
        let has_comp_receipt = store
            .journals
            .get(&scope_key)
            .and_then(|j| j.pending_cold_cancels.get(language_tag))
            .is_some_and(|r| r.operation_epoch == operation_epoch);
        if has_comp_receipt {
            let _ = mutate_component_intent_store(&self.manager.paths().state_root, |st| {
                if let Some(j) = st.journals.get_mut(&scope_key)
                    && j.pending_cold_cancels
                        .get(language_tag)
                        .is_some_and(|r| r.operation_epoch == operation_epoch)
                {
                    j.pending_cold_cancels.remove(language_tag);
                }
            });
            if !self.manager.paths().state_file().exists() {
                return Ok(());
            }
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
        if let Some(op_id) = admitted.operation_id.as_deref()
            && is_component_operation_id(op_id)
        {
            let scope_key = scope_intent_key(&self.scope);
            let _ = mutate_component_intent_store(&self.manager.paths().state_root, |st| {
                if let Some(ent) = st
                    .journals
                    .get_mut(&scope_key)
                    .and_then(|j| j.get_mut_for(&demand.family_id, &demand.language_tag))
                    && ent.language_tag == demand.language_tag
                    && ent.operation_id == op_id
                    && admitted.claim_epoch.is_none_or(|ce| ent.claim_epoch == ce)
                {
                    ent.cancelled = true;
                }
            });
            let _ =
                self.component_jobs
                    .cancel_matching(&demand.family_id, &demand.language_tag, op_id);
            return;
        }
        if let Some(admitted_epoch) = admitted.claim_epoch {
            let _ = self.manager.compensate_uncommitted_install(
                &to_2a_demand(demand),
                admitted_epoch,
                pre_existing_usable,
            );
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
    let pending_2a = service
        .manager
        .pending_cold_cancel_receipts()
        .map_err(|err| err.error_code().to_owned())?;
    let scope_key = scope_intent_key(&service.scope);
    let pending_comp: Vec<PendingComponentCancelReceipt> =
        read_component_intent_store_read_only(&service.manager.paths().state_root)
            .journals
            .get(&scope_key)
            .map(|j| j.pending_cold_cancels.values().cloned().collect())
            .unwrap_or_default();
    if pending_2a.is_empty() && pending_comp.is_empty() {
        return Ok(0);
    }

    // Validate portable config strictly BEFORE opening any config mutation lock.
    let read = read_journal_config_bound(root.as_ref())
        .map_err(|_| "corrupt_journal_config".to_owned())?;
    if let Some(map) = read.config.as_ref() {
        read_journal_speech_pack_policy_strict(map).map_err(|code| code.to_owned())?;
    }

    let pending_tags: Vec<String> = pending_2a
        .iter()
        .map(|r| r.language_tag.as_str())
        .chain(pending_comp.iter().map(|r| r.language_tag.as_str()))
        .filter_map(|tag| canonicalize_speech_language(tag).pack_tag())
        .map(str::to_owned)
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
    for receipt in &pending_2a {
        if service
            .manager
            .acknowledge_cancel_receipt(&receipt.language_tag, receipt.operation_epoch)
            .is_ok()
        {
            acked += 1;
        }
    }
    if !pending_comp.is_empty() {
        let _ = mutate_component_intent_store(&service.manager.paths().state_root, |st| {
            if let Some(j) = st.journals.get_mut(&scope_key) {
                for receipt in &pending_comp {
                    if j.pending_cold_cancels
                        .get(&receipt.language_tag)
                        .is_some_and(|r| r.operation_epoch == receipt.operation_epoch)
                    {
                        j.pending_cold_cancels.remove(&receipt.language_tag);
                        acked += 1;
                    }
                }
            }
        });
    }
    Ok(acked)
}

/// Speech pack families this computer's catalog has replaced: every language they serve is now
/// offered from another family.
fn superseded_families(service: &LiveHostSpeechPackService) -> Vec<String> {
    service
        .manager
        .catalog()
        .families()
        .filter(|family| {
            !family.profiles.is_empty()
                && family.profiles.iter().all(|profile| {
                    service
                        .catalog
                        .offer_for(&profile.language_tag)
                        .is_some_and(|offer| {
                            offer.release_state == ReleaseOfferState::Available
                                && offer.family_id.is_some_and(|id| id != family.family_id)
                        })
                })
        })
        .map(|family| family.family_id.clone())
        .collect()
}

/// What replaces each installed pack of `superseded` that this journal still wants, where the
/// replacement can be made from it. On a Mac it is another kind of model, so nothing here.
///
/// The old pack's own record says it is installed. The language's one claim may not: a recording
/// made before the move has it ask for the replacement, and an attempt that failed drops it.
fn replacements_for_installed(
    service: &LiveHostSpeechPackService,
    journal: &sp::policy::JournalClaimRecord,
    superseded: &[String],
) -> Vec<sp::PackDemand> {
    let packs = service.manager.catalog();
    journal
        .families
        .iter()
        .filter(|(family_id, record)| superseded.contains(family_id) && record.active.is_some())
        .filter_map(|(family_id, _)| packs.family(family_id))
        .flat_map(|family| family.profiles.iter().map(move |profile| (family, profile)))
        .filter_map(|(family, profile)| {
            let demand = pack_demand_for_language(&service.catalog, &profile.language_tag)?;
            if packs
                .family(&demand.family_id)
                .is_none_or(runs_in_bundled_helper)
            {
                return None;
            }
            let wanted = match journal.claims.get(&profile.language_tag) {
                Some(claim) if claim.family_id == family.family_id => claim.desired,
                Some(claim) => {
                    claim.desired
                        && claim.family_id == demand.family_id
                        && claim.pending_target_digest.is_some()
                }
                None => !journal.has_desired_claim_for_family(&family.family_id),
            };
            wanted.then(|| to_2a_demand(&demand))
        })
        .collect()
}

/// Seal each pack that replaces an installed one, from files already on this computer, and hold it
/// until it is claimed. Empty when there is none, or its files are known not to be here.
///
/// An error means it couldn't be told, and then nothing may be given up. This reads whole models,
/// so it runs before the policy lock is taken.
fn seal_replacement_packs(
    service: &LiveHostSpeechPackService,
    root: &JournalRoot,
    superseded: &[String],
) -> Result<BTreeMap<String, FileLock>, &'static str> {
    let mut sealed = BTreeMap::new();
    let state = read_speech_pack_state(service.manager.paths())?;
    let replacements = state
        .journal(&service.scope)
        .map(|journal| replacements_for_installed(service, journal, superseded))
        .unwrap_or_default();
    if replacements.is_empty() {
        return Ok(sealed);
    }
    let read = read_journal_config_bound(root).map_err(|_| "corrupt_journal_config")?;
    let policy = match read.config.as_ref() {
        Some(config) => {
            read_journal_speech_pack_policy_strict(config).map_err(|_| "corrupt_journal_config")?
        }
        None => JournalSpeechPackPolicy::default(),
    };
    for demand in replacements {
        if policy.is_suppressed(&demand.language_tag) || sealed.contains_key(&demand.family_id) {
            continue;
        }
        let lease = service
            .manager
            .seal_from_installed(&demand.family_id)
            .map_err(|error| error.error_code())?;
        if let Some(lease) = lease {
            sealed.insert(demand.family_id, lease);
        }
    }
    Ok(sealed)
}

/// Take this journal off `superseded` families, keeping what it has and any request that still
/// stands.
///
/// Claims and family records go in one write of `state.json`, and the same write claims the
/// replacing pack. An installed language whose replacement is in `sealed` stays installed, whatever
/// the settings say about downloads. Component intents go in a second write, so a stop between the
/// two leaves an intent the next start finds. Only a claim or an unfinished intent is a request,
/// and with automatic downloads off only an install the owner started and never got.
///
/// `Ok(false)` when there was nothing to do. A failed write, or a pack that couldn't be sealed for
/// now, changes nothing here.
fn leave_superseded_families(
    service: &LiveHostSpeechPackService,
    superseded: &[String],
    sealed: &Result<BTreeMap<String, FileLock>, &'static str>,
    policy: &JournalSpeechPackPolicy,
    config: Option<&Map<String, Value>>,
) -> Result<bool, &'static str> {
    let paths = service.manager.paths();
    let state = read_speech_pack_state(paths)?;
    let journal = state.journal(&service.scope);
    let scope_key = scope_intent_key(&service.scope);
    let intents: Vec<DurableComponentIntent> =
        read_component_intent_store_read_only(&paths.state_root)
            .journals
            .get(&scope_key)
            .map(|j| {
                j.families
                    .values()
                    .filter(|intent| superseded.contains(&intent.family_id))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
    let named = journal.is_some_and(|j| names_family(j, superseded));
    if !named && intents.is_empty() {
        return Ok(false);
    }

    let sealed = sealed.as_ref().map_err(|code| *code)?;
    let installed: Vec<sp::PackDemand> = journal
        .map(|journal| replacements_for_installed(service, journal, superseded))
        .unwrap_or_default()
        .into_iter()
        .filter(|demand| {
            sealed.contains_key(&demand.family_id) && !policy.is_suppressed(&demand.language_tag)
        })
        .collect();

    // Language to whether the owner's own install of it had not finished. A claim still pending
    // with automatic downloads off is one: turning them off drops the automatic ones.
    let mut requested: BTreeMap<&str, bool> = BTreeMap::new();
    for (language_tag, claim) in journal.into_iter().flat_map(|j| &j.claims) {
        if claim.desired && superseded.contains(&claim.family_id) {
            *requested.entry(language_tag).or_default() |= claim.pending_target_digest.is_some();
        }
    }
    for intent in &intents {
        if !intent.cancelled && !intent.completed {
            *requested.entry(&intent.language_tag).or_default() |= intent.explicit_install;
        }
    }
    let has_other_claim = |language_tag: &str| {
        journal
            .and_then(|j| j.claims.get(language_tag))
            .is_some_and(|claim| !superseded.contains(&claim.family_id))
    };
    // A pending claim nothing consumes would keep the retry loop running, so none is made while
    // recordings are processed elsewhere.
    let requests: Vec<sp::PackDemand> = requested
        .into_iter()
        .filter(|(language_tag, unfinished)| {
            speech_lane(config, language_tag, service.os, service.arch) == ActiveSpeechLane::Local
                && (policy.auto_download || *unfinished)
                && !policy.is_suppressed(language_tag)
                && !has_other_claim(language_tag)
                && installed
                    .iter()
                    .all(|demand| demand.language_tag != *language_tag)
        })
        .filter_map(|(language_tag, _)| pack_demand_for_language(&service.catalog, language_tag))
        .map(|demand| to_2a_demand(&demand))
        .collect();

    if named || !requests.is_empty() {
        service
            .manager
            .replace_families(superseded, &installed, &requests)
            .map_err(|error| error.error_code())?;
    }
    if !intents.is_empty() {
        mutate_component_intent_store(&paths.state_root, |st| {
            if let Some(j) = st.journals.get_mut(&scope_key) {
                j.families
                    .retain(|_, intent| !superseded.contains(&intent.family_id));
            }
        })?;
    }
    Ok(true)
}

fn read_speech_pack_state(
    paths: &sp::SpeechPackPaths,
) -> Result<sp::policy::RegistryState, &'static str> {
    sp::policy::read_state_read_only(paths)
        .map_err(|error| sp::SpeechPackError::from(error).error_code())
}

fn names_family(journal: &sp::policy::JournalClaimRecord, families: &[String]) -> bool {
    journal
        .claims
        .values()
        .map(|claim| &claim.family_id)
        .chain(journal.families.keys())
        .any(|family_id| families.contains(family_id))
}

/// Remove the speech program only `superseded` families ran in, once no journal on this computer
/// names one. One in use, or that a record too damaged to read might name, stays for a later
/// reconcile.
fn remove_retired_program(
    service: &LiveHostSpeechPackService,
    superseded: &[String],
) -> Result<bool, &'static str> {
    let Some(probe) = service.runtime_probe.as_deref() else {
        return Ok(false);
    };
    // A replaced pack that ran in the bundled helper is no reason to remove it.
    let packs = service.manager.catalog();
    if !superseded
        .iter()
        .filter_map(|family_id| packs.family(family_id))
        .any(|family| !runs_in_bundled_helper(family))
    {
        return Ok(false);
    }
    let paths = service.manager.paths();
    if read_speech_pack_state(paths)?
        .all_journals()
        .any(|(_, journal)| names_family(journal, superseded))
        || read_component_intent_store_strict(&paths.state_root)?
            .journals
            .values()
            .flat_map(|journal| journal.families.values())
            .any(|intent| superseded.contains(&intent.family_id))
    {
        return Ok(false);
    }
    probe.remove_retired_component()
}

/// The pack that a journal speaking a language Parakeet covers asks for by itself, once its setup
/// is complete. Without this a journal that moved from Parakeet to a pack would keep Parakeet
/// until its next recording, and a new one would leave its first recording waiting. Other
/// languages ask at their first recording.
fn journal_language_pack(
    service: &LiveHostSpeechPackService,
    config: Option<&Map<String, Value>>,
) -> Option<PackDemand> {
    let config = config?;
    let policy = read_journal_speech_pack_policy_strict(config).ok()?;
    let spoken = super::router::journal_language(Some(config));
    let tag = spoken.tag_str();
    if !setup_is_complete(config)
        || !language_is_checked(config)
        || !spoken.is_baseline()
        || !policy.auto_download
        || policy.is_suppressed(tag)
        || speech_lane(Some(config), tag, service.os, service.arch) != ActiveSpeechLane::Local
    {
        return None;
    }
    pack_demand_for_language(&service.catalog, tag)
}

/// Start fetching a pack nobody asked for by hand, its program first if that is missing. `false`
/// when nothing started: a metered line, too little room, or a pack that can't run here.
fn start_automatic_transfer(
    service: &LiveHostSpeechPackService,
    demand: &PackDemand,
    claimant: String,
) -> bool {
    let demand_2a = to_2a_demand(demand);
    if let Some(probe) = service.runtime_probe.as_ref() {
        let Ok(family) = service.preflight_catalog_and_mint(&demand_2a) else {
            return false;
        };
        let cache_root = &service.manager.paths().cache_root;
        match probe.inspect_component_status(&family, Some(cache_root)) {
            SpeechComponentStatus::Verified(_) | SpeechComponentStatus::Bundled(_) => {}
            SpeechComponentStatus::EligibleMissing {
                archive_bytes,
                resumable_bytes,
                disk_required_bytes,
            } => {
                if service.metered_provider.metered_state() == sp::MeteredConnectionState::Metered {
                    return false;
                }
                let Ok((already_sealed, model_plan)) =
                    service.model_disk_plan_for(&demand_2a, &family)
                else {
                    return false;
                };
                let Some(data_root) = probe.data_root() else {
                    return false;
                };
                let Ok(model_req) = service.check_combined_disk_headroom(
                    data_root,
                    already_sealed,
                    &model_plan,
                    disk_required_bytes,
                ) else {
                    return false;
                };
                return service
                    .launch_component_then_model_job(
                        demand,
                        &family,
                        probe,
                        false,
                        false,
                        false,
                        Some(claimant),
                        archive_bytes,
                        resumable_bytes,
                        model_req,
                    )
                    .is_ok();
            }
            SpeechComponentStatus::IntegrityFailed { .. } | SpeechComponentStatus::Unpinned(_) => {
                return false;
            }
        }
    }
    let intent = sp::JournalSpeechIntent {
        auto_download: true,
        opted_out: false,
    };
    matches!(
        service
            .manager
            .ensure_demand(&demand_2a, intent, &claimant)
            .state,
        sp::HostPackReadinessState::Downloading
            | sp::HostPackReadinessState::Verifying
            | sp::HostPackReadinessState::Ready
    )
}

/// Lock-ordered bidirectional startup & coordinator convergence for one bound journal:
///
/// - Skips unconditionally on `--read-only` or active whole-journal restore.
/// - **Step A (L1 + L2):** Validates `config/journal.json` strictly FIRST (aborting fail-closed
///   before touching `state.json` or `job.json`), materializes pending cold-cancel receipts, and
///   removes lingering host `desired: true` claims for languages already suppressed in portable
///   config. Then takes the journal off speech packs another one has replaced.
/// - **Step B (L1 only — L2 dropped):** Runs `manager.reconcile_startup()` so stale `job.json` and
///   stale `pending_allow_metered_once` clear and pending published wakes run without holding L2.
/// - **Step C (L1 + L2):** Resumes interrupted upgrades / manual installs via `start_install`
///   (non-fatal per language) and cold automatic transfers / waiting `config/speech-intent/` files
///   via `ensure_demand`, skipping already-active jobs to preserve `operation_epoch`. Also asks for
///   the pack the journal's own language uses, where Parakeet covers that language too.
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

    // First, because a pack may not take this journal's speech until it has been looked into. It
    // reads transcripts, so no lock is held.
    let check = check_spoken_language(&root, &service.catalog, lock_options);
    let unfinished = check == LanguageCheck::Unfinished;
    let before = service
        .language_check_unfinished
        .swap(unfinished, Ordering::AcqRel);
    if unfinished && !before {
        log::warn!(
            "couldn't look through this journal's transcripts for other languages; Parakeet keeps transcribing and the look will be tried again"
        );
    }

    // With no host speech-pack state, no saved language choice and no pack to ask for there is
    // nothing to converge: never create `health/speech-pack-policy.lock` or any host cache/state
    // directory for it.
    let paths = service.manager.paths();
    let has_host_state = paths.state_root.join("state.json").exists()
        || paths.state_root.join(COMPONENT_INTENTS_FILENAME).exists()
        || paths.cache_root.join("job.json").exists();
    if !has_host_state
        && !super::intent::any_intent_saved(&service.journal_root)
        && read_journal_config_bound(root.as_ref())
            .ok()
            .is_none_or(|read| journal_language_pack(service, read.config.as_ref()).is_none())
    {
        return Ok(report);
    }

    let superseded = superseded_families(service);
    let sealed = seal_replacement_packs(service, root.as_ref(), &superseded);

    // -------------------------------------------------------------------------
    // Step A (L1 + L2): fail-closed config validation -> outbox -> suppressed-claim cleanup
    // -> off replaced packs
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
        // Also cancel any lingering durable component intent for a language suppressed in config.
        let scope_key = scope_intent_key(&service.scope);
        let suppressed_comp: Vec<(String, String, String)> =
            read_component_intent_store_read_only(&service.manager.paths().state_root)
                .journals
                .get(&scope_key)
                .map(|j| {
                    j.families
                        .values()
                        .filter(|f| {
                            !f.cancelled && !f.completed && policy.is_suppressed(&f.language_tag)
                        })
                        .map(|f| {
                            (
                                f.family_id.clone(),
                                f.language_tag.clone(),
                                f.operation_id.clone(),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
        if !suppressed_comp.is_empty() {
            let _ = mutate_component_intent_store(&service.manager.paths().state_root, |st| {
                if let Some(j) = st.journals.get_mut(&scope_key) {
                    for (fid, lang, op_id) in &suppressed_comp {
                        if let Some(ent) = j.get_mut_for(fid, lang)
                            && ent.operation_id == *op_id
                        {
                            ent.cancelled = true;
                        }
                    }
                }
            });
            for (fid, lang, op_id) in suppressed_comp {
                let _ = service.component_jobs.cancel_matching(&fid, &lang, &op_id);
            }
        }

        match leave_superseded_families(
            service,
            &superseded,
            &sealed,
            &policy,
            post_outbox_read.config.as_ref(),
        ) {
            Ok(left) => report.left_superseded_pack = left,
            Err(code) => report.superseded_pack_error = Some(code),
        }
        // Claimed now, or not to be.
        drop(sealed);
    }

    // -------------------------------------------------------------------------
    // Step B (L1 held, L2 dropped): host startup cleanup + pending published wakes
    // -------------------------------------------------------------------------
    let startup = service
        .manager
        .reconcile_startup()
        .map_err(|err| err.error_code().to_owned())?;
    report.startup_reconcile_wakes = startup.wakes_emitted.len();
    match remove_retired_program(service, &superseded) {
        Ok(removed) => report.removed_retired_program = removed,
        Err(code) => {
            report.superseded_pack_error.get_or_insert(code);
        }
    }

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

        let config = config_read.config.as_ref();
        let runs_here = |language_tag: &str| {
            speech_lane(config, language_tag, service.os, service.arch) == ActiveSpeechLane::Local
        };

        // Languages Parakeet covers and the others can be processed in different places, so each
        // step below asks about its own.
        {
            // 3a: Resume any durable uncancelled component-install intent (e.g. host restarted
            // mid-helper-download) strictly with `repair_corrupt: false` (never silent background
            // repair!).
            let scope_key = scope_intent_key(&service.scope);
            let durable_comp_intents: Vec<DurableComponentIntent> =
                read_component_intent_store_read_only(&service.manager.paths().state_root)
                    .journals
                    .get(&scope_key)
                    .map(|j| {
                        j.families
                            .values()
                            .filter(|f| {
                                !f.cancelled
                                    && !f.completed
                                    && runs_here(&f.language_tag)
                                    && matches!(
                                        f.terminal_state.as_deref(),
                                        None | Some("offline_retrying")
                                    )
                                    && !policy.is_suppressed(&f.language_tag)
                                    && (f.explicit_install || policy.auto_download)
                                    && intent_matches_active_pin(
                                        f,
                                        service.runtime_probe.as_deref(),
                                    )
                            })
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default();
            for ci in durable_comp_intents {
                if service
                    .component_jobs
                    .active_for_demand(&ci.family_id, &ci.language_tag)
                    .is_some_and(|j| !j.cancel.load(Ordering::Acquire))
                {
                    continue;
                }
                let demand = PackDemand {
                    language_tag: ci.language_tag.clone(),
                    family_id: ci.family_id.clone(),
                    profile_id: ci.profile_id.clone(),
                };
                let demand_2a = to_2a_demand(&demand);
                let Ok(family) = service.preflight_catalog_and_mint(&demand_2a) else {
                    continue;
                };
                if let Some(probe) = service.runtime_probe.as_ref() {
                    let cache_root = &service.manager.paths().cache_root;
                    match probe.inspect_component_status(&family, Some(cache_root)) {
                        SpeechComponentStatus::Verified(_) | SpeechComponentStatus::Bundled(_) => {
                            let _ = mutate_component_intent_store(
                                &service.manager.paths().state_root,
                                |st| {
                                    if let Some(ent) =
                                        st.journals.get_mut(&scope_key).and_then(|j| {
                                            j.get_mut_for(&ci.family_id, &ci.language_tag)
                                        })
                                        && ent.operation_id == ci.operation_id
                                    {
                                        ent.completed = true;
                                    }
                                },
                            );
                            if ci.explicit_install {
                                let _ = service
                                    .manager
                                    .start_install(&demand_2a, sp::MeteredOverride::DeferOnMetered);
                                report.resumed_pending_transfers += 1;
                            } else {
                                let claimant = format!(
                                    "reconcile:{}:{}",
                                    service.scope.journal_id, ci.language_tag
                                );
                                let _ = service.manager.ensure_demand(
                                    &demand_2a,
                                    sp::JournalSpeechIntent {
                                        auto_download: policy.auto_download,
                                        opted_out: false,
                                    },
                                    &claimant,
                                );
                                report.resumed_pending_transfers += 1;
                            }
                        }
                        SpeechComponentStatus::EligibleMissing {
                            archive_bytes,
                            resumable_bytes,
                            disk_required_bytes,
                        } => {
                            if service.metered_provider.metered_state()
                                == sp::MeteredConnectionState::Metered
                            {
                                continue;
                            }
                            let Ok((already_sealed, model_plan)) =
                                service.model_disk_plan_for(&demand_2a, &family)
                            else {
                                continue;
                            };
                            let Some(data_root) = probe.data_root() else {
                                continue;
                            };
                            let Ok(model_req) = service.check_combined_disk_headroom(
                                data_root,
                                already_sealed,
                                &model_plan,
                                disk_required_bytes,
                            ) else {
                                continue;
                            };
                            if service
                                .launch_component_then_model_job(
                                    &demand,
                                    &family,
                                    probe,
                                    ci.explicit_install,
                                    false,
                                    false,
                                    Some(format!(
                                        "reconcile:{}:{}",
                                        service.scope.journal_id, ci.language_tag
                                    )),
                                    archive_bytes,
                                    resumable_bytes,
                                    model_req,
                                )
                                .is_ok()
                            {
                                report.resumed_pending_transfers += 1;
                            }
                        }
                        SpeechComponentStatus::IntegrityFailed { .. }
                        | SpeechComponentStatus::Unpinned(_) => {
                            // Fail closed: never launch a doomed background transfer or silent repair.
                        }
                    }
                }
            }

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
                            && runs_here(lang)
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
                    let Some(avail) = service.catalog.evaluate(
                        &lang,
                        service.os,
                        service.arch,
                        ActiveSpeechLane::Local,
                        false,
                    ) else {
                        continue;
                    };
                    if !avail.target_eligible
                        || avail.offer_state != OfferState::Ga
                        || avail.family_id.is_none()
                    {
                        continue;
                    }
                    let demand = PackDemand {
                        language_tag: lang.clone(),
                        family_id: family_id.clone(),
                        profile_id: profile_id.clone(),
                    };
                    let demand_2a = to_2a_demand(&demand);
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
                        || service
                            .component_jobs
                            .active_for_demand(&family_id, &lang)
                            .is_some_and(|j| !j.cancel.load(Ordering::Acquire))
                    {
                        continue;
                    }
                    // Pre-mutation native runtime gate in Step C:
                    if let Some(probe) = service.runtime_probe.as_ref() {
                        let Ok(family) = service.preflight_catalog_and_mint(&demand_2a) else {
                            continue;
                        };
                        let cache_root = &service.manager.paths().cache_root;
                        match probe.inspect_component_status(&family, Some(cache_root)) {
                            SpeechComponentStatus::Verified(_)
                            | SpeechComponentStatus::Bundled(_) => {}
                            SpeechComponentStatus::EligibleMissing {
                                archive_bytes,
                                resumable_bytes,
                                disk_required_bytes,
                            } => {
                                if service.metered_provider.metered_state()
                                    == sp::MeteredConnectionState::Metered
                                {
                                    continue;
                                }
                                let Ok((already_sealed, model_plan)) =
                                    service.model_disk_plan_for(&demand_2a, &family)
                                else {
                                    continue;
                                };
                                let Some(data_root) = probe.data_root() else {
                                    continue;
                                };
                                let Ok(model_req) = service.check_combined_disk_headroom(
                                    data_root,
                                    already_sealed,
                                    &model_plan,
                                    disk_required_bytes,
                                ) else {
                                    continue;
                                };
                                if service
                                    .launch_component_then_model_job(
                                        &demand,
                                        &family,
                                        probe,
                                        has_active_incumbent || !policy.auto_download,
                                        false,
                                        false,
                                        Some(format!(
                                            "reconcile:{}:{lang}",
                                            service.scope.journal_id
                                        )),
                                        archive_bytes,
                                        resumable_bytes,
                                        model_req,
                                    )
                                    .is_ok()
                                {
                                    report.resumed_pending_transfers += 1;
                                }
                                continue;
                            }
                            SpeechComponentStatus::IntegrityFailed { .. }
                            | SpeechComponentStatus::Unpinned(_) => {
                                // Fail closed: skip doomed 660 MB background transfer!
                                continue;
                            }
                        }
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

            // 3c: The pack for the journal's own language, without waiting for a recording.
            if let Some(demand) = journal_language_pack(service, config)
                && matches!(
                    service.probe(&demand).state,
                    HostPackReadinessState::NotInstalledAuto
                        | HostPackReadinessState::OfflineRetrying
                )
            {
                let claimant = format!(
                    "journal-language:{}:{}",
                    service.scope.journal_id, demand.language_tag
                );
                report.asked_for_journal_language =
                    start_automatic_transfer(service, &demand, claimant);
            }

            // 3d: Waiting automatic intents in `config/speech-intent/`.
            if policy.auto_download {
                let (records, _) = list_intents(&service.journal_root);
                let ro_probe = ReadOnlyManagerReadiness {
                    manager: Arc::clone(&service.manager),
                    scope: service.scope.clone(),
                    policy: policy.clone(),
                    corrupt_config: false,
                    parakeet_installed: service.parakeet_installed(),
                    disk_provider: Arc::clone(&service.disk_provider),
                    runtime_probe: service.runtime_probe.clone(),
                    component_jobs: Some(Arc::clone(&service.component_jobs)),
                };
                let router = SpeechRouter {
                    config,
                    catalog: &service.catalog,
                    readiness: &ro_probe,
                    hosted_caps: &service.hosted_caps,
                    os: service.os,
                    arch: service.arch,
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
                    let (_, route) = router.route(Some((record.language.as_str(), record.origin)));
                    if let SpeechRouteDecision::Wait(wait) = route
                        && wait.eligible_for_local_demand
                        && matches!(
                            wait.state,
                            HostPackReadinessState::NotInstalledAuto
                                | HostPackReadinessState::OfflineRetrying
                        )
                        && let Some(demand) = wait.demand
                    {
                        let claimant = claimant_id_for(&service.journal_root, &unit_id);
                        if start_automatic_transfer(service, &demand, claimant) {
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
        scope: service.scope.clone(),
        policy: final_policy,
        corrupt_config: false,
        parakeet_installed: service.parakeet_installed(),
        disk_provider: Arc::clone(&service.disk_provider),
        runtime_probe: service.runtime_probe.clone(),
        component_jobs: Some(Arc::clone(&service.component_jobs)),
    };
    let pre_wake_pending_ops: Vec<(String, String, String)> =
        if component_intents_path(&service.manager.paths().state_root).exists() {
            let scope_key = scope_intent_key(&service.scope);
            read_component_intent_store_read_only(&service.manager.paths().state_root)
                .journals
                .get(&scope_key)
                .map(|j| {
                    j.families
                        .values()
                        .filter(|f| f.wake_pending)
                        .map(|f| {
                            (
                                f.family_id.clone(),
                                f.language_tag.clone(),
                                f.operation_id.clone(),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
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
    if report.wake_report.errors.is_empty() && !pre_wake_pending_ops.is_empty() {
        let scope_key = scope_intent_key(&service.scope);
        let _ = mutate_component_intent_store(&service.manager.paths().state_root, |st| {
            if let Some(j) = st.journals.get_mut(&scope_key) {
                for (family_id, language_tag, op_id) in &pre_wake_pending_ops {
                    if let Some(ent) = j.get_mut_for(family_id, language_tag)
                        && ent.operation_id == *op_id
                    {
                        ent.wake_pending = false;
                    }
                }
            }
        });
    }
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
        revision: None,
        verified_members: Vec::new(),
    }
}

fn failed_runtime_snapshot(mut snap: HostPackSnapshot, reason: &str) -> HostPackSnapshot {
    snap.state = HostPackReadinessState::FailedRuntime;
    snap.usable_generation = None;
    snap.predecessor_usable = false;
    snap.rollback_available = false;
    snap.update_status = PackUpdateStatus::None;
    snap.upgrade_error_code = None;
    snap.reason_code = Some(reason.to_owned());
    snap
}

fn failed_integrity_snapshot(mut snap: HostPackSnapshot, reason: &str) -> HostPackSnapshot {
    snap.state = HostPackReadinessState::FailedIntegrity;
    snap.usable_generation = None;
    snap.predecessor_usable = false;
    snap.rollback_available = false;
    snap.update_status = PackUpdateStatus::None;
    snap.upgrade_error_code = None;
    snap.reason_code = Some(reason.to_owned());
    snap
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PostComponentWakeOutcome {
    Delivered,
    PermanentStop,
    TransientRetry,
}

#[allow(clippy::too_many_arguments)]
fn deliver_post_component_wake(
    manager: &Arc<sp::HostSpeechPackManager>,
    journal_root: &Path,
    scope: &sp::JournalScope,
    catalog: &ReleaseCatalog,
    hosted_caps: &HostedSpeechCapabilities,
    disk_provider: &Arc<dyn sp::DiskSpaceProvider>,
    runtime_probe: Option<&Arc<NativeSpeechRuntimeProbe>>,
    component_jobs: Option<&Arc<ComponentJobCoordinator>>,
    wake_coordinator: &Arc<SpeechWakeCoordinator>,
    wake_sink: &dyn SpeechWakeSink,
    os: &'static str,
    arch: &'static str,
) -> PostComponentWakeOutcome {
    if whole_journal_restore_blocks(journal_root) {
        return PostComponentWakeOutcome::TransientRetry;
    }
    let Ok(target_use) = begin_target_use(journal_root) else {
        return PostComponentWakeOutcome::TransientRetry;
    };
    let root = target_use.root();
    if root.revalidate_canonical_binding().is_err()
        || journal_binding_id_for(journal_root) != scope.journal_id
    {
        return PostComponentWakeOutcome::PermanentStop;
    }
    let Ok(config_read) = read_journal_config_bound(root.as_ref()) else {
        return PostComponentWakeOutcome::PermanentStop;
    };
    let policy = match config_read.config.as_ref() {
        Some(map) => match read_journal_speech_pack_policy_strict(map) {
            Ok(policy) => policy,
            Err(_) => return PostComponentWakeOutcome::PermanentStop,
        },
        None => JournalSpeechPackPolicy::default(),
    };
    let ro_readiness = ReadOnlyManagerReadiness {
        manager: Arc::clone(manager),
        scope: scope.clone(),
        policy,
        corrupt_config: false,
        parakeet_installed: parakeet_installed_here(journal_root, os, arch),
        disk_provider: Arc::clone(disk_provider),
        runtime_probe: runtime_probe.cloned(),
        component_jobs: component_jobs.cloned(),
    };
    let report = wake_coordinator.wake_runnable(
        journal_root,
        config_read.config.as_ref(),
        catalog,
        &ro_readiness,
        hosted_caps,
        wake_sink,
        os,
        arch,
    );
    drop(target_use);
    if report.errors.is_empty() {
        PostComponentWakeOutcome::Delivered
    } else {
        PostComponentWakeOutcome::TransientRetry
    }
}

/// Apply distinct compressed-transfer vs unpacked-disk accounting from `status` onto `transfer`.
fn apply_component_transfer_and_disk(
    transfer: &mut PackTransferEstimate,
    descriptor: &sp::FamilyDescriptor,
    status: &SpeechComponentStatus,
    model_already_sealed: bool,
) {
    let model_and_notice = descriptor.total_member_bytes();
    let model_resumable = transfer.resumable_bytes.min(model_and_notice);
    let model_remaining = model_and_notice.saturating_sub(model_resumable);
    match status {
        SpeechComponentStatus::Unpinned(_) => {
            transfer.runtime_bytes = None;
            transfer.incremental_bytes = None;
            transfer.bytes_total = None;
            transfer.total_bytes_complete = false;
        }
        SpeechComponentStatus::Verified(_) | SpeechComponentStatus::Bundled(_) => {
            // A helper already here contributes 0 B incremental network bytes and 0 B extra disk.
            transfer.runtime_bytes = Some(0);
            transfer.incremental_bytes = Some(model_remaining);
            transfer.bytes_total = Some(model_and_notice);
            transfer.total_bytes_complete = true;
        }
        SpeechComponentStatus::EligibleMissing {
            archive_bytes: Some(arch),
            resumable_bytes,
            disk_required_bytes,
        } => {
            let helper_resumed = (*resumable_bytes).min(*arch);
            let helper_remaining = arch.saturating_sub(helper_resumed);
            transfer.runtime_bytes = Some(*arch);
            if model_already_sealed {
                // Model generation is already sealed locally: report helper-only transfer and
                // keep `resumable_bytes <= bytes_total` truthful for Settings progress/resume UI.
                transfer.resumable_bytes = helper_resumed;
                transfer.incremental_bytes = Some(helper_remaining);
                transfer.bytes_total = Some(*arch);
                transfer.total_bytes_complete = true;
                transfer.required_space_bytes = Some(*disk_required_bytes);
            } else {
                transfer.resumable_bytes = model_resumable.saturating_add(helper_resumed);
                transfer.incremental_bytes = Some(model_remaining.saturating_add(helper_remaining));
                transfer.bytes_total = Some(model_and_notice.saturating_add(*arch));
                transfer.total_bytes_complete = true;
                transfer.required_space_bytes = Some(
                    transfer
                        .required_space_bytes
                        .unwrap_or(0)
                        .saturating_add(*disk_required_bytes),
                );
            }
        }
        SpeechComponentStatus::EligibleMissing {
            archive_bytes: None,
            ..
        }
        | SpeechComponentStatus::IntegrityFailed { .. } => {
            transfer.runtime_bytes = None;
            transfer.incremental_bytes = None;
            transfer.bytes_total = None;
            transfer.total_bytes_complete = false;
        }
    }
    *transfer = transfer.clone().normalized();
}

/// Unified post-install runtime gate + distinct transfer/disk sizing + active/terminal component
/// job projection applied on all snapshot exits.
#[allow(clippy::too_many_arguments)]
fn finalize_host_snapshot(
    manager: &sp::HostSpeechPackManager,
    scope: &sp::JournalScope,
    disk_provider: Option<&dyn sp::DiskSpaceProvider>,
    runtime_probe: Option<&NativeSpeechRuntimeProbe>,
    component_jobs: Option<&ComponentJobCoordinator>,
    demand: &PackDemand,
    policy: &JournalSpeechPackPolicy,
    mut snap: HostPackSnapshot,
) -> HostPackSnapshot {
    let descriptor = manager.catalog().family(&demand.family_id);
    let model_already_sealed =
        descriptor.is_some_and(|desc| is_descriptor_sealed_locally(manager, desc));

    // 1. Project active in-process helper download progress BEFORE model download starts,
    //    strictly scoped to `(family_id, language_tag)` and never overriding per-language suppression.
    if !policy.is_suppressed(&demand.language_tag)
        && let Some(jobs) = component_jobs
        && let Some(job) = jobs.active_for_demand(&demand.family_id, &demand.language_tag)
        && !job.cancel.load(Ordering::Acquire)
    {
        let prog = *job.progress.lock().expect("lock component progress");
        snap.state = match prog.phase {
            ComponentInstallPhase::Downloading => HostPackReadinessState::Downloading,
            ComponentInstallPhase::VerifyingArchive
            | ComponentInstallPhase::Extracting
            | ComponentInstallPhase::VerifyingInstalled
            | ComponentInstallPhase::Publishing => HostPackReadinessState::Verifying,
        };
        snap.usable_generation = None;
        snap.predecessor_usable = false;
        snap.rollback_available = false;
        snap.update_status = PackUpdateStatus::None;
        snap.upgrade_error_code = None;
        snap.operation_id = Some(job.operation_id);
        snap.operation_epoch = job.operation_epoch;
        snap.claim_epoch = Some(job.claim_epoch);
        snap.reason_code = None;
        if let (Some(desc), Some(arch)) = (descriptor, prog.archive_bytes) {
            if model_already_sealed {
                let helper_resumed = prog.resumed_bytes.min(arch);
                let helper_rem = arch.saturating_sub(prog.bytes_downloaded.max(helper_resumed));
                snap.transfer.runtime_bytes = Some(arch);
                snap.transfer.resumable_bytes = helper_resumed;
                snap.transfer.bytes_received = Some(prog.bytes_downloaded);
                snap.transfer.bytes_total = Some(arch);
                snap.transfer.incremental_bytes = Some(helper_rem);
                snap.transfer.total_bytes_complete = true;
            } else {
                let model_total = desc.total_member_bytes();
                let model_rem = model_total.saturating_sub(snap.transfer.resumable_bytes);
                let helper_rem = arch.saturating_sub(prog.bytes_downloaded);
                snap.transfer.runtime_bytes = Some(arch);
                snap.transfer.bytes_received = Some(prog.bytes_downloaded);
                snap.transfer.bytes_total = Some(model_total.saturating_add(arch));
                snap.transfer.incremental_bytes = Some(model_rem.saturating_add(helper_rem));
                snap.transfer.total_bytes_complete = true;
            }
            snap.transfer = snap.transfer.clone().normalized();
        }
        return snap;
    }

    // 2. Apply read-only distinct transfer vs disk sizing when runtime_probe is present.
    if let (Some(probe), Some(desc)) = (runtime_probe, descriptor) {
        let cache_root = &manager.paths().cache_root;
        let resolve_helper_free = |fallback: Option<u64>| -> Option<u64> {
            probe
                .data_root()
                .and_then(|d| disk_provider.and_then(|dp| dp.available_bytes(d).ok()))
                .or(fallback)
        };
        // Post-install runtime gate runs ONLY when `usable_generation.is_some()` (zero component
        // verification failures on clean uninstalled journals!).
        if let Some(gen_ref) = snap.usable_generation.as_ref() {
            let gen_dir = gen_ref.host_bundle_path.as_deref();
            match gen_dir {
                Some(dir) => {
                    let status = probe.inspect_component_status(desc, Some(cache_root));
                    match status {
                        SpeechComponentStatus::Verified(_) | SpeechComponentStatus::Bundled(_) => {
                            let component_root = status.runnable_root().ok().flatten();
                            match NativeSpeechRuntimeProbe::verify_generation_beside(
                                component_root,
                                dir,
                            ) {
                                Ok(()) => {
                                    apply_component_transfer_and_disk(
                                        &mut snap.transfer,
                                        desc,
                                        &status,
                                        true,
                                    );
                                }
                                Err(SpeechRuntimeVerifyError::RuntimeInvalid(code)) => {
                                    snap = failed_runtime_snapshot(snap, code);
                                }
                                Err(SpeechRuntimeVerifyError::GenerationMissingOrInvalid(code)) => {
                                    snap = failed_integrity_snapshot(snap, code);
                                }
                            }
                            return snap;
                        }
                        SpeechComponentStatus::EligibleMissing {
                            archive_bytes,
                            resumable_bytes,
                            disk_required_bytes,
                        } if probe.installer().is_some() => {
                            if let Err(SpeechRuntimeVerifyError::GenerationMissingOrInvalid(code)) =
                                NativeSpeechRuntimeProbe::verify_generation_dir_only(dir)
                            {
                                return failed_integrity_snapshot(snap, code);
                            }
                            snap.usable_generation = None;
                            snap.predecessor_usable = false;
                            snap.rollback_available = false;
                            snap.update_status = PackUpdateStatus::None;
                            snap.upgrade_error_code = None;
                            snap.reason_code = None;
                            apply_component_transfer_and_disk(
                                &mut snap.transfer,
                                desc,
                                &status,
                                model_already_sealed,
                            );
                            let helper_free = resolve_helper_free(snap.transfer.free_space_bytes);
                            snap.transfer.free_space_bytes = helper_free;
                            let required_disk = snap
                                .transfer
                                .required_space_bytes
                                .unwrap_or(disk_required_bytes);
                            if !policy.auto_download {
                                snap.state = HostPackReadinessState::NotInstalledManual;
                            } else if required_disk > 0
                                && helper_free.is_some_and(|free| free < required_disk)
                            {
                                snap.state = HostPackReadinessState::LowDisk;
                                snap.reason_code = Some("insufficient_disk_space".to_owned());
                            } else if snap.metered_connection == MeteredConnectionState::Metered
                                && archive_bytes.is_none_or(|arch| resumable_bytes < arch)
                            {
                                snap.state = HostPackReadinessState::MeteredHold;
                                snap.reason_code = Some("metered_connection".to_owned());
                            } else {
                                snap.state = HostPackReadinessState::NotInstalledAuto;
                            }
                            // Fall through to Step 3 so terminal component intents (e.g. offline
                            // retry or failed download for this pin) project truthfully.
                        }
                        SpeechComponentStatus::EligibleMissing { .. } => {
                            return failed_runtime_snapshot(snap, "speech_runtime_missing");
                        }
                        SpeechComponentStatus::IntegrityFailed { code, .. }
                        | SpeechComponentStatus::Unpinned(code) => {
                            return failed_runtime_snapshot(snap, code);
                        }
                    }
                }
                None => {
                    return failed_integrity_snapshot(snap, "generation_dir_missing");
                }
            }
        } else {
            // Uninstalled pack: project transfer vs disk truthfully without failing clean journals.
            let status = probe.inspect_component_status(desc, Some(cache_root));
            // The one exception: the app lacks the helper it ships with, so no download would do.
            if runs_in_bundled_helper(desc)
                && !policy.is_suppressed(&demand.language_tag)
                && let SpeechComponentStatus::IntegrityFailed { code, .. } = status
            {
                return failed_runtime_snapshot(snap, code);
            }
            apply_component_transfer_and_disk(
                &mut snap.transfer,
                desc,
                &status,
                model_already_sealed,
            );
            if let SpeechComponentStatus::EligibleMissing {
                archive_bytes,
                resumable_bytes,
                disk_required_bytes,
            } = status
                && probe.installer().is_some()
                && snap.state == HostPackReadinessState::NotInstalledAuto
            {
                if model_already_sealed {
                    let helper_free = resolve_helper_free(snap.transfer.free_space_bytes);
                    snap.transfer.free_space_bytes = helper_free;
                    if disk_required_bytes > 0
                        && helper_free.is_some_and(|free| free < disk_required_bytes)
                    {
                        snap.state = HostPackReadinessState::LowDisk;
                        snap.reason_code = Some("insufficient_disk_space".to_owned());
                    } else if snap.metered_connection == MeteredConnectionState::Metered
                        && archive_bytes.is_none_or(|arch| resumable_bytes < arch)
                    {
                        snap.state = HostPackReadinessState::MeteredHold;
                        snap.reason_code = Some("metered_connection".to_owned());
                    }
                } else if let (Some(free), Some(req)) = (
                    snap.transfer.free_space_bytes,
                    snap.transfer.required_space_bytes,
                ) && req > 0
                    && free < req
                {
                    snap.state = HostPackReadinessState::LowDisk;
                    snap.reason_code = Some("insufficient_disk_space".to_owned());
                }
            }
        }
    }

    // 3. Project terminal component outcome (e.g. Offline / Busy / Failed / LowDisk / Metered)
    //    if no usable generation exists and this language is not suppressed.
    if snap.usable_generation.is_none()
        && !policy.is_suppressed(&demand.language_tag)
        && !matches!(
            snap.state,
            HostPackReadinessState::Downloading
                | HostPackReadinessState::Verifying
                | HostPackReadinessState::Suppressed
                | HostPackReadinessState::LowDisk
                | HostPackReadinessState::MeteredHold
        )
    {
        let store = read_component_intent_store_read_only(&manager.paths().state_root);
        if let Some(ent) = store
            .journals
            .get(&scope_intent_key(scope))
            .and_then(|j| j.get_for(&demand.family_id, &demand.language_tag))
            && !ent.cancelled
            && !ent.completed
            && intent_matches_active_pin(ent, runtime_probe)
            && let Some(t_state) = ent.terminal_state.as_deref()
        {
            let still_applies = match t_state {
                "metered_hold" => snap.metered_connection == MeteredConnectionState::Metered,
                "low_disk" => snap
                    .transfer
                    .free_space_bytes
                    .zip(snap.transfer.required_space_bytes)
                    .is_some_and(|(free, req)| free < req),
                _ => true,
            };
            if still_applies {
                snap.state = match t_state {
                    "metered_hold" => HostPackReadinessState::MeteredHold,
                    "low_disk" => HostPackReadinessState::LowDisk,
                    "offline_retrying" => HostPackReadinessState::OfflineRetrying,
                    _ => HostPackReadinessState::FailedRuntime,
                };
                snap.reason_code = ent.terminal_reason.clone();
            }
        }
    }

    snap
}

/// Resolve `(revision, verified_members)` for a leased generation TOCTOU-free while the OS
/// shared use lease pins `generation_dir`:
/// 1. `state.json` `fam.active`,
/// 2. `state.json` `fam.predecessor`,
/// 3. Pinned `<generation_dir>/.generation.json` parsed directly with `serde_json` (`schema == 1`,
///    plain non-symlink/non-reparse regular file `1..=65_536` B, matching `family_id` &
///    `descriptor_digest`, non-empty `revision`, valid non-empty `files[]`).
fn resolve_leased_generation_metadata(
    manager: &sp::HostSpeechPackManager,
    scope: &sp::JournalScope,
    family_id: &str,
    generation_id: &str,
    generation_dir: &Path,
) -> Option<(String, Vec<VerifiedPackMember>)> {
    if let Ok(state) = sp::policy::read_state_read_only(manager.paths())
        && let Some(fam) = state.journal(scope).and_then(|j| j.families.get(family_id))
    {
        for candidate in [fam.active.as_ref(), fam.predecessor.as_ref()]
            .into_iter()
            .flatten()
        {
            if candidate.descriptor_digest == generation_id
                && !candidate.revision.is_empty()
                && !candidate.members.is_empty()
            {
                let members = candidate
                    .members
                    .iter()
                    .map(|m| VerifiedPackMember {
                        filename: m.file.clone(),
                        size_bytes: m.size_bytes,
                        sha256: m.sha256.clone(),
                    })
                    .collect();
                return Some((candidate.revision.clone(), members));
            }
        }
    }

    // Fallback: pinned `<generation_dir>/.generation.json` via `serde_json`.
    let gen_json_path = generation_dir.join(".generation.json");
    let meta = fs::symlink_metadata(&gen_json_path).ok()?;
    if !meta.file_type().is_file()
        || is_reparse_or_symlink(&meta)
        || meta.len() == 0
        || meta.len() > MAX_GENERATION_JSON_BYTES
    {
        return None;
    }
    let bytes = fs::read(&gen_json_path).ok()?;
    let val: Value = serde_json::from_slice(&bytes).ok()?;
    if val.get("schema").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    let identity = val.get("identity")?.as_object()?;
    if identity.get("family_id").and_then(Value::as_str) != Some(family_id)
        || identity.get("descriptor_digest").and_then(Value::as_str) != Some(generation_id)
    {
        return None;
    }
    let revision = identity
        .get("revision")
        .and_then(Value::as_str)
        .filter(|r| !r.is_empty())?
        .to_owned();
    let files = val.get("files")?.as_array()?;
    if files.is_empty() {
        return None;
    }
    let mut members = Vec::with_capacity(files.len());
    for f in files {
        let obj = f.as_object()?;
        let filename = obj
            .get("file")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())?
            .to_owned();
        let sha256 = obj
            .get("sha256")
            .and_then(Value::as_str)
            .filter(|s| wire::is_valid_sha256_hex(s))?
            .to_owned();
        let size_bytes = obj
            .get("size_bytes")
            .and_then(Value::as_u64)
            .filter(|&n| n > 0)?;
        members.push(VerifiedPackMember {
            filename,
            size_bytes,
            sha256,
        });
    }
    Some((revision, members))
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
        shared_with_other_languages: s.shared_with_other_languages,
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
        shared_with_other_languages: false,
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
        shared_with_other_languages: false,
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
    use solstone_core_journal_config::speech_language::{
        SpeechSelectionInput, resolve_speech_language,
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

    fn test_offered_catalog() -> ReleaseCatalog {
        ReleaseCatalog::with_offered(&["te"])
    }

    #[test]
    fn ac1_installation_id_and_journal_scope_parity() {
        let tmp = TempDir::new().expect("tempdir");
        let home = tmp.path().join("home");
        let prefix = tmp.path().join("prefix");
        fs::create_dir_all(&home).expect("home");

        #[cfg(unix)]
        let (version_bin, binding_root) = {
            let bin = prefix.join("versions/2.0.105/bin");
            fs::create_dir_all(&bin).expect("version bin");
            std::os::unix::fs::symlink(prefix.join("versions/2.0.105"), prefix.join("current"))
                .expect("symlink current");
            (bin, prefix.clone())
        };
        #[cfg(windows)]
        let (version_bin, binding_root) = {
            let bin = prefix.join("bin");
            let share = prefix.join("share");
            fs::create_dir_all(&bin).expect("install bin");
            for anchor in [
                solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
                solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
                solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
            ] {
                let path = share.join(anchor);
                fs::create_dir_all(path.parent().expect("anchor parent")).expect("anchor dir");
                fs::write(&path, b"{}").expect("anchor file");
            }
            (bin, share)
        };

        let owner = OwnerBase::at_home(home, PlatformTag::current()).expect("owner base");

        // Unadopted shipped install layout: yields opaque root:<hex> carrying zero raw path text
        // (and on Unix, literal current/bin and dereferenced versions/.../bin match).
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
        #[cfg(unix)]
        let version_b_bin = {
            let bin = prefix_b.join("versions/2.0.105/bin");
            fs::create_dir_all(&bin).expect("version b bin");
            std::os::unix::fs::symlink(prefix_b.join("versions/2.0.105"), prefix_b.join("current"))
                .expect("symlink current b");
            bin
        };
        #[cfg(windows)]
        let version_b_bin = {
            let bin = prefix_b.join("bin");
            let share = prefix_b.join("share");
            fs::create_dir_all(&bin).expect("install b bin");
            for anchor in [
                solstone_core_journal::LAYOUT_BUNDLE_ANCHOR,
                solstone_core_journal::LAYOUT_LAYOUT_ANCHOR,
                solstone_core_journal::LAYOUT_TEMPLATE_ANCHOR,
            ] {
                let path = share.join(anchor);
                fs::create_dir_all(path.parent().expect("anchor b parent")).expect("anchor b dir");
                fs::write(&path, b"{}").expect("anchor b file");
            }
            bin
        };
        let unadopted_b =
            derive_speech_pack_installation_id_for_executable_dir(&version_b_bin, Some(&owner));
        assert!(unadopted_b.starts_with("root:"));
        assert_ne!(unadopted_b, unadopted_version);

        // Adopted binding returns exact 32-hex binding.id.as_hex() for the shipped install layout.
        let j_a = tmp.path().join("journal-a");
        let j_b = tmp.path().join("journal-b");
        fs::create_dir_all(&j_a).expect("ja");
        fs::create_dir_all(&j_b).expect("jb");
        let root_token = root_token_from_path(&binding_root).expect("root token");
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
        // A child that setup waits for asks while setup still holds the lock.
        let (answer, answered) = std::sync::mpsc::channel();
        let (bin, asker) = (version_bin.clone(), owner.clone());
        std::thread::spawn(move || {
            let _ = answer.send(installation_id_without_waiting(&bin, Some(&asker)));
        });
        assert_eq!(
            answered
                .recv_timeout(Duration::from_secs(20))
                .expect("an answer while setup holds the lock"),
            expected_hex
        );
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
                    activated_generation_digest: None,
                    pending_rollback_activation: None,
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
                test_offered_catalog(),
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
            let route = crate::speech_routing::evaluate_speech_route(
                &test_offered_catalog(),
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

    struct UnitMissingPlanInstaller;
    impl crate::speech_routing::native_runtime::HostSpeechComponentInstaller
        for UnitMissingPlanInstaller
    {
        fn inspect_missing(
            &self,
            pin: &crate::speech_routing::native_runtime::SpeechComponentPin,
            _data_root: &Path,
        ) -> crate::speech_routing::native_runtime::ComponentMissingPlan {
            crate::speech_routing::native_runtime::ComponentMissingPlan {
                resumable_bytes: 0,
                disk_required_bytes: pin.estimated_disk_required_bytes(0),
            }
        }
        fn ensure_installed(&self, _request: ComponentInstallRequest) -> ComponentInstallOutcome {
            ComponentInstallOutcome::Failed("unexpected_unit_install")
        }
    }

    fn seed_unit_sealed_pack(
        paths: &sp::SpeechPackPaths,
        scopes: &[&sp::JournalScope],
    ) -> (sp::SpeechPackCatalog, PathBuf) {
        let members = [
            ("weights.bin", "weights", b"synthetic-weights".as_slice()),
            ("te.onnx", "model_graph", b"synthetic-te".as_slice()),
            ("hi.onnx", "model_graph", b"synthetic-hi".as_slice()),
            ("tokens.txt", "tokenizer", b"0 <blk>\n".as_slice()),
            ("NOTICE.txt", "notice", b"notice\n".as_slice()),
        ];
        let mut toml = String::from(
            "schema = 1\nunit = \"speech-pack-indic-600m-ext2\"\nfamily_id = \"indic-600m-ext2\"\nrevision = \"r1\"\nupstream_repo = \"example/indic\"\nupstream_revision = \"rev-unit\"\nadapter = \"sherpa-nemo-ctc-v1\"\nhelper_protocol = \"speech-worker-v1\"\nsample_rate_hz = 16000\nmax_window_samples = 240000\nexpected_vocab_size = 5633\nexpected_subsampling_factor = 8\n\n[[profiles]]\nprofile_id = \"indic-600m-ext2-r1-te\"\nlanguage_tag = \"te\"\ngraph_member = \"te.onnx\"\n\n[[profiles]]\nprofile_id = \"indic-600m-ext2-r1-hi\"\nlanguage_tag = \"hi\"\ngraph_member = \"hi.onnx\"\n",
        );
        for (name, role, bytes) in members {
            toml.push_str(&format!(
                "\n[[members]]\nfilename = \"{name}\"\nrole = \"{role}\"\norigin_key = \"assets/speech-pack-indic-600m-ext2/r1/{name}\"\nsize_bytes = {}\nsha256 = \"{}\"\n",
                bytes.len(),
                wire::sha256_hex(bytes)
            ));
        }
        let desc = sp::FamilyDescriptor::from_toml_str(&toml).expect("valid descriptor");
        let pack_catalog = sp::SpeechPackCatalog::from_families(vec![desc.clone()]).expect("cat");
        let gen_inv = desc.to_artifact_generation().expect("artifact generation");
        let gen_dir = gen_inv.directory(&paths.generations_root());
        fs::create_dir_all(&gen_dir).expect("create gen dir");
        for (name, _, bytes) in members {
            fs::write(gen_dir.join(name), bytes).expect("write member");
        }
        fs::write(
            gen_dir.join(".generation.json"),
            serde_json::to_vec(&gen_inv).expect("gen json"),
        )
        .expect("write .generation.json");

        fs::create_dir_all(&paths.state_root).expect("create state_root");
        let pub_ref = sp::PublishedGenerationRef::from_descriptor(&desc, 1).expect("pub ref");
        let mut st = sp::RegistryState::default();
        for scope in scopes {
            let j = st.journal_mut(scope);
            for (tag, profile) in [
                ("te", sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID),
                ("hi", sp::INDIC_600M_EXT2_R1_HI_PROFILE_ID),
            ] {
                j.claims.insert(
                    tag.to_owned(),
                    sp::LanguageClaim {
                        family_id: desc.family_id.clone(),
                        profile_id: profile.to_owned(),
                        desired: true,
                        pending_target_digest: None,
                        operation_epoch: 1,
                        pending_allow_metered_once: false,
                        claim_epoch: 1,
                        activated_generation_digest: Some(pub_ref.descriptor_digest.clone()),
                        pending_rollback_activation: None,
                    },
                );
            }
            j.families.insert(
                desc.family_id.clone(),
                sp::JournalFamilyRecord {
                    active: Some(pub_ref.clone()),
                    published_epoch: 1,
                    notified_epoch: 1,
                    ..Default::default()
                },
            );
        }
        fs::write(
            paths.state_file(),
            serde_json::to_vec_pretty(&st).expect("state json"),
        )
        .expect("write state");
        (pack_catalog, gen_dir)
    }

    #[test]
    fn single_helper_verification_per_language_across_reads_failures_aliases_and_replacement() {
        let Some(target) = crate::speech_routing::host_speech_component_target() else {
            return;
        };
        let tmp = TempDir::new().expect("tempdir");
        let data_root = tmp.path().join("data");
        let cache_root = tmp.path().join("cache");
        let state_root = data_root.join("speech-packs");
        let journal_a = tmp.path().join("journal-a");
        let journal_b = tmp.path().join("journal-b");
        let cfg_te_str = r#"{"transcribe":{"language":"te"}}"#;
        setup_journal(&journal_a, Some(cfg_te_str));
        setup_journal(&journal_b, Some(cfg_te_str));

        let paths = sp::SpeechPackPaths::new(cache_root, state_root.clone());
        let scope_a = sp::JournalScope::from_journal_path("inst-u", &journal_a).expect("scope a");
        let scope_b = sp::JournalScope::from_journal_path("inst-u", &journal_b).expect("scope b");
        let (pack_catalog, gen_dir) = seed_unit_sealed_pack(&paths, &[&scope_a, &scope_b]);

        let (pin, comp_dir) = crate::speech_routing::native_runtime::tests::write_test_component(
            &data_root,
            target,
            vec![wire::AdapterKind::SherpaNemoCtcV1],
            Some(8_192),
        );
        let probe = Arc::new(NativeSpeechRuntimeProbe::with_pin(
            data_root.clone(),
            pin.clone(),
        ));
        let make_svc = |journal: &Path,
                        scope: sp::JournalScope,
                        rt_probe: Arc<NativeSpeechRuntimeProbe>,
                        pack_paths: sp::SpeechPackPaths| {
            let mut cfg = sp::HostSpeechPackConfig::new(pack_paths, scope, pack_catalog.clone());
            cfg.headroom_bytes = 0;
            LiveHostSpeechPackService::with_config_and_runtime_probe(
                journal.to_path_buf(),
                test_offered_catalog(),
                HostedSpeechCapabilities::production_default(),
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
                cfg,
                Some(rt_probe),
                false,
            )
        };
        let svc_a = make_svc(
            &journal_a,
            scope_a.clone(),
            Arc::clone(&probe),
            paths.clone(),
        );
        let svc_b = make_svc(&journal_b, scope_b, Arc::clone(&probe), paths.clone());

        let te = te_demand();
        let caps = HostedSpeechCapabilities::production_default();
        let te_catalog = test_offered_catalog();
        let dual_catalog = te_catalog.clone().with_language_release_state(
            "hi",
            solstone_core_journal_config::speech_language::ReleaseOfferState::Available,
        );
        let cfg_te: Map<String, Value> = serde_json::from_str(cfg_te_str).unwrap();

        // 1. Single helper verify per language across probe, Settings (1 for te, 2 for te+hi),
        //    Health/Home, Thinking, and second journal.
        let b = probe.installed_verification_count();
        let snap = svc_a.probe(&te);
        assert_eq!(snap.state, HostPackReadinessState::Ready);
        assert_eq!(snap.transfer.runtime_bytes, Some(0));
        assert!(snap.transfer.total_bytes_complete);
        assert_eq!(probe.installed_verification_count() - b, 1);

        let b = probe.installed_verification_count();
        let proj = crate::speech_routing::read_settings_speech_projections(
            &journal_a,
            Some(&cfg_te),
            &te_catalog,
            svc_a.as_ref(),
            &caps,
            std::env::consts::OS,
            std::env::consts::ARCH,
        );
        assert_eq!(proj.speech_language.unwrap()["readiness"]["state"], "ready");
        assert_eq!(proj.speech_packs.unwrap()["packs"][0]["state"], "ready");
        assert_eq!(probe.installed_verification_count() - b, 1);

        let b = probe.installed_verification_count();
        let _ = crate::speech_routing::read_settings_speech_projections(
            &journal_a,
            Some(&cfg_te),
            &dual_catalog,
            svc_a.as_ref(),
            &caps,
            std::env::consts::OS,
            std::env::consts::ARCH,
        );
        assert_eq!(probe.installed_verification_count() - b, 2);

        let b = probe.installed_verification_count();
        assert_eq!(
            crate::speech_routing::read_speech_packs_projection(
                &journal_a,
                Some(&cfg_te),
                &te_catalog,
                svc_a.as_ref(),
                &caps,
                std::env::consts::OS,
                std::env::consts::ARCH,
            )["items"][0]["state"],
            "ready"
        );
        assert_eq!(probe.installed_verification_count() - b, 1);

        let b = probe.installed_verification_count();
        let th = crate::speech_routing::read_thinking_speech_fallback(
            &cfg_te,
            &te_catalog,
            svc_a.as_ref(),
            std::env::consts::OS,
            std::env::consts::ARCH,
        );
        assert!(th.local_speech_available && th.local_speech_usable_now);
        assert_eq!(probe.installed_verification_count() - b, 1);

        let b = probe.installed_verification_count();
        assert_eq!(svc_b.probe(&te).state, HostPackReadinessState::Ready);
        assert_eq!(probe.installed_verification_count() - b, 1);

        // 2. Preserve upgrade-over-predecessor (+1) and Step-1 active progress (+0).
        let mut upg = snap.clone();
        upg.predecessor_usable = true;
        upg.rollback_available = true;
        upg.update_status = PackUpdateStatus::Failed;
        upg.upgrade_error_code = Some("network_timeout".to_owned());
        let b = probe.installed_verification_count();
        let upg_out = finalize_host_snapshot(
            svc_a.manager(),
            svc_a.scope(),
            None,
            Some(probe.as_ref()),
            None,
            &te,
            &JournalSpeechPackPolicy::default(),
            upg,
        );
        assert_eq!(probe.installed_verification_count() - b, 1);
        assert!(upg_out.predecessor_usable && upg_out.rollback_available);
        assert_eq!(upg_out.update_status, PackUpdateStatus::Failed);

        let jobs = ComponentJobCoordinator::default();
        jobs.insert_active(
            te.family_id.clone(),
            te.language_tag.clone(),
            ActiveComponentJob {
                operation_id: "op-unit-1".to_owned(),
                operation_epoch: 1,
                claim_epoch: 1,
                explicit_install: true,
                repair_corrupt: false,
                cancel: Arc::new(AtomicBool::new(false)),
                progress: Arc::new(Mutex::new(ComponentInstallProgress {
                    phase: ComponentInstallPhase::Downloading,
                    bytes_downloaded: 2_048,
                    archive_bytes: Some(8_192),
                    resumed_bytes: 1_024,
                })),
            },
        );
        let b = probe.installed_verification_count();
        let prog_out = finalize_host_snapshot(
            svc_a.manager(),
            svc_a.scope(),
            None,
            Some(probe.as_ref()),
            Some(&jobs),
            &te,
            &JournalSpeechPackPolicy::default(),
            snap.clone(),
        );
        assert_eq!(probe.installed_verification_count() - b, 0);
        assert_eq!(prog_out.state, HostPackReadinessState::Downloading);
        assert_eq!(prog_out.transfer.bytes_received, Some(2_048));

        // 3. Bad/missing generation dir, directory alias/overlap, and cache_root overlap.
        let with_gen = |path: PathBuf| {
            let mut s = snap.clone();
            s.usable_generation.as_mut().unwrap().host_bundle_path = Some(path);
            finalize_host_snapshot(
                svc_a.manager(),
                svc_a.scope(),
                None,
                Some(probe.as_ref()),
                None,
                &te,
                &JournalSpeechPackPolicy::default(),
                s,
            )
        };
        let file_gen = tmp.path().join("file-not-dir");
        fs::write(&file_gen, b"x").expect("write file_gen");
        for (path, exp_state, exp_code) in [
            (
                tmp.path().join("missing-gen"),
                HostPackReadinessState::FailedIntegrity,
                "generation_dir_missing",
            ),
            (
                file_gen,
                HostPackReadinessState::FailedIntegrity,
                "generation_dir_invalid",
            ),
            (
                comp_dir.clone(),
                HostPackReadinessState::FailedRuntime,
                "speech_runtime_roots_overlap",
            ),
            (
                comp_dir.join("notices"),
                HostPackReadinessState::FailedRuntime,
                "speech_runtime_roots_overlap",
            ),
            (
                data_root.clone(),
                HostPackReadinessState::FailedRuntime,
                "speech_runtime_roots_overlap",
            ),
        ] {
            let b = probe.installed_verification_count();
            let out = with_gen(path);
            assert_eq!(probe.installed_verification_count() - b, 1);
            assert_eq!(out.state, exp_state);
            assert_eq!(out.reason_code.as_deref(), Some(exp_code));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let sym_leaf = tmp.path().join("sym-gen-leaf");
            symlink(&gen_dir, &sym_leaf).expect("symlink leaf");
            assert_eq!(
                with_gen(sym_leaf).reason_code.as_deref(),
                Some("generation_dir_invalid")
            );
            let alias_parent = tmp.path().join("alias-comp-parent");
            symlink(comp_dir.parent().expect("comp parent"), &alias_parent)
                .expect("symlink parent");
            let b = probe.installed_verification_count();
            let alias_out = with_gen(alias_parent.join(comp_dir.file_name().expect("comp name")));
            assert_eq!(probe.installed_verification_count() - b, 1);
            assert_eq!(alias_out.state, HostPackReadinessState::FailedRuntime);
            assert_eq!(
                alias_out.reason_code.as_deref(),
                Some("speech_runtime_roots_overlap")
            );
        }
        let svc_overlap = make_svc(
            &journal_a,
            scope_a.clone(),
            Arc::clone(&probe),
            sp::SpeechPackPaths::new(comp_dir.clone(), state_root),
        );
        let ov = finalize_host_snapshot(
            svc_overlap.manager(),
            svc_overlap.scope(),
            None,
            Some(probe.as_ref()),
            None,
            &te,
            &JournalSpeechPackPolicy::default(),
            snap.clone(),
        );
        assert_eq!(ov.state, HostPackReadinessState::FailedRuntime);
        assert_eq!(
            ov.reason_code.as_deref(),
            Some("speech_runtime_roots_overlap")
        );

        // 4. Fresh use-lease, then tamper/restore/remove on disk -> immediate next read reflects change.
        let b = probe.installed_verification_count();
        drop(svc_a.acquire_generation_lease(&te).expect("fresh lease"));
        assert_eq!(probe.installed_verification_count() - b, 1);

        let worker_name = if cfg!(windows) {
            "solstone-speech-worker.exe"
        } else {
            "solstone-speech-worker"
        };
        let worker_path = comp_dir.join(worker_name);
        let orig = fs::read(&worker_path).expect("read worker");
        let mut bad = orig.clone();
        bad[0] ^= 0xff;
        fs::write(&worker_path, &bad).expect("tamper worker");
        let b = probe.installed_verification_count();
        assert_eq!(
            svc_a.probe(&te).state,
            HostPackReadinessState::FailedRuntime
        );
        assert_eq!(probe.installed_verification_count() - b, 1);
        assert_eq!(
            svc_a
                .acquire_generation_lease(&te)
                .expect_err("tampered lease")
                .state,
            HostPackReadinessState::FailedRuntime
        );
        fs::write(&worker_path, &orig).expect("restore worker");
        assert_eq!(svc_a.probe(&te).state, HostPackReadinessState::Ready);

        fs::remove_dir_all(&comp_dir).expect("remove comp dir");
        assert_eq!(
            svc_a.probe(&te).reason_code.as_deref(),
            Some("speech_runtime_missing")
        );
        let probe_inst = Arc::new(
            NativeSpeechRuntimeProbe::with_pin(data_root, pin)
                .with_installer(Arc::new(UnitMissingPlanInstaller)),
        );
        let svc_inst = make_svc(&journal_a, scope_a, Arc::clone(&probe_inst), paths);
        assert_eq!(
            svc_inst.probe(&te).state,
            HostPackReadinessState::NotInstalledAuto
        );
        let mut bad_gen = snap;
        bad_gen.usable_generation.as_mut().unwrap().host_bundle_path =
            Some(tmp.path().join("missing-under-eligible"));
        let elig_bad = finalize_host_snapshot(
            svc_inst.manager(),
            svc_inst.scope(),
            None,
            Some(probe_inst.as_ref()),
            None,
            &te,
            &JournalSpeechPackPolicy::default(),
            bad_gen,
        );
        assert_eq!(elig_bad.state, HostPackReadinessState::FailedIntegrity);
        assert_eq!(
            elig_bad.reason_code.as_deref(),
            Some("generation_dir_missing")
        );
        let _ = gen_dir;
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(feature = "runtime-fetch-test")]
    mod loopback_tests {
        mod cohere_coreml;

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
            requested: Arc<Mutex<Vec<String>>>,
            stalled: Arc<AtomicBool>,
            /// Send a held download one byte at a time, never the last, so it neither ends nor
            /// goes idle and only a cancel stops it.
            dripping: Arc<AtomicBool>,
            stop: Arc<AtomicBool>,
            handle: Option<thread::JoinHandle<()>>,
        }

        impl MiniOriginServer {
            fn start(files: BTreeMap<String, Vec<u8>>, stalled: bool) -> Self {
                let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
                listener.set_nonblocking(true).expect("nonblocking");
                let addr = listener.local_addr().expect("local addr");
                let request_count = Arc::new(AtomicUsize::new(0));
                let requested = Arc::new(Mutex::new(Vec::new()));
                let stalled_flag = Arc::new(AtomicBool::new(stalled));
                let dripping = Arc::new(AtomicBool::new(false));
                let stop = Arc::new(AtomicBool::new(false));

                let rc = Arc::clone(&request_count);
                let rq = Arc::clone(&requested);
                let sf = Arc::clone(&stalled_flag);
                let dr = Arc::clone(&dripping);
                let st = Arc::clone(&stop);
                let handle = thread::spawn(move || {
                    while !st.load(Ordering::Acquire) {
                        match listener.accept() {
                            Ok((mut stream, _)) => {
                                // BSD/macOS inherits O_NONBLOCK from the listener onto accepted
                                // sockets; restore blocking mode so reads honor the timeout.
                                let _ = stream.set_nonblocking(false);
                                let files_clone = files.clone();
                                let rc_c = Arc::clone(&rc);
                                let rq_c = Arc::clone(&rq);
                                let sf_c = Arc::clone(&sf);
                                let dr_c = Arc::clone(&dr);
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
                                    rq_c.lock().expect("lock requests").push(path.clone());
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
                                        let rest =
                                            body.get(partial_len..body.len().saturating_sub(1));
                                        let mut rest = rest.unwrap_or_default().chunks(1);
                                        while sf_c.load(Ordering::Acquire)
                                            && !st_c.load(Ordering::Acquire)
                                        {
                                            if dr_c.load(Ordering::Acquire)
                                                && let Some(byte) = rest.next()
                                            {
                                                let _ = stream.write_all(byte);
                                            }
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
                    requested,
                    stalled: stalled_flag,
                    dripping,
                    stop,
                    handle: Some(handle),
                }
            }

            fn requests(&self) -> usize {
                self.request_count.load(Ordering::Acquire)
            }

            /// The path of every request so far, in order.
            fn requested(&self) -> Vec<String> {
                self.requested.lock().expect("lock requests").clone()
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
                test_offered_catalog(),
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
            setup_journal(&journal, Some(r#"{"transcribe":{"language":"te"}}"#));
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
            setup_journal(&j1, Some(r#"{"transcribe":{"language":"te"}}"#));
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
            setup_journal(&j2, Some(r#"{"transcribe":{"language":"te"}}"#));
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
                        activated_generation_digest: None,
                        pending_rollback_activation: None,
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

        /// A journal's bus with one subscriber, on its own runtime thread so the synchronous
        /// `CallosumOneShotSender` never blocks the reactor.
        struct TestBus {
            received: mpsc::Receiver<CallosumEnvelope>,
            stop: Option<tokio::sync::oneshot::Sender<()>>,
            thread: Option<thread::JoinHandle<()>>,
        }

        impl TestBus {
            fn start(journal: &Path) -> Self {
                let health = journal.join("health");
                fs::create_dir_all(&health).expect("create health dir");
                let sock_path = health.join("callosum.sock");
                let (ready_tx, ready_rx) = mpsc::sync_channel::<()>(1);
                let (msg_tx, received) = mpsc::channel::<CallosumEnvelope>();
                let (stop, mut stop_rx) = tokio::sync::oneshot::channel::<()>();
                let thread = thread::spawn(move || {
                    #[cfg(windows)]
                    let _pipe_ns =
                        solstone_core_callosum::private_pipe::test_pipe_namespace(&sock_path);
                    let rt = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .expect("tokio rt");
                    rt.block_on(async move {
                        let server = solstone_core_callosum::CallosumSocketServer::bind(&sock_path)
                            .await
                            .expect("bind callosum server");
                        let mut sub = solstone_core_callosum::CallosumSocketConnection::new(
                            &sock_path,
                            serde_json::Map::new(),
                        );
                        sub.start();
                        tokio::time::timeout(Duration::from_secs(5), async {
                            while server.client_count() != 1 {
                                tokio::task::yield_now().await;
                            }
                        })
                        .await
                        .expect("subscriber connected");
                        let _ = ready_tx.send(());
                        loop {
                            tokio::select! {
                                _ = &mut stop_rx => break,
                                msg = sub.next_message() => {
                                    match msg {
                                        Some(line) => {
                                            let _ = msg_tx.send(line);
                                        }
                                        None => break,
                                    }
                                }
                            }
                        }
                        sub.stop().await;
                        drop(server);
                    });
                });
                ready_rx
                    .recv_timeout(Duration::from_secs(5))
                    .expect("callosum server ready");
                Self {
                    received,
                    stop: Some(stop),
                    thread: Some(thread),
                }
            }

            fn expect_demand(&self) {
                let got = self
                    .received
                    .recv_timeout(Duration::from_secs(2))
                    .expect("received callosum message");
                assert_eq!(got.tract, SPEECH_PACK_DEMAND_TRACT);
                assert_eq!(got.event, SPEECH_PACK_DEMAND_EVENT);
            }

            fn expect_no_demand(&self) {
                // A stopped bus also delivers nothing, so only the timeout counts.
                let got = self.received.recv_timeout(Duration::from_millis(120));
                assert!(
                    matches!(got, Err(mpsc::RecvTimeoutError::Timeout)),
                    "expected no speech.pack_demand envelope, got {got:?}"
                );
            }
        }

        impl Drop for TestBus {
            fn drop(&mut self) {
                if let Some(stop) = self.stop.take() {
                    let _ = stop.send(());
                }
                if let Some(thread) = self.thread.take() {
                    let _ = thread.join();
                }
            }
        }

        /// Counts transfer launches and attaches, which a job that exits before its first request
        /// would otherwise hide.
        fn count_job_launches(service: &LiveHostSpeechPackService) -> Arc<AtomicUsize> {
            let launches = Arc::new(AtomicUsize::new(0));
            let seen = Arc::clone(&launches);
            service
                .manager()
                .set_after_spawn_hook(Some(Arc::new(move || {
                    seen.fetch_add(1, Ordering::AcqRel);
                })));
            launches
        }

        #[test]
        fn ac5_worker_handoff_zero_artifacts_convey_resume_and_interrupt_upgrade_and_restore_fence()
        {
            let tmp = TempDir::new().expect("tempdir");
            let j1 = tmp.path().join("j1");
            setup_journal(&j1, Some(r#"{"transcribe":{"language":"te"}}"#));
            seed_waiting_intent(&j1, "clip1.wav", "te");

            let (toml_r1, files_r1) = make_test_recipe("r1", &vec![b'A'; 4096]);
            let server_r1 = MiniOriginServer::start(files_r1, false);
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let sink = Arc::new(RecordingWakeSink::new(false));

            // 1. The worker saves the request, signals once, and starts no transfer: no job, no
            // request, and none of cache_root / install.lock / job.json / .fetch/.
            let bus = TestBus::start(&j1);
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
            let worker_launches = count_job_launches(&worker);
            let w_snap = worker.ensure_demand(&demand, "claimant-w1");
            worker.manager().join_background_workers();
            assert_eq!(w_snap.state, HostPackReadinessState::NotInstalledAuto);
            assert!(w_snap.usable_generation.is_none());
            assert_eq!(worker_launches.load(Ordering::Acquire), 0);
            bus.expect_demand();
            bus.expect_no_demand();
            assert!(
                !cache.exists(),
                "worker mode must not create cache_root or install.lock"
            );
            assert!(worker.has_pending_target_for_language("te"));
            assert_eq!(server_r1.requests(), 0);
            drop(worker);

            // 2. Convey starts afterwards, reconciles, picks up pending demand, downloads r1, and
            // wakes clip1.wav!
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
            let host_launches = count_job_launches(&convey);
            let rep =
                reconcile_journal_speech_state(&convey, None, LockOptions::default()).unwrap();
            assert_eq!(rep.resumed_pending_transfers, 1);
            assert_eq!(host_launches.load(Ordering::Acquire), 1);
            convey.manager().join_background_workers();
            assert_eq!(convey.probe(&demand).state, HostPackReadinessState::Ready);
            assert_eq!(sink.count(), 1);

            // 3. Second journal uses worker_mode against ALREADY-SEALED local pack: 0 HTTP requests!
            let reqs_before = server_r1.requests();
            let j2 = tmp.path().join("j2");
            setup_journal(&j2, Some(r#"{"transcribe":{"language":"te"}}"#));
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
            setup_journal(&j3, Some(r#"{"transcribe":{"language":"te"}}"#));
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
        fn owner_cancel_of_a_worker_request_is_not_undone_by_the_next_worker() {
            let tmp = TempDir::new().expect("tempdir");
            let journal = tmp.path().join("journal");
            setup_journal(&journal, Some(r#"{"transcribe":{"language":"te"}}"#));
            seed_waiting_intent(&journal, "clip.wav", "te");
            let (toml, files) = make_test_recipe("r1", &vec![b'C'; 65_536]);
            let server = MiniOriginServer::start(files, true);
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let build = |worker_mode: bool| {
                build_service(
                    &journal,
                    &cache,
                    &state,
                    &toml,
                    &server.base_url,
                    false,
                    MeteredConnectionState::Unmetered,
                    worker_mode,
                    false,
                    Arc::new(RecordingWakeSink::new(false)),
                )
            };
            let demand = te_demand();
            let bus = TestBus::start(&journal);

            let _ = build(true).ensure_demand(&demand, "claimant-1");
            bus.expect_demand();

            // A host picks the saved request up; the owner cancels the running download.
            let host = build(false);
            let report =
                reconcile_journal_speech_state(&host, None, LockOptions::default()).unwrap();
            assert_eq!(report.resumed_pending_transfers, 1);
            let operation = host
                .probe(&demand)
                .operation_id
                .expect("running download has an operation id");
            let cancelled = host
                .cancel(host.journal_binding_id(), &demand, &operation)
                .expect("cancel");
            assert!(!cancelled.cancelled_update_only);
            server.stalled.store(false, Ordering::Release);
            host.manager().join_background_workers();
            let requests = server.requests();

            // The next recording asks again: suppressed, nothing saved, nothing signalled.
            let worker = build(true);
            let launches = count_job_launches(&worker);
            let snap = worker.ensure_demand(&demand, "claimant-2");
            assert_eq!(snap.state, HostPackReadinessState::Suppressed);
            assert!(!worker.has_pending_target_for_language("te"));
            assert_eq!(launches.load(Ordering::Acquire), 0);
            assert_eq!(server.requests(), requests);
            bus.expect_no_demand();
        }

        #[test]
        fn ac5_bounded_shutdown_stalled_resume_and_wake_retry() {
            let tmp = TempDir::new().expect("tempdir");
            let j = tmp.path().join("j-stall");
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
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
            let request_deadline = Instant::now() + Duration::from_secs(2);
            while server.request_count.load(Ordering::Acquire) == 0
                && Instant::now() < request_deadline
            {
                thread::sleep(Duration::from_millis(10));
            }
            assert!(
                server.request_count.load(Ordering::Acquire) > 0,
                "stalled install should have issued an HTTP request before bounded shutdown"
            );
            thread::sleep(Duration::from_millis(50));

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

        fn build_valid_onnx_graph(
            weights_name: &str,
            weights_len: u64,
            vocab_size: u32,
            subsampling: u32,
        ) -> Vec<u8> {
            fn varint(mut v: u64, out: &mut Vec<u8>) {
                loop {
                    let mut b = (v & 0x7f) as u8;
                    v >>= 7;
                    if v != 0 {
                        b |= 0x80;
                    }
                    out.push(b);
                    if v == 0 {
                        break;
                    }
                }
            }
            fn len_field(num: u32, payload: &[u8], out: &mut Vec<u8>) {
                varint(((num as u64) << 3) | 2, out);
                varint(payload.len() as u64, out);
                out.extend_from_slice(payload);
            }
            fn varint_field(num: u32, val: u64, out: &mut Vec<u8>) {
                varint((num as u64) << 3, out);
                varint(val, out);
            }
            fn kv(k: &str, v: &str) -> Vec<u8> {
                let mut out = Vec::new();
                len_field(1, k.as_bytes(), &mut out);
                len_field(2, v.as_bytes(), &mut out);
                out
            }

            let mut tensor = Vec::new();
            len_field(13, &kv("location", weights_name), &mut tensor);
            len_field(13, &kv("offset", "0"), &mut tensor);
            len_field(
                13,
                &kv("length", &weights_len.min(64).to_string()),
                &mut tensor,
            );
            varint_field(14, 1, &mut tensor);

            let mut graph = Vec::new();
            len_field(5, &tensor, &mut graph);

            let mut opset = Vec::new();
            varint_field(2, 17, &mut opset);

            let mut model = Vec::new();
            varint_field(1, 9, &mut model);
            len_field(7, &graph, &mut model);
            len_field(8, &opset, &mut model);
            len_field(14, &kv("vocab_size", &vocab_size.to_string()), &mut model);
            len_field(
                14,
                &kv("subsampling_factor", &subsampling.to_string()),
                &mut model,
            );
            model
        }

        fn make_onnx_test_recipe(
            revision: &str,
            weights: &[u8],
        ) -> (String, BTreeMap<String, Vec<u8>>) {
            let notice = sp::INDIC_600M_EXT2_R1_NOTICE_BYTES.to_vec();
            let tokens = b"0 <blk>\n1 a\n".to_vec();
            let graph = build_valid_onnx_graph(
                "indic-conformer-600m.int8.weights",
                weights.len() as u64,
                5633,
                8,
            );
            let unit = "speech-pack-indic-600m-ext2";
            let mut files = BTreeMap::new();
            files.insert(
                format!("assets/{unit}/{revision}/indic-conformer-600m.int8.weights"),
                weights.to_vec(),
            );
            files.insert(
                format!("assets/{unit}/{revision}/te.int8.onnx"),
                graph.clone(),
            );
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
max_window_samples = 240000
expected_vocab_size = 5633
expected_subsampling_factor = 8

[[profiles]]
profile_id = "indic-600m-ext2-r1-te"
language_tag = "te"
graph_member = "te.int8.onnx"

[[members]]
filename = "indic-conformer-600m.int8.weights"
role = "weights"
origin_key = "assets/{unit}/{revision}/indic-conformer-600m.int8.weights"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "te.int8.onnx"
role = "model_graph"
origin_key = "assets/{unit}/{revision}/te.int8.onnx"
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

        fn make_component_pin_and_files(
            archive_bytes: u64,
        ) -> (
            crate::speech_routing::native_runtime::SpeechComponentPin,
            Vec<u8>,
            Vec<u8>,
            Vec<u8>,
        ) {
            let target = crate::speech_routing::native_runtime::host_speech_component_target()
                .expect("desktop target");
            let worker_bytes = b"#!/bin/sh\n# mock worker binary v1\n".to_vec();
            let ort_bytes = b"mock-onnxruntime-library-bytes-v1".to_vec();
            let license_bytes = b"AGPL-3.0-only\n".to_vec();
            let notice_bytes = b"Third-party notices\n".to_vec();
            let source_bytes = b"Source directions\n".to_vec();
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let ort_name = if cfg!(windows) {
                "onnxruntime.dll"
            } else if cfg!(target_os = "macos") {
                "libonnxruntime.1.31.0.dylib"
            } else {
                "libonnxruntime.so.1.31.0"
            };
            let manifest = wire::SpeechComponentManifest {
                schema: wire::COMPONENT_MANIFEST_SCHEMA.to_owned(),
                component_id: "speech-worker-v1".to_owned(),
                target: target.to_owned(),
                helper_protocol: wire::HelperProtocol::SpeechWorkerV1,
                protocol_version: wire::PROTOCOL_VERSION,
                adapters: vec![wire::AdapterKind::SherpaNemoCtcV1],
                worker_version: "0.1.0".to_owned(),
                sherpa_onnx_version: "2.0.3".to_owned(),
                onnxruntime_version: "1.31.0".to_owned(),
                min_os: "test".to_owned(),
                compiler: "test".to_owned(),
                provider: "cpu".to_owned(),
                enabled_ops: "ctc".to_owned(),
                compressed_bytes: None,
                files: vec![
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::WorkerExecutable,
                        path: worker_name.to_owned(),
                        bytes: worker_bytes.len() as u64,
                        sha256: wire::sha256_hex(&worker_bytes),
                        executable: true,
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::OnnxRuntimeLibrary,
                        path: ort_name.to_owned(),
                        bytes: ort_bytes.len() as u64,
                        sha256: wire::sha256_hex(&ort_bytes),
                        executable: cfg!(windows),
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::License,
                        path: "notices/LICENSE.txt".to_owned(),
                        bytes: license_bytes.len() as u64,
                        sha256: wire::sha256_hex(&license_bytes),
                        executable: false,
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::ThirdPartyNotices,
                        path: "notices/THIRD-PARTY-NOTICES.txt".to_owned(),
                        bytes: notice_bytes.len() as u64,
                        sha256: wire::sha256_hex(&notice_bytes),
                        executable: false,
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::SourceDirections,
                        path: "notices/SOURCE-DIRECTIONS.txt".to_owned(),
                        bytes: source_bytes.len() as u64,
                        sha256: wire::sha256_hex(&source_bytes),
                        executable: false,
                    },
                ],
            };
            let manifest_bytes = serde_json::to_vec(&manifest).expect("manifest json");
            let pin =
                crate::speech_routing::native_runtime::SpeechComponentPin::from_manifest_json(
                    &manifest_bytes,
                )
                .expect("pin")
                .with_archive_pin(archive_bytes, wire::sha256_hex(b"mock-archive-payload"))
                .expect("archive pin");
            (pin, manifest_bytes, worker_bytes, ort_bytes)
        }

        fn write_valid_component_dir(
            data_root: &Path,
            pin: &crate::speech_routing::native_runtime::SpeechComponentPin,
            manifest_bytes: &[u8],
            worker_bytes: &[u8],
            ort_bytes: &[u8],
        ) -> PathBuf {
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let ort_name = if cfg!(windows) {
                "onnxruntime.dll"
            } else if cfg!(target_os = "macos") {
                "libonnxruntime.1.31.0.dylib"
            } else {
                "libonnxruntime.so.1.31.0"
            };
            let dir = pin.component_dir(data_root);
            fs::create_dir_all(dir.join("notices")).expect("notices dir");
            fs::write(dir.join(wire::COMPONENT_MANIFEST_FILENAME), manifest_bytes)
                .expect("write manifest");
            let worker_path = dir.join(worker_name);
            fs::write(&worker_path, worker_bytes).expect("write worker");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&worker_path, fs::Permissions::from_mode(0o755))
                    .expect("chmod worker");
            }
            fs::write(dir.join(ort_name), ort_bytes).expect("write ort");
            fs::write(dir.join("notices/LICENSE.txt"), b"AGPL-3.0-only\n").expect("license");
            fs::write(
                dir.join("notices/THIRD-PARTY-NOTICES.txt"),
                b"Third-party notices\n",
            )
            .expect("notices");
            fs::write(
                dir.join("notices/SOURCE-DIRECTIONS.txt"),
                b"Source directions\n",
            )
            .expect("source");
            dir
        }

        type GateSignal = Arc<(Mutex<bool>, std::sync::Condvar)>;
        type EnteredSignal = Arc<(Mutex<usize>, std::sync::Condvar)>;

        struct ScriptedComponentInstaller {
            manifest_bytes: Vec<u8>,
            worker_bytes: Vec<u8>,
            ort_bytes: Vec<u8>,
            resumable_bytes: std::sync::atomic::AtomicU64,
            calls: Mutex<Vec<bool>>, // records `repair_corrupt` per call
            return_busy: AtomicBool,
            gate: Mutex<Option<GateSignal>>,
            entered: Mutex<Option<EnteredSignal>>,
            emit_progress_bytes: std::sync::atomic::AtomicU64,
            ignore_cancel_and_install: AtomicBool,
            observed_cancels: Mutex<Vec<bool>>,
        }

        impl ScriptedComponentInstaller {
            fn new(manifest_bytes: Vec<u8>, worker_bytes: Vec<u8>, ort_bytes: Vec<u8>) -> Self {
                Self {
                    manifest_bytes,
                    worker_bytes,
                    ort_bytes,
                    resumable_bytes: std::sync::atomic::AtomicU64::new(0),
                    calls: Mutex::new(Vec::new()),
                    return_busy: AtomicBool::new(false),
                    gate: Mutex::new(None),
                    entered: Mutex::new(None),
                    emit_progress_bytes: std::sync::atomic::AtomicU64::new(0),
                    ignore_cancel_and_install: AtomicBool::new(false),
                    observed_cancels: Mutex::new(Vec::new()),
                }
            }

            fn call_count(&self) -> usize {
                self.calls.lock().unwrap().len()
            }
        }

        impl crate::speech_routing::native_runtime::HostSpeechComponentInstaller
            for ScriptedComponentInstaller
        {
            fn inspect_missing(
                &self,
                pin: &crate::speech_routing::native_runtime::SpeechComponentPin,
                _data_root: &Path,
            ) -> crate::speech_routing::native_runtime::ComponentMissingPlan {
                let resumed = self.resumable_bytes.load(Ordering::Acquire);
                crate::speech_routing::native_runtime::ComponentMissingPlan {
                    resumable_bytes: resumed,
                    disk_required_bytes: pin.estimated_disk_required_bytes(resumed),
                }
            }

            fn ensure_installed(
                &self,
                request: ComponentInstallRequest,
            ) -> ComponentInstallOutcome {
                self.calls.lock().unwrap().push(request.repair_corrupt);
                let prog_bytes = self.emit_progress_bytes.load(Ordering::Acquire);
                if prog_bytes > 0
                    && let Some(cb) = &request.on_progress
                {
                    cb(ComponentInstallProgress {
                        phase: ComponentInstallPhase::Downloading,
                        bytes_downloaded: prog_bytes,
                        archive_bytes: request.pin.runtime_transfer_bytes(),
                        resumed_bytes: self.resumable_bytes.load(Ordering::Acquire),
                    });
                }
                if let Some(entered) = self.entered.lock().unwrap().clone() {
                    let (lk, cv) = &*entered;
                    let mut n = lk.lock().unwrap();
                    *n += 1;
                    cv.notify_all();
                }
                if let Some(gate) = self.gate.lock().unwrap().clone() {
                    let (lk, cv) = &*gate;
                    let mut open = lk.lock().unwrap();
                    while !*open {
                        open = cv.wait(open).unwrap();
                    }
                }
                let was_cancelled = request.cancel.load(Ordering::Acquire);
                self.observed_cancels.lock().unwrap().push(was_cancelled);
                if was_cancelled && !self.ignore_cancel_and_install.load(Ordering::Acquire) {
                    return ComponentInstallOutcome::Cancelled;
                }
                if self.return_busy.load(Ordering::Acquire) {
                    return ComponentInstallOutcome::Busy;
                }
                let _ = write_valid_component_dir(
                    &request.data_root,
                    &request.pin,
                    &self.manifest_bytes,
                    &self.worker_bytes,
                    &self.ort_bytes,
                );
                let verified = request
                    .pin
                    .verify_installed_at(&request.data_root)
                    .expect("scripted installed component must verify");
                let arch = request.pin.runtime_transfer_bytes().unwrap_or(0);
                let resumed = self.resumable_bytes.load(Ordering::Acquire);
                ComponentInstallOutcome::Installed {
                    verified: Box::new(verified),
                    cache_hit: false,
                    network_bytes_transferred: arch.saturating_sub(resumed),
                }
            }
        }

        #[test]
        fn ac2_cold_transfer_oracle_and_distinct_transfer_vs_disk_math() {
            // 1. Exact cold-transfer oracle on compiled `indic-600m-ext2` r1 (660,680,214 B)
            //    for all three CLO-cleared Unix helper archive sizes + cached 0 B + partial remainder.
            let compiled = sp::SpeechPackCatalog::compiled().expect("compiled catalog");
            let desc = compiled
                .family(sp::INDIC_600M_EXT2_FAMILY_ID)
                .expect("compiled indic family");
            assert_eq!(desc.total_member_bytes(), 660_680_214);

            for (helper_bytes, expected_total) in [
                (10_852_023_u64, 671_532_237_u64), // linux-x86_64
                (9_845_790_u64, 670_526_004_u64),  // linux-aarch64
                (7_420_897_u64, 668_101_111_u64),  // macos-arm64
            ] {
                let mut tr = PackTransferEstimate {
                    model_bytes: Some(desc.model_bytes()),
                    notices_bytes: Some(desc.notices_bytes()),
                    required_space_bytes: Some(desc.total_member_bytes()),
                    ..Default::default()
                };
                let disk_req = helper_bytes + 35_000_000 + 16 * 1024 * 1024;
                apply_component_transfer_and_disk(
                    &mut tr,
                    desc,
                    &SpeechComponentStatus::EligibleMissing {
                        archive_bytes: Some(helper_bytes),
                        resumable_bytes: 0,
                        disk_required_bytes: disk_req,
                    },
                    false,
                );
                assert!(tr.total_bytes_complete);
                assert_eq!(tr.runtime_bytes, Some(helper_bytes));
                assert_eq!(tr.incremental_bytes, Some(expected_total));
                assert_eq!(tr.bytes_total, Some(expected_total));
                assert!(
                    tr.required_space_bytes.unwrap() > expected_total,
                    "unpacked disk requirement must stay strictly distinct from compressed wire transfer"
                );

                // Partial resumable helper of 2_000_000 B charges ONLY the remainder!
                let mut tr_partial = PackTransferEstimate {
                    model_bytes: Some(desc.model_bytes()),
                    notices_bytes: Some(desc.notices_bytes()),
                    required_space_bytes: Some(desc.total_member_bytes()),
                    ..Default::default()
                };
                apply_component_transfer_and_disk(
                    &mut tr_partial,
                    desc,
                    &SpeechComponentStatus::EligibleMissing {
                        archive_bytes: Some(helper_bytes),
                        resumable_bytes: 2_000_000,
                        disk_required_bytes: disk_req - 2_000_000,
                    },
                    false,
                );
                assert_eq!(tr_partial.resumable_bytes, 2_000_000);
                assert_eq!(
                    tr_partial.incremental_bytes,
                    Some(expected_total - 2_000_000)
                );
                assert_eq!(tr_partial.bytes_total, Some(expected_total));
            }

            // 2. Live probe projection on clean target vs cached helper + clean-journal negative twin.
            let tmp = TempDir::new().expect("tempdir");
            let j = tmp.path().join("j-oracle");
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            let state_root = data_root.join("speech-packs");
            let (pin, manifest_bytes, worker_bytes, ort_bytes) =
                make_component_pin_and_files(10_852_023);
            let installer = Arc::new(ScriptedComponentInstaller::new(
                manifest_bytes.clone(),
                worker_bytes.clone(),
                ort_bytes.clone(),
            ));
            let probe = Arc::new(
                NativeSpeechRuntimeProbe::with_pin(data_root.clone(), pin.clone()).with_installer(
                    Arc::clone(&installer)
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >,
                ),
            );
            let (toml, files) = make_onnx_test_recipe("r1", &vec![b'W'; 8192]);
            let desc_test = sp::FamilyDescriptor::from_toml_str(&toml).unwrap();
            let server = MiniOriginServer::start(files, false);
            let svc = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j,
                cache_root,
                state_root.clone(),
                "inst-oracle",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(probe),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let demand = te_demand();

            // Clean journal with missing component -> NotInstalledAuto (NEVER FailedRuntime!), 0 installer calls, 0 dirs created!
            let snap_missing = svc.probe(&demand);
            assert_eq!(snap_missing.state, HostPackReadinessState::NotInstalledAuto);
            assert_eq!(snap_missing.transfer.runtime_bytes, Some(10_852_023));
            assert_eq!(
                snap_missing.transfer.incremental_bytes,
                Some(desc_test.total_member_bytes() + 10_852_023)
            );
            assert!(
                snap_missing.transfer.required_space_bytes.unwrap()
                    > snap_missing.transfer.incremental_bytes.unwrap()
            );
            assert_eq!(installer.call_count(), 0);
            assert!(!data_root.exists());

            // With resumable helper partial of 1_000_000 B, incremental drops by 1_000_000 B.
            installer
                .resumable_bytes
                .store(1_000_000, Ordering::Release);
            let snap_partial = svc.probe(&demand);
            assert_eq!(
                snap_partial.transfer.incremental_bytes,
                Some(desc_test.total_member_bytes() + 10_852_023 - 1_000_000)
            );
            assert_eq!(snap_partial.transfer.resumable_bytes, 1_000_000);

            // With verified cached helper on disk, helper contributes 0 B incremental network bytes!
            let comp_dir = write_valid_component_dir(
                &data_root,
                &pin,
                &manifest_bytes,
                &worker_bytes,
                &ort_bytes,
            );
            let snap_cached = svc.probe(&demand);
            assert_eq!(snap_cached.state, HostPackReadinessState::NotInstalledAuto);
            assert_eq!(snap_cached.transfer.runtime_bytes, Some(0));
            assert_eq!(
                snap_cached.transfer.incremental_bytes,
                Some(desc_test.total_member_bytes())
            );

            // Clean-journal negative twin: even with a tampered component dir, clean uninstalled
            // journal probe still returns NotInstalledAuto (NOT FailedRuntime).
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let mut tampered = worker_bytes;
            tampered[0] ^= 0xff;
            fs::write(comp_dir.join(worker_name), &tampered).unwrap();
            let snap_clean_tampered = svc.probe(&demand);
            assert_eq!(
                snap_clean_tampered.state,
                HostPackReadinessState::NotInstalledAuto
            );
            assert!(!snap_clean_tampered.transfer.total_bytes_complete);
            assert_eq!(installer.call_count(), 0);
        }

        #[test]
        fn ac2_helper_installer_call_sites_cancel_restart_switch_and_two_journals() {
            let tmp = TempDir::new().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            let state_root = data_root.join("speech-packs");
            let (pin, manifest_bytes, worker_bytes, ort_bytes) =
                make_component_pin_and_files(10_852_023);
            let (toml, files) = make_onnx_test_recipe("r1", &vec![b'M'; 8192]);
            let server = MiniOriginServer::start(files, false);
            let demand = te_demand();

            // 1. Read-only, manual-only, and suppressed routes stay 100% side-effect free (0 installer calls).
            let inst_ro = Arc::new(ScriptedComponentInstaller::new(
                manifest_bytes.clone(),
                worker_bytes.clone(),
                ort_bytes.clone(),
            ));
            let probe_ro = Arc::new(
                NativeSpeechRuntimeProbe::with_pin(data_root.clone(), pin.clone()).with_installer(
                    Arc::clone(&inst_ro)
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >,
                ),
            );
            let j_manual = tmp.path().join("j-manual");
            setup_journal(
                &j_manual,
                Some(r#"{"transcribe":{"language":"te","speech_packs":{"auto_download":false}}}"#),
            );
            let svc_manual = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_manual,
                cache_root.clone(),
                state_root.clone(),
                "inst-b2",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe_ro)),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                svc_manual.ensure_demand(&demand, "c-manual").state,
                HostPackReadinessState::NotInstalledManual
            );
            assert_eq!(inst_ro.call_count(), 0);

            // 2. Short-lived worker_mode on EligibleMissing NEVER installs helper (0 calls); commits pending demand!
            let j_worker = tmp.path().join("j-worker");
            setup_journal(&j_worker, Some(r#"{"transcribe":{"language":"te"}}"#));
            let svc_worker = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_worker,
                cache_root.clone(),
                state_root.clone(),
                "inst-b2",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe_ro)),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                true,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let _ = svc_worker.ensure_demand(&demand, "worker-u1");
            assert_eq!(inst_ro.call_count(), 0);
            assert!(
                svc_worker.has_pending_target_for_language("te"),
                "worker_mode must commit durable pending demand for host coordinator"
            );
            assert_eq!(server.requests(), 0);

            // 3. Cancel during helper fetch + pre-660MB-model recheck (EVEN when helper finishes
            //    writing component bytes right as cancel arrives -> 0 model HTTP requests!).
            let j_cancel = tmp.path().join("j-cancel");
            setup_journal(&j_cancel, Some(r#"{"transcribe":{"language":"te"}}"#));
            let data_cancel = tmp.path().join("data-cancel");
            let cache_cancel = tmp.path().join("cache-cancel");
            let state_cancel = data_cancel.join("speech-packs");
            let inst_cancel = Arc::new(ScriptedComponentInstaller::new(
                manifest_bytes.clone(),
                worker_bytes.clone(),
                ort_bytes.clone(),
            ));
            let entered_cv = Arc::new((Mutex::new(0usize), std::sync::Condvar::new()));
            let gate_cv = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
            *inst_cancel.entered.lock().unwrap() = Some(Arc::clone(&entered_cv));
            *inst_cancel.gate.lock().unwrap() = Some(Arc::clone(&gate_cv));
            inst_cancel
                .emit_progress_bytes
                .store(4_000_000, Ordering::Release);
            // Force installer to return `Installed` even after cancel so we strictly prove our
            // post-helper 6-point recheck blocks the 660 MB model download!
            inst_cancel
                .ignore_cancel_and_install
                .store(true, Ordering::Release);
            let probe_cancel = Arc::new(
                NativeSpeechRuntimeProbe::with_pin(data_cancel.clone(), pin.clone())
                    .with_installer(Arc::clone(&inst_cancel)
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >),
            );
            let svc_cancel = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_cancel,
                cache_cancel,
                state_cancel,
                "inst-cancel",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(probe_cancel),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );

            let t0 = Instant::now();
            let snap_started = svc_cancel
                .install(svc_cancel.journal_binding_id(), &demand, false)
                .expect("immediate install response");
            assert!(
                t0.elapsed() < Duration::from_millis(500),
                "install must return immediately without holding L1-L5 during helper transfer"
            );
            assert_eq!(snap_started.state, HostPackReadinessState::Downloading);
            let op_id = snap_started
                .operation_id
                .clone()
                .expect("journal-bound component operation_id before helper I/O");
            assert!(op_id.starts_with("comp:"));

            // Wait until helper worker enters ensure_installed & emits live progress.
            {
                let (lk, cv) = &*entered_cv;
                let mut n = lk.lock().unwrap();
                while *n < 1 {
                    n = cv.wait(n).unwrap();
                }
            }
            let snap_prog = svc_cancel.probe(&demand);
            assert_eq!(snap_prog.state, HostPackReadinessState::Downloading);
            assert_eq!(snap_prog.transfer.bytes_received, Some(4_000_000));
            assert_eq!(snap_prog.operation_id.as_deref(), Some(op_id.as_str()));

            // Cancel during helper fetch!
            let cancelled = svc_cancel
                .cancel(svc_cancel.journal_binding_id(), &demand, &op_id)
                .expect("cancel during helper fetch");
            assert!(!cancelled.cancelled_update_only);

            // Release installer returning `Installed`: pre-660MB-model recheck MUST abort!
            {
                let (lk, cv) = &*gate_cv;
                *lk.lock().unwrap() = true;
                cv.notify_all();
            }
            svc_cancel.join_component_workers();
            svc_cancel.manager().join_background_workers();
            assert_eq!(
                server.requests(),
                0,
                "cancelled helper operation MUST NOT start 660 MB model transfer"
            );
            assert!(!svc_cancel.has_pending_target_for_language("te"));

            // 3b. Journal-switch mid-helper-fetch (Unix symlink target swap) + mid-fetch suppression
            //     -> post-helper recheck MUST abort with 0 model HTTP requests!
            {
                let j_real_1 = tmp.path().join("j-switch-real-1");
                let j_real_2 = tmp.path().join("j-switch-real-2");
                setup_journal(&j_real_1, Some(r#"{"transcribe":{"language":"te"}}"#));
                setup_journal(&j_real_2, Some(r#"{"transcribe":{"language":"te"}}"#));
                #[cfg(unix)]
                let j_active = {
                    let link = tmp.path().join("j-switch-active");
                    std::os::unix::fs::symlink(&j_real_1, &link).unwrap();
                    link
                };
                #[cfg(not(unix))]
                let j_active = j_real_1.clone();

                let data_sw = tmp.path().join("data-switch");
                let cache_sw = tmp.path().join("cache-switch");
                let state_sw = data_sw.join("speech-packs");
                let inst_sw = Arc::new(ScriptedComponentInstaller::new(
                    manifest_bytes.clone(),
                    worker_bytes.clone(),
                    ort_bytes.clone(),
                ));
                let entered_sw = Arc::new((Mutex::new(0usize), std::sync::Condvar::new()));
                let gate_sw = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
                *inst_sw.entered.lock().unwrap() = Some(Arc::clone(&entered_sw));
                *inst_sw.gate.lock().unwrap() = Some(Arc::clone(&gate_sw));
                let probe_sw = Arc::new(
                    NativeSpeechRuntimeProbe::with_pin(data_sw, pin.clone())
                        .with_installer(Arc::clone(&inst_sw)
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >),
                );
                let svc_sw = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                    j_active.clone(),
                    cache_sw,
                    state_sw,
                    "inst-switch",
                    test_offered_catalog(),
                    &toml,
                    &server.base_url,
                    true,
                    false,
                    Some(probe_sw),
                    Some(1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(RecordingWakeSink::new(false)),
                );
                let _ = svc_sw
                    .install(svc_sw.journal_binding_id(), &demand, false)
                    .expect("start switch install");
                {
                    let (lk, cv) = &*entered_sw;
                    let mut n = lk.lock().unwrap();
                    while *n < 1 {
                        n = cv.wait(n).unwrap();
                    }
                }
                #[cfg(unix)]
                {
                    fs::remove_file(&j_active).unwrap();
                    std::os::unix::fs::symlink(&j_real_2, &j_active).unwrap();
                    assert_ne!(
                        journal_binding_id_for(&j_active),
                        svc_sw.journal_binding_id()
                    );
                }
                #[cfg(not(unix))]
                {
                    fs::write(
                        j_active.join("config/journal.json"),
                        r#"{"transcribe":{"language":"te","speech_packs":{"suppressed_languages":["te"]}}}"#,
                    )
                    .unwrap();
                }
                {
                    let (lk, cv) = &*gate_sw;
                    *lk.lock().unwrap() = true;
                    cv.notify_all();
                }
                svc_sw.join_component_workers();
                svc_sw.manager().join_background_workers();
                assert_eq!(
                    server.requests(),
                    0,
                    "journal switch/suppression during helper fetch MUST NOT start 660 MB model transfer"
                );
            }

            // 4. Two independent journals sharing ONE HostSpeechComponentInstaller:
            //    Journal A cancels its op -> Journal B retains independent authority & completes to Ready!
            let data_two = tmp.path().join("data-two");
            let cache_two = tmp.path().join("cache-two");
            let state_two = data_two.join("speech-packs");
            let j_a = tmp.path().join("j-two-a");
            let j_b = tmp.path().join("j-two-b");
            setup_journal(&j_a, Some(r#"{"transcribe":{"language":"te"}}"#));
            setup_journal(&j_b, Some(r#"{"transcribe":{"language":"te"}}"#));
            let inst_two = Arc::new(ScriptedComponentInstaller::new(
                manifest_bytes.clone(),
                worker_bytes.clone(),
                ort_bytes.clone(),
            ));
            let entered_two = Arc::new((Mutex::new(0usize), std::sync::Condvar::new()));
            let gate_two = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
            *inst_two.entered.lock().unwrap() = Some(Arc::clone(&entered_two));
            *inst_two.gate.lock().unwrap() = Some(Arc::clone(&gate_two));
            let probe_two = Arc::new(
                NativeSpeechRuntimeProbe::with_pin(data_two.clone(), pin.clone()).with_installer(
                    Arc::clone(&inst_two)
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >,
                ),
            );
            let svc_a = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_a,
                cache_two.clone(),
                state_two.clone(),
                "inst-two",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe_two)),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let svc_b = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_b,
                cache_two.clone(),
                state_two.clone(),
                "inst-two",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe_two)),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let op_a = svc_a
                .install(svc_a.journal_binding_id(), &demand, false)
                .expect("start A")
                .operation_id
                .expect("op A");
            let op_b = svc_b
                .install(svc_b.journal_binding_id(), &demand, false)
                .expect("start B")
                .operation_id
                .expect("op B");
            assert_ne!(
                op_a, op_b,
                "sibling journals must mint distinct journal-bound op IDs"
            );
            {
                let (lk, cv) = &*entered_two;
                let mut n = lk.lock().unwrap();
                while *n < 2 {
                    n = cv.wait(n).unwrap();
                }
            }
            // Cancel ONLY Journal A!
            let _ = svc_a
                .cancel(svc_a.journal_binding_id(), &demand, &op_a)
                .expect("cancel A");
            {
                let (lk, cv) = &*gate_two;
                *lk.lock().unwrap() = true;
                cv.notify_all();
            }
            svc_a.join_component_workers();
            svc_b.join_component_workers();
            svc_a.manager().join_background_workers();
            svc_b.manager().join_background_workers();
            assert_eq!(
                svc_b.probe(&demand).state,
                HostPackReadinessState::Ready,
                "Journal B must complete independently after Journal A cancels"
            );
            assert_ne!(svc_a.probe(&demand).state, HostPackReadinessState::Ready);
            assert!(!svc_a.has_pending_target_for_language("te"));

            // 5. Integrity failure vs Busy vs explicit owner-authorized repair (repair_corrupt: true)
            //    + overlapping data_root/cache_root pre-download refusal!
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let comp_dir = pin.component_dir(&data_two);
            let mut tampered = worker_bytes.clone();
            tampered[0] ^= 0xff;
            fs::write(comp_dir.join(worker_name), &tampered).unwrap();

            let calls_before = inst_two.call_count();
            let j_auto = tmp.path().join("j-tampered-auto");
            setup_journal(&j_auto, Some(r#"{"transcribe":{"language":"te"}}"#));
            let svc_auto = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_auto.clone(),
                cache_two.clone(),
                state_two.clone(),
                "inst-two",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe_two)),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                svc_auto.ensure_demand(&demand, "auto-tampered").state,
                HostPackReadinessState::FailedRuntime
            );
            assert_eq!(
                inst_two.call_count(),
                calls_before,
                "auto ensure_demand must NEVER silently repair tampered runtime bytes"
            );

            // Explicit install while worker holds `.use.lock` -> Busy -> FailedRuntime("speech_runtime_busy")
            *inst_two.entered.lock().unwrap() = None;
            *inst_two.gate.lock().unwrap() = None;
            inst_two.return_busy.store(true, Ordering::Release);
            let _ = svc_auto
                .install(svc_auto.journal_binding_id(), &demand, false)
                .expect("start explicit repair");
            svc_auto.join_component_workers();
            let snap_busy = svc_auto.probe(&demand);
            assert_eq!(snap_busy.state, HostPackReadinessState::FailedRuntime);
            assert_eq!(
                snap_busy.reason_code.as_deref(),
                Some("speech_runtime_busy")
            );
            assert!(
                *inst_two.calls.lock().unwrap().last().unwrap(),
                "explicit install on tampered component passes repair_corrupt=true"
            );

            // Clear Busy -> explicit owner-authorized repair restores Ready!
            inst_two.return_busy.store(false, Ordering::Release);
            let _ = svc_auto
                .install(svc_auto.journal_binding_id(), &demand, false)
                .expect("retry explicit repair");
            svc_auto.join_component_workers();
            svc_auto.manager().join_background_workers();
            assert_eq!(svc_auto.probe(&demand).state, HostPackReadinessState::Ready);

            // Overlapping data_root/cache_root is refused pre-download without creating cache_root.
            let overlap_data = tmp.path().join("overlap-data");
            let overlap_cache =
                crate::speech_routing::native_runtime::speech_components_root(&overlap_data)
                    .join("nested-cache");
            let overlap_probe = Arc::new(
                NativeSpeechRuntimeProbe::with_pin(overlap_data.clone(), pin.clone())
                    .with_installer(Arc::clone(&inst_two)
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >),
            );
            let svc_overlap = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_auto,
                overlap_cache.clone(),
                overlap_data.join("speech-packs"),
                "inst-overlap",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(overlap_probe),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert!(matches!(
                svc_overlap.install(svc_overlap.journal_binding_id(), &demand, false),
                Err(SpeechPackControlError::Unavailable(ref c)) if c == "speech_runtime_roots_overlap"
            ));
            assert_eq!(
                svc_overlap.ensure_demand(&demand, "ov-u1").state,
                HostPackReadinessState::FailedRuntime
            );
            assert!(!overlap_cache.exists());

            // 6. Restart mid-helper-fetch resumes uncancelled durable intent in Step C (`repair_corrupt=false`)!
            let data_restart = tmp.path().join("data-restart");
            let cache_restart = tmp.path().join("cache-restart");
            let state_restart = data_restart.join("speech-packs");
            let j_restart = tmp.path().join("j-restart");
            setup_journal(&j_restart, Some(r#"{"transcribe":{"language":"te"}}"#));
            let inst_restart = Arc::new(ScriptedComponentInstaller::new(
                manifest_bytes,
                worker_bytes,
                ort_bytes,
            ));
            let probe_restart = Arc::new(
                NativeSpeechRuntimeProbe::with_pin(data_restart, pin).with_installer(Arc::clone(
                    &inst_restart,
                )
                    as Arc<
                        dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                    >),
            );
            let svc_restart = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_restart,
                cache_restart,
                state_restart.clone(),
                "inst-restart",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(probe_restart),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let sk = scope_intent_key(svc_restart.scope());
            mutate_component_intent_store(&state_restart, |st| {
                st.next_epoch = 7;
                st.journals.entry(sk).or_default().families.insert(
                    demand.family_id.clone(),
                    DurableComponentIntent {
                        language_tag: demand.language_tag.clone(),
                        family_id: demand.family_id.clone(),
                        profile_id: demand.profile_id.clone(),
                        operation_id: format_component_operation_id(
                            &svc_restart.scope().journal_id,
                            7,
                        ),
                        operation_epoch: 7,
                        claim_epoch: 7,
                        explicit_install: true,
                        allow_metered: false,
                        repair_corrupt: false,
                        cancelled: false,
                        completed: false,
                        manifest_sha256: None,
                        wake_pending: false,
                        terminal_state: None,
                        terminal_reason: None,
                    },
                );
            })
            .expect("seed durable component intent");
            let rep = reconcile_journal_speech_state(&svc_restart, None, LockOptions::default())
                .expect("reconcile restart");
            assert_eq!(rep.resumed_pending_transfers, 1);
            svc_restart.join_component_workers();
            svc_restart.manager().join_background_workers();
            assert_eq!(
                svc_restart.probe(&demand).state,
                HostPackReadinessState::Ready
            );
            assert_eq!(*inst_restart.calls.lock().unwrap(), vec![false]);
        }

        #[test]
        fn ac2_post_install_tamper_rollback_ordering_spin_free_wake_and_generation_json_fallback() {
            let tmp = TempDir::new().expect("tempdir");
            let data_root = tmp.path().join("data");
            let cache_root = tmp.path().join("cache");
            let state_root = data_root.join("speech-packs");
            let j = tmp.path().join("j-tamper");
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
            seed_waiting_intent(&j, "clip_wake.wav", "te");

            let (pin, manifest_bytes, worker_bytes, ort_bytes) =
                make_component_pin_and_files(10_852_023);
            let comp_dir = write_valid_component_dir(
                &data_root,
                &pin,
                &manifest_bytes,
                &worker_bytes,
                &ort_bytes,
            );
            let probe = Arc::new(NativeSpeechRuntimeProbe::with_pin(data_root, pin));

            let (toml_r1, files_r1) = make_onnx_test_recipe("r1", &vec![b'1'; 4096]);
            let (toml_r2, files_r2) = make_onnx_test_recipe("r2", &vec![b'2'; 4096]);
            let mut all_files = files_r1;
            all_files.extend(files_r2);
            let server = MiniOriginServer::start(all_files, false);
            let sink = Arc::new(RecordingWakeSink::new(false));
            let demand = te_demand();

            // 1. Install r1 (no predecessor yet).
            let svc_r1 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-tamper",
                test_offered_catalog(),
                &toml_r1,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe)),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::clone(&sink) as Arc<dyn SpeechWakeSink>,
            );
            let _ = svc_r1
                .install(svc_r1.journal_binding_id(), &demand, false)
                .expect("install r1");
            svc_r1.manager().join_background_workers();
            assert_eq!(svc_r1.probe(&demand).state, HostPackReadinessState::Ready);

            // Verify lease carries revision + verified_members, AND test TOCTOU-free `.generation.json`
            // fallback + negative twins!
            let lease_r1 = svc_r1.acquire_generation_lease(&demand).expect("lease r1");
            assert_eq!(lease_r1.generation.revision.as_deref(), Some("r1"));
            assert_eq!(lease_r1.generation.verified_members.len(), 4);
            let r1_gen_dir = lease_r1
                .generation
                .host_bundle_path
                .clone()
                .expect("r1 bundle path");
            let r1_digest = lease_r1.generation.generation_id.clone();
            drop(lease_r1);

            // Direct `.generation.json` fallback when `state.json` lacks this scope:
            let ghost_scope = sp::JournalScope::new("ghost-inst", "ghost-journal");
            let fallback = resolve_leased_generation_metadata(
                svc_r1.manager(),
                &ghost_scope,
                &demand.family_id,
                &r1_digest,
                &r1_gen_dir,
            )
            .expect(".generation.json fallback must resolve revision + members");
            assert_eq!(fallback.0, "r1");
            assert_eq!(fallback.1.len(), 4);

            // Negative twins on `.generation.json`:
            let bad_dir = tmp.path().join("bad-gen");
            fs::create_dir_all(&bad_dir).unwrap();
            assert!(
                resolve_leased_generation_metadata(
                    svc_r1.manager(),
                    &ghost_scope,
                    &demand.family_id,
                    &r1_digest,
                    &bad_dir
                )
                .is_none()
            );
            fs::write(bad_dir.join(".generation.json"), vec![b' '; 70_000]).unwrap();
            assert!(
                resolve_leased_generation_metadata(
                    svc_r1.manager(),
                    &ghost_scope,
                    &demand.family_id,
                    &r1_digest,
                    &bad_dir
                )
                .is_none()
            );
            fs::write(
                bad_dir.join(".generation.json"),
                serde_json::to_vec(&json!({"schema": 2, "identity": {"family_id": demand.family_id, "revision": "r1", "descriptor_digest": r1_digest}, "files": []})).unwrap(),
            ).unwrap();
            assert!(
                resolve_leased_generation_metadata(
                    svc_r1.manager(),
                    &ghost_scope,
                    &demand.family_id,
                    &r1_digest,
                    &bad_dir
                )
                .is_none()
            );
            fs::write(
                bad_dir.join(".generation.json"),
                serde_json::to_vec(&json!({"schema": 1, "identity": {"family_id": demand.family_id, "revision": "", "descriptor_digest": r1_digest}, "files": [{"file": "a", "sha256": wire::sha256_hex(b"a"), "size_bytes": 1}]})).unwrap(),
            ).unwrap();
            assert!(
                resolve_leased_generation_metadata(
                    svc_r1.manager(),
                    &ghost_scope,
                    &demand.family_id,
                    &r1_digest,
                    &bad_dir
                )
                .is_none()
            );
            #[cfg(unix)]
            {
                let sym_dir = tmp.path().join("sym-gen");
                fs::create_dir_all(&sym_dir).unwrap();
                std::os::unix::fs::symlink(
                    r1_gen_dir.join(".generation.json"),
                    sym_dir.join(".generation.json"),
                )
                .unwrap();
                assert!(
                    resolve_leased_generation_metadata(
                        svc_r1.manager(),
                        &ghost_scope,
                        &demand.family_id,
                        &r1_digest,
                        &sym_dir
                    )
                    .is_none()
                );
            }

            // 2. Rollback with NO predecessor returns RollbackUnavailable (409) BEFORE component I/O
            //    even when the component is tampered!
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let mut tampered = worker_bytes.clone();
            tampered[0] ^= 0xff;
            fs::write(comp_dir.join(worker_name), &tampered).unwrap();
            assert!(matches!(
                svc_r1.rollback(svc_r1.journal_binding_id(), &demand),
                Err(SpeechPackControlError::RollbackUnavailable)
            ));
            // Restore valid worker and upgrade r1 -> r2 (retaining r1 as predecessor).
            fs::write(comp_dir.join(worker_name), &worker_bytes).unwrap();
            let svc_r2 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root,
                state_root,
                "inst-tamper",
                test_offered_catalog(),
                &toml_r2,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe)),
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::clone(&sink) as Arc<dyn SpeechWakeSink>,
            );
            let _ = svc_r2
                .install(svc_r2.journal_binding_id(), &demand, false)
                .expect("upgrade r2");
            svc_r2.manager().join_background_workers();
            let ready_r2 = svc_r2.probe(&demand);
            assert_eq!(ready_r2.state, HostPackReadinessState::Ready);
            assert!(ready_r2.rollback_available);

            // 3. Tamper 1 byte of installed worker on Ready(r2) with retained r1:
            //    probe, ensure_demand, acquire_generation_lease ALL fail closed to FailedRuntime,
            //    rollback refuses BEFORE mutating state.json, and wake bridge stays spin-free!
            fs::write(comp_dir.join(worker_name), &tampered).unwrap();
            let demoted = svc_r2.probe(&demand);
            assert_eq!(demoted.state, HostPackReadinessState::FailedRuntime);
            assert!(demoted.usable_generation.is_none());
            assert!(!demoted.predecessor_usable);
            assert!(!demoted.rollback_available);
            assert_eq!(demoted.update_status, PackUpdateStatus::None);
            assert!(demoted.upgrade_error_code.is_none());
            assert_eq!(
                svc_r2.ensure_demand(&demand, "tamper-u1").state,
                HostPackReadinessState::FailedRuntime
            );
            let lease_err = svc_r2
                .acquire_generation_lease(&demand)
                .expect_err("lease must fail closed on tampered worker");
            assert_eq!(lease_err.state, HostPackReadinessState::FailedRuntime);

            let state_before_rb = fs::read(svc_r2.manager().paths().state_file()).unwrap();
            assert!(matches!(
                svc_r2.rollback(svc_r2.journal_binding_id(), &demand),
                Err(SpeechPackControlError::Unavailable(_))
            ));
            assert_eq!(
                fs::read(svc_r2.manager().paths().state_file()).unwrap(),
                state_before_rb,
                "tampered rollback must refuse BEFORE mutating state.json"
            );

            // Spin-free SpeechPackWakeBridge: seed a fresh waiting intent, bump
            // published_epoch > notified_epoch, reconcile -> assert 0 wakes, notified_epoch
            // unadvanced, and wake_retry_notify NOT armed!
            seed_waiting_intent(&j, "clip_wake_after_repair.wav", "te");
            let _ = sp::policy::update_state(svc_r2.manager().paths(), |st| {
                let fam = st
                    .journal_mut(svc_r2.scope())
                    .families
                    .get_mut(&demand.family_id)
                    .unwrap();
                fam.published_epoch += 1;
                Ok(())
            });
            let wakes_before = sink.count();
            let notify = svc_r2.wake_retry_notify();
            let rep_tampered =
                reconcile_journal_speech_state(&svc_r2, None, LockOptions::default()).unwrap();
            assert_eq!(rep_tampered.startup_reconcile_wakes, 0);
            assert_eq!(sink.count(), wakes_before);
            let st_tampered = sp::policy::read_state_read_only(svc_r2.manager().paths()).unwrap();
            let fam_tampered = st_tampered
                .journal(svc_r2.scope())
                .unwrap()
                .families
                .get(&demand.family_id)
                .unwrap();
            assert!(fam_tampered.published_epoch > fam_tampered.notified_epoch);
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
                .unwrap();
            let armed = rt.block_on(async {
                tokio::time::timeout(Duration::from_millis(50), notify.notified())
                    .await
                    .is_ok()
            });
            assert!(
                !armed,
                "SpeechPackWakeBridge must NOT arm wake_retry_notify on runtime failure (no hot-spin)"
            );

            // Restore valid worker -> reconcile delivers wake and advances notified_epoch!
            fs::write(comp_dir.join(worker_name), &worker_bytes).unwrap();
            let rep_ok =
                reconcile_journal_speech_state(&svc_r2, None, LockOptions::default()).unwrap();
            assert_eq!(rep_ok.startup_reconcile_wakes, 1);
            assert!(sink.count() > wakes_before);
            let st_ok = sp::policy::read_state_read_only(svc_r2.manager().paths()).unwrap();
            let fam_ok = st_ok
                .journal(svc_r2.scope())
                .unwrap()
                .families
                .get(&demand.family_id)
                .unwrap();
            assert_eq!(fam_ok.notified_epoch, fam_ok.published_epoch);

            // 4. Valid runtime + deleted predecessor_dir -> fails with integrity/rollback error,
            //    NEVER `speech_runtime_roots_overlap`, leaving state.json intact!
            fs::remove_dir_all(&r1_gen_dir).unwrap();
            let rb_err = svc_r2
                .rollback(svc_r2.journal_binding_id(), &demand)
                .expect_err("deleted predecessor must fail rollback");
            match rb_err {
                SpeechPackControlError::Unavailable(code) => {
                    assert_ne!(code, "speech_runtime_roots_overlap");
                }
                SpeechPackControlError::RollbackUnavailable => {}
                other => panic!("unexpected rollback error on deleted predecessor: {other:?}"),
            }
        }

        fn build_real_host_component_archive(
            manifest_bytes: &[u8],
            worker_name: &str,
            worker_bytes: &[u8],
            ort_name: &str,
            ort_bytes: &[u8],
        ) -> Vec<u8> {
            let entries: Vec<(&str, &[u8], bool)> = vec![
                (wire::COMPONENT_MANIFEST_FILENAME, manifest_bytes, false),
                (worker_name, worker_bytes, true),
                (ort_name, ort_bytes, cfg!(windows)),
                ("notices/LICENSE.txt", b"AGPL-3.0-only\n", false),
                (
                    "notices/THIRD-PARTY-NOTICES.txt",
                    b"Third-party notices\n",
                    false,
                ),
                (
                    "notices/SOURCE-DIRECTIONS.txt",
                    b"Source directions\n",
                    false,
                ),
            ];
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            {
                let mut tar_buf = Vec::new();
                {
                    let mut builder = tar::Builder::new(&mut tar_buf);
                    for (path, bytes, exec) in entries {
                        let mut hdr = tar::Header::new_ustar();
                        hdr.set_size(bytes.len() as u64);
                        hdr.set_entry_type(tar::EntryType::Regular);
                        hdr.set_mode(if exec { 0o755 } else { 0o644 });
                        hdr.set_cksum();
                        builder
                            .append_data(&mut hdr, path, bytes)
                            .expect("append tar entry");
                    }
                    builder.finish().expect("finish tar");
                }
                ruzstd::encoding::compress_to_vec(
                    tar_buf.as_slice(),
                    ruzstd::encoding::CompressionLevel::Fastest,
                )
            }
            #[cfg(windows)]
            {
                let mut cursor = std::io::Cursor::new(Vec::new());
                {
                    let mut writer = zip::ZipWriter::new(&mut cursor);
                    for (path, bytes, exec) in entries {
                        let opts = zip::write::SimpleFileOptions::default()
                            .compression_method(zip::CompressionMethod::Deflated)
                            .unix_permissions(if exec { 0o755 } else { 0o644 });
                        writer.start_file(path, opts).expect("start zip entry");
                        std::io::Write::write_all(&mut writer, bytes).expect("write zip entry");
                    }
                    writer.finish().expect("finish zip");
                }
                cursor.into_inner()
            }
        }

        #[test]
        fn ac2_end_to_end_empty_roots_real_component_installer_and_paired_leases() {
            let tmp = TempDir::new().expect("tempdir");
            let data_root = tmp.path().join("data");
            let state_root = data_root.join("speech-packs");
            let cache_root = tmp.path().join("cache");
            let j1 = tmp.path().join("j-real-comp-1");
            setup_journal(&j1, Some(r#"{"transcribe":{"language":"te"}}"#));
            let j2 = tmp.path().join("j-real-comp-2");
            setup_journal(&j2, Some(r#"{"transcribe":{"language":"te"}}"#));

            let weights = vec![0x66u8; 4096];
            let (toml, mut origin_files) = make_onnx_test_recipe("r1", &weights);
            let model_total_bytes: u64 = origin_files.values().map(|b| b.len() as u64).sum();
            let family = sp::FamilyDescriptor::from_toml_str(&toml).expect("family");

            let (base_pin, manifest_bytes, worker_bytes, ort_bytes) =
                make_component_pin_and_files(1);
            let target = crate::speech_routing::native_runtime::host_speech_component_target()
                .expect("desktop target");
            let ext = crate::speech_routing::native_runtime::expected_archive_extension_for_target(
                target,
            )
            .expect("archive ext");
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let ort_name = if cfg!(windows) {
                "onnxruntime.dll"
            } else if cfg!(target_os = "macos") {
                "libonnxruntime.1.31.0.dylib"
            } else {
                "libonnxruntime.so.1.31.0"
            };
            let archive_bytes_vec = build_real_host_component_archive(
                &manifest_bytes,
                worker_name,
                &worker_bytes,
                ort_name,
                &ort_bytes,
            );
            let archive_sha = wire::sha256_hex(&archive_bytes_vec);
            let archive_len = archive_bytes_vec.len() as u64;
            let comp_key =
                format!("assets/speech-worker-v1/{target}/speech-worker-v1-{target}{ext}");
            origin_files.insert(comp_key.clone(), archive_bytes_vec);

            let server = MiniOriginServer::start(origin_files, false);
            let loopback = solstone_core_artifact_download::RuntimeFetchLoopback {
                base_url: server.base_url.clone(),
                allowed_hosts: vec!["127.0.0.1".to_owned()],
                allow_http: true,
            };
            let handle = solstone_core_assets::runtime_fetch_handle_fixture(
                "speech-worker-v1",
                Box::leak(comp_key.into_boxed_str()),
                Box::leak(archive_sha.into_boxed_str()),
                archive_len,
            );
            let pin =
                crate::speech_routing::native_runtime::SpeechComponentPin::from_manifest_json(
                    &manifest_bytes,
                )
                .expect("pin")
                .with_fetch_handle(handle)
                .expect("attach handle");
            let real_installer = Arc::new(
                crate::speech_routing::native_runtime::SpeechComponentInstallerAdapter::with_loopback(
                    loopback,
                ),
            );
            let probe =
                Arc::new(
                    crate::speech_routing::native_runtime::NativeSpeechRuntimeProbe::with_pin(
                        data_root.clone(),
                        pin.clone(),
                    )
                    .with_installer(Arc::clone(&real_installer)
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >),
                );

            let svc1 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j1,
                cache_root.clone(),
                state_root.clone(),
                "inst-real-comp",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(Arc::clone(&probe)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)) as Arc<dyn SpeechWakeSink>,
            );
            let demand = te_demand();

            // 1. Clean empty roots: read-only probe creates ZERO dirs, spends 0 HTTP,
            //    and projects exact helper + model bytes with distinct disk requirement.
            let pre = svc1.probe(&demand);
            assert_eq!(pre.state, HostPackReadinessState::NotInstalledAuto);
            assert_eq!(
                pre.transfer.incremental_bytes,
                Some(archive_len + model_total_bytes)
            );
            assert!(
                pre.transfer.required_space_bytes > Some(archive_len + model_total_bytes),
                "disk requirement must exceed compressed wire transfer bytes"
            );
            assert!(!data_root.join("components").exists());
            assert!(!cache_root.exists());
            assert_eq!(server.requests(), 0);
            let _ = base_pin;

            // 2. Explicit install on empty host: returns journal-bound comp:* operation_id,
            //    downloads real .tar.zst/.zip via SpeechComponentInstallerAdapter, verifies &
            //    publishes component, then downloads & verifies ONNX model pack -> Ready!
            let started = svc1
                .install(svc1.journal_binding_id(), &demand, false)
                .expect("start real cold install");
            assert!(
                started
                    .operation_id
                    .as_deref()
                    .is_some_and(|op| op.starts_with("comp:")),
                "cold install must return journal-bound comp:* op id before helper I/O"
            );
            let deadline = Instant::now() + Duration::from_secs(10);
            while svc1.probe(&demand).state != HostPackReadinessState::Ready
                && Instant::now() < deadline
            {
                thread::sleep(Duration::from_millis(20));
            }
            assert!(svc1.shutdown_and_join_bounded(Duration::from_secs(5)));
            let ready = svc1.probe(&demand);
            assert_eq!(ready.state, HostPackReadinessState::Ready);
            assert!(ready.usable_generation.is_some());
            assert_eq!(ready.transfer.incremental_bytes, Some(0));
            assert_eq!(
                server.requests(),
                5,
                "expected exact 1 helper archive + 4 model member HTTP requests"
            );

            // 3. Acquire BOTH GenerationLease and real OS C2 ComponentUseLease:
            //    while held, exclusive C2 lock times out AND repair_corrupt returns Busy (0 HTTP).
            let gen_lease = svc1
                .acquire_generation_lease(&demand)
                .expect("generation lease");
            let (_verified, comp_guard) = probe
                .acquire_use_lease(&family, Some(&cache_root))
                .expect("real C2 component use lease");
            assert!(comp_guard.is_some());

            let c2_lock_target = data_root
                .join("components")
                .join("speech-worker")
                .join(".locks")
                .join(format!("{}.use", pin.manifest_sha256()));
            assert!(
                hold_lock(
                    &c2_lock_target,
                    LockOptions {
                        timeout: Duration::ZERO,
                        ..LockOptions::default()
                    },
                )
                .is_err(),
                "exclusive C2 lock must contend while ComponentUseLease is held"
            );

            // Tamper worker while C2 is held -> explicit repair refuses with Busy and 0 HTTP!
            let worker_path = pin.component_dir(&data_root).join(worker_name);
            let mut tampered = worker_bytes.clone();
            tampered[0] ^= 0xff;
            fs::write(&worker_path, &tampered).expect("tamper worker");
            let busy = crate::speech_routing::native_runtime::HostSpeechComponentInstaller::ensure_installed(
                real_installer.as_ref(),
                crate::speech_routing::native_runtime::ComponentInstallRequest {
                    pin: pin.clone(),
                    data_root: data_root.clone(),
                    cache_root: cache_root.clone(),
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: true,
                    additional_same_volume_disk_bytes: 0,
                    cancel: Arc::new(AtomicBool::new(false)),
                    on_progress: None,
                },
            );
            assert_eq!(
                busy,
                crate::speech_routing::native_runtime::ComponentInstallOutcome::Busy
            );
            assert_eq!(server.requests(), 5, "Busy repair must spend 0 HTTP");

            // Release both leases -> exclusive repair succeeds and restores valid component!
            drop(comp_guard);
            drop(gen_lease);
            let repaired = crate::speech_routing::native_runtime::HostSpeechComponentInstaller::ensure_installed(
                real_installer.as_ref(),
                crate::speech_routing::native_runtime::ComponentInstallRequest {
                    pin: pin.clone(),
                    data_root: data_root.clone(),
                    cache_root: cache_root.clone(),
                    is_metered: false,
                    allow_metered: false,
                    repair_corrupt: true,
                    additional_same_volume_disk_bytes: 0,
                    cancel: Arc::new(AtomicBool::new(false)),
                    on_progress: None,
                },
            );
            assert!(matches!(
                repaired,
                crate::speech_routing::native_runtime::ComponentInstallOutcome::Installed { .. }
            ));
            assert_eq!(server.requests(), 6);

            // 4. Second metered journal reuses verified helper & sealed model pack with 0 HTTP!
            let svc2 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j2,
                cache_root,
                state_root,
                "inst-real-comp",
                test_offered_catalog(),
                &toml,
                &server.base_url,
                true,
                false,
                Some(probe),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Metered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)) as Arc<dyn SpeechWakeSink>,
            );
            let j2_snap = svc2
                .install(svc2.journal_binding_id(), &demand, false)
                .expect("metered second journal should bind cached helper + sealed model");
            assert!(svc2.shutdown_and_join_bounded(Duration::from_secs(5)));
            assert_eq!(j2_snap.state, HostPackReadinessState::Ready);
            assert_eq!(
                server.requests(),
                6,
                "metered second journal on cached helper+model must spend 0 HTTP"
            );
        }

        #[test]
        fn reconciling_a_journal_with_no_waiting_speech_leaves_no_policy_lock_and_no_host_dirs() {
            for (label, catalog) in [
                ("nothing offered", ReleaseCatalog::dark()),
                (
                    "offered",
                    ReleaseCatalog::with_offered(
                        &solstone_core_journal_config::speech_language::OFFERED_LANGUAGE_TAGS,
                    ),
                ),
            ] {
                let tmp = tempfile::tempdir().expect("tempdir");
                let journal = tmp.path().join("journal");
                let cache_root = tmp.path().join("cache").join("speech-packs");
                let state_root = tmp.path().join("data").join("speech-packs");
                setup_journal(&journal, Some(r#"{"identity":{"language":"en-US"}}"#));
                // Its first transcription leaves this, and says nothing about a language.
                let intents = journal.join("config").join("speech-intent");
                std::fs::create_dir_all(&intents).unwrap();
                std::fs::write(intents.join(".shard-3.lock"), b"").unwrap();

                let service = LiveHostSpeechPackService::for_loopback_test(
                    journal.clone(),
                    cache_root.clone(),
                    state_root.clone(),
                    "inst-zero-footprint",
                    catalog,
                    sp::INDIC_600M_EXT2_R1_RECIPE_TOML,
                    "http://127.0.0.1:9",
                    true,
                    false,
                    Some(2 * 1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(RecordingWakeSink::new(false)) as Arc<dyn SpeechWakeSink>,
                );
                let report = reconcile_journal_speech_state(&service, None, LockOptions::default())
                    .expect("reconcile journal");
                assert!(service.shutdown_and_join_bounded(Duration::from_secs(5)));
                assert!(!report.aborted_corrupt_config, "{label}");
                assert!(
                    !journal
                        .join("health")
                        .join("speech-pack-policy.lock")
                        .exists(),
                    "{label}: must not create health/speech-pack-policy.lock"
                );
                assert!(!cache_root.exists(), "{label}: must not create cache_root");
                assert!(!state_root.exists(), "{label}: must not create state_root");
            }
        }

        fn make_dual_indic_onnx_test_recipe(
            revision: &str,
            weights: &[u8],
        ) -> (String, BTreeMap<String, Vec<u8>>, u64) {
            let notice = sp::INDIC_600M_EXT2_R1_NOTICE_BYTES.to_vec();
            let tokens = b"0 <blk>\n1 a\n".to_vec();
            let graph_te = build_valid_onnx_graph(
                "indic-conformer-600m.int8.weights",
                weights.len() as u64,
                5633,
                8,
            );
            let mut graph_hi = build_valid_onnx_graph(
                "indic-conformer-600m.int8.weights",
                weights.len() as u64,
                5633,
                8,
            );
            // Append an extra benign ModelProto doc_string field (field 10, wire type 2) so
            // te.int8.onnx and hi.int8.onnx have distinct SHA-256 digests like real r1 graphs.
            graph_hi.extend_from_slice(&[(10 << 3) | 2, 2, b'h', b'i']);
            let unit = "speech-pack-indic-600m-ext2";
            let mut files = BTreeMap::new();
            files.insert(
                format!("assets/{unit}/{revision}/indic-conformer-600m.int8.weights"),
                weights.to_vec(),
            );
            files.insert(
                format!("assets/{unit}/{revision}/te.int8.onnx"),
                graph_te.clone(),
            );
            files.insert(
                format!("assets/{unit}/{revision}/hi.int8.onnx"),
                graph_hi.clone(),
            );
            files.insert(
                format!("assets/{unit}/{revision}/tokens.txt"),
                tokens.clone(),
            );
            files.insert(
                format!("assets/{unit}/{revision}/NOTICE.txt"),
                notice.clone(),
            );
            let unique_bytes: u64 = files
                .values()
                .map(|b| (sha256_hex(b), b.len() as u64))
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .map(|(_, sz)| sz)
                .sum();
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
max_window_samples = 240000
expected_vocab_size = 5633
expected_subsampling_factor = 8

[[profiles]]
profile_id = "indic-600m-ext2-r1-te"
language_tag = "te"
graph_member = "te.int8.onnx"

[[profiles]]
profile_id = "indic-600m-ext2-r1-hi"
language_tag = "hi"
graph_member = "hi.int8.onnx"

[[members]]
filename = "indic-conformer-600m.int8.weights"
role = "weights"
origin_key = "assets/{unit}/{revision}/indic-conformer-600m.int8.weights"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "te.int8.onnx"
role = "model_graph"
origin_key = "assets/{unit}/{revision}/te.int8.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "hi.int8.onnx"
role = "model_graph"
origin_key = "assets/{unit}/{revision}/hi.int8.onnx"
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
                graph_te.len(),
                sha256_hex(&graph_te),
                graph_hi.len(),
                sha256_hex(&graph_hi),
                tokens.len(),
                sha256_hex(&tokens),
                notice.len(),
                sha256_hex(&notice),
            );
            (toml, files, unique_bytes)
        }

        fn telugu_and_hindi_catalog() -> ReleaseCatalog {
            ReleaseCatalog::with_offered(&["te", "hi"])
        }

        struct GatedOriginServer {
            base_url: String,
            stop: Arc<AtomicBool>,
            gate_open: Arc<AtomicBool>,
            gated_hits: Arc<std::sync::atomic::AtomicUsize>,
            total_hits: Arc<std::sync::atomic::AtomicUsize>,
            handle: Option<thread::JoinHandle<()>>,
        }

        impl GatedOriginServer {
            fn start(
                files: BTreeMap<String, Vec<u8>>,
                gated_key: String,
                initially_open: bool,
            ) -> Self {
                use std::io::{Read, Write};
                use std::net::TcpListener;
                use std::sync::atomic::AtomicUsize;

                let listener = TcpListener::bind("127.0.0.1:0").expect("bind gated origin");
                listener.set_nonblocking(true).expect("nonblocking");
                let addr = listener.local_addr().expect("local addr");
                let stop = Arc::new(AtomicBool::new(false));
                let gate_open = Arc::new(AtomicBool::new(initially_open));
                let gated_hits = Arc::new(AtomicUsize::new(0));
                let total_hits = Arc::new(AtomicUsize::new(0));
                let st = Arc::clone(&stop);
                let go = Arc::clone(&gate_open);
                let gh = Arc::clone(&gated_hits);
                let th = Arc::clone(&total_hits);
                let handle = thread::spawn(move || {
                    while !st.load(Ordering::Acquire) {
                        match listener.accept() {
                            Ok((mut stream, _)) => {
                                stream
                                    .set_nonblocking(false)
                                    .expect("blocking gated stream");
                                stream
                                    .set_read_timeout(Some(Duration::from_secs(2)))
                                    .expect("gated read timeout");
                                let files_c = files.clone();
                                let gated_c = gated_key.clone();
                                let st_c = Arc::clone(&st);
                                let go_c = Arc::clone(&go);
                                let gh_c = Arc::clone(&gh);
                                let th_c = Arc::clone(&th);
                                thread::spawn(move || {
                                    let mut buf = [0u8; 4096];
                                    let Ok(n) = stream.read(&mut buf) else {
                                        return;
                                    };
                                    let req = String::from_utf8_lossy(&buf[..n]);
                                    let path = req
                                        .lines()
                                        .next()
                                        .unwrap_or("")
                                        .split_whitespace()
                                        .nth(1)
                                        .unwrap_or("/")
                                        .trim_start_matches('/')
                                        .to_owned();
                                    th_c.fetch_add(1, Ordering::AcqRel);
                                    let Some(body) = files_c.get(&path) else {
                                        let _ = stream.write_all(
                                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                        );
                                        return;
                                    };
                                    if path == gated_c {
                                        gh_c.fetch_add(1, Ordering::AcqRel);
                                        let hdr = format!(
                                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                            body.len()
                                        );
                                        let _ = stream.write_all(hdr.as_bytes());
                                        let split = body.len().min(64);
                                        let _ = stream.write_all(&body[..split]);
                                        let _ = stream.flush();
                                        while !go_c.load(Ordering::Acquire)
                                            && !st_c.load(Ordering::Acquire)
                                        {
                                            thread::sleep(Duration::from_millis(10));
                                        }
                                        if st_c.load(Ordering::Acquire) {
                                            return;
                                        }
                                        let _ = stream.write_all(&body[split..]);
                                        let _ = stream.flush();
                                    } else {
                                        let hdr = format!(
                                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                            body.len()
                                        );
                                        let _ = stream.write_all(hdr.as_bytes());
                                        let _ = stream.write_all(body);
                                        let _ = stream.flush();
                                    }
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
                    stop,
                    gate_open,
                    gated_hits,
                    total_hits,
                    handle: Some(handle),
                }
            }

            fn wait_for_gated_hit(&self, expected: usize) {
                let deadline = std::time::Instant::now() + Duration::from_secs(10);
                while self.gated_hits.load(Ordering::Acquire) < expected {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "timed out waiting for gated helper archive request"
                    );
                    thread::sleep(Duration::from_millis(10));
                }
            }

            fn open_gate(&self) {
                self.gate_open.store(true, Ordering::Release);
            }

            fn gated_hits(&self) -> usize {
                self.gated_hits.load(Ordering::Acquire)
            }

            fn total_hits(&self) -> usize {
                self.total_hits.load(Ordering::Acquire)
            }
        }

        impl Drop for GatedOriginServer {
            fn drop(&mut self) {
                self.stop.store(true, Ordering::Release);
                self.gate_open.store(true, Ordering::Release);
                if let Some(h) = self.handle.take() {
                    let _ = h.join();
                }
            }
        }

        fn build_real_component_probe_and_origin(
            data_root: &Path,
            weights: &[u8],
            initially_open: bool,
        ) -> (
            String,
            u64,
            GatedOriginServer,
            Arc<crate::speech_routing::native_runtime::NativeSpeechRuntimeProbe>,
        ) {
            let (toml, mut origin_files, model_total_bytes) =
                make_dual_indic_onnx_test_recipe("r1", weights);
            let (_base_pin, manifest_bytes, worker_bytes, ort_bytes) =
                make_component_pin_and_files(1);
            let target = crate::speech_routing::native_runtime::host_speech_component_target()
                .expect("desktop target");
            let ext = crate::speech_routing::native_runtime::expected_archive_extension_for_target(
                target,
            )
            .expect("archive ext");
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let ort_name = if cfg!(windows) {
                "onnxruntime.dll"
            } else if cfg!(target_os = "macos") {
                "libonnxruntime.1.31.0.dylib"
            } else {
                "libonnxruntime.so.1.31.0"
            };
            let archive_bytes_vec = build_real_host_component_archive(
                &manifest_bytes,
                worker_name,
                &worker_bytes,
                ort_name,
                &ort_bytes,
            );
            let archive_sha = wire::sha256_hex(&archive_bytes_vec);
            let archive_len = archive_bytes_vec.len() as u64;
            let comp_key =
                format!("assets/speech-worker-v1/{target}/speech-worker-v1-{target}{ext}");
            origin_files.insert(comp_key.clone(), archive_bytes_vec);

            let server = GatedOriginServer::start(origin_files, comp_key.clone(), initially_open);
            let loopback = solstone_core_artifact_download::RuntimeFetchLoopback {
                base_url: server.base_url.clone(),
                allowed_hosts: vec!["127.0.0.1".to_owned()],
                allow_http: true,
            };
            let handle = solstone_core_assets::runtime_fetch_handle_fixture(
                "speech-worker-v1",
                Box::leak(comp_key.into_boxed_str()),
                Box::leak(archive_sha.into_boxed_str()),
                archive_len,
            );
            let pin =
                crate::speech_routing::native_runtime::SpeechComponentPin::from_manifest_json(
                    &manifest_bytes,
                )
                .expect("pin")
                .with_fetch_handle(handle)
                .expect("attach handle");
            let real_installer = Arc::new(
                crate::speech_routing::native_runtime::SpeechComponentInstallerAdapter::with_loopback(
                    loopback,
                ),
            );
            let probe = Arc::new(
                crate::speech_routing::native_runtime::NativeSpeechRuntimeProbe::with_pin(
                    data_root.to_path_buf(),
                    pin,
                )
                .with_installer(
                    real_installer
                        as Arc<
                            dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                        >,
                ),
            );
            (toml, model_total_bytes, server, probe)
        }

        fn wait_for_ready(svc: &LiveHostSpeechPackService, demand: &PackDemand) {
            let deadline = std::time::Instant::now() + Duration::from_secs(15);
            loop {
                if svc.probe(demand).state == HostPackReadinessState::Ready {
                    return;
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "timed out waiting for {} Ready (last={:?})",
                    demand.language_tag,
                    svc.probe(demand).state
                );
                thread::sleep(Duration::from_millis(20));
            }
        }

        #[test]
        fn shared_family_component_coalescing_isolation_and_live_reclaimable_wiring() {
            let te = PackDemand {
                language_tag: "te".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
            };
            let hi = PackDemand {
                language_tag: "hi".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_HI_PROFILE_ID.to_owned(),
            };
            let catalog = telugu_and_hindi_catalog();

            // 1. Live `shared_with_other_languages` + `read_settings_speech_projections` end-to-end
            //    wiring while BOTH te and hi are offered and unsuppressed.
            {
                let tmp = TempDir::new().expect("tempdir 1");
                let data_root = tmp.path().join("data");
                let state_root = data_root.join("speech-packs");
                let cache_root = tmp.path().join("cache");
                let j = tmp.path().join("j-reclaim");
                setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
                let (toml, model_total_bytes, server, probe) =
                    build_real_component_probe_and_origin(&data_root, &vec![0x51u8; 4096], true);
                let svc = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                    j.clone(),
                    cache_root,
                    state_root,
                    "inst-reclaim",
                    catalog.clone(),
                    &toml,
                    &server.base_url,
                    true,
                    false,
                    Some(probe),
                    Some(2 * 1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(RecordingWakeSink::new(false)),
                );
                let binding = svc.journal_binding_id().to_owned();
                let _ = svc.install(&binding, &te, false).expect("install te");
                wait_for_ready(&svc, &te);
                svc.join_component_workers();
                svc.manager().join_background_workers();

                let te_snap_single = svc.probe(&te);
                assert!(!te_snap_single.shared_with_other_languages);
                assert_eq!(te_snap_single.reclaimable_bytes, model_total_bytes);
                let cfg = read_journal_config(&j).unwrap().config.unwrap();
                let proj1 = crate::speech_routing::read_settings_speech_projections(
                    &j,
                    Some(&cfg),
                    &catalog,
                    svc.as_ref(),
                    &HostedSpeechCapabilities::production_default(),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                )
                .speech_packs
                .expect("speech_packs 1");
                let te_row1 = proj1["packs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["tag"] == "te")
                    .unwrap();
                assert_eq!(te_row1["shared_with_offered_tags"], json!(["hi"]));
                assert_eq!(
                    te_row1["reclaimable_bytes"], model_total_bytes,
                    "sole claimed te with offered unclaimed hi must report full reclaimable_bytes"
                );

                // Warm Hindi install: 0 extra origin requests, shared_with_other_languages flips true.
                let hits_before_hi = server.total_hits();
                let hi_snap = svc.install(&binding, &hi, false).expect("warm install hi");
                assert_eq!(hi_snap.state, HostPackReadinessState::Ready);
                assert_eq!(
                    server.total_hits(),
                    hits_before_hi,
                    "warm hi install after te must make 0 extra origin requests"
                );
                assert!(svc.probe(&te).shared_with_other_languages);
                assert!(svc.probe(&hi).shared_with_other_languages);
                let proj2 = crate::speech_routing::read_settings_speech_projections(
                    &j,
                    Some(&cfg),
                    &catalog,
                    svc.as_ref(),
                    &HostedSpeechCapabilities::production_default(),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                )
                .speech_packs
                .expect("speech_packs 2");
                for tag in ["te", "hi"] {
                    let row = proj2["packs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["tag"] == tag)
                        .unwrap();
                    assert_eq!(row["reclaimable_bytes"], 0);
                }

                // Removing hi reclaims 0 bytes, leaves te Ready, and restores te's reclaimable_bytes.
                let rm_hi = svc.remove(&binding, &hi).expect("remove hi");
                assert_eq!(rm_hi.reclaimed_bytes, 0);
                assert_eq!(svc.probe(&te).state, HostPackReadinessState::Ready);
                assert!(!svc.probe(&te).shared_with_other_languages);
                let proj3 = crate::speech_routing::read_settings_speech_projections(
                    &j,
                    Some(&cfg),
                    &catalog,
                    svc.as_ref(),
                    &HostedSpeechCapabilities::production_default(),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                )
                .speech_packs
                .expect("speech_packs 3");
                let te_row3 = proj3["packs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["tag"] == "te")
                    .unwrap();
                assert_eq!(te_row3["reclaimable_bytes"], model_total_bytes);
                assert!(svc.shutdown_and_join_bounded(Duration::from_secs(5)));
            }

            // 2. Positive-twin real C1 coalescing: concurrent te + hi cold installs issue exactly
            //    1 helper archive HTTP request, get distinct comp:* operation_ids, and both reach Ready.
            {
                let tmp = TempDir::new().expect("tempdir 2");
                let data_root = tmp.path().join("data");
                let state_root = data_root.join("speech-packs");
                let cache_root = tmp.path().join("cache");
                let j = tmp.path().join("j-coalesce-ok");
                setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
                let (toml, _, server, probe) =
                    build_real_component_probe_and_origin(&data_root, &vec![0x52u8; 4096], false);
                let svc = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                    j,
                    cache_root,
                    state_root,
                    "inst-coalesce-ok",
                    catalog.clone(),
                    &toml,
                    &server.base_url,
                    true,
                    false,
                    Some(probe),
                    Some(2 * 1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(RecordingWakeSink::new(false)),
                );
                let binding = svc.journal_binding_id().to_owned();
                let te_snap = svc.install(&binding, &te, false).expect("te start");
                server.wait_for_gated_hit(1);
                let te_op = te_snap.operation_id.clone().expect("te comp op");
                assert!(te_op.starts_with("comp:"));

                let hi_snap = svc.install(&binding, &hi, false).expect("hi start");
                let hi_op = hi_snap.operation_id.clone().expect("hi comp op");
                assert!(hi_op.starts_with("comp:"));
                assert_ne!(
                    te_op, hi_op,
                    "sibling languages must get distinct operation_ids"
                );

                // Allow hi's worker thread to join C1 coalescing before releasing the helper stream.
                thread::sleep(Duration::from_millis(80));
                server.open_gate();
                wait_for_ready(&svc, &te);
                wait_for_ready(&svc, &hi);
                svc.join_component_workers();
                svc.manager().join_background_workers();
                assert_eq!(
                    server.gated_hits(),
                    1,
                    "concurrent te + hi cold installs must fetch helper archive exactly once"
                );
                assert!(svc.shutdown_and_join_bounded(Duration::from_secs(5)));
            }

            // 3. Component-phase isolation & partial rollback: while te downloads helper,
            //    unclaimed/suppressed hi never leaks te's op, cancel/remove/rollback on hi never
            //    interrupts te, and te completes to Ready with 1 helper HTTP request.
            {
                let tmp = TempDir::new().expect("tempdir 3");
                let data_root = tmp.path().join("data");
                let state_root = data_root.join("speech-packs");
                let cache_root = tmp.path().join("cache");
                let j = tmp.path().join("j-comp-iso");
                setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
                let (toml, _, server, probe) =
                    build_real_component_probe_and_origin(&data_root, &vec![0x53u8; 4096], false);
                let svc = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                    j.clone(),
                    cache_root,
                    state_root,
                    "inst-comp-iso",
                    catalog.clone(),
                    &toml,
                    &server.base_url,
                    true,
                    false,
                    Some(probe),
                    Some(2 * 1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(RecordingWakeSink::new(false)),
                );
                let binding = svc.journal_binding_id().to_owned();
                let te_snap = svc.install(&binding, &te, false).expect("te start");
                server.wait_for_gated_hit(1);
                let te_op = te_snap.operation_id.clone().expect("te op");

                // Untouched hi probe must NOT show te's operation_id or Downloading.
                let hi_probe = svc.probe(&hi);
                assert_eq!(hi_probe.state, HostPackReadinessState::NotInstalledAuto);
                assert!(hi_probe.operation_id.is_none());

                // Cross-language cancel with te's op_id fails StaleOperation; remove("hi") spares te.
                assert_eq!(
                    svc.cancel(&binding, &hi, &te_op),
                    Err(SpeechPackControlError::StaleOperation)
                );
                let _ = svc.remove(&binding, &hi).expect("remove unclaimed hi");
                assert_eq!(svc.probe(&te).operation_id.as_deref(), Some(te_op.as_str()));

                // Concurrent hi install starts with distinct op_id, joins coalescing, then rolls back.
                let hi_started = svc.install(&binding, &hi, false).expect("hi start");
                let hi_op = hi_started.operation_id.clone().expect("hi op");
                assert_ne!(hi_op, te_op);

                // Even if hi has an active comp:* job, suppressing hi in config forces probe(&hi)
                // to Suppressed (never Downloading).
                setup_journal(
                    &j,
                    Some(
                        r#"{"transcribe":{"language":"te","speech_packs":{"auto_download":true,"suppressed_languages":["hi"]}}}"#,
                    ),
                );
                assert_eq!(svc.probe(&hi).state, HostPackReadinessState::Suppressed);
                setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));

                thread::sleep(Duration::from_millis(80));
                svc.rollback_uncommitted_install(&binding, &hi, &hi_started, false);
                assert!(
                    svc.pending_cold_cancel_receipts(&binding)
                        .expect("receipts")
                        .is_empty()
                );

                server.open_gate();
                wait_for_ready(&svc, &te);
                svc.join_component_workers();
                svc.manager().join_background_workers();
                assert_eq!(server.gated_hits(), 1);
                assert_eq!(svc.probe(&te).state, HostPackReadinessState::Ready);
                assert_eq!(
                    svc.probe(&hi).state,
                    HostPackReadinessState::NotInstalledAuto
                );
                assert!(svc.probe(&hi).usable_generation.is_none());
                assert!(
                    svc.pending_cold_cancel_receipts(&binding)
                        .expect("receipts after")
                        .is_empty()
                );
                assert!(svc.shutdown_and_join_bounded(Duration::from_secs(5)));
            }

            // 4. Terminal component failure & legacy bare-family_id isolation + reconcile resume.
            {
                let tmp = TempDir::new().expect("tempdir 4");
                let data_root = tmp.path().join("data");
                let state_root = data_root.join("speech-packs");
                let cache_root = tmp.path().join("cache");
                let j = tmp.path().join("j-legacy-iso");
                setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
                let (toml, _, server, probe) =
                    build_real_component_probe_and_origin(&data_root, &vec![0x54u8; 4096], true);
                let svc = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                    j,
                    cache_root,
                    state_root.clone(),
                    "inst-legacy-iso",
                    catalog.clone(),
                    &toml,
                    &server.base_url,
                    true,
                    false,
                    Some(probe),
                    Some(2 * 1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(RecordingWakeSink::new(false)),
                );
                let binding = svc.journal_binding_id().to_owned();
                let sk = scope_intent_key(svc.scope());
                let legacy_op = format_component_operation_id(&svc.scope().journal_id, 11);

                // Seed canonical terminal failure for te -> projects on te, NOT on hi.
                mutate_component_intent_store(&state_root, |st| {
                    st.next_epoch = 11;
                    st.journals
                        .entry(sk.clone())
                        .or_default()
                        .insert_for(DurableComponentIntent {
                            language_tag: "te".to_owned(),
                            family_id: te.family_id.clone(),
                            profile_id: te.profile_id.clone(),
                            operation_id: legacy_op.clone(),
                            operation_epoch: 11,
                            claim_epoch: 11,
                            explicit_install: true,
                            allow_metered: false,
                            repair_corrupt: false,
                            cancelled: false,
                            completed: false,
                            manifest_sha256: None,
                            wake_pending: false,
                            terminal_state: Some("offline_retrying".to_owned()),
                            terminal_reason: Some("network_unreachable".to_owned()),
                        });
                })
                .expect("seed canonical terminal");
                assert_eq!(
                    svc.probe(&te).state,
                    HostPackReadinessState::OfflineRetrying
                );
                assert_eq!(
                    svc.probe(&hi).state,
                    HostPackReadinessState::NotInstalledAuto
                );

                // Replace with legacy bare-family_id entry for te with failed_runtime -> projects
                // on te only; cancel/remove/insert on hi leave te's legacy entry undisturbed!
                mutate_component_intent_store(&state_root, |st| {
                    let j_ent = st.journals.entry(sk.clone()).or_default();
                    j_ent.families.clear();
                    j_ent.families.insert(
                        te.family_id.clone(),
                        DurableComponentIntent {
                            language_tag: "te".to_owned(),
                            family_id: te.family_id.clone(),
                            profile_id: te.profile_id.clone(),
                            operation_id: legacy_op.clone(),
                            operation_epoch: 11,
                            claim_epoch: 11,
                            explicit_install: true,
                            allow_metered: false,
                            repair_corrupt: false,
                            cancelled: false,
                            completed: false,
                            manifest_sha256: None,
                            wake_pending: false,
                            terminal_state: Some("failed_runtime".to_owned()),
                            terminal_reason: Some("archive_invalid".to_owned()),
                        },
                    );
                })
                .expect("seed legacy terminal");
                assert_eq!(svc.probe(&te).state, HostPackReadinessState::FailedRuntime);
                assert_eq!(
                    svc.probe(&hi).state,
                    HostPackReadinessState::NotInstalledAuto
                );
                assert_eq!(
                    svc.cancel(&binding, &hi, &legacy_op),
                    Err(SpeechPackControlError::StaleOperation)
                );
                let _ = svc.remove(&binding, &hi).expect("remove hi over legacy te");
                mutate_component_intent_store(&state_root, |st| {
                    st.journals
                        .entry(sk.clone())
                        .or_default()
                        .insert_for(DurableComponentIntent {
                            language_tag: "hi".to_owned(),
                            family_id: hi.family_id.clone(),
                            profile_id: hi.profile_id.clone(),
                            operation_id: format_component_operation_id(
                                &svc.scope().journal_id,
                                12,
                            ),
                            operation_epoch: 12,
                            claim_epoch: 12,
                            explicit_install: true,
                            allow_metered: false,
                            repair_corrupt: false,
                            cancelled: true,
                            completed: false,
                            manifest_sha256: None,
                            wake_pending: false,
                            terminal_state: None,
                            terminal_reason: None,
                        });
                })
                .expect("insert hi alongside legacy te");
                assert_eq!(svc.probe(&te).state, HostPackReadinessState::FailedRuntime);

                // Clear te's terminal error so reconcile_journal_speech_state resumes legacy te -> Ready.
                mutate_component_intent_store(&state_root, |st| {
                    let ent = st
                        .journals
                        .get_mut(&sk)
                        .and_then(|j| j.get_mut_for(&te.family_id, "te"))
                        .expect("legacy te preserved");
                    ent.terminal_state = None;
                    ent.terminal_reason = None;
                })
                .expect("clear legacy terminal");
                let rep =
                    reconcile_journal_speech_state(&svc, None, LockOptions::default()).unwrap();
                assert_eq!(rep.resumed_pending_transfers, 1);
                wait_for_ready(&svc, &te);
                svc.join_component_workers();
                svc.manager().join_background_workers();
                assert_eq!(svc.probe(&te).state, HostPackReadinessState::Ready);
                assert_eq!(
                    svc.probe(&hi).state,
                    HostPackReadinessState::NotInstalledAuto
                );
                assert!(svc.shutdown_and_join_bounded(Duration::from_secs(5)));
            }

            // 5. `on_auto_download_changed(binding, false)` with `auto_download: false` persisted
            //    on disk pauses automatic hi while preserving (a) explicit te AND (b) auto-upgraded-to-explicit te.
            for upgrade_auto_te in [false, true] {
                let tmp = TempDir::new().expect("tempdir 5");
                let data_root = tmp.path().join("data");
                let state_root = data_root.join("speech-packs");
                let cache_root = tmp.path().join("cache");
                let j = tmp.path().join("j-auto-pause");
                setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
                let (toml, _, server, probe) =
                    build_real_component_probe_and_origin(&data_root, &vec![0x55u8; 4096], false);
                let svc = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                    j.clone(),
                    cache_root,
                    state_root,
                    "inst-auto-pause",
                    catalog.clone(),
                    &toml,
                    &server.base_url,
                    true,
                    false,
                    Some(probe),
                    Some(2 * 1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(RecordingWakeSink::new(false)),
                );
                let binding = svc.journal_binding_id().to_owned();
                if upgrade_auto_te {
                    let auto_te = svc.ensure_demand(&te, "claimant-te-auto");
                    assert!(
                        auto_te
                            .operation_id
                            .as_deref()
                            .is_some_and(|s| s.starts_with("comp:"))
                    );
                    server.wait_for_gated_hit(1);
                    let upgraded = svc
                        .install(&binding, &te, false)
                        .expect("upgrade te to explicit");
                    assert_eq!(upgraded.operation_id, auto_te.operation_id);
                } else {
                    let _ = svc.install(&binding, &te, false).expect("explicit te");
                    server.wait_for_gated_hit(1);
                }
                let auto_hi = svc.ensure_demand(&hi, "claimant-hi-auto");
                assert!(
                    auto_hi
                        .operation_id
                        .as_deref()
                        .is_some_and(|s| s.starts_with("comp:"))
                );
                thread::sleep(Duration::from_millis(60));

                // Persist auto_download: false BEFORE calling on_auto_download_changed so post-helper
                // handoff actually proves durable explicit_install == true!
                setup_journal(
                    &j,
                    Some(
                        r#"{"transcribe":{"language":"te","speech_packs":{"auto_download":false,"suppressed_languages":[]}}}"#,
                    ),
                );
                svc.on_auto_download_changed(&binding, false);
                server.open_gate();
                wait_for_ready(&svc, &te);
                svc.join_component_workers();
                svc.manager().join_background_workers();

                assert_eq!(
                    svc.probe(&te).state,
                    HostPackReadinessState::Ready,
                    "upgrade_auto_te={upgrade_auto_te}: explicit te must complete to Ready"
                );
                assert_eq!(
                    svc.probe(&hi).state,
                    HostPackReadinessState::NotInstalledManual,
                    "upgrade_auto_te={upgrade_auto_te}: automatic hi must be paused"
                );
                assert!(svc.probe(&hi).usable_generation.is_none());
                assert!(svc.shutdown_and_join_bounded(Duration::from_secs(5)));
            }
        }

        fn build_versioned_component_archive_and_pin(
            version_tag: &str,
            adapters: Vec<wire::AdapterKind>,
        ) -> (
            crate::speech_routing::native_runtime::SpeechComponentPin,
            String,
            Vec<u8>,
            Vec<u8>,
            Vec<u8>,
            Vec<u8>,
        ) {
            let target = crate::speech_routing::native_runtime::host_speech_component_target()
                .expect("desktop target");
            let ext = crate::speech_routing::native_runtime::expected_archive_extension_for_target(
                target,
            )
            .expect("archive ext");
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let ort_name = if cfg!(windows) {
                "onnxruntime.dll"
            } else if cfg!(target_os = "macos") {
                "libonnxruntime.1.31.0.dylib"
            } else {
                "libonnxruntime.so.1.31.0"
            };
            let worker_bytes =
                format!("#!/bin/sh\n# mock worker binary {version_tag}\n").into_bytes();
            let ort_bytes = format!("mock-onnxruntime-library-bytes-{version_tag}").into_bytes();
            let license_bytes = b"AGPL-3.0-only\n".to_vec();
            let notice_bytes = b"Third-party notices\n".to_vec();
            let source_bytes = b"Source directions\n".to_vec();
            let manifest = wire::SpeechComponentManifest {
                schema: wire::COMPONENT_MANIFEST_SCHEMA.to_owned(),
                component_id: format!("speech-worker-{version_tag}"),
                target: target.to_owned(),
                helper_protocol: wire::HelperProtocol::SpeechWorkerV1,
                protocol_version: wire::PROTOCOL_VERSION,
                adapters,
                worker_version: format!("0.2.{version_tag}"),
                sherpa_onnx_version: "2.0.3".to_owned(),
                onnxruntime_version: "1.31.0".to_owned(),
                min_os: "test".to_owned(),
                compiler: "test".to_owned(),
                provider: "cpu".to_owned(),
                enabled_ops: "ctc".to_owned(),
                compressed_bytes: None,
                files: vec![
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::WorkerExecutable,
                        path: worker_name.to_owned(),
                        bytes: worker_bytes.len() as u64,
                        sha256: wire::sha256_hex(&worker_bytes),
                        executable: true,
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::OnnxRuntimeLibrary,
                        path: ort_name.to_owned(),
                        bytes: ort_bytes.len() as u64,
                        sha256: wire::sha256_hex(&ort_bytes),
                        executable: cfg!(windows),
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::License,
                        path: "notices/LICENSE.txt".to_owned(),
                        bytes: license_bytes.len() as u64,
                        sha256: wire::sha256_hex(&license_bytes),
                        executable: false,
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::ThirdPartyNotices,
                        path: "notices/THIRD-PARTY-NOTICES.txt".to_owned(),
                        bytes: notice_bytes.len() as u64,
                        sha256: wire::sha256_hex(&notice_bytes),
                        executable: false,
                    },
                    wire::ComponentMember {
                        role: wire::ComponentMemberRole::SourceDirections,
                        path: "notices/SOURCE-DIRECTIONS.txt".to_owned(),
                        bytes: source_bytes.len() as u64,
                        sha256: wire::sha256_hex(&source_bytes),
                        executable: false,
                    },
                ],
            };
            let manifest_bytes = serde_json::to_vec_pretty(&manifest).expect("encode manifest");
            let archive_bytes = build_real_host_component_archive(
                &manifest_bytes,
                worker_name,
                &worker_bytes,
                ort_name,
                &ort_bytes,
            );
            let archive_sha = wire::sha256_hex(&archive_bytes);
            let archive_len = archive_bytes.len() as u64;
            let comp_key = format!(
                "assets/speech-worker-{version_tag}/{target}/speech-worker-{version_tag}-{target}{ext}"
            );
            let handle = solstone_core_assets::runtime_fetch_handle_fixture(
                Box::leak(format!("speech-worker-{version_tag}").into_boxed_str()),
                Box::leak(comp_key.clone().into_boxed_str()),
                Box::leak(archive_sha.into_boxed_str()),
                archive_len,
            );
            let pin =
                crate::speech_routing::native_runtime::SpeechComponentPin::from_manifest_json(
                    &manifest_bytes,
                )
                .expect("pin")
                .with_fetch_handle(handle)
                .expect("attach handle");
            (
                pin,
                comp_key,
                archive_bytes,
                manifest_bytes,
                worker_bytes,
                ort_bytes,
            )
        }

        fn probe_with_loopback(
            data_root: &Path,
            pin: crate::speech_routing::native_runtime::SpeechComponentPin,
            base_url: &str,
        ) -> Arc<crate::speech_routing::native_runtime::NativeSpeechRuntimeProbe> {
            let loopback = solstone_core_artifact_download::RuntimeFetchLoopback {
                base_url: base_url.to_owned(),
                allowed_hosts: vec!["127.0.0.1".to_owned()],
                allow_http: true,
            };
            let inst = Arc::new(
                crate::speech_routing::native_runtime::SpeechComponentInstallerAdapter::with_loopback(
                    loopback,
                ),
            );
            Arc::new(
                crate::speech_routing::native_runtime::NativeSpeechRuntimeProbe::with_pin(
                    data_root.to_path_buf(),
                    pin,
                )
                .with_installer(
                    inst as Arc<
                        dyn crate::speech_routing::native_runtime::HostSpeechComponentInstaller,
                    >,
                ),
            )
        }

        #[test]
        fn ac1_sealed_model_component_upgrade_helper_only_progress_and_sibling_wake() {
            let tmp = TempDir::new().expect("tempdir ac1");
            let data_root = tmp.path().join("data");
            let state_root = data_root.join("speech-packs");
            let cache_root = tmp.path().join("cache");
            let j = tmp.path().join("j-upgrade-ac1");
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));

            // Use 24 MiB weights so model_bytes (~24 MiB) exceeds free_space (20 MiB), while
            // free_space (20 MiB) exceeds v2 helper disk requirement (~16 MiB).
            let (toml, mut origin_files, model_total_bytes) =
                make_dual_indic_onnx_test_recipe("r1", &vec![0x33u8; 24 * 1024 * 1024]);
            let (pin_v1, key_v1, arch_v1, _, _, _) = build_versioned_component_archive_and_pin(
                "v1",
                vec![wire::AdapterKind::SherpaNemoCtcV1],
            );
            let (pin_v2, key_v2, arch_v2, _, _, _) = build_versioned_component_archive_and_pin(
                "v2",
                vec![
                    wire::AdapterKind::SherpaNemoCtcV1,
                    wire::AdapterKind::SherpaZipformerTransducerV1,
                ],
            );
            let v2_arch_len = arch_v2.len() as u64;
            let v2_disk_req = pin_v2.estimated_disk_required_bytes(0);
            assert!(
                v2_disk_req < 20 * 1024 * 1024 && 20 * 1024 * 1024 < model_total_bytes,
                "disk budget must sit strictly between helper disk req ({v2_disk_req}) and model size ({model_total_bytes})"
            );

            origin_files.insert(key_v1.clone(), arch_v1);
            origin_files.insert(key_v2.clone(), arch_v2);

            let te = PackDemand {
                language_tag: "te".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
            };
            let hi = PackDemand {
                language_tag: "hi".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_HI_PROFILE_ID.to_owned(),
            };
            let catalog = telugu_and_hindi_catalog();

            // 1. Install v1 helper + sealed model on te and bind sibling hi.
            let srv_v1 = GatedOriginServer::start(origin_files.clone(), key_v1, true);
            let probe_v1 = probe_with_loopback(&data_root, pin_v1.clone(), &srv_v1.base_url);
            let svc_v1 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac1",
                catalog.clone(),
                &toml,
                &srv_v1.base_url,
                true,
                false,
                Some(probe_v1),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let binding = svc_v1.journal_binding_id().to_owned();
            let _ = svc_v1.install(&binding, &te, false).expect("install v1 te");
            wait_for_ready(&svc_v1, &te);
            let _ = svc_v1.install(&binding, &hi, false).expect("bind hi");
            wait_for_ready(&svc_v1, &hi);
            assert!(svc_v1.shutdown_and_join_bounded(Duration::from_secs(5)));
            let v1_dir = pin_v1.component_dir(&data_root);
            assert!(v1_dir.is_dir());

            // 2. Seed waiting intents for BOTH te and sibling hi, then upgrade binary to v2 pin
            //    with free_space = 20 MiB (< model_total_bytes, > v2_disk_req) and gated v2 origin.
            seed_waiting_intent(&j, "clip_te_upgrade.wav", "te");
            seed_waiting_intent(&j, "clip_hi_upgrade.wav", "hi");
            let srv_v2 = GatedOriginServer::start(origin_files, key_v2, false);
            let probe_v2 = probe_with_loopback(&data_root, pin_v2.clone(), &srv_v2.base_url);
            let sink = Arc::new(RecordingWakeSink::new(false));
            let svc_v2 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root,
                state_root,
                "inst-ac1",
                catalog,
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(probe_v2),
                Some(20 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::clone(&sink) as Arc<dyn SpeechWakeSink>,
            );

            // Pre-download probe on BOTH te and hi: helper-only sizing, resumable_bytes == 0, 0 HTTP!
            for demand in [&te, &hi] {
                let pre = svc_v2.probe(demand);
                assert_eq!(pre.state, HostPackReadinessState::NotInstalledAuto);
                assert!(pre.usable_generation.is_none());
                assert_eq!(pre.transfer.runtime_bytes, Some(v2_arch_len));
                assert_eq!(pre.transfer.incremental_bytes, Some(v2_arch_len));
                assert_eq!(pre.transfer.bytes_total, Some(v2_arch_len));
                assert_eq!(pre.transfer.resumable_bytes, 0);
                assert_eq!(pre.transfer.required_space_bytes, Some(v2_disk_req));
                assert!(pre.transfer.total_bytes_complete);
            }
            assert_eq!(srv_v2.total_hits(), 0);

            // 3. Trigger automatic ensure_demand(&te) while v2 archive download is gated:
            //    BOTH immediate snapshot (build_active_component_snapshot) AND concurrent probe
            //    (finalize_host_snapshot Step 1) must report helper-only denominator and resumable <= total.
            let immediate = svc_v2.ensure_demand(&te, "claimant-ac1-te");
            assert_eq!(immediate.state, HostPackReadinessState::Downloading);
            assert!(
                immediate
                    .operation_id
                    .as_deref()
                    .is_some_and(|op| op.starts_with("comp:"))
            );
            assert_eq!(immediate.transfer.bytes_total, Some(v2_arch_len));
            assert!(immediate.transfer.bytes_received.unwrap_or(0) <= v2_arch_len);
            assert!(immediate.transfer.resumable_bytes <= v2_arch_len);

            srv_v2.wait_for_gated_hit(1);
            let in_flight = svc_v2.probe(&te);
            assert_eq!(in_flight.state, HostPackReadinessState::Downloading);
            assert_eq!(in_flight.transfer.bytes_total, Some(v2_arch_len));
            assert!(in_flight.transfer.bytes_received.unwrap_or(0) <= v2_arch_len);
            assert!(in_flight.transfer.resumable_bytes <= v2_arch_len);

            // 4. Open gate: finishes with EXACTLY 1 HTTP request (0 model fetches!), preserves v1
            //    dir intact, automatically wakes BOTH te and hi intents, and makes both Ready!
            srv_v2.open_gate();
            wait_for_ready(&svc_v2, &te);
            svc_v2.join_component_workers();
            svc_v2.manager().join_background_workers();

            assert_eq!(srv_v2.gated_hits(), 1);
            assert_eq!(
                srv_v2.total_hits(),
                1,
                "upgrade must fetch ONLY v2 helper archive (0 model HTTP requests)"
            );
            assert!(
                v1_dir.is_dir(),
                "v1 component directory must remain preserved"
            );
            assert!(pin_v2.component_dir(&data_root).is_dir());
            assert_eq!(svc_v2.probe(&te).state, HostPackReadinessState::Ready);
            assert_eq!(svc_v2.probe(&hi).state, HostPackReadinessState::Ready);
            assert!(svc_v2.acquire_generation_lease(&te).is_ok());
            assert!(svc_v2.acquire_generation_lease(&hi).is_ok());

            let woke_files: Vec<String> = sink
                .envelopes
                .lock()
                .expect("lock envelopes")
                .iter()
                .flat_map(|e| e.files.clone())
                .collect();
            assert!(
                woke_files.iter().any(|f| f == "clip_te_upgrade.wav")
                    && woke_files.iter().any(|f| f == "clip_hi_upgrade.wav"),
                "automatic helper upgrade must wake BOTH te and sibling hi intents (got {woke_files:?})"
            );
            assert!(!svc_v2.has_pending_retry_or_wake());
            assert!(svc_v2.shutdown_and_join_bounded(Duration::from_secs(5)));
        }

        #[test]
        fn ac2_sealed_model_upgrade_metered_low_disk_manual_offline_wake_retry_and_pin_isolation() {
            let tmp = TempDir::new().expect("tempdir ac2");
            let data_root = tmp.path().join("data");
            let state_root = data_root.join("speech-packs");
            let cache_root = tmp.path().join("cache");
            let j = tmp.path().join("j-upgrade-ac2");
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));

            let (toml, mut origin_files, _) =
                make_dual_indic_onnx_test_recipe("r1", &vec![0x44u8; 4096]);
            let (pin_v1, key_v1, arch_v1, _, _, _) = build_versioned_component_archive_and_pin(
                "v1",
                vec![wire::AdapterKind::SherpaNemoCtcV1],
            );
            let (pin_v2, key_v2, arch_v2, _, _, _) = build_versioned_component_archive_and_pin(
                "v2",
                vec![
                    wire::AdapterKind::SherpaNemoCtcV1,
                    wire::AdapterKind::SherpaZipformerTransducerV1,
                ],
            );
            let (pin_v3, key_v3, arch_v3, _, _, _) = build_versioned_component_archive_and_pin(
                "v3",
                vec![
                    wire::AdapterKind::SherpaNemoCtcV1,
                    wire::AdapterKind::SherpaZipformerTransducerV1,
                ],
            );
            let v2_disk_req = pin_v2.estimated_disk_required_bytes(0);
            origin_files.insert(key_v1.clone(), arch_v1);
            origin_files.insert(key_v2.clone(), arch_v2);
            origin_files.insert(key_v3.clone(), arch_v3);

            let te = PackDemand {
                language_tag: "te".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
            };
            let hi = PackDemand {
                language_tag: "hi".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_HI_PROFILE_ID.to_owned(),
            };
            let catalog = telugu_and_hindi_catalog();

            // Install v1 + sealed model for te and hi.
            let srv_v1 = GatedOriginServer::start(origin_files.clone(), key_v1, true);
            let svc_v1 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac2",
                catalog.clone(),
                &toml,
                &srv_v1.base_url,
                true,
                false,
                Some(probe_with_loopback(
                    &data_root,
                    pin_v1.clone(),
                    &srv_v1.base_url,
                )),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let binding = svc_v1.journal_binding_id().to_owned();
            let _ = svc_v1.install(&binding, &te, false).expect("install v1 te");
            wait_for_ready(&svc_v1, &te);
            let _ = svc_v1.install(&binding, &hi, false).expect("bind hi");
            wait_for_ready(&svc_v1, &hi);
            assert!(svc_v1.shutdown_and_join_bounded(Duration::from_secs(5)));

            // 1. Metered probe + ensure_demand honesty & clearing on unmetered.
            let srv_v2 = GatedOriginServer::start(origin_files.clone(), key_v2.clone(), true);
            let probe_v2 = probe_with_loopback(&data_root, pin_v2.clone(), &srv_v2.base_url);
            let svc_metered = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac2",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Metered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let pm = svc_metered.probe(&te);
            assert_eq!(pm.state, HostPackReadinessState::MeteredHold);
            assert_eq!(pm.reason_code.as_deref(), Some("metered_connection"));
            assert_eq!(
                svc_metered.ensure_demand(&te, "m1").state,
                HostPackReadinessState::MeteredHold
            );
            assert_eq!(srv_v2.total_hits(), 0);

            // 2. Low-disk probe + ensure_demand honesty & clearing when disk frees up.
            let svc_low = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac2",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(v2_disk_req.saturating_sub(1)),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let pl = svc_low.probe(&te);
            assert_eq!(pl.state, HostPackReadinessState::LowDisk);
            assert_eq!(pl.reason_code.as_deref(), Some("insufficient_disk_space"));
            assert_eq!(pl.transfer.required_space_bytes, Some(v2_disk_req));
            assert_eq!(
                svc_low.ensure_demand(&te, "l1").state,
                HostPackReadinessState::LowDisk
            );
            assert_eq!(srv_v2.total_hits(), 0);

            // Seed a stale low_disk entry for v2; when disk is restored, probe must clear it!
            let sk = scope_intent_key(svc_low.scope());
            mutate_component_intent_store(&state_root, |st| {
                st.next_epoch = 20;
                st.journals
                    .entry(sk.clone())
                    .or_default()
                    .insert_for(DurableComponentIntent {
                        language_tag: "te".to_owned(),
                        family_id: te.family_id.clone(),
                        profile_id: te.profile_id.clone(),
                        operation_id: format_component_operation_id(
                            &svc_low.scope().journal_id,
                            20,
                        ),
                        operation_epoch: 20,
                        claim_epoch: 20,
                        explicit_install: false,
                        allow_metered: false,
                        repair_corrupt: false,
                        cancelled: false,
                        completed: false,
                        manifest_sha256: Some(pin_v2.manifest_sha256().to_owned()),
                        wake_pending: false,
                        terminal_state: Some("low_disk".to_owned()),
                        terminal_reason: Some("insufficient_disk_space".to_owned()),
                    });
            })
            .expect("seed stale low_disk");
            let svc_ok_disk = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac2",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                svc_ok_disk.probe(&te).state,
                HostPackReadinessState::NotInstalledAuto,
                "stale low_disk intent must clear when free disk space is restored"
            );

            // 3. Offline retry + cross-generation isolation (v2 failure does not poison v3 or v1 rollback).
            let dead_probe_v2 =
                probe_with_loopback(&data_root, pin_v2.clone(), "http://127.0.0.1:1");
            let svc_dead_v2 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac2",
                catalog.clone(),
                &toml,
                "http://127.0.0.1:1",
                true,
                false,
                Some(dead_probe_v2),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let _ = svc_dead_v2.ensure_demand(&te, "offline-v2");
            svc_dead_v2.join_component_workers();
            assert_eq!(
                svc_dead_v2.probe(&te).state,
                HostPackReadinessState::OfflineRetrying
            );
            assert!(svc_dead_v2.has_pending_retry_or_wake());

            // Rolling back offline to intact v1 while v2 left offline_retrying -> Ready & NO pending retry!
            let svc_v1_rb = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac2",
                catalog.clone(),
                &toml,
                "http://127.0.0.1:1",
                true,
                false,
                Some(probe_with_loopback(
                    &data_root,
                    pin_v1.clone(),
                    "http://127.0.0.1:1",
                )),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(svc_v1_rb.probe(&te).state, HostPackReadinessState::Ready);
            assert!(
                !svc_v1_rb.has_pending_retry_or_wake(),
                "rolling back offline to intact v1 must clear pending v2 retry flag"
            );

            // v2 failed_runtime entry must NOT poison a newer v3 pin!
            mutate_component_intent_store(&state_root, |st| {
                if let Some(ent) = st
                    .journals
                    .get_mut(&sk)
                    .and_then(|je| je.get_mut_for(&te.family_id, "te"))
                {
                    ent.terminal_state = Some("failed_runtime".to_owned());
                    ent.terminal_reason = Some("archive_invalid".to_owned());
                }
            })
            .expect("seed v2 failed_runtime");
            let srv_v3 = GatedOriginServer::start(origin_files.clone(), key_v3, true);
            let svc_v3 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac2",
                catalog.clone(),
                &toml,
                &srv_v3.base_url,
                true,
                false,
                Some(probe_with_loopback(
                    &data_root,
                    pin_v3.clone(),
                    &srv_v3.base_url,
                )),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                svc_v3.probe(&te).state,
                HostPackReadinessState::NotInstalledAuto,
                "v2 failed_runtime must not poison v3 pin"
            );

            // Restore v2 offline_retrying and verify reconcile Step 3a resumes v2 -> Ready (1 HTTP).
            mutate_component_intent_store(&state_root, |st| {
                if let Some(ent) = st
                    .journals
                    .get_mut(&sk)
                    .and_then(|je| je.get_mut_for(&te.family_id, "te"))
                {
                    ent.terminal_state = Some("offline_retrying".to_owned());
                    ent.terminal_reason = Some("network_unreachable".to_owned());
                }
            })
            .expect("restore v2 offline_retrying");
            let rep_resumed =
                reconcile_journal_speech_state(&svc_ok_disk, None, LockOptions::default())
                    .expect("reconcile resume v2");
            assert_eq!(rep_resumed.resumed_pending_transfers, 1);
            wait_for_ready(&svc_ok_disk, &te);
            svc_ok_disk.join_component_workers();
            assert_eq!(srv_v2.total_hits(), 1);
            assert!(svc_ok_disk.shutdown_and_join_bounded(Duration::from_secs(5)));

            // 4. Manual mode on v3: probe -> NotInstalledManual, ensure_demand -> 0 HTTP, explicit install -> Ready (1 HTTP).
            setup_journal(
                &j,
                Some(
                    r#"{"transcribe":{"language":"te","speech_packs":{"auto_download":false,"suppressed_languages":[]}}}"#,
                ),
            );
            assert_eq!(
                svc_v3.probe(&te).state,
                HostPackReadinessState::NotInstalledManual
            );
            assert_eq!(
                svc_v3.ensure_demand(&te, "manual-v3").state,
                HostPackReadinessState::NotInstalledManual
            );
            assert_eq!(srv_v3.total_hits(), 0);
            let _ = svc_v3
                .install(&binding, &te, false)
                .expect("explicit manual v3 install");
            wait_for_ready(&svc_v3, &te);
            svc_v3.join_component_workers();
            assert_eq!(srv_v3.total_hits(), 1);
            assert!(svc_v3.shutdown_and_join_bounded(Duration::from_secs(5)));

            // 5. Transient post-component wake failure durability on fresh v4 upgrade:
            //    wake_sink returns Err when helper finishes -> has_pending_retry_or_wake stays true
            //    and wake_retry_notify fires; after sink recovers + reconcile, BOTH te and hi wake
            //    and has_pending_retry_or_wake turns false!
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
            seed_waiting_intent(&j, "clip_retry_te.wav", "te");
            seed_waiting_intent(&j, "clip_retry_hi.wav", "hi");
            let (pin_v4, key_v4, arch_v4, _, _, _) = build_versioned_component_archive_and_pin(
                "v4",
                vec![wire::AdapterKind::SherpaNemoCtcV1],
            );
            origin_files.insert(key_v4.clone(), arch_v4);
            let srv_v4 = GatedOriginServer::start(origin_files, key_v4, true);
            let flaky_sink = Arc::new(RecordingWakeSink::new(true));
            let svc_v4 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root,
                state_root,
                "inst-ac2",
                catalog,
                &toml,
                &srv_v4.base_url,
                true,
                false,
                Some(probe_with_loopback(&data_root, pin_v4, &srv_v4.base_url)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::clone(&flaky_sink) as Arc<dyn SpeechWakeSink>,
            );
            let notify = svc_v4.wake_retry_notify();
            let _ = svc_v4.ensure_demand(&te, "wake-retry-te");
            wait_for_ready(&svc_v4, &te);
            svc_v4.join_component_workers();

            assert!(
                svc_v4.has_pending_retry_or_wake(),
                "transient wake failure must keep wake_pending true for coordinator backoff"
            );
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
                .unwrap();
            let notified = rt.block_on(async {
                tokio::time::timeout(Duration::from_millis(200), notify.notified())
                    .await
                    .is_ok()
            });
            assert!(
                notified,
                "transient post-component wake failure must arm wake_retry_notify"
            );

            // Recover sink and reconcile -> wakes BOTH te and hi and clears wake_pending!
            flaky_sink.set_fail(false);
            let rep_wake = reconcile_journal_speech_state(&svc_v4, None, LockOptions::default())
                .expect("reconcile post-wake recovery");
            assert!(rep_wake.wake_report.errors.is_empty());
            let woke_retry_files: Vec<String> = flaky_sink
                .envelopes
                .lock()
                .expect("lock envelopes")
                .iter()
                .flat_map(|e| e.files.clone())
                .collect();
            assert!(
                woke_retry_files.iter().any(|f| f == "clip_retry_te.wav")
                    && woke_retry_files.iter().any(|f| f == "clip_retry_hi.wav"),
                "reconcile recovery must wake waiting te and hi intents (got {woke_retry_files:?})"
            );
            assert!(
                !svc_v4.has_pending_retry_or_wake(),
                "wake_pending must clear once reconcile Step D succeeds"
            );
            assert!(svc_v4.shutdown_and_join_bounded(Duration::from_secs(5)));
        }

        #[test]
        fn ac3_worker_mode_component_upgrade_callosum_handoff_and_negative_twins() {
            let tmp = TempDir::new().expect("tempdir ac3");
            let data_root = tmp.path().join("data");
            let state_root = data_root.join("speech-packs");
            let cache_root = tmp.path().join("cache");
            let j = tmp.path().join("j-upgrade-ac3");
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
            fs::create_dir_all(j.join("health")).expect("health dir");

            let (toml, mut origin_files, _) =
                make_dual_indic_onnx_test_recipe("r1", &vec![0x55u8; 4096]);
            let (pin_v1, key_v1, arch_v1, _, _, _) = build_versioned_component_archive_and_pin(
                "v1",
                vec![wire::AdapterKind::SherpaNemoCtcV1],
            );
            let (pin_v2, key_v2, arch_v2, v2_manifest, v2_worker, v2_ort) =
                build_versioned_component_archive_and_pin(
                    "v2",
                    vec![wire::AdapterKind::SherpaNemoCtcV1],
                );
            let v2_disk_req = pin_v2.estimated_disk_required_bytes(0);
            origin_files.insert(key_v1.clone(), arch_v1);
            origin_files.insert(key_v2.clone(), arch_v2);

            let te = PackDemand {
                language_tag: "te".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
            };
            let catalog = telugu_and_hindi_catalog();

            // Install v1 + sealed model.
            let srv_v1 = GatedOriginServer::start(origin_files.clone(), key_v1, true);
            let svc_v1 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac3",
                catalog.clone(),
                &toml,
                &srv_v1.base_url,
                true,
                false,
                Some(probe_with_loopback(&data_root, pin_v1, &srv_v1.base_url)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let _ = svc_v1
                .install(svc_v1.journal_binding_id(), &te, false)
                .expect("install v1");
            wait_for_ready(&svc_v1, &te);
            assert!(svc_v1.shutdown_and_join_bounded(Duration::from_secs(5)));

            seed_waiting_intent(&j, "clip_worker_te.wav", "te");

            let bus = TestBus::start(&j);

            let srv_v2 = GatedOriginServer::start(origin_files, key_v2, true);
            let probe_v2 = probe_with_loopback(&data_root, pin_v2.clone(), &srv_v2.base_url);

            // Negative twins: worker_mode emits 0 envelopes & 0 HTTP for manual, suppressed,
            // metered, low-disk, and unpinned.
            setup_journal(
                &j,
                Some(
                    r#"{"transcribe":{"language":"te","speech_packs":{"auto_download":false,"suppressed_languages":[]}}}"#,
                ),
            );
            let w_manual = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac3",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                true,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                w_manual.ensure_demand(&te, "w-manual").state,
                HostPackReadinessState::NotInstalledManual
            );
            bus.expect_no_demand();

            setup_journal(
                &j,
                Some(
                    r#"{"transcribe":{"language":"te","speech_packs":{"auto_download":true,"suppressed_languages":["te"]}}}"#,
                ),
            );
            assert_eq!(
                w_manual.ensure_demand(&te, "w-supp").state,
                HostPackReadinessState::Suppressed
            );
            bus.expect_no_demand();

            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
            let w_metered = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac3",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Metered,
                true,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                w_metered.ensure_demand(&te, "w-metered").state,
                HostPackReadinessState::MeteredHold
            );
            bus.expect_no_demand();

            let w_low = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac3",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(v2_disk_req.saturating_sub(1)),
                MeteredConnectionState::Unmetered,
                true,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                w_low.ensure_demand(&te, "w-low").state,
                HostPackReadinessState::LowDisk
            );
            bus.expect_no_demand();

            let w_unpinned = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac3",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::new(
                    crate::speech_routing::native_runtime::NativeSpeechRuntimeProbe::unpinned(
                        Some(data_root.clone()),
                    ),
                )),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                true,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                w_unpinned.ensure_demand(&te, "w-unpinned").state,
                HostPackReadinessState::FailedRuntime
            );
            bus.expect_no_demand();
            assert_eq!(srv_v2.total_hits(), 0);
            assert!(!pin_v2.component_dir(&data_root).exists());

            // Negative twin: tampered v2 on disk -> FailedRuntime, 0 envelopes, 0 HTTP!
            let tampered_dir =
                write_valid_component_dir(&data_root, &pin_v2, &v2_manifest, &v2_worker, &v2_ort);
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let mut bad_w = v2_worker.clone();
            bad_w[0] ^= 0xff;
            fs::write(tampered_dir.join(worker_name), &bad_w).expect("tamper v2");
            let w_ok = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac3",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                true,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(
                w_ok.ensure_demand(&te, "w-tampered").state,
                HostPackReadinessState::FailedRuntime
            );
            bus.expect_no_demand();
            fs::remove_dir_all(&tampered_dir).expect("clear tampered v2");

            // Positive worker_mode handoff: 0 HTTP, 0 v2 dirs, NotInstalledAuto, emits speech.pack_demand!
            let snap = w_ok.ensure_demand(&te, "w-pos");
            assert_eq!(snap.state, HostPackReadinessState::NotInstalledAuto);
            assert_eq!(srv_v2.total_hits(), 0);
            assert!(!pin_v2.component_dir(&data_root).exists());
            bus.expect_demand();

            // Host-side reconcile Step 3c picks up the waiting intent, downloads ONLY v2 (1 HTTP),
            // wakes the intent, and reaches Ready!
            let host_sink = Arc::new(RecordingWakeSink::new(false));
            let host_v2 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root,
                state_root,
                "inst-ac3",
                catalog,
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(probe_v2),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::clone(&host_sink) as Arc<dyn SpeechWakeSink>,
            );
            let rep = reconcile_journal_speech_state(&host_v2, None, LockOptions::default())
                .expect("host reconcile Step 3c");
            assert_eq!(rep.started_waiting_intents, 1);
            wait_for_ready(&host_v2, &te);
            host_v2.join_component_workers();
            assert_eq!(srv_v2.total_hits(), 1);
            assert!(host_sink.count() >= 1);
            assert!(host_v2.shutdown_and_join_bounded(Duration::from_secs(5)));
        }

        #[test]
        fn ac4_lease_eligible_missing_pin_only_toctou_integrity_tamper_and_offline_v1_rollback() {
            let tmp = TempDir::new().expect("tempdir ac4");
            let data_root = tmp.path().join("data");
            let state_root = data_root.join("speech-packs");
            let cache_root = tmp.path().join("cache");
            let j = tmp.path().join("j-upgrade-ac4");
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));

            let (toml, mut origin_files, _) =
                make_dual_indic_onnx_test_recipe("r1", &vec![0x66u8; 4096]);
            let (pin_v1, key_v1, arch_v1, _, _, _) = build_versioned_component_archive_and_pin(
                "v1",
                vec![wire::AdapterKind::SherpaNemoCtcV1],
            );
            let (pin_v2, key_v2, arch_v2, _, v2_worker, _) =
                build_versioned_component_archive_and_pin(
                    "v2",
                    vec![
                        wire::AdapterKind::SherpaNemoCtcV1,
                        wire::AdapterKind::SherpaOmnilingualCtcV1,
                    ],
                );
            origin_files.insert(key_v1.clone(), arch_v1);
            origin_files.insert(key_v2.clone(), arch_v2);

            let te = PackDemand {
                language_tag: "te".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
            };
            let hi = PackDemand {
                language_tag: "hi".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: sp::INDIC_600M_EXT2_R1_HI_PROFILE_ID.to_owned(),
            };
            let catalog = telugu_and_hindi_catalog();

            // Install v1 + sealed model for te and hi.
            let srv_v1 = GatedOriginServer::start(origin_files.clone(), key_v1, true);
            let svc_v1 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac4",
                catalog.clone(),
                &toml,
                &srv_v1.base_url,
                true,
                false,
                Some(probe_with_loopback(
                    &data_root,
                    pin_v1.clone(),
                    &srv_v1.base_url,
                )),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let binding = svc_v1.journal_binding_id().to_owned();
            let _ = svc_v1.install(&binding, &te, false).expect("install v1 te");
            wait_for_ready(&svc_v1, &te);
            let _ = svc_v1.install(&binding, &hi, false).expect("bind hi");
            wait_for_ready(&svc_v1, &hi);
            let sealed_gen_dir = svc_v1
                .acquire_generation_lease(&te)
                .expect("v1 lease")
                .generation
                .host_bundle_path
                .clone()
                .expect("gen path");
            assert!(svc_v1.shutdown_and_join_bounded(Duration::from_secs(5)));

            // 1. Pin-only probe (installer == None) on EligibleMissing -> FailedRuntime("speech_runtime_missing").
            let pin_only_probe = Arc::new(
                crate::speech_routing::native_runtime::NativeSpeechRuntimeProbe::with_pin(
                    data_root.clone(),
                    pin_v2.clone(),
                ),
            );
            let svc_pin_only = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac4",
                catalog.clone(),
                &toml,
                "http://127.0.0.1:1",
                true,
                false,
                Some(pin_only_probe),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let po_probe = svc_pin_only.probe(&te);
            assert_eq!(po_probe.state, HostPackReadinessState::FailedRuntime);
            assert_eq!(
                po_probe.reason_code.as_deref(),
                Some("speech_runtime_missing")
            );
            let po_lease = svc_pin_only
                .acquire_generation_lease(&te)
                .expect_err("pin-only lease fails");
            assert_eq!(po_lease.state, HostPackReadinessState::FailedRuntime);
            assert_eq!(
                po_lease.reason_code.as_deref(),
                Some("speech_runtime_missing")
            );

            // 2. Installer-wired v2 probe: acquire_generation_lease returns truthful NotInstalledAuto,
            //    NotInstalledManual, and Downloading (never FailedRuntime("speech_runtime_missing"))!
            let srv_v2 = GatedOriginServer::start(origin_files.clone(), key_v2, false);
            let probe_v2 = probe_with_loopback(&data_root, pin_v2.clone(), &srv_v2.base_url);
            let svc_v2 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac4",
                catalog.clone(),
                &toml,
                &srv_v2.base_url,
                true,
                false,
                Some(Arc::clone(&probe_v2)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let lease_auto = svc_v2
                .acquire_generation_lease(&te)
                .expect_err("auto eligible missing");
            assert_eq!(lease_auto.state, HostPackReadinessState::NotInstalledAuto);

            setup_journal(
                &j,
                Some(
                    r#"{"transcribe":{"language":"te","speech_packs":{"auto_download":false,"suppressed_languages":[]}}}"#,
                ),
            );
            let lease_manual = svc_v2
                .acquire_generation_lease(&te)
                .expect_err("manual eligible missing");
            assert_eq!(
                lease_manual.state,
                HostPackReadinessState::NotInstalledManual
            );

            // 3. Direct Step-2 TOCTOU check on deleted/symlinked gen_dir while v2 is EligibleMissing!
            let mut missing_snap = unknown_snapshot_with_reason("seed");
            missing_snap.state = HostPackReadinessState::Ready;
            missing_snap.usable_generation = Some(InstalledPackGeneration {
                generation_id: "gen-toctou".to_owned(),
                family_id: te.family_id.clone(),
                profile_id: te.profile_id.clone(),
                host_bundle_path: Some(tmp.path().join("nonexistent-gen-dir")),
                revision: Some("r1".to_owned()),
                verified_members: Vec::new(),
            });
            let toctou_missing = finalize_host_snapshot(
                svc_v2.manager(),
                svc_v2.scope(),
                None,
                Some(probe_v2.as_ref()),
                None,
                &te,
                &JournalSpeechPackPolicy::default(),
                missing_snap,
            );
            assert_eq!(
                toctou_missing.state,
                HostPackReadinessState::FailedIntegrity
            );
            assert_eq!(
                toctou_missing.reason_code.as_deref(),
                Some("generation_dir_missing")
            );
            #[cfg(unix)]
            {
                let sym_gen = tmp.path().join("sym-gen-dir");
                std::os::unix::fs::symlink(&sealed_gen_dir, &sym_gen).expect("symlink gen");
                let mut sym_snap = unknown_snapshot_with_reason("seed");
                sym_snap.state = HostPackReadinessState::Ready;
                sym_snap.usable_generation = Some(InstalledPackGeneration {
                    generation_id: "gen-sym".to_owned(),
                    family_id: te.family_id.clone(),
                    profile_id: te.profile_id.clone(),
                    host_bundle_path: Some(sym_gen),
                    revision: Some("r1".to_owned()),
                    verified_members: Vec::new(),
                });
                let toctou_sym = finalize_host_snapshot(
                    svc_v2.manager(),
                    svc_v2.scope(),
                    None,
                    Some(probe_v2.as_ref()),
                    None,
                    &te,
                    &JournalSpeechPackPolicy::default(),
                    sym_snap,
                );
                assert_eq!(toctou_sym.state, HostPackReadinessState::FailedIntegrity);
                assert_eq!(
                    toctou_sym.reason_code.as_deref(),
                    Some("generation_dir_invalid")
                );
            }

            // Truncated member inside sealed model dir while v2 is EligibleMissing -> FailedIntegrity!
            let weights_path = sealed_gen_dir.join("indic-conformer-600m.int8.weights");
            let saved_weights = fs::read(&weights_path).expect("read weights");
            fs::write(&weights_path, &saved_weights[..16]).expect("truncate weights");
            assert_eq!(
                svc_v2.probe(&te).state,
                HostPackReadinessState::FailedIntegrity
            );
            fs::write(&weights_path, &saved_weights).expect("restore weights");

            // Restore auto_download: true, start gated v2 upgrade, check Downloading lease, complete!
            setup_journal(&j, Some(r#"{"transcribe":{"language":"te"}}"#));
            let _ = svc_v2.ensure_demand(&te, "ac4-dl");
            srv_v2.wait_for_gated_hit(1);
            let lease_dl = svc_v2
                .acquire_generation_lease(&te)
                .expect_err("downloading lease");
            assert_eq!(lease_dl.state, HostPackReadinessState::Downloading);
            srv_v2.open_gate();
            wait_for_ready(&svc_v2, &te);
            svc_v2.join_component_workers();
            assert_eq!(srv_v2.total_hits(), 1);

            // 4. Tamper 1 byte of installed v2 worker -> FailedRuntime across probe/ensure_demand/lease!
            let v2_dir = pin_v2.component_dir(&data_root);
            let worker_name = if cfg!(windows) {
                "solstone-speech-worker.exe"
            } else {
                "solstone-speech-worker"
            };
            let mut bad_v2 = v2_worker.clone();
            bad_v2[0] ^= 0xff;
            fs::write(v2_dir.join(worker_name), &bad_v2).expect("tamper v2");
            assert_eq!(
                svc_v2.probe(&te).state,
                HostPackReadinessState::FailedRuntime
            );
            assert_eq!(
                svc_v2.ensure_demand(&te, "ac4-tamper").state,
                HostPackReadinessState::FailedRuntime
            );
            assert_eq!(
                svc_v2
                    .acquire_generation_lease(&te)
                    .expect_err("tampered lease")
                    .state,
                HostPackReadinessState::FailedRuntime
            );
            assert_eq!(srv_v2.total_hits(), 1);
            fs::write(v2_dir.join(worker_name), &v2_worker).expect("restore v2");
            assert!(svc_v2.shutdown_and_join_bounded(Duration::from_secs(5)));

            // 5. Offline v2 -> v1 rollback with dead origin: te & hi Ready (0 HTTP), lease succeeds,
            //    and a v2-only family (zipformer-transducer absent from v1 manifest) fails closed
            //    with FailedRuntime("speech_runtime_adapter_unsupported") and 0 HTTP!
            let svc_v1_rb = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac4",
                catalog,
                &toml,
                "http://127.0.0.1:1",
                true,
                false,
                Some(probe_with_loopback(
                    &data_root,
                    pin_v1.clone(),
                    "http://127.0.0.1:1",
                )),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            assert_eq!(svc_v1_rb.probe(&te).state, HostPackReadinessState::Ready);
            assert_eq!(svc_v1_rb.probe(&hi).state, HostPackReadinessState::Ready);
            assert!(svc_v1_rb.acquire_generation_lease(&te).is_ok());

            // v2-only family (omnilingual CTC) on v1 pin fails closed with speech_runtime_adapter_unsupported.
            let my_notice = b"Burmese notice\n".to_vec();
            let my_tokens = b"0 <blk>\n".to_vec();
            let my_weights = vec![0x77u8; 64];
            let my_graph = crate::speech_routing::native_runtime::tests::build_omnilingual_onnx(
                "",
                Some(("my.weights", 0, my_weights.len() as u64)),
                &[Some(1), None, Some(16)],
                &[],
            );
            let my_toml = format!(
                r#"
schema = 1
unit = "speech-pack-nara-sar-ext2"
family_id = "nara-sar-ext2"
revision = "r1"
upstream_repo = "example/my"
upstream_revision = "rev-r1"
adapter = "sherpa-omnilingual-ctc-v1"
helper_protocol = "speech-worker-v1"
sample_rate_hz = 16000
max_window_samples = 160000

[[profiles]]
profile_id = "nara-sar-ext2-r1-my"
language_tag = "my"
graph_member = "model.int8.onnx"

[[members]]
filename = "my.weights"
role = "weights"
origin_key = "assets/speech-pack-nara-sar-ext2/r1/my.weights"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "model.int8.onnx"
role = "model_graph"
origin_key = "assets/speech-pack-nara-sar-ext2/r1/model.int8.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "tokens.txt"
role = "tokenizer"
origin_key = "assets/speech-pack-nara-sar-ext2/r1/tokens.txt"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "NOTICE.txt"
role = "notice"
origin_key = "assets/speech-pack-nara-sar-ext2/r1/NOTICE.txt"
size_bytes = {}
sha256 = "{}"
"#,
                my_weights.len(),
                sha256_hex(&my_weights),
                my_graph.len(),
                sha256_hex(&my_graph),
                my_tokens.len(),
                sha256_hex(&my_tokens),
                my_notice.len(),
                sha256_hex(&my_notice),
            );
            let mut my_origin_files = origin_files;
            my_origin_files.insert(
                "assets/speech-pack-nara-sar-ext2/r1/my.weights".to_owned(),
                my_weights,
            );
            my_origin_files.insert(
                "assets/speech-pack-nara-sar-ext2/r1/model.int8.onnx".to_owned(),
                my_graph,
            );
            my_origin_files.insert(
                "assets/speech-pack-nara-sar-ext2/r1/tokens.txt".to_owned(),
                my_tokens,
            );
            my_origin_files.insert(
                "assets/speech-pack-nara-sar-ext2/r1/NOTICE.txt".to_owned(),
                my_notice,
            );
            let my_demand = PackDemand {
                language_tag: "my".to_owned(),
                family_id: "nara-sar-ext2".to_owned(),
                profile_id: "nara-sar-ext2-r1-my".to_owned(),
            };
            let my_catalog = ReleaseCatalog::dark().with_language_release_state(
                "my",
                solstone_core_journal_config::speech_language::ReleaseOfferState::Available,
            );
            let j_my = tmp.path().join("j-my-rb");
            setup_journal(&j_my, Some(r#"{"transcribe":{"language":"my"}}"#));
            // Install & seal my generation genuinely under v2 first, then roll back to v1 pin!
            let v2_my_srv = GatedOriginServer::start(my_origin_files, "unused".to_owned(), true);
            let svc_my_v2 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_my.clone(),
                cache_root.clone(),
                state_root.clone(),
                "inst-ac4-my",
                my_catalog.clone(),
                &my_toml,
                &v2_my_srv.base_url,
                true,
                false,
                Some(probe_with_loopback(&data_root, pin_v2, &v2_my_srv.base_url)),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let _ = svc_my_v2
                .install(svc_my_v2.journal_binding_id(), &my_demand, false)
                .expect("bind sealed my on v2");
            wait_for_ready(&svc_my_v2, &my_demand);
            assert!(svc_my_v2.shutdown_and_join_bounded(Duration::from_secs(5)));

            let svc_my_v1 = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
                j_my,
                cache_root,
                state_root,
                "inst-ac4-my",
                my_catalog,
                &my_toml,
                "http://127.0.0.1:1",
                true,
                false,
                Some(probe_with_loopback(
                    &data_root,
                    pin_v1,
                    "http://127.0.0.1:1",
                )),
                Some(2 * 1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(RecordingWakeSink::new(false)),
            );
            let my_p = svc_my_v1.probe(&my_demand);
            assert_eq!(my_p.state, HostPackReadinessState::FailedRuntime);
            assert_eq!(
                my_p.reason_code.as_deref(),
                Some("speech_runtime_adapter_unsupported")
            );
            let my_d = svc_my_v1.ensure_demand(&my_demand, "rb-my");
            assert_eq!(my_d.state, HostPackReadinessState::FailedRuntime);
            assert_eq!(
                my_d.reason_code.as_deref(),
                Some("speech_runtime_adapter_unsupported")
            );
            let my_l = svc_my_v1
                .acquire_generation_lease(&my_demand)
                .expect_err("v1 must refuse v2-only family lease");
            assert_eq!(my_l.state, HostPackReadinessState::FailedRuntime);
            assert_eq!(
                my_l.reason_code.as_deref(),
                Some("speech_runtime_adapter_unsupported")
            );
        }
    }
}
