// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Parakeet-provider launch, warmup, and lifecycle work over owner-scoped IPC.
//!
//! Launches `solstone-core-parakeet-serve serve` using a Unix domain socket on
//! desktop Unix (`health/parakeet.sock` with deterministic short-path fallback)
//! and an authenticated Callosum private named pipe on Windows — zero TCP
//! listeners and zero loopback port files.

use std::path::PathBuf;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::process::{Child, Command};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use std::collections::BTreeMap;
#[cfg(not(any(unix, windows)))]
use std::collections::BTreeSet;
#[cfg(windows)]
use std::ffi::OsString;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use solstone_core_parakeet_wire::{
    HealthResponse, HealthStatus,
    transport::{ClientError, connect_journal},
};

#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::process::apply_parent_death_kill;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::process::{Disposition, LaunchError};
#[cfg(windows)]
use crate::process::{
    IndependentProviderRequest, IndependentProviderResourceLimits, SpawnOptions,
    launch_independent_provider,
};
use crate::process::{
    LaunchAuthority, ProcessObservation, ProcessObservationTuple, SERVICE_SHUTDOWN_TIMEOUT,
    classify_process_observation,
};

use super::model::{
    LaunchOutcomeStatus, ManagedProcess, ProviderFence, ProviderLaunchOutcome,
    ProviderProbeOutcome, ProviderRuntimeState, ProviderStopCleanupOutcome,
    ProviderTruthObservation, ReasonCode, StopCleanupStatus,
};
#[cfg(windows)]
use super::parakeet_truth_seam::parakeet_cpu_environment;
use super::seams::{LifecycleSeam, ProbeSeam};
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use super::store::insert_ready_tuple;
use super::store::{
    ConfirmedProviderExit, CurrentProcessResolution, FenceKey, ReadyChild, ReadyChildIdentity,
    ReadyProcess, ReadyProcessLookup, RuntimeClock, remove_ready_tuple, resolve_current_process,
};

pub const PARAKEET_SERVER_PROCESS_NAME: &str = "solstone-core-parakeet-serve";
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
const HEALTH_PROBE_TIMEOUT: Duration = Duration::from_secs(1);

/// The controlled Windows server accepts no unauthenticated loopback request.
/// Credentials stay in this process only: the public readiness record carries
/// a port, never a replayable token or nonce.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone)]
struct ParakeetCredentials {
    token: String,
    nonce: String,
}

impl std::fmt::Debug for ParakeetCredentials {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ParakeetCredentials")
            .field("token", &"<redacted>")
            .field("nonce", &"<redacted>")
            .finish()
    }
}

/// The current per-launch credential is held only by the supervisor and the
/// inherited Sense process tree. The durable runtime record names a port but
/// never serializes either secret.
#[cfg(windows)]
#[derive(Clone, Debug)]
struct ParakeetLaunchCredentials {
    revision: u64,
    port: u16,
    credentials: ParakeetCredentials,
}

/// Return the two exact headers for an authorized Windows Parakeet client.
///
/// The trusted Sense child receives the launch capability in its inherited
/// environment, so the native `journal transcribe` grandchild can authenticate
/// without a credential ever entering the mutable journal or public readiness
/// record. The inherited port must also match, so a tampered mutable port file
/// cannot make the child disclose the capability to another loopback listener.
/// The supervisor retains a separate private capability for lifecycle probes.
#[cfg(windows)]
pub fn parakeet_auth_headers(port: u16) -> Option<(String, String)> {
    process_auth_headers(port)
}

#[cfg(windows)]
fn process_auth_headers(port: u16) -> Option<(String, String)> {
    auth_headers_for_port(
        port,
        std::env::var("SOLSTONE_PARAKEET_AUTH_PORT").ok().as_deref(),
        std::env::var("SOLSTONE_PARAKEET_AUTH_TOKEN").ok(),
        std::env::var("SOLSTONE_PARAKEET_AUTH_NONCE").ok(),
    )
}

#[cfg(windows)]
fn auth_headers_for_port(
    port: u16,
    expected_port: Option<&str>,
    token: Option<String>,
    nonce: Option<String>,
) -> Option<(String, String)> {
    let expected_port = expected_port?.parse::<u16>().ok()?;
    if expected_port != port {
        return None;
    }
    let token = token?;
    let nonce = nonce?;
    if token.is_empty() || nonce.is_empty() {
        return None;
    }
    Some((format!("Bearer {token}"), nonce))
}

#[cfg(not(windows))]
pub fn parakeet_auth_headers(_: u16) -> Option<(String, String)> {
    None
}

/// Mirrors Python's `ParakeetServerLaunchPlan` field-for-field. `env_updates`
/// and `gpu_index` are what the truth seam's placement decision already chose;
/// this struct only carries what a plan already decided.
#[derive(Debug, Clone)]
pub struct ParakeetLaunchConfig {
    pub binary_backend: String,
    pub env_updates: BTreeMap<String, String>,
    pub gpu_index: Option<u32>,
    pub binary_path: PathBuf,
    pub model_path: PathBuf,
    /// Present only for the Windows installed-payload capability. Linux and
    /// macOS retain their pinned-cache resolver shape.
    pub package_root: Option<PathBuf>,
    /// Durable root used only for the managed provider log. The Windows model
    /// remains in the signed package, never under this mutable root.
    pub journal_path: PathBuf,
    pub threads: u32,
    pub desired_fingerprint_json: String,
    pub desired_fingerprint_sha256: String,
    pub placement: ParakeetPlacement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParakeetPlacement {
    Cpu,
    Gpu,
}

impl ParakeetPlacement {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
        }
    }
}

#[derive(Debug, Default)]
struct ParakeetRuntimeResults {
    truth: BTreeMap<FenceKey, ProviderTruthObservation>,
    launch: BTreeMap<FenceKey, ProviderLaunchOutcome>,
    stop_cleanup: BTreeMap<FenceKey, ProviderStopCleanupOutcome>,
    probe: BTreeMap<FenceKey, ProviderProbeOutcome>,
}

/// Parakeet's own in-memory seam-to-reconcile bus -- structurally identical
/// to `LocalRuntimeShared` (fence-keyed result channels, ready-process
/// tracking, retained child handles) but a distinct type because its
/// launch-config staging is typed to `ParakeetLaunchConfig`, not
/// `LocalLaunchConfig`. `FileRuntimeStore` (the durable record) only needs
/// the `ReadyProcessLookup` slice of this, which is why the store did not
/// need to duplicate to gain a second provider.
#[derive(Debug, Default)]
pub struct ParakeetRuntimeShared {
    ready_processes: Mutex<BTreeMap<FenceKey, ReadyProcess>>,
    started_at: Mutex<BTreeMap<FenceKey, Instant>>,
    launch_requests: Mutex<BTreeMap<Option<String>, ParakeetLaunchConfig>>,
    results: Mutex<ParakeetRuntimeResults>,
    result_available: Condvar,
    #[cfg(any(unix, windows))]
    ready_children: Mutex<BTreeMap<FenceKey, ReadyChild>>,
    #[cfg(any(unix, windows))]
    children: Mutex<BTreeMap<String, LaunchAuthority>>,
    #[cfg(windows)]
    launch_credentials: Mutex<Option<ParakeetLaunchCredentials>>,
    #[cfg(windows)]
    ready_credentials: Mutex<BTreeMap<u16, ParakeetCredentials>>,
}

impl ParakeetRuntimeShared {
    /// Publish credentials only after the independent provider passed its
    /// authenticated health probe. Callers use the monotonically increasing
    /// revision to replace the Sense process tree before the ready result is
    /// applied to the public provider record.
    #[cfg(windows)]
    #[allow(dead_code)]
    fn activate_launch_credentials(&self, port: u16, credentials: ParakeetCredentials) {
        let mut current = self
            .launch_credentials
            .lock()
            .expect("parakeet launch-credentials lock");
        let revision = current
            .as_ref()
            .map_or(1, |previous| previous.revision.saturating_add(1));
        *current = Some(ParakeetLaunchCredentials {
            revision,
            port,
            credentials,
        });
    }

    /// Revoke the inherited capability only when the stopped provider is the
    /// same one that last published it. A late cleanup from an older launch
    /// must not revoke a newer provider's credential.
    #[cfg(windows)]
    #[allow(dead_code)]
    fn revoke_launch_credentials(&self, port: u16) {
        let mut current = self
            .launch_credentials
            .lock()
            .expect("parakeet launch-credentials lock");
        if current
            .as_ref()
            .is_some_and(|credentials| credentials.port == port)
        {
            let revision = current
                .as_ref()
                .expect("checked parakeet launch credentials")
                .revision
                .saturating_add(1);
            *current = Some(ParakeetLaunchCredentials {
                revision,
                port: 0,
                credentials: ParakeetCredentials {
                    token: String::new(),
                    nonce: String::new(),
                },
            });
        }
    }

    /// Return the secret environment for Sense and installation-bound analysis,
    /// paired with its rotation revision. Neither the public provider record
    /// nor the port file carries these values.
    #[cfg(windows)]
    pub fn sense_child_environment(&self) -> Option<(u64, Option<BTreeMap<OsString, OsString>>)> {
        let current = self.launch_credentials.lock().ok()?.as_ref().cloned()?;
        let environment = (!current.credentials.token.is_empty()
            && !current.credentials.nonce.is_empty())
        .then(|| {
            BTreeMap::from([
                (
                    OsString::from("SOLSTONE_PARAKEET_AUTH_TOKEN"),
                    OsString::from(current.credentials.token),
                ),
                (
                    OsString::from("SOLSTONE_PARAKEET_AUTH_NONCE"),
                    OsString::from(current.credentials.nonce),
                ),
                (
                    OsString::from("SOLSTONE_PARAKEET_AUTH_PORT"),
                    OsString::from(current.port.to_string()),
                ),
            ])
        });
        Some((current.revision, environment))
    }

    /// Only the queue's installation-bound analysis launch may supply a runtime.
    /// Empty canonical overrides also suppress inherited, case-insensitive keys.
    #[cfg(windows)]
    pub(crate) fn prepare_queued_child_environment(
        runtime: Option<&Self>,
        environment: &mut BTreeMap<OsString, OsString>,
    ) {
        const KEYS: [&str; 3] = [
            "SOLSTONE_PARAKEET_AUTH_TOKEN",
            "SOLSTONE_PARAKEET_AUTH_NONCE",
            "SOLSTONE_PARAKEET_AUTH_PORT",
        ];
        environment.retain(|key, _| {
            !KEYS
                .iter()
                .any(|name| key.to_string_lossy().eq_ignore_ascii_case(name))
        });
        environment.extend(KEYS.map(|name| (name.into(), OsString::new())));
        if let Some((_, Some(credentials))) = runtime.and_then(Self::sense_child_environment) {
            environment.extend(credentials);
        }
    }

    #[cfg(windows)]
    #[allow(dead_code)]
    fn ready_credentials_for_port(&self, port: u16) -> Option<ParakeetCredentials> {
        self.ready_credentials.lock().ok()?.get(&port).cloned()
    }

    pub fn observe_exited_current_process(
        &self,
        processes: &[ManagedProcess],
        now: Instant,
    ) -> Option<ConfirmedProviderExit> {
        let mut current = processes.iter().filter(|process| process.running);
        let managed = current.next()?;
        if current.next().is_some()
            || self.observe_current_process(processes, now) != ProcessObservation::ConfirmedAbsent
        {
            return None;
        }
        Some(ConfirmedProviderExit {
            managed: managed.clone(),
        })
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn expected_ready_pid(&self, fence: &ProviderFence) -> Option<u32> {
        let ready = self.ready_processes.lock().ok()?;
        if let Some(entry) = ready.get(&FenceKey::from(fence)) {
            return Some(entry.pid);
        }
        if ready.len() == 1 {
            return ready.values().next().map(|entry| entry.pid);
        }
        None
    }

    pub fn record_launch_request(
        &self,
        desired_fingerprint: Option<String>,
        config: ParakeetLaunchConfig,
    ) {
        self.launch_requests
            .lock()
            .expect("parakeet runtime shared lock")
            .insert(desired_fingerprint, config);
    }

    pub fn launch_request_for(
        &self,
        desired_fingerprint: &Option<String>,
    ) -> Option<ParakeetLaunchConfig> {
        self.launch_requests
            .lock()
            .expect("parakeet runtime shared lock")
            .get(desired_fingerprint)
            .cloned()
    }

    pub fn record_truth_result(&self, fence: &ProviderFence, result: ProviderTruthObservation) {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .truth
            .insert(FenceKey::from(fence), result);
        self.result_available.notify_all();
    }

    pub fn take_truth_result(&self, fence: &ProviderFence) -> Option<ProviderTruthObservation> {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .truth
            .remove(&FenceKey::from(fence))
    }

    pub fn wait_for_truth_result(&self, fence: &ProviderFence) -> ProviderTruthObservation {
        let key = FenceKey::from(fence);
        let mut results = self.results.lock().expect("parakeet runtime shared lock");
        loop {
            if let Some(result) = results.truth.remove(&key) {
                return result;
            }
            results = self
                .result_available
                .wait(results)
                .expect("parakeet runtime shared lock");
        }
    }

    pub fn record_launch_result(&self, fence: &ProviderFence, result: ProviderLaunchOutcome) {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .launch
            .insert(FenceKey::from(fence), result);
        self.result_available.notify_all();
    }

    pub fn take_launch_result(&self, fence: &ProviderFence) -> Option<ProviderLaunchOutcome> {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .launch
            .remove(&FenceKey::from(fence))
    }

    pub fn wait_for_launch_result(&self, fence: &ProviderFence) -> ProviderLaunchOutcome {
        let key = FenceKey::from(fence);
        let mut results = self.results.lock().expect("parakeet runtime shared lock");
        loop {
            if let Some(result) = results.launch.remove(&key) {
                return result;
            }
            results = self
                .result_available
                .wait(results)
                .expect("parakeet runtime shared lock");
        }
    }

    pub fn record_stop_cleanup_result(
        &self,
        fence: &ProviderFence,
        result: ProviderStopCleanupOutcome,
    ) {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .stop_cleanup
            .insert(FenceKey::from(fence), result);
        self.result_available.notify_all();
    }

    pub fn take_stop_cleanup_result(
        &self,
        fence: &ProviderFence,
    ) -> Option<ProviderStopCleanupOutcome> {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .stop_cleanup
            .remove(&FenceKey::from(fence))
    }

    pub fn wait_for_stop_cleanup_result(
        &self,
        fence: &ProviderFence,
    ) -> ProviderStopCleanupOutcome {
        let key = FenceKey::from(fence);
        let mut results = self.results.lock().expect("parakeet runtime shared lock");
        loop {
            if let Some(result) = results.stop_cleanup.remove(&key) {
                return result;
            }
            results = self
                .result_available
                .wait(results)
                .expect("parakeet runtime shared lock");
        }
    }

    pub fn record_probe_result(&self, fence: &ProviderFence, result: ProviderProbeOutcome) {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .probe
            .insert(FenceKey::from(fence), result);
        self.result_available.notify_all();
    }

    pub fn take_probe_result(&self, fence: &ProviderFence) -> Option<ProviderProbeOutcome> {
        self.results
            .lock()
            .expect("parakeet runtime shared lock")
            .probe
            .remove(&FenceKey::from(fence))
    }

    pub fn wait_for_probe_result(&self, fence: &ProviderFence) -> ProviderProbeOutcome {
        let key = FenceKey::from(fence);
        let mut results = self.results.lock().expect("parakeet runtime shared lock");
        loop {
            if let Some(result) = results.probe.remove(&key) {
                return result;
            }
            results = self
                .result_available
                .wait(results)
                .expect("parakeet runtime shared lock");
        }
    }

    pub fn record_ready_process(&self, fence: &ProviderFence, process: ReadyProcess) {
        self.ready_processes
            .lock()
            .expect("parakeet runtime shared lock")
            .insert(FenceKey::from(fence), process);
    }

    #[cfg(test)]
    fn record_ready_observation_for_test(
        &self,
        fence: &ProviderFence,
        process: ReadyProcess,
        started_at: Instant,
    ) {
        let key = FenceKey::from(fence);
        self.ready_processes
            .lock()
            .expect("parakeet runtime shared lock")
            .insert(key.clone(), process);
        self.started_at
            .lock()
            .expect("parakeet runtime shared lock")
            .insert(key, started_at);
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn register_ready_process(
        &self,
        fence: &ProviderFence,
        authority: LaunchAuthority,
        process: ReadyProcess,
        started_at: Instant,
    ) {
        let key = FenceKey::from(fence);
        let mut ready_processes = self
            .ready_processes
            .lock()
            .expect("parakeet runtime shared lock");
        let mut ready_children = self
            .ready_children
            .lock()
            .expect("parakeet runtime shared lock");
        let mut started = self
            .started_at
            .lock()
            .expect("parakeet runtime shared lock");
        insert_ready_tuple(
            key,
            process.clone(),
            ReadyChild {
                process_id: process.process_id.clone(),
                authority,
            },
            started_at,
            &mut ready_processes,
            &mut ready_children,
            &mut started,
        );
    }

    #[cfg(any(unix, windows))]
    fn retain_child(&self, process_id: String, authority: LaunchAuthority) {
        self.children
            .lock()
            .expect("parakeet runtime shared lock")
            .insert(process_id, authority);
    }

    #[cfg(any(unix, windows))]
    fn take_child(&self, process_id: &str) -> Option<LaunchAuthority> {
        self.children
            .lock()
            .expect("parakeet runtime shared lock")
            .remove(process_id)
    }

    #[cfg(any(unix, windows))]
    fn take_ready_child(&self, fence: &ProviderFence) -> Option<(String, LaunchAuthority)> {
        let mut ready_children = self
            .ready_children
            .lock()
            .expect("parakeet runtime shared lock");
        let ready_child = ready_children.remove(&FenceKey::from(fence))?;
        Some((ready_child.process_id, ready_child.authority))
    }

    #[cfg(any(unix, windows))]
    fn retain_ready_child(
        &self,
        fence: &ProviderFence,
        process_id: String,
        authority: LaunchAuthority,
    ) {
        self.ready_children
            .lock()
            .expect("parakeet runtime shared lock")
            .insert(
                FenceKey::from(fence),
                ReadyChild {
                    process_id,
                    authority,
                },
            );
    }

    #[cfg(any(unix, windows))]
    fn remove_ready_process(&self, fence: &ProviderFence) {
        let key = FenceKey::from(fence);
        let mut ready_processes = self
            .ready_processes
            .lock()
            .expect("parakeet runtime shared lock");
        let mut ready_children = self
            .ready_children
            .lock()
            .expect("parakeet runtime shared lock");
        let mut started = self
            .started_at
            .lock()
            .expect("parakeet runtime shared lock");
        remove_ready_tuple(
            &key,
            &mut ready_processes,
            &mut ready_children,
            &mut started,
        );
    }

    #[cfg(not(any(unix, windows)))]
    fn remove_ready_process(&self, fence: &ProviderFence) {
        let key = FenceKey::from(fence);
        self.ready_processes
            .lock()
            .expect("parakeet runtime shared lock")
            .remove(&key);
        self.started_at
            .lock()
            .expect("parakeet runtime shared lock")
            .remove(&key);
    }

    pub fn observe_current_process(
        &self,
        processes: &[ManagedProcess],
        now: Instant,
    ) -> ProcessObservation {
        let Ok(ready_processes) = self.ready_processes.lock() else {
            return ProcessObservation::Indeterminate;
        };
        #[cfg(any(unix, windows))]
        {
            let Ok(mut ready_children) = self.ready_children.lock() else {
                return ProcessObservation::Indeterminate;
            };
            let Ok(started) = self.started_at.lock() else {
                return ProcessObservation::Indeterminate;
            };
            let Ok(children) = self.children.lock() else {
                return ProcessObservation::Indeterminate;
            };
            let ready_child_identities = ready_children
                .iter()
                .map(|(key, child)| {
                    (
                        key.clone(),
                        ReadyChildIdentity {
                            process_id: child.process_id.clone(),
                            pid: child.authority.pid(),
                        },
                    )
                })
                .collect();
            let unfenced_child_ids = children.keys().cloned().collect();
            match resolve_current_process(
                processes,
                &ready_processes,
                &started,
                &ready_child_identities,
                &unfenced_child_ids,
            ) {
                CurrentProcessResolution::Coherent {
                    fence,
                    ready,
                    started_at,
                } => {
                    let Some(child) = ready_children.get_mut(&fence) else {
                        return ProcessObservation::Indeterminate;
                    };
                    classify_process_observation(
                        1,
                        false,
                        Some(ProcessObservationTuple {
                            reference: ready.process_id,
                            pid: ready.pid,
                            started_at,
                            poll: child.authority.poll(),
                        }),
                        now,
                    )
                }
                CurrentProcessResolution::Absent => ProcessObservation::ConfirmedAbsent,
                CurrentProcessResolution::Ambiguous => ProcessObservation::Indeterminate,
            }
        }
        #[cfg(not(any(unix, windows)))]
        {
            let Ok(started) = self.started_at.lock() else {
                return ProcessObservation::Indeterminate;
            };
            let no_ready_children = BTreeMap::new();
            let no_children = BTreeSet::new();
            match resolve_current_process(
                processes,
                &ready_processes,
                &started,
                &no_ready_children,
                &no_children,
            ) {
                CurrentProcessResolution::Absent => ProcessObservation::ConfirmedAbsent,
                CurrentProcessResolution::Coherent { .. } | CurrentProcessResolution::Ambiguous => {
                    ProcessObservation::Indeterminate
                }
            }
        }
    }
}

impl ReadyProcessLookup for ParakeetRuntimeShared {
    fn ready_process_for_fence(&self, fence: &ProviderFence) -> Option<ReadyProcess> {
        self.ready_processes
            .lock()
            .expect("parakeet runtime shared lock")
            .get(&FenceKey::from(fence))
            .cloned()
    }

    fn ready_process_for_id(&self, process_id: &str) -> Option<ReadyProcess> {
        self.ready_processes
            .lock()
            .expect("parakeet runtime shared lock")
            .values()
            .find(|process| process.process_id == process_id)
            .cloned()
    }
}

pub struct ParakeetLifecycleSeam {
    shared: Arc<ParakeetRuntimeShared>,
    clock: Arc<dyn RuntimeClock>,
    journal_path: Option<PathBuf>,
    warmup_timeout: Duration,
    warmup_poll_interval: Duration,
    termination_timeout: Duration,
}

impl ParakeetLifecycleSeam {
    pub fn new(shared: Arc<ParakeetRuntimeShared>, clock: Arc<dyn RuntimeClock>) -> Self {
        Self::with_timeouts(
            shared,
            clock,
            Duration::from_secs(300),
            Duration::from_millis(50),
            SERVICE_SHUTDOWN_TIMEOUT,
        )
    }

    pub fn with_timeouts(
        shared: Arc<ParakeetRuntimeShared>,
        clock: Arc<dyn RuntimeClock>,
        warmup_timeout: Duration,
        warmup_poll_interval: Duration,
        termination_timeout: Duration,
    ) -> Self {
        Self {
            shared,
            clock,
            journal_path: std::env::var_os("SOLSTONE_JOURNAL").map(PathBuf::from),
            warmup_timeout,
            warmup_poll_interval,
            termination_timeout,
        }
    }

    pub fn with_journal(mut self, journal_path: impl Into<PathBuf>) -> Self {
        self.journal_path = Some(journal_path.into());
        self
    }
}

impl LifecycleSeam for ParakeetLifecycleSeam {
    fn dispatch_start(&mut self, state: &ProviderRuntimeState, fence: &ProviderFence) {
        let shared = Arc::clone(&self.shared);
        let _clock = Arc::clone(&self.clock);
        let launch = shared.launch_request_for(&state.desired_fingerprint);
        let fence = fence.clone();
        let journal_path = self.journal_path.clone();
        let warmup_timeout = self.warmup_timeout;
        let warmup_poll_interval = self.warmup_poll_interval;
        thread::spawn(move || {
            let outcome = launch
                .map(|launch| {
                    start_parakeet(
                        &shared,
                        &launch,
                        &fence,
                        journal_path.as_deref(),
                        warmup_timeout,
                        warmup_poll_interval,
                    )
                })
                .unwrap_or_else(launch_failed);
            // PR_SET_PDEATHSIG tracks the creating *thread*, Linux-only.
            // Stay alive while the child is live so exiting this worker does
            // not SIGKILL it; stop polling once terminate() (or exit) reaps it.
            #[cfg(target_os = "linux")]
            let hold_pid = outcome.managed.as_ref().map(|managed| managed.pid);
            #[cfg(not(target_os = "linux"))]
            let _hold_pid: Option<u32> = None;
            shared.record_launch_result(&fence, outcome);
            #[cfg(target_os = "linux")]
            if let Some(pid) = hold_pid {
                crate::process::hold_while_instance_live(pid);
            }
        });
    }

    fn dispatch_stop(&mut self, state: &ProviderRuntimeState, fence: &ProviderFence) {
        let shared = Arc::clone(&self.shared);
        let fence = fence.clone();
        let request = state.pending_stop_request.clone();
        let stop_cancelled = state.stop_cancelled;
        let journal_path = self.journal_path.clone();
        let termination_timeout = self.termination_timeout;
        thread::spawn(move || {
            let outcome = stop_parakeet(
                &shared,
                request.as_ref(),
                stop_cancelled,
                journal_path.as_deref(),
                termination_timeout,
            );
            shared.record_stop_cleanup_result(&fence, outcome);
        });
    }
}

pub struct ParakeetProbeSeam {
    shared: Arc<ParakeetRuntimeShared>,
    journal_path: PathBuf,
}

impl ParakeetProbeSeam {
    pub fn new(shared: Arc<ParakeetRuntimeShared>, journal_path: impl Into<PathBuf>) -> Self {
        Self {
            shared,
            journal_path: journal_path.into(),
        }
    }
}

impl ProbeSeam for ParakeetProbeSeam {
    fn dispatch_probe(&mut self, state: &ProviderRuntimeState, fence: &ProviderFence) {
        let shared = Arc::clone(&self.shared);
        let journal_path = self.journal_path.clone();
        let fence = fence.clone();
        let launch = shared.launch_request_for(&state.desired_fingerprint);
        thread::spawn(move || {
            let outcome = match launch {
                #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                Some(_) => probe_parakeet(&shared, &fence, &journal_path),
                #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
                Some(_) => {
                    let _ = journal_path;
                    probe_unavailable()
                }
                None => probe_unavailable(),
            };
            shared.record_probe_result(&fence, outcome);
        });
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn run_parakeet_ipc<T, F>(future: F) -> Result<T, ClientError>
where
    F: std::future::Future<Output = Result<T, ClientError>>,
{
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    runtime.block_on(future)
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn probe_health_ipc(
    journal_path: &std::path::Path,
    timeout: Duration,
) -> Result<HealthResponse, ClientError> {
    run_parakeet_ipc(async {
        let mut client = connect_journal(journal_path, timeout).await?;
        client.health(timeout).await
    })
}

/// Lifecycle probe against the singleton Parakeet IPC endpoint. Requires both
/// `HealthStatus::Ready` and `resp.pid == managed_pid` so a lingering process
/// from another launch cannot masquerade as the currently managed helper.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn probe_parakeet(
    shared: &ParakeetRuntimeShared,
    fence: &ProviderFence,
    journal_path: &std::path::Path,
) -> ProviderProbeOutcome {
    let Some(expected_pid) = shared.expected_ready_pid(fence) else {
        return probe_unavailable();
    };
    match probe_health_ipc(journal_path, HEALTH_PROBE_TIMEOUT) {
        Ok(resp) if resp.status == HealthStatus::Ready && resp.pid == expected_pid => {
            ProviderProbeOutcome {
                status: super::model::ProbeStatus::Ready,
                reason_code: ReasonCode::known("probe-ready"),
            }
        }
        Ok(_) | Err(_) => probe_unavailable(),
    }
}

/// Perform a bounded IPC health read against the journal's Parakeet helper.
/// Doctor-facing and intentionally PID-agnostic because doctor runs outside the
/// supervisor process.
pub fn probe_parakeet_cpp_server(
    journal_path: &std::path::Path,
    timeout: Duration,
) -> Result<(), String> {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    {
        match probe_health_ipc(journal_path, timeout) {
            Ok(resp) if resp.status == HealthStatus::Ready => Ok(()),
            Ok(resp) => Err(format!("parakeet helper status is {:?}", resp.status)),
            Err(error) => Err(error.to_string()),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        let _ = (journal_path, timeout);
        Err("parakeet-cpp health probe is unsupported on this platform".to_owned())
    }
}

fn probe_unavailable() -> ProviderProbeOutcome {
    ProviderProbeOutcome {
        status: super::model::ProbeStatus::Unavailable,
        reason_code: ReasonCode::known("proof-observation-unavailable"),
    }
}

fn launch_failed() -> ProviderLaunchOutcome {
    ProviderLaunchOutcome {
        status: LaunchOutcomeStatus::LaunchFailed,
        reason_code: ReasonCode::known("launch-failed"),
        managed: None,
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn build_parakeet_cmd(
    binary_path: &std::path::Path,
    journal_path: &std::path::Path,
    model_path: &std::path::Path,
    backend: &str,
    threads: u32,
) -> Vec<String> {
    vec![
        binary_path.display().to_string(),
        "serve".to_owned(),
        "--journal".to_owned(),
        journal_path.display().to_string(),
        "--model".to_owned(),
        model_path.display().to_string(),
        "--backend".to_owned(),
        backend.to_owned(),
        "--threads".to_owned(),
        threads.to_string(),
    ]
}

#[cfg(windows)]
const MAX_REQUEST_BYTES: usize = solstone_core_parakeet_wire::DEFAULT_MAX_REQUEST_BODY_BYTES;
#[cfg(windows)]
const MAX_AUDIO_SECONDS: usize = 300;
#[cfg(windows)]
const MAX_OUTPUT_BYTES: usize = 8 * 1024 * 1024;
#[cfg(windows)]
const REQUEST_DEADLINE: Duration = Duration::from_secs(300);
#[cfg(windows)]
const PROVIDER_CPU_RATE_PER_10_000: u32 = 5_000;
#[cfg(windows)]
const PROVIDER_COMMITTED_MEMORY_BYTES: usize = 3 * 1024 * 1024 * 1024;

#[cfg(windows)]
#[allow(dead_code)]
fn fresh_parakeet_credentials() -> Option<ParakeetCredentials> {
    let mut token = [0_u8; 32];
    let mut nonce = [0_u8; 32];
    getrandom::fill(&mut token).ok()?;
    getrandom::fill(&mut nonce).ok()?;
    Some(ParakeetCredentials {
        token: hex_encode(&token),
        nonce: hex_encode(&nonce),
    })
}

#[cfg(windows)]
#[allow(dead_code)]
fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

#[cfg(windows)]
fn controlled_windows_environment(
    launch: &ParakeetLaunchConfig,
) -> Option<BTreeMap<OsString, OsString>> {
    if launch.binary_backend != "cpu"
        || launch.gpu_index.is_some()
        || launch.placement != ParakeetPlacement::Cpu
        || launch.env_updates != parakeet_cpu_environment()
    {
        return None;
    }
    let system_root = std::env::var_os("SystemRoot")?;
    if system_root.is_empty() {
        return None;
    }
    let mut environment = parakeet_cpu_environment()
        .into_iter()
        .map(|(key, value)| (OsString::from(key), OsString::from(value)))
        .collect::<BTreeMap<_, _>>();
    environment.insert(OsString::from("SystemRoot"), system_root);
    environment
        .extend(solstone_core_distribution::manifest_verify::signed_package_pin_environment());
    Some(environment)
}

#[cfg(windows)]
fn controlled_windows_arguments(
    journal_path: &std::path::Path,
    model_path: &std::path::Path,
    threads: u32,
) -> Vec<String> {
    vec![
        "serve".to_owned(),
        "--journal".to_owned(),
        journal_path.display().to_string(),
        "--model".to_owned(),
        model_path.display().to_string(),
        "--backend".to_owned(),
        "cpu".to_owned(),
        "--threads".to_owned(),
        threads.to_string(),
        "--max-audio-seconds".to_owned(),
        MAX_AUDIO_SECONDS.to_string(),
        "--max-request-bytes".to_owned(),
        MAX_REQUEST_BYTES.to_string(),
        "--max-output-bytes".to_owned(),
        MAX_OUTPUT_BYTES.to_string(),
        "--deadline-ms".to_owned(),
        REQUEST_DEADLINE.as_millis().to_string(),
    ]
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn unlink_stale_port_file(journal_path: &std::path::Path) {
    let path = journal_path.join("health").join("parakeet-cpp.port");
    let _ = std::fs::remove_file(path);
}

/// Publish where this server runs, beside the port file the transcribe stage
/// reads, in the runtime's journal. It is written before the spawn, and the
/// port only after warmup, so a published port never pairs with an older
/// placement. If the write fails the old file is removed, and transcripts fall
/// back to the configured device.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn publish_placement(journal_path: Option<&std::path::Path>, placement: ParakeetPlacement) {
    let Some(journal_path) = journal_path else {
        return;
    };
    let path = journal_path.join("health").join("parakeet-cpp.placement");
    if solstone_core_journal_io::write_text(
        &path,
        placement.as_str(),
        solstone_core_journal_io::AtomicWriteOptions::default(),
    )
    .is_err()
    {
        let _ = std::fs::remove_file(&path);
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn start_parakeet(
    shared: &ParakeetRuntimeShared,
    launch: &ParakeetLaunchConfig,
    fence: &ProviderFence,
    journal_path: Option<&std::path::Path>,
    warmup_timeout: Duration,
    warmup_poll_interval: Duration,
) -> ProviderLaunchOutcome {
    let Some(journal_path) = journal_path else {
        return launch_failed();
    };
    unlink_stale_port_file(journal_path);
    publish_placement(Some(journal_path), launch.placement);
    let cmd = build_parakeet_cmd(
        &launch.binary_path,
        journal_path,
        &launch.model_path,
        &launch.binary_backend,
        launch.threads,
    );
    let authority_res = {
        let Ok(launch_id) = crate::lifecycle::generate_helper_launch_id("parakeet-provider") else {
            return launch_failed();
        };
        crate::process::launch_generation_child(
            Disposition::IndependentLongLived,
            journal_path,
            launch_id,
            || spawn_parakeet(&cmd, journal_path, &launch.env_updates),
            Box::new(|child, timeout| {
                crate::process::terminate(child, timeout)
                    .map(|_| ())
                    .map_err(|error| LaunchError::Terminate(std::io::Error::other(error)))
            }),
        )
    };
    let mut authority = match authority_res {
        Ok(authority) => authority,
        Err(_) => return launch_failed(),
    };
    let started_at = Instant::now();
    let process_id = format!("parakeet:{}", authority.pid());
    let pid = authority.pid();
    let deadline = std::time::Instant::now() + warmup_timeout;
    loop {
        if let Ok(Some(_)) = authority.poll() {
            return ProviderLaunchOutcome {
                status: LaunchOutcomeStatus::Exited,
                reason_code: ReasonCode::known("process-exited"),
                managed: None,
            };
        }
        if matches!(
            probe_health_ipc(journal_path, HEALTH_PROBE_TIMEOUT),
            Ok(resp) if resp.status == HealthStatus::Ready && resp.pid == pid
        ) {
            let managed = ManagedProcess {
                id: process_id.clone(),
                pid,
                name: PARAKEET_SERVER_PROCESS_NAME.into(),
                running: true,
                fence: Some(fence.clone()),
            };
            shared.register_ready_process(
                fence,
                authority,
                ReadyProcess {
                    process_id,
                    process_name: PARAKEET_SERVER_PROCESS_NAME.into(),
                    pid,
                    // Schema retains numeric `port` (0 = socket/pipe IPC, no TCP port) until cleanup.
                    port: 0,
                },
                started_at,
            );
            return ProviderLaunchOutcome {
                status: LaunchOutcomeStatus::Ready,
                reason_code: ReasonCode::known("probe-ready"),
                managed: Some(managed),
            };
        }
        if std::time::Instant::now() >= deadline {
            let managed = ManagedProcess {
                id: process_id.clone(),
                pid,
                name: PARAKEET_SERVER_PROCESS_NAME.into(),
                running: true,
                fence: None,
            };
            shared.retain_child(process_id, authority);
            return ProviderLaunchOutcome {
                status: LaunchOutcomeStatus::WarmupTimeout,
                reason_code: ReasonCode::known("warmup-timeout"),
                managed: Some(managed),
            };
        }
        thread::sleep(warmup_poll_interval);
    }
}

#[cfg(windows)]
fn start_parakeet(
    shared: &ParakeetRuntimeShared,
    launch: &ParakeetLaunchConfig,
    fence: &ProviderFence,
    journal_path: Option<&std::path::Path>,
    warmup_timeout: Duration,
    warmup_poll_interval: Duration,
) -> ProviderLaunchOutcome {
    let Some(package_root) = launch.package_root.as_ref() else {
        return launch_failed();
    };
    let Some(current_directory) = launch.binary_path.parent() else {
        return launch_failed();
    };
    let effective_journal = journal_path.unwrap_or(&launch.journal_path);
    unlink_stale_port_file(effective_journal);
    publish_placement(Some(effective_journal), launch.placement);
    let Some(environment) = controlled_windows_environment(launch) else {
        return launch_failed();
    };
    let arguments =
        controlled_windows_arguments(effective_journal, &launch.model_path, launch.threads);
    let mut authority = match launch_independent_provider(IndependentProviderRequest {
        package_root: package_root.clone(),
        executable: launch.binary_path.clone(),
        current_directory: current_directory.to_path_buf(),
        arguments,
        environment,
        resource_limits: Some(IndependentProviderResourceLimits {
            cpu_rate_per_10_000: PROVIDER_CPU_RATE_PER_10_000,
            committed_memory_bytes: PROVIDER_COMMITTED_MEMORY_BYTES,
        }),
        resources: Default::default(),
        spawn_options: SpawnOptions {
            journal_root: effective_journal.to_path_buf(),
            reference: format!("parakeet-provider:{}", fence.generation),
            day: None,
            sink: None,
            environment: BTreeMap::new(),
        },
    }) {
        Ok(authority) => authority,
        Err(_) => return launch_failed(),
    };
    let started_at = Instant::now();
    let process_id = format!("parakeet:{}", authority.pid());
    let pid = authority.pid();
    let deadline = Instant::now() + warmup_timeout;
    loop {
        if let Ok(Some(_)) = authority.poll() {
            return ProviderLaunchOutcome {
                status: LaunchOutcomeStatus::Exited,
                reason_code: ReasonCode::known("process-exited"),
                managed: None,
            };
        }
        if matches!(
            probe_health_ipc(effective_journal, HEALTH_PROBE_TIMEOUT),
            Ok(resp) if resp.status == HealthStatus::Ready && resp.pid == pid
        ) {
            let managed = ManagedProcess {
                id: process_id.clone(),
                pid,
                name: PARAKEET_SERVER_PROCESS_NAME.into(),
                running: true,
                fence: Some(fence.clone()),
            };
            shared.register_ready_process(
                fence,
                authority,
                ReadyProcess {
                    process_id,
                    process_name: PARAKEET_SERVER_PROCESS_NAME.into(),
                    pid,
                    // Schema retains numeric `port` (0 = private named pipe, no TCP port) until cleanup.
                    port: 0,
                },
                started_at,
            );
            return ProviderLaunchOutcome {
                status: LaunchOutcomeStatus::Ready,
                reason_code: ReasonCode::known("probe-ready"),
                managed: Some(managed),
            };
        }
        if Instant::now() >= deadline {
            let managed = ManagedProcess {
                id: process_id.clone(),
                pid,
                name: PARAKEET_SERVER_PROCESS_NAME.into(),
                running: true,
                fence: None,
            };
            shared.retain_child(process_id, authority);
            return ProviderLaunchOutcome {
                status: LaunchOutcomeStatus::WarmupTimeout,
                reason_code: ReasonCode::known("warmup-timeout"),
                managed: Some(managed),
            };
        }
        thread::sleep(warmup_poll_interval);
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn start_parakeet(
    _: &ParakeetRuntimeShared,
    _: &ParakeetLaunchConfig,
    _: &ProviderFence,
    _: Option<&std::path::Path>,
    _: Duration,
    _: Duration,
) -> ProviderLaunchOutcome {
    launch_failed()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn spawn_parakeet(
    cmd: &[String],
    journal_path: &std::path::Path,
    env_updates: &BTreeMap<String, String>,
) -> std::io::Result<Child> {
    let (program, arguments) = cmd.split_first().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "parakeet launch command has no argv",
        )
    })?;
    let mut command = Command::new(program);
    crate::process::remove_launch_only_environment(&mut command);
    command
        .args(arguments)
        .env("SOLSTONE_JOURNAL", journal_path)
        .envs(env_updates);
    apply_parent_death_kill(&mut command);
    command.spawn()
}

/// Request a graceful IPC shutdown *only* when the singleton endpoint reports
/// `health.pid == expected_pid`, so orphan cleanup never stops a live replacement.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn request_graceful_shutdown_if_pid_matches(
    journal_path: &std::path::Path,
    expected_pid: u32,
    timeout: Duration,
) -> bool {
    run_parakeet_ipc(async {
        let mut client = connect_journal(journal_path, timeout).await?;
        let health = client.health(timeout).await?;
        if health.pid != expected_pid {
            return Ok(false);
        }
        client.shutdown(timeout).await?;
        Ok(true)
    })
    .unwrap_or(false)
}

fn stop_parakeet(
    shared: &ParakeetRuntimeShared,
    request: Option<&super::model::ProviderStopCleanupRequest>,
    stop_cancelled: bool,
    journal_path: Option<&std::path::Path>,
    termination_timeout: Duration,
) -> ProviderStopCleanupOutcome {
    let reason_code = request
        .and_then(|request| request.target_reason_code.clone())
        .unwrap_or_else(|| ReasonCode::known("cleanup-succeeded"));
    if stop_cancelled || request.is_none() {
        return ProviderStopCleanupOutcome {
            status: StopCleanupStatus::Cancelled,
            reason_code,
            managed: None,
        };
    }
    #[cfg(any(unix, windows))]
    {
        let request = request.expect("checked above");
        let fence = request.managed.fence.as_ref();
        let taken = match fence {
            Some(fence) => shared.take_ready_child(fence),
            None => shared
                .take_child(&request.managed.id)
                .map(|authority| (request.managed.id.clone(), authority)),
        };
        let Some((process_id, mut authority)) = taken else {
            if let Some(fence) = fence {
                shared.remove_ready_process(fence);
            }
            return ProviderStopCleanupOutcome {
                status: StopCleanupStatus::Stopped,
                reason_code,
                managed: None,
            };
        };
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        if !request.orphaned_start_outcome
            && let Some(journal_path) = journal_path
            && request_graceful_shutdown_if_pid_matches(
                journal_path,
                request.managed.pid,
                HEALTH_PROBE_TIMEOUT,
            )
        {
            let grace = termination_timeout.min(Duration::from_secs(2));
            let deadline = Instant::now() + grace;
            while Instant::now() < deadline {
                if matches!(authority.poll(), Ok(Some(_))) {
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        let _ = journal_path;
        match authority.terminate(termination_timeout) {
            Ok(()) => {
                if let Some(fence) = fence {
                    shared.remove_ready_process(fence);
                }
                ProviderStopCleanupOutcome {
                    status: StopCleanupStatus::Stopped,
                    reason_code,
                    managed: None,
                }
            }
            Err(_) => {
                if let Some(fence) = fence {
                    shared.retain_ready_child(fence, process_id, authority);
                } else {
                    shared.retain_child(process_id, authority);
                }
                ProviderStopCleanupOutcome {
                    status: StopCleanupStatus::CleanupFailed,
                    reason_code: ReasonCode::known("cleanup-attempt-failed"),
                    managed: None,
                }
            }
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        if let Some(request) = request
            && let Some(fence) = request.managed.fence.as_ref()
        {
            shared.remove_ready_process(fence);
        }
        let _ = (journal_path, termination_timeout);
        ProviderStopCleanupOutcome {
            status: StopCleanupStatus::Stopped,
            reason_code,
            managed: None,
        }
    }
}

/// Framed IPC fixture server shared by `solstone-system-test-child` across
/// `solstone-core-system` and `solstone-core` without giving `solstone-core`
/// a direct `solstone-core-parakeet-wire` dependency.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
#[doc(hidden)]
pub fn run_parakeet_test_child_ipc_server(
    journal_dir: &std::path::Path,
    model_path: &std::path::Path,
    backend: &str,
) -> Result<(), String> {
    use solstone_core_parakeet_wire::{
        DEFAULT_MAX_AUDIO_SECONDS, DEFAULT_MAX_OUTPUT_BYTES, DEFAULT_MAX_REQUEST_BODY_BYTES,
        ErrorCode, ErrorResponse, Frame, MessageKind, NormalizedTranscript, NormalizedWord,
        SAMPLE_RATE, ShutdownAck, TranscribePcmRequest, TranscribePcmResponse, read_frame,
        sha256_hex, write_frame,
    };
    use std::sync::atomic::{AtomicBool, Ordering};

    let marker = std::fs::read_to_string(model_path).unwrap_or_else(|_| {
        model_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    let mode = marker.trim().to_owned();
    if mode == "exit-early" || mode == "test-exit" {
        std::process::exit(1);
    }
    if mode == "test-hold" {
        std::thread::sleep(Duration::from_secs(30));
        return Ok(());
    }
    #[cfg(unix)]
    if mode == "test-ready-block-term" {
        // SAFETY: ignoring SIGTERM inside the standalone test child process fixture.
        #[allow(unsafe_code)]
        let _ = unsafe {
            nix::sys::signal::signal(
                nix::sys::signal::Signal::SIGTERM,
                nix::sys::signal::SigHandler::SigIgn,
            )
        };
    }
    let backend = backend.to_owned();
    let shutdown = Arc::new(AtomicBool::new(false));
    let notify = Arc::new(tokio::sync::Notify::new());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|error| error.to_string())?;

    async fn serve_conn<S>(
        mut stream: S,
        mode: String,
        backend: String,
        shutdown: Arc<AtomicBool>,
        notify: Arc<tokio::sync::Notify>,
    ) where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
    {
        let status = if mode == "never-ready" {
            HealthStatus::Loading
        } else {
            HealthStatus::Ready
        };
        let pid = std::process::id();
        let device = if backend == "vulkan" { "gpu" } else { "cpu" }.to_owned();
        loop {
            let Ok(frame) = read_frame(&mut stream, DEFAULT_MAX_REQUEST_BODY_BYTES).await else {
                break;
            };
            let reply = match frame.kind {
                MessageKind::HealthRequest => Frame::encode_json(
                    MessageKind::HealthResponse,
                    &HealthResponse {
                        status,
                        abi_version: 10,
                        lib_version: "0.6.1-fixture".to_owned(),
                        backend: backend.clone(),
                        device: device.clone(),
                        threads: 1,
                        pid,
                        max_audio_seconds: DEFAULT_MAX_AUDIO_SECONDS,
                        max_request_bytes: DEFAULT_MAX_REQUEST_BODY_BYTES,
                        max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
                    },
                    Vec::new(),
                ),
                MessageKind::TranscribePcmRequest => match frame
                    .decode_header::<TranscribePcmRequest>()
                {
                    Ok(req) if status == HealthStatus::Ready => {
                        let transcript = NormalizedTranscript {
                            text: "fixture ready".to_owned(),
                            frame_sec: 0.08,
                            duration: f64::from(req.samples_len) / f64::from(SAMPLE_RATE),
                            words: vec![
                                NormalizedWord {
                                    word: "fixture".to_owned(),
                                    start: 0.0,
                                    end: 0.25,
                                    conf: Some(0.95),
                                },
                                NormalizedWord {
                                    word: "ready".to_owned(),
                                    start: 0.3,
                                    end: 0.6,
                                    conf: None,
                                },
                            ],
                        };
                        let body = serde_json::to_vec(&transcript).unwrap_or_default();
                        let digest = sha256_hex(&frame.body);
                        Frame::encode_json(
                            MessageKind::TranscribePcmResponse,
                            &TranscribePcmResponse {
                                request_id: req.request_id,
                                audio_sha256: digest,
                                duration_sec: f64::from(req.samples_len) / f64::from(SAMPLE_RATE),
                                elapsed_ms: 1,
                            },
                            body,
                        )
                    }
                    Ok(req) => Frame::encode_json(
                        MessageKind::ErrorResponse,
                        &ErrorResponse::new(Some(req.request_id), ErrorCode::NotReady, "loading"),
                        Vec::new(),
                    ),
                    Err(_) => Frame::encode_json(
                        MessageKind::ErrorResponse,
                        &ErrorResponse::new(None, ErrorCode::BadRequest, "bad header"),
                        Vec::new(),
                    ),
                },
                MessageKind::ShutdownRequest => {
                    shutdown.store(true, Ordering::Release);
                    notify.notify_waiters();
                    let ack =
                        Frame::encode_json(MessageKind::ShutdownAck, &ShutdownAck {}, Vec::new());
                    if let Ok(ack) = ack {
                        let _ = write_frame(&mut stream, &ack, DEFAULT_MAX_OUTPUT_BYTES).await;
                    }
                    break;
                }
                _ => Frame::encode_json(
                    MessageKind::ErrorResponse,
                    &ErrorResponse::new(None, ErrorCode::BadRequest, "unsupported frame"),
                    Vec::new(),
                ),
            };
            let Ok(reply) = reply else {
                break;
            };
            if write_frame(&mut stream, &reply, DEFAULT_MAX_OUTPUT_BYTES)
                .await
                .is_err()
            {
                break;
            }
        }
    }

    rt.block_on(async {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            use solstone_core_parakeet_wire::transport::unix::{
                UnixSocketLease, peer_is_this_account, resolve_unix_socket_path,
            };
            let resolved = resolve_unix_socket_path(journal_dir).map_err(|e| e.to_string())?;
            let lease = UnixSocketLease::bind(&resolved)
                .await
                .map_err(|e| e.to_string())?;
            loop {
                if shutdown.load(Ordering::Acquire) {
                    break;
                }
                tokio::select! {
                    _ = notify.notified() => break,
                    accepted = lease.listener().accept() => {
                        let Ok((stream, _)) = accepted else { continue };
                        if !peer_is_this_account(&stream) {
                            continue;
                        }
                        let mode = mode.clone();
                        let backend = backend.clone();
                        let shutdown = Arc::clone(&shutdown);
                        let notify = Arc::clone(&notify);
                        tokio::spawn(async move {
                            serve_conn(stream, mode, backend, shutdown, notify).await;
                        });
                    }
                }
            }
            drop(lease);
            Ok(())
        }
        #[cfg(windows)]
        {
            use solstone_core_callosum::private_pipe::AsyncPrivatePipeListener;
            use solstone_core_parakeet_wire::transport::logical_socket_path;
            let logical = logical_socket_path(journal_dir);
            if let Some(parent) = logical.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut listener =
                AsyncPrivatePipeListener::bind(&logical).map_err(|e| e.to_string())?;
            loop {
                if shutdown.load(Ordering::Acquire) {
                    break;
                }
                tokio::select! {
                    _ = notify.notified() => break,
                    accepted = listener.accept() => {
                        let Ok(pending) = accepted else { continue };
                        let mode = mode.clone();
                        let backend = backend.clone();
                        let shutdown = Arc::clone(&shutdown);
                        let notify = Arc::clone(&notify);
                        tokio::spawn(async move {
                            let Ok(stream) = pending.admit(Duration::from_secs(5)).await else {
                                return;
                            };
                            serve_conn(stream, mode, backend, shutdown, notify).await;
                        });
                    }
                }
            }
            Ok(())
        }
    })
}

// Stop against an already-gone ready process must drop the leftover
// observation. Double-stop of a live managed child lives in tests/parakeet_stop.rs.
#[cfg(all(test, any(unix, windows)))]
mod tests {
    use super::*;
    use crate::process::ProcessObservation;
    use crate::provider_runtime::model::{ProviderStopCleanupRequest, RuntimePhase};

    #[cfg(windows)]
    #[test]
    fn queued_credentials_resolve_current_rotation_and_shadow_stale_keys() {
        let runtime = ParakeetRuntimeShared::default();
        let mut environment = BTreeMap::from([
            ("solstone_parakeet_auth_token".into(), "stale".into()),
            ("SOLSTONE_PARAKEET_AUTH_NONCE".into(), "stale".into()),
            ("SOLSTONE_PARAKEET_AUTH_PORT".into(), "5015".into()),
            ("KEEP".into(), "value".into()),
        ]);
        for (port, token) in [(5016, "first"), (5017, "second")] {
            runtime.activate_launch_credentials(
                port,
                ParakeetCredentials {
                    token: token.into(),
                    nonce: format!("{token}-nonce"),
                },
            );
            ParakeetRuntimeShared::prepare_queued_child_environment(
                Some(&runtime),
                &mut environment,
            );
            assert_eq!(environment.len(), 4);
            assert_eq!(environment[std::ffi::OsStr::new("KEEP")], "value");
            assert_eq!(
                environment[std::ffi::OsStr::new("SOLSTONE_PARAKEET_AUTH_TOKEN")],
                token
            );
            assert_eq!(
                environment[std::ffi::OsStr::new("SOLSTONE_PARAKEET_AUTH_NONCE")],
                std::ffi::OsString::from(format!("{token}-nonce"))
            );
            assert_eq!(
                environment[std::ffi::OsStr::new("SOLSTONE_PARAKEET_AUTH_PORT")],
                std::ffi::OsString::from(port.to_string())
            );
        }
        runtime.revoke_launch_credentials(5017);
        ParakeetRuntimeShared::prepare_queued_child_environment(Some(&runtime), &mut environment);
        assert!(
            environment
                .iter()
                .filter(|(key, _)| key.to_string_lossy().starts_with("SOLSTONE_PARAKEET_AUTH_"))
                .all(|(_, value)| value.is_empty())
        );
        environment.insert("Solstone_Parakeet_Auth_Token".into(), "stale".into());
        ParakeetRuntimeShared::prepare_queued_child_environment(None, &mut environment);
        assert_eq!(environment.len(), 4);
        assert_eq!(
            environment[std::ffi::OsStr::new("SOLSTONE_PARAKEET_AUTH_TOKEN")],
            ""
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_sense_credentials_rotate_and_only_the_current_provider_can_revoke_them() {
        let shared = ParakeetRuntimeShared::default();
        shared.activate_launch_credentials(
            5016,
            ParakeetCredentials {
                token: "first-token".to_owned(),
                nonce: "first-nonce".to_owned(),
            },
        );
        let (first_revision, first_environment) = shared
            .sense_child_environment()
            .expect("first credential revision");
        assert_eq!(first_revision, 1);
        let first_environment = first_environment.expect("first credential environment");
        assert_eq!(
            first_environment.get(&OsString::from("SOLSTONE_PARAKEET_AUTH_TOKEN")),
            Some(&OsString::from("first-token"))
        );
        assert_eq!(
            first_environment.get(&OsString::from("SOLSTONE_PARAKEET_AUTH_PORT")),
            Some(&OsString::from("5016"))
        );

        shared.activate_launch_credentials(
            5017,
            ParakeetCredentials {
                token: "second-token".to_owned(),
                nonce: "second-nonce".to_owned(),
            },
        );
        shared.revoke_launch_credentials(5016);
        let (second_revision, second_environment) = shared
            .sense_child_environment()
            .expect("second credential revision");
        assert_eq!(second_revision, 2);
        assert_eq!(
            second_environment
                .expect("second credential environment")
                .get(&OsString::from("SOLSTONE_PARAKEET_AUTH_TOKEN")),
            Some(&OsString::from("second-token"))
        );

        shared.revoke_launch_credentials(5017);
        assert_eq!(
            shared.sense_child_environment(),
            Some((3, None)),
            "stopping the current provider revokes Sense's inherited capability"
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_client_capability_is_bound_to_its_provider_port() {
        assert_eq!(
            auth_headers_for_port(
                5016,
                Some("5016"),
                Some("token".to_owned()),
                Some("nonce".to_owned()),
            ),
            Some(("Bearer token".to_owned(), "nonce".to_owned()))
        );
        assert_eq!(
            auth_headers_for_port(
                5017,
                Some("5016"),
                Some("token".to_owned()),
                Some("nonce".to_owned()),
            ),
            None,
            "a mutable port record must not redirect the capability"
        );
    }

    #[test]
    fn already_gone_ready_cleanup_removes_parakeet_observation_residue() {
        let shared = ParakeetRuntimeShared::default();
        let fence = ProviderFence {
            incarnation: "incarnation".to_owned(),
            generation: 2,
            fingerprint: Some("fingerprint".to_owned()),
            attempt: 1,
        };
        shared.record_ready_observation_for_test(
            &fence,
            ReadyProcess {
                process_id: "parakeet:42".to_owned(),
                process_name: PARAKEET_SERVER_PROCESS_NAME.to_owned(),
                pid: 42,
                port: 5016,
            },
            Instant::now(),
        );
        let request = ProviderStopCleanupRequest {
            managed: ManagedProcess {
                id: "parakeet:42".to_owned(),
                pid: 42,
                name: PARAKEET_SERVER_PROCESS_NAME.to_owned(),
                running: true,
                fence: Some(fence),
            },
            reason_code: ReasonCode::known("stale-result-ignored"),
            target_phase: RuntimePhase::Stopped,
            target_reason_code: None,
            admission_exclusive: false,
            orphaned_start_outcome: true,
        };

        assert_eq!(
            shared.observe_current_process(&[], Instant::now()),
            ProcessObservation::Indeterminate,
        );
        assert_eq!(
            stop_parakeet(&shared, Some(&request), false, None, Duration::ZERO).status,
            StopCleanupStatus::Stopped,
        );
        assert_eq!(
            shared.observe_current_process(&[], Instant::now()),
            ProcessObservation::ConfirmedAbsent,
        );
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn launch_publishes_the_placement_transcripts_record() {
        let journal = tempfile::tempdir().unwrap();
        let path = journal.path().join("health/parakeet-cpp.placement");
        publish_placement(Some(journal.path()), ParakeetPlacement::Gpu);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "gpu");
        publish_placement(Some(journal.path()), ParakeetPlacement::Cpu);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "cpu");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn shutdown_and_probe_require_matching_managed_pid() {
        let journal = tempfile::tempdir().unwrap();
        let model = journal.path().join("model.gguf");
        std::fs::write(&model, "test-ready").unwrap();
        let j_server = journal.path().to_path_buf();
        let m_server = model.clone();
        let server = thread::spawn(move || {
            let _ = run_parakeet_test_child_ipc_server(&j_server, &m_server, "cpu");
        });

        let deadline = Instant::now() + Duration::from_secs(5);
        while probe_parakeet_cpp_server(journal.path(), Duration::from_millis(100)).is_err() {
            assert!(
                Instant::now() < deadline,
                "IPC fixture server did not come ready"
            );
            thread::sleep(Duration::from_millis(20));
        }

        let real_pid = std::process::id();
        let wrong_pid = real_pid.wrapping_add(1).max(1);
        let shared = ParakeetRuntimeShared::default();
        let fence = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: Some("fp".to_owned()),
            attempt: 1,
        };
        shared.record_ready_process(
            &fence,
            ReadyProcess {
                process_id: format!("parakeet:{wrong_pid}"),
                process_name: PARAKEET_SERVER_PROCESS_NAME.to_owned(),
                pid: wrong_pid,
                port: 0,
            },
        );
        // Lifecycle probe rejects mismatched PID; doctor probe stays PID-agnostic.
        assert_eq!(
            probe_parakeet(&shared, &fence, journal.path()).status,
            super::super::model::ProbeStatus::Unavailable
        );
        assert!(probe_parakeet_cpp_server(journal.path(), Duration::from_secs(1)).is_ok());
        // Mismatched PID must NOT send ShutdownRequest.
        assert!(!request_graceful_shutdown_if_pid_matches(
            journal.path(),
            wrong_pid,
            Duration::from_secs(1),
        ));
        assert!(probe_parakeet_cpp_server(journal.path(), Duration::from_secs(1)).is_ok());

        // Matching PID passes lifecycle probe and cleanly triggers ShutdownRequest.
        shared.record_ready_process(
            &fence,
            ReadyProcess {
                process_id: format!("parakeet:{real_pid}"),
                process_name: PARAKEET_SERVER_PROCESS_NAME.to_owned(),
                pid: real_pid,
                port: 0,
            },
        );
        assert_eq!(
            probe_parakeet(&shared, &fence, journal.path()).status,
            super::super::model::ProbeStatus::Ready
        );
        assert!(request_graceful_shutdown_if_pid_matches(
            journal.path(),
            real_pid,
            Duration::from_secs(1),
        ));
        server.join().unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn windows_controlled_arguments_and_env_use_private_pipe_without_auth_tokens() {
        let launch = ParakeetLaunchConfig {
            binary_backend: "cpu".to_owned(),
            env_updates: parakeet_cpu_environment(),
            gpu_index: None,
            binary_path: PathBuf::from(r"C:\pkg\bin\solstone-core-parakeet-serve.exe"),
            model_path: PathBuf::from(r"C:\pkg\model.gguf"),
            package_root: Some(PathBuf::from(r"C:\pkg")),
            journal_path: PathBuf::from(r"C:\journal"),
            threads: 4,
            desired_fingerprint_json: "{}".to_owned(),
            desired_fingerprint_sha256: "sha".to_owned(),
            placement: ParakeetPlacement::Cpu,
        };
        let env = controlled_windows_environment(&launch).expect("windows env");
        assert_eq!(
            env.get(std::ffi::OsStr::new("PARAKEET_DEVICE")),
            Some(&OsString::from("cpu"))
        );
        assert!(!env.contains_key(std::ffi::OsStr::new("SOLSTONE_PARAKEET_AUTH_TOKEN")));
        assert!(!env.contains_key(std::ffi::OsStr::new("SOLSTONE_PARAKEET_AUTH_NONCE")));
        let args = controlled_windows_arguments(&launch.journal_path, &launch.model_path, 4);
        assert_eq!(args[0], "serve");
        assert!(args.iter().any(|a| a == "--journal"));
        assert!(args.iter().any(|a| a == "20971520"));
        for removed in ["--host", "--port", "--max-concurrency", "--max-queue-depth"] {
            assert!(!args.iter().any(|a| a == removed), "unexpected {removed}");
        }
    }
}
