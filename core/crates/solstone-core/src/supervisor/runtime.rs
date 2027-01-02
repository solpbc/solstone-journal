// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(all(unix, any(test, feature = "test-hooks")))]
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(any(unix, windows))]
use std::ffi::OsString;
#[cfg(unix)]
use std::io::Write;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use solstone_core_callosum::{CallosumSocketConnection, CallosumSocketServer};
use solstone_core_cli::SupervisorOptions;
use solstone_core_journal_config::read_direct_door_port;
use solstone_core_journal_config_write::persist_direct_door_port;
use solstone_core_journal_io::{JsonWriteOptions, write_json};
use solstone_core_system::cap::{DEFAULT_TASK_MAX_RUNTIME, DefaultCapResolver};
use solstone_core_system::direct_door::{
    DirectDoorPublishResult, initialize_direct_door, peek_direct_door_generation,
    withhold_direct_door,
};
#[cfg(unix)]
use solstone_core_system::lifecycle::write_retire_expected_control;
use solstone_core_system::lifecycle::{
    DEFAULT_INTERVAL_SECONDS, HostedServiceKind, ParentLossReason, ParentWatch, ParentWatchStatus,
    ShutdownRegime, SupervisorLifecycle, SyncPeerObservation, SyncSnapshot, SyncTickOutcome,
};
#[cfg(unix)]
use solstone_core_system::lifecycle::{
    ParentLossCoordinator, ParentLossLedger, ParentLossPhase, ParentLossTerminalDisposition,
    PreReadySupervisorLifecycle,
};
#[cfg(unix)]
use solstone_core_system::process::{
    CommandLaunchRequest, InspectResult, InstanceVerdict, LaunchError, LaunchedProcessIdentity,
    ProcessInstance, ProcessInstanceSource, SystemProcessInstanceSource, launch_command,
};
use solstone_core_system::process::{
    Disposition, HEALTHY_UPTIME_THRESHOLD, HostedLaunchProvenance, ManagedLaunchRequest,
    ManagedProcess, RestartPolicy, STRUGGLING_THRESHOLD, SpawnOptions, describe_exit,
    launch_managed_hosted,
};
use solstone_core_system::provider_runtime::{
    FileRuntimeStore, LocalLifecycleSeam, LocalProbeSeam, LocalRuntimeShared, LocalTruthConfig,
    LocalTruthSeam, ParakeetLifecycleSeam, ParakeetProbeSeam, ParakeetRuntimeShared,
    ParakeetTruthConfig, ParakeetTruthSeam, ProviderName, ProviderRuntimeCoordinator,
    ProviderRuntimeState, ReasonCode, RuntimePhase, SystemRuntimeClock, WedgeState,
};
use solstone_core_system::queue::{SystemProcessStateProbe, TaskQueue, TaskQueueOptions};
use solstone_core_system::schedule::{
    ScheduleEngine, ScheduleNow, initialize_schedule_config, register_default_entries_at,
};
use solstone_core_system::status_wire::CrashedServiceCandidate;

use super::bus::{SupervisorProcessSink, SupervisorScheduleSink, SupervisorTaskQueueSink};
use super::shutdown::{StderrBoundedShutdownDiagnosticSink, SupervisorShutdownDriver};
use super::tick;

const APP_FIXTURE_ENABLED_ENV: &str = "SOLSTONE_SUPERVISOR_APP_FIXTURE";
const APP_FIXTURE_BINARY_ENV: &str = "SOLSTONE_SUPERVISOR_APP_BINARY";
/// Enables short scheduling intervals for the app-process integration fixture.
/// This is only honored while the fixture binary itself is enabled.
const APP_FIXTURE_FAST_TIMING_ENV: &str = "SOLSTONE_SUPERVISOR_APP_FIXTURE_FAST_TIMING";
const PARAKEET_FIXTURE_ENV: &str = "SOLSTONE_SUPERVISOR_PARAKEET_FIXTURE";
/// Fixture Convey argv override; test-constructed paths must not contain spaces.
const APP_FIXTURE_CONVEY_ARGV_ENV: &str = "SOLSTONE_SUPERVISOR_APP_CONVEY_ARGV";
/// When set, Sense's fixture argv is the real speakers-analyze generation
/// holder binary instead of the plain `ready-park` fixture, so a
/// process-tree test can prove an actual inherited descriptor capability.
const SENSE_GENERATION_HOLDER_ENV: &str = "SOLSTONE_SUPERVISOR_SENSE_GENERATION_HOLDER";
const CONVEY_READY_WINDOW: Duration = Duration::from_secs(60);
const CONVEY_READY_INTERVAL: Duration = Duration::from_millis(100);
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
const CONVEY_READY_CONNECT_TIMEOUT: Duration = Duration::from_millis(100);
const FIXTURE_CONVEY_READY_WINDOW: Duration = Duration::from_secs(3);
const FIXTURE_CONVEY_READY_INTERVAL: Duration = Duration::from_millis(20);
const FAST_FIXTURE_CONVEY_READY_WINDOW: Duration = Duration::from_secs(1);
const FAST_FIXTURE_CONVEY_READY_INTERVAL: Duration = Duration::from_millis(5);
const FAST_FIXTURE_PRE_READY_HEARTBEAT_INTERVAL: Duration = Duration::from_millis(20);
const CALLOSUM_CONNECTION_READY_WINDOW: Duration = Duration::from_secs(2);
const CALLOSUM_CONNECTION_READY_INTERVAL: Duration = Duration::from_millis(5);
#[cfg(unix)]
const PARENT_LOSS_COORDINATOR_BOOTSTRAP_TIMEOUT: Duration = Duration::from_secs(3);
/// How long the supervisor waits for the coordinator's ready marker. A
/// coordinator that finds an abandoned predecessor retires everything that
/// generation admitted before it can answer, inside its own retirement
/// deadline; the poll breaks early when the coordinator exits, so a refusal
/// still returns in the time it takes.
#[cfg(unix)]
const PARENT_LOSS_COORDINATOR_READY_TIMEOUT: Duration = Duration::from_secs(
    PARENT_LOSS_COORDINATOR_BOOTSTRAP_TIMEOUT.as_secs()
        + solstone_core_system::lifecycle::PARENT_LOSS_COORDINATOR_RETIREMENT_DEADLINE.as_secs(),
);
const PARENT_LOSS_CHILD_ADMISSION_TIMEOUT: Duration = Duration::from_secs(3);

/// The typed refusal returned when hosted start cannot establish the sole
/// parent-loss terminal authority before it could admit any service work.
/// Only unix hosted start bootstraps a coordinator; tests read its owner copy
/// on every platform.
#[cfg(any(unix, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParentLossCoordinatorBootstrapFailure {
    Launch,
    IdentityEstablishment,
    InitialAdmissionHandshake,
    /// The coordinator exited before it was ready: it refused, or it crashed.
    /// Its own reason is logged by the supervisor, never shown to the owner.
    CoordinatorStoppedBeforeReady,
    CoordinatorRetirementUnverified,
}

#[cfg(any(unix, test))]
impl std::fmt::Display for ParentLossCoordinatorBootstrapFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // ⚠ These reach the owner on a refusal screen. ⛔ No backstage
            // process name and no term of art: "coordinator", "exact" and
            // "retirement" all read as a garbled string to the person whose
            // journal will not start.
            Self::Launch => formatter.write_str("a helper process could not be started"),
            Self::IdentityEstablishment => {
                formatter.write_str("a helper process could not be identified")
            }
            Self::InitialAdmissionHandshake => {
                formatter.write_str("a helper process did not answer in time")
            }
            Self::CoordinatorStoppedBeforeReady => {
                formatter.write_str("a helper process stopped before it was ready")
            }
            Self::CoordinatorRetirementUnverified => {
                formatter.write_str("a helper process could not be confirmed stopped")
            }
        }
    }
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[doc(hidden)]
pub(crate) enum ParentLossCoordinatorBootstrapTestFault {
    Launch,
    IdentityEstablishment,
    InitialAdmissionHandshake,
    CoordinatorStoppedBeforeReady,
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
thread_local! {
    static PARENT_LOSS_COORDINATOR_BOOTSTRAP_TEST_FAULT: Cell<Option<ParentLossCoordinatorBootstrapTestFault>> = const { Cell::new(None) };
    static PARENT_LOSS_COORDINATOR_BOOTSTRAP_TEST_SPAWNED: RefCell<Option<ProcessInstance>> = const { RefCell::new(None) };
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(all(unix, test))]
#[doc(hidden)]
pub(crate) fn set_parent_loss_coordinator_bootstrap_test_fault(
    fault: Option<ParentLossCoordinatorBootstrapTestFault>,
) {
    PARENT_LOSS_COORDINATOR_BOOTSTRAP_TEST_FAULT.with(|slot| slot.set(fault));
    PARENT_LOSS_COORDINATOR_BOOTSTRAP_TEST_SPAWNED.with(|slot| *slot.borrow_mut() = None);
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
fn parent_loss_coordinator_bootstrap_test_fault() -> Option<ParentLossCoordinatorBootstrapTestFault>
{
    PARENT_LOSS_COORDINATOR_BOOTSTRAP_TEST_FAULT.with(Cell::get)
}

#[cfg(all(unix, any(test, feature = "test-hooks")))]
fn record_parent_loss_coordinator_bootstrap_test_spawn(instance: ProcessInstance) {
    PARENT_LOSS_COORDINATOR_BOOTSTRAP_TEST_SPAWNED.with(|slot| *slot.borrow_mut() = Some(instance));
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(all(unix, test))]
fn parent_loss_coordinator_bootstrap_test_spawned() -> Option<ProcessInstance> {
    PARENT_LOSS_COORDINATOR_BOOTSTRAP_TEST_SPAWNED.with(|slot| *slot.borrow())
}

pub(crate) struct SupervisorTiming {
    pub tick_interval: Duration,
    pub status_interval: Duration,
}

impl SupervisorTiming {
    fn for_app_fixture(fast: bool) -> Self {
        if fast {
            return Self {
                tick_interval: Duration::from_millis(10),
                status_interval: Duration::from_millis(50),
            };
        }
        Self {
            tick_interval: Duration::from_secs(1),
            status_interval: Duration::from_secs(5),
        }
    }
}

pub(crate) struct SupervisorState {
    pub journal: PathBuf,
    #[cfg(windows)]
    pub service_guard: solstone_core_installation_identity::GuardFields,
    pub no_daily: bool,
    pub server: Arc<CallosumSocketServer>,
    pub connection: CallosumSocketConnection,
    pub queue: TaskQueue,
    pub discovery: super::WorkDiscovery,
    pub last_sync_snapshot: Option<SyncSnapshot>,
    pub stale_heartbeats: Vec<SyncPeerObservation>,
    pub shutdown_started: AtomicBool,
    pub started: Instant,
    pub imports: super::imports::Imports,
    pub scheduler: Option<ScheduleEngine>,
    pub recorded_schedule_completions: BTreeSet<String>,
    pub app_processes: Vec<ManagedAppProcess>,
    pub local: LocalProvider,
    pub parakeet: ParakeetProvider,
    pub flush: FlushState,
    pub daily: DailyState,
    /// Last read of when each stream's activities next need a settle check.
    pub last_activity_settle_scan: Instant,
    pub last_activity_media_scan: Instant,
    pub last_index_todo_scan: Option<Instant>,
    /// The index checks running beside the loop, if they are.
    pub review: ReviewWorker,
    pub index_checks: Option<std::thread::JoinHandle<()>>,
    /// Last look for background work on bundles; `None` until the first tick.
    pub last_bundles_look: Option<Instant>,
    /// That look, which runs beside the loop, and whether it found any.
    pub bundles_look: Option<std::thread::JoinHandle<bool>>,
    /// Whether there was one since this started.
    pub bundles_were_looked_at: bool,
    /// Last sweep for analysis scratch a killed process left behind; `None` until
    /// the first tick, so a boot sweeps at once.
    pub last_scratch_sweep: Option<Instant>,
    /// Last read of free space on the journal's disk; `None` until the first
    /// tick, so a boot reads it at once.
    pub last_disk_space_check: Option<Instant>,
    pub wedge: WedgeState,
    pub timing: SupervisorTiming,
    pub parent_loss_coordinator: Option<ParentLossCoordinatorSession>,
    /// Inherited speakers-analyze installation generation (see
    /// `solstone-core-transcribe::SpeakersAnalyzeGeneration`), merged into
    /// `HostedServiceKind::Sense`'s spawn environment and into scheduled catchup
    /// think tasks so native transcribe children borrow this supervisor's
    /// generation instead of each attempting their own acquisition.
    pub sense_child_environment: solstone_core_system::process::ChildLaunchContext,
    pub retained_sense: Option<RetainedSenseStatus>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RetainedSenseStatus {
    pub pending_queue_depth: usize,
    pub received_at: Instant,
}

#[cfg(unix)]
pub(crate) struct ParentLossCoordinatorSession {
    generation: u64,
    supervisor: ProcessInstance,
    capability: Vec<u8>,
    journal: PathBuf,
    retirement_requested: AtomicBool,
}

#[cfg(unix)]
impl ParentLossCoordinatorSession {
    pub(crate) fn write_retire_expected(&self, journal: &Path) -> Result<(), String> {
        if self
            .retirement_requested
            .swap(true, std::sync::atomic::Ordering::AcqRel)
        {
            return Ok(());
        }
        if let Err(error) = write_retire_expected_control(
            journal,
            self.generation,
            self.supervisor,
            &self.capability,
        ) {
            self.retirement_requested
                .store(false, std::sync::atomic::Ordering::Release);
            return Err(error.to_string());
        }
        Ok(())
    }

    /// Wait only for the coordinator's durable graceful-retirement
    /// acknowledgement. A timeout deliberately does not alter lifecycle state:
    /// the supervisor must still finish its own shutdown and the coordinator
    /// remains the sole terminal authority.
    pub(crate) fn wait_for_retire_expected_ack(
        &self,
        journal: &Path,
        timeout: Duration,
    ) -> Result<bool, String> {
        let ledger = ParentLossLedger::open(journal).map_err(|error| error.to_string())?;
        let deadline = Instant::now() + timeout;
        loop {
            let Some(active) = ledger
                .active_generation()
                .map_err(|error| error.to_string())?
            else {
                return Ok(false);
            };
            if active.generation != self.generation || active.supervisor != self.supervisor {
                return Ok(false);
            }
            if active.phase == ParentLossPhase::RetiringAcknowledged {
                return Ok(true);
            }
            if active.phase == ParentLossPhase::Terminal {
                return Ok(matches!(
                    ledger.record(self.generation).map_err(|error| error.to_string())?,
                    Some(record) if matches!(record.terminal, Some(ParentLossTerminalDisposition::RetiredExpected))
                ));
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(false);
            }
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        }
    }
}

#[cfg(unix)]
impl Drop for ParentLossCoordinatorSession {
    fn drop(&mut self) {
        // The session now starts before the speakers-generation gate. Any
        // later pre-ready refusal must not strand its coordinator merely
        // because `run_hosted` returned to a process that remains alive.
        let _ = self.write_retire_expected(&self.journal);
    }
}

#[cfg(windows)]
pub(crate) struct ParentLossCoordinatorSession;

#[cfg(windows)]
impl ParentLossCoordinatorSession {
    pub(crate) fn write_retire_expected(&self, _journal: &Path) -> Result<(), String> {
        Ok(())
    }

    pub(crate) fn wait_for_retire_expected_ack(
        &self,
        _journal: &Path,
        _timeout: Duration,
    ) -> Result<bool, String> {
        Ok(true)
    }
}

/// The idle flush still owed to each stream, keyed by stream.
///
/// Each stream's activity state is its own, so each stream goes idle on its
/// own: a phone that keeps sending location segments must not hold back the
/// flush that ends a desktop's activity after its screen locks.
pub(crate) use solstone_core_think_cli::planner::FlushState;
#[cfg(test)]
pub(crate) use solstone_core_think_cli::planner::PendingFlush;

pub(crate) struct DailyState {
    pub last_day: Option<jiff::civil::Date>,
}

fn production_argv(
    service: HostedServiceKind,
    journal_binary: &Path,
    convey_port: u16,
) -> Vec<String> {
    let mut argv = vec![journal_binary.display().to_string()];
    #[cfg(windows)]
    argv.push("journal".to_owned());
    match service {
        HostedServiceKind::Convey => argv.extend([
            "convey".to_owned(),
            "--port".to_owned(),
            convey_port.to_string(),
        ]),
        HostedServiceKind::Sense => argv.push("sense".to_owned()),
        HostedServiceKind::Cortex => argv.push("cortex".to_owned()),
        // why: `-v` is what logs the relay link's lifecycle and health
        // transitions. It goes after the token: the dispatcher takes a
        // leading `-v` as its own flag, and the native spec already
        // supplies `service`.
        HostedServiceKind::Spl => argv.extend(["spl".to_owned(), "-v".to_owned()]),
        HostedServiceKind::Mcp => argv.extend(["mcp".to_owned(), "service".to_owned()]),
        HostedServiceKind::McpLocalDoor => argv.extend(["mcp".to_owned(), "local-door".to_owned()]),
    }
    argv
}

#[cfg(unix)]
fn current_supervisor_instance() -> Result<ProcessInstance, String> {
    match SystemProcessInstanceSource.inspect(std::process::id()) {
        InspectResult::Present { instance, .. } => Ok(instance),
        InspectResult::Absent | InspectResult::Unverifiable => Err(
            "could not verify supervisor process identity for parent-loss coordination".to_owned(),
        ),
    }
}

#[cfg(unix)]
async fn bootstrap_parent_loss_coordinator(
    journal: &Path,
    supervisor: ProcessInstance,
    enabled: Vec<HostedServiceKind>,
    supervisor_heartbeat_filename: String,
) -> Result<ParentLossCoordinatorSession, ParentLossCoordinatorBootstrapFailure> {
    #[cfg(any(test, feature = "test-hooks"))]
    if parent_loss_coordinator_bootstrap_test_fault()
        == Some(ParentLossCoordinatorBootstrapTestFault::Launch)
    {
        return Err(ParentLossCoordinatorBootstrapFailure::Launch);
    }
    let mut capability = vec![0_u8; 32];
    getrandom::fill(&mut capability)
        .map_err(|_| ParentLossCoordinatorBootstrapFailure::InitialAdmissionHandshake)?;
    let launch_deadline = Instant::now() + PARENT_LOSS_COORDINATOR_BOOTSTRAP_TIMEOUT;
    let mut authority = loop {
        let request = parent_loss_coordinator_launch_request(
            journal,
            supervisor,
            &enabled,
            &supervisor_heartbeat_filename,
        )?;
        match launch_command(
            Disposition::ExplicitlyUnowned {
                reason: "parent-loss coordinator must observe supervisor exit".to_owned(),
            },
            request,
            Box::new(|child, _| child.kill().map_err(LaunchError::Terminate)),
        ) {
            Ok(authority) => break authority,
            Err(_) if Instant::now() < launch_deadline => {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            Err(_) => return Err(ParentLossCoordinatorBootstrapFailure::Launch),
        }
    };
    let coordinator = match SystemProcessInstanceSource.inspect(authority.pid()) {
        InspectResult::Present { instance, uid, .. } => LaunchedProcessIdentity { instance, uid },
        InspectResult::Absent | InspectResult::Unverifiable => {
            if authority.terminate(Duration::from_secs(2)).is_err()
                || !matches!(authority.poll(), Ok(Some(_)))
            {
                return Err(ParentLossCoordinatorBootstrapFailure::CoordinatorRetirementUnverified);
            }
            return Err(ParentLossCoordinatorBootstrapFailure::IdentityEstablishment);
        }
    };
    authority
        .bind_exact_identity(coordinator)
        .map_err(|_| ParentLossCoordinatorBootstrapFailure::IdentityEstablishment)?;
    #[cfg(any(test, feature = "test-hooks"))]
    record_parent_loss_coordinator_bootstrap_test_spawn(coordinator.instance);
    #[cfg(any(test, feature = "test-hooks"))]
    if parent_loss_coordinator_bootstrap_test_fault()
        == Some(ParentLossCoordinatorBootstrapTestFault::IdentityEstablishment)
    {
        retire_bootstrap_coordinator(&mut authority, coordinator)?;
        return Err(ParentLossCoordinatorBootstrapFailure::IdentityEstablishment);
    }
    let refusal_channel = authority.take_stdout();
    let Some(mut stdin) = authority.take_stdin() else {
        retire_bootstrap_coordinator(&mut authority, coordinator)?;
        return Err(ParentLossCoordinatorBootstrapFailure::InitialAdmissionHandshake);
    };
    if stdin
        .write_all(&capability)
        .and_then(|()| stdin.flush())
        .is_err()
    {
        drop(stdin);
        retire_bootstrap_coordinator(&mut authority, coordinator)?;
        return Err(ParentLossCoordinatorBootstrapFailure::InitialAdmissionHandshake);
    }
    drop(stdin);
    #[cfg(any(test, feature = "test-hooks"))]
    if parent_loss_coordinator_bootstrap_test_fault()
        == Some(ParentLossCoordinatorBootstrapTestFault::InitialAdmissionHandshake)
    {
        retire_bootstrap_coordinator(&mut authority, coordinator)?;
        return Err(ParentLossCoordinatorBootstrapFailure::InitialAdmissionHandshake);
    }
    let deadline = Instant::now() + PARENT_LOSS_COORDINATOR_READY_TIMEOUT;
    while Instant::now() < deadline {
        // A coordinator that refused has already exited; do not wait out the
        // retirement allowance for a marker that cannot come.
        if let Ok(Some(status)) = authority.poll() {
            let reason = refusal_channel
                .and_then(read_coordinator_refusal)
                .unwrap_or_else(|| "no reason given".to_owned());
            log::error!(
                "supervisor: parent-loss coordinator stopped before it was ready \
                 (exit status {status}): {reason}"
            );
            retire_bootstrap_coordinator(&mut authority, coordinator)?;
            return Err(ParentLossCoordinatorBootstrapFailure::CoordinatorStoppedBeforeReady);
        }
        match ParentLossCoordinator::read_bootstrap_ready(journal) {
            Ok(Some(ready))
                if ready.coordinator == coordinator.instance
                    && ParentLossCoordinator::bootstrap_ready_is_authenticated(
                        &ready,
                        &capability,
                    ) =>
            {
                authority.relinquish_explicitly_unowned().map_err(|error| {
                    let _ = error;
                    ParentLossCoordinatorBootstrapFailure::CoordinatorRetirementUnverified
                })?;
                return Ok(ParentLossCoordinatorSession {
                    generation: ready.generation,
                    supervisor,
                    capability,
                    journal: journal.to_path_buf(),
                    retirement_requested: AtomicBool::new(false),
                });
            }
            Ok(_) => {}
            Err(error) => {
                let _ = error;
                retire_bootstrap_coordinator(&mut authority, coordinator)?;
                return Err(ParentLossCoordinatorBootstrapFailure::InitialAdmissionHandshake);
            }
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    retire_bootstrap_coordinator(&mut authority, coordinator)?;
    Err(ParentLossCoordinatorBootstrapFailure::InitialAdmissionHandshake)
}

/// What a coordinator that stopped before it was ready wrote on its private
/// refusal channel. Its stderr is not kept, so without this the reason it
/// refused reaches no log. It has already exited, so everything it wrote is
/// buffered: the read is non-blocking so a stray inherited write end cannot
/// stall the start, and bounded so the child cannot grow the supervisor.
#[cfg(unix)]
fn read_coordinator_refusal(channel: std::process::ChildStdout) -> Option<String> {
    use nix::fcntl::{FcntlArg, OFlag, fcntl};
    use std::io::Read;

    fcntl(&channel, FcntlArg::F_SETFL(OFlag::O_NONBLOCK)).ok()?;
    let mut bytes = Vec::new();
    // A short read keeps what it read: `read_to_end` appends before it
    // returns `WouldBlock`.
    let _ = channel.take(4096).read_to_end(&mut bytes);
    let reason = String::from_utf8_lossy(&bytes).trim().to_owned();
    (!reason.is_empty()).then_some(reason)
}

#[cfg(unix)]
fn parent_loss_coordinator_launch_request(
    journal: &Path,
    supervisor: ProcessInstance,
    enabled: &[HostedServiceKind],
    supervisor_heartbeat_filename: &str,
) -> Result<CommandLaunchRequest, ParentLossCoordinatorBootstrapFailure> {
    #[cfg(any(test, feature = "test-hooks"))]
    if parent_loss_coordinator_bootstrap_test_fault()
        == Some(ParentLossCoordinatorBootstrapTestFault::CoordinatorStoppedBeforeReady)
    {
        return Ok(CommandLaunchRequest {
            program: OsString::from("/bin/sh"),
            arguments: vec![
                OsString::from("-c"),
                OsString::from("cat >/dev/null; echo 'fixture refusal'; exit 75"),
            ],
            environment: BTreeMap::new(),
            current_dir: None,
            process_group: true,
            stdin_piped: true,
            stdout_piped: true,
            stderr_piped: false,
        });
    }
    #[cfg(any(test, feature = "test-hooks"))]
    if parent_loss_coordinator_bootstrap_test_fault().is_some() {
        return Ok(CommandLaunchRequest {
            #[cfg(windows)]
            read_file_grants: if needs_generation {
                sense_child_environment.read_file_grants.clone()
            } else {
                Vec::new()
            },
            program: OsString::from("/bin/sleep"),
            arguments: vec![OsString::from("60")],
            environment: BTreeMap::new(),
            current_dir: None,
            process_group: true,
            stdin_piped: true,
            stdout_piped: false,
            stderr_piped: false,
        });
    }
    let executable =
        std::env::current_exe().map_err(|_| ParentLossCoordinatorBootstrapFailure::Launch)?;
    let supervisor_json = serde_json::to_string(&supervisor)
        .map_err(|_| ParentLossCoordinatorBootstrapFailure::Launch)?;
    let enabled_json = serde_json::to_string(enabled)
        .map_err(|_| ParentLossCoordinatorBootstrapFailure::Launch)?;
    Ok(CommandLaunchRequest {
        #[cfg(windows)]
        read_file_grants: if needs_generation {
            sense_child_environment.read_file_grants.clone()
        } else {
            Vec::new()
        },
        program: executable.into_os_string(),
        arguments: vec![
            OsString::from("__parent-loss-coordinator"),
            OsString::from("--supervisor-json"),
            OsString::from(supervisor_json),
            OsString::from("--enabled-json"),
            OsString::from(enabled_json),
            OsString::from("--supervisor-heartbeat"),
            OsString::from(supervisor_heartbeat_filename),
        ],
        environment: BTreeMap::from([(
            OsString::from("SOLSTONE_JOURNAL"),
            journal.as_os_str().to_os_string(),
        )]),
        current_dir: None,
        // The coordinator's sole role after admission is to observe the
        // supervisor and publish its terminal ledger result. It must not
        // share the supervisor's containment group: a parent-loss cleanup may
        // retire that group before the coordinator has observed the death.
        process_group: true,
        // stdin carries the bootstrap capability in; stdout carries a refusal
        // reason back (`read_coordinator_refusal`). The coordinator points
        // stdout at /dev/null once it is ready, because this read end closes
        // when the bootstrap returns.
        stdin_piped: true,
        stdout_piped: true,
        stderr_piped: false,
    })
}

#[cfg(unix)]
fn retire_bootstrap_coordinator(
    authority: &mut solstone_core_system::process::LaunchAuthority,
    coordinator: LaunchedProcessIdentity,
) -> Result<(), ParentLossCoordinatorBootstrapFailure> {
    // A coordinator intentionally blocks SIGTERM so it can adjudicate a
    // supervisor death. Exact termination may therefore report that the
    // graceful window elapsed even after its SIGKILL escalation reaped the
    // process. The postcondition is the exact-identity observation, not the
    // intermediate graceful result.
    let _termination = authority.terminate_exact(Duration::from_secs(2));
    match SystemProcessInstanceSource.observe(&coordinator.instance) {
        InstanceVerdict::NotSameOrExited => Ok(()),
        InstanceVerdict::SameLive { .. } | InstanceVerdict::Unverifiable => {
            Err(ParentLossCoordinatorBootstrapFailure::CoordinatorRetirementUnverified)
        }
    }
}

pub(crate) struct BackoffState {
    pub reason: String,
    pub exit_code: Option<i32>,
    pub restart_attempts: u32,
}

pub(crate) enum AppExit {
    Process { code: i32 },
    SpawnFailure,
}

#[derive(Serialize)]
struct BackoffRecord {
    #[serde(skip_serializing_if = "Option::is_none")]
    exit_code: Option<i32>,
    restart_attempts: u32,
    reason: String,
}

pub(crate) struct ManagedAppProcess {
    pub service: HostedServiceKind,
    pub enabled: bool,
    pub argv: Vec<String>,
    pub process: Option<ManagedProcess>,
    pub started_at: Option<Instant>,
    pub restart_policy: RestartPolicy,
    pub restart_at: Option<Instant>,
    fast_fixture_timing: bool,
    pub backoff: Option<BackoffState>,
    /// Generation claimed from `health/direct-door.json` when this Convey child spawned.
    pub direct_door_generation: Option<u64>,
    pub local_generation: Option<String>,
}

impl ManagedAppProcess {
    pub(super) fn new(
        service: HostedServiceKind,
        enabled: bool,
        journal: &Path,
        fixture_binary: Option<&str>,
        journal_binary: Option<&Path>,
        convey_port: u16,
        fast_fixture_timing: bool,
    ) -> Self {
        let argv = fixture_binary.map_or_else(
            || {
                journal_binary.map_or_else(Vec::new, |binary| {
                    production_argv(service, binary, convey_port)
                })
            },
            |binary| fixture_argv(service, binary, journal),
        );
        Self {
            service,
            enabled,
            argv,
            process: None,
            started_at: None,
            restart_policy: RestartPolicy::default(),
            restart_at: None,
            fast_fixture_timing,
            backoff: None,
            direct_door_generation: None,
            local_generation: None,
        }
    }

    fn record_exit_at(&mut self, exit: AppExit, now: Instant) -> Duration {
        let uptime = self
            .started_at
            .take()
            .map(|started| now.saturating_duration_since(started))
            .unwrap_or(Duration::ZERO);
        self.process = None;
        let (policy_code, reason, exit_code) = match exit {
            AppExit::Process { code } => (code, describe_exit(code), Some(code)),
            AppExit::SpawnFailure => (-1, "failed to spawn process".to_owned(), None),
        };
        let delay = self.restart_policy.decide_after_exit(policy_code, uptime);
        self.restart_at = Some(
            now + if self.fast_fixture_timing {
                delay.min(Duration::from_millis(10))
            } else {
                delay
            },
        );
        self.backoff =
            (self.restart_policy.unsuccessful_starts() >= STRUGGLING_THRESHOLD).then(|| {
                BackoffState {
                    reason,
                    exit_code,
                    restart_attempts: u32::try_from(self.restart_policy.unsuccessful_starts())
                        .unwrap_or(u32::MAX),
                }
            });
        delay
    }

    pub(crate) fn clear_backoff_if_healthy_at(&mut self, now: Instant) -> bool {
        if self.backoff.is_none() {
            return false;
        }
        let Some(started_at) = self.started_at else {
            return false;
        };
        if now.saturating_duration_since(started_at) < HEALTHY_UPTIME_THRESHOLD {
            return false;
        }
        self.backoff = None;
        true
    }

    pub(crate) fn crashed_candidate(&self) -> Option<CrashedServiceCandidate> {
        let backoff = self.backoff.as_ref()?;
        Some(CrashedServiceCandidate {
            name: self.service.as_str().to_owned(),
            restart_attempts: backoff.restart_attempts,
            phase: RuntimePhase::Backoff,
            reason_code: Some(ReasonCode::from_wire(backoff.reason.clone())),
        })
    }
}

fn backoff_path(journal: &Path, service: HostedServiceKind) -> PathBuf {
    journal
        .join("health")
        .join(format!("{}.backoff", service.as_str()))
}

fn write_backoff_record(journal: &Path, app: &ManagedAppProcess) {
    let Some(backoff) = app.backoff.as_ref() else {
        return;
    };
    if let Err(error) = write_json(
        backoff_path(journal, app.service),
        &BackoffRecord {
            exit_code: backoff.exit_code,
            restart_attempts: backoff.restart_attempts,
            reason: backoff.reason.clone(),
        },
        JsonWriteOptions::default(),
    ) {
        log::warn!(
            "supervisor: failed to write {}.backoff: {error}",
            app.service.as_str()
        );
    }
}

fn remove_backoff_record(journal: &Path, service: HostedServiceKind) -> std::io::Result<()> {
    match std::fs::remove_file(backoff_path(journal, service)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn clear_backoff_record(journal: &Path, service: HostedServiceKind) {
    if let Err(error) = remove_backoff_record(journal, service) {
        log::warn!(
            "supervisor: failed to clear {}.backoff: {error}",
            service.as_str()
        );
    }
}

fn selected_direct_door_port(journal: &Path, requested: Option<u16>) -> Result<u16, String> {
    requested
        .map(Ok)
        .unwrap_or_else(|| read_direct_door_port(journal).map_err(|error| error.to_string()))
}

pub(crate) fn apply_app_exit(app: &mut ManagedAppProcess, journal: &Path, exit: AppExit) {
    apply_app_exit_at(app, journal, exit, Instant::now());
}

pub(crate) fn apply_app_exit_at(
    app: &mut ManagedAppProcess,
    journal: &Path,
    exit: AppExit,
    now: Instant,
) {
    if let Err(error) = withhold_app_direct_door(app, journal) {
        log::warn!("supervisor: failed to withhold direct-door record: {error}");
    }
    app.record_exit_at(exit, now);
    if app.backoff.is_some() {
        write_backoff_record(journal, app);
    } else {
        clear_backoff_record(journal, app.service);
    }
}

fn apply_app_started_at(app: &mut ManagedAppProcess, journal: &Path, now: Instant) {
    app.started_at = Some(now);
    app.restart_at = None;
    if app.backoff.is_none() {
        clear_backoff_record(journal, app.service);
    }
}

/// Apply a non-exit poll outcome (`Ok(None)` or `Err(_)`) to a running app
/// process.
///
/// Clears an active retry warning in memory and on disk only when the poll
/// positively confirms the process is still running (`Ok(None)`) at or past
/// `HEALTHY_UPTIME_THRESHOLD`. Poll errors leave the warning intact. Returns
/// `true` when an active backoff warning was cleared.
pub(crate) fn reconcile_non_exit_app_poll(
    app: &mut ManagedAppProcess,
    journal: &Path,
    poll: &std::io::Result<Option<i32>>,
    now: Instant,
) -> bool {
    match poll {
        Ok(None) => {
            if app.clear_backoff_if_healthy_at(now) {
                clear_backoff_record(journal, app.service);
                true
            } else {
                false
            }
        }
        Ok(Some(_)) => false,
        Err(error) => {
            log::warn!(
                "supervisor: failed to poll {}: {error}",
                app.service.as_str()
            );
            false
        }
    }
}

fn withhold_app_direct_door(app: &mut ManagedAppProcess, journal: &Path) -> Result<(), String> {
    if app.service != HostedServiceKind::Convey {
        return Ok(());
    }
    let Some(generation) = app.direct_door_generation else {
        return Ok(());
    };
    let port = read_direct_door_port(journal)
        .map_err(|error| format!("failed to read direct-door port: {error}"))?;
    match withhold_direct_door(journal, generation, port) {
        // Only a withdrawal advances the generation, so a stale result means
        // this child's door was already withdrawn (Convey withdraws its own on a
        // clean exit). Nothing is left to clean up, and holding the authority
        // would refuse every later Convey start.
        Ok(DirectDoorPublishResult::Published | DirectDoorPublishResult::RejectedStale) => {
            app.direct_door_generation = None;
            Ok(())
        }
        Err(error) => Err(format!(
            "generation {generation} could not be withheld: {error}"
        )),
    }
}

fn fixture_marker_path(journal: &Path, service: HostedServiceKind) -> String {
    journal
        .join("health")
        .join(format!("fixture-{}.marker", service.as_str()))
        .display()
        .to_string()
}

fn fixture_argv(service: HostedServiceKind, binary: &str, journal: &Path) -> Vec<String> {
    if service == HostedServiceKind::Sense
        && let Ok(holder) = std::env::var(SENSE_GENERATION_HOLDER_ENV)
    {
        return vec![
            holder,
            journal.to_string_lossy().into_owned(),
            fixture_marker_path(journal, service),
        ];
    }
    let mut argv = vec![binary.to_owned()];
    if service == HostedServiceKind::Convey {
        if let Ok(override_argv) = std::env::var(APP_FIXTURE_CONVEY_ARGV_ENV) {
            argv.extend(override_argv.split_whitespace().map(str::to_owned));
            return argv;
        }
        argv.extend([
            "ready-sleep".to_owned(),
            fixture_marker_path(journal, service),
            "5000".to_owned(),
        ]);
        return argv;
    }
    argv.extend([
        "ready-park".to_owned(),
        fixture_marker_path(journal, service),
    ]);
    argv
}

fn ready_sleep_marker_path(argv: &[String]) -> Option<&str> {
    match argv.get(1).map(String::as_str) {
        Some("ready-sleep") | Some("ready-sleep-crash-once") => argv.get(2).map(String::as_str),
        _ => None,
    }
}

/// Bring `config/schedules.json` up to date with what the journal ships before
/// the scheduler loads it: the built-in entries are registered when absent, and
/// the maintenance entries are reconciled with the routine registry, retired
/// names, retired audio-folder sync commands, and routines this host cannot run
/// pruned and missing routines added. Other entries an operator added or edited
/// survive untouched. A failure never blocks boot; the schedule sink still
/// refuses retired audio sync work. Returns the schedule names added by this
/// reconciliation, so the boot catch-up can leave them to start at their next
/// mark.
fn reconcile_schedules(schedule_config_path: &Path, now_ms: i64) -> BTreeSet<String> {
    let mut fresh = BTreeSet::new();
    match register_default_entries_at(schedule_config_path, now_ms) {
        Ok(added) if added.is_empty() => {}
        Ok(added) => {
            log::info!(
                "supervisor: built-in schedules registered: [{}]",
                added.join(", ")
            );
            fresh.extend(added);
        }
        Err(error) => log::warn!(
            "supervisor: built-in schedule registration skipped; scheduler runs the file as is: {error}"
        ),
    }
    match solstone_core_maintenance::schedule_sync::sync_at(
        schedule_config_path,
        solstone_core_maintenance::registry::routines(),
        now_ms,
    ) {
        Ok(summary) if summary.removed.is_empty() && summary.added.is_empty() => {}
        Ok(summary) => {
            log::info!(
                "supervisor: maintenance schedules reconciled (removed: [{}]; added: [{}])",
                summary.removed.join(", "),
                summary.added.join(", ")
            );
            fresh.extend(
                summary
                    .added
                    .iter()
                    .map(|id| solstone_core_maintenance::schedule_sync::schedule_name(id)),
            );
        }
        Err(error) => log::warn!(
            "supervisor: maintenance schedule reconciliation skipped; scheduler runs the file as is: {error}"
        ),
    }
    fresh
}

/// Start `install-provider local`, the same request the Thinking app's install
/// button makes, as a bounded helper of this supervisor. The installer reports
/// through its own lease and status record. Linux arms the child's parent-death
/// signal against the forking thread, so one dedicated thread forks and reaps.
#[cfg(not(windows))]
fn launch_local_installer(journal: &Path) -> Result<(), String> {
    launch_provider_installer(journal, "local")
}

#[cfg(target_os = "linux")]
fn launch_parakeet_installer(journal: &Path) -> Result<(), String> {
    launch_provider_installer(journal, "parakeet")
}

#[cfg(not(windows))]
fn launch_provider_installer(journal: &Path, provider: &'static str) -> Result<(), String> {
    use solstone_core_system::process::{
        Disposition, ManagedLaunchRequest, SpawnOptions, launch_managed_request,
    };
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let parent = executable
        .parent()
        .ok_or("installer directory unavailable")?;
    let binary = validate_journal_binary(parent.join("solstone-core"))
        .map_err(|error| format!("installer binary unavailable: {error:?}"))?;
    let request = ManagedLaunchRequest {
        command: vec![
            binary.to_string_lossy().into_owned(),
            "install-provider".into(),
            provider.into(),
        ],
        options: SpawnOptions {
            journal_root: journal.to_owned(),
            reference: format!("{provider}-install"),
            day: None,
            sink: None,
            // This supervisor is the running journal the installer would otherwise
            // wait for; it may still be starting its other services.
            environment: [("SOL_SKIP_SUPERVISOR_CHECK".into(), "1".into())].into(),
        },
    };
    let (started, outcome) = std::sync::mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name(format!("{provider}-install"))
        .spawn(move || {
            match launch_managed_request(
                Disposition::IndependentBoundedHelper {
                    timeout: Duration::from_secs(2),
                },
                request,
            ) {
                Ok(mut child) => {
                    let _ = started.send(Ok(()));
                    let _ = child.wait();
                }
                Err(error) => {
                    let _ = started.send(Err(error.to_string()));
                }
            }
        })
        .map_err(|error| error.to_string())?;
    outcome
        .recv()
        .map_err(|_| "installer launch unavailable".to_owned())?
}

#[allow(dead_code)]
fn launch_windows_local_installer(journal: &Path) -> Result<(), String> {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::time::{Duration, Instant};

    const TOTAL_DEADLINE: Duration = Duration::from_secs(70);
    const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
    const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
    const MAX_HEADER_BYTES: usize = 65536;
    const MAX_BODY_BYTES: usize = 65536;

    let start = Instant::now();

    let port_text = std::fs::read_to_string(journal.join("health/convey.port"))
        .map_err(|error| format!("convey port unavailable: {error}"))?;
    let trimmed = port_text.trim();
    if trimmed.is_empty() {
        return Err("convey port empty".into());
    }
    let port = trimmed
        .parse::<u16>()
        .map_err(|error| format!("convey port invalid: {error}"))?;

    let elapsed = start.elapsed();
    if elapsed >= TOTAL_DEADLINE {
        return Err("connection deadline elapsed".into());
    }
    let remaining = TOTAL_DEADLINE - elapsed;
    let connect_timeout = CONNECT_TIMEOUT.min(remaining);

    let mut stream =
        TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), connect_timeout)
            .map_err(|error| format!("connect failed: {error}"))?;

    stream
        .set_write_timeout(Some(WRITE_TIMEOUT))
        .map_err(|error| format!("set write timeout failed: {error}"))?;

    let request = format!(
        "POST /app/thinking/api/local/bootstrap?model=local/qwen3.5-4b&automatic=1 HTTP/1.1\r\n\
         Host: 127.0.0.1:{port}\r\n\
         Content-Length: 0\r\n\
         Connection: close\r\n\r\n"
    );

    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("write request failed: {error}"))?;

    // Read response with dynamic read timeouts bound by TOTAL_DEADLINE
    let mut response_bytes = Vec::new();
    let mut header_end_pos = None;
    let mut buf = [0u8; 4096];

    while header_end_pos.is_none() {
        let elapsed = start.elapsed();
        if elapsed >= TOTAL_DEADLINE {
            return Err("overall deadline elapsed while reading headers".into());
        }
        let read_timeout = TOTAL_DEADLINE - elapsed;
        stream
            .set_read_timeout(Some(read_timeout))
            .map_err(|error| format!("set read timeout failed: {error}"))?;

        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                response_bytes.extend_from_slice(&buf[..n]);
                if let Some(pos) = response_bytes
                    .windows(4)
                    .position(|window| window == b"\r\n\r\n")
                {
                    header_end_pos = Some(pos);
                } else if response_bytes.len() > MAX_HEADER_BYTES {
                    return Err("header ceiling exceeded".into());
                }
            }
            Err(error) => return Err(format!("read error: {error}")),
        }
    }

    let Some(header_split) = header_end_pos else {
        return Err("incomplete response headers".into());
    };
    if header_split > MAX_HEADER_BYTES {
        return Err("header ceiling exceeded".into());
    }

    let header_bytes = &response_bytes[..header_split];
    let header_str = std::str::from_utf8(header_bytes)
        .map_err(|_| "response headers not valid utf-8".to_string())?;

    let mut lines = header_str.lines();
    let status_line = lines.next().ok_or("missing status line")?;
    let mut status_parts = status_line.split_whitespace();
    let http_version = status_parts.next().ok_or("missing http version")?;
    if !matches!(http_version, "HTTP/1.0" | "HTTP/1.1") {
        return Err("invalid http version".into());
    }
    let status_code_str = status_parts.next().ok_or("missing status code")?;
    let status_code: u16 = status_code_str.parse().map_err(|_| "invalid status code")?;

    if (300..400).contains(&status_code) {
        return Err(format!("unexpected redirect status {status_code}"));
    }

    let mut content_length: Option<usize> = None;
    let mut is_chunked = false;

    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            let name = name.trim().to_ascii_lowercase();
            let value = value.trim();
            if name == "content-length" {
                if content_length.is_some() {
                    return Err("duplicate content length".into());
                }
                content_length = Some(value.parse().map_err(|_| "invalid content length")?);
            } else if name == "transfer-encoding" {
                if is_chunked || !value.eq_ignore_ascii_case("chunked") {
                    return Err("unsupported transfer encoding".into());
                }
                is_chunked = true;
            }
        }
    }
    if is_chunked && content_length.is_some() {
        return Err("ambiguous response framing".into());
    }

    if let Some(len) = content_length
        && len > MAX_BODY_BYTES
    {
        return Err("content length exceeds body ceiling".into());
    }

    let initial_body = response_bytes[header_split + 4..].to_vec();
    if initial_body.len() > MAX_BODY_BYTES {
        return Err("body ceiling exceeded".into());
    }

    let mut raw_body = initial_body;
    let expected_len = content_length;

    while expected_len.is_none_or(|len| raw_body.len() < len) {
        let elapsed = start.elapsed();
        if elapsed >= TOTAL_DEADLINE {
            return Err("overall deadline elapsed while reading body".into());
        }
        let read_timeout = TOTAL_DEADLINE - elapsed;
        stream
            .set_read_timeout(Some(read_timeout))
            .map_err(|error| format!("set read timeout failed: {error}"))?;

        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if raw_body.len() + n > MAX_BODY_BYTES {
                    return Err("body ceiling exceeded".into());
                }
                raw_body.extend_from_slice(&buf[..n]);
            }
            Err(error) => return Err(format!("read body error: {error}")),
        }
    }

    if let Some(len) = expected_len
        && raw_body.len() != len
    {
        return Err("body does not match content length".into());
    }

    let body_bytes = if is_chunked {
        decode_chunked(&raw_body)?
    } else {
        raw_body
    };

    if !(200..300).contains(&status_code) {
        return Err(format!("http status {status_code}"));
    }

    let value: serde_json::Value = serde_json::from_slice(&body_bytes)
        .map_err(|error| format!("invalid json body: {error}"))?;

    let install_state = value
        .get("install_state")
        .and_then(|v| v.as_str())
        .ok_or("missing install_state")?;

    match install_state {
        "installed" => Ok(()),
        "resolving" | "downloading" | "verifying" | "installing" => {
            let attempt_id = value
                .get("attempt_id")
                .and_then(|v| v.as_str())
                .filter(|id| !id.is_empty())
                .ok_or("in-flight state requires non-empty attempt_id")?;
            let _ = attempt_id;
            Ok(())
        }
        "failed" | "idle" | "unavailable" => Err(format!("refused install_state: {install_state}")),
        unknown => Err(format!("unknown install_state: {unknown}")),
    }
}

#[allow(dead_code)]
fn decode_chunked(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoded = Vec::new();
    let mut cursor = 0;
    while cursor < raw.len() {
        let rest = &raw[cursor..];
        let newline_pos = rest
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("incomplete chunk size line")?;
        let line =
            std::str::from_utf8(&rest[..newline_pos]).map_err(|_| "invalid chunk size line")?;
        let size_str = line.split(';').next().unwrap_or("").trim();
        let chunk_size =
            usize::from_str_radix(size_str, 16).map_err(|_| "invalid hex chunk size")?;
        cursor += newline_pos + 2;
        if chunk_size == 0 {
            // This endpoint emits no trailers. Require the closing empty line,
            // so a truncated JSON chunk cannot masquerade as an accepted launch.
            return if raw.get(cursor..) == Some(&b"\r\n"[..]) {
                Ok(decoded)
            } else {
                Err("incomplete chunk terminator".into())
            };
        }
        let end = cursor
            .checked_add(chunk_size)
            .ok_or("chunk size overflow")?;
        if end > raw.len() {
            return Err("truncated chunk data".into());
        }
        decoded.extend_from_slice(&raw[cursor..end]);
        cursor = end;
        if raw.get(cursor..cursor.saturating_add(2)) != Some(&b"\r\n"[..]) {
            return Err("missing chunk delimiter".into());
        }
        cursor += 2;
    }
    Err("missing final chunk".into())
}

fn resolve_journal_binary_from(exe_dir: &Path) -> PathBuf {
    let name = if cfg!(windows) {
        "solstone.exe"
    } else {
        "solstone-core-journal"
    };
    exe_dir.join(name)
}

fn resolve_journal_binary() -> Result<PathBuf, String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let exe_dir = executable.parent().ok_or_else(|| {
        format!(
            "supervisor executable has no parent: {}",
            executable.display()
        )
    })?;
    // Use the packaged Journal entry point beside this executable. Windows
    // installs it as solstone.exe; Unix installs it as solstone-core-journal.
    Ok(resolve_journal_binary_from(exe_dir))
}

#[derive(Debug)]
pub(crate) enum JournalBinaryPreflightError {
    CurrentExecutable,
    MissingOrNotExecutable { path: PathBuf },
    InvalidLayout,
}

pub(crate) fn preflight_journal_binary() -> Result<Option<PathBuf>, JournalBinaryPreflightError> {
    if app_fixture_binary().is_some() {
        return Ok(None);
    }
    let path =
        resolve_journal_binary().map_err(|_| JournalBinaryPreflightError::CurrentExecutable)?;
    validate_journal_binary(path).map(Some)
}

fn validate_journal_binary(path: PathBuf) -> Result<PathBuf, JournalBinaryPreflightError> {
    let metadata = std::fs::metadata(&path)
        .map_err(|_| JournalBinaryPreflightError::MissingOrNotExecutable { path: path.clone() })?;
    if !metadata.is_file() {
        return Err(JournalBinaryPreflightError::InvalidLayout);
    }
    #[cfg(unix)]
    if std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()) & 0o111 == 0 {
        return Err(JournalBinaryPreflightError::MissingOrNotExecutable { path });
    }
    Ok(path)
}

fn resolve_available_port() -> std::io::Result<u16> {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    Ok(listener.local_addr()?.port())
}

trait ConveyReadinessProbe: Send + Sync {
    fn is_ready(&self, journal: &Path, convey_argv: &[String], generation: Option<&str>) -> bool;
    fn wait_window(&self) -> Duration;
    fn poll_interval(&self) -> Duration;
}

struct TcpConveyReadinessProbe;

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn desktop_convey_is_ready(
    journal: &Path,
    argv: &[String],
    generation: Option<&str>,
    socket: Option<&Path>,
) -> bool {
    let Some(port) = argv.last().and_then(|arg| arg.parse::<u16>().ok()) else {
        return false;
    };
    let Some(generation) = generation else {
        return false;
    };
    let root = std::fs::canonicalize(journal).unwrap_or_else(|_| journal.to_owned());
    if let Some(socket) = socket
        && solstone_core_local_endpoint::ping(Some(socket), port, &root, Some(generation))
    {
        return true;
    }
    // TCP-only children still use this file. Do not release them until
    // Convey has replaced any previous start's port, then prove the
    // responding process is the generation we launched.
    let recorded_port = std::fs::read_to_string(journal.join("health/convey.port"))
        .ok()
        .and_then(|text| text.trim().parse::<u16>().ok());
    recorded_port == Some(port)
        && solstone_core_local_endpoint::ping(None, port, &root, Some(generation))
}

impl ConveyReadinessProbe for TcpConveyReadinessProbe {
    fn is_ready(&self, journal: &Path, argv: &[String], generation: Option<&str>) -> bool {
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        {
            let socket = solstone_core_local_endpoint::socket_for_journal(journal)
                .ok()
                .flatten();
            desktop_convey_is_ready(journal, argv, generation, socket.as_deref())
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            let _ = (argv, generation);
            let Some(port) = std::fs::read_to_string(journal.join("health/convey.port"))
                .ok()
                .and_then(|text| text.trim().parse::<u16>().ok())
            else {
                return false;
            };
            TcpStream::connect_timeout(
                &SocketAddr::from(([127, 0, 0, 1], port)),
                CONVEY_READY_CONNECT_TIMEOUT,
            )
            .is_ok()
        }
    }

    fn wait_window(&self) -> Duration {
        CONVEY_READY_WINDOW
    }

    fn poll_interval(&self) -> Duration {
        CONVEY_READY_INTERVAL
    }
}

struct FixtureConveyReadinessProbe {
    fast_timing: bool,
}

impl ConveyReadinessProbe for FixtureConveyReadinessProbe {
    fn is_ready(&self, _: &Path, convey_argv: &[String], _: Option<&str>) -> bool {
        ready_sleep_marker_path(convey_argv).is_some_and(|path| Path::new(path).exists())
    }

    fn wait_window(&self) -> Duration {
        if self.fast_timing {
            FAST_FIXTURE_CONVEY_READY_WINDOW
        } else {
            FIXTURE_CONVEY_READY_WINDOW
        }
    }

    fn poll_interval(&self) -> Duration {
        if self.fast_timing {
            FAST_FIXTURE_CONVEY_READY_INTERVAL
        } else {
            FIXTURE_CONVEY_READY_INTERVAL
        }
    }
}

pub(crate) struct LocalProvider {
    pub coordinator: ProviderRuntimeCoordinator,
    pub shared: Arc<LocalRuntimeShared>,
    pub truth: LocalTruthSeam,
    pub lifecycle: LocalLifecycleSeam,
    pub probe: LocalProbeSeam,
    pub store: FileRuntimeStore,
    pub state: ProviderRuntimeState,
    pub processes: Vec<solstone_core_system::provider_runtime::ManagedProcess>,
    pub fixture_probe_ready: bool,
}

pub(crate) struct ParakeetProvider {
    pub coordinator: ProviderRuntimeCoordinator,
    pub shared: Arc<ParakeetRuntimeShared>,
    pub truth: ParakeetTruthSeam,
    pub lifecycle: ParakeetLifecycleSeam,
    pub probe: ParakeetProbeSeam,
    pub store: FileRuntimeStore,
    pub state: ProviderRuntimeState,
    pub processes: Vec<solstone_core_system::provider_runtime::ManagedProcess>,
}

pub(crate) struct SupervisorOutcome {
    pub lifecycle: SupervisorLifecycle,
    pub state: SupervisorState,
    pub regime: ShutdownRegime,
    pub stop_reason: tick::SupervisorStopReason,
}

#[derive(Debug)]
pub(crate) enum RuntimeBootError {
    Startup(String),
    #[cfg(unix)]
    BootstrapRecoveryRequired(ParentLossCoordinatorBootstrapFailure),
    SyncScan(solstone_core_system::lifecycle::SyncScanFailure),
    AdmissionWaitTerminal,
    ParentLostBeforeReadiness(ParentLossReason),
}

impl std::fmt::Display for RuntimeBootError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Startup(error) => formatter.write_str(error),
            #[cfg(unix)]
            Self::BootstrapRecoveryRequired(reason) => {
                write!(
                    formatter,
                    "parent-loss coordinator bootstrap recovery required: {reason}"
                )
            }
            Self::SyncScan(error) => write!(formatter, "sync scan failed: {error}"),
            Self::AdmissionWaitTerminal => {
                formatter.write_str("post-publication heartbeat conflict")
            }
            Self::ParentLostBeforeReadiness(reason) => {
                write!(formatter, "parent lost before readiness: {reason:?}")
            }
        }
    }
}

impl SupervisorState {
    pub(crate) fn into_shutdown_driver(self, regime: ShutdownRegime) -> SupervisorShutdownDriver {
        SupervisorShutdownDriver::new(
            self,
            tokio::runtime::Handle::current(),
            matches!(regime, ShutdownRegime::ParentLossBounded),
            Arc::new(StderrBoundedShutdownDiagnosticSink),
        )
    }

    pub(crate) fn reap_managed(&mut self) {
        // TaskQueue owns its worker reaping; provider reconciliation marks owned
        // process records non-running once their cleanup result is committed.
        self.local.processes.retain(|process| process.running);
        self.parakeet.processes.retain(|process| process.running);
        for app in &mut self.app_processes {
            let exited = match app.process.as_mut() {
                Some(process) => match process.poll() {
                    Ok(Some(_)) => {
                        process.cleanup();
                        true
                    }
                    Ok(None) => false,
                    Err(error) => {
                        log::warn!(
                            "supervisor: failed to poll {} during reap: {error}",
                            app.service.as_str()
                        );
                        false
                    }
                },
                None => false,
            };
            if exited {
                app.process = None;
                app.started_at = None;
                app.restart_at = None;
            }
        }
    }

    pub(crate) fn reap_managed_until(&mut self, deadline: Instant) -> bool {
        self.local.processes.retain(|process| process.running);
        self.parakeet.processes.retain(|process| process.running);
        let mut completed = true;
        for app in &mut self.app_processes {
            if Instant::now() >= deadline {
                completed = false;
                break;
            }
            let exited = match app.process.as_mut() {
                Some(process) => match process.poll() {
                    Ok(Some(_)) => {
                        if !process.cleanup_until(deadline) {
                            completed = false;
                        }
                        true
                    }
                    Ok(None) => false,
                    Err(error) => {
                        log::warn!(
                            "supervisor: failed to poll {} during reap: {error}",
                            app.service.as_str()
                        );
                        false
                    }
                },
                None => false,
            };
            if exited {
                app.process = None;
                app.started_at = None;
                app.restart_at = None;
            }
        }
        completed
    }
}

fn app_fixture_binary() -> Option<String> {
    if std::env::var(APP_FIXTURE_ENABLED_ENV).as_deref() != Ok("1") {
        return None;
    }
    std::env::var(APP_FIXTURE_BINARY_ENV).ok()
}

fn convey_readiness_probe(
    fixture_binary: Option<&str>,
    fast_fixture_timing: bool,
) -> Box<dyn ConveyReadinessProbe> {
    if fixture_binary.is_some() {
        return Box::new(FixtureConveyReadinessProbe {
            fast_timing: fast_fixture_timing,
        });
    }
    Box::new(TcpConveyReadinessProbe)
}

fn app_processes(
    options: &SupervisorOptions,
    journal: &Path,
    fixture_binary: Option<&str>,
    journal_binary: Option<&Path>,
    convey_port: u16,
    fast_fixture_timing: bool,
) -> Vec<ManagedAppProcess> {
    app_service_enablement(options)
        .into_iter()
        .map(|(service, enabled)| {
            ManagedAppProcess::new(
                service,
                enabled,
                journal,
                fixture_binary,
                journal_binary,
                convey_port,
                fast_fixture_timing,
            )
        })
        .collect()
}

fn app_service_enablement(options: &SupervisorOptions) -> Vec<(HostedServiceKind, bool)> {
    let mut services = Vec::with_capacity(HostedServiceKind::ALL.len());
    for service in HostedServiceKind::ALL {
        let enabled = match service {
            HostedServiceKind::Convey => !options.no_convey,
            HostedServiceKind::Sense => true,
            HostedServiceKind::Cortex => !options.no_cortex,
            HostedServiceKind::Spl => !options.no_spl,
            HostedServiceKind::Mcp | HostedServiceKind::McpLocalDoor => {
                if cfg!(feature = "journal-mcp-endpoint") {
                    true
                } else {
                    continue;
                }
            }
        };
        services.push((service, enabled));
    }
    services
}

#[cfg(unix)]
pub(crate) async fn bootstrap_parent_loss_before_speakers(
    journal: &Path,
    options: &SupervisorOptions,
    supervisor_heartbeat_filename: String,
) -> Result<ParentLossCoordinatorSession, RuntimeBootError> {
    let supervisor = current_supervisor_instance().map_err(RuntimeBootError::Startup)?;
    bootstrap_parent_loss_coordinator(
        journal,
        supervisor,
        app_service_enablement(options)
            .into_iter()
            .filter(|(_, enabled)| *enabled)
            .map(|(service, _)| service)
            .collect(),
        supervisor_heartbeat_filename,
    )
    .await
    .map_err(RuntimeBootError::BootstrapRecoveryRequired)
}

pub(crate) fn spawn_app_process(
    app: &mut ManagedAppProcess,
    journal: &Path,
    sink: Arc<CallosumSocketServer>,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), String> {
    if app.service == HostedServiceKind::Convey {
        // A cleanup that failed at exit is retried here before a new child may claim the door.
        withhold_app_direct_door(app, journal).map_err(|error| {
            format!("previous direct-door cleanup authority is still retained: {error}")
        })?;
        let generation = peek_direct_door_generation(journal)
            .map_err(|error| format!("failed to retain direct-door cleanup authority: {error}"))?;
        app.direct_door_generation = Some(generation);
    }
    #[cfg(unix)]
    let active = {
        let ledger = ParentLossLedger::open(journal)
            .map_err(|error| format!("could not open parent-loss lifecycle: {error}"))?;
        ledger
            .active_generation()
            .map_err(|error| format!("could not read parent-loss lifecycle: {error}"))?
            .ok_or_else(|| "parent-loss coordinator has no active generation".to_owned())?
    };
    let launch_id = format!(
        "{}-{}-{}",
        app.service.as_str(),
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |value| value.as_nanos())
    );
    #[cfg(unix)]
    let mut environment = BTreeMap::from([(
        OsString::from("SOL_SUPERVISOR_SPAWNED"),
        OsString::from("1"),
    )]);
    #[cfg(windows)]
    let mut environment = BTreeMap::new();
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    {
        let socket =
            solstone_core_local_endpoint::socket_for_journal(journal).unwrap_or_else(|error| {
                log::warn!("journal socket path unavailable: {error}");
                None
            });
        environment.insert(
            solstone_core_local_endpoint::SOCKET_ENV.into(),
            socket.map_or_else(OsString::new, |path| path.into_os_string()),
        );
        if app.service == HostedServiceKind::Convey {
            let generation = solstone_core_local_endpoint::fresh_generation();
            environment.insert(
                solstone_core_local_endpoint::GENERATION_ENV.into(),
                generation.clone().into(),
            );
            app.local_generation = Some(generation);
        }
    }
    // Convey's transcript reprocessing and discovery helpers must borrow the
    // supervisor generation just as the resident Sense service does.
    let needs_generation = matches!(
        app.service,
        HostedServiceKind::Sense | HostedServiceKind::Convey
    );
    if needs_generation {
        environment.extend(sense_child_environment.environment.clone());
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if app.service != HostedServiceKind::Convey {
        environment.remove(std::ffi::OsStr::new("SOLSTONE_CONVEY_PORT"));
        environment.extend(solstone_core_local_endpoint::internal_environment(journal));
    }

    #[cfg(unix)]
    let provenance = HostedLaunchProvenance {
        journal: journal.to_path_buf(),
        generation: active.generation,
        launch_id,
        service: Some(app.service),
        parent_launch_id: None,
        acknowledgement_timeout: PARENT_LOSS_CHILD_ADMISSION_TIMEOUT,
    };
    #[cfg(windows)]
    let provenance = {
        let owner = solstone_core_installation_identity::owner_base()
            .map_err(|error| format!("owner storage: {error}"))?;
        let root = crate::installation_context::identity_root_from_current_executable()
            .map_err(|error| format!("installation root: {error}"))?;
        let root_token = solstone_core_installation_identity::root_token_from_path(&root)
            .map_err(|error| format!("root token: {error}"))?;
        let binding =
            solstone_core_installation_identity::load_installation_binding(&owner, &root_token)
                .map_err(|error| format!("saved binding: {error}"))?;
        let guards = solstone_core_installation_identity::service_guard_environment(
            &solstone_core_installation_identity::GuardFields::from_binding(&binding),
        );
        environment.extend(
            guards
                .into_iter()
                .map(|(key, value)| (key.into(), value.into())),
        );
        environment.insert("SOLSTONE_JOURNAL".into(), journal.as_os_str().to_owned());
        HostedLaunchProvenance {
            journal: journal.to_path_buf(),
            generation: binding.generation.get(),
            launch_id,
            service: Some(app.service),
            parent_launch_id: None,
            acknowledgement_timeout: PARENT_LOSS_CHILD_ADMISSION_TIMEOUT,
        }
    };

    let authority = launch_managed_hosted(
        Disposition::InheritedParentScope,
        ManagedLaunchRequest {
            #[cfg(windows)]
            read_file_grants: if needs_generation {
                sense_child_environment.read_file_grants.clone()
            } else {
                Vec::new()
            },
            command: app.argv.clone(),
            options: SpawnOptions {
                journal_root: journal.to_path_buf(),
                reference: format!("supervisor-app-{}", app.service.as_str()),
                day: None,
                sink: Some(Arc::new(SupervisorProcessSink { server: sink })),
                environment,
            },
        },
        provenance,
    )
    .map_err(|error| error.to_string())?;
    let process = authority
        .into_managed()
        .map_err(|error| error.to_string())?;
    app.process = Some(process);
    apply_app_started_at(app, journal, Instant::now());
    Ok(())
}

fn start_app_process(
    app: &mut ManagedAppProcess,
    journal: &Path,
    sink: Arc<CallosumSocketServer>,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) {
    if let Err(error) = spawn_app_process(app, journal, sink, sense_child_environment) {
        log::warn!(
            "supervisor: failed to start {}: {error}",
            app.service.as_str()
        );
        apply_app_exit(app, journal, AppExit::SpawnFailure);
    }
}

async fn wait_for_convey_ready(
    app: &mut ManagedAppProcess,
    journal: &Path,
    probe: &dyn ConveyReadinessProbe,
    lifecycle: &mut SupervisorLifecycle,
    heartbeat_interval: Duration,
) -> Result<bool, SyncTickOutcome> {
    let start = Instant::now();
    renew_pre_ready_heartbeat(lifecycle)?;
    let mut last_heartbeat = Instant::now();
    loop {
        let exited = match app.process.as_mut() {
            Some(process) => match process.poll() {
                Ok(Some(exit_code)) => {
                    process.cleanup();
                    Some(exit_code)
                }
                Ok(None) => None,
                Err(error) => {
                    log::warn!(
                        "supervisor: failed to poll convey during startup: {error}; continuing into supervise loop"
                    );
                    return Ok(false);
                }
            },
            None => return Ok(false),
        };
        if let Some(exit_code) = exited {
            apply_app_exit(app, journal, AppExit::Process { code: exit_code });
            log::warn!(
                "supervisor: convey exited during startup (exit {exit_code}); continuing into supervise loop"
            );
            return Ok(false);
        }
        if probe.is_ready(journal, &app.argv, app.local_generation.as_deref()) {
            return Ok(true);
        }
        if last_heartbeat.elapsed() >= heartbeat_interval {
            renew_pre_ready_heartbeat(lifecycle)?;
            last_heartbeat = Instant::now();
        }
        if start.elapsed() >= probe.wait_window() {
            log::warn!(
                "supervisor: convey was not ready during startup; continuing into supervise loop"
            );
            return Ok(false);
        }
        tokio::time::sleep(probe.poll_interval()).await;
    }
}

fn renew_pre_ready_heartbeat(lifecycle: &mut SupervisorLifecycle) -> Result<(), SyncTickOutcome> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |value| value.as_secs_f64());
    match lifecycle.tick_sync(None, now) {
        SyncTickOutcome::Healthy => Ok(()),
        outcome => Err(outcome),
    }
}

#[allow(clippy::too_many_arguments)]
async fn start_app_stack(
    app_processes: &mut [ManagedAppProcess],
    journal: &Path,
    sink: Arc<CallosumSocketServer>,
    probe: &dyn ConveyReadinessProbe,
    lifecycle: &mut SupervisorLifecycle,
    heartbeat_interval: Duration,
    sense_child_environment: &solstone_core_system::process::ChildLaunchContext,
) -> Result<(), SyncTickOutcome> {
    for app in app_processes.iter_mut() {
        if !app.enabled {
            continue;
        }
        start_app_process(app, journal, sink.clone(), sense_child_environment);
        if app.service == HostedServiceKind::Convey && app.process.is_some() {
            let _ =
                wait_for_convey_ready(app, journal, probe, lifecycle, heartbeat_interval).await?;
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)] // Windows adds the service guard and installed-task launch.
pub(crate) async fn boot_and_tick(
    #[cfg(unix)] lifecycle: PreReadySupervisorLifecycle,
    #[cfg(windows)] lifecycle: SupervisorLifecycle,
    journal: PathBuf,
    options: SupervisorOptions,
    journal_binary: Option<PathBuf>,
    parent_watch: Option<ParentWatch>,
    #[cfg(unix)] parent_loss_coordinator: ParentLossCoordinatorSession,
    sense_child_environment: solstone_core_system::process::ChildLaunchContext,
    #[cfg(windows)] service_guard: solstone_core_installation_identity::GuardFields,
    #[cfg(windows)] installed_task: Option<
        &solstone_core_system::process::AdmittedInstalledTaskLaunch,
    >,
) -> Result<SupervisorOutcome, RuntimeBootError> {
    #[cfg(unix)]
    let mut lifecycle = lifecycle.into_lifecycle();
    #[cfg(windows)]
    let mut lifecycle = lifecycle;
    let mut shutdown_signals = match tick::ShutdownSignals::install() {
        Ok(signals) => signals,
        Err(error) => return Err(abort_pre_ready(&lifecycle, error)),
    };
    let server = Arc::new(
        match CallosumSocketServer::bind(journal.join("health/callosum.sock")).await {
            Ok(server) => server,
            Err(error) => return Err(abort_pre_ready(&lifecycle, error)),
        },
    );
    // The supervisor keeps the journal's one confidential connection; other
    // processes' calls reach it here, or connect directly if this fails.
    let _confidential_broker =
        match solstone_core_generate_wire::ConfidentialBroker::start(&journal) {
            Ok(broker) => Some(broker),
            Err(error) => {
                log::warn!("confidential calls will each connect directly: {error}");
                None
            }
        };
    let mut connection =
        CallosumSocketConnection::new(journal.join("health/callosum.sock"), serde_json::Map::new());
    connection.start();
    if let Err(error) = wait_for_callosum_connection(&mut connection).await {
        connection.stop().await;
        server.stop().await;
        return Err(abort_pre_ready(&lifecycle, error));
    }
    let default_cap = std::env::var("SOLSTONE_SUPERVISOR_TASK_CAP_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .map(Duration::from_secs)
        .unwrap_or(DEFAULT_TASK_MAX_RUNTIME);
    let mut cap_resolver = DefaultCapResolver::new(default_cap);
    for (partition, cap) in solstone_core_system::schedule::baseline_cap_contributions() {
        cap_resolver.set_override(partition, cap);
    }
    let parakeet_shared = Arc::new(ParakeetRuntimeShared::default());
    let queue_options = TaskQueueOptions {
        #[cfg(windows)]
        read_file_grants: sense_child_environment.read_file_grants.clone(),
        journal_root: journal.clone(),
        cap_resolver: Arc::new(cap_resolver),
        process_state_probe: Arc::new(SystemProcessStateProbe),
        queue_sink: Some(Arc::new(SupervisorTaskQueueSink(Arc::clone(&server)))),
        process_sink: Some(Arc::new(SupervisorProcessSink {
            server: Arc::clone(&server),
        })),
        ready: false,
        before_deadline_commit: None,
        child_environment: sense_child_environment.environment.clone(),
        task_binary: journal_binary.clone(),
    };
    let queue = TaskQueue::new(queue_options);
    let admission_root = match solstone_core_journal_io::JournalRoot::open(&journal) {
        Ok(root) => Arc::new(root),
        Err(error) => {
            connection.stop().await;
            server.stop().await;
            return Err(abort_pre_ready(&lifecycle, error));
        }
    };
    let mut owner = match OwnerCheck::start(Arc::clone(&admission_root)) {
        Ok(check) => check,
        Err(error) => {
            return Err(
                abort_published_setup(&lifecycle, &queue, &mut connection, &server, error).await,
            );
        }
    };
    let imports = super::imports::Imports::default();
    let stopped = imports.stopped.clone();
    queue
        .install_submission_admission(Arc::new(move |command, current| {
            let Ok(_use) = solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(
                Arc::clone(&admission_root),
            ) else {
                return false;
            };
            solstone_core_import_host::call::admit_command(
                command,
                admission_root.canonical_path(),
                &|| current() && admission_root.revalidate_canonical_binding().is_ok(),
                &|| !stopped.load(std::sync::atomic::Ordering::Acquire),
            )
            .is_ok()
        }))
        .expect("new queue has no submission hook");
    let clock: Arc<dyn solstone_core_system::provider_runtime::RuntimeClock> =
        Arc::new(SystemRuntimeClock::default());
    let local_shared = Arc::new(LocalRuntimeShared::default());
    #[cfg(any(debug_assertions, feature = "full-tests"))]
    let fixture_truth = std::env::var("SOLSTONE_SUPERVISOR_LOCAL_FIXTURE").as_deref() == Ok("1");
    #[cfg(not(any(debug_assertions, feature = "full-tests")))]
    let fixture_truth = false;
    // The process fixture uses Vulkan without inspecting host GPU hardware.
    // Truth still records the pinned artifact-derived launch request.
    let truth = if fixture_truth {
        LocalTruthSeam::with_config(
            local_shared.clone(),
            LocalTruthConfig {
                journal_path: journal.clone(),
                platform: solstone_core_system::provider_runtime::LocalHost::Linux,
                arch: std::env::consts::ARCH,
                nvidia_probe: Some(solstone_core_local::NvidiaProbe::absent()),
                vulkan: solstone_core_system::vulkan_observe::VulkanObservation {
                    devices: vec![solstone_core_local::VulkanDevice {
                        index: 0,
                        name: "fixture GPU".into(),
                        device_type: Some(2),
                        vram_mib: 16_000,
                    }],
                    succeeded: true,
                },
                windows_package: None,
            },
        )
    } else {
        let seam = LocalTruthSeam::new(local_shared.clone(), journal.clone());
        // Linux and macOS launch the installer process. Windows follows a moved
        // model pin by posting to this journal's convey Thinking installer.
        #[cfg(not(windows))]
        let seam = seam.with_installer(Arc::new(launch_local_installer));
        #[cfg(windows)]
        let seam = seam.with_installer(Arc::new(launch_windows_local_installer));
        seam
    };
    let truth = truth.with_maintenance_queue(queue.clone(), clock.clone());
    #[cfg(debug_assertions)]
    let truth = match std::env::var("SOLSTONE_SUPERVISOR_LOCAL_IDLE_SECONDS")
        .ok()
        .and_then(|seconds| seconds.parse().ok())
        .filter(|_| fixture_truth)
    {
        Some(seconds) => truth.with_idle_unload_seconds(seconds),
        None => truth,
    };
    let local_standby_for_server = truth.standby_handle();
    let local_shared_for_server = local_shared.clone();
    let queue_for_server = queue.clone();
    server.set_local_inference_snapshot_source(move || {
        let credentials = local_shared_for_server.launch_credentials();
        local_standby_for_server.engine_requested(&queue_for_server, credentials.is_some());
        if let Some((generation, port, token)) = credentials {
            solstone_core_callosum::LocalInferenceSnapshot::try_new(generation, port, &token)
                .map_or(
                    solstone_core_callosum::LocalInferenceSnapshotOffer::Unavailable,
                    solstone_core_callosum::LocalInferenceSnapshotOffer::Ready,
                )
        } else {
            solstone_core_callosum::LocalInferenceSnapshotOffer::Unavailable
        }
    });
    let local = LocalProvider {
        coordinator: ProviderRuntimeCoordinator::new(),
        shared: local_shared.clone(),
        truth,
        lifecycle: LocalLifecycleSeam::new(local_shared.clone(), clock.clone())
            .with_journal(journal.clone()),
        probe: LocalProbeSeam::new(local_shared.clone(), journal.clone()),
        store: FileRuntimeStore::new(
            journal.clone(),
            ProviderName::Local,
            local_shared.clone(),
            clock.clone(),
        ),
        state: ProviderRuntimeState::new(ProviderName::Local),
        processes: Vec::new(),
        fixture_probe_ready: fixture_truth,
    };
    // The four blockers that once made this a seeded stub are CLOSED. Keeping
    // the contract here, satisfied rather than deleted, because it is what a
    // cutover wave reads to decide whether it may proceed:
    //   - Installed-artifact resolution: `ParakeetTruthSeam` derives pinned
    //     binary and model paths and verifies each resolves to a regular file.
    //     No bare PATH-resolved names.
    //   - Device selection: `ParakeetTruthSeam::new` fills Vulkan devices from
    //     the packaged probe, prefers hardware over software ICDs, and WARNS
    //     when auto cannot honour a GPU. Missing Vulkan binaries stay on CPU.
    //   - Thread count: `parakeet_physical_thread_count()` — physical cores
    //     from `/proc/cpuinfo` on Linux, with a documented fallback. Not a
    //     constant.
    //   - Truth seam: a real `ParakeetTruthSeam` replaces `NoopWorkers`, and
    //     the `next_truth_at: f64::MAX` sentinel is gone, so desired-vs-actual
    //     state is re-observed on the tick like Local's.
    //
    // ⚠ STILL NARROWER THAN PYTHON, and deliberately — see the module header on
    // `provider_runtime::parakeet_truth_seam`. Linux presence-follows the
    // current CPU server, Vulkan server, and model manifests, and starts
    // `install-provider parakeet` when a pin is missing or mismatched,
    // including for a journal that never installed a model. This tick still does not
    // hash artifact bytes or probe the binary. It reads install status and the
    // lease only to decide whether to start the installer. Those remaining gaps
    // do not leave the provider unmanaged.
    let parakeet_fixture = std::env::var(PARAKEET_FIXTURE_ENV).as_deref() == Ok("1");
    let parakeet_truth = if parakeet_fixture {
        ParakeetTruthSeam::with_config(
            parakeet_shared.clone(),
            ParakeetTruthConfig {
                journal_path: journal.clone(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                #[cfg(not(windows))]
                nvidia_probe: None,
            },
        )
    } else {
        let seam = ParakeetTruthSeam::new(parakeet_shared.clone(), journal.clone());
        #[cfg(target_os = "linux")]
        let seam = seam.with_installer(Arc::new(launch_parakeet_installer));
        seam
    };
    let parakeet = ParakeetProvider {
        coordinator: ProviderRuntimeCoordinator::new(),
        shared: parakeet_shared.clone(),
        truth: parakeet_truth,
        lifecycle: ParakeetLifecycleSeam::new(parakeet_shared.clone(), clock.clone())
            .with_journal(journal.clone()),
        probe: ParakeetProbeSeam::new(parakeet_shared.clone(), journal.clone()),
        store: FileRuntimeStore::new(
            journal.clone(),
            ProviderName::Parakeet,
            parakeet_shared.clone(),
            clock,
        ),
        state: ProviderRuntimeState::new(ProviderName::Parakeet),
        processes: Vec::new(),
    };
    let wall = tick::owner_now(&journal);
    let now = ScheduleNow::in_zone(wall.timestamp(), wall.time_zone().clone());
    let scheduler = if options.no_schedule {
        None
    } else {
        let schedule_config_path = journal.join("config/schedules.json");
        if let Err(error) = initialize_schedule_config(&schedule_config_path) {
            return Err(
                abort_published_setup(&lifecycle, &queue, &mut connection, &server, error).await,
            );
        }
        let fresh_schedules = reconcile_schedules(&schedule_config_path, now.unix_millis);
        let mut scheduler = match ScheduleEngine::init(
            schedule_config_path,
            journal.join("health/scheduler.json"),
            now.clone(),
        ) {
            Ok((scheduler, _)) => scheduler,
            Err(error) => {
                return Err(abort_published_setup(
                    &lifecycle,
                    &queue,
                    &mut connection,
                    &server,
                    error,
                )
                .await);
            }
        };
        let schedule_sink = SupervisorScheduleSink {
            imports: &imports,
            journal: &journal,
            queue: queue.clone(),
            server: server.clone(),
        };
        let _ = scheduler.catch_up(now, &schedule_sink, &fresh_schedules);
        Some(scheduler)
    };
    let fixture_binary = app_fixture_binary();
    let fast_fixture_timing = fixture_binary.is_some()
        && std::env::var(APP_FIXTURE_FAST_TIMING_ENV).as_deref() == Ok("1");
    let readiness_probe = convey_readiness_probe(fixture_binary.as_deref(), fast_fixture_timing);
    let convey_port = if options.port != 0 {
        options.port
    } else {
        match resolve_available_port() {
            Ok(port) => port,
            Err(error) => {
                return Err(abort_published_setup(
                    &lifecycle,
                    &queue,
                    &mut connection,
                    &server,
                    error,
                )
                .await);
            }
        }
    };
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let sense_child_environment = {
        let mut context = sense_child_environment;
        let socket =
            solstone_core_local_endpoint::socket_for_journal(&journal).unwrap_or_else(|error| {
                log::warn!("journal socket path unavailable: {error}");
                None
            });
        context.environment.insert(
            solstone_core_local_endpoint::SOCKET_ENV.into(),
            socket.map_or_else(OsString::new, |p| p.into_os_string()),
        );
        context.environment.insert(
            solstone_core_local_endpoint::INTERNAL_ROOT_ENV.into(),
            std::fs::canonicalize(&journal)
                .unwrap_or_else(|_| journal.clone())
                .into_os_string(),
        );
        context.environment.insert(
            solstone_core_local_endpoint::INTERNAL_PORT_ENV.into(),
            convey_port.to_string().into(),
        );
        context
    };
    let app_processes = app_processes(
        &options,
        &journal,
        fixture_binary.as_deref(),
        journal_binary.as_deref(),
        convey_port,
        fast_fixture_timing,
    );
    #[cfg(unix)]
    let parent_loss_coordinator = Some(parent_loss_coordinator);
    #[cfg(windows)]
    let parent_loss_coordinator = None;
    let direct_port = match selected_direct_door_port(&journal, options.direct_port) {
        Ok(port) => port,
        Err(error) => {
            return Err(
                abort_published_setup(&lifecycle, &queue, &mut connection, &server, error).await,
            );
        }
    };
    if let Err(error) = persist_direct_door_port(&journal, direct_port) {
        return Err(
            abort_published_setup(&lifecycle, &queue, &mut connection, &server, error).await,
        );
    }
    if let Err(error) = initialize_direct_door(&journal, direct_port) {
        return Err(
            abort_published_setup(&lifecycle, &queue, &mut connection, &server, error).await,
        );
    }
    let mut state = SupervisorState {
        discovery: super::WorkDiscovery::new(journal.clone(), queue.clone(), !options.no_daily),
        journal,
        #[cfg(windows)]
        service_guard,
        no_daily: options.no_daily,
        server,
        connection,
        queue,
        last_sync_snapshot: None,
        stale_heartbeats: Vec::new(),
        shutdown_started: AtomicBool::new(false),
        started: Instant::now(),
        imports,
        scheduler,
        recorded_schedule_completions: BTreeSet::new(),
        app_processes,
        local,
        parakeet,
        flush: FlushState::default(),
        daily: DailyState {
            last_day: Some(wall.date()),
        },
        last_activity_settle_scan: Instant::now() - Duration::from_secs(60),
        last_activity_media_scan: Instant::now() - Duration::from_secs(60),
        last_index_todo_scan: None,
        review: ReviewWorker::default(),
        index_checks: None,
        last_bundles_look: None,
        bundles_look: None,
        bundles_were_looked_at: false,
        last_scratch_sweep: None,
        last_disk_space_check: None,
        wedge: WedgeState::default(),
        timing: SupervisorTiming::for_app_fixture(fast_fixture_timing),
        parent_loss_coordinator,
        sense_child_environment,
        retained_sense: None,
    };
    let startup_journal = state.journal.clone();
    let startup_server = Arc::clone(&state.server);
    let pre_ready_heartbeat_interval = if fast_fixture_timing {
        FAST_FIXTURE_PRE_READY_HEARTBEAT_INTERVAL
    } else {
        Duration::from_secs_f64(DEFAULT_INTERVAL_SECONDS)
    };
    // Voice setup is served by the app stack. Keep it behind the
    // decision, but maintain the lease and honour a stop while we wait.
    let mut renewed = Instant::now();
    #[cfg(windows)]
    let mut pending = Vec::new();
    while !owner.finished() {
        if let Some(watch) = parent_watch
            && let ParentWatchStatus::Lost(reason) =
                watch.check(&solstone_core_system::process::SystemProcessInstanceSource)
        {
            drop(owner);
            return Err(abort_pre_ready_state(
                &mut state,
                &lifecycle,
                RuntimeBootError::ParentLostBeforeReadiness(reason),
            )
            .await);
        }
        if renewed.elapsed() >= pre_ready_heartbeat_interval {
            if let Err(error) = renew_pre_ready_heartbeat(&mut lifecycle) {
                drop(owner);
                return Err(abort_pre_ready_state(
                    &mut state,
                    &lifecycle,
                    classify_pre_ready_sync_error(error),
                )
                .await);
            }
            renewed = Instant::now();
        }
        let stop = tokio::time::timeout(Duration::from_millis(50), shutdown_signals.wait())
            .await
            .ok()
            .map(tick::SupervisorStopReason::Signal);
        #[cfg(windows)]
        let mut stop = stop;
        #[cfg(windows)]
        {
            if tick::host_session_ending(installed_task) {
                stop = Some(tick::SupervisorStopReason::HostSessionEnd);
            }
            for _ in 0..64 {
                let Ok(Some(message)) =
                    tokio::time::timeout(Duration::ZERO, state.connection.next_message()).await
                else {
                    break;
                };
                if tick::service_stop_is_admitted(&state, &message) {
                    stop = Some(tick::SupervisorStopReason::Signal(
                        tick::SupervisorSignal::SigTerm,
                    ));
                    break;
                }
                pending.push(message);
            }
        }
        if let Some(stop_reason) = stop {
            drop(owner);
            return Ok(SupervisorOutcome {
                lifecycle,
                state,
                regime: shutdown_regime_for(&stop_reason),
                stop_reason,
            });
        }
    }
    if owner.worker.take().expect("owner check").join().is_err() {
        return Err(abort_pre_ready_state(
            &mut state,
            &lifecycle,
            RuntimeBootError::Startup("owner check panicked".into()),
        )
        .await);
    }
    let startup_sense_child_environment = state.sense_child_environment.clone();
    if let Err(outcome) = start_app_stack(
        &mut state.app_processes,
        &startup_journal,
        startup_server,
        readiness_probe.as_ref(),
        &mut lifecycle,
        pre_ready_heartbeat_interval,
        &startup_sense_child_environment,
    )
    .await
    {
        let startup = classify_pre_ready_sync_error(outcome);
        return Err(abort_pre_ready_state(&mut state, &lifecycle, startup).await);
    }
    pause_before_final_parent_check().await;
    if let Some(watch) = parent_watch
        && let ParentWatchStatus::Lost(reason) =
            watch.check(&solstone_core_system::process::SystemProcessInstanceSource)
    {
        return Err(abort_pre_ready_state(
            &mut state,
            &lifecycle,
            RuntimeBootError::ParentLostBeforeReadiness(reason),
        )
        .await);
    }
    if let Err(outcome) = renew_pre_ready_heartbeat(&mut lifecycle) {
        let startup = classify_pre_ready_sync_error(outcome);
        return Err(abort_pre_ready_state(&mut state, &lifecycle, startup).await);
    }
    #[cfg(not(windows))]
    let ready_extra = serde_json::Map::new();
    #[cfg(windows)]
    let ready_extra = {
        let mut extra = serde_json::Map::new();
        if let Some(root) = installed_task {
            if root.journal() != state.journal.as_path() {
                let startup = RuntimeBootError::Startup("installed root journal mismatch".into());
                return Err(abort_pre_ready_state(&mut state, &lifecycle, startup).await);
            }
            extra.insert(
                "windows_task_forwarder".into(),
                serde_json::json!({
                    "instance": root.forwarder(), "launch_id": root.launch_id(),
                }),
            );
        }
        extra
    };

    let journal_for_boot = state.journal.clone();
    let journal_for_refresh = state.journal.clone();
    let ready_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |value| value.as_secs_f64());
    if let Err(error) = super::admitted_boot::finish_admitted_start(
        || lifecycle.signal_ready(ready_at, ready_extra),
        || state.queue.set_ready(),
        move || super::admitted_boot::record_admitted_boot(&journal_for_boot),
        move || super::admitted_boot::refresh_installed_assets(&journal_for_refresh),
    ) {
        let startup = RuntimeBootError::Startup(error.to_string());
        return Err(abort_pre_ready_state(&mut state, &lifecycle, startup).await);
    }
    state.review.start(&state.journal, true);
    #[cfg(windows)]
    for message in pending {
        tick::handle_message(&mut state, message);
    }
    if !state.no_daily {
        state.discovery.request();
    }
    let stop_reason = tick::run(
        &mut state,
        &mut lifecycle,
        &mut shutdown_signals,
        parent_watch,
        #[cfg(windows)]
        installed_task,
    )
    .await;
    let regime = shutdown_regime_for(&stop_reason);
    Ok(SupervisorOutcome {
        lifecycle,
        state,
        regime,
        stop_reason,
    })
}

fn shutdown_regime_for(stop_reason: &tick::SupervisorStopReason) -> ShutdownRegime {
    match stop_reason {
        tick::SupervisorStopReason::ParentLost(_) => ShutdownRegime::ParentLossBounded,
        // Session end is the same kind of fact as parent loss -- a deadline
        // set outside this process, after which it is killed -- so it takes
        // the same bounded regime. The standard budget is fifteen seconds and
        // Windows allows about five.
        tick::SupervisorStopReason::HostSessionEnd => ShutdownRegime::ParentLossBounded,
        tick::SupervisorStopReason::Signal(_) | tick::SupervisorStopReason::Sync(_) => {
            ShutdownRegime::Standard
        }
    }
}

async fn pause_before_final_parent_check() {
    let Ok(marker) = std::env::var("SOLSTONE_SUPERVISOR_HOSTED_PAUSE_BEFORE_FINAL_PARENT_CHECK")
    else {
        return;
    };
    if std::env::var("SOLSTONE_SUPERVISOR_APP_FIXTURE").as_deref() != Ok("1") {
        return;
    }
    let marker = PathBuf::from(marker);
    if std::fs::write(&marker, b"paused\n").is_err() {
        return;
    }
    let go = PathBuf::from(format!("{}.go", marker.display()));
    while !go.exists() {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

async fn abort_published_setup(
    lifecycle: &SupervisorLifecycle,
    queue: &TaskQueue,
    connection: &mut CallosumSocketConnection,
    server: &Arc<CallosumSocketServer>,
    error: impl std::fmt::Display,
) -> RuntimeBootError {
    abort_published_setup_with_error(
        lifecycle,
        queue,
        connection,
        server,
        RuntimeBootError::Startup(error.to_string()),
    )
    .await
}

async fn abort_published_setup_with_error(
    lifecycle: &SupervisorLifecycle,
    queue: &TaskQueue,
    connection: &mut CallosumSocketConnection,
    server: &Arc<CallosumSocketServer>,
    startup: RuntimeBootError,
) -> RuntimeBootError {
    let queue_report = queue.shutdown();
    connection.stop().await;
    server.stop().await;
    let mut cleanup_failures = Vec::new();
    if queue_report.active_count != 0 || queue_report.forced {
        cleanup_failures.push(format!(
            "pre-ready queue shutdown observed {} active tasks (forced={})",
            queue_report.active_count, queue_report.forced
        ));
    }
    if cleanup_failures.is_empty() {
        if let Err(error) = lifecycle.abort_before_ready() {
            cleanup_failures.push(format!("lifecycle cleanup failed: {error}"));
        }
    } else {
        cleanup_failures.push(
            "lifecycle heartbeat and identity retained because runtime cleanup was not established"
                .to_owned(),
        );
    }
    cleanup_result(startup, cleanup_failures)
}

async fn teardown_pre_ready_state(state: &mut SupervisorState) -> Result<(), String> {
    let mut failures = Vec::new();
    let queue_report = state.queue.shutdown();
    if queue_report.active_count != 0 || queue_report.forced {
        failures.push(format!(
            "queue shutdown observed {} active tasks (forced={})",
            queue_report.active_count, queue_report.forced
        ));
    }
    for app in state.app_processes.iter_mut().rev() {
        if let Some(process) = app.process.as_mut() {
            if let Err(error) =
                process.terminate_exact(solstone_core_system::process::SERVICE_SHUTDOWN_TIMEOUT)
            {
                failures.push(format!(
                    "{} exact-process termination failed: {error}",
                    app.service.as_str()
                ));
            }
            process.cleanup();
        }
        if let Err(error) = withhold_app_direct_door(app, &state.journal) {
            failures.push(format!(
                "{} direct-door cleanup failed: {error}",
                app.service.as_str()
            ));
        }
    }
    state.connection.stop().await;
    state.server.stop().await;
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

async fn abort_pre_ready_state(
    state: &mut SupervisorState,
    lifecycle: &SupervisorLifecycle,
    startup: RuntimeBootError,
) -> RuntimeBootError {
    let mut cleanup_failures = Vec::new();
    match teardown_pre_ready_state(state).await {
        Ok(()) => {
            if let Err(error) = lifecycle.abort_before_ready() {
                cleanup_failures.push(format!("lifecycle cleanup failed: {error}"));
            }
        }
        Err(error) => {
            cleanup_failures.push(format!("runtime cleanup failed: {error}"));
            cleanup_failures.push(
                "lifecycle heartbeat and identity retained because process cleanup was not established"
                    .to_owned(),
            );
        }
    }
    cleanup_result(startup, cleanup_failures)
}

fn cleanup_result(startup: RuntimeBootError, cleanup_failures: Vec<String>) -> RuntimeBootError {
    if cleanup_failures.is_empty() {
        startup
    } else {
        RuntimeBootError::Startup(format!(
            "{startup}; pre-ready cleanup failed: {}",
            cleanup_failures.join("; ")
        ))
    }
}

fn classify_pre_ready_sync_error(outcome: SyncTickOutcome) -> RuntimeBootError {
    match outcome {
        SyncTickOutcome::Healthy => unreachable!("healthy pre-ready heartbeat renewal continues"),
        SyncTickOutcome::Conflict(_) => RuntimeBootError::AdmissionWaitTerminal,
        SyncTickOutcome::CompleteScanFailure(failure) => RuntimeBootError::SyncScan(failure),
        outcome => {
            RuntimeBootError::Startup(format!("pre-ready heartbeat renewal failed: {outcome:?}"))
        }
    }
}

fn abort_pre_ready(
    lifecycle: &SupervisorLifecycle,
    error: impl std::fmt::Display,
) -> RuntimeBootError {
    let error = error.to_string();
    match lifecycle.abort_before_ready() {
        Ok(()) => RuntimeBootError::Startup(error),
        Err(cleanup) => RuntimeBootError::Startup(format!(
            "{error}; pre-ready lifecycle cleanup failed: {cleanup}"
        )),
    }
}

async fn wait_for_callosum_connection(
    connection: &mut CallosumSocketConnection,
) -> Result<(), String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos())
        .to_string();
    tokio::time::timeout(CALLOSUM_CONNECTION_READY_WINDOW, async {
        loop {
            let _ = connection.emit(
                "__solstone_internal",
                "connection_ready",
                serde_json::Map::from_iter([(
                    "nonce".to_owned(),
                    serde_json::Value::String(nonce.clone()),
                )]),
            );
            tokio::select! {
                message = connection.next_message() => {
                    let Some(message) = message else {
                        return Err("supervisor Callosum connection stopped before becoming ready".to_owned());
                    };
                    if message.tract == "__solstone_internal"
                        && message.event == "connection_ready"
                        && message.extra.get("nonce").and_then(serde_json::Value::as_str) == Some(nonce.as_str())
                    {
                        return Ok(());
                    }
                }
                _ = tokio::time::sleep(CALLOSUM_CONNECTION_READY_INTERVAL) => {}
            }
        }
    })
    .await
    .map_err(|_| "supervisor Callosum connection did not become ready".to_owned())??;
    Ok(())
}

/// Give a finished journal's owner their person, as a profile save would:
/// adopt the one admissible person named as the owner, or create one from the
/// configured name when nothing matches. An ambiguous or blocked match is left
/// for the owner. A journal still in setup, or one a restore holds, is left
/// alone: finishing setup makes the owner's person.
#[cfg(test)]
fn ensure_owner_principal(journal: &Path) -> Result<Option<String>, String> {
    owner_check(journal, &AtomicBool::new(false))
}

struct OwnerCheck {
    cancel: Arc<AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl OwnerCheck {
    fn finished(&self) -> bool {
        self.worker
            .as_ref()
            .is_none_or(std::thread::JoinHandle::is_finished)
    }

    fn start(root: Arc<solstone_core_journal_io::JournalRoot>) -> std::io::Result<Self> {
        let cancel = Arc::new(AtomicBool::new(false));
        let stopped = cancel.clone();
        let worker = std::thread::Builder::new()
            .name("journal-owner".into())
            .spawn(move || {
                let Ok(_guard) =
                    solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(
                        root.clone(),
                    )
                else {
                    return;
                };
                match owner_check(root.canonical_path(), &stopped) {
                    Ok(Some(id)) => log::info!("supervisor: marked {id} as the journal's owner"),
                    Ok(None) => {}
                    Err(error) => log::warn!("supervisor: owner adoption skipped: {error}"),
                }
            })?;
        Ok(Self {
            cancel,
            worker: Some(worker),
        })
    }
}
impl Drop for OwnerCheck {
    fn drop(&mut self) {
        self.cancel
            .store(true, std::sync::atomic::Ordering::Release);
        super::shutdown::finish_workers_until(Instant::now() + Duration::from_millis(500), || {
            self.finished()
        });
    }
}

#[derive(Default)]
pub(crate) struct ReviewWorker {
    worker: Option<std::thread::JoinHandle<()>>,
    pending: bool,
}
impl ReviewWorker {
    pub(super) fn finished(&self) -> bool {
        self.worker
            .as_ref()
            .is_none_or(std::thread::JoinHandle::is_finished)
    }
    pub(super) fn refresh(&mut self) {
        self.pending = true;
    }
    pub(super) fn tick(&mut self, journal: &Path) {
        if self.pending && self.finished() {
            self.start(journal, false);
        }
    }
    fn start(&mut self, journal: &Path, startup: bool) {
        self.pending = false;
        let journal = journal.to_owned();
        match std::thread::Builder::new()
            .name("journal-name-review".into())
            .spawn(move || {
                let Ok(_guard) =
                    solstone_core_journal_io::whole_journal_restore::begin_target_use(&journal)
                else {
                    return;
                };
                if startup {
                    if let Err(err) = solstone_core_entity::sweep_entity_review_policy(&journal) {
                        log::error!("failed to sweep entity review policy: {err}");
                    }
                    match solstone_core_talent_runtime::owner_actors::resolve_owner_actors(&journal)
                    {
                        Ok(0) => {}
                        Ok(filled) => log::info!("supervisor: linked {filled} references to you"),
                        Err(err) => log::warn!("supervisor: references to you not linked: {err}"),
                    }
                } else if let Err(error) =
                    solstone_core_entity::refresh_entity_review_policy(&journal)
                {
                    log::warn!("supervisor: questions about names not looked at again: {error}");
                }
            }) {
            Ok(job) => self.worker = Some(job),
            Err(error) => log::warn!("could not start name review: {error}"),
        }
    }
}

fn owner_check(journal: &Path, cancel: &AtomicBool) -> Result<Option<String>, String> {
    let setup_finished = solstone_core_journal_config::read_journal_config(journal)
        .map_err(|error| error.to_string())?
        .config
        .as_ref()
        .and_then(|config| config.get("setup"))
        .and_then(serde_json::Value::as_object)
        .and_then(|setup| setup.get("completed_at"))
        .and_then(serde_json::Value::as_f64)
        .is_some_and(|completed_at| completed_at > 0.0);
    if !setup_finished
        || solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(journal)
    {
        return Ok(None);
    }
    let deadline = Instant::now() + solstone_core_journal_io::LockOptions::default().timeout;
    let _trust = loop {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            return Ok(None);
        }
        match solstone_core_entity::try_hold_entity_trust_lock(journal, Duration::from_millis(50)) {
            Ok(lock) => break lock,
            Err(solstone_core_entity::TrustLockError::Busy) if Instant::now() < deadline => {
                continue;
            }
            Err(error) => return Err(error.to_string()),
        }
    };
    if cancel.load(std::sync::atomic::Ordering::Acquire) {
        return Ok(None);
    }
    solstone_core_entity::ensure_configured_principal(journal)
}

#[cfg(test)]
mod tests {
    use super::{
        AppExit, ManagedAppProcess, RuntimeBootError, app_service_enablement, apply_app_exit_at,
        apply_app_started_at, backoff_path, cleanup_result, ensure_owner_principal,
        production_argv, reconcile_non_exit_app_poll, remove_backoff_record,
        selected_direct_door_port, shutdown_regime_for, withhold_app_direct_door,
        write_backoff_record,
    };
    #[cfg(unix)]
    use super::{
        JournalBinaryPreflightError, ParentLossCoordinatorSession,
        parent_loss_coordinator_launch_request, resolve_journal_binary_from,
        validate_journal_binary,
    };
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    use super::{
        ParentLossCoordinatorBootstrapFailure, ParentLossCoordinatorBootstrapTestFault,
        bootstrap_parent_loss_coordinator, parent_loss_coordinator_bootstrap_test_spawned,
        read_coordinator_refusal, set_parent_loss_coordinator_bootstrap_test_fault,
    };
    use solstone_core_system::lifecycle::HostedServiceKind;
    use solstone_core_system::process::{
        EXIT_TEMPFAIL, HEALTHY_UPTIME_THRESHOLD, STRUGGLING_THRESHOLD, TEMPFAIL_DELAY,
    };
    #[cfg(unix)]
    use std::path::{Path, PathBuf};
    #[cfg(any(unix, feature = "full-tests"))]
    use std::sync::atomic::AtomicBool;
    #[cfg(unix)]
    use std::time::Duration;

    #[test]
    fn desktop_schedule_reconciliation_removes_retired_imports_by_command() {
        use serde_json::{Value, json};
        use std::fs;

        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("schedules.json");
        let mut before = json!({
            "daily_time": "04:15",
            "owner:source:audio": {"cmd": ["journal", "importer", "--sync", "audio", "--save"], "every": "daily"},
            "custom-preview": {"cmd": ["solstone", "journal", "-v", "importer", "--sync=audio", "--path=/my/source"], "every": "hourly", "enabled": false},
            "native": {"cmd": ["/some/installation/solstone-core-journal", "importer", "--path", "/my/source", "--sync", "audio"], "every": "weekly"},
            "windows-native": {"cmd": ["C:\\Apps\\Solstone.exe", "journal", "importer", "--sync=audio"], "every": "daily"},
            "windows-alias": {"cmd": ["JOURNAL.EXE", "importer", "--sync=audio"], "every": "daily"},
            "core": {"cmd": ["solstone-core", "importer", "--sync=audio"], "every": "daily"},
            "old": {"cmd": ["sol", "import", "--sync=audio"], "every": "daily"},
            "sync:audio": {"cmd": ["journal", "importer", "--sync=audio", "--save"], "every": "hourly"},
            "last-wins": {"cmd": ["journal", "importer", "--sync=audio", "--sync=plaud", "--save"], "every": "hourly", "extra": true},
            "oura": {"cmd": ["journal", "importer", "--sync=oura", "--save"], "every": "daily", "enabled": false},
            "file": {"cmd": ["journal", "importer", "--setting", "--sync=audio", "memo.ogg"], "every": "daily"},
            "archive": {"cmd": ["journal", "importer", "--sync=audio", "--audio-archive", "archive.json"], "every": "daily"},
            "other-tool": {"cmd": ["/opt/tools/journal", "importer", "--sync=audio"], "every": "daily"}
        });
        fs::write(&path, before.to_string()).unwrap();

        super::reconcile_schedules(&path, 0);
        let bytes = fs::read(&path).unwrap();
        let saved: Value = serde_json::from_slice(&bytes).unwrap();
        for name in [
            "owner:source:audio",
            "sync:audio",
            "custom-preview",
            "native",
            "windows-native",
            "windows-alias",
            "core",
            "old",
        ] {
            assert!(saved.get(name).is_none(), "retired entry survived: {name}");
            before.as_object_mut().unwrap().remove(name);
        }
        for (name, entry) in before.as_object().unwrap() {
            assert_eq!(&saved[name], entry, "{name}");
        }
        super::reconcile_schedules(&path, 0);
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[tokio::test]
    async fn due_audio_sync_stays_out_of_the_queue_even_if_it_is_on_disk() {
        use super::{
            DefaultCapResolver, ScheduleEngine, ScheduleNow, SupervisorScheduleSink,
            SystemProcessStateProbe, TaskQueue, TaskQueueOptions,
        };
        use serde_json::json;
        use solstone_core_callosum::CallosumSocketServer;
        use std::{fs, sync::Arc};

        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("schedules.json");
        let state = root.path().join("scheduler.json");
        let start: jiff::Timestamp = "2026-08-01T09:01:00Z".parse().unwrap();
        let now = |time| ScheduleNow::in_zone(time, jiff::tz::TimeZone::UTC);
        let (mut scheduler, _) = ScheduleEngine::init(&config, &state, now(start)).unwrap();
        let queue = TaskQueue::new(TaskQueueOptions {
            journal_root: root.path().to_owned(),
            cap_resolver: Arc::new(DefaultCapResolver::new(std::time::Duration::from_secs(30))),
            process_state_probe: Arc::new(SystemProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: false,
            before_deadline_commit: None,
            child_environment: Default::default(),
            task_binary: None,
        });
        let server = Arc::new(
            CallosumSocketServer::bind(root.path().join("bus.sock"))
                .await
                .unwrap(),
        );
        let imports = super::super::imports::Imports::default();
        let sink = SupervisorScheduleSink {
            imports: &imports,
            journal: root.path(),
            queue,
            server,
        };
        fs::write(
            &config,
            json!({
                "retired": {"cmd":["journal","importer","--sync=audio","--save"],"every":"1m"},
                "plaud": {"cmd":["journal","importer","--sync","plaud","--save"],"every":"1m"}
            })
            .to_string(),
        )
        .unwrap();
        let report = scheduler
            .check(now(start + jiff::SignedDuration::from_mins(1)), &sink)
            .unwrap();
        assert!(report.submitted.is_empty());
        assert!(imports.active("plaud"));
        assert!(!imports.active("retired"));
        sink.server.stop().await;
    }

    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    use solstone_core_system::lifecycle::ParentLossLedger;
    #[cfg(unix)]
    use solstone_core_system::lifecycle::{
        CoordinatorBootstrap, DeclaredParent, ParentLossCoordinator, ParentLossTerminalDisposition,
    };
    use solstone_core_system::lifecycle::{ParentLossReason, ShutdownRegime, SyncTickOutcome};
    #[cfg(unix)]
    #[cfg(all(test, feature = "full-tests"))]
    use solstone_core_system::process::{
        InstanceVerdict, ProcessInstanceSource, SystemProcessInstanceSource,
    };

    use super::super::tick::{SupervisorSignal, SupervisorStopReason};

    fn owner_journal(config: serde_json::Value) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            serde_json::to_vec(&config).unwrap(),
        )
        .unwrap();
        journal
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn stopping_owner_check_does_not_wait_for_a_profile_edit() {
        let journal = owner_journal(
            serde_json::json!({"setup":{"completed_at":1767225600},"identity":{"name":"Jordan Rivera"}}),
        );
        let lock = solstone_core_entity::hold_entity_trust_lock(journal.path()).unwrap();
        let root = journal.path().to_owned();
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let stopped = cancel.clone();
        let (done, finished) = std::sync::mpsc::channel();
        let worker =
            std::thread::spawn(move || done.send(super::owner_check(&root, &stopped)).unwrap());
        assert!(
            finished
                .recv_timeout(std::time::Duration::from_millis(150))
                .is_err()
        );
        cancel.store(true, std::sync::atomic::Ordering::Release);
        let result = finished.recv_timeout(std::time::Duration::from_secs(1));
        drop(lock);
        worker.join().unwrap();
        assert_eq!(result.unwrap().unwrap(), None);
        assert!(!solstone_core_entity::has_journal_principal(journal.path()).unwrap());
    }

    #[test]
    fn startup_gives_a_finished_journals_named_owner_their_person() {
        let journal = owner_journal(serde_json::json!({
            "setup": {"completed_at": 1767225600},
            "identity": {"name": "Jordan Rivera"},
        }));
        let id = ensure_owner_principal(journal.path()).unwrap().unwrap();
        let principal = solstone_core_entity::read_journal_principal(journal.path())
            .unwrap()
            .unwrap();
        assert_eq!(principal["id"], id);
        assert_eq!(principal["name"], "Jordan Rivera");
        // The next start finds the owner already there.
        assert_eq!(ensure_owner_principal(journal.path()).unwrap(), None);
    }

    #[test]
    fn startup_leaves_a_journal_still_in_setup_to_finish_setup() {
        let journal = owner_journal(serde_json::json!({
            "identity": {"name": "Jordan Rivera"},
        }));
        assert_eq!(ensure_owner_principal(journal.path()).unwrap(), None);
        assert!(!journal.path().join("entities").exists());
    }

    #[test]
    #[cfg(unix)]
    fn resolves_journal_binary_from_executable_directory() {
        assert_eq!(
            resolve_journal_binary_from(Path::new("/foo/bar")),
            PathBuf::from("/foo/bar/solstone-core-journal")
        );
    }

    #[test]
    #[cfg(windows)]
    fn resolves_packaged_windows_journal_entry_point() {
        let directory = std::path::Path::new(r"C:\Program Files\solstone\bin");
        let journal = super::resolve_journal_binary_from(directory);
        assert_eq!(journal, directory.join("solstone.exe"));
        assert_ne!(journal, directory.join("solstone-core.exe"));
        assert_ne!(journal, directory.join("solstone-core-journal.exe"));
    }

    #[test]
    #[cfg(unix)]
    fn parent_loss_coordinator_has_an_independent_process_group() {
        let supervisor = DeclaredParent::capture_current()
            .expect("live supervisor identity")
            .instance();
        let request = parent_loss_coordinator_launch_request(
            Path::new("/tmp/parent-loss-coordinator-process-group"),
            supervisor,
            &[],
            "solstone-v2-test-test.check",
        )
        .expect("coordinator launch request");

        assert!(request.process_group);
        assert!(
            request
                .arguments
                .windows(2)
                .any(|pair| pair[0] == "--supervisor-heartbeat"
                    && pair[1] == "solstone-v2-test-test.check"),
            "the coordinator receives the exact supervisor heartbeat it may later claim"
        );
    }

    #[test]
    #[cfg(unix)]
    fn supervisor_wait_observes_live_coordinator_retirement_acknowledgement() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        let supervisor = DeclaredParent::capture_current()
            .expect("live direct parent")
            .instance();
        let capability = b"supervisor-retirement-ack-test-capability".to_vec();
        let (coordinator, _) = ParentLossCoordinator::bootstrap(CoordinatorBootstrap {
            journal: journal.path().to_path_buf(),
            supervisor,
            enabled: Vec::new(),
            supervisor_heartbeat_filename: "solstone-v2-test-test.check".to_owned(),
            capability: capability.clone(),
        })
        .expect("coordinator bootstrap");
        let session = ParentLossCoordinatorSession {
            generation: coordinator.generation(),
            supervisor,
            capability,
            journal: journal.path().to_path_buf(),
            retirement_requested: AtomicBool::new(false),
        };

        session
            .write_retire_expected(journal.path())
            .expect("authenticated retirement request");
        let coordinator = std::thread::spawn(move || coordinator.run());

        assert!(
            session
                .wait_for_retire_expected_ack(journal.path(), Duration::from_secs(2))
                .expect("read coordinator acknowledgement")
        );
        assert_eq!(
            coordinator
                .join()
                .expect("coordinator thread")
                .expect("coordinator retirement"),
            ParentLossTerminalDisposition::RetiredExpected
        );
    }

    #[test]
    #[cfg(unix)]
    fn dropping_pre_ready_session_retires_coordinator_while_supervisor_stays_live() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        let supervisor = DeclaredParent::capture_current()
            .expect("live direct parent")
            .instance();
        let capability = b"pre-ready-session-drop-capability".to_vec();
        let (coordinator, _) = ParentLossCoordinator::bootstrap(CoordinatorBootstrap {
            journal: journal.path().to_path_buf(),
            supervisor,
            enabled: Vec::new(),
            supervisor_heartbeat_filename: "solstone-v2-test-test.check".to_owned(),
            capability: capability.clone(),
        })
        .expect("coordinator bootstrap");
        let session = ParentLossCoordinatorSession {
            generation: coordinator.generation(),
            supervisor,
            capability,
            journal: journal.path().to_path_buf(),
            retirement_requested: AtomicBool::new(false),
        };
        let coordinator = std::thread::spawn(move || coordinator.run());

        drop(session);

        assert_eq!(
            coordinator
                .join()
                .expect("coordinator thread")
                .expect("coordinator retirement"),
            ParentLossTerminalDisposition::RetiredExpected
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn bootstrap_faults_refuse_before_service_side_effects_and_reap_spawned_coordinator() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .expect("test runtime");
        runtime.block_on(async {
            for (fault, expected) in [
                (
                    ParentLossCoordinatorBootstrapTestFault::Launch,
                    ParentLossCoordinatorBootstrapFailure::Launch,
                ),
                (
                    ParentLossCoordinatorBootstrapTestFault::IdentityEstablishment,
                    ParentLossCoordinatorBootstrapFailure::IdentityEstablishment,
                ),
                (
                    ParentLossCoordinatorBootstrapTestFault::InitialAdmissionHandshake,
                    ParentLossCoordinatorBootstrapFailure::InitialAdmissionHandshake,
                ),
                // A child that exits is a stop, not a missed deadline.
                (
                    ParentLossCoordinatorBootstrapTestFault::CoordinatorStoppedBeforeReady,
                    ParentLossCoordinatorBootstrapFailure::CoordinatorStoppedBeforeReady,
                ),
            ] {
                let journal = tempfile::TempDir::new().expect("temporary journal");
                let supervisor = DeclaredParent::capture_current()
                    .expect("live supervisor identity")
                    .instance();
                set_parent_loss_coordinator_bootstrap_test_fault(Some(fault));
                let outcome = bootstrap_parent_loss_coordinator(
                    journal.path(),
                    supervisor,
                    vec![solstone_core_system::lifecycle::HostedServiceKind::Sense],
                    "solstone-v2-test-test.check".to_owned(),
                )
                .await;
                let spawned = parent_loss_coordinator_bootstrap_test_spawned();
                set_parent_loss_coordinator_bootstrap_test_fault(None);

                let reason = match outcome {
                    Err(reason) => reason,
                    Ok(_) => panic!("injected bootstrap failure unexpectedly admitted"),
                };
                assert_eq!(reason, expected);
                assert!(matches!(
                    RuntimeBootError::BootstrapRecoveryRequired(reason),
                    RuntimeBootError::BootstrapRecoveryRequired(recovery) if recovery == expected
                ));
                assert!(
                    ParentLossLedger::open(journal.path())
                        .expect("fresh parent-loss ledger")
                        .active_generation()
                        .expect("read active generation")
                        .is_none(),
                    "bootstrap failure must precede admission and all coordinator state"
                );
                assert!(!journal.path().join("health/direct-door.json").exists());
                assert!(!journal.path().join("health/callosum.sock").exists());
                assert!(!journal.path().join("health/supervisor.ready").exists());
                assert!(
                    !journal
                        .path()
                        .join("health/parent-loss/bootstrap-ready.json")
                        .exists()
                );
                if let Some(identity) = spawned {
                    assert!(matches!(
                        SystemProcessInstanceSource.observe(&identity),
                        InstanceVerdict::NotSameOrExited
                    ));
                } else {
                    assert_eq!(fault, ParentLossCoordinatorBootstrapTestFault::Launch);
                }
            }
        });
    }

    /// The refusal reason is read without waiting for EOF: a descendant that
    /// inherited the write end must not stall the start, and a child that
    /// wrote nothing yields no reason rather than an empty one.
    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn a_stopped_coordinator_refusal_is_read_without_waiting_for_eof() {
        use std::process::{Command, Stdio};
        use std::time::Instant;

        for (script, expected) in [
            (
                "echo 'bootstrap failed: contended'; exit 75",
                Some("bootstrap failed: contended"),
            ),
            (
                "echo 'held open'; (exec sleep 2 &); exit 75",
                Some("held open"),
            ),
            ("exit 75", None),
        ] {
            let mut child = Command::new("/bin/sh")
                .args(["-c", script])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("spawn fixture");
            let channel = child.stdout.take().expect("piped stdout");
            assert_eq!(child.wait().expect("wait fixture").code(), Some(75));
            let started = Instant::now();
            assert_eq!(
                read_coordinator_refusal(channel).as_deref(),
                expected,
                "{script}"
            );
            assert!(
                started.elapsed() < Duration::from_secs(1),
                "the read waited on a held write end: {script}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn sibling_preflight_requires_the_co_located_binary_to_be_executable() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::TempDir::new().expect("temporary executable directory");
        let sibling = resolve_journal_binary_from(directory.path());
        assert!(matches!(
            validate_journal_binary(sibling.clone()),
            Err(JournalBinaryPreflightError::MissingOrNotExecutable { path }) if path == sibling
        ));

        std::fs::write(&sibling, b"fixture").expect("non-executable sibling");
        std::fs::set_permissions(&sibling, std::fs::Permissions::from_mode(0o600))
            .expect("non-executable mode");
        assert!(matches!(
            validate_journal_binary(sibling.clone()),
            Err(JournalBinaryPreflightError::MissingOrNotExecutable { path }) if path == sibling
        ));

        std::fs::set_permissions(&sibling, std::fs::Permissions::from_mode(0o700))
            .expect("executable mode");
        assert_eq!(validate_journal_binary(sibling.clone()).unwrap(), sibling);
    }

    #[test]
    fn restart_without_direct_port_retains_the_persisted_port() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        std::fs::create_dir_all(journal.path().join("config")).expect("config directory");
        std::fs::write(
            journal.path().join("config/journal.json"),
            r#"{"pairing":{"direct_port":9000}}"#,
        )
        .expect("config write");
        assert_eq!(
            selected_direct_door_port(journal.path(), None).unwrap(),
            9000
        );
        assert_eq!(
            selected_direct_door_port(journal.path(), Some(9001)).unwrap(),
            9001
        );
    }

    #[test]
    fn parent_loss_bounded_regime_is_selected_only_for_parent_lost_stop_reasons() {
        assert_eq!(
            shutdown_regime_for(&SupervisorStopReason::ParentLost(
                ParentLossReason::ExitedOrReused,
            )),
            ShutdownRegime::ParentLossBounded
        );
        // A session end is a deadline set outside this process, like parent
        // loss: the standard fifteen-second budget does not fit inside what
        // Windows grants, and the lifecycle markers are what an owner sees at
        // the next logon if it does not finish.
        assert_eq!(
            shutdown_regime_for(&SupervisorStopReason::HostSessionEnd),
            ShutdownRegime::ParentLossBounded
        );
        assert_eq!(
            shutdown_regime_for(&SupervisorStopReason::Signal(SupervisorSignal::SigTerm)),
            ShutdownRegime::Standard
        );
        assert_eq!(
            shutdown_regime_for(&SupervisorStopReason::Sync(SyncTickOutcome::Healthy)),
            ShutdownRegime::Standard
        );
    }

    #[test]
    fn hosted_service_order_enablement_and_argv_match_canonical_list() {
        assert_eq!(
            crate::supervisor::HOSTED_APP_SERVICE_COUNT,
            HostedServiceKind::ALL.len()
        );
        let binary = std::path::Path::new("journal-bin");
        let expected_argv: [(HostedServiceKind, &[&str]); 6] = [
            (HostedServiceKind::Convey, &["convey", "--port", "5015"]),
            (HostedServiceKind::Sense, &["sense"]),
            (HostedServiceKind::Cortex, &["cortex"]),
            (HostedServiceKind::Spl, &["spl", "-v"]),
            (HostedServiceKind::Mcp, &["mcp", "service"]),
            (HostedServiceKind::McpLocalDoor, &["mcp", "local-door"]),
        ];
        for (service, tail) in expected_argv {
            let argv = production_argv(service, binary, 5015);
            assert_eq!(argv[0], "journal-bin");
            if cfg!(windows) {
                assert_eq!(argv[1], "journal");
                assert_eq!(&argv[2..], tail);
            } else {
                assert_eq!(&argv[1..], tail);
            }
        }

        let options = solstone_core_cli::SupervisorOptions {
            port: 5015,
            direct_port: None,
            journal_override: None,
            hosted_parent: false,
            no_convey: true,
            no_cortex: true,
            no_spl: true,
            no_schedule: false,
            no_daily: false,
        };
        let mut expected = vec![
            (HostedServiceKind::Convey, false),
            (HostedServiceKind::Sense, true),
            (HostedServiceKind::Cortex, false),
            (HostedServiceKind::Spl, false),
        ];
        if cfg!(feature = "journal-mcp-endpoint") {
            expected.push((HostedServiceKind::Mcp, true));
            expected.push((HostedServiceKind::McpLocalDoor, true));
        }
        assert_eq!(app_service_enablement(&options), expected);
    }

    #[test]
    fn spl_is_launched_verbose_through_the_journal_dispatcher() {
        use std::ffi::OsString;

        let argv = production_argv(
            HostedServiceKind::Spl,
            std::path::Path::new("journal"),
            5015,
        );
        let args = argv[if cfg!(windows) { 2 } else { 1 }..]
            .iter()
            .map(OsString::from)
            .collect::<Vec<_>>();
        assert_eq!(
            solstone_core_journal_cli::evaluate_args(&args),
            solstone_core_journal_cli::JournalCommand::Known {
                token: "spl",
                rest: vec![OsString::from("-v")],
                verbose: false,
            }
        );
    }

    fn enter_sense_backoff(
        journal: &std::path::Path,
        origin: std::time::Instant,
        exit_code: i32,
    ) -> (ManagedAppProcess, std::time::Instant) {
        let mut app = ManagedAppProcess::new(
            HostedServiceKind::Sense,
            true,
            journal,
            None,
            None,
            5015,
            false,
        );
        let mut now = origin;
        for _ in 0..STRUGGLING_THRESHOLD {
            apply_app_started_at(&mut app, journal, now);
            now += std::time::Duration::from_secs(2);
            apply_app_exit_at(&mut app, journal, AppExit::Process { code: exit_code }, now);
        }
        assert!(app.backoff.is_some());
        assert!(backoff_path(journal, app.service).is_file());
        (app, now)
    }

    #[test]
    fn live_recovery_clears_backoff_only_at_healthy_threshold() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        std::fs::create_dir_all(journal.path().join("health")).expect("health directory");
        let path = backoff_path(journal.path(), HostedServiceKind::Sense);
        let origin = std::time::Instant::now();

        // Fresh startup clears leftover backoff file when in-memory backoff is None.
        std::fs::write(&path, br#"{"leftover":true}"#).expect("seed leftover");
        let mut fresh = ManagedAppProcess::new(
            HostedServiceKind::Sense,
            true,
            journal.path(),
            None,
            None,
            5015,
            false,
        );
        apply_app_started_at(&mut fresh, journal.path(), origin);
        assert!(!path.exists());

        let (mut app, after_failures) = enter_sense_backoff(journal.path(), origin, 1);
        let started = after_failures + std::time::Duration::from_secs(1);
        apply_app_started_at(&mut app, journal.path(), started);
        assert!(app.backoff.is_some() && app.crashed_candidate().is_some() && path.is_file());

        // Below threshold, poll Err, missing start_time, and out-of-band file deletion keep backoff.
        let below = started + HEALTHY_UPTIME_THRESHOLD - std::time::Duration::from_secs(1);
        let at_threshold = started + HEALTHY_UPTIME_THRESHOLD;
        assert!(!reconcile_non_exit_app_poll(
            &mut app,
            journal.path(),
            &Ok(None),
            below
        ));
        let poll_err: std::io::Result<Option<i32>> = Err(std::io::Error::other("poll failed"));
        assert!(!reconcile_non_exit_app_poll(
            &mut app,
            journal.path(),
            &poll_err,
            at_threshold
        ));
        app.started_at = None;
        assert!(!reconcile_non_exit_app_poll(
            &mut app,
            journal.path(),
            &Ok(None),
            at_threshold
        ));
        app.started_at = Some(started);
        std::fs::remove_file(&path).expect("out-of-band delete");
        assert!(!reconcile_non_exit_app_poll(
            &mut app,
            journal.path(),
            &Ok(None),
            below
        ));
        assert!(app.backoff.is_some());

        // Rewrite file and confirm live recovery clears memory, candidate, and file idempotently.
        write_backoff_record(journal.path(), &app);
        assert!(reconcile_non_exit_app_poll(
            &mut app,
            journal.path(),
            &Ok(None),
            at_threshold
        ));
        assert!(app.backoff.is_none() && app.crashed_candidate().is_none() && !path.exists());
        assert!(!reconcile_non_exit_app_poll(
            &mut app,
            journal.path(),
            &Ok(None),
            at_threshold + std::time::Duration::from_secs(1),
        ));

        // Non-NotFound removal error surfaces from remove_backoff_record while memory still clears.
        let (mut blocked, blocked_end) = enter_sense_backoff(journal.path(), origin, 1);
        let blocked_started = blocked_end + std::time::Duration::from_secs(1);
        apply_app_started_at(&mut blocked, journal.path(), blocked_started);
        std::fs::remove_file(&path).expect("replace backoff file with directory");
        std::fs::create_dir(&path).expect("blocking directory");
        std::fs::write(path.join("sentinel"), b"x").expect("non-empty dir");
        assert_ne!(
            remove_backoff_record(journal.path(), blocked.service)
                .expect_err("directory removal must fail")
                .kind(),
            std::io::ErrorKind::NotFound
        );
        assert!(reconcile_non_exit_app_poll(
            &mut blocked,
            journal.path(),
            &Ok(None),
            blocked_started + HEALTHY_UPTIME_THRESHOLD,
        ));
        assert!(blocked.backoff.is_none());
    }

    #[test]
    fn relapse_before_and_after_live_recovery_preserves_restart_and_tempfail_policy() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        std::fs::create_dir_all(journal.path().join("health")).expect("health directory");
        let origin = std::time::Instant::now();

        // Relapse before threshold increments restart_attempts in memory and on disk.
        let (mut app, mut now) = enter_sense_backoff(journal.path(), origin, 1);
        now += std::time::Duration::from_secs(1);
        apply_app_started_at(&mut app, journal.path(), now);
        now += HEALTHY_UPTIME_THRESHOLD - std::time::Duration::from_secs(1);
        apply_app_exit_at(&mut app, journal.path(), AppExit::Process { code: 1 }, now);
        assert_eq!(
            app.backoff.as_ref().map(|state| state.restart_attempts),
            Some((STRUGGLING_THRESHOLD + 1) as u32)
        );
        let saved: serde_json::Value = serde_json::from_slice(
            &std::fs::read(backoff_path(journal.path(), app.service)).expect("saved backoff"),
        )
        .expect("backoff json");
        assert_eq!(saved["restart_attempts"], (STRUGGLING_THRESHOLD + 1) as u64);

        // Live recovery, then healthy exit >= 60s, then short relapse resets counters cleanly.
        now += std::time::Duration::from_secs(1);
        apply_app_started_at(&mut app, journal.path(), now);
        now += HEALTHY_UPTIME_THRESHOLD;
        assert!(reconcile_non_exit_app_poll(
            &mut app,
            journal.path(),
            &Ok(None),
            now
        ));
        now += std::time::Duration::from_secs(10);
        assert_eq!(
            app.record_exit_at(AppExit::Process { code: 1 }, now),
            std::time::Duration::ZERO
        );
        assert_eq!(
            (
                app.restart_policy.unsuccessful_starts(),
                app.restart_policy.attempts()
            ),
            (0, 1)
        );
        apply_app_started_at(&mut app, journal.path(), now);
        now += std::time::Duration::from_secs(2);
        assert_eq!(
            app.record_exit_at(AppExit::Process { code: 1 }, now),
            std::time::Duration::from_secs(1)
        );
        assert_eq!(app.restart_policy.unsuccessful_starts(), 1);
        assert!(app.backoff.is_none());

        // EXIT_TEMPFAIL keeps flat 15s cadence and attempts == 0 through live recovery and relapse.
        let (mut tempfail, mut t) = enter_sense_backoff(journal.path(), origin, EXIT_TEMPFAIL);
        t += std::time::Duration::from_secs(1);
        apply_app_started_at(&mut tempfail, journal.path(), t);
        t += HEALTHY_UPTIME_THRESHOLD;
        assert!(reconcile_non_exit_app_poll(
            &mut tempfail,
            journal.path(),
            &Ok(None),
            t
        ));
        t += std::time::Duration::from_secs(10);
        assert_eq!(
            tempfail.record_exit_at(
                AppExit::Process {
                    code: EXIT_TEMPFAIL
                },
                t
            ),
            TEMPFAIL_DELAY
        );
        assert_eq!(
            (
                tempfail.restart_policy.unsuccessful_starts(),
                tempfail.restart_policy.attempts()
            ),
            (0, 0)
        );
        apply_app_started_at(&mut tempfail, journal.path(), t);
        t += std::time::Duration::from_secs(2);
        assert_eq!(
            tempfail.record_exit_at(
                AppExit::Process {
                    code: EXIT_TEMPFAIL
                },
                t
            ),
            TEMPFAIL_DELAY
        );
        assert_eq!(
            (
                tempfail.restart_policy.unsuccessful_starts(),
                tempfail.restart_policy.attempts()
            ),
            (1, 0)
        );
        assert!(tempfail.backoff.is_none());
    }

    #[test]
    fn pre_ready_cleanup_failure_overrides_an_ordinary_refusal() {
        let outcome = cleanup_result(
            RuntimeBootError::ParentLostBeforeReadiness(ParentLossReason::ExitedOrReused),
            vec!["convey direct-door cleanup failed".to_owned()],
        );
        assert!(matches!(
            outcome,
            RuntimeBootError::Startup(message)
                if message.contains("pre-ready cleanup failed")
                    && message.contains("convey direct-door cleanup failed")
        ));
    }

    #[test]
    fn failed_direct_door_cleanup_retains_generation_authority() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        std::fs::create_dir_all(journal.path().join("config")).expect("config directory");
        std::fs::create_dir_all(journal.path().join("health")).expect("health directory");
        // An invalid port makes the cleanup itself fail; a stale generation does not.
        std::fs::write(
            journal.path().join("config/journal.json"),
            r#"{"pairing":{"direct_port":0}}"#,
        )
        .expect("journal config");
        let mut app = ManagedAppProcess::new(
            HostedServiceKind::Convey,
            true,
            journal.path(),
            Some("/bin/true"),
            None,
            9000,
            false,
        );
        app.direct_door_generation = Some(7);

        assert!(withhold_app_direct_door(&mut app, journal.path()).is_err());
        assert_eq!(
            app.direct_door_generation,
            Some(7),
            "a failed cleanup remains retryable instead of consuming authority"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn spawn_mock_convey(
        handler: impl FnOnce(std::net::TcpStream) + Send + 'static,
    ) -> (tempfile::TempDir, std::thread::JoinHandle<()>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("local addr").port();
        let journal = tempfile::tempdir().expect("tempdir");
        let health = journal.path().join("health");
        std::fs::create_dir_all(&health).expect("health dir");
        std::fs::write(health.join("convey.port"), format!("{port}\n")).expect("write port file");

        let handle = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept connection");
            handler(stream);
        });

        (journal, handle)
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn windows_local_follow_request_format_and_redirect_refusal() {
        use std::io::{Read, Write};
        let (journal, handle) = spawn_mock_convey(|mut stream| {
            let mut buf = [0u8; 1024];
            let n = stream.read(&mut buf).expect("read request");
            let req = String::from_utf8_lossy(&buf[..n]);
            assert!(req.starts_with("POST /app/thinking/api/local/bootstrap?model=local/qwen3.5-4b&automatic=1 HTTP/1.1\r\n"));
            assert!(req.contains(&format!(
                "Host: 127.0.0.1:{}\r\n",
                stream.local_addr().unwrap().port()
            )));
            assert!(!req.to_lowercase().contains("origin:"));
            assert!(!req.to_lowercase().contains("sec-fetch-site:"));

            stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: /init\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").expect("write response");
        });

        let err = super::launch_windows_local_installer(journal.path()).expect_err("302 must fail");
        assert!(err.contains("unexpected redirect status 302"));
        handle.join().unwrap();
    }

    #[test]
    fn windows_local_follow_chunk_framing_is_complete_and_bounded() {
        assert_eq!(
            super::decode_chunked(b"2\r\n{}\r\n0\r\n\r\n").unwrap(),
            b"{}"
        );
        for malformed in [
            &b"2\r\n{}\r\n"[..],
            &b"2\r\n{}0\r\n\r\n"[..],
            &b"2\r\n{}\r\n0\r\n"[..],
            &b"ffffffffffffffff\r\nx"[..],
        ] {
            assert!(super::decode_chunked(malformed).is_err());
        }
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn windows_local_follow_http_status_errors() {
        use std::io::{Read, Write};
        let (journal, handle) = spawn_mock_convey(|mut stream| {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").expect("write response");
        });

        let err = super::launch_windows_local_installer(journal.path()).expect_err("500 must fail");
        assert!(err.contains("http status 500"));
        handle.join().unwrap();
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn windows_local_follow_port_file_validation() {
        let journal = tempfile::tempdir().expect("tempdir");
        let health = journal.path().join("health");
        std::fs::create_dir_all(&health).expect("health dir");

        // Missing
        let err =
            super::launch_windows_local_installer(journal.path()).expect_err("missing port file");
        assert!(err.contains("convey port unavailable"));

        // Blank
        std::fs::write(health.join("convey.port"), "   \n").expect("write blank");
        let err =
            super::launch_windows_local_installer(journal.path()).expect_err("blank port file");
        assert!(err.contains("convey port empty"));

        // Non-numeric
        std::fs::write(health.join("convey.port"), "not-a-port\n").expect("write invalid");
        let err =
            super::launch_windows_local_installer(journal.path()).expect_err("invalid port file");
        assert!(err.contains("convey port invalid"));

        // Closed port
        let closed_port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
            listener.local_addr().expect("addr").port()
        };
        std::fs::write(health.join("convey.port"), format!("{closed_port}\n"))
            .expect("write closed port");
        let err = super::launch_windows_local_installer(journal.path()).expect_err("closed port");
        assert!(err.contains("connect failed"));
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn windows_local_follow_response_body_validation() {
        use std::io::{Read, Write};

        let cases: &[(&[u8], bool)] = &[
            (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 0\r\n\r\n", false),
            (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 4\r\n\r\nnope", false),
            (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 26\r\n\r\n{\"install_state\":\"failed\"}", false),
            (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 24\r\n\r\n{\"install_state\":\"nope\"}", false),
            (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 31\r\n\r\n{\"install_state\":\"downloading\"}", false),
            (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 29\r\n\r\n{\"install_state\":\"installed\"}", true),
            (b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 56\r\n\r\n{\"install_state\":\"downloading\",\"attempt_id\":\"attempt-1\"}", true),
        ];

        for (response_bytes, expected_ok) in cases {
            let resp = response_bytes.to_vec();
            let (journal, handle) = spawn_mock_convey(move |mut stream| {
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);
                stream.write_all(&resp).expect("write response");
            });

            let res = super::launch_windows_local_installer(journal.path());
            if *expected_ok {
                assert!(res.is_ok(), "expected Ok, got {res:?}");
            } else {
                assert!(res.is_err(), "expected Err, got {res:?}");
            }
            handle.join().unwrap();
        }
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn windows_local_follow_drip_ceiling_and_large_content_length() {
        use std::io::{Read, Write};

        // Content-Length > 65536 fails fast without reading body
        let (journal, handle) = spawn_mock_convey(|mut stream| {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 70000\r\n\r\n")
                .expect("write");
        });
        let start = std::time::Instant::now();
        let err = super::launch_windows_local_installer(journal.path())
            .expect_err("large content length");
        assert!(err.contains("content length exceeds body ceiling"));
        assert!(start.elapsed() < std::time::Duration::from_secs(15));
        handle.join().unwrap();

        // Drip > 65536 body bytes fails ceiling
        let (journal, handle) = spawn_mock_convey(|mut stream| {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")
                .expect("write header");
            let chunk = [b'a'; 4096];
            for _ in 0..17 {
                let _ = stream.write_all(&chunk);
            }
        });
        let start = std::time::Instant::now();
        let err = super::launch_windows_local_installer(journal.path()).expect_err("drip ceiling");
        assert!(err.contains("body ceiling exceeded"));
        assert!(start.elapsed() < std::time::Duration::from_secs(15));
        handle.join().unwrap();
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn windows_local_follow_allows_slow_admission_but_bounds_silent_and_partial_responses() {
        use std::io::{Read, Write};
        use std::sync::mpsc;
        use std::time::{Duration, Instant};

        fn check_stall(partial: bool) {
            let (ready, sent) = mpsc::channel();
            let (release, wait) = mpsc::channel();
            let (journal, handle) = spawn_mock_convey(move |mut stream| {
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut method = [0; 5];
                stream.read_exact(&mut method).expect("installer request");
                assert_eq!(&method, b"POST ");
                if partial {
                    // Restarting a 70 s timer after this read would run past the upper bound.
                    std::thread::sleep(Duration::from_secs(30));
                    stream.write_all(b"HTTP/1.1 200 OK\r\n").unwrap();
                }
                ready.send(()).unwrap();
                wait.recv_timeout(Duration::from_secs(85))
                    .expect("client deadline");
            });

            let start = Instant::now();
            let result = super::launch_windows_local_installer(journal.path());
            let elapsed = start.elapsed();
            sent.try_recv().expect("peer reached the stalled response");
            release.send(()).expect("peer still open at client return");
            handle.join().unwrap();
            assert!(
                result.is_err()
                    && (Duration::from_secs(60)..=Duration::from_secs(80)).contains(&elapsed),
                "stall (partial={partial}) returned {result:?} after {elapsed:?}"
            );
        }

        // Run independent loopbacks together while retaining the real startup budget.
        std::thread::scope(|scope| {
            scope.spawn(|| check_stall(false));
            scope.spawn(|| check_stall(true));
            let (journal, handle) = spawn_mock_convey(|mut stream| {
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut buf = [0u8; 1024];
                assert!(stream.read(&mut buf).unwrap() > 0);
                std::thread::sleep(Duration::from_secs(60));
                stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 29\r\n\r\n{\"install_state\":\"installed\"}").expect("write response");
            });
            let start = Instant::now();
            let result = super::launch_windows_local_installer(journal.path());
            let elapsed = start.elapsed();
            assert!(result.is_ok(), "slow admission should succeed: {result:?}");
            assert!(elapsed >= Duration::from_secs(59));
            handle.join().unwrap();
        });
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(windows)]
    #[test]
    fn windows_convey_readiness_verifies_root_generation_verbatim_prefix_and_tcp_fallback() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::path::PathBuf;
        use std::sync::atomic::{AtomicU64, Ordering};

        use solstone_core_local_endpoint::BlockingPipeServer;

        static READY_SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = tempfile::tempdir().unwrap();
        let canonical = std::fs::canonicalize(dir.path()).unwrap();
        let stripped = PathBuf::from(
            canonical
                .to_string_lossy()
                .trim_start_matches(r"\\?\")
                .to_owned(),
        );
        let other_dir = tempfile::tempdir().unwrap();
        let argv = vec!["convey".to_owned(), "5015".to_owned()];

        let pipe = PathBuf::from(format!(
            r"\\.\pipe\solstone-journal-ready-test-{}-{}",
            std::process::id(),
            READY_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let mut server = BlockingPipeServer::bind(&pipe).unwrap();
        let responses = vec![
            (stripped.clone(), "gen-1"),
            (canonical.clone(), "gen-1"),
            (other_dir.path().to_path_buf(), "gen-1"),
        ];
        let pipe_for_body = pipe.clone();
        let server_thread = std::thread::spawn(move || {
            for (root, generation) in responses {
                let mut conn = server.accept().unwrap();
                let mut req = Vec::new();
                let mut buf = [0u8; 1024];
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    let n = conn.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                }
                let body = serde_json::json!({
                    "generation": generation,
                    "pid": std::process::id(),
                    "process_start_time": 1,
                    "journal_root": root,
                    "tcp_port": 5015,
                    "socket_path": pipe_for_body,
                })
                .to_string();
                write!(
                    conn,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
                BlockingPipeServer::flush_file(&conn);
            }
        });

        // generation: None is rejected immediately without contacting the pipe.
        assert!(!super::desktop_convey_is_ready(
            &canonical,
            &argv,
            None,
            Some(&pipe)
        ));
        // Non-verbatim journal_root in response matches canonicalized \\?\ journal path.
        assert!(super::desktop_convey_is_ready(
            &canonical,
            &argv,
            Some("gen-1"),
            Some(&pipe)
        ));
        // Wrong generation is rejected.
        assert!(!super::desktop_convey_is_ready(
            &canonical,
            &argv,
            Some("gen-wrong"),
            Some(&pipe)
        ));
        // Wrong journal_root is rejected.
        assert!(!super::desktop_convey_is_ready(
            &canonical,
            &argv,
            Some("gen-1"),
            Some(&pipe)
        ));
        server_thread.join().unwrap();

        // Explicit TCP fallback (socket == None) requires recorded_port == Some(port).
        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = tcp.local_addr().unwrap().port();
        let tcp_argv = vec!["convey".to_owned(), port.to_string()];
        std::fs::create_dir_all(dir.path().join("health")).unwrap();
        std::fs::write(
            dir.path().join("health/convey.port"),
            port.wrapping_add(1).to_string(),
        )
        .unwrap();
        assert!(!super::desktop_convey_is_ready(
            dir.path(),
            &tcp_argv,
            Some("gen-2"),
            None
        ));
        std::fs::write(dir.path().join("health/convey.port"), port.to_string()).unwrap();
        let tcp_root = canonical.clone();
        let tcp_thread = std::thread::spawn(move || {
            let (mut conn, _) = tcp.accept().unwrap();
            let mut req = Vec::new();
            let mut buf = [0u8; 1024];
            while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = conn.read(&mut buf).unwrap();
                if n == 0 {
                    break;
                }
                req.extend_from_slice(&buf[..n]);
            }
            let body = serde_json::json!({
                "generation": "gen-2",
                "pid": std::process::id(),
                "process_start_time": 1,
                "journal_root": tcp_root,
                "tcp_port": port,
                "socket_path": "",
            })
            .to_string();
            write!(
                conn,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        assert!(super::desktop_convey_is_ready(
            dir.path(),
            &tcp_argv,
            Some("gen-2"),
            None
        ));
        tcp_thread.join().unwrap();
    }
}
