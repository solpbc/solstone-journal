// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-partition task admission, lifecycle, and deadline enforcement.

use crate::priority::PriorityIntent;
use crate::work_policy::{ThinkingLane, WorkPolicy};
use solstone_core_journal_config::work_priority::{WORK_PRIORITY_ENV, WorkBand, WorkPriority};

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::ffi::OsString;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::cap::CapResolver;
#[cfg(not(test))]
use crate::catchup::admit_daily_catchup;
use crate::catchup::{
    CatchupError, DailyCatchupAdmission, DailyCatchupOutcome,
    record_daily_catchup_admission_failure, record_daily_catchup_outcome_with_roots,
};
#[cfg(test)]
use crate::catchup::{admit_daily_catchup_with_capability, catchup_marker_capability};
use crate::partition::Partition;
use crate::process::{
    CAP_TERMINATION_TIMEOUT, Disposition, ExecutionState, InspectResult, InstanceVerdict,
    LaunchAuthority, LaunchError, LaunchedProcessIdentity, ProcessBirth, ProcessEventSink,
    ProcessInstance, ProcessInstanceSource, ProcessTreeSnapshot, SignalKind, SpawnError,
    SpawnOptions, SystemProcessInstanceSource, TASK_QUEUE_SHUTDOWN_TIMEOUT, TerminationError,
    TerminationOutcome, exit_status_for_code,
};
#[cfg(unix)]
use crate::process::{InstanceCensus, ProcessOwner};
#[cfg(not(unix))]
use crate::process::{ManagedProcess, launch_managed};
pub use crate::queue_hold::{
    GroupCensus, GroupMember, HeldPartitionStatus, HoldProof, PlatformObservations, ReasonCode,
    RootObservation, evaluate_hold_proof, verdict_after_owner_recheck,
};
use crate::queue_hold::{HoldPrelude, QueueHoldReason, QueueHoldStatus};
use crate::request::DailyCatchupProvenance;
pub use crate::request::ExecutionRequest;

/// The byte-identical Python status label consumed downstream for deadline termination.
pub const TIMEOUT_EXIT_STATUS: &str = "timeout";
const HISTORY_LIMIT: usize = 100;
const STOPPED_TICKS_THRESHOLD: u8 = 2;
const POLL_INTERVAL: Duration = Duration::from_millis(5);

/// Set in the environment of child processes launched for a scheduled task so
/// the child knows the supervisor owns recording its completion in
/// `health/scheduler.json`.
pub const SCHEDULED_TASK_ENV: &str = "SOLSTONE_SCHEDULED_TASK";

/// A platform process-state observation used for stopped-task enforcement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Stopped,
    Other,
    Unknown,
}

/// Best-effort process-state source. Injection makes lock-discipline tests deterministic;
/// failures are deliberately `Unknown`.
pub trait ProcessStateProbe: Send + Sync {
    fn state(&self, pid: u32) -> ProcessState;
}

/// The native process-state source for the current target.
#[derive(Debug, Default)]
pub struct SystemProcessStateProbe;

impl ProcessStateProbe for SystemProcessStateProbe {
    fn state(&self, pid: u32) -> ProcessState {
        system_process_state(pid)
    }
}

fn system_process_state(pid: u32) -> ProcessState {
    match SystemProcessInstanceSource.inspect(pid) {
        InspectResult::Present {
            execution: ExecutionState::Stopped,
            ..
        } => ProcessState::Stopped,
        InspectResult::Present {
            execution: ExecutionState::Running,
            ..
        } => ProcessState::Other,
        InspectResult::Absent | InspectResult::Unverifiable => ProcessState::Unknown,
    }
}

/// Queue lifecycle events for a caller-owned transport adapter.
///
/// Started is primary-reference-only, while Stopped fans out to coalesced references,
/// preserving the supervisor's per-reference completion contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskQueueEvent {
    QueueChanged {
        partition: Partition,
        running_reference: Option<String>,
        queued_depth: usize,
        queue: Vec<QueuedTaskSnapshot>,
    },
    Started {
        partition: Partition,
        reference: String,
        command: Vec<String>,
    },
    Stopped {
        partition: Partition,
        reference: String,
        command: Vec<String>,
        exit_code: i32,
    },
    Held {
        partition: Partition,
        reference: String,
        command: Vec<String>,
        reasons: Vec<ReasonCode>,
    },
}

/// Best-effort destination for queue lifecycle events.
pub trait TaskQueueEventSink: Send + Sync {
    fn emit(&self, event: TaskQueueEvent);
}

/// A queued item as visible to queue observers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedTaskSnapshot {
    pub references: Vec<String>,
    pub command: Vec<String>,
    pub day: Option<String>,
    pub scheduler_name: Option<String>,
}

/// A bounded whitelist of daily work, without unrelated command content.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DailyQueueWork {
    pub day: String,
    pub request_id: Option<String>,
    pub reference: String,
    pub command: Vec<String>,
}

impl DailyQueueWork {
    /// Pure projection shared by historical events and the current owner read.
    pub fn project(
        day: Option<&str>,
        command: &[String],
        references: &[String],
        scheduler: Option<&str>,
    ) -> Option<Self> {
        if scheduler.is_some()
            || references.len() != 1
            || !bounded_observation_command(command)
            || references[0].len() > 96
        {
            return None;
        }
        let day = day?;
        solstone_core_time::parse_day(day)?;
        let request_id = match command.len() {
            8 => {
                let id = &command[7];
                if id.len() != 32
                    || !id
                        .bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                {
                    return None;
                }
                if !command.iter().map(String::as_str).eq([
                    "solstone",
                    "journal",
                    "think",
                    "--day",
                    day,
                    "--from-scratch",
                    "--work-intent",
                    id,
                ]) {
                    return None;
                }
                Some(id.as_str())
            }
            6 if command.iter().map(String::as_str).eq([
                "solstone",
                "journal",
                "think",
                "--day",
                day,
                "--daily-only",
            ]) =>
            {
                None
            }
            _ => return None,
        };
        let reference = format!("supervisor-work-{day}-{}", request_id.unwrap_or("daily"));
        if references[0] != reference {
            return None;
        }
        Some(Self {
            day: day.to_owned(),
            request_id: request_id.map(str::to_owned),
            reference,
            command: command.to_vec(),
        })
    }
}

/// A coherent read of this queue owner, never a reservation or execution proof.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyQueueRead {
    pub read_started: Instant,
    pub read_finished: Instant,
    pub ready: bool,
    pub shutdown: bool,
    pub global_hold: bool,
    pub held: bool,
    pub running_or_reserved: bool,
    pub slot: Option<DailyQueueWork>,
    pub index_conflict: bool,
    pub queued: Vec<DailyQueueWork>,
}

const DAILY_OBSERVATION_LIMIT: usize = 32;

fn bounded_observation_command(command: &[String]) -> bool {
    !command.is_empty() && command.len() <= 8 && command.iter().all(|arg| arg.len() <= 64)
}

/// Reconstructed work. This internal type has no bus representation.
#[derive(Clone)]
pub struct DiscoveredTask {
    /// Identity of the Process Now or from-scratch request this work serves.
    pub day_request: Option<Arc<str>>,
    pub request: crate::request::BusTaskRequest,
}

/// Says whether discovered work is still owed, just before it starts. It may
/// read the journal, so the queue calls it off its lock and off the caller.
pub type DiscoveredPreflight = Arc<dyn Fn(&DiscoveredTask) -> bool + Send + Sync>;

/// Discovered work waits here, ranked, until it is the best runnable work.
struct DiscoveredEntry {
    task: DiscoveredTask,
    submission: Submission,
    priority: WorkPriority,
}

/// This many thinking tasks failing in a row, with none succeeding, says thinking
/// itself is not being answered rather than that one task's request is at fault.
const THINKING_FAILURE_RUN: usize = 3;
/// While thinking keeps failing, one discovered task tries it this long after the
/// last failure. Its success lets the backlog go, so this is also about how late
/// the journal notices that a provider has come back.
const THINKING_RETRY_AFTER: Duration = Duration::from_secs(300);

/// Completion information retained for the most recent queue executions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskHistoryRecord {
    pub partition: Partition,
    pub command: Vec<String>,
    pub reference: String,
    pub ended_at: SystemTime,
    pub exit_status: String,
    pub scheduler_name: Option<String>,
}

/// A status projection intentionally retaining Python's whole-second precision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskStatus {
    pub partition: Partition,
    pub reference: String,
    pub command: Vec<String>,
    pub duration_seconds: u64,
    pub cap_seconds: u64,
    pub slow: bool,
    pub stuck: bool,
}

/// One coherent queue-status read captured under one queue-state lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskQueueStatusSnapshot {
    pub thinking_retry_at_ms: Option<u64>,
    pub tasks: Vec<TaskStatus>,
    pub recent_tasks: Vec<TaskHistoryRecord>,
    pub queues: BTreeMap<String, usize>,
    pub held: Vec<HeldPartitionStatus>,
    pub queue_hold: Option<QueueHoldStatus>,
}

/// Summary of a task-queue shutdown captured from the active snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskQueueShutdownReport {
    pub active_count: usize,
    pub forced: bool,
}

pub(crate) trait QueueProcess: Send {
    fn pid(&self) -> u32;
    fn poll(&mut self) -> io::Result<Option<i32>>;
    fn terminate_exact(
        &mut self,
        timeout: Duration,
    ) -> Result<TerminationOutcome, TerminationError>;
    fn terminate_exact_until(
        &mut self,
        deadline: Instant,
    ) -> Result<TerminationOutcome, TerminationError>;
    fn cleanup(&mut self);
    fn cleanup_until(&mut self, deadline: Instant) -> bool;
    fn detach_after_bounded_shutdown(&mut self);
    fn last_termination_snapshot(&self) -> Option<ProcessTreeSnapshot> {
        None
    }
    fn terminate_exact_evidence(
        &mut self,
        timeout: Duration,
    ) -> crate::process::TerminationEvidence {
        let result = self.terminate_exact(timeout);
        crate::process::TerminationEvidence {
            result,
            snapshot: self.last_termination_snapshot(),
        }
    }
    #[allow(dead_code)]
    fn terminate_exact_until_evidence(
        &mut self,
        deadline: Instant,
    ) -> crate::process::TerminationEvidence {
        let result = self.terminate_exact_until(deadline);
        crate::process::TerminationEvidence {
            result,
            snapshot: self.last_termination_snapshot(),
        }
    }
    fn exact_identity(&self) -> Option<LaunchedProcessIdentity> {
        None
    }
    #[allow(dead_code)]
    fn is_quiescent(&self) -> io::Result<bool> {
        Err(io::Error::other("job quiescence is not read on this host"))
    }
}

struct ManagedQueueProcess(LaunchAuthority);

impl QueueProcess for ManagedQueueProcess {
    fn pid(&self) -> u32 {
        self.0.pid()
    }

    fn poll(&mut self) -> io::Result<Option<i32>> {
        self.0.poll()
    }

    fn terminate_exact(
        &mut self,
        timeout: Duration,
    ) -> Result<TerminationOutcome, TerminationError> {
        #[cfg(unix)]
        {
            self.0.terminate_exact_evidence(timeout).result
        }
        #[cfg(windows)]
        {
            windows_termination(self.0.terminate_exact(timeout))
        }
    }

    fn terminate_exact_until(
        &mut self,
        deadline: Instant,
    ) -> Result<TerminationOutcome, TerminationError> {
        #[cfg(unix)]
        {
            self.0.terminate_exact_until_evidence(deadline).result
        }
        #[cfg(windows)]
        {
            windows_termination(self.0.terminate_exact_until(deadline))
        }
    }

    fn cleanup(&mut self) {
        self.0.cleanup();
    }

    fn cleanup_until(&mut self, deadline: Instant) -> bool {
        self.0.cleanup_until(deadline)
    }

    fn detach_after_bounded_shutdown(&mut self) {
        self.0.detach_after_bounded_shutdown();
    }

    // Windows proves a held partition from Job quiescence, so it keeps the
    // trait's snapshot-free defaults for these three.
    #[cfg(unix)]
    fn last_termination_snapshot(&self) -> Option<ProcessTreeSnapshot> {
        self.0.last_termination_snapshot().cloned()
    }

    #[cfg(unix)]
    fn terminate_exact_evidence(
        &mut self,
        timeout: Duration,
    ) -> crate::process::TerminationEvidence {
        self.0.terminate_exact_evidence(timeout)
    }

    #[cfg(unix)]
    fn terminate_exact_until_evidence(
        &mut self,
        deadline: Instant,
    ) -> crate::process::TerminationEvidence {
        self.0.terminate_exact_until_evidence(deadline)
    }

    fn exact_identity(&self) -> Option<LaunchedProcessIdentity> {
        self.0.exact_identity()
    }

    #[allow(dead_code)]
    fn is_quiescent(&self) -> io::Result<bool> {
        #[cfg(windows)]
        {
            self.0.is_quiescent()
        }
        #[cfg(not(windows))]
        {
            Err(io::Error::other("job quiescence is not read on this host"))
        }
    }
}

#[cfg(windows)]
fn windows_termination(
    result: Result<(), crate::process::LaunchError>,
) -> Result<TerminationOutcome, TerminationError> {
    match result {
        Ok(()) => Ok(TerminationOutcome::Graceful { exit_code: None }),
        Err(crate::process::LaunchError::Terminate(error)) => Err(TerminationError::Io(error)),
        Err(error) => Err(TerminationError::Io(io::Error::other(error))),
    }
}

type QueueProcessHandle = Arc<Mutex<Box<dyn QueueProcess>>>;

#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UnfakedObserver;

pub(crate) trait TreeObserver: Send + Sync {
    #[cfg(unix)]
    fn census_group(&self, pgid: i32, deadline: Option<Instant>) -> InstanceCensus;
    fn observe(&self, instance: &ProcessInstance) -> InstanceVerdict;
    #[cfg(unix)]
    fn process_owner(&self, pid: u32) -> ProcessOwner;
    fn signal_exact(
        &self,
        target: ProcessInstance,
        signal: SignalKind,
    ) -> Result<(), TerminationError>;
    #[allow(dead_code)]
    fn job_quiescent(&self) -> Result<bool, io::Error>;
    fn boot_identity(&self) -> Option<String>;
    fn supervisor_identity(&self) -> Option<ProcessInstance>;
    fn descendant_tree(
        &self,
        root: &ProcessInstance,
        owner_uid: u32,
    ) -> Result<Vec<ProcessInstance>, ()>;
}

pub(crate) struct SystemTreeObserver;

impl TreeObserver for SystemTreeObserver {
    #[cfg(unix)]
    fn census_group(&self, pgid: i32, deadline: Option<Instant>) -> InstanceCensus {
        SystemProcessInstanceSource.census_group(pgid, deadline)
    }

    fn observe(&self, instance: &ProcessInstance) -> InstanceVerdict {
        SystemProcessInstanceSource.observe(instance)
    }

    #[cfg(unix)]
    fn process_owner(&self, pid: u32) -> ProcessOwner {
        crate::process::process_owner(pid)
    }

    fn signal_exact(
        &self,
        target: ProcessInstance,
        signal: SignalKind,
    ) -> Result<(), TerminationError> {
        #[cfg(unix)]
        {
            crate::process::signal_exact_instance(target, signal, &SystemProcessInstanceSource)
        }
        #[cfg(not(unix))]
        {
            let _ = (target, signal);
            Err(TerminationError::DescendantCoverageUnavailable)
        }
    }

    fn job_quiescent(&self) -> Result<bool, io::Error> {
        Err(io::Error::other("job quiescence is not read on this host"))
    }

    fn boot_identity(&self) -> Option<String> {
        crate::queue_hold_store::current_boot_identity()
    }

    fn supervisor_identity(&self) -> Option<ProcessInstance> {
        #[cfg(unix)]
        {
            match SystemProcessInstanceSource.inspect(std::process::id()) {
                InspectResult::Present { instance, .. } => Some(instance),
                _ => None,
            }
        }
        #[cfg(windows)]
        {
            crate::process::current_windows_process_instance().ok()
        }
    }

    fn descendant_tree(
        &self,
        root: &ProcessInstance,
        owner_uid: u32,
    ) -> Result<Vec<ProcessInstance>, ()> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            match crate::process::exact_descendant_tree(
                *root,
                owner_uid,
                &SystemProcessInstanceSource,
            ) {
                Ok(snapshot) => {
                    let mut res = Vec::new();
                    for d in snapshot.descendants {
                        if let Some(birth) = snapshot.descendant_births.get(&d.pid) {
                            res.push(ProcessInstance {
                                pid: d.pid as u32,
                                birth: *birth,
                            });
                        }
                    }
                    Ok(res)
                }
                Err(_) => Err(()),
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = (root, owner_uid);
            Err(())
        }
    }
}

#[cfg(test)]
pub(crate) struct TestDefaultTreeObserver;
#[cfg(test)]
impl TreeObserver for TestDefaultTreeObserver {
    #[cfg(unix)]
    fn census_group(&self, _pgid: i32, _deadline: Option<Instant>) -> InstanceCensus {
        std::panic::panic_any(UnfakedObserver);
    }
    fn observe(&self, _instance: &ProcessInstance) -> InstanceVerdict {
        std::panic::panic_any(UnfakedObserver);
    }
    #[cfg(unix)]
    fn process_owner(&self, _pid: u32) -> ProcessOwner {
        std::panic::panic_any(UnfakedObserver);
    }
    fn signal_exact(
        &self,
        _target: ProcessInstance,
        _signal: SignalKind,
    ) -> Result<(), TerminationError> {
        std::panic::panic_any(UnfakedObserver);
    }
    fn job_quiescent(&self) -> Result<bool, io::Error> {
        std::panic::panic_any(UnfakedObserver);
    }
    fn boot_identity(&self) -> Option<String> {
        std::panic::panic_any(UnfakedObserver);
    }
    fn supervisor_identity(&self) -> Option<ProcessInstance> {
        std::panic::panic_any(UnfakedObserver);
    }
    fn descendant_tree(
        &self,
        _root: &ProcessInstance,
        _owner_uid: u32,
    ) -> Result<Vec<ProcessInstance>, ()> {
        std::panic::panic_any(UnfakedObserver);
    }
}

#[derive(Debug)]
#[allow(dead_code)]
pub(crate) enum QueueSpawnFailure {
    Clean(SpawnError),
    Live(Box<LaunchAuthority>),
}

#[cfg(unix)]
fn classify_generation_child(
    result: Result<LaunchAuthority, crate::process::GenerationChildError>,
) -> Result<LaunchAuthority, QueueSpawnFailure> {
    match result {
        Ok(authority) => Ok(authority),
        Err(crate::process::GenerationChildError::Unavailable(err)) => {
            let spawn_err = match err {
                LaunchError::SpawnManaged(e) => e,
                LaunchError::CapabilityUnavailable { needed } => {
                    SpawnError::CapabilityUnavailable { needed }
                }
                LaunchError::Spawn(e) => SpawnError::Spawn(e),
                LaunchError::Admission(msg) => SpawnError::Spawn(io::Error::other(format!(
                    "failed to launch generation child: admission failed: {msg}"
                ))),
                _ => SpawnError::Spawn(io::Error::other(format!(
                    "failed to launch generation child: {err}"
                ))),
            };
            Err(QueueSpawnFailure::Clean(spawn_err))
        }
        Err(crate::process::GenerationChildError::Live(authority, error)) => {
            let _ = error;
            Err(QueueSpawnFailure::Live(Box::new(authority)))
        }
    }
}

type QueueProcessSpawner = Arc<
    dyn Fn(Vec<String>, SpawnOptions, Duration) -> Result<QueueProcessHandle, QueueSpawnFailure>
        + Send
        + Sync,
>;

#[cfg(test)]
type CatchupAdmissionCapability = Arc<dyn Fn() -> Result<(), CatchupError> + Send + Sync>;

#[cfg(test)]
type WorkerThreadSpawner =
    Arc<dyn Fn(Box<dyn FnOnce() + Send>) -> io::Result<thread::JoinHandle<()>> + Send + Sync>;

/// Whether a queue command resolved to the journal binary itself, the only
/// task workers that record their own admission at process entry.
#[cfg_attr(windows, allow(dead_code))]
fn is_task_binary_command(task_binary: Option<&Path>, command: &[String]) -> bool {
    task_binary.is_some_and(|binary| {
        command
            .first()
            .is_some_and(|program| Path::new(program) == binary)
    })
}

fn spawn_managed_queue_process(
    journal_root: PathBuf,
    command: Vec<String>,
    options: SpawnOptions,
    timeout: Duration,
    journal_binary: bool,
) -> Result<QueueProcessHandle, QueueSpawnFailure> {
    #[cfg(unix)]
    {
        let launch_id = crate::lifecycle::generate_helper_launch_id("task-worker")
            .map_err(|error| QueueSpawnFailure::Clean(SpawnError::Spawn(error)))?;
        let res = crate::process::launch_managed_generation_child(
            Disposition::IndependentBoundedHelper { timeout },
            &journal_root,
            launch_id,
            crate::process::ManagedLaunchRequest {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                command,
                options,
            },
            journal_binary,
        );
        let authority = classify_generation_child(res)?;
        Ok(Arc::new(Mutex::new(Box::new(ManagedQueueProcess(
            authority,
        )))))
    }
    #[cfg(not(unix))]
    {
        let _ = (journal_root, journal_binary);
        let authority =
            match launch_managed(Disposition::IndependentBoundedHelper { timeout }, || {
                ManagedProcess::spawn_exact(command, options)
            }) {
                Ok(authority) => authority,
                Err(LaunchError::SpawnManaged(error)) => {
                    return Err(QueueSpawnFailure::Clean(error));
                }
                Err(LaunchError::CapabilityUnavailable { needed }) => {
                    return Err(QueueSpawnFailure::Clean(SpawnError::Spawn(
                        io::Error::other(format!("independent launch requires {needed}")),
                    )));
                }
                Err(error) => {
                    unreachable!(
                        "launch_managed(IndependentBoundedHelper) cannot fail with {error}"
                    )
                }
            };
        Ok(Arc::new(Mutex::new(Box::new(ManagedQueueProcess(
            authority,
        )))))
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn resolve_windows_queue_argv(
    bin_dir: &Path,
    command: &[String],
) -> Option<Vec<String>> {
    let program = command.first()?;
    let solstone_exe = bin_dir.join("solstone.exe");
    let solstone_exe_str = solstone_exe.to_str()?;
    let journal_exe = bin_dir.join("journal.exe");

    let is_bare_journal =
        program.eq_ignore_ascii_case("journal") || program.eq_ignore_ascii_case("journal.exe");

    let matches_path = |actual: &str, expected: &Path| -> bool {
        if Path::new(actual) == expected {
            return true;
        }
        if let Some(expected_str) = expected.to_str() {
            if actual.eq_ignore_ascii_case(expected_str) {
                return true;
            }
            let actual_norm = actual.replace('\\', "/");
            let expected_norm = expected_str.replace('\\', "/");
            if actual_norm.eq_ignore_ascii_case(&expected_norm) {
                return true;
            }
        }
        false
    };

    let is_bin_journal = matches_path(program, &journal_exe);

    if is_bare_journal || is_bin_journal {
        let mut rewritten = vec![solstone_exe_str.to_owned(), "journal".to_owned()];
        rewritten.extend(command.iter().skip(1).cloned());
        return Some(rewritten);
    }

    let has_journal_next = command.get(1).is_some_and(|arg| arg == "journal");
    if has_journal_next {
        let is_bare_solstone = program.eq_ignore_ascii_case("solstone")
            || program.eq_ignore_ascii_case("solstone.exe");
        let is_bin_solstone = matches_path(program, &solstone_exe);

        if is_bare_solstone || is_bin_solstone {
            let mut rewritten = vec![solstone_exe_str.to_owned(), "journal".to_owned()];
            rewritten.extend(command.iter().skip(2).cloned());
            return Some(rewritten);
        }
    }

    None
}

#[cfg(windows)]
fn spawn_windows_queue_process(
    journal_root: PathBuf,
    command: Vec<String>,
    options: SpawnOptions,
    timeout: Duration,
    grants: &[crate::process::ReadFileGrant],
) -> Result<QueueProcessHandle, QueueSpawnFailure> {
    if command.is_empty() {
        return Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand));
    }
    let bin_dir = std::env::current_exe()
        .map_err(|e| QueueSpawnFailure::Clean(SpawnError::Spawn(e)))?
        .parent()
        .ok_or_else(|| {
            QueueSpawnFailure::Clean(SpawnError::Spawn(io::Error::other(
                "queue executable has no parent",
            )))
        })?
        .to_path_buf();

    let resolved = resolve_windows_queue_argv(&bin_dir, &command);
    let is_journal = resolved.is_some();
    let command = resolved.unwrap_or(command);

    if grants.is_empty() || !is_journal {
        // Third-party commands keep their existing no-protocol launch contract.
        return spawn_managed_queue_process(journal_root, command, options, timeout, false);
    }
    // launch_managed_request with grants either fails before a process exists
    // or, after launch_windows_job_process, moves the owner into
    // independent_failure or retain_cleanup. Those hard-stop and return a
    // BoundedHelperFailure that owns the job. The job is created with
    // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE and without breakaway, so dropping
    // this error closes the last job handle and the kernel ends the tree.
    // This flatten cannot leave a process for the queue to carry.
    let authority = crate::process::launch_managed_request(
        Disposition::IndependentBoundedHelper { timeout },
        crate::process::ManagedLaunchRequest {
            command,
            options,
            read_file_grants: grants.to_vec(),
        },
    )
    .map_err(|error| QueueSpawnFailure::Clean(SpawnError::Spawn(io::Error::other(error))))?;
    Ok(Arc::new(Mutex::new(Box::new(ManagedQueueProcess(
        authority,
    )))))
}

/// A read-only active-process snapshot for a parent-death backstop.
#[derive(Clone)]
pub struct ActiveProcessHandle {
    pub reference: String,
    process: QueueProcessHandle,
}

impl ActiveProcessHandle {
    pub fn pid(&self) -> u32 {
        self.process
            .lock()
            .expect("managed process lock poisoned")
            .pid()
    }
}

/// Result of accepting one request into the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitOutcome {
    Pending,
    Dispatched,
    Queued,
    Coalesced,
    DuplicateQueuedReference,
    Rejected,
}

/// Construction inputs owned by the queue rather than process-global state.
pub struct TaskQueueOptions {
    /// Windows first-party launches retain these in-process capabilities. Task
    /// submissions, persisted queue data and configuration never carry handles.
    #[cfg(windows)]
    pub read_file_grants: Vec<crate::process::ReadFileGrant>,
    pub journal_root: PathBuf,
    pub cap_resolver: Arc<dyn CapResolver + Send + Sync>,
    pub process_state_probe: Arc<dyn ProcessStateProbe>,
    pub queue_sink: Option<Arc<dyn TaskQueueEventSink>>,
    pub process_sink: Option<Arc<dyn ProcessEventSink>>,
    pub ready: bool,
    /// Test synchronization seam invoked after Phase B and before Phase C.
    pub before_deadline_commit: Option<Arc<dyn Fn() + Send + Sync>>,
    /// Environment merged into every queued task's spawn, e.g. an inherited
    /// speakers-analyze generation (see
    /// `solstone-core-transcribe::SpeakersAnalyzeGeneration`) so a scheduled
    /// `journal think --day` catchup task borrows the supervisor's held
    /// generation. Tasks that do not consult these keys ignore them.
    pub child_environment: BTreeMap<OsString, OsString>,
    /// The supervisor's own resolved sibling binary (see
    /// `solstone_core::supervisor::runtime::preflight_journal_binary`), when one was
    /// validated at startup. A dispatched task whose argv0 is the bare `journal`
    /// re-entrant command is exec'd against this absolute path instead of a `PATH`
    /// lookup — the hosted supervisor's own environment is not guaranteed to carry
    /// the directory `journal` is installed to (a GUI-launched macOS process gets
    /// the system default `PATH`, which excludes `/usr/local/bin`). `partition_for`
    /// recognizes an absolute path whose file name is `solstone-core-journal` or
    /// an absolute `solstone.exe` whose next argument is `journal` as the same command
    /// family for classification, so this changes only how the child is located,
    /// never how the task is classified, capped or deduplicated.
    pub task_binary: Option<PathBuf>,
}

/// A synchronous, per-partition task queue.
///
/// This stays on `std::thread` because ManagedProcess is synchronous and this crate
/// has no async-I/O need; one flat module keeps its tightly coupled state transitions visible.
#[derive(Clone)]
pub struct TaskQueue {
    inner: Arc<QueueInner>,
}

/// A temporary callable-queue withdrawal. Unstarted references are cancelled
/// when it is acquired. Dropping a token keeps admission closed; only an
/// explicit, drained resume of the current generation may reopen this queue.
pub struct CallableQueuePause {
    queue: TaskQueue,
    generation: u64,
}

impl CallableQueuePause {
    /// Wait for reserved dispatch/preparation frames and actual native thread
    /// retirement, including thread-local destructors. Safety holds are never
    /// cleared by a restore pause.
    pub fn drain(&self) -> Result<(), String> {
        let _transition = self
            .queue
            .inner
            .callable_transition
            .lock()
            .map_err(|_| "callable transition poisoned")?;
        self.drain_with_transition()
    }

    // The transition owner covers validation, preparation retirement and the
    // actual join. No successor or same-token resume may reopen in between.
    fn drain_with_transition(&self) -> Result<(), String> {
        {
            let mut state = self.queue.inner.state.lock().expect("queue state");
            if state.callable_generation != self.generation || !state.callable_paused {
                return Err("callable queue pause is no longer current".into());
            }
            while state.callable_dispatch_frames != 0 {
                state = self.queue.inner.reaped.wait(state).expect("queue state");
            }
        }
        #[cfg(test)]
        {
            let hook = self
                .queue
                .inner
                .callable_before_drain_join
                .lock()
                .unwrap()
                .take();
            if let Some(hook) = hook {
                hook();
            }
        }
        self.queue.join_callable_workers()?;
        let mut state = self.queue.inner.state.lock().expect("queue state");
        if !state.held.is_empty() || state.queue_hold.is_some() {
            return Err("callable queue retains a safety hold".into());
        }
        while !state.running.is_empty() || state.callable_dispatch_frames != 0 {
            state = self.queue.inner.reaped.wait(state).expect("queue state");
        }
        if state.callable_generation != self.generation {
            return Err("callable queue pause was superseded".into());
        }
        if !state.held.is_empty() || state.queue_hold.is_some() {
            return Err("callable queue retains a safety hold".into());
        }
        Ok(())
    }

    /// Reuse the same queue after recovery. An old token cannot reopen a later
    /// pause, and deliberate shutdown remains permanent.
    pub fn resume(&self) -> Result<(), String> {
        let transition = self
            .queue
            .inner
            .callable_transition
            .lock()
            .map_err(|_| "callable transition poisoned")?;
        {
            let state = self.queue.inner.state.lock().expect("queue state");
            if state.callable_generation != self.generation {
                return Err("callable queue pause was superseded".into());
            }
            if !state.callable_paused {
                return Ok(());
            }
        }
        self.drain_with_transition()?;
        {
            let mut state = self.queue.inner.state.lock().expect("queue state");
            if state.callable_generation != self.generation {
                return Err("callable queue pause was superseded".into());
            }
            if state.shutdown {
                return Ok(());
            }
            state.callable_paused = false;
        }
        drop(transition);
        self.queue.resume_processing();
        Ok(())
    }
}

/// One local-runtime transition's queue admission pause. Dropping it resumes
/// ordinary policy selection; safety holds and shutdown remain authoritative.
pub struct LocalAnalysisPause {
    queue: TaskQueue,
    thinking_only: bool,
}

impl LocalAnalysisPause {
    // Keep thinking paused across the change, even if the schedule opens
    // before the next supervisor tick. Other controllers keep their own holds.
    pub(crate) fn set_thinking_only(&mut self, only: bool) {
        if self.thinking_only == only {
            return;
        }
        {
            let mut state = self.queue.inner.state.lock().expect("queue state");
            if only {
                state.local_analysis_pauses -= 1;
            } else {
                state.local_analysis_pauses += 1;
            }
            self.thinking_only = only;
        }
        if only {
            self.queue.resume_processing();
        }
    }

    /// Start a waiting check of what is due while this pause holds everything
    /// else. Another controller's pause still holds the check.
    pub(crate) fn admit_due_check(&self) {
        let selection = Selection::read(&self.queue.inner);
        let dispatches = {
            let mut state = self.queue.inner.state.lock().expect("queue state");
            let lone_pause = state.thinking_pauses == 1;
            take_ready_admitting(&mut state, selection, lone_pause)
        };
        for dispatch in dispatches {
            start_dispatch(Arc::clone(&self.queue.inner), dispatch);
        }
    }

    pub fn is_idle(&self) -> bool {
        let state = self.queue.inner.state.lock().expect("queue state");
        !state.shutdown
            && state.queue_hold.is_none()
            && !state.running.values().any(|slot| {
                is_local_analysis_command(&slot.command) || is_model_check(&slot.command)
            })
            && !state.held.values().any(|entry| {
                is_local_analysis_command(&entry.dispatch.submission.command)
                    || is_model_check(&entry.dispatch.submission.command)
            })
    }
}

impl Drop for LocalAnalysisPause {
    fn drop(&mut self) {
        {
            let mut state = self.queue.inner.state.lock().expect("queue state");
            state.thinking_pauses -= 1;
            if !self.thinking_only {
                state.local_analysis_pauses -= 1;
            }
        }
        self.queue.resume_processing();
    }
}

/// What the queue holds for the local model, running or waiting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LocalWork {
    None,
    /// Only the scheduled check of what is due, which usually finds nothing. It
    /// needs the model only once it has found work, and then wakes it itself.
    DueCheck,
    Other,
}

#[derive(Clone)]
pub struct CallableTaskContext {
    /// Primary admitted reference for this callable frame.
    pub reference: String,
    pub cancelled: Arc<std::sync::atomic::AtomicBool>,
    pub priority: WorkPriority,
    pub deadline: Instant,
}
impl CallableTaskContext {
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Acquire) || Instant::now() >= self.deadline
    }
}
pub type CallableQueueWorker = Arc<dyn Fn(&[String], CallableTaskContext) -> i32 + Send + Sync>;

pub type SubmissionAdmission = Arc<dyn Fn(&[String], &dyn Fn() -> bool) -> bool + Send + Sync>;

pub type CallableAdmission = Arc<dyn Fn(&[String]) -> bool + Send + Sync>;

struct CallableTaskHandle {
    #[cfg(all(test, feature = "full-tests"))]
    reference: String,
    stop_flag: Arc<std::sync::atomic::AtomicBool>,
    worker: Arc<Mutex<Option<thread::JoinHandle<()>>>>,
    observer: Option<thread::JoinHandle<()>>,
    joined: Arc<std::sync::atomic::AtomicBool>,
}

struct QueueInner {
    options: QueueOptions,
    #[cfg(test)]
    work_policy_override: Mutex<Option<WorkPolicy>>,
    state: Mutex<QueueState>,
    reaped: Condvar,
    worker_spawner: Mutex<QueueProcessSpawner>,
    tree_observer: Mutex<Arc<dyn TreeObserver>>,
    recovery_in_progress: std::sync::atomic::AtomicBool,
    #[cfg(any(unix, test))]
    recovery_reap_attempts: std::sync::atomic::AtomicUsize,
    #[cfg(any(windows, test))]
    recovery_quiescence_attempts: std::sync::atomic::AtomicUsize,
    #[cfg(test)]
    catchup_admission_capability: Mutex<CatchupAdmissionCapability>,
    #[cfg(test)]
    worker_thread_spawner: Mutex<WorkerThreadSpawner>,
    #[cfg(test)]
    worker_threads: Mutex<Vec<thread::JoinHandle<()>>>,
    #[cfg(test)]
    worker_threads_changed: Condvar,
    #[cfg(test)]
    held_persist_hook: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    callable_worker: Option<CallableQueueWorker>,
    callable_admission: Option<CallableAdmission>,
    submission_admission: std::sync::OnceLock<SubmissionAdmission>,
    discovered_preflight: Mutex<Option<DiscoveredPreflight>>,
    daily_talent_roots: Option<(PathBuf, PathBuf)>,
    callable_workers: Mutex<Vec<CallableTaskHandle>>,
    callable_join: Mutex<()>,
    callable_transition: Mutex<()>,
    #[cfg(test)]
    callable_before_drain_join: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    callable_join_failed: Arc<std::sync::atomic::AtomicBool>,
    callable_panics: Arc<Mutex<Vec<Box<dyn std::any::Any + Send>>>>,
}

impl QueueInner {
    fn get_or_read_boot_identity(&self, observer: &dyn TreeObserver) -> Option<String> {
        observer.boot_identity()
    }

    fn get_or_read_supervisor_identity(
        &self,
        observer: &dyn TreeObserver,
    ) -> Option<ProcessInstance> {
        observer.supervisor_identity()
    }

    fn get_or_compute_current_scope(&self, observer: &dyn TreeObserver) -> Option<String> {
        let boot = self.get_or_read_boot_identity(observer);
        let supervisor = self.get_or_read_supervisor_identity(observer)?;
        Some(crate::queue_hold_store::format_scope_dir_name(
            boot.as_deref(),
            &supervisor,
        ))
    }

    #[cfg(all(test, unix))]
    pub(crate) fn set_held_persist_hook(&self, hook: Option<Arc<dyn Fn() + Send + Sync>>) {
        *self
            .held_persist_hook
            .lock()
            .expect("held persist hook lock poisoned") = hook;
    }
}

struct QueueOptions {
    journal_root: PathBuf,
    cap_resolver: Arc<dyn CapResolver + Send + Sync>,
    process_state_probe: Arc<dyn ProcessStateProbe>,
    queue_sink: Option<Arc<dyn TaskQueueEventSink>>,
    process_sink: Option<Arc<dyn ProcessEventSink>>,
    before_deadline_commit: Option<Arc<dyn Fn() + Send + Sync>>,
    child_environment: BTreeMap<OsString, OsString>,
    task_binary: Option<PathBuf>,
}

#[derive(Clone)]
struct PersistedRecordState {
    scope: String,
    hold_id: String,
    references: Vec<String>,
    command: Vec<String>,
    day: Option<String>,
    scheduler_name: Option<String>,
    root: Option<ProcessInstance>,
    boot_id: Option<String>,
    #[allow(dead_code)]
    supervisor_id: Option<ProcessInstance>,
    owner_uid: u32,
    bound_identities: Vec<LaunchedProcessIdentity>,
    bound_first_terminate_at: BTreeMap<u32, Instant>,
    reasons: Vec<ReasonCode>,
    exit_code: Option<i32>,
    termination_error: Option<String>,
    snapshot_unavailable: bool,
    created_unix: u64,
    root_signalled: bool,
    record_unreadable: bool,
    root_unknown: bool,
}

struct HeldEntry {
    dispatch: Dispatch,
    process: Option<QueueProcessHandle>,
    owner_uid: u32,
    bound_identities: Vec<LaunchedProcessIdentity>,
    bound_first_terminate_at: BTreeMap<u32, Instant>,
    #[allow(dead_code)]
    first_held_at: Instant,
    first_held_at_unix: u64,
    reasons: Vec<ReasonCode>,
    exit_code: i32,
    termination_error: Option<String>,
    snapshot_unavailable: bool,
    persisted: bool,
    records: Vec<PersistedRecordState>,
}

struct QueueState {
    ready: bool,
    shutdown: bool,
    callable_paused: bool,
    callable_generation: u64,
    callable_dispatch_frames: usize,
    desktop_launches: usize,
    stop_deadline: Option<Instant>,
    local_analysis_pauses: usize,
    thinking_pauses: usize,
    running: BTreeMap<Partition, RunningSlot>,
    held: BTreeMap<Partition, HeldEntry>,
    queue_hold: Option<QueueHoldStatus>,
    /// Hold ids this queue gave its own workers, by lane, each with the scope
    /// its record is in. A record with one of them is its worker's, or a
    /// finished worker's, and never an earlier run's.
    own_holds: BTreeMap<Partition, BTreeMap<String, String>>,
    /// An earlier run's records for a lane that is in use. They hold the lane
    /// once the work there gives up its place.
    waiting_records: BTreeMap<Partition, Vec<PersistedRecordState>>,
    queues: BTreeMap<Partition, VecDeque<QueuedEntry>>,
    pending: Vec<Submission>,
    active: BTreeMap<String, ActiveEntry>,
    history: VecDeque<TaskHistoryRecord>,
    recovery: ThinkingRecovery,
    timeout_marked: BTreeSet<String>,
    stopped_ticks: BTreeMap<String, u8>,
    termination_attempts: TerminationAttemptRegistry,
    /// Discovery's ranking, best first. It is offered beside direct submissions
    /// at every pick, so a backlog fills any free capacity as work finishes.
    discovered: Vec<DiscoveredEntry>,
    /// Why owed thinking last waited with none running, and since when.
    idle: Option<(&'static str, Instant)>,
}

impl QueueState {
    /// Every command the queue has taken on, with each of its references:
    /// pending, queued, reserved or running, and held. Discovered work still
    /// waiting in the ranking is not taken on yet.
    fn taken_work(&self) -> impl Iterator<Item = (&[String], &str)> {
        let pending = self
            .pending
            .iter()
            .map(|entry| (entry.command.as_slice(), entry.reference.as_str()));
        let running = self
            .running
            .values()
            .map(|slot| (slot.command.as_slice(), slot.reference.as_str()));
        let active = self
            .active
            .iter()
            .map(|(reference, entry)| (entry.command.as_slice(), reference.as_str()));
        let held = self.held.values().flat_map(|entry| {
            let command = entry.dispatch.submission.command.as_slice();
            std::iter::once(entry.dispatch.submission.reference.as_str())
                .chain(entry.dispatch.references.iter().map(String::as_str))
                .map(move |reference| (command, reference))
        });
        let queued = self.queues.values().flatten().flat_map(|entry| {
            let command = entry.command.as_slice();
            entry
                .references
                .iter()
                .map(move |reference| (command, reference.as_str()))
        });
        pending
            .chain(running)
            .chain(active)
            .chain(held)
            .chain(queued)
    }
}

/// Whether this exact command is pending, reserved, running or held: taken on
/// beyond a queued entry that a discovered pick of the same command absorbs.
fn reserves_command(state: &QueueState, command: &[String]) -> bool {
    state.pending.iter().any(|entry| entry.command == command)
        || state.running.values().any(|slot| slot.command == command)
        || state
            .held
            .values()
            .any(|entry| entry.dispatch.submission.command == command)
}

/// Whether thinking the queue has taken on is pending, queued, running or held.
fn thinking_taken(state: &QueueState) -> bool {
    state
        .taken_work()
        .any(|(command, _)| is_analysis_command(command))
}

struct RunningSlot {
    day_request: Option<Arc<str>>,
    reference: String,
    command: Vec<String>,
}

#[derive(Clone)]
struct Submission {
    discovered: bool,
    partition: Partition,
    cap: Duration,
    command: Vec<String>,
    reference: String,
    day: Option<String>,
    scheduler_name: Option<String>,
    daily_catchup_provenance: Option<DailyCatchupProvenance>,
    priority: PriorityIntent,
}

#[derive(Clone)]
struct QueuedEntry {
    day_request: Option<Arc<str>>,
    sources: Vec<Submission>,
    references: Vec<String>,
    cap: Duration,
    command: Vec<String>,
    day: Option<String>,
    scheduler_name: Option<String>,
    daily_catchup_provenance: Option<DailyCatchupProvenance>,
    priority: PriorityIntent,
}

#[derive(Clone)]
struct Dispatch {
    generation: u64,
    sources: Vec<Submission>,
    priority: WorkPriority,
    submission: Submission,
    references: Vec<String>,
    daily_catchup_admission: Option<DailyCatchupAdmission>,
    /// Discovered work is checked as still owed before it starts.
    preflight: Option<DiscoveredTask>,
    day_request: Option<Arc<str>>,
}

struct ActiveEntry {
    partition: Partition,
    cap: Duration,
    command: Vec<String>,
    started_at: Instant,
    pid: u32,
    #[allow(dead_code)]
    owner_uid: u32,
    process: QueueProcessHandle,
    termination_error: Option<String>,
    snapshot_unavailable: bool,
    bound_identities: Vec<LaunchedProcessIdentity>,
}

type TerminationAttempt = (String, u64, QueueProcessHandle);
type ShutdownSnapshot = (String, QueueProcessHandle);

#[derive(Default)]
struct TerminationAttemptRegistry {
    next_token: u64,
    by_reference: BTreeMap<String, u64>,
}

impl TerminationAttemptRegistry {
    fn begin(&mut self, reference: &str) -> Option<u64> {
        if self.by_reference.contains_key(reference) {
            return None;
        }
        self.next_token = self.next_token.wrapping_add(1);
        let token = self.next_token;
        self.by_reference.insert(reference.to_owned(), token);
        Some(token)
    }

    fn finish(&mut self, reference: &str, token: u64) {
        if self.by_reference.get(reference) == Some(&token) {
            self.by_reference.remove(reference);
        }
    }
}

struct WorkerLease {
    inner: Arc<QueueInner>,
    partition: Partition,
    reference: String,
}

/// Between a worker taking its reservation and publishing its exact child
/// identity, a shutdown snapshot would otherwise miss a live process.
struct DesktopLaunch(Arc<QueueInner>);

pub const IMPORT_REFERENCE: &str = "SOLSTONE_IMPORT_TASK_REF";
const DAILY_REFERENCE: &str = "SOLSTONE_DAILY_CATCHUP_REF";
thread_local! {
    static CALLABLE_DAILY:std::cell::OnceCell<String>=const{std::cell::OnceCell::new()};
}

pub fn daily_dispatch_reference() -> Option<String> {
    CALLABLE_DAILY
        .with(|task| task.get().cloned())
        .or_else(|| std::env::var(DAILY_REFERENCE).ok())
}
impl Drop for DesktopLaunch {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap();
        state.desktop_launches -= 1;
        self.0.reaped.notify_all();
    }
}

struct CallableDispatchFrame(Arc<QueueInner>);

impl Drop for CallableDispatchFrame {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().expect("queue state");
        state.callable_dispatch_frames -= 1;
        self.0.reaped.notify_all();
    }
}

impl Drop for WorkerLease {
    fn drop(&mut self) {
        let dispatch = finish_worker(&self.inner, &self.partition, &self.reference);
        for dispatch in dispatch {
            start_dispatch(Arc::clone(&self.inner), dispatch);
        }
    }
}

fn insert_loaded_record(
    held_entries: &mut BTreeMap<Partition, HeldEntry>,
    partition: &Partition,
    cap: Duration,
    rec_state: PersistedRecordState,
) {
    if let Some(entry) = held_entries.get_mut(partition) {
        for r in &rec_state.references {
            if !entry.dispatch.references.contains(r) {
                entry.dispatch.references.push(r.clone());
            }
        }
        for reason in &rec_state.reasons {
            if !entry.reasons.contains(reason) {
                entry.reasons.push(*reason);
            }
        }
        if rec_state.created_unix < entry.first_held_at_unix {
            entry.first_held_at_unix = rec_state.created_unix;
        }
        entry.records.push(rec_state);
    } else {
        let dispatch = Dispatch {
            generation: 0,
            sources: Vec::new(),
            submission: Submission {
                discovered: false,
                partition: partition.clone(),
                cap,
                command: rec_state.command.clone(),
                reference: rec_state.references.first().cloned().unwrap_or_default(),
                day: rec_state.day.clone(),
                scheduler_name: rec_state.scheduler_name.clone(),
                daily_catchup_provenance: None,
                priority: PriorityIntent::default(),
            },
            references: rec_state.references.clone(),
            daily_catchup_admission: None,
            preflight: None,
            day_request: None,
            priority: WorkPriority::default(),
        };
        let reasons = rec_state.reasons.clone();
        let first_held_at_unix = rec_state.created_unix;
        let termination_error = rec_state.termination_error.clone();
        let snapshot_unavailable = rec_state.snapshot_unavailable;
        let exit_code = rec_state.exit_code.unwrap_or(0);
        let owner_uid = rec_state.owner_uid;
        let bound_identities = rec_state.bound_identities.clone();
        held_entries.insert(
            partition.clone(),
            HeldEntry {
                dispatch,
                process: None,
                owner_uid,
                bound_identities,
                bound_first_terminate_at: BTreeMap::new(),
                first_held_at: Instant::now(),
                first_held_at_unix,
                reasons,
                exit_code,
                termination_error,
                snapshot_unavailable,
                persisted: true,
                records: vec![rec_state],
            },
        );
    }
}

/// Whether two records of one lane are the same file. One that can't be read
/// has no id to tell.
fn is_same_record(a: &PersistedRecordState, b: &PersistedRecordState) -> bool {
    a.scope == b.scope && (a.hold_id == b.hold_id || a.record_unreadable || b.record_unreadable)
}

/// Take in what a recheck read from disk. A record this queue wrote is left to
/// the worker, or the hold, that already speaks for it. `lanes_in_use` were in
/// use before anything was read, and nothing starts while the queue is held.
fn take_in_records(
    state: &mut QueueState,
    inner: &QueueInner,
    lanes_in_use: &BTreeSet<Partition>,
    records: Vec<(Partition, PersistedRecordState)>,
) {
    for (partition, record) in records {
        let own = state.own_holds.get(&partition).is_some_and(|ids| {
            if record.record_unreadable {
                // With no id to go by, its path tells: only that lane's worker
                // writes there.
                lanes_in_use.contains(&partition) && ids.values().any(|s| *s == record.scope)
            } else {
                ids.contains_key(&record.hold_id)
            }
        });
        let held = state.held.get(&partition).map(|entry| &entry.records);
        let waiting = state.waiting_records.get(&partition);
        let known = held
            .into_iter()
            .chain(waiting)
            .flatten()
            .any(|known| is_same_record(known, &record));
        if own || known {
            continue;
        }
        if state.running.contains_key(&partition) {
            log::warn!(
                "task partition {} has a record from an earlier run (hold {}, refs [{}]); it holds the partition once the task running there ends",
                partition.as_str(),
                record.hold_id,
                record.references.join(", ")
            );
            state
                .waiting_records
                .entry(partition)
                .or_default()
                .push(record);
        } else {
            let cap = inner.options.cap_resolver.cap_for(&partition);
            insert_loaded_record(&mut state.held, &partition, cap, record);
        }
    }
}

/// Give up a lane's place. Records that waited for that hold the lane now.
fn release_lane(state: &mut QueueState, inner: &QueueInner, partition: &Partition) {
    state.running.remove(partition);
    for record in state.waiting_records.remove(partition).unwrap_or_default() {
        let cap = inner.options.cap_resolver.cap_for(partition);
        insert_loaded_record(&mut state.held, partition, cap, record);
    }
}

/// A folder's entries, or nothing when there is no such folder. Any other
/// failure to look is an error, never an absence.
fn read_dir_if_there(path: &Path) -> Option<io::Result<std::fs::ReadDir>> {
    match std::fs::read_dir(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        listing => Some(listing),
    }
}

/// Whether there is a folder at `path`, by the same rule.
fn is_folder(path: &Path) -> io::Result<bool> {
    match std::fs::metadata(path) {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

impl TaskQueue {
    pub fn new(options: TaskQueueOptions) -> Self {
        Self::construct(options, None, None, None)
    }

    pub fn with_callable_worker(options: TaskQueueOptions, worker: CallableQueueWorker) -> Self {
        Self::construct(options, Some(worker), None, None)
    }

    pub fn with_callable_worker_and_admission(
        options: TaskQueueOptions,
        worker: CallableQueueWorker,
        admission: CallableAdmission,
        daily_talent_roots: Option<(PathBuf, PathBuf)>,
    ) -> Self {
        Self::construct(options, Some(worker), Some(admission), daily_talent_roots)
    }

    fn construct(
        options: TaskQueueOptions,
        callable_worker: Option<CallableQueueWorker>,
        callable_admission: Option<CallableAdmission>,
        daily_talent_roots: Option<(PathBuf, PathBuf)>,
    ) -> Self {
        #[cfg(windows)]
        let spawner: QueueProcessSpawner = {
            let grants = options.read_file_grants.clone();
            let journal_root = options.journal_root.clone();
            Arc::new(move |command, options, timeout| {
                spawn_windows_queue_process(
                    journal_root.clone(),
                    command,
                    options,
                    timeout,
                    &grants,
                )
            })
        };
        #[cfg(not(windows))]
        let spawner: QueueProcessSpawner = {
            let journal_root = options.journal_root.clone();
            let task_binary = options.task_binary.clone();
            Arc::new(move |command, options, timeout| {
                let journal_binary = is_task_binary_command(task_binary.as_deref(), &command);
                spawn_managed_queue_process(
                    journal_root.clone(),
                    command,
                    options,
                    timeout,
                    journal_binary,
                )
            })
        };
        #[cfg(test)]
        let tree_observer: Arc<dyn TreeObserver> = Arc::new(TestDefaultTreeObserver);
        #[cfg(not(test))]
        let tree_observer: Arc<dyn TreeObserver> = Arc::new(SystemTreeObserver);

        let mut held_entries: BTreeMap<Partition, HeldEntry> = BTreeMap::new();
        let mut queue_hold = None;

        if options.journal_root.is_absolute() {
            let in_flight_dir = crate::queue_hold_store::in_flight_directory(&options.journal_root);
            if let Some(listing) = read_dir_if_there(&in_flight_dir) {
                match listing {
                    Err(err) => {
                        queue_hold = Some(QueueHoldStatus {
                            reason: QueueHoldReason::RecordsUnreadable,
                            detail: format!("cannot list in-flight directory: {err}"),
                        });
                    }
                    Ok(scopes) => {
                        for scope_res in scopes {
                            let scope_entry = match scope_res {
                                Ok(e) => e,
                                Err(err) => {
                                    queue_hold = Some(QueueHoldStatus {
                                        reason: QueueHoldReason::RecordsUnreadable,
                                        detail: format!("cannot read in-flight scope entry: {err}"),
                                    });
                                    break;
                                }
                            };
                            let scope_path = scope_entry.path();
                            let scope_name = scope_entry.file_name().to_string_lossy().to_string();
                            if crate::queue_hold_store::is_publication_candidate_name(
                                std::ffi::OsStr::new(&scope_name),
                            ) || scope_name.starts_with('.')
                            {
                                continue;
                            }
                            match is_folder(&scope_path) {
                                Ok(true) => {}
                                Ok(false) => continue,
                                Err(err) => {
                                    // The rest are still loaded.
                                    queue_hold = Some(QueueHoldStatus {
                                        reason: QueueHoldReason::RecordsUnreadable,
                                        detail: format!(
                                            "cannot inspect scope directory {scope_name}: {err}"
                                        ),
                                    });
                                    continue;
                                }
                            }
                            let parsed_scope =
                                crate::queue_hold_store::parse_scope_dir_name(&scope_name);
                            let boot_id = parsed_scope.as_ref().and_then(|s| s.boot_id_hex.clone());
                            let supervisor_id = parsed_scope.as_ref().map(|s| s.supervisor);

                            match std::fs::read_dir(&scope_path) {
                                Err(err) => {
                                    queue_hold = Some(QueueHoldStatus {
                                        reason: QueueHoldReason::RecordsUnreadable,
                                        detail: format!(
                                            "cannot list scope directory {scope_name}: {err}"
                                        ),
                                    });
                                }
                                Ok(records) => {
                                    for record_res in records {
                                        let record_entry = match record_res {
                                            Ok(e) => e,
                                            Err(err) => {
                                                queue_hold = Some(QueueHoldStatus {
                                                    reason: QueueHoldReason::RecordsUnreadable,
                                                    detail: format!(
                                                        "cannot read record entry in {scope_name}: {err}"
                                                    ),
                                                });
                                                break;
                                            }
                                        };
                                        let path = record_entry.path();
                                        let file_name =
                                            record_entry.file_name().to_string_lossy().to_string();
                                        if crate::queue_hold_store::is_publication_candidate_name(
                                            std::ffi::OsStr::new(&file_name),
                                        ) || file_name.starts_with('.')
                                        {
                                            continue;
                                        }
                                        if !file_name.ends_with(".json") {
                                            continue;
                                        }
                                        let file_stem =
                                            file_name.strip_suffix(".json").unwrap_or(&file_name);
                                        let partition_name =
                                            crate::queue_hold_store::hex_decode(file_stem)
                                                .and_then(|bytes| String::from_utf8(bytes).ok())
                                                .unwrap_or_else(|| file_stem.to_owned());
                                        let partition = Partition::new(&partition_name);

                                        if path.is_dir() {
                                            let rec_state = PersistedRecordState {
                                                scope: scope_name.clone(),
                                                hold_id: String::new(),
                                                references: vec![partition_name.clone()],
                                                command: vec![],
                                                day: None,
                                                scheduler_name: None,
                                                root: None,
                                                boot_id: boot_id.clone(),
                                                supervisor_id,
                                                owner_uid: 0,
                                                bound_identities: Vec::new(),
                                                bound_first_terminate_at: BTreeMap::new(),
                                                reasons: vec![ReasonCode::RecordUnreadable],
                                                exit_code: None,
                                                termination_error: None,
                                                snapshot_unavailable: false,
                                                created_unix: unix_seconds(),
                                                root_signalled: false,
                                                record_unreadable: true,
                                                root_unknown: false,
                                            };
                                            insert_loaded_record(
                                                &mut held_entries,
                                                &partition,
                                                options.cap_resolver.cap_for(&partition),
                                                rec_state,
                                            );
                                            continue;
                                        }

                                        match crate::queue_hold_store::read_in_flight_record(&path)
                                        {
                                            Ok(rec) => {
                                                let is_intent_unknown_root = rec.phase == "intent"
                                                    && rec.root.is_none()
                                                    && rec.exit_code.is_none();
                                                let (reasons, root_unknown) =
                                                    if is_intent_unknown_root {
                                                        (vec![ReasonCode::RootUnknown], true)
                                                    } else if rec.reasons.is_empty() {
                                                        (vec![ReasonCode::UnprovenAtStart], false)
                                                    } else {
                                                        (rec.reasons, false)
                                                    };
                                                let bound_identities = rec
                                                    .bound
                                                    .into_iter()
                                                    .map(|b| LaunchedProcessIdentity {
                                                        instance: ProcessInstance {
                                                            pid: b.pid,
                                                            birth: b.birth,
                                                        },
                                                        uid: b.uid,
                                                    })
                                                    .collect();
                                                let rec_state = PersistedRecordState {
                                                    scope: scope_name.clone(),
                                                    hold_id: rec.hold_id,
                                                    references: rec.references,
                                                    command: rec.command,
                                                    day: rec.day,
                                                    scheduler_name: rec.scheduler_name,
                                                    root: rec.root,
                                                    boot_id: boot_id.clone(),
                                                    supervisor_id,
                                                    owner_uid: rec.uid,
                                                    bound_identities,
                                                    bound_first_terminate_at: BTreeMap::new(),
                                                    reasons,
                                                    exit_code: rec.exit_code,
                                                    termination_error: rec.termination_error,
                                                    snapshot_unavailable: rec.snapshot_unavailable,
                                                    created_unix: rec.created_unix,
                                                    root_signalled: false,
                                                    record_unreadable: false,
                                                    root_unknown,
                                                };
                                                insert_loaded_record(
                                                    &mut held_entries,
                                                    &partition,
                                                    options.cap_resolver.cap_for(&partition),
                                                    rec_state,
                                                );
                                            }
                                            // It left after the folder was listed.
                                            Err(error)
                                                if error.kind() == io::ErrorKind::NotFound => {}
                                            Err(_) => {
                                                let rec_state = PersistedRecordState {
                                                    scope: scope_name.clone(),
                                                    hold_id: String::new(),
                                                    references: vec![partition_name.clone()],
                                                    command: vec![],
                                                    day: None,
                                                    scheduler_name: None,
                                                    root: None,
                                                    boot_id: boot_id.clone(),
                                                    supervisor_id,
                                                    owner_uid: 0,
                                                    bound_identities: Vec::new(),
                                                    bound_first_terminate_at: BTreeMap::new(),
                                                    reasons: vec![ReasonCode::RecordUnreadable],
                                                    exit_code: None,
                                                    termination_error: None,
                                                    snapshot_unavailable: false,
                                                    created_unix: unix_seconds(),
                                                    root_signalled: false,
                                                    record_unreadable: true,
                                                    root_unknown: false,
                                                };
                                                insert_loaded_record(
                                                    &mut held_entries,
                                                    &partition,
                                                    options.cap_resolver.cap_for(&partition),
                                                    rec_state,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Self {
            inner: Arc::new(QueueInner {
                options: QueueOptions {
                    journal_root: options.journal_root,
                    cap_resolver: options.cap_resolver,
                    process_state_probe: options.process_state_probe,
                    queue_sink: options.queue_sink,
                    process_sink: options.process_sink,
                    before_deadline_commit: options.before_deadline_commit,
                    child_environment: options.child_environment,
                    task_binary: options.task_binary,
                },
                state: Mutex::new(QueueState {
                    ready: options.ready,
                    shutdown: false,
                    callable_paused: false,
                    callable_generation: 0,
                    callable_dispatch_frames: 0,
                    desktop_launches: 0,
                    stop_deadline: None,
                    local_analysis_pauses: 0,
                    thinking_pauses: 0,
                    running: BTreeMap::new(),
                    held: held_entries,
                    queue_hold,
                    own_holds: BTreeMap::new(),
                    waiting_records: BTreeMap::new(),
                    queues: BTreeMap::new(),
                    pending: Vec::new(),
                    active: BTreeMap::new(),
                    history: VecDeque::new(),
                    recovery: ThinkingRecovery::default(),
                    timeout_marked: BTreeSet::new(),
                    stopped_ticks: BTreeMap::new(),
                    termination_attempts: TerminationAttemptRegistry::default(),
                    discovered: Vec::new(),
                    idle: None,
                }),
                #[cfg(test)]
                work_policy_override: Mutex::new(None),
                reaped: Condvar::new(),
                worker_spawner: Mutex::new(spawner),
                tree_observer: Mutex::new(tree_observer),
                recovery_in_progress: std::sync::atomic::AtomicBool::new(false),
                #[cfg(any(unix, test))]
                recovery_reap_attempts: std::sync::atomic::AtomicUsize::new(0),
                #[cfg(any(windows, test))]
                recovery_quiescence_attempts: std::sync::atomic::AtomicUsize::new(0),
                #[cfg(test)]
                catchup_admission_capability: Mutex::new(Arc::new(catchup_marker_capability)),
                #[cfg(test)]
                worker_thread_spawner: Mutex::new(Arc::new(|worker| {
                    thread::Builder::new().spawn(worker)
                })),
                #[cfg(test)]
                worker_threads: Mutex::new(Vec::new()),
                #[cfg(test)]
                worker_threads_changed: Condvar::new(),
                #[cfg(test)]
                held_persist_hook: Mutex::new(None),
                callable_worker,
                daily_talent_roots,
                callable_admission,
                submission_admission: std::sync::OnceLock::new(),
                discovered_preflight: Mutex::new(None),
                callable_workers: Mutex::new(Vec::new()),
                callable_join: Mutex::new(()),
                callable_transition: Mutex::new(()),
                #[cfg(test)]
                callable_before_drain_join: Mutex::new(None),
                callable_join_failed: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                callable_panics: Arc::new(Mutex::new(Vec::new())),
            }),
        }
    }

    pub fn admits_command(&self, command: &[String]) -> bool {
        self.inner
            .callable_admission
            .as_ref()
            .is_none_or(|admit| admit(command))
    }

    /// Install once before exposing this queue. Unlike the read-only callable
    /// predicate, this hook may persist admission facts. Only real submissions
    /// invoke it, before retaining pending work or handing off execution.
    pub fn install_submission_admission(
        &self,
        admission: SubmissionAdmission,
    ) -> Result<(), &'static str> {
        self.inner
            .submission_admission
            .set(admission)
            .map_err(|_| "submission admission already installed")
    }

    fn admission_generation(&self) -> Option<u64> {
        let state = self.inner.state.lock().expect("queue state");
        (!state.shutdown && !state.callable_paused).then_some(state.callable_generation)
    }

    pub fn submit(&self, request: ExecutionRequest) -> SubmitOutcome {
        // The entry predicate may read policy or wait on a caller-owned seam.
        // A completed restore must not turn its old result into fresh authority.
        let Some(generation) = self.admission_generation() else {
            return SubmitOutcome::Rejected;
        };
        self.submit_at(request, generation, &|| true)
    }

    /// Capture the generation before transferring a submission to a worker.
    /// No entry has been accepted yet. Only invoking the returned job can do so.
    pub fn defer_submission(
        &self,
        request: ExecutionRequest,
    ) -> impl FnOnce(&dyn Fn() -> bool) -> SubmitOutcome + Send + 'static {
        let generation = self.admission_generation();
        let queue = self.clone();
        move |current| match generation {
            Some(generation) if current() && queue.admission_generation() == Some(generation) => {
                queue.submit_at(request, generation, current)
            }
            _ => SubmitOutcome::Rejected,
        }
    }

    fn submit_at(
        &self,
        request: ExecutionRequest,
        generation: u64,
        current: &dyn Fn() -> bool,
    ) -> SubmitOutcome {
        let selection = Selection::read(&self.inner);
        let submission = normalize_request(request, self.inner.options.cap_resolver.as_ref());
        if self
            .inner
            .callable_admission
            .as_ref()
            .is_some_and(|admit| !admit(&submission.command))
        {
            return SubmitOutcome::Rejected;
        }
        let partition = submission.partition.clone();
        if self.inner.submission_admission.get().is_some_and(|admit| {
            !admit(&submission.command, &|| {
                current() && self.admission_generation() == Some(generation)
            })
        }) || !current()
        {
            return SubmitOutcome::Rejected;
        }
        let (outcome, dispatch, event) = {
            let mut state = self.inner.state.lock().expect("queue state lock poisoned");
            if state.shutdown || state.callable_paused || state.callable_generation != generation {
                (SubmitOutcome::Rejected, Vec::new(), None)
            } else if !state.ready {
                state.pending.push(submission);
                (SubmitOutcome::Pending, Vec::new(), None)
            } else {
                let reference = submission.reference.clone();
                let outcome = enqueue_locked(&mut state, submission);
                let dispatch = take_ready(&mut state, selection);
                let outcome = if dispatch.iter().any(|d| d.references.contains(&reference)) {
                    SubmitOutcome::Dispatched
                } else {
                    outcome
                };
                let event = Some(queue_changed_event(&state, &partition));
                (outcome, dispatch, event)
            }
        };
        for dispatch in dispatch {
            start_dispatch(Arc::clone(&self.inner), dispatch);
        }
        emit_queue_event(&self.inner.options.queue_sink, event);
        outcome
    }

    pub fn contains_reference(&self, reference: &str) -> bool {
        self.any_reference(|value| value == reference)
    }

    /// Replace only discovery's unstarted contributions. An ordinary request
    /// coalesced into the same command retains its own priority and authority.
    /// Reservation, execution and safety holds are outside this operation.
    /// Hold discovery's whole ranking, best first, in place of the last one.
    /// The queue offers it beside direct submissions at every pick, so owed
    /// work starts as soon as there is room for it, and each entry is checked
    /// as still owed only when it is about to start.
    pub fn replace_discovered(&self, candidates: Vec<DiscoveredTask>) {
        self.offer_discovered(candidates, true);
    }

    /// Add urgent work found part way through a pass without withdrawing the
    /// ranking the queue already holds, so older work keeps running meanwhile.
    pub fn add_discovered(&self, candidates: Vec<DiscoveredTask>) {
        self.offer_discovered(candidates, false);
    }

    /// How much discovered work is waiting to start.
    pub fn discovered_len(&self) -> usize {
        self.inner
            .state
            .lock()
            .expect("queue state")
            .discovered
            .len()
    }

    /// Install the check discovered work passes just before it starts.
    pub fn install_discovered_preflight(&self, preflight: DiscoveredPreflight) {
        *self
            .inner
            .discovered_preflight
            .lock()
            .expect("discovered preflight") = Some(preflight);
    }

    fn offer_discovered(&self, mut candidates: Vec<DiscoveredTask>, replace: bool) {
        let Some(generation) = self.admission_generation() else {
            return;
        };
        // Admission can inspect disk, so run it before the queue state lock.
        if let Some(admit) = &self.inner.callable_admission {
            candidates.retain(|candidate| admit(candidate.request.cmd.as_wire()));
        }
        let selection = Selection::read(&self.inner);
        let (dispatches, events) = {
            let mut state = self.inner.state.lock().expect("queue state");
            if state.shutdown || state.callable_paused || state.callable_generation != generation {
                return;
            }
            if replace {
                state.discovered.clear();
            }
            let mut known = state
                .discovered
                .iter()
                .enumerate()
                .map(|(index, entry)| (entry.submission.command.clone(), index))
                .collect::<HashMap<_, _>>();
            for candidate in candidates {
                let mut submission = normalize_request(
                    ExecutionRequest::Bus(candidate.request.clone()),
                    self.inner.options.cap_resolver.as_ref(),
                );
                submission.discovered = true;
                // A re-ask may arrive while the previous request is running
                // the identical command. Keep its distinct intent in the
                // ranking; the reservation still prevents concurrent execution.
                let replacement = candidate.day_request.is_some()
                    && state
                        .running
                        .get(&submission.partition)
                        .is_some_and(|slot| {
                            slot.command == submission.command
                                && slot.day_request != candidate.day_request
                        });
                if !replacement && reserves_command(&state, &submission.command) {
                    continue;
                }
                let priority = submission
                    .priority
                    .resolve(&submission.command, selection.today);
                let entry = DiscoveredEntry {
                    task: candidate,
                    submission,
                    priority,
                };
                // The same work found again keeps its better place: an owner's
                // ask raises a day's band without changing its command.
                match known.get(&entry.submission.command) {
                    Some(&index) => {
                        let previous = &state.discovered[index];
                        if entry.priority.sort_key() < previous.priority.sort_key()
                            || (entry.priority == previous.priority
                                && entry.task.day_request != previous.task.day_request)
                        {
                            state.discovered[index] = entry;
                        }
                    }
                    None => {
                        known.insert(entry.submission.command.clone(), state.discovered.len());
                        state.discovered.push(entry);
                    }
                }
            }
            // Stable: discovery's own order breaks ties.
            state
                .discovered
                .sort_by_key(|entry| entry.priority.sort_key());
            let dispatches = take_ready(&mut state, selection);
            let changed = dispatches
                .iter()
                .map(|dispatch| dispatch.submission.partition.clone())
                .collect::<BTreeSet<_>>();
            let events = changed
                .iter()
                .map(|partition| queue_changed_event(&state, partition))
                .collect::<Vec<_>>();
            (dispatches, events)
        };
        for event in events {
            emit_queue_event(&self.inner.options.queue_sink, Some(event));
        }
        for dispatch in dispatches {
            start_dispatch(Arc::clone(&self.inner), dispatch);
        }
    }

    /// Whether any pending, queued, running or held task carries a reference
    /// that `matches`.
    pub fn any_reference(&self, matches: impl Fn(&str) -> bool) -> bool {
        let state = self.inner.state.lock().expect("queue state lock poisoned");
        state.taken_work().any(|(_, reference)| matches(reference))
            || state
                .discovered
                .iter()
                .any(|entry| matches(&entry.submission.reference))
    }

    pub fn set_ready(&self) {
        let selection = Selection::read(&self.inner);
        let (dispatches, events) = {
            let mut state = self.inner.state.lock().expect("queue state lock poisoned");
            if state.ready {
                return;
            }
            state.ready = true;
            if state.shutdown {
                return;
            }
            let pending = std::mem::take(&mut state.pending);
            let mut changed = BTreeSet::new();
            for submission in pending {
                changed.insert(submission.partition.clone());
                enqueue_locked(&mut state, submission);
            }
            let dispatches = take_ready(&mut state, selection);
            let events: Vec<_> = changed
                .iter()
                .map(|partition| queue_changed_event(&state, partition))
                .collect();
            (dispatches, events)
        };
        for event in events {
            emit_queue_event(&self.inner.options.queue_sink, Some(event));
        }
        for dispatch in dispatches {
            start_dispatch(Arc::clone(&self.inner), dispatch);
        }
    }

    /// Resume work held by the owner's processing window without disturbing
    /// shutdown or the queue's independent process-tree safety holds.
    pub fn resume_processing(&self) {
        let selection = Selection::read(&self.inner);
        let dispatches = {
            let mut state = self.inner.state.lock().expect("queue state");
            take_ready(&mut state, selection)
        };
        for dispatch in dispatches {
            start_dispatch(Arc::clone(&self.inner), dispatch);
        }
    }

    /// Pause new think/describe reservations under the same lock as admission.
    /// Existing work keeps running and can drain before a local-runtime swap.
    pub fn pause_local_analysis(&self) -> LocalAnalysisPause {
        let mut state = self.inner.state.lock().expect("queue state");
        state.local_analysis_pauses += 1;
        state.thinking_pauses += 1;
        LocalAnalysisPause {
            thinking_only: false,
            queue: self.clone(),
        }
    }

    /// The local analysis tasks and model checks currently running, held,
    /// pending, queued, or waiting in discovered backlog.
    pub(crate) fn local_work(&self) -> LocalWork {
        let state = self.inner.state.lock().expect("queue state");
        let running = state.running.values().map(|slot| &slot.command);
        let held = state
            .held
            .values()
            .map(|entry| &entry.dispatch.submission.command);
        let pending = state.pending.iter().map(|submission| &submission.command);
        let queued = state.queues.values().flatten().map(|entry| &entry.command);
        let discovered = state
            .discovered
            .iter()
            .map(|entry| &entry.submission.command);
        let mut work = LocalWork::None;
        for command in running
            .chain(held)
            .chain(pending)
            .chain(queued)
            .chain(discovered)
        {
            if is_due_check(command) {
                work = LocalWork::DueCheck;
            } else if is_local_analysis_command(command) || is_model_check(command) {
                return LocalWork::Other;
            }
        }
        work
    }

    pub(crate) fn due_check_running(&self) -> bool {
        let state = self.inner.state.lock().expect("queue state");
        let mut running = state.running.values();
        running.any(|slot| is_due_check(&slot.command))
    }

    /// Atomically close callable admission/reservation and cancel all unstarted
    /// references. Already reserved frames retain their old generation and must
    /// retire through `drain` before a restore can begin writing.
    pub fn pause_callable_work(&self) -> Result<CallableQueuePause, String> {
        if self.inner.callable_worker.is_none() {
            return Err("queue has no callable worker".into());
        }
        let _transition = self
            .inner
            .callable_transition
            .lock()
            .map_err(|_| "callable transition poisoned")?;
        let (generation, cancelled, events) = {
            let mut state = self.inner.state.lock().expect("queue state");
            state.callable_paused = true;
            state.callable_generation = state
                .callable_generation
                .checked_add(1)
                .ok_or("callable queue generation exhausted")?;
            let generation = state.callable_generation;
            // Discovery's ranking is only advice; the next pass rebuilds it.
            state.discovered.clear();
            let mut cancelled = Vec::new();
            let mut changed = BTreeSet::new();
            for submission in std::mem::take(&mut state.pending) {
                changed.insert(submission.partition.clone());
                cancelled.push(Dispatch {
                    generation,
                    sources: vec![submission.clone()],
                    references: vec![submission.reference.clone()],
                    submission,
                    priority: WorkPriority::default(),
                    daily_catchup_admission: None,
                    preflight: None,
                    day_request: None,
                });
            }
            for (partition, entries) in std::mem::take(&mut state.queues) {
                changed.insert(partition.clone());
                for entry in entries {
                    cancelled.push(Dispatch {
                        generation,
                        sources: entry.sources,
                        priority: WorkPriority::default(),
                        submission: Submission {
                            discovered: false,
                            partition: partition.clone(),
                            cap: entry.cap,
                            reference: entry.references[0].clone(),
                            command: entry.command,
                            day: entry.day,
                            scheduler_name: entry.scheduler_name,
                            daily_catchup_provenance: entry.daily_catchup_provenance,
                            priority: entry.priority,
                        },
                        references: entry.references,
                        daily_catchup_admission: None,
                        preflight: None,
                        day_request: None,
                    });
                }
            }
            for worker in self
                .inner
                .callable_workers
                .lock()
                .expect("callable workers")
                .iter()
            {
                worker
                    .stop_flag
                    .store(true, std::sync::atomic::Ordering::Release);
            }
            // Cancellation publications themselves belong to this drain.
            state.callable_dispatch_frames += 1;
            let events = changed
                .iter()
                .map(|p| queue_changed_event(&state, p))
                .collect::<Vec<_>>();
            (generation, cancelled, events)
        };
        let _frame = CallableDispatchFrame(Arc::clone(&self.inner));
        for dispatch in cancelled {
            record_completion(&self.inner, &dispatch, -15, "cancelled".to_owned());
        }
        for event in events {
            emit_queue_event(&self.inner.options.queue_sink, Some(event));
        }
        Ok(CallableQueuePause {
            queue: self.clone(),
            generation,
        })
    }

    pub fn enforce_deadlines(&self, now: Instant) {
        let (has_held, has_queue_hold) = {
            let state = self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
            (!state.held.is_empty(), state.queue_hold.is_some())
        };

        if (has_held || has_queue_hold)
            && self
                .inner
                .recovery_in_progress
                .compare_exchange(
                    false,
                    true,
                    std::sync::atomic::Ordering::SeqCst,
                    std::sync::atomic::Ordering::SeqCst,
                )
                .is_ok()
        {
            struct RecoveryGuard<'a>(&'a std::sync::atomic::AtomicBool);
            impl Drop for RecoveryGuard<'_> {
                fn drop(&mut self) {
                    self.0.store(false, std::sync::atomic::Ordering::SeqCst);
                }
            }
            let _guard = RecoveryGuard(&self.inner.recovery_in_progress);

            let _ = catch_unwind(AssertUnwindSafe(|| {
                let observer = self
                    .inner
                    .tree_observer
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .clone();

                let durable = self.inner.options.journal_root.is_absolute();

                // 1. If has_queue_hold on durable journal: try to clear queue-wide hold
                if has_queue_hold && durable {
                    let boot = self.inner.get_or_read_boot_identity(&*observer);
                    let sup = self.inner.get_or_read_supervisor_identity(&*observer);

                    if let Some(supervisor) = sup {
                        let current_scope = crate::queue_hold_store::format_scope_dir_name(
                            boot.as_deref(),
                            &supervisor,
                        );
                        let in_flight_dir = crate::queue_hold_store::in_flight_directory(
                            &self.inner.options.journal_root,
                        );
                        let lanes_in_use: BTreeSet<_> = {
                            let state = self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                            state.running.keys().cloned().collect()
                        };
                        let mut new_records = Vec::new();

                        // No folder means no records, unless the whole journal is
                        // out of reach.
                        let listing = read_dir_if_there(&in_flight_dir).or_else(|| {
                            let gone = !self.inner.options.journal_root.is_dir();
                            gone.then(|| Err(io::ErrorKind::NotFound.into()))
                        });
                        let mut list_ok = !matches!(listing, Some(Err(_)));
                        if let Some(Ok(scopes)) = listing {
                            for scope_entry in scopes {
                                let Ok(scope_entry) = scope_entry else {
                                    list_ok = false;
                                    break;
                                };
                                let scope_path = scope_entry.path();
                                let scope_name =
                                    scope_entry.file_name().to_string_lossy().to_string();
                                if crate::queue_hold_store::is_publication_candidate_name(
                                    std::ffi::OsStr::new(&scope_name),
                                ) || scope_name.starts_with('.')
                                {
                                    continue;
                                }
                                match is_folder(&scope_path) {
                                    Ok(true) => {}
                                    Ok(false) => continue,
                                    Err(_) => {
                                        list_ok = false;
                                        break;
                                    }
                                }
                                let parsed_scope =
                                    crate::queue_hold_store::parse_scope_dir_name(&scope_name);
                                let boot_id =
                                    parsed_scope.as_ref().and_then(|s| s.boot_id_hex.clone());
                                let supervisor_id = parsed_scope.as_ref().map(|s| s.supervisor);

                                match std::fs::read_dir(&scope_path) {
                                    Err(_) => {
                                        list_ok = false;
                                        break;
                                    }
                                    Ok(entries) => {
                                        for entry in entries {
                                            let Ok(entry) = entry else {
                                                list_ok = false;
                                                break;
                                            };
                                            let file_name =
                                                entry.file_name().to_string_lossy().to_string();
                                            if crate::queue_hold_store::is_publication_candidate_name(
                                                std::ffi::OsStr::new(&file_name),
                                            ) || file_name.starts_with('.')
                                            {
                                                continue;
                                            }
                                            if !file_name.ends_with(".json") {
                                                continue;
                                            }
                                            let file_stem = file_name
                                                .strip_suffix(".json")
                                                .unwrap_or(&file_name);
                                            let partition_name =
                                                crate::queue_hold_store::hex_decode(file_stem)
                                                    .and_then(|bytes| String::from_utf8(bytes).ok())
                                                    .unwrap_or_else(|| file_stem.to_owned());
                                            let partition = Partition::new(&partition_name);

                                            let rec_state = if entry.path().is_dir() {
                                                PersistedRecordState {
                                                    scope: scope_name.clone(),
                                                    hold_id: String::new(),
                                                    references: vec![partition_name.clone()],
                                                    command: vec![],
                                                    day: None,
                                                    scheduler_name: None,
                                                    root: None,
                                                    boot_id: boot_id.clone(),
                                                    supervisor_id,
                                                    owner_uid: 0,
                                                    bound_identities: Vec::new(),
                                                    bound_first_terminate_at: BTreeMap::new(),
                                                    reasons: vec![ReasonCode::RecordUnreadable],
                                                    exit_code: None,
                                                    termination_error: None,
                                                    snapshot_unavailable: false,
                                                    created_unix: unix_seconds(),
                                                    root_signalled: false,
                                                    record_unreadable: true,
                                                    root_unknown: false,
                                                }
                                            } else {
                                                match crate::queue_hold_store::read_in_flight_record(
                                                    &entry.path(),
                                                ) {
                                                    Ok(rec) => {
                                                        let is_intent_unknown_root = rec.phase
                                                            == "intent"
                                                            && rec.root.is_none()
                                                            && rec.exit_code.is_none();
                                                        let (reasons, root_unknown) =
                                                            if is_intent_unknown_root {
                                                                (
                                                                    vec![ReasonCode::RootUnknown],
                                                                    true,
                                                                )
                                                            } else if rec.reasons.is_empty() {
                                                                (
                                                                    vec![
                                                                        ReasonCode::UnprovenAtStart,
                                                                    ],
                                                                    false,
                                                                )
                                                            } else {
                                                                (rec.reasons, false)
                                                            };
                                                        let bound_identities = rec
                                                            .bound
                                                            .into_iter()
                                                            .map(|b| LaunchedProcessIdentity {
                                                                instance: ProcessInstance {
                                                                    pid: b.pid,
                                                                    birth: b.birth,
                                                                },
                                                                uid: b.uid,
                                                            })
                                                            .collect();
                                                        PersistedRecordState {
                                                            scope: scope_name.clone(),
                                                            hold_id: rec.hold_id,
                                                            references: rec.references,
                                                            command: rec.command,
                                                            day: rec.day,
                                                            scheduler_name: rec.scheduler_name,
                                                            root: rec.root,
                                                            boot_id: boot_id.clone(),
                                                            supervisor_id,
                                                            owner_uid: rec.uid,
                                                            bound_identities,
                                                            bound_first_terminate_at: BTreeMap::new(
                                                            ),
                                                            reasons,
                                                            exit_code: rec.exit_code,
                                                            termination_error: rec
                                                                .termination_error,
                                                            snapshot_unavailable: rec
                                                                .snapshot_unavailable,
                                                            created_unix: rec.created_unix,
                                                            root_signalled: false,
                                                            record_unreadable: false,
                                                            root_unknown,
                                                        }
                                                    }
                                                    // It left after the folder was listed.
                                                    Err(error)
                                                        if error.kind()
                                                            == io::ErrorKind::NotFound =>
                                                    {
                                                        continue;
                                                    }
                                                    Err(_) => PersistedRecordState {
                                                        scope: scope_name.clone(),
                                                        hold_id: String::new(),
                                                        references: vec![partition_name.clone()],
                                                        command: vec![],
                                                        day: None,
                                                        scheduler_name: None,
                                                        root: None,
                                                        boot_id: boot_id.clone(),
                                                        supervisor_id,
                                                        owner_uid: 0,
                                                        bound_identities: Vec::new(),
                                                        bound_first_terminate_at: BTreeMap::new(),
                                                        reasons: vec![ReasonCode::RecordUnreadable],
                                                        exit_code: None,
                                                        termination_error: None,
                                                        snapshot_unavailable: false,
                                                        created_unix: unix_seconds(),
                                                        root_signalled: false,
                                                        record_unreadable: true,
                                                        root_unknown: false,
                                                    },
                                                }
                                            };
                                            new_records.push((partition, rec_state));
                                        }
                                    }
                                }
                            }
                        }

                        if list_ok {
                            let scope_dir = in_flight_dir.join(&current_scope);
                            let _ = std::fs::create_dir_all(&scope_dir);
                            let probe_path = scope_dir.join(".tmp_hold_probe_1.tmp");
                            let probe_ok = crate::queue_hold_store::write_in_flight_record(
                                &probe_path,
                                &crate::queue_hold_store::InFlightRecord {
                                    phase: "intent".to_owned(),
                                    hold_id: String::new(),
                                    partition: String::new(),
                                    references: Vec::new(),
                                    command: Vec::new(),
                                    day: None,
                                    scheduler_name: None,
                                    uid: 0,
                                    created_unix: 0,
                                    root: None,
                                    group_id: None,
                                    bound: Vec::new(),
                                    exit_code: None,
                                    reasons: Vec::new(),
                                    termination_error: None,
                                    snapshot_unavailable: false,
                                    held: false,
                                },
                            )
                            .is_ok()
                                && std::fs::remove_file(&probe_path).is_ok();

                            if probe_ok {
                                let selection = Selection::read(&self.inner);
                                let dispatches = {
                                    let mut state =
                                        self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                                    take_in_records(
                                        &mut state,
                                        &self.inner,
                                        &lanes_in_use,
                                        new_records,
                                    );
                                    state.queue_hold = None;
                                    take_ready(&mut state, selection)
                                };
                                for dispatch in dispatches {
                                    start_dispatch(Arc::clone(&self.inner), dispatch);
                                }
                            }
                        }
                    }
                }

                // 2. Evaluate held partitions
                let mut held_snapshot = {
                    let state = self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                    state
                        .held
                        .iter()
                        .map(|(p, h)| {
                            let in_flight = state
                                .termination_attempts
                                .by_reference
                                .contains_key(&h.dispatch.submission.reference);
                            (
                                p.clone(),
                                h.dispatch.clone(),
                                h.process.clone(),
                                h.owner_uid,
                                h.bound_identities.clone(),
                                h.bound_first_terminate_at.clone(),
                                h.reasons.clone(),
                                h.exit_code,
                                h.termination_error.clone(),
                                h.snapshot_unavailable,
                                h.persisted,
                                h.records.clone(),
                                in_flight,
                            )
                        })
                        .collect::<Vec<_>>()
                };

                for (
                    partition,
                    dispatch,
                    proc_handle,
                    owner_uid,
                    bound_identities,
                    mut bound_first_terminate_at,
                    _reasons,
                    exit_code,
                    termination_error,
                    snapshot_unavailable,
                    _persisted,
                    records,
                    in_flight,
                ) in held_snapshot.drain(..)
                {
                    if in_flight {
                        continue;
                    }

                    if let Some(proc_handle) = &proc_handle {
                        #[cfg(any(unix, test))]
                        {
                            self.inner
                                .recovery_reap_attempts
                                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        }
                        #[cfg(any(windows, test))]
                        {
                            self.inner
                                .recovery_quiescence_attempts
                                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        }

                        // The guard ends with this block: observing takes the
                        // same lock again.
                        {
                            let proc = match proc_handle.try_lock() {
                                Ok(guard) => guard,
                                Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner(),
                                Err(std::sync::TryLockError::WouldBlock) => {
                                    continue;
                                }
                            };
                            // Only `poll` needs the guard mutable.
                            #[cfg(any(unix, test))]
                            {
                                let mut proc = proc;
                                let _ = proc.poll();
                            }
                            #[cfg(all(windows, not(test)))]
                            {
                                let _ = proc.is_quiescent();
                            }
                        }
                        #[cfg(test)]
                        {
                            let _ = observer.job_quiescent();
                        }

                        let obs = collect_observations(
                            &*observer,
                            Some(proc_handle),
                            owner_uid,
                            &bound_identities,
                        );

                        if let (
                            PlatformObservations::Unix {
                                root: RootObservation::SameLive { .. },
                                ..
                            },
                            proc_handle,
                        ) = (&obs, proc_handle.clone())
                        {
                            let attempt = {
                                let mut state =
                                    self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                                if let Some(token) = state
                                    .termination_attempts
                                    .begin(&dispatch.submission.reference)
                                {
                                    Some((
                                        dispatch.submission.reference.clone(),
                                        token,
                                        proc_handle,
                                    ))
                                } else {
                                    None
                                }
                            };
                            if let Some((reference, token, process)) = attempt {
                                start_termination(
                                    Arc::clone(&self.inner),
                                    reference,
                                    token,
                                    process,
                                    CAP_TERMINATION_TIMEOUT,
                                );
                            }
                        }

                        for ident in &bound_identities {
                            let verdict = observer.observe(&ident.instance);
                            if let InstanceVerdict::SameLive { .. } = verdict {
                                match bound_first_terminate_at.entry(ident.instance.pid) {
                                    std::collections::btree_map::Entry::Occupied(entry) => {
                                        if now.saturating_duration_since(*entry.get())
                                            >= CAP_TERMINATION_TIMEOUT
                                        {
                                            let _ = observer
                                                .signal_exact(ident.instance, SignalKind::Kill);
                                        }
                                    }
                                    std::collections::btree_map::Entry::Vacant(entry) => {
                                        let _ = observer
                                            .signal_exact(ident.instance, SignalKind::Terminate);
                                        // Kept across visits, or a visit a second
                                        // would never reach the timeout.
                                        entry.insert(now);
                                    }
                                }
                            }
                        }

                        let proof = evaluate_hold_proof(obs, HoldPrelude::default());
                        match proof {
                            HoldProof::Proven { basis } => {
                                {
                                    let mut state =
                                        self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                                    state.held.remove(&partition);
                                }
                                for rec in &records {
                                    let record_path =
                                        crate::queue_hold_store::partition_record_path(
                                            &self.inner.options.journal_root,
                                            &rec.scope,
                                            &partition,
                                        );
                                    let _ = std::fs::remove_file(&record_path);
                                    let audit_record = crate::queue_hold_store::HoldAuditRecord {
                                        event: "released".to_owned(),
                                        hold_id: rec.hold_id.clone(),
                                        partition: partition.as_str().to_owned(),
                                        references: rec.references.clone(),
                                        reasons: rec.reasons.clone(),
                                        termination_error: rec.termination_error.clone(),
                                        snapshot_unavailable: rec.snapshot_unavailable,
                                        basis: Some(basis),
                                    };
                                    let _ = crate::queue_hold_store::append_hold_audit(
                                        &self.inner.options.journal_root,
                                        &audit_record,
                                    );
                                }
                                log_proven_warn_if_needed(
                                    &partition,
                                    &dispatch.submission.reference,
                                    &[],
                                    termination_error.as_deref(),
                                    snapshot_unavailable,
                                );
                                record_completion(
                                    &self.inner,
                                    &dispatch,
                                    exit_code,
                                    exit_status_for_code(exit_code).to_owned(),
                                );
                                let next = finish_worker(
                                    &self.inner,
                                    &partition,
                                    &dispatch.submission.reference,
                                );
                                for next in next {
                                    start_dispatch(Arc::clone(&self.inner), next);
                                }
                            }
                            HoldProof::Unproven { reasons } => {
                                let mut state =
                                    self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                                if let Some(held_entry) = state.held.get_mut(&partition) {
                                    held_entry.reasons = reasons;
                                    held_entry.bound_first_terminate_at = bound_first_terminate_at;
                                }
                            }
                        }
                    } else {
                        // Handle-less hold (loaded across restart)
                        let mut unproven_records = Vec::new();
                        let cur_boot = self.inner.get_or_read_boot_identity(&*observer);

                        for mut rec in records {
                            let reboot = if let (Some(cur), Some(held_hex)) =
                                (cur_boot.as_deref(), rec.boot_id.as_deref())
                            {
                                let cur_hex =
                                    crate::queue_hold_store::hex_encode(cur.trim().as_bytes());
                                cur_hex != held_hex
                            } else {
                                false
                            };

                            #[cfg(windows)]
                            let sup_verdict =
                                rec.supervisor_id.as_ref().map(|sup| observer.observe(sup));
                            #[cfg(not(windows))]
                            let sup_verdict = None;

                            #[cfg(windows)]
                            let platform_windows = true;
                            #[cfg(not(windows))]
                            let platform_windows = false;

                            let prelude = HoldPrelude {
                                worker_ended_without_proof: false,
                                reboot,
                                supervisor_verdict: sup_verdict,
                                platform_windows,
                                root_unknown: rec.root_unknown,
                                record_unreadable: rec.record_unreadable,
                            };

                            if !reboot
                                && !(platform_windows
                                    && matches!(
                                        sup_verdict,
                                        Some(InstanceVerdict::NotSameOrExited)
                                    ))
                                && !rec.root_unknown
                                && !rec.record_unreadable
                                && let Some(root_instance) = &rec.root
                            {
                                let root_verdict = observer.observe(root_instance);
                                if let InstanceVerdict::SameLive { .. } = root_verdict {
                                    if !rec.root_signalled {
                                        match observer.descendant_tree(root_instance, rec.owner_uid)
                                        {
                                            Ok(instances) => {
                                                for inst in instances {
                                                    if inst.pid != root_instance.pid
                                                        && !rec
                                                            .bound_identities
                                                            .iter()
                                                            .any(|b| b.instance.pid == inst.pid)
                                                    {
                                                        rec.bound_identities.push(
                                                            LaunchedProcessIdentity {
                                                                instance: inst,
                                                                uid: rec.owner_uid,
                                                            },
                                                        );
                                                    }
                                                }
                                            }
                                            Err(()) => {
                                                rec.snapshot_unavailable = true;
                                            }
                                        }
                                        let _ = observer
                                            .signal_exact(*root_instance, SignalKind::Terminate);
                                        rec.bound_first_terminate_at.insert(root_instance.pid, now);
                                        rec.root_signalled = true;
                                    } else if let Some(first_term) =
                                        rec.bound_first_terminate_at.get(&root_instance.pid)
                                        && now.saturating_duration_since(*first_term)
                                            >= CAP_TERMINATION_TIMEOUT
                                    {
                                        let _ =
                                            observer.signal_exact(*root_instance, SignalKind::Kill);
                                    }
                                }

                                for ident in &rec.bound_identities {
                                    let verdict = observer.observe(&ident.instance);
                                    if let InstanceVerdict::SameLive { .. } = verdict {
                                        match rec.bound_first_terminate_at.entry(ident.instance.pid)
                                        {
                                            std::collections::btree_map::Entry::Occupied(entry) => {
                                                if now.saturating_duration_since(*entry.get())
                                                    >= CAP_TERMINATION_TIMEOUT
                                                {
                                                    let _ = observer.signal_exact(
                                                        ident.instance,
                                                        SignalKind::Kill,
                                                    );
                                                }
                                            }
                                            std::collections::btree_map::Entry::Vacant(entry) => {
                                                let _ = observer.signal_exact(
                                                    ident.instance,
                                                    SignalKind::Terminate,
                                                );
                                                entry.insert(now);
                                            }
                                        }
                                    }
                                }
                            }

                            #[cfg(unix)]
                            let obs = {
                                let (root_obs, group_id) = if let Some(root_instance) = &rec.root {
                                    let verdict = observer.observe(root_instance);
                                    let owner = observer.process_owner(root_instance.pid);
                                    let verdict =
                                        verdict_after_owner_recheck(verdict, owner, rec.owner_uid);
                                    let root = match verdict {
                                        InstanceVerdict::SameLive { .. } => {
                                            RootObservation::SameLive {
                                                birth: root_instance.birth,
                                            }
                                        }
                                        InstanceVerdict::NotSameOrExited => RootObservation::Gone {
                                            birth_verifiable: root_instance.birth.is_verifiable(),
                                            birth: Some(root_instance.birth),
                                        },
                                        InstanceVerdict::Unverifiable => {
                                            RootObservation::Unverifiable {
                                                birth_verifiable: root_instance
                                                    .birth
                                                    .is_verifiable(),
                                                birth: Some(root_instance.birth),
                                            }
                                        }
                                    };
                                    (root, root_instance.pid)
                                } else {
                                    (
                                        RootObservation::Gone {
                                            birth_verifiable: false,
                                            birth: None,
                                        },
                                        0,
                                    )
                                };

                                let mut bound = Vec::new();
                                for ident in &rec.bound_identities {
                                    let v = observer.observe(&ident.instance);
                                    let owner = observer.process_owner(ident.instance.pid);
                                    let v = verdict_after_owner_recheck(v, owner, rec.owner_uid);
                                    bound.push(v);
                                }

                                let census = observer.census_group(group_id as i32, None);
                                let group = match census {
                                    InstanceCensus::Incomplete(_) => GroupCensus::Incomplete,
                                    InstanceCensus::Complete(entries) => GroupCensus::Complete(
                                        entries
                                            .into_iter()
                                            .map(|e| GroupMember {
                                                pid: e.instance.pid,
                                                pgid: e.pgid,
                                                uid: e.uid,
                                                birth: e.instance.birth,
                                            })
                                            .collect(),
                                    ),
                                };

                                PlatformObservations::Unix {
                                    root: root_obs,
                                    bound,
                                    group,
                                    group_id,
                                    owner_uid: rec.owner_uid,
                                }
                            };

                            #[cfg(windows)]
                            let obs = {
                                let job = observer.job_quiescent().map_err(|_| ());
                                PlatformObservations::Windows { job }
                            };

                            let proof = evaluate_hold_proof(obs, prelude);
                            match proof {
                                HoldProof::Proven { basis } => {
                                    let record_path =
                                        crate::queue_hold_store::partition_record_path(
                                            &self.inner.options.journal_root,
                                            &rec.scope,
                                            &partition,
                                        );
                                    let _ = std::fs::remove_file(&record_path);
                                    let audit_record = crate::queue_hold_store::HoldAuditRecord {
                                        event: "released".to_owned(),
                                        hold_id: rec.hold_id.clone(),
                                        partition: partition.as_str().to_owned(),
                                        references: rec.references.clone(),
                                        reasons: rec.reasons.clone(),
                                        termination_error: rec.termination_error.clone(),
                                        snapshot_unavailable: rec.snapshot_unavailable,
                                        basis: Some(basis),
                                    };
                                    let _ = crate::queue_hold_store::append_hold_audit(
                                        &self.inner.options.journal_root,
                                        &audit_record,
                                    );
                                    for r in &rec.references {
                                        emit_queue_event(
                                            &self.inner.options.queue_sink,
                                            Some(TaskQueueEvent::Stopped {
                                                partition: partition.clone(),
                                                reference: r.clone(),
                                                command: rec.command.clone(),
                                                exit_code: rec.exit_code.unwrap_or(0),
                                            }),
                                        );
                                    }
                                }
                                HoldProof::Unproven { reasons } => {
                                    rec.reasons = reasons;
                                    unproven_records.push(rec);
                                }
                            }
                        }

                        if unproven_records.is_empty() {
                            {
                                let mut state =
                                    self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                                state.held.remove(&partition);
                            }
                            let next = finish_worker(
                                &self.inner,
                                &partition,
                                &dispatch.submission.reference,
                            );
                            for next in next {
                                start_dispatch(Arc::clone(&self.inner), next);
                            }
                        } else {
                            let mut state =
                                self.inner.state.lock().unwrap_or_else(|p| p.into_inner());
                            if let Some(held_entry) = state.held.get_mut(&partition) {
                                let mut merged_reasons = Vec::new();
                                for r in &unproven_records {
                                    for reason in &r.reasons {
                                        if !merged_reasons.contains(reason) {
                                            merged_reasons.push(*reason);
                                        }
                                    }
                                }
                                held_entry.reasons = merged_reasons;
                                held_entry.records = unproven_records;
                            }
                        }
                    }
                }
            }));
        }

        let snapshots = {
            let state = self.inner.state.lock().expect("queue state lock poisoned");
            state
                .active
                .iter()
                .map(|(reference, active)| DeadlineSnapshot {
                    reference: reference.clone(),
                    pid: active.pid,
                    started_at: active.started_at,
                    cap: active.cap,
                    timeout_marked: state.timeout_marked.contains(reference),
                    stopped_ticks: state.stopped_ticks.get(reference).copied().unwrap_or(0),
                })
                .collect::<Vec<_>>()
        };

        let mut proposal = DeadlineProposal::default();
        for snapshot in &snapshots {
            if now.saturating_duration_since(snapshot.started_at) > snapshot.cap {
                proposal.timeout_add.insert(snapshot.reference.clone());
                proposal.stopped_remove.insert(snapshot.reference.clone());
                proposal.terminate.insert(snapshot.reference.clone());
                continue;
            }
            if snapshot.timeout_marked {
                continue;
            }
            match self.inner.options.process_state_probe.state(snapshot.pid) {
                ProcessState::Stopped => {
                    let ticks = snapshot.stopped_ticks.saturating_add(1);
                    if ticks >= STOPPED_TICKS_THRESHOLD {
                        proposal.timeout_add.insert(snapshot.reference.clone());
                        proposal.stopped_remove.insert(snapshot.reference.clone());
                        proposal.terminate.insert(snapshot.reference.clone());
                    } else {
                        proposal
                            .stopped_set
                            .insert(snapshot.reference.clone(), ticks);
                    }
                }
                ProcessState::Other | ProcessState::Unknown => {
                    proposal.stopped_remove.insert(snapshot.reference.clone());
                }
            }
        }

        if let Some(hook) = &self.inner.options.before_deadline_commit {
            hook();
        }

        let attempts: Vec<TerminationAttempt> = {
            let mut state = self.inner.state.lock().expect("queue state lock poisoned");
            for reference in &proposal.stopped_remove {
                state.stopped_ticks.remove(reference);
            }
            for (reference, ticks) in proposal.stopped_set {
                if state.active.contains_key(&reference) {
                    state.stopped_ticks.insert(reference, ticks);
                }
            }
            for reference in proposal.timeout_add {
                if state.active.contains_key(&reference) {
                    state.timeout_marked.insert(reference);
                }
            }
            proposal
                .terminate
                .into_iter()
                .filter_map(|reference| {
                    let process = state.active.get(&reference)?.process.clone();
                    let token = state.termination_attempts.begin(&reference)?;
                    Some((reference, token, process))
                })
                .collect::<Vec<_>>()
        };
        for (reference, token, process) in attempts {
            start_termination(
                Arc::clone(&self.inner),
                reference,
                token,
                process,
                CAP_TERMINATION_TIMEOUT,
            );
        }
    }

    fn stop_callable_workers(&self) -> bool {
        let mut workers = self
            .inner
            .callable_workers
            .lock()
            .expect("callable workers lock poisoned");
        for entry in workers.iter() {
            entry
                .stop_flag
                .store(true, std::sync::atomic::Ordering::SeqCst);
        }
        // is_finished() reports the thread body, not completion of TLS teardown.
        // Only the observer's successful native join authorizes reclamation.
        workers.retain(|entry| !entry.joined.load(std::sync::atomic::Ordering::Acquire));
        !workers.is_empty() || self.callable_workers_failed()
    }

    pub fn callable_workers_failed(&self) -> bool {
        self.inner
            .callable_join_failed
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// Only an actual retirement owner may use this unbounded drain. Ordinary
    /// deadline shutdown retains live handles in the queue and reports pending.
    pub fn join_callable_workers(&self) -> Result<(), String> {
        // Concurrent Stop/recovery owners must both observe the actual join,
        // rather than one seeing an emptied registry while another still waits.
        let _join = self
            .inner
            .callable_join
            .lock()
            .map_err(|_| "callable join poisoned")?;
        let workers = {
            let mut workers = self
                .inner
                .callable_workers
                .lock()
                .map_err(|_| "callable workers lock poisoned")?;
            for entry in workers.iter() {
                entry
                    .stop_flag
                    .store(true, std::sync::atomic::Ordering::SeqCst);
            }
            std::mem::take(&mut *workers)
        };
        for entry in workers {
            if let Some(observer) = entry.observer
                && let Err(payload) = observer.join()
            {
                record_callable_panic(&self.inner, payload);
            }
            // Observer spawn failure leaves the original handle in this cell.
            let worker = entry
                .worker
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .take();
            if let Some(worker) = worker
                && let Err(payload) = worker.join()
            {
                record_callable_panic(&self.inner, payload);
            }
        }
        if self
            .inner
            .callable_join_failed
            .load(std::sync::atomic::Ordering::Acquire)
        {
            Err("callable worker failed to join".into())
        } else {
            Ok(())
        }
    }

    pub fn shutdown(&self) -> TaskQueueShutdownReport {
        self.shutdown_with_timeout(TASK_QUEUE_SHUTDOWN_TIMEOUT)
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> TaskQueueShutdownReport {
        let (active_count, snapshot, initial_forced): (usize, Vec<ShutdownSnapshot>, bool) = {
            let mut state = self.inner.state.lock().expect("queue state lock poisoned");
            state.shutdown = true;
            let mut active = state
                .active
                .iter()
                .map(|(reference, active)| (reference.clone(), Arc::clone(&active.process)))
                .collect::<Vec<_>>();
            for entry in state.held.values() {
                if let Some(process) = &entry.process {
                    active.push((
                        entry.dispatch.submission.reference.clone(),
                        Arc::clone(process),
                    ));
                }
            }
            let callable_active_count = self
                .inner
                .callable_workers
                .lock()
                .expect("callable workers lock poisoned")
                .len();
            let active_count = state.active.len() + state.held.len() + callable_active_count;
            let initial_forced = !state.held.is_empty();
            (active_count, active, initial_forced)
        };
        let callable_pending = self.stop_callable_workers();
        let mut threads = Vec::new();
        let references = snapshot
            .iter()
            .map(|(reference, _)| reference.clone())
            .collect::<Vec<_>>();
        for (_, process) in snapshot {
            if let Ok(handle) = thread::Builder::new().spawn(move || {
                matches!(
                    process
                        .lock()
                        .expect("managed process lock poisoned")
                        .terminate_exact(timeout),
                    Err(TerminationError::ParentGraceTimeout)
                )
            }) {
                threads.push(handle);
            }
        }
        let mut forced = initial_forced || callable_pending;
        for thread in threads {
            forced |= thread.join().unwrap_or(false);
        }
        let deadline = Instant::now() + timeout;
        let mut state = self.inner.state.lock().expect("queue state lock poisoned");
        while references
            .iter()
            .any(|reference| state.active.contains_key(reference))
        {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let (next, timeout) = self
                .inner
                .reaped
                .wait_timeout(state, remaining)
                .expect("queue state lock poisoned");
            state = next;
            if timeout.timed_out() {
                break;
            }
        }
        forced |= holds_any(&state, &references);
        TaskQueueShutdownReport {
            active_count,
            forced,
        }
    }

    pub fn shutdown_until(&self, deadline: Instant) -> TaskQueueShutdownReport {
        let (active_count, snapshot, initial_forced): (usize, Vec<ShutdownSnapshot>, bool) = {
            let mut state = self.inner.state.lock().expect("queue state lock poisoned");
            state.shutdown = true;
            state.stop_deadline = Some(deadline);
            let mut active = state
                .active
                .iter()
                .map(|(reference, active)| (reference.clone(), Arc::clone(&active.process)))
                .collect::<Vec<_>>();
            for entry in state.held.values() {
                if let Some(process) = &entry.process {
                    active.push((
                        entry.dispatch.submission.reference.clone(),
                        Arc::clone(process),
                    ));
                }
            }
            let callable_active_count = self
                .inner
                .callable_workers
                .lock()
                .expect("callable workers lock poisoned")
                .len();
            let active_count = state.active.len() + state.held.len() + callable_active_count;
            let initial_forced = !state.held.is_empty();
            (active_count, active, initial_forced)
        };
        let callable_pending = self.stop_callable_workers();
        let references = snapshot
            .iter()
            .map(|(reference, _)| reference.clone())
            .collect::<Vec<_>>();
        let (completed_send, completed_receive) = std::sync::mpsc::channel();
        let mut forced = initial_forced || callable_pending;
        for (_, process) in snapshot {
            if Instant::now() >= deadline {
                forced = true;
                break;
            }
            let completed_send = completed_send.clone();
            if thread::Builder::new()
                .spawn(move || {
                    let mut process = process.lock().expect("managed process lock poisoned");
                    let forced = process.terminate_exact_until(deadline).is_err()
                        || !process.cleanup_until(deadline);
                    if forced {
                        process.detach_after_bounded_shutdown();
                    }
                    let _ = completed_send.send(forced);
                })
                .is_err()
            {
                forced = true;
            }
        }
        drop(completed_send);

        for _ in 0..active_count {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                forced = true;
                break;
            }
            match completed_receive.recv_timeout(remaining) {
                Ok(worker_forced) => forced |= worker_forced,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    forced = true;
                    break;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    forced = true;
                    break;
                }
            }
        }

        let mut state = self.inner.state.lock().expect("queue state lock poisoned");
        while state.desktop_launches != 0
            || references
                .iter()
                .any(|reference| state.active.contains_key(reference))
        {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                forced = true;
                break;
            }
            let (next, timeout) = self
                .inner
                .reaped
                .wait_timeout(state, remaining)
                .expect("queue state lock poisoned");
            state = next;
            if timeout.timed_out() {
                forced = true;
                break;
            }
        }
        // A child still launching at the snapshot can leave a new hold.
        forced |= !state.held.is_empty() || state.queue_hold.is_some();
        TaskQueueShutdownReport {
            active_count,
            forced,
        }
    }

    /// Read bounded daily state without waiting for its lock or changing work.
    /// Normal producers can briefly wait behind this copy. Callers must still
    /// validate root, Stop and policy after unlock; the result reserves nothing.
    pub fn try_read_daily(&self) -> Result<DailyQueueRead, &'static str> {
        let read_started = Instant::now();
        let daily = Partition::new("daily");
        let probe = crate::partition::canonical_journal_command(["think"]);
        let mut queued = Vec::with_capacity(DAILY_OBSERVATION_LIMIT);
        let state = self
            .inner
            .state
            .try_lock()
            .map_err(|_| "queue_observation_busy_or_poisoned")?;
        if !state.ready || !state.pending.is_empty() {
            return Err("queue_observation_pre_ready");
        }
        if state.shutdown {
            return Err("queue_observation_shutdown");
        }
        if state.running.len() > DAILY_OBSERVATION_LIMIT
            || state.active.len() > DAILY_OBSERVATION_LIMIT
            || state.held.len() > DAILY_OBSERVATION_LIMIT
            || state.queues.len() > 128
            || state
                .queues
                .get(&daily)
                .is_some_and(|rows| rows.len() > DAILY_OBSERVATION_LIMIT)
        {
            return Err("queue_observation_capacity");
        }
        let mut index_conflict = false;
        for (partition, slot) in &state.running {
            if partition.as_str().len() > 64
                || slot.reference.len() > 96
                || !bounded_observation_command(&slot.command)
                || crate::partition::partition_for(&slot.command) != *partition
            {
                return Err("queue_observation_ambiguous");
            }
            index_conflict |= index_daily_pair_conflicts(&probe, &slot.command);
        }
        // Bound strings before comparisons; unknown active ownership cannot
        // look like an idle lane or borrow another command's reservation.
        for (reference, active) in &state.active {
            if reference.len() > 96
                || active.partition.as_str().len() > 64
                || !bounded_observation_command(&active.command)
                || !state.running.get(&active.partition).is_some_and(|slot| {
                    &slot.reference == reference && slot.command == active.command
                })
            {
                return Err("queue_observation_ambiguous");
            }
        }
        if let Some(rows) = state.queues.get(&daily) {
            for row in rows {
                queued.push(
                    DailyQueueWork::project(
                        row.day.as_deref(),
                        &row.command,
                        &row.references,
                        row.scheduler_name.as_deref(),
                    )
                    .ok_or("queue_observation_ambiguous")?,
                );
            }
        }
        let slot = state
            .running
            .get(&daily)
            .map(|slot| {
                DailyQueueWork::project(
                    slot.command.get(4).map(String::as_str),
                    &slot.command,
                    std::slice::from_ref(&slot.reference),
                    None,
                )
                .ok_or("queue_observation_ambiguous")
            })
            .transpose()?;
        let (ready, shutdown, global_hold, held, running_or_reserved) = (
            state.ready,
            state.shutdown,
            state.queue_hold.is_some(),
            state.held.contains_key(&daily),
            state.running.contains_key(&daily),
        );
        drop(state);
        Ok(DailyQueueRead {
            read_started,
            read_finished: Instant::now(),
            ready,
            shutdown,
            global_hold,
            held,
            running_or_reserved,
            slot,
            index_conflict,
            queued,
        })
    }

    pub fn collect_status_snapshot(&self, now: Instant) -> TaskQueueStatusSnapshot {
        let state = self.inner.state.lock().expect("queue state lock poisoned");
        let tasks = state
            .active
            .iter()
            .map(|(reference, active)| {
                let duration_seconds = now.saturating_duration_since(active.started_at).as_secs();
                let cap_seconds = active.cap.as_secs();
                let (slow, stuck) = task_status_flags(duration_seconds, cap_seconds);
                TaskStatus {
                    partition: active.partition.clone(),
                    reference: reference.clone(),
                    command: active.command.clone(),
                    duration_seconds,
                    cap_seconds,
                    slow,
                    stuck,
                }
            })
            .collect();
        let recent_tasks = state.history.iter().cloned().collect();
        let mut queues = state
            .queues
            .iter()
            .filter(|(_, queue)| !queue.is_empty())
            .map(|(partition, queue)| (partition.as_str().to_owned(), queue.len()))
            .collect::<BTreeMap<_, _>>();
        if !state.pending.is_empty() {
            queues.insert("pending".to_owned(), state.pending.len());
        }
        let held = state
            .held
            .iter()
            .map(|(partition, entry)| {
                let mut reasons = Vec::new();
                for r in &entry.reasons {
                    if !reasons.contains(r) {
                        reasons.push(*r);
                    }
                }
                HeldPartitionStatus {
                    partition: partition.clone(),
                    reference: entry.dispatch.submission.reference.clone(),
                    references: entry.dispatch.references.clone(),
                    command: entry.dispatch.submission.command.clone(),
                    reasons,
                    termination_error: entry.termination_error.clone(),
                    snapshot_unavailable: entry.snapshot_unavailable,
                    persisted: entry.persisted,
                    held_since_unix: entry.first_held_at_unix,
                }
            })
            .collect();
        let queue_hold = state.queue_hold.clone();
        let thinking_retry_at_ms = thinking_retry_deadline(&state)
            .filter(|at| *at > SystemTime::now() && !thinking_taken(&state))
            .and_then(|at| at.duration_since(SystemTime::UNIX_EPOCH).ok())
            .and_then(|d| u64::try_from(d.as_millis()).ok());
        TaskQueueStatusSnapshot {
            thinking_retry_at_ms,
            tasks,
            recent_tasks,
            queues,
            held,
            queue_hold,
        }
    }

    pub fn collect_task_status(&self, now: Instant) -> Vec<TaskStatus> {
        self.collect_status_snapshot(now).tasks
    }

    pub fn collect_queue_counts(&self) -> BTreeMap<String, usize> {
        self.collect_status_snapshot(Instant::now()).queues
    }

    pub fn active_process_handles(&self) -> Vec<ActiveProcessHandle> {
        let state = self.inner.state.lock().expect("queue state lock poisoned");
        state
            .active
            .iter()
            .map(|(reference, active)| ActiveProcessHandle {
                reference: reference.clone(),
                process: Arc::clone(&active.process),
            })
            .collect()
    }

    pub fn history(&self) -> Vec<TaskHistoryRecord> {
        self.collect_status_snapshot(Instant::now()).recent_tasks
    }

    /// Owner day requests that already failed during the current outage.
    pub fn failed_day_requests(&self) -> FailedDayRequests {
        let state = self.inner.state.lock().expect("queue state");
        if thinking_failing_since(&state).is_some() {
            FailedDayRequests(Some(state.recovery.failed_days.clone()))
        } else {
            FailedDayRequests::default()
        }
    }

    pub fn thinking_failing_since(&self) -> Option<SystemTime> {
        thinking_failing_since(&self.inner.state.lock().expect("queue state lock poisoned"))
    }

    #[cfg(any(unix, test))]
    #[allow(dead_code)]
    pub(crate) fn recovery_reap_attempts(&self) -> usize {
        self.inner
            .recovery_reap_attempts
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    #[cfg(any(windows, test))]
    #[allow(dead_code)]
    pub(crate) fn recovery_quiescence_attempts(&self) -> usize {
        self.inner
            .recovery_quiescence_attempts
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    #[cfg(test)]
    pub(crate) fn set_tree_observer(&self, observer: Arc<dyn TreeObserver>) {
        *self
            .inner
            .tree_observer
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = observer;
    }

    #[cfg(all(test, unix))]
    pub(crate) fn set_held_persist_hook(&self, hook: Option<Arc<dyn Fn() + Send + Sync>>) {
        self.inner.set_held_persist_hook(hook);
    }

    #[cfg(test)]
    fn set_worker_spawner(&self, spawner: QueueProcessSpawner) {
        *self
            .inner
            .worker_spawner
            .lock()
            .expect("queue worker spawner lock poisoned") = spawner;
    }

    #[cfg(test)]
    fn set_worker_thread_spawner(&self, spawner: WorkerThreadSpawner) {
        *self
            .inner
            .worker_thread_spawner
            .lock()
            .expect("queue worker-thread spawner lock poisoned") = spawner;
    }

    #[cfg(test)]
    fn set_catchup_admission_capability(&self, capability: CatchupAdmissionCapability) {
        *self
            .inner
            .catchup_admission_capability
            .lock()
            .expect("queue catchup-admission capability lock poisoned") = capability;
    }

    #[cfg(test)]
    fn join_test_workers(&self, expected: usize, timeout: Duration) -> Result<(), String> {
        let deadline = Instant::now() + timeout;
        let mut handles = self
            .inner
            .worker_threads
            .lock()
            .expect("queue worker registry lock poisoned");
        while handles.len() < expected {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(format!(
                    "timed out waiting for {expected} queue workers; observed {}",
                    handles.len()
                ));
            }
            let (next, wait) = self
                .inner
                .worker_threads_changed
                .wait_timeout(handles, remaining)
                .expect("queue worker registry lock poisoned");
            handles = next;
            if wait.timed_out() && handles.len() < expected {
                return Err(format!(
                    "timed out waiting for {expected} queue workers; observed {}",
                    handles.len()
                ));
            }
        }
        let worker_handles = handles.drain(..expected).collect::<Vec<_>>();
        drop(handles);
        for handle in worker_handles {
            handle
                .join()
                .map_err(|_| "queue worker panicked".to_owned())?;
        }
        Ok(())
    }
}

fn task_status_flags(duration_seconds: u64, cap_seconds: u64) -> (bool, bool) {
    (
        (duration_seconds as u128) * 4 >= (cap_seconds as u128) * 3,
        duration_seconds > cap_seconds,
    )
}

/// The breaker belongs to the execution queue. Its lifetime is one consecutive
/// run of failed thinking, independent of the bounded diagnostic history.
#[derive(Default)]
struct ThinkingRecovery {
    failures: usize,
    last_failure: Option<SystemTime>,
    failed_days: Arc<BTreeMap<String, Arc<str>>>,
}

/// At most one failed request per day in the current run. Discovery takes a
/// cheap immutable snapshot when choosing among days; dispatch uses live state.
#[derive(Clone, Default)]
pub struct FailedDayRequests(Option<Arc<BTreeMap<String, Arc<str>>>>);

impl FailedDayRequests {
    /// A pass cut at capacity can reuse its shortlist until the set of
    /// requests tried during the outage changes.
    pub fn same_outage(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }

    pub fn contains(&self, day: &str, id: &str) -> bool {
        self.0
            .as_ref()
            .and_then(|days| days.get(day))
            .is_some_and(|failed| failed.as_ref() == id)
    }

    fn tried(&self, task: &DiscoveredTask) -> Option<bool> {
        Some(self.contains(task.request.day.as_deref()?, task.day_request.as_deref()?))
    }

    /// Keep the best source-ranked candidates. At the cut an untried owner
    /// request may displace a failed owner retry, newest untried first.
    pub fn truncate(&self, candidates: &mut Vec<DiscoveredTask>, limit: usize) {
        if self.0.is_none() || candidates.len() <= limit {
            candidates.truncate(limit);
            return;
        }
        // Only owner slots can change hands. First reserve one representative
        // per untried request, then fill remaining owner slots in source order.
        let mut slots = candidates[..limit]
            .iter()
            .filter(|t| t.day_request.is_some())
            .count();
        let mut seen = BTreeSet::new();
        let mut keep = BTreeSet::new();
        for (i, task) in candidates.iter().enumerate() {
            if slots == 0 {
                break;
            }
            if self.tried(task) == Some(false) && seen.insert(task.request.day.as_deref()) {
                keep.insert(i);
                slots -= 1;
            }
        }
        let mut at = 0;
        candidates.retain(|task| {
            let i = at;
            at += 1;
            if task.day_request.is_none() {
                return i < limit;
            }
            if keep.contains(&i) {
                return true;
            }
            if slots == 0 {
                return false;
            }
            slots -= 1;
            true
        });
    }
}

impl ThinkingRecovery {
    fn record(&mut self, record: &TaskHistoryRecord, request: Option<&Arc<str>>) {
        if !asks_for_thinking(&record.command) {
            return;
        }
        match record.exit_status.as_str() {
            "ok" => *self = Self::default(),
            "error" | TIMEOUT_EXIT_STATUS => {
                self.failures = (self.failures + 1).min(THINKING_FAILURE_RUN);
                self.last_failure = Some(record.ended_at);
                if let Some(id) = request
                    && let Some(day) = record
                        .command
                        .windows(2)
                        .find(|pair| pair[0] == "--day")
                        .map(|pair| pair[1].as_str())
                    && self.failed_days.get(day) != Some(id)
                {
                    Arc::make_mut(&mut self.failed_days).insert(day.to_owned(), Arc::clone(id));
                }
            }
            _ => {}
        }
    }
}

fn thinking_failing_since(state: &QueueState) -> Option<SystemTime> {
    state
        .recovery
        .last_failure
        .filter(|_| state.recovery.failures == THINKING_FAILURE_RUN)
}

fn thinking_retry_deadline(state: &QueueState) -> Option<SystemTime> {
    thinking_failing_since(state)?.checked_add(THINKING_RETRY_AFTER)
}

/// Whether discovered work may start: always, or while thinking keeps failing,
/// one task once the last failure has rested and no thinking is under way. A
/// failure never discards the ranking, and the first success releases it.
fn discovered_open(state: &QueueState, now: SystemTime) -> bool {
    let Some(retry_at) = thinking_retry_deadline(state) else {
        return true;
    };
    now >= retry_at && !thinking_taken(state)
}

fn read_work_policy(inner: &QueueInner) -> WorkPolicy {
    #[cfg(test)]
    if let Some(policy) = *inner.work_policy_override.lock().expect("policy override") {
        return policy;
    }
    WorkPolicy::read(&inner.options.journal_root).unwrap_or(WorkPolicy {
        lane: ThinkingLane::Unavailable,
        history_confirmed: false,
        backfill_paused: false,
    })
}

/// What selection reads outside the state lock, so the lock never waits on I/O.
#[derive(Clone, Copy)]
struct Selection {
    allowed: bool,
    own_endpoint: bool,
    today: jiff::civil::Date,
    spending: WorkPolicy,
}

impl Selection {
    fn read(inner: &QueueInner) -> Self {
        let journal = &inner.options.journal_root;
        Self {
            allowed: crate::processing::processing_allowed(journal),
            own_endpoint: solstone_core_journal_config::read_journal_config(journal)
                .ok()
                .and_then(|read| read.config)
                .is_some_and(|config| {
                    solstone_core_brain::derive_active_brain_lane(&config)
                        .lane
                        .as_deref()
                        == Some("byo-endpoint")
                }),
            today: selection_day(journal),
            spending: read_work_policy(inner),
        }
    }
}

fn selection_day(journal: &Path) -> jiff::civil::Date {
    jiff::Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date()
}

fn normalize_request(request: ExecutionRequest, caps: &dyn CapResolver) -> Submission {
    let (mut submission, explicit) = match request {
        ExecutionRequest::Bus(request) => (
            Submission {
                discovered: false,
                cap: caps.cap_for(&request.cmd.partition()),
                partition: request.cmd.partition(),
                command: request.cmd.as_wire().to_vec(),
                reference: request.reference,
                day: request.day,
                scheduler_name: request.scheduler_name,
                daily_catchup_provenance: request.daily_catchup_provenance,
                priority: PriorityIntent::default(),
            },
            request.priority,
        ),
        ExecutionRequest::Scheduled(request) => (
            Submission {
                discovered: false,
                cap: request
                    .max_runtime
                    .filter(|cap| !cap.is_zero())
                    .unwrap_or_else(|| caps.cap_for(&request.cmd.partition())),
                partition: request.cmd.partition(),
                command: request.cmd.as_wire().to_vec(),
                reference: request.reference,
                day: request.day,
                scheduler_name: request.scheduler_name,
                daily_catchup_provenance: None,
                priority: PriorityIntent::default(),
            },
            None,
        ),
    };
    submission.priority = PriorityIntent::new(explicit);
    submission
}

fn enqueue_locked(state: &mut QueueState, submission: Submission) -> SubmitOutcome {
    let queue = state
        .queues
        .entry(submission.partition.clone())
        .or_default();
    if let Some(entry) = queue.iter_mut().find(|entry| {
        entry.command == submission.command
            && entry.cap == submission.cap
            && entry.scheduler_name == submission.scheduler_name
    }) {
        entry.priority.merge(submission.priority);
        if let Some(source) = entry.sources.iter_mut().find(|source| {
            source.reference == submission.reference && source.discovered == submission.discovered
        }) {
            source.priority.merge(submission.priority);
        } else {
            entry.sources.push(submission.clone());
        }
        if entry.references.contains(&submission.reference) {
            return SubmitOutcome::DuplicateQueuedReference;
        }
        entry.references.push(submission.reference);
        return SubmitOutcome::Coalesced;
    }
    queue.push_back(QueuedEntry {
        day_request: None,
        sources: vec![submission.clone()],
        cap: submission.cap,
        references: vec![submission.reference],
        command: submission.command,
        day: submission.day,
        scheduler_name: submission.scheduler_name,
        daily_catchup_provenance: submission.daily_catchup_provenance,
        priority: submission.priority,
    });
    SubmitOutcome::Queued
}

/// Where the best runnable analysis waits.
#[derive(Clone)]
enum Pick {
    Queued(Partition, usize),
    Discovered(usize),
}

// One selector for every wakeup. Held lanes are not candidates.
//
// Thinking runs one task at a time on every engine, and each pick is the best
// runnable analysis across direct submissions and discovery's ranking alike:
// newer work wins the next pick, and older work fills the time no newer work
// needs. Every model call also waits in the journal's one priority-ordered call
// line, so this is the whole scheduling policy, the same for every engine.
// Independent maintenance remains runnable while thinking runs.
fn take_ready(state: &mut QueueState, selection: Selection) -> Vec<Dispatch> {
    take_ready_admitting(state, selection, false)
}

/// [`take_ready`], where `due_check` lets the scheduled check of what is due,
/// and no other thinking, start in spite of a pause.
fn take_ready_admitting(
    state: &mut QueueState,
    selection: Selection,
    due_check: bool,
) -> Vec<Dispatch> {
    let Selection {
        allowed,
        own_endpoint,
        today,
        spending,
    } = selection;
    let mut dispatches = Vec::new();
    if !state.ready || state.shutdown || state.callable_paused || state.queue_hold.is_some() {
        return dispatches;
    }
    loop {
        let model_busy = state.running.values().any(|slot| {
            is_analysis_command(&slot.command) || (own_endpoint && is_model_check(&slot.command))
        });
        let thinking = allowed && (state.thinking_pauses == 0 || due_check) && !model_busy;
        // A check gets the next turn after running thinking, before another
        // background task. Its execution budget starts only when it runs.
        // It remains available when the owner pauses ordinary processing.
        let check = (own_endpoint && !model_busy)
            .then(|| {
                state.queues.iter().find_map(|(partition, queue)| {
                    (!state.running.contains_key(partition) && !state.held.contains_key(partition))
                        .then(|| {
                            queue
                                .iter()
                                .position(|entry| is_model_check(&entry.command))
                        })
                        .flatten()
                        .map(|index| Pick::Queued(partition.clone(), index))
                })
            })
            .flatten();
        // A lane busy with other work does not disqualify thinking here: the
        // best thinking waits for its own lane rather than letting lower
        // thinking start ahead of it.
        let runnable = |partition: &Partition, command: &[String], priority: WorkPriority| {
            !state.held.contains_key(partition)
                && !state
                    .running
                    .values()
                    .any(|slot| index_daily_pair_conflicts(command, &slot.command))
                && spending.permits(priority.band)
        };
        let runnable = &runnable;
        let queued = thinking
            .then(|| {
                state
                    .queues
                    .iter()
                    .flat_map(|(partition, queue)| {
                        queue.iter().enumerate().filter_map(move |(index, entry)| {
                            let priority = entry.priority.resolve(&entry.command, today);
                            (is_analysis_command(&entry.command)
                                && (!due_check || is_due_check(&entry.command))
                                && runnable(partition, &entry.command, priority))
                            .then(|| (Pick::Queued(partition.clone(), index), priority))
                        })
                    })
                    .min_by_key(|(_, priority)| priority.sort_key())
            })
            .flatten();
        // The ranking is sorted, so its first runnable entry is its best.
        let discovering = thinking && !due_check && discovered_open(state, SystemTime::now());
        let discovered = discovering
            .then(|| {
                let mut runnable_entries =
                    state.discovered.iter().enumerate().filter(|(_, entry)| {
                        is_analysis_command(&entry.submission.command)
                            && runnable(
                                &entry.submission.partition,
                                &entry.submission.command,
                                entry.priority,
                            )
                            && !reserves_command(state, &entry.submission.command)
                    });
                let first = runnable_entries.next()?;
                let failed = FailedDayRequests(Some(state.recovery.failed_days.clone()));
                if first.1.priority.band == WorkBand::Waiting
                    && thinking_failing_since(state).is_some()
                    && failed.tried(&first.1.task) == Some(true)
                    && let Some(untried) = runnable_entries
                        .take_while(|(_, entry)| entry.priority.band == WorkBand::Waiting)
                        .find(|(_, entry)| failed.tried(&entry.task) == Some(false))
                {
                    Some(untried)
                } else {
                    Some(first)
                }
            })
            .flatten()
            .map(|(index, entry)| (Pick::Discovered(index), entry.priority));
        let analysis = queued
            .into_iter()
            .chain(discovered)
            .min_by_key(|(_, priority)| priority.sort_key())
            .map(|(pick, _)| pick)
            .filter(|pick| {
                let partition = match pick {
                    Pick::Queued(partition, _) => partition,
                    Pick::Discovered(index) => &state.discovered[*index].submission.partition,
                };
                !state.running.contains_key(partition)
            });
        let pick = check.or(analysis).or_else(|| {
            let maintenance_busy = state
                .running
                .values()
                .any(|slot| daily_maintenance_admission(&slot.command, &slot.reference).is_some());
            state
                .queues
                .iter()
                .filter(|(partition, _)| {
                    !state.running.contains_key(*partition) && !state.held.contains_key(*partition)
                })
                .filter_map(|(partition, queue)| {
                    // A waiting nightly job must not hold an owner's command behind it.
                    let mut nightly = None;
                    for (index, entry) in queue.iter().enumerate() {
                        let admitted = entry.scheduler_name.as_ref().and_then(|_| {
                            daily_maintenance_admission(&entry.command, &entry.references[0])
                        });
                        if is_analysis_command(&entry.command)
                            || (own_endpoint && is_model_check(&entry.command))
                            || (state.local_analysis_pauses != 0
                                && (is_local_analysis_command(&entry.command)
                                    || is_model_check(&entry.command)))
                            || index_daily_conflict(state, &entry.command)
                        {
                            if admitted.is_some() {
                                continue;
                            }
                            break;
                        }
                        let pick = Pick::Queued(partition.clone(), index);
                        match admitted {
                            None => return Some((None, pick)),
                            Some(time) if !maintenance_busy && nightly.is_none() => {
                                nightly = Some((Some(time), pick))
                            }
                            _ => {}
                        }
                    }
                    nightly
                })
                .min_by_key(|(admitted, _)| *admitted)
                .map(|(_, pick)| pick)
        });
        let Some(pick) = pick else {
            break;
        };
        let (sources, submission, references, preflight, day_request) = match pick {
            Pick::Queued(partition, index) => {
                let entry = state
                    .queues
                    .get_mut(&partition)
                    .expect("selected queue")
                    .remove(index)
                    .expect("selected entry");
                if state.queues[&partition].is_empty() {
                    state.queues.remove(&partition);
                }
                let submission = Submission {
                    discovered: false,
                    partition,
                    cap: entry.cap,
                    command: entry.command,
                    reference: entry.references[0].clone(),
                    day: entry.day,
                    scheduler_name: entry.scheduler_name,
                    daily_catchup_provenance: entry.daily_catchup_provenance,
                    priority: entry.priority,
                };
                // Discovery's copy of the same work would only run it again.
                let mut day_request = entry.day_request;
                state.discovered.retain(|twin| {
                    if twin.submission.command == submission.command {
                        day_request = twin.task.day_request.clone();
                        false
                    } else {
                        true
                    }
                });
                (
                    entry.sources,
                    submission,
                    entry.references,
                    None,
                    day_request,
                )
            }
            Pick::Discovered(index) => {
                let entry = state.discovered.remove(index);
                let mut submission = Submission {
                    discovered: false,
                    ..entry.submission.clone()
                };
                let mut sources = vec![entry.submission];
                let mut references = vec![submission.reference.clone()];
                let mut day_request = entry.task.day_request.clone();
                let mut preflight = Some(entry.task);
                // A direct submission of the same command runs with it, once,
                // and is never subject to discovery's check.
                if let Some(queue) = state.queues.get_mut(&submission.partition) {
                    queue.retain(|queued| {
                        if queued.command != submission.command || queued.cap != submission.cap {
                            return true;
                        }
                        day_request = day_request.take().or_else(|| queued.day_request.clone());
                        submission.priority.merge(queued.priority);
                        // The direct submission's own run details win.
                        submission.day = queued.day.clone().or(submission.day.take());
                        submission.scheduler_name = queued
                            .scheduler_name
                            .clone()
                            .or(submission.scheduler_name.take());
                        submission.daily_catchup_provenance = queued
                            .daily_catchup_provenance
                            .clone()
                            .or(submission.daily_catchup_provenance.take());
                        sources.extend(queued.sources.iter().cloned());
                        references.extend(queued.references.iter().cloned());
                        preflight = None;
                        false
                    });
                    if queue.is_empty() {
                        state.queues.remove(&submission.partition);
                    }
                }
                (sources, submission, references, preflight, day_request)
            }
        };
        let priority = if own_endpoint && is_model_check(&submission.command) {
            WorkPriority::default()
        } else {
            submission.priority.resolve(&submission.command, today)
        };
        state.running.insert(
            submission.partition.clone(),
            RunningSlot {
                day_request: day_request.clone(),
                reference: submission.reference.clone(),
                command: submission.command.clone(),
            },
        );
        dispatches.push(Dispatch {
            generation: state.callable_generation,
            sources,
            priority,
            submission,
            references,
            daily_catchup_admission: None,
            preflight,
            day_request,
        });
    }
    note_idle(state, allowed);
    dispatches
}

/// Log, once per change, when owed thinking waits with no thinking running,
/// and why, so a journal's idle time can be read from its own log. Counts and
/// reasons only.
fn note_idle(state: &mut QueueState, allowed: bool) {
    let thinking_running = state
        .running
        .values()
        .any(|slot| is_analysis_command(&slot.command));
    let queued = state
        .queues
        .values()
        .flatten()
        .filter(|entry| is_analysis_command(&entry.command))
        .count();
    let waiting = queued + state.discovered.len();
    let reason = (!thinking_running && waiting > 0).then(|| {
        if !allowed {
            "processing paused"
        } else if state.thinking_pauses != 0 {
            "local analysis paused"
        } else if !discovered_open(state, SystemTime::now()) && queued == 0 {
            "thinking failing"
        } else {
            "lane held or busy"
        }
    });
    match (state.idle, reason) {
        (None, Some(reason)) => {
            log::info!(
                "task queue: thinking idle with {queued} queued and {} discovered waiting ({reason})",
                state.discovered.len()
            );
            state.idle = Some((reason, Instant::now()));
        }
        (Some((was, since)), Some(reason)) if was != reason => {
            log::info!(
                "task queue: thinking still idle after {}s ({reason})",
                since.elapsed().as_secs()
            );
            state.idle = Some((reason, since));
        }
        (Some((_, since)), None) => {
            log::info!(
                "task queue: thinking resumed after {}s idle",
                since.elapsed().as_secs()
            );
            state.idle = None;
        }
        _ => {}
    }
}

/// The journal verb a task runs (`think`, `describe`, ...), whichever launcher
/// names it: `solstone journal <verb>`, or `journal`/`solstone-core-journal`
/// `<verb>`. The standalone describe binary runs `describe`.
fn journal_verb(command: &[String]) -> Option<String> {
    let alias = crate::partition::journal_alias_form(command);
    let program = alias
        .first()
        .and_then(|name| Path::new(name).file_name())
        .and_then(|name| name.to_str())?;
    if program == "solstone-core-describe" {
        return Some("describe".to_owned());
    }
    let launcher = program == "solstone" || program.eq_ignore_ascii_case("solstone.exe");
    if launcher && alias.get(1).is_some_and(|value| value == "journal") {
        return alias.get(2).cloned();
    }
    matches!(program, "journal" | "solstone" | "solstone-core-journal")
        .then(|| alias.get(1).cloned())
        .flatten()
}

fn is_local_analysis_command(command: &[String]) -> bool {
    journal_verb(command).is_some_and(|verb| verb == "think" || verb == "describe")
}

/// A thinking task whose result says whether thinking was answered. A scheduled
/// check of what is due succeeds with no model call, and says nothing.
fn asks_for_thinking(command: &[String]) -> bool {
    is_analysis_command(command)
        && command.iter().any(|argument| {
            matches!(
                argument.as_str(),
                "--segment" | "--daily-only" | "--retry-unit" | "--from-scratch" | "--activity"
            )
        })
}

fn is_analysis_command(command: &[String]) -> bool {
    journal_verb(command).is_some_and(|verb| verb == "think")
}

/// The scheduled check of what is due, exactly as the schedule submits it.
fn is_due_check(command: &[String]) -> bool {
    let command = crate::partition::journal_alias_form(command);
    matches!(command.as_ref(), [journal, think, cadence]
        if journal == "journal" && think == "think" && cadence == "--cadence")
}

fn is_model_check(command: &[String]) -> bool {
    let command = crate::partition::journal_alias_form(command);
    matches!(command.as_ref(), [journal, brain, action, ..]
        if journal == "journal" && brain == "brain"
            && matches!(action.as_str(), "refresh" | "renew-prerequisites"))
}

/// The scheduler carries the admitted civil date on daily work. Use its original
/// submission time to let the oldest waiting nightly job take the next turn.
fn daily_maintenance_admission(command: &[String], reference: &str) -> Option<i64> {
    let (_, admission) = crate::schedule::schedule_reference(reference)?;
    let (millis, period) = admission.split_once('@')?;
    period.parse::<jiff::civil::Date>().ok()?;
    let command = crate::partition::journal_alias_form(command);
    match command.as_ref() {
        [journal, verb, action, ..]
            if journal == "journal"
                && ((verb == "maintenance" && action == "run")
                    || (verb == "indexer" && action == "--rescan")) =>
        {
            millis.parse().ok()
        }
        _ => None,
    }
}

/// The daily catch-all and daily talents share the corpus. Keep their scheduled
/// executions separate; ordinary path drains may still run while talents do.
fn index_daily_conflict(state: &QueueState, command: &[String]) -> bool {
    state
        .running
        .values()
        .any(|running| index_daily_pair_conflicts(command, &running.command))
}

fn index_daily_pair_conflicts(left: &[String], right: &[String]) -> bool {
    let catch_all = |command: &[String]| {
        let command = crate::partition::journal_alias_form(command);
        matches!(command.as_ref(), [journal, indexer, rescan] if journal == "journal" && indexer == "indexer" && rescan == "--rescan")
    };
    let daily = |command: &[String]| crate::partition::partition_for(command).as_str() == "daily";
    (catch_all(left) && daily(right)) || (catch_all(right) && daily(left))
}

fn record_callable_panic(inner: &QueueInner, payload: Box<dyn std::any::Any + Send>) {
    inner
        .callable_panics
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(payload);
    inner
        .callable_join_failed
        .store(true, std::sync::atomic::Ordering::Release);
}

fn start_dispatch(inner: Arc<QueueInner>, dispatch: Dispatch) {
    if let Some(task) = &dispatch.preflight {
        let check = inner
            .discovered_preflight
            .lock()
            .expect("discovered preflight")
            .clone();
        if let Some(check) = check {
            let task = task.clone();
            preflight_then_start(inner, dispatch, task, check);
            return;
        }
    }
    start_checked_dispatch(inner, dispatch);
}

fn start_checked_dispatch(inner: Arc<QueueInner>, dispatch: Dispatch) {
    if inner.callable_worker.is_none() {
        start_dispatch_frame(inner, dispatch);
        return;
    }
    let mut state = inner.state.lock().expect("queue state");
    state.callable_dispatch_frames += 1;
    let withdrawn = state.callable_paused || dispatch.generation != state.callable_generation;
    let shutdown = state.shutdown;
    drop(state);
    let _frame = CallableDispatchFrame(Arc::clone(&inner));
    if shutdown || withdrawn {
        let (code, status) = if shutdown {
            (-1, "shutdown")
        } else {
            (-15, "cancelled")
        };
        record_completion(&inner, &dispatch, code, status.to_owned());
        for next in finish_worker(
            &inner,
            &dispatch.submission.partition,
            &dispatch.submission.reference,
        ) {
            start_dispatch(Arc::clone(&inner), next);
        }
        return;
    }
    // Preparation runs on the submitting/resuming caller before a native
    // handle exists. Its unwind must also retire the reservation and make
    // the failed drain visible instead of stranding the restore join.
    let result = catch_unwind(AssertUnwindSafe(|| {
        start_dispatch_frame(Arc::clone(&inner), dispatch.clone())
    }));
    if let Err(payload) = result {
        record_callable_panic(&inner, payload);
        record_completion(&inner, &dispatch, -1, "error".to_owned());
        for next in finish_worker(
            &inner,
            &dispatch.submission.partition,
            &dispatch.submission.reference,
        ) {
            start_dispatch(Arc::clone(&inner), next);
        }
    }
}

/// Check discovered work as still owed on its own thread, holding its lane,
/// then start it, or give the lane to the next pick. The check reads the
/// journal, so it never runs on the caller: a finishing worker, a submitter or
/// the supervisor's tick.
fn preflight_then_start(
    inner: Arc<QueueInner>,
    dispatch: Dispatch,
    task: DiscoveredTask,
    check: DiscoveredPreflight,
) {
    let partition = dispatch.submission.partition.clone();
    let reference = dispatch.submission.reference.clone();
    let (lane, held) = (partition.clone(), reference.clone());
    let worker_inner = Arc::clone(&inner);
    let run = move || {
        let owed = catch_unwind(AssertUnwindSafe(|| check(&task))).unwrap_or(false);
        // The check can take a while; work must not start into a queue that
        // has since shut down or withdrawn this generation.
        let withdrawn = {
            let state = worker_inner.state.lock().expect("queue state");
            state.shutdown
                || state.callable_paused
                || state.callable_generation != dispatch.generation
        };
        if owed && !withdrawn {
            start_checked_dispatch(worker_inner, dispatch);
        } else {
            if withdrawn {
                log::debug!("task queue: discovered dispatch withdrawn: {reference}");
            } else {
                log::debug!("task queue: discovered work no longer owed: {reference}");
            }
            for next in retire_reservation(&worker_inner, &partition, &reference) {
                start_dispatch(Arc::clone(&worker_inner), next);
            }
        }
    };
    if let Err(error) = thread::Builder::new()
        .name("queue-discovered-check".into())
        .spawn(run)
    {
        // The work stays owed on disk, so the next pass finds it again.
        log::warn!("task queue: could not check discovered work: {error}");
        for next in retire_reservation(&inner, &lane, &held) {
            start_dispatch(Arc::clone(&inner), next);
        }
    }
}

/// Mark only priority-resolved, internally admitted catch-up work. Owner
/// requests, scheduled commands and manual invocations keep their full pass.
/// The queue key stays stable when an owner raises an already-queued task.
fn worker_argv(dispatch: &Dispatch) -> std::borrow::Cow<'_, [String]> {
    let command = &dispatch.submission.command;
    if dispatch.daily_catchup_admission.is_some()
        && dispatch.sources.iter().all(|source| source.discovered)
        && dispatch.priority.band > solstone_core_journal_config::work_priority::WorkBand::Waiting
        && command.iter().any(|arg| arg == "--daily-only")
    {
        let mut marked = command.clone();
        marked.push("--batch-historical-stats".into());
        std::borrow::Cow::Owned(marked)
    } else {
        std::borrow::Cow::Borrowed(command)
    }
}

fn start_dispatch_frame(inner: Arc<QueueInner>, mut dispatch: Dispatch) {
    if is_analysis_command(&dispatch.submission.command)
        && (!crate::processing::processing_allowed(&inner.options.journal_root)
            || !read_work_policy(&inner).permits(dispatch.priority.band))
    {
        let partition = dispatch.submission.partition.clone();
        requeue_dispatch_at_head(&inner, dispatch);
        let event = queue_changed_event(&inner.state.lock().expect("queue state"), &partition);
        emit_queue_event(&inner.options.queue_sink, Some(event));
        return;
    }
    let partition = dispatch.submission.partition.clone();
    let reference = dispatch.submission.reference.clone();
    let worker_inner = Arc::clone(&inner);
    if let Some(provenance) = &dispatch.submission.daily_catchup_provenance {
        let started_at = unix_seconds_f64();
        #[cfg(test)]
        let admission = {
            let capability = Arc::clone(
                &inner
                    .catchup_admission_capability
                    .lock()
                    .expect("queue catchup-admission capability lock poisoned"),
            );
            admit_daily_catchup_with_capability(
                &inner.options.journal_root,
                &provenance.day,
                &dispatch.submission.reference,
                started_at,
                move || capability(),
            )
        };
        #[cfg(not(test))]
        let admission = admit_daily_catchup(
            &inner.options.journal_root,
            &provenance.day,
            &dispatch.submission.reference,
            started_at,
        );
        match admission {
            Ok(admission) => dispatch.daily_catchup_admission = Some(admission),
            Err(CatchupError::CapabilityUnavailable) => {
                record_completion(&inner, &dispatch, -1, "capability_unavailable".to_owned());
                let next = finish_worker(
                    &inner,
                    &dispatch.submission.partition,
                    &dispatch.submission.reference,
                );
                for next in next {
                    start_dispatch(Arc::clone(&inner), next);
                }
                return;
            }
            Err(_) => {
                record_daily_catchup_admission_failure(
                    &inner.options.journal_root,
                    &provenance.day,
                    started_at,
                );
                record_completion(&inner, &dispatch, -1, "error".to_owned());
                let next = finish_worker(
                    &inner,
                    &dispatch.submission.partition,
                    &dispatch.submission.reference,
                );
                for next in next {
                    start_dispatch(Arc::clone(&inner), next);
                }
                return;
            }
        }
    }
    if let Some(callable_worker) = inner.callable_worker.as_ref().cloned() {
        let partition = dispatch.submission.partition.clone();
        let reference = dispatch.submission.reference.clone();
        let worker_inner = Arc::clone(&inner);
        let worker_dispatch = dispatch.clone();
        let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop_flag);
        let deadline = Instant::now() + dispatch.submission.cap;
        let worker_reference = reference.clone();
        let worker_partition = partition.clone();
        // Publish the actual handle under the same lock order used by shutdown.
        // Completion cannot acquire state until registration is finished.
        let state = inner.state.lock().expect("queue state lock poisoned");
        if state.shutdown
            || state.callable_paused
            || dispatch.generation != state.callable_generation
        {
            let (code, status) = if state.shutdown {
                (-1, "shutdown")
            } else {
                (-15, "cancelled")
            };
            drop(state);
            record_completion(&inner, &dispatch, code, status.to_owned());
            for next in finish_worker(&inner, &partition, &reference) {
                start_dispatch(Arc::clone(&inner), next);
            }
            return;
        }
        let mut workers = inner
            .callable_workers
            .lock()
            .expect("callable workers lock poisoned");
        workers.retain(|entry| !entry.joined.load(std::sync::atomic::Ordering::Acquire));
        let spawned = thread::Builder::new().spawn(move || {
            let _lease = WorkerLease {
                inner: Arc::clone(&worker_inner),
                partition: worker_partition,
                reference: worker_reference,
            };
            let result = catch_unwind(AssertUnwindSafe(|| {
                if worker_dispatch.daily_catchup_admission.is_some() {
                    CALLABLE_DAILY.with(|task| {
                        let _ = task.set(worker_dispatch.submission.reference.clone());
                    });
                }
                callable_worker(
                    &worker_argv(&worker_dispatch),
                    CallableTaskContext {
                        reference: worker_dispatch.submission.reference.clone(),
                        cancelled: Arc::clone(&worker_stop),
                        priority: worker_dispatch.priority,
                        deadline,
                    },
                )
            }));
            let result = match result {
                Ok(code) => Some(code),
                Err(payload) => {
                    record_callable_panic(&worker_inner, payload);
                    None
                }
            };
            let (exit_code, status) = if Instant::now() >= deadline {
                (-1, "timeout")
            } else if worker_stop.load(std::sync::atomic::Ordering::Acquire) {
                (-15, "cancelled")
            } else {
                match result {
                    Some(code) => (code, exit_status_for_code(code)),
                    None => (-1, "error"),
                }
            };
            record_completion(
                &worker_inner,
                &worker_dispatch,
                exit_code,
                status.to_owned(),
            );
            // The registry retains the handle through the actual thread exit.
        });
        match spawned {
            Ok(handle) => {
                let worker = Arc::new(Mutex::new(Some(handle)));
                let joined = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let join_worker = Arc::clone(&worker);
                let join_done = Arc::clone(&joined);
                let join_failed = Arc::clone(&inner.callable_join_failed);
                let panics = Arc::clone(&inner.callable_panics);
                let join = move || {
                    let worker = join_worker.lock().unwrap_or_else(|p| p.into_inner()).take();
                    if let Some(worker) = worker {
                        if let Err(payload) = worker.join() {
                            panics
                                .lock()
                                .unwrap_or_else(|p| p.into_inner())
                                .push(payload);
                            join_failed.store(true, std::sync::atomic::Ordering::Release);
                        }
                    } else {
                        join_failed.store(true, std::sync::atomic::Ordering::Release);
                    }
                    // This observer retains no job/root owner after actual join.
                    // Dropping its handle during later reclamation cannot detach work.
                    join_done.store(true, std::sync::atomic::Ordering::Release);
                };
                #[cfg(test)]
                let observer = {
                    let spawner = Arc::clone(
                        &inner
                            .worker_thread_spawner
                            .lock()
                            .unwrap_or_else(|p| p.into_inner()),
                    );
                    spawner(Box::new(join))
                };
                #[cfg(not(test))]
                let observer = thread::Builder::new()
                    .name("callable-join".into())
                    .spawn(join);
                let observer = match observer {
                    Ok(handle) => Some(handle),
                    Err(_) => {
                        inner
                            .callable_join_failed
                            .store(true, std::sync::atomic::Ordering::Release);
                        None
                    }
                };
                workers.push(CallableTaskHandle {
                    #[cfg(all(test, feature = "full-tests"))]
                    reference: reference.clone(),
                    stop_flag,
                    worker,
                    observer,
                    joined,
                });
            }
            Err(_) => {
                drop(workers);
                drop(state);
                record_completion(&inner, &dispatch, -1, "spawn_failed".to_owned());
                for next in finish_worker(&inner, &partition, &reference) {
                    start_dispatch(Arc::clone(&inner), next);
                }
                return;
            }
        }
        drop(workers);
        drop(state);
        return;
    }
    let rollback = dispatch.clone();
    let worker_dispatch = dispatch.clone();
    let worker = move || {
        let _lease = WorkerLease {
            inner: worker_inner.clone(),
            partition,
            reference,
        };
        let result = catch_unwind(AssertUnwindSafe(|| {
            run_worker(worker_inner.clone(), worker_dispatch.clone());
        }));
        if result.is_err() {
            let task_uid = current_task_uid();
            let (active_proc, _active_pid) = {
                let state = worker_inner
                    .state
                    .lock()
                    .expect("queue state lock poisoned");
                state
                    .active
                    .get(&worker_dispatch.submission.reference)
                    .map(|a| (Arc::clone(&a.process), a.pid))
                    .unzip()
            };
            if let Some(proc) = active_proc {
                let observer = worker_inner
                    .tree_observer
                    .lock()
                    .expect("tree observer lock poisoned")
                    .clone();
                let scope = worker_inner.get_or_compute_current_scope(&*observer);
                let hold_id = scope.as_deref().and_then(|scope| {
                    new_hold_id(&worker_inner, &worker_dispatch.submission.partition, scope)
                });
                let root_identity = proc
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .exact_identity()
                    .map(|i| i.instance);
                handle_worker_exit(
                    &worker_inner,
                    &worker_dispatch,
                    Some(&proc),
                    task_uid,
                    Vec::new(),
                    -1,
                    true,
                    Some("worker panicked".to_owned()),
                    false,
                    scope.as_deref(),
                    hold_id.as_deref(),
                    root_identity,
                );
            } else {
                // Whether it started anything is unknown, so its record speaks
                // for itself from here.
                worker_inner
                    .state
                    .lock()
                    .expect("queue state lock poisoned")
                    .own_holds
                    .remove(&worker_dispatch.submission.partition);
                record_completion(&worker_inner, &worker_dispatch, -1, "error".to_owned());
            }
        }
    };
    #[cfg(test)]
    let spawned = {
        let spawner = Arc::clone(
            &inner
                .worker_thread_spawner
                .lock()
                .expect("queue worker-thread spawner lock poisoned"),
        );
        spawner(Box::new(worker))
    };
    #[cfg(not(test))]
    let spawned = thread::Builder::new().spawn(worker);
    match spawned {
        Ok(handle) => {
            #[cfg(test)]
            {
                inner
                    .worker_threads
                    .lock()
                    .expect("queue worker registry lock poisoned")
                    .push(handle);
                inner.worker_threads_changed.notify_all();
            }
            #[cfg(not(test))]
            drop(handle);
        }
        Err(_) => {
            record_completion(&inner, &rollback, -1, "error".to_owned());
            let next = finish_worker(
                &inner,
                &rollback.submission.partition,
                &rollback.submission.reference,
            );
            for next in next {
                start_dispatch(Arc::clone(&inner), next);
            }
        }
    }
}

fn exec_command(task_binary: Option<&Path>, command: &[String]) -> Vec<String> {
    let alias = crate::partition::journal_alias_form(command);
    match (task_binary, alias.first()) {
        (Some(binary), Some(first)) if first == "journal" => {
            let mut resolved = vec![binary.display().to_string()];
            if binary
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.eq_ignore_ascii_case("solstone")
                        || name.eq_ignore_ascii_case("solstone.exe")
                })
            {
                resolved.push("journal".to_owned());
            }
            resolved.extend(alias.iter().skip(1).cloned());
            resolved
        }
        _ => command.to_vec(),
    }
}

fn current_task_uid() -> u32 {
    #[cfg(unix)]
    {
        nix::unistd::getuid().as_raw()
    }
    #[cfg(not(unix))]
    {
        0
    }
}

fn collect_observations(
    observer: &dyn TreeObserver,
    process: Option<&QueueProcessHandle>,
    task_uid: u32,
    bound_identities: &[LaunchedProcessIdentity],
) -> PlatformObservations {
    #[cfg(unix)]
    {
        let (root_identity, snapshot) = if let Some(proc_handle) = process {
            let proc = proc_handle.lock().unwrap_or_else(|p| p.into_inner());
            (proc.exact_identity(), proc.last_termination_snapshot())
        } else {
            (None, None)
        };
        let (root_obs, group_id) = if let Some(identity) = root_identity {
            let instance = identity.instance;
            let pid = instance.pid;
            let group_id = pid;
            let birth_verifiable = instance.birth.is_verifiable();
            let birth = Some(instance.birth);
            let verdict = observer.observe(&instance);
            let owner = observer.process_owner(pid);
            let verdict = verdict_after_owner_recheck(verdict, owner, task_uid);
            let root = match verdict {
                InstanceVerdict::NotSameOrExited => RootObservation::Gone {
                    birth_verifiable,
                    birth,
                },
                InstanceVerdict::SameLive { .. } => RootObservation::SameLive {
                    birth: instance.birth,
                },
                InstanceVerdict::Unverifiable => RootObservation::Unverifiable {
                    birth_verifiable,
                    birth,
                },
            };
            (root, group_id)
        } else {
            (
                RootObservation::Gone {
                    birth_verifiable: false,
                    birth: None,
                },
                0,
            )
        };

        let mut bound = Vec::new();
        for ident in bound_identities {
            let v = observer.observe(&ident.instance);
            let owner = observer.process_owner(ident.instance.pid);
            let v = verdict_after_owner_recheck(v, owner, task_uid);
            bound.push(v);
        }
        if let Some(snapshot) = snapshot {
            for descendant in snapshot.descendants {
                if descendant.uid != task_uid {
                    continue;
                }
                let pid = descendant.pid as u32;
                let birth = snapshot
                    .descendant_births
                    .get(&descendant.pid)
                    .copied()
                    .unwrap_or_else(ProcessBirth::unknown);
                let instance = ProcessInstance { pid, birth };
                let v = observer.observe(&instance);
                let owner = observer.process_owner(instance.pid);
                let v = verdict_after_owner_recheck(v, owner, task_uid);
                bound.push(v);
            }
        }

        let census = observer.census_group(group_id as i32, None);
        let group = match census {
            InstanceCensus::Incomplete(_) => GroupCensus::Incomplete,
            InstanceCensus::Complete(entries) => GroupCensus::Complete(
                entries
                    .into_iter()
                    .map(|e| GroupMember {
                        pid: e.instance.pid,
                        pgid: e.pgid,
                        uid: e.uid,
                        birth: e.instance.birth,
                    })
                    .collect(),
            ),
        };

        PlatformObservations::Unix {
            root: root_obs,
            bound,
            group,
            group_id,
            owner_uid: task_uid,
        }
    }
    #[cfg(all(not(unix), test))]
    {
        let _ = (process, task_uid, bound_identities);
        let job = observer.job_quiescent().map_err(|_| ());
        PlatformObservations::Windows { job }
    }
    #[cfg(all(not(unix), not(test)))]
    {
        let _ = (observer, task_uid, bound_identities);
        let job = match process {
            Some(handle) => match handle.try_lock() {
                Ok(proc) => proc.is_quiescent().map_err(|_| ()),
                Err(std::sync::TryLockError::Poisoned(poisoned)) => {
                    poisoned.into_inner().is_quiescent().map_err(|_| ())
                }
                Err(std::sync::TryLockError::WouldBlock) => Err(()),
            },
            None => Err(()),
        };
        PlatformObservations::Windows { job }
    }
}

fn log_proven_warn_if_needed(
    partition: &Partition,
    reference: &str,
    reasons: &[ReasonCode],
    termination_error: Option<&str>,
    snapshot_unavailable: bool,
) {
    if termination_error.is_some() || snapshot_unavailable {
        let reasons_str = reasons
            .iter()
            .map(|r| r.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let error_or_dash = termination_error.unwrap_or("-");
        log::warn!(
            "task partition {} ref {} proven stopped; prior reasons [{}]; termination_error={}; snapshot_unavailable={}",
            partition.as_str(),
            reference,
            reasons_str,
            error_or_dash,
            snapshot_unavailable
        );
    }
}

fn requeue_dispatch_at_head(inner: &Arc<QueueInner>, dispatch: Dispatch) {
    let mut state = inner.state.lock().expect("queue state lock poisoned");
    if inner.callable_worker.is_some()
        && (state.shutdown
            || state.callable_paused
            || dispatch.generation != state.callable_generation)
    {
        drop(state);
        record_completion(inner, &dispatch, -15, "cancelled".to_owned());
        for next in finish_worker(
            inner,
            &dispatch.submission.partition,
            &dispatch.submission.reference,
        ) {
            start_dispatch(Arc::clone(inner), next);
        }
        return;
    }
    release_lane(&mut state, inner, &dispatch.submission.partition);
    put_back_at_head(&mut state, dispatch);
    inner.reaped.notify_all();
}

/// Put a task back and hold the whole queue, in one step. The lane keeps its
/// place until this worker ends, so nothing can start the task again before.
fn put_back_and_hold_queue(inner: &QueueInner, dispatch: Dispatch, detail: &str) {
    let mut state = inner.state.lock().expect("queue state lock poisoned");
    put_back_at_head(&mut state, dispatch);
    state.queue_hold = Some(QueueHoldStatus {
        reason: QueueHoldReason::RecordsUnavailable,
        detail: detail.to_owned(),
    });
}

fn put_back_at_head(state: &mut QueueState, dispatch: Dispatch) {
    if let Some(task) = dispatch.preflight {
        // A policy change can return even a checked task before it starts.
        // Keep discovery's authority, so a later start rechecks both the
        // owner's request and the outage gate.
        if !state
            .discovered
            .iter()
            .any(|entry| entry.submission.command == dispatch.submission.command)
        {
            let at = state
                .discovered
                .partition_point(|entry| entry.priority.sort_key() < dispatch.priority.sort_key());
            state.discovered.insert(
                at,
                DiscoveredEntry {
                    task,
                    submission: dispatch
                        .sources
                        .into_iter()
                        .next()
                        .expect("discovery source"),
                    priority: dispatch.priority,
                },
            );
        }
    } else {
        state
            .queues
            .entry(dispatch.submission.partition.clone())
            .or_default()
            .push_front(QueuedEntry {
                day_request: dispatch.day_request,
                sources: dispatch.sources,
                references: dispatch.references,
                cap: dispatch.submission.cap,
                command: dispatch.submission.command,
                day: dispatch.submission.day,
                scheduler_name: dispatch.submission.scheduler_name,
                daily_catchup_provenance: dispatch.submission.daily_catchup_provenance,
                priority: dispatch.submission.priority,
            });
    }
}

/// A hold id for a worker of this queue, known as its own from here on.
fn new_hold_id(inner: &QueueInner, partition: &Partition, scope: &str) -> Option<String> {
    let hold_id = crate::queue_hold_store::generate_hold_id().ok()?;
    inner
        .state
        .lock()
        .expect("queue state lock poisoned")
        .own_holds
        .entry(partition.clone())
        .or_default()
        .insert(hold_id.clone(), scope.to_owned());
    Some(hold_id)
}

#[allow(clippy::too_many_arguments)]
fn handle_worker_exit(
    inner: &Arc<QueueInner>,
    dispatch: &Dispatch,
    process: Option<&QueueProcessHandle>,
    task_uid: u32,
    mut bound_identities: Vec<LaunchedProcessIdentity>,
    exit_code: i32,
    worker_ended_without_proof: bool,
    termination_error: Option<String>,
    snapshot_unavailable: bool,
    scope: Option<&str>,
    hold_id: Option<&str>,
    root: Option<ProcessInstance>,
) {
    let durable = inner.options.journal_root.is_absolute();
    if bound_identities.is_empty()
        && let Some(proc_handle) = process
    {
        let proc = proc_handle.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(snapshot) = proc.last_termination_snapshot() {
            for descendant in snapshot.descendants {
                if descendant.uid == task_uid {
                    let pid = descendant.pid as u32;
                    let birth = snapshot
                        .descendant_births
                        .get(&descendant.pid)
                        .copied()
                        .unwrap_or_else(ProcessBirth::unknown);
                    bound_identities.push(LaunchedProcessIdentity {
                        instance: ProcessInstance { pid, birth },
                        uid: descendant.uid,
                    });
                }
            }
        }
    }
    let observer = inner
        .tree_observer
        .lock()
        .expect("tree observer lock poisoned")
        .clone();
    let obs = collect_observations(&*observer, process, task_uid, &bound_identities);
    let prelude = crate::queue_hold::HoldPrelude {
        worker_ended_without_proof,
        ..Default::default()
    };
    let proof = evaluate_hold_proof(obs, prelude);

    match proof {
        HoldProof::Proven { .. } => {
            if let (Some(scope), true) = (scope, durable) {
                let record_path = crate::queue_hold_store::partition_record_path(
                    &inner.options.journal_root,
                    scope,
                    &dispatch.submission.partition,
                );
                if let Err(e) = std::fs::remove_file(&record_path)
                    && e.kind() != io::ErrorKind::NotFound
                {
                    let reasons = vec![ReasonCode::RecordDeleteFailed];
                    let boot_id = inner.get_or_read_boot_identity(&*observer);
                    let supervisor_id = inner.get_or_read_supervisor_identity(&*observer);
                    let hold_id_str = hold_id.unwrap_or_default().to_owned();
                    let rec_state = PersistedRecordState {
                        scope: scope.to_owned(),
                        hold_id: hold_id_str,
                        references: dispatch.references.clone(),
                        command: dispatch.submission.command.clone(),
                        day: dispatch.submission.day.clone(),
                        scheduler_name: dispatch.submission.scheduler_name.clone(),
                        root,
                        boot_id,
                        supervisor_id,
                        owner_uid: task_uid,
                        bound_identities: bound_identities.clone(),
                        bound_first_terminate_at: BTreeMap::new(),
                        reasons: reasons.clone(),
                        exit_code: Some(exit_code),
                        termination_error: termination_error.clone(),
                        snapshot_unavailable,
                        created_unix: unix_seconds(),
                        root_signalled: false,
                        record_unreadable: false,
                        root_unknown: false,
                    };
                    {
                        let mut state = inner.state.lock().expect("queue state lock poisoned");
                        state.active.remove(&dispatch.submission.reference);
                        state.stopped_ticks.remove(&dispatch.submission.reference);
                        state
                            .termination_attempts
                            .by_reference
                            .remove(&dispatch.submission.reference);
                        state.held.insert(
                            dispatch.submission.partition.clone(),
                            HeldEntry {
                                dispatch: dispatch.clone(),
                                process: process.cloned(),
                                owner_uid: task_uid,
                                bound_identities,
                                bound_first_terminate_at: BTreeMap::new(),
                                first_held_at: Instant::now(),
                                first_held_at_unix: unix_seconds(),
                                reasons: reasons.clone(),
                                exit_code,
                                termination_error,
                                snapshot_unavailable,
                                persisted: true,
                                records: vec![rec_state],
                            },
                        );
                    }
                    for reference in &dispatch.references {
                        emit_queue_event(
                            &inner.options.queue_sink,
                            Some(TaskQueueEvent::Held {
                                partition: dispatch.submission.partition.clone(),
                                reference: reference.clone(),
                                command: dispatch.submission.command.clone(),
                                reasons: reasons.clone(),
                            }),
                        );
                    }
                    inner.reaped.notify_all();
                    return;
                }
            }
            log_proven_warn_if_needed(
                &dispatch.submission.partition,
                &dispatch.submission.reference,
                &[],
                termination_error.as_deref(),
                snapshot_unavailable,
            );
            record_completion(
                inner,
                dispatch,
                exit_code,
                exit_status_for_code(exit_code).to_owned(),
            );
        }
        HoldProof::Unproven { reasons } => {
            let boot_id = inner.get_or_read_boot_identity(&*observer);
            let supervisor_id = inner.get_or_read_supervisor_identity(&*observer);
            let hold_id_str = hold_id.unwrap_or_default().to_owned();
            let mut persisted = false;

            if let (Some(scope), true) = (scope, durable) {
                let record = crate::queue_hold_store::InFlightRecord {
                    phase: "running".to_owned(),
                    hold_id: hold_id_str.clone(),
                    partition: dispatch.submission.partition.as_str().to_owned(),
                    references: dispatch.references.clone(),
                    command: dispatch.submission.command.clone(),
                    day: dispatch.submission.day.clone(),
                    scheduler_name: dispatch.submission.scheduler_name.clone(),
                    uid: task_uid,
                    created_unix: unix_seconds(),
                    root,
                    group_id: root.as_ref().map(|r| r.pid),
                    bound: bound_identities
                        .iter()
                        .map(|b| crate::queue_hold_store::PersistedBoundIdentity {
                            pid: b.instance.pid,
                            birth: b.instance.birth,
                            uid: b.uid,
                        })
                        .collect(),
                    exit_code: Some(exit_code),
                    reasons: reasons.clone(),
                    termination_error: termination_error.clone(),
                    snapshot_unavailable,
                    held: true,
                };
                let record_path = crate::queue_hold_store::partition_record_path(
                    &inner.options.journal_root,
                    scope,
                    &dispatch.submission.partition,
                );
                persisted =
                    crate::queue_hold_store::write_in_flight_record(&record_path, &record).is_ok();

                #[cfg(test)]
                {
                    let hook = inner.held_persist_hook.lock().unwrap().clone();
                    if let Some(hook) = hook {
                        hook();
                    }
                }

                let audit_record = crate::queue_hold_store::HoldAuditRecord {
                    event: "held".to_owned(),
                    hold_id: hold_id_str.clone(),
                    partition: dispatch.submission.partition.as_str().to_owned(),
                    references: dispatch.references.clone(),
                    reasons: reasons.clone(),
                    termination_error: termination_error.clone(),
                    snapshot_unavailable,
                    basis: None,
                };
                let _ = crate::queue_hold_store::append_hold_audit(
                    &inner.options.journal_root,
                    &audit_record,
                );
            }

            let rec_state = PersistedRecordState {
                scope: scope.unwrap_or_default().to_owned(),
                hold_id: hold_id_str,
                references: dispatch.references.clone(),
                command: dispatch.submission.command.clone(),
                day: dispatch.submission.day.clone(),
                scheduler_name: dispatch.submission.scheduler_name.clone(),
                root,
                boot_id,
                supervisor_id,
                owner_uid: task_uid,
                bound_identities: bound_identities.clone(),
                bound_first_terminate_at: BTreeMap::new(),
                reasons: reasons.clone(),
                exit_code: Some(exit_code),
                termination_error: termination_error.clone(),
                snapshot_unavailable,
                created_unix: unix_seconds(),
                root_signalled: false,
                record_unreadable: false,
                root_unknown: false,
            };

            {
                let mut state = inner.state.lock().expect("queue state lock poisoned");
                state.active.remove(&dispatch.submission.reference);
                state.stopped_ticks.remove(&dispatch.submission.reference);
                state
                    .termination_attempts
                    .by_reference
                    .remove(&dispatch.submission.reference);
                state.held.insert(
                    dispatch.submission.partition.clone(),
                    HeldEntry {
                        dispatch: dispatch.clone(),
                        process: process.cloned(),
                        owner_uid: task_uid,
                        bound_identities,
                        bound_first_terminate_at: BTreeMap::new(),
                        first_held_at: Instant::now(),
                        first_held_at_unix: unix_seconds(),
                        reasons: reasons.clone(),
                        exit_code,
                        termination_error,
                        snapshot_unavailable,
                        persisted,
                        records: vec![rec_state],
                    },
                );
            }
            for reference in &dispatch.references {
                emit_queue_event(
                    &inner.options.queue_sink,
                    Some(TaskQueueEvent::Held {
                        partition: dispatch.submission.partition.clone(),
                        reference: reference.clone(),
                        command: dispatch.submission.command.clone(),
                        reasons: reasons.clone(),
                    }),
                );
            }
            inner.reaped.notify_all();
        }
    }
}

fn run_worker(inner: Arc<QueueInner>, dispatch: Dispatch) {
    let launching = {
        let mut state = inner.state.lock().unwrap();
        if state.shutdown {
            drop(state);
            record_completion(&inner, &dispatch, -1, "error".to_owned());
            return;
        }
        state.desktop_launches += 1;
        DesktopLaunch(inner.clone())
    };
    let primary = dispatch.submission.reference.clone();
    let task_uid = current_task_uid();
    let durable = inner.options.journal_root.is_absolute();

    let (scope, hold_id) = if durable {
        let observer = inner
            .tree_observer
            .lock()
            .expect("tree observer lock poisoned")
            .clone();
        let Some(scope) = inner.get_or_compute_current_scope(&*observer) else {
            put_back_and_hold_queue(&inner, dispatch, "supervisor identity unavailable");
            return;
        };
        let Some(hold_id) = new_hold_id(&inner, &dispatch.submission.partition, &scope) else {
            put_back_and_hold_queue(&inner, dispatch, "failed to generate hold id");
            return;
        };

        let record = crate::queue_hold_store::InFlightRecord {
            phase: "intent".to_owned(),
            hold_id: hold_id.clone(),
            partition: dispatch.submission.partition.as_str().to_owned(),
            references: dispatch.references.clone(),
            command: dispatch.submission.command.clone(),
            day: dispatch.submission.day.clone(),
            scheduler_name: dispatch.submission.scheduler_name.clone(),
            uid: task_uid,
            created_unix: unix_seconds(),
            root: None,
            group_id: None,
            bound: Vec::new(),
            exit_code: None,
            reasons: Vec::new(),
            termination_error: None,
            snapshot_unavailable: false,
            held: false,
        };
        let record_path = crate::queue_hold_store::partition_record_path(
            &inner.options.journal_root,
            &scope,
            &dispatch.submission.partition,
        );
        if crate::queue_hold_store::write_in_flight_record(&record_path, &record).is_err() {
            put_back_and_hold_queue(&inner, dispatch, "failed to write in-flight intent record");
            return;
        }
        {
            // The lane's older records are overwritten, and without a hold no
            // recheck has one still in hand.
            let mut state = inner.state.lock().expect("queue state lock poisoned");
            if state.queue_hold.is_none()
                && let Some(ids) = state.own_holds.get_mut(&dispatch.submission.partition)
            {
                ids.retain(|id, _| *id == hold_id);
            }
        }

        (Some(scope), Some(hold_id))
    } else {
        (None, None)
    };

    let spawner = Arc::clone(
        &inner
            .worker_spawner
            .lock()
            .expect("queue worker spawner lock poisoned"),
    );
    let timeout = dispatch.submission.cap;
    let spawn_res = if inner.state.lock().unwrap().shutdown {
        Err(QueueSpawnFailure::Clean(SpawnError::Spawn(io::Error::new(
            io::ErrorKind::Interrupted,
            "shutdown",
        ))))
    } else {
        spawner(
            exec_command(
                inner.options.task_binary.as_deref(),
                &worker_argv(&dispatch),
            ),
            SpawnOptions {
                journal_root: inner.options.journal_root.clone(),
                reference: primary.clone(),
                day: dispatch.submission.day.clone(),
                sink: inner.options.process_sink.clone(),
                environment: {
                    let mut environment = inner.options.child_environment.clone();
                    if primary.starts_with("import:") {
                        environment.insert(IMPORT_REFERENCE.into(), primary.clone().into());
                    }
                    if dispatch.daily_catchup_admission.is_some() {
                        environment.insert(DAILY_REFERENCE.into(), primary.clone().into());
                    }
                    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
                    {
                        environment.remove(std::ffi::OsStr::new("SOLSTONE_CONVEY_PORT"));
                        environment.extend(solstone_core_local_endpoint::internal_environment(
                            &inner.options.journal_root,
                        ));
                    }
                    if is_analysis_command(&dispatch.submission.command) {
                        environment.insert(
                            WORK_PRIORITY_ENV.into(),
                            dispatch.priority.to_string().into(),
                        );
                    }
                    if let Some(scheduler_name) = &dispatch.submission.scheduler_name {
                        environment.insert(SCHEDULED_TASK_ENV.into(), scheduler_name.into());
                    }
                    environment
                },
            },
            timeout,
        )
    };

    let (process, live_failure) = match spawn_res {
        Ok(proc) => (proc, false),
        Err(QueueSpawnFailure::Clean(_)) => {
            if let (Some(scope), true) = (&scope, durable) {
                let record_path = crate::queue_hold_store::partition_record_path(
                    &inner.options.journal_root,
                    scope,
                    &dispatch.submission.partition,
                );
                let _ = std::fs::remove_file(&record_path);
            }
            record_completion(&inner, &dispatch, -1, "error".to_owned());
            return;
        }
        Err(QueueSpawnFailure::Live(authority)) => {
            let proc: QueueProcessHandle =
                Arc::new(Mutex::new(Box::new(ManagedQueueProcess(*authority))));
            (proc, true)
        }
    };

    let (pid, root_identity) = {
        let proc = process.lock().unwrap_or_else(|p| p.into_inner());
        (proc.pid(), proc.exact_identity().map(|i| i.instance))
    };

    // Publish the child before the next disk write. Either shutdown
    // snapshots it or this worker takes responsibility for termination.
    let started_at = Instant::now();
    let retire = {
        let mut state = inner.state.lock().expect("queue state lock poisoned");
        if live_failure || state.shutdown {
            Some(state.stop_deadline)
        } else {
            state.active.insert(
                primary.clone(),
                ActiveEntry {
                    cap: timeout,
                    partition: dispatch.submission.partition.clone(),
                    command: dispatch.submission.command.clone(),
                    started_at,
                    pid,
                    owner_uid: task_uid,
                    process: Arc::clone(&process),
                    termination_error: None,
                    snapshot_unavailable: false,
                    bound_identities: Vec::new(),
                },
            );
            None
        }
    };
    if let Some(deadline) = retire {
        let term_evidence = {
            let mut child = process.lock().unwrap_or_else(|p| p.into_inner());
            match deadline {
                Some(deadline) => child.terminate_exact_until_evidence(deadline),
                None => child.terminate_exact_evidence(CAP_TERMINATION_TIMEOUT),
            }
        };
        let term_err = match term_evidence.result {
            Ok(_) => None,
            Err(e) => Some(e.to_string()),
        };
        let snap_unavail = term_evidence.snapshot.is_none();
        let bound_identities = term_evidence
            .snapshot
            .as_ref()
            .map(|s| {
                s.descendants
                    .iter()
                    .filter(|d| d.uid == task_uid)
                    .map(|d| {
                        let pid = d.pid as u32;
                        let birth = s
                            .descendant_births
                            .get(&d.pid)
                            .copied()
                            .unwrap_or_else(ProcessBirth::unknown);
                        LaunchedProcessIdentity {
                            instance: ProcessInstance { pid, birth },
                            uid: d.uid,
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        {
            let mut child = process.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(deadline) = deadline {
                if !child.cleanup_until(deadline) {
                    child.detach_after_bounded_shutdown();
                }
            } else {
                child.cleanup();
            }
        }
        handle_worker_exit(
            &inner,
            &dispatch,
            Some(&process),
            task_uid,
            bound_identities,
            -1,
            false,
            term_err,
            snap_unavail,
            scope.as_deref(),
            hold_id.as_deref(),
            root_identity,
        );
        return;
    }

    drop(launching);
    if let (Some(scope), Some(hold_id), true) = (&scope, &hold_id, durable) {
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: hold_id.clone(),
            partition: dispatch.submission.partition.as_str().to_owned(),
            references: dispatch.references.clone(),
            command: dispatch.submission.command.clone(),
            day: dispatch.submission.day.clone(),
            scheduler_name: dispatch.submission.scheduler_name.clone(),
            uid: task_uid,
            created_unix: unix_seconds(),
            root: root_identity,
            group_id: root_identity.as_ref().map(|r| r.pid),
            bound: Vec::new(),
            exit_code: None,
            reasons: Vec::new(),
            termination_error: None,
            snapshot_unavailable: false,
            held: false,
        };
        let record_path = crate::queue_hold_store::partition_record_path(
            &inner.options.journal_root,
            scope,
            &dispatch.submission.partition,
        );
        let _ = crate::queue_hold_store::write_in_flight_record(&record_path, &record);
    }

    emit_queue_event(
        &inner.options.queue_sink,
        Some(TaskQueueEvent::Started {
            partition: dispatch.submission.partition.clone(),
            reference: primary.clone(),
            command: dispatch.submission.command.clone(),
        }),
    );
    let (exit_code, term_err, snap_unavail, bound_identities) = loop {
        let poll_result = catch_unwind(AssertUnwindSafe(|| {
            process.lock().unwrap_or_else(|p| p.into_inner()).poll()
        }));
        match poll_result {
            Ok(Ok(Some(code))) => {
                let (term_err, snap_unavail, bound_identities) = {
                    let state = inner.state.lock().expect("queue state lock poisoned");
                    state
                        .active
                        .get(&primary)
                        .map(|a| {
                            (
                                a.termination_error.clone(),
                                a.snapshot_unavailable,
                                a.bound_identities.clone(),
                            )
                        })
                        .unwrap_or_default()
                };
                break (code, term_err, snap_unavail, bound_identities);
            }
            Ok(Ok(None)) => thread::sleep(POLL_INTERVAL),
            Ok(Err(_)) => {
                let term_evidence = process
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .terminate_exact_evidence(CAP_TERMINATION_TIMEOUT);
                let err = match term_evidence.result {
                    Ok(_) => None,
                    Err(e) => Some(e.to_string()),
                };
                let snap = term_evidence.snapshot.is_none();
                let bound_identities = term_evidence
                    .snapshot
                    .as_ref()
                    .map(|s| {
                        s.descendants
                            .iter()
                            .filter(|d| d.uid == task_uid)
                            .map(|d| {
                                let pid = d.pid as u32;
                                let birth = s
                                    .descendant_births
                                    .get(&d.pid)
                                    .copied()
                                    .unwrap_or_else(ProcessBirth::unknown);
                                LaunchedProcessIdentity {
                                    instance: ProcessInstance { pid, birth },
                                    uid: d.uid,
                                }
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                break (-1, err, snap, bound_identities);
            }
            Err(_) => {
                handle_worker_exit(
                    &inner,
                    &dispatch,
                    Some(&process),
                    task_uid,
                    Vec::new(),
                    -1,
                    true,
                    None,
                    false,
                    scope.as_deref(),
                    hold_id.as_deref(),
                    root_identity,
                );
                return;
            }
        }
    };
    process.lock().unwrap_or_else(|p| p.into_inner()).cleanup();
    handle_worker_exit(
        &inner,
        &dispatch,
        Some(&process),
        task_uid,
        bound_identities,
        exit_code,
        false,
        term_err,
        snap_unavail,
        scope.as_deref(),
        hold_id.as_deref(),
        root_identity,
    );
}

fn record_completion(
    inner: &QueueInner,
    dispatch: &Dispatch,
    exit_code: i32,
    default_status: String,
) {
    let status = {
        let mut state = inner.state.lock().expect("queue state lock poisoned");
        state.active.remove(&dispatch.submission.reference);
        state.stopped_ticks.remove(&dispatch.submission.reference);
        state
            .termination_attempts
            .by_reference
            .remove(&dispatch.submission.reference);
        let status = if state.timeout_marked.remove(&dispatch.submission.reference) {
            TIMEOUT_EXIT_STATUS.to_owned()
        } else {
            default_status
        };
        if state.history.len() == HISTORY_LIMIT {
            state.history.pop_front();
        }
        let record = TaskHistoryRecord {
            partition: dispatch.submission.partition.clone(),
            command: dispatch.submission.command.clone(),
            reference: dispatch.submission.reference.clone(),
            ended_at: SystemTime::now(),
            exit_status: status.clone(),
            scheduler_name: dispatch.submission.scheduler_name.clone(),
        };
        state
            .recovery
            .record(&record, dispatch.day_request.as_ref());
        state.history.push_back(record);
        inner.reaped.notify_all();
        status
    };
    if let (Some(provenance), Some(admission)) = (
        &dispatch.submission.daily_catchup_provenance,
        &dispatch.daily_catchup_admission,
    ) {
        let timed_out = status == TIMEOUT_EXIT_STATUS;
        if let Err(error) = record_daily_catchup_outcome_with_roots(
            &inner.options.journal_root,
            &provenance.day,
            &dispatch.submission.reference,
            admission.generation,
            &admission.fingerprint,
            DailyCatchupOutcome {
                success: exit_code == 0 && !timed_out,
                timed_out,
                timeout_seconds: timed_out.then_some(dispatch.submission.cap.as_secs_f64()),
                ended_at: unix_seconds_f64(),
                exit_code,
                exit_status: status,
            },
            inner
                .daily_talent_roots
                .as_ref()
                .map(|(talent, apps)| (talent.as_path(), apps.as_path())),
        ) {
            eprintln!("failed to record daily catchup outcome: {error}");
        }
    }
    for reference in &dispatch.references {
        emit_queue_event(
            &inner.options.queue_sink,
            Some(TaskQueueEvent::Stopped {
                partition: dispatch.submission.partition.clone(),
                reference: reference.clone(),
                command: dispatch.submission.command.clone(),
                exit_code,
            }),
        );
    }
}

/// Shutdown reports a held reference as forced rather than waiting for it:
/// only `enforce_deadlines` releases a held partition, and the supervisor has
/// stopped calling it by the time it shuts the queue down.
fn holds_any(state: &QueueState, references: &[String]) -> bool {
    state
        .held
        .values()
        .any(|held| references.contains(&held.dispatch.submission.reference))
}

fn finish_worker(inner: &QueueInner, partition: &Partition, reference: &str) -> Vec<Dispatch> {
    retire_reservation(inner, partition, reference)
}

/// Free a lane and pick again.
fn retire_reservation(inner: &QueueInner, partition: &Partition, reference: &str) -> Vec<Dispatch> {
    let selection = Selection::read(inner);
    let (dispatches, events) = {
        let mut state = inner.state.lock().expect("queue state lock poisoned");
        if state.held.contains_key(partition)
            || state
                .running
                .get(partition)
                .map(|slot| slot.reference.as_str())
                != Some(reference)
        {
            return Vec::new();
        }
        release_lane(&mut state, inner, partition);
        inner.reaped.notify_all();
        let dispatches = take_ready(&mut state, selection);
        let mut changed = BTreeSet::from([partition.clone()]);
        changed.extend(dispatches.iter().map(|d| d.submission.partition.clone()));
        let events = changed
            .iter()
            .map(|p| queue_changed_event(&state, p))
            .collect::<Vec<_>>();
        (dispatches, events)
    };
    for event in events {
        emit_queue_event(&inner.options.queue_sink, Some(event));
    }
    dispatches
}

fn queue_changed_event(state: &QueueState, partition: &Partition) -> TaskQueueEvent {
    let queue: Vec<_> = state
        .queues
        .get(partition)
        .map(|queue| {
            queue
                .iter()
                .map(|entry| QueuedTaskSnapshot {
                    references: entry.references.clone(),
                    command: entry.command.clone(),
                    day: entry.day.clone(),
                    scheduler_name: entry.scheduler_name.clone(),
                })
                .collect()
        })
        .unwrap_or_default();
    TaskQueueEvent::QueueChanged {
        partition: partition.clone(),
        running_reference: state
            .running
            .get(partition)
            .map(|slot| slot.reference.clone())
            .or_else(|| {
                state
                    .held
                    .get(partition)
                    .map(|h| h.dispatch.submission.reference.clone())
            }),
        queued_depth: queue.len(),
        queue,
    }
}

fn emit_queue_event(sink: &Option<Arc<dyn TaskQueueEventSink>>, event: Option<TaskQueueEvent>) {
    if let (Some(sink), Some(event)) = (sink, event) {
        let _ = catch_unwind(AssertUnwindSafe(|| sink.emit(event)));
    }
}

struct DeadlineSnapshot {
    reference: String,
    pid: u32,
    started_at: Instant,
    cap: Duration,
    timeout_marked: bool,
    stopped_ticks: u8,
}

#[derive(Default)]
struct DeadlineProposal {
    timeout_add: BTreeSet<String>,
    stopped_set: BTreeMap<String, u8>,
    stopped_remove: BTreeSet<String>,
    terminate: BTreeSet<String>,
}

fn start_termination(
    inner: Arc<QueueInner>,
    reference: String,
    token: u64,
    process: QueueProcessHandle,
    timeout: Duration,
) {
    let thread_inner = Arc::clone(&inner);
    let thread_reference = reference.clone();
    #[cfg(test)]
    let spawned = {
        let spawner = Arc::clone(
            &inner
                .worker_thread_spawner
                .lock()
                .expect("queue worker-thread spawner lock poisoned"),
        );
        spawner(Box::new(move || {
            terminate_process(&thread_inner, &thread_reference, token, process, timeout)
        }))
    };
    #[cfg(not(test))]
    let spawned = thread::Builder::new().spawn(move || {
        terminate_process(&thread_inner, &thread_reference, token, process, timeout)
    });
    match spawned {
        Ok(handle) => {
            #[cfg(test)]
            {
                inner
                    .worker_threads
                    .lock()
                    .expect("queue worker registry lock poisoned")
                    .push(handle);
                inner.worker_threads_changed.notify_all();
            }
            #[cfg(not(test))]
            drop(handle);
        }
        Err(_) => {
            let mut state = inner.state.lock().expect("queue state lock poisoned");
            if let Some(active) = state.active.get_mut(&reference) {
                active.termination_error = Some("failed to spawn termination thread".to_owned());
            }
            state.termination_attempts.finish(&reference, token);
        }
    }
}

fn terminate_process(
    inner: &QueueInner,
    reference: &str,
    token: u64,
    process: QueueProcessHandle,
    timeout: Duration,
) {
    let term_evidence = process
        .lock()
        .expect("managed process lock poisoned")
        .terminate_exact_evidence(timeout);
    let term_err = match term_evidence.result {
        Ok(_) => None,
        Err(error) => Some(error.to_string()),
    };
    let snap_unavail = term_evidence.snapshot.is_none();
    let bound_identities = term_evidence
        .snapshot
        .as_ref()
        .map(|s| {
            s.descendants
                .iter()
                .map(|d| {
                    let pid = d.pid as u32;
                    let birth = s
                        .descendant_births
                        .get(&d.pid)
                        .copied()
                        .unwrap_or_else(ProcessBirth::unknown);
                    LaunchedProcessIdentity {
                        instance: ProcessInstance { pid, birth },
                        uid: d.uid,
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    {
        let mut state = inner.state.lock().expect("queue state lock poisoned");
        if let Some(active) = state.active.get_mut(reference) {
            active.termination_error = term_err;
            active.snapshot_unavailable = snap_unavail;
            active.bound_identities = bound_identities;
        }
        state.termination_attempts.finish(reference, token);
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn unix_seconds_f64() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;
    use std::sync::{Barrier, Condvar, mpsc};

    use super::*;
    use crate::cap::{DEFAULT_TASK_MAX_RUNTIME, DefaultCapResolver};
    #[cfg(unix)]
    use crate::process::Disposition;
    use crate::process::{
        CensusRow, Descendant, ExecutionState, InstanceCensus, InstanceVerdict,
        LaunchedProcessIdentity, ProcessBirth, ProcessInstance, ProcessTreeSnapshot,
    };
    use crate::queue_hold::ReasonCode;
    use crate::request::{BusTaskRequest, DailyCatchupProvenance, TaskArgv};

    mod recheck;

    fn test_birth(token: u64) -> ProcessBirth {
        #[cfg(target_os = "linux")]
        {
            ProcessBirth::linux(token, 0, 100)
        }
        #[cfg(target_os = "macos")]
        {
            ProcessBirth::macos(token as i64)
        }
        #[cfg(windows)]
        {
            ProcessBirth::windows(token)
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        {
            ProcessBirth::linux(token, 0, 100)
        }
    }

    struct FixedCap(u64);
    impl CapResolver for FixedCap {
        fn cap_for(&self, _partition: &Partition) -> Duration {
            Duration::from_secs(self.0)
        }
    }

    #[test]
    fn only_a_command_resolved_to_the_task_binary_is_a_journal_binary_worker() {
        let binary = Path::new("/opt/solstone/bin/solstone-core-journal");
        let journal = exec_command(Some(binary), &["journal".to_owned(), "think".to_owned()]);
        assert!(is_task_binary_command(Some(binary), &journal));
        for other in [
            vec!["/usr/bin/llama-server".to_owned()],
            vec!["journal".to_owned(), "think".to_owned()],
        ] {
            assert!(!is_task_binary_command(Some(binary), &other), "{other:?}");
        }
        assert!(!is_task_binary_command(None, &journal));
    }

    /// A journal-binary task worker, run as this test binary's admission
    /// probe: it must record its own admission before work, see the hosted
    /// names itself, and pass none of them to its own children. The same
    /// probe launched as a third-party command gets no injection.
    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn a_journal_binary_task_worker_records_itself_and_its_children_inherit_no_launch_names() {
        use crate::lifecycle::{HostedServiceKind, ParentLossLedger};
        const PROBE_ENV: &str = "SOLSTONE_TEST_ADMISSION_PROBE";
        const PROBE_REPORT_ENV: &str = "SOLSTONE_TEST_ADMISSION_PROBE_REPORT";
        const PROBE_TEST: &str = "process::platform::authority::tests::admission_probe_child";

        let root = tempfile::Builder::new()
            .prefix("queue-worker-admission-")
            .tempdir_in("/var/tmp")
            .expect("journal");
        let ledger = ParentLossLedger::open(root.path()).expect("ledger");
        let supervisor = ProcessInstance {
            pid: 10,
            birth: test_birth(1),
        };
        let active = ledger
            .reserve_generation(supervisor, [HostedServiceKind::Sense])
            .expect("reserve");
        ledger.initialize_record(&active).expect("record");
        let coordinator = ProcessInstance {
            pid: 20,
            birth: test_birth(2),
        };
        ledger
            .persist_coordinator_identity(active.generation, coordinator)
            .expect("coordinator");
        ledger
            .mark_admitting(active.generation, coordinator)
            .expect("admitting");
        let generation_path = ledger.generation_path(active.generation);

        let binary = std::env::current_exe().expect("test binary");
        let queued: Vec<String> = [
            "journal",
            "--exact",
            PROBE_TEST,
            "--nocapture",
            "--test-threads=1",
        ]
        .map(str::to_owned)
        .to_vec();
        let run = |name: &str, command: Vec<String>, journal_binary: bool| {
            let report = root.path().join(format!("{name}.report"));
            let environment = BTreeMap::from([
                (OsString::from(PROBE_ENV), OsString::from("worker")),
                (
                    OsString::from(PROBE_REPORT_ENV),
                    report.clone().into_os_string(),
                ),
                // A third-party worker still needs to know where to look.
                (
                    OsString::from("SOLSTONE_JOURNAL"),
                    root.path().as_os_str().to_owned(),
                ),
            ]);
            let Ok(handle) = spawn_managed_queue_process(
                root.path().to_path_buf(),
                command,
                SpawnOptions {
                    journal_root: root.path().to_path_buf(),
                    reference: name.to_owned(),
                    day: None,
                    sink: None,
                    environment,
                },
                Duration::from_secs(60),
                journal_binary,
            ) else {
                panic!("{name}: task worker launch failed");
            };
            let deadline = Instant::now() + Duration::from_secs(60);
            let code = loop {
                if let Some(code) = handle.lock().expect("worker").poll().expect("poll") {
                    break code;
                }
                assert!(Instant::now() < deadline, "{name}: worker did not exit");
                thread::sleep(Duration::from_millis(10));
            };
            (code, fs::read_to_string(report).unwrap_or_default())
        };

        let command = exec_command(Some(&binary), &queued);
        assert!(is_task_binary_command(Some(&binary), &command));
        let (code, report) = run("journal-worker", command, true);
        assert_eq!(code, 0, "{report}");
        assert_eq!(report, "own=1\nacked=1\nraw=0\nmanaged=0\n");
        // Reaped and discharged, with the worker's own acknowledgement kept.
        assert_eq!(
            fs::read_dir(generation_path.join("admissions"))
                .expect("admissions")
                .count(),
            0
        );
        let discharged: Vec<_> = fs::read_dir(generation_path.join("discharged"))
            .expect("discharged")
            .map(|entry| entry.expect("entry").path())
            .collect();
        assert_eq!(discharged.len(), 1);
        for drop in [
            "intent.json",
            "acknowledgement.json",
            "spawn-identity.json",
            "result.json",
        ] {
            assert!(discharged[0].join(drop).is_file(), "{drop}");
        }

        let mut third_party = vec![binary.display().to_string()];
        third_party.extend(queued[1..].iter().cloned());
        let (code, report) = run("third-party", third_party, false);
        assert_eq!(code, 0, "{report}");
        assert_eq!(report, "own=0\nacked=0\nraw=0\nmanaged=0\n");
    }

    #[test]
    fn exec_command_resolves_bare_journal_argv0_to_the_supervisors_sibling_binary() {
        let binary = Path::new("/usr/local/lib/solstone-runtime/bin/solstone-core-journal");
        let submitted = vec![
            "journal".to_owned(),
            "think".to_owned(),
            "-v".to_owned(),
            "--day".to_owned(),
            "20260921".to_owned(),
        ];
        assert_eq!(
            exec_command(Some(binary), &submitted),
            vec![
                binary.display().to_string(),
                "think".to_owned(),
                "-v".to_owned(),
                "--day".to_owned(),
                "20260921".to_owned(),
            ]
        );
        // The wire form used for dedup/classification/history is never mutated in place.
        assert_eq!(submitted[0], "journal");
    }

    #[test]
    fn exec_command_launches_solstone_journal_as_its_journal_alias() {
        let binary = Path::new("/usr/local/lib/solstone-runtime/bin/solstone-core-journal");
        let submitted = ["solstone", "journal", "think", "--day", "20260921"]
            .map(str::to_owned)
            .to_vec();
        assert_eq!(
            exec_command(Some(binary), &submitted),
            vec![
                binary.display().to_string(),
                "think".to_owned(),
                "--day".to_owned(),
                "20260921".to_owned(),
            ]
        );
        assert_eq!(exec_command(None, &submitted), submitted);
    }

    #[test]
    fn exec_command_keeps_the_namespace_for_the_canonical_sibling() {
        let binary = Path::new("/install/bin/solstone.exe");
        for submitted in [
            ["journal", "think", "--day", "20260921"]
                .map(str::to_owned)
                .to_vec(),
            ["solstone", "journal", "think", "--day", "20260921"]
                .map(str::to_owned)
                .to_vec(),
        ] {
            assert_eq!(
                exec_command(Some(binary), &submitted),
                [
                    binary.display().to_string(),
                    "journal".into(),
                    "think".into(),
                    "--day".into(),
                    "20260921".into()
                ]
            );
        }
    }

    #[test]
    fn exec_command_leaves_argv_untouched_without_a_resolved_binary() {
        let submitted = vec!["journal".to_owned(), "heartbeat".to_owned()];
        assert_eq!(exec_command(None, &submitted), submitted);
    }

    #[test]
    fn exec_command_does_not_rewrite_a_command_that_is_not_the_bare_journal_reentry() {
        let binary = Path::new("/usr/local/lib/solstone-runtime/bin/solstone-core-journal");
        let submitted = vec!["/bin/sleep".to_owned(), "60".to_owned()];
        assert_eq!(exec_command(Some(binary), &submitted), submitted);
    }

    #[test]
    fn exec_command_leaves_absolute_solstone_exe_journal_argv_untouched() {
        let binary = Path::new("/install/bin/solstone.exe");
        let submitted = vec![
            "/install/bin/solstone.exe".to_owned(),
            "journal".to_owned(),
            "brain".to_owned(),
            "refresh".to_owned(),
        ];
        let result = exec_command(Some(binary), &submitted);
        assert_eq!(result, submitted);
        assert_eq!(result.iter().filter(|arg| *arg == "journal").count(), 1);
    }

    #[test]
    fn windows_queue_argv_rewrites_bare_and_canonical_journal_commands_to_solstone_exe() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bin_dir = temp.path();
        let expected_solstone = bin_dir.join("solstone.exe").to_str().unwrap().to_owned();

        for journal_exe_present in [false, true] {
            if journal_exe_present {
                std::fs::write(bin_dir.join("journal.exe"), b"stub").unwrap();
            } else {
                let _ = std::fs::remove_file(bin_dir.join("journal.exe"));
            }

            let commands: Vec<Vec<String>> = vec![
                vec!["journal".into(), "heartbeat".into()],
                vec!["journal.exe".into(), "heartbeat".into()],
                vec![
                    bin_dir.join("journal.exe").to_str().unwrap().into(),
                    "heartbeat".into(),
                ],
                vec!["solstone".into(), "journal".into(), "heartbeat".into()],
                vec!["solstone.exe".into(), "journal".into(), "heartbeat".into()],
                vec![
                    bin_dir.join("solstone.exe").to_str().unwrap().into(),
                    "journal".into(),
                    "heartbeat".into(),
                ],
            ];

            for cmd in commands {
                let rewritten = resolve_windows_queue_argv(bin_dir, &cmd)
                    .unwrap_or_else(|| panic!("failed to resolve for {cmd:?}"));
                assert_eq!(rewritten[0], expected_solstone, "failed for {cmd:?}");
                assert_eq!(rewritten[1], "journal", "failed for {cmd:?}");
                assert_eq!(&rewritten[2..], &["heartbeat"], "failed for {cmd:?}");
            }
        }
    }

    #[test]
    fn windows_queue_argv_leaves_unrelated_command_untouched() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bin_dir = temp.path();

        assert_eq!(
            resolve_windows_queue_argv(bin_dir, &["/opt/tools/journal".into(), "backup".into()]),
            None
        );
        assert_eq!(
            resolve_windows_queue_argv(bin_dir, &["/bin/sleep".into(), "60".into()]),
            None
        );
        assert_eq!(
            resolve_windows_queue_argv(
                bin_dir,
                &["solstone".into(), "call".into(), "journal".into()]
            ),
            None
        );
        assert_eq!(
            resolve_windows_queue_argv(
                bin_dir,
                &[
                    "/install/bin/solstone.exe".into(),
                    "journal".into(),
                    "heartbeat".into()
                ]
            ),
            None
        );
        assert_eq!(
            resolve_windows_queue_argv(
                bin_dir,
                &[
                    "C:\\install\\bin\\solstone.exe".into(),
                    "journal".into(),
                    "heartbeat".into()
                ]
            ),
            None
        );
        assert_eq!(resolve_windows_queue_argv(bin_dir, &[]), None);
    }

    #[test]
    fn exec_command_and_partition_preserve_historical_and_canonical_schedule_arrays() {
        let unix_binary = Path::new("/opt/solstone/bin/solstone-core-journal");
        let win_binary = Path::new("/install/bin/solstone.exe");

        let test_cases: Vec<(&[&str], &[&str])> = vec![
            (&["journal", "heartbeat"], &["heartbeat"]),
            (
                &["journal", "think", "--weekly", "-v"],
                &["think", "--weekly", "-v"],
            ),
            (&["journal", "think", "--cadence"], &["think", "--cadence"]),
            (&["journal", "brain", "refresh"], &["brain", "refresh"]),
            (&["journal", "facet-candidates"], &["facet-candidates"]),
            (
                &["journal", "indexer", "--rebuild-edges"],
                &["indexer", "--rebuild-edges"],
            ),
            (
                &["journal", "maintenance", "run", "<id>"],
                &["maintenance", "run", "<id>"],
            ),
        ];

        for (historical_slice, tail) in test_cases {
            let historical: Vec<String> =
                historical_slice.iter().map(|s| (*s).to_owned()).collect();
            let canonical = crate::partition::canonical_journal_command(tail.iter().copied());

            assert_eq!(
                crate::partition::partition_for(&historical),
                crate::partition::partition_for(&canonical),
                "partition mismatch for {historical:?}"
            );

            // Unix task binary: file name solstone-core-journal
            let unix_launched_hist = exec_command(Some(unix_binary), &historical);
            let unix_launched_canon = exec_command(Some(unix_binary), &canonical);
            assert_eq!(
                unix_launched_hist, unix_launched_canon,
                "Unix argv mismatch for {historical:?}"
            );
            assert_eq!(unix_launched_hist[0], unix_binary.display().to_string());
            assert_eq!(&unix_launched_hist[1..], tail);

            // Windows task binary: file name solstone.exe
            let win_launched_hist = exec_command(Some(win_binary), &historical);
            let win_launched_canon = exec_command(Some(win_binary), &canonical);
            assert_eq!(
                win_launched_hist, win_launched_canon,
                "Windows argv mismatch for {historical:?}"
            );
            assert_eq!(win_launched_hist[0], win_binary.display().to_string());
            assert_eq!(win_launched_hist[1], "journal");
            assert_eq!(&win_launched_hist[2..], tail);
        }
    }

    struct FakeTreeObserver {
        census: Mutex<Option<InstanceCensus>>,
        verdicts: Mutex<BTreeMap<u32, InstanceVerdict>>,
        #[cfg(unix)]
        owners: Mutex<BTreeMap<u32, ProcessOwner>>,
        job_quiescent: Mutex<Option<Result<bool, io::Error>>>,
        signals: Mutex<Vec<(ProcessInstance, SignalKind)>>,
        boot_id: Mutex<Option<String>>,
        supervisor_id: Mutex<Option<ProcessInstance>>,
        descendant_trees: Mutex<BTreeMap<u32, Result<Vec<ProcessInstance>, ()>>>,
    }

    impl Default for FakeTreeObserver {
        fn default() -> Self {
            Self {
                census: Mutex::new(None),
                verdicts: Mutex::new(BTreeMap::new()),
                #[cfg(unix)]
                owners: Mutex::new(BTreeMap::new()),
                job_quiescent: Mutex::new(None),
                signals: Mutex::new(Vec::new()),
                boot_id: Mutex::new(Some("boot".to_owned())),
                supervisor_id: Mutex::new(Some(ProcessInstance {
                    pid: 1,
                    birth: ProcessBirth::linux(1, 0, 100),
                })),
                descendant_trees: Mutex::new(BTreeMap::new()),
            }
        }
    }

    impl TreeObserver for FakeTreeObserver {
        #[cfg(unix)]
        fn census_group(&self, _pgid: i32, _deadline: Option<Instant>) -> InstanceCensus {
            self.census
                .lock()
                .unwrap()
                .clone()
                .unwrap_or(InstanceCensus::Complete(Vec::new()))
        }

        fn observe(&self, instance: &ProcessInstance) -> InstanceVerdict {
            self.verdicts
                .lock()
                .unwrap()
                .get(&instance.pid)
                .cloned()
                .unwrap_or(InstanceVerdict::NotSameOrExited)
        }

        #[cfg(unix)]
        fn process_owner(&self, pid: u32) -> ProcessOwner {
            self.owners
                .lock()
                .unwrap()
                .get(&pid)
                .cloned()
                .unwrap_or_else(|| ProcessOwner::Uid(current_task_uid()))
        }

        fn signal_exact(
            &self,
            target: ProcessInstance,
            signal: SignalKind,
        ) -> Result<(), TerminationError> {
            self.signals.lock().unwrap().push((target, signal));
            Ok(())
        }

        fn job_quiescent(&self) -> Result<bool, io::Error> {
            self.job_quiescent
                .lock()
                .unwrap()
                .as_ref()
                .map(|res| match res {
                    Ok(b) => Ok(*b),
                    Err(_) => Err(io::Error::other("fake job query failed")),
                })
                .unwrap_or(Ok(true))
        }

        fn boot_identity(&self) -> Option<String> {
            self.boot_id.lock().unwrap().clone()
        }

        fn supervisor_identity(&self) -> Option<ProcessInstance> {
            *self.supervisor_id.lock().unwrap()
        }

        fn descendant_tree(
            &self,
            root: &ProcessInstance,
            _owner_uid: u32,
        ) -> Result<Vec<ProcessInstance>, ()> {
            self.descendant_trees
                .lock()
                .unwrap()
                .get(&root.pid)
                .cloned()
                .unwrap_or(Ok(vec![]))
        }
    }

    enum Poll {
        Error,
        Panic,
        Complete(i32),
        Gate {
            arrived: Arc<Barrier>,
            release: Arc<Barrier>,
            code: i32,
        },
    }

    struct FakeProcess {
        pid: u32,
        polls: VecDeque<Poll>,
        terminate_error: bool,
        cleanups: Arc<std::sync::atomic::AtomicUsize>,
        birth: ProcessBirth,
        snapshot: Option<ProcessTreeSnapshot>,
    }

    impl FakeProcess {
        fn idle(pid: u32, cleanups: Arc<std::sync::atomic::AtomicUsize>) -> Self {
            Self {
                pid,
                polls: VecDeque::new(),
                terminate_error: false,
                cleanups,
                birth: test_birth(100),
                snapshot: None,
            }
        }

        #[allow(dead_code)]
        fn poll_error(pid: u32, cleanups: Arc<std::sync::atomic::AtomicUsize>) -> Self {
            Self {
                pid,
                polls: VecDeque::from([Poll::Error]),
                terminate_error: true,
                cleanups,
                birth: test_birth(100),
                snapshot: None,
            }
        }

        fn poll_panic(pid: u32, cleanups: Arc<std::sync::atomic::AtomicUsize>) -> Self {
            Self {
                pid,
                polls: VecDeque::from([Poll::Panic]),
                terminate_error: false,
                cleanups,
                birth: test_birth(100),
                snapshot: None,
            }
        }

        fn complete(pid: u32, cleanups: Arc<std::sync::atomic::AtomicUsize>) -> Self {
            Self {
                pid,
                polls: VecDeque::from([Poll::Complete(0)]),
                terminate_error: false,
                cleanups,
                birth: test_birth(100),
                snapshot: None,
            }
        }

        fn gated(
            arrived: Arc<Barrier>,
            release: Arc<Barrier>,
            cleanups: Arc<std::sync::atomic::AtomicUsize>,
        ) -> Self {
            Self {
                pid: 1,
                polls: VecDeque::from([Poll::Gate {
                    arrived,
                    release,
                    code: 0,
                }]),
                terminate_error: false,
                cleanups,
                birth: test_birth(100),
                snapshot: None,
            }
        }
    }

    impl QueueProcess for FakeProcess {
        fn pid(&self) -> u32 {
            self.pid
        }

        fn poll(&mut self) -> io::Result<Option<i32>> {
            match self.polls.pop_front() {
                Some(Poll::Error) => Err(io::Error::other("poll failure")),
                Some(Poll::Panic) => panic!("injected poll panic"),
                Some(Poll::Complete(code)) => Ok(Some(code)),
                Some(Poll::Gate {
                    arrived,
                    release,
                    code,
                }) => {
                    arrived.wait();
                    release.wait();
                    Ok(Some(code))
                }
                None => Ok(None),
            }
        }

        fn terminate_exact(
            &mut self,
            _timeout: Duration,
        ) -> Result<TerminationOutcome, TerminationError> {
            if self.terminate_error {
                Err(TerminationError::ParentGraceTimeout)
            } else {
                Ok(TerminationOutcome::Graceful { exit_code: None })
            }
        }

        fn terminate_exact_until(
            &mut self,
            _deadline: Instant,
        ) -> Result<TerminationOutcome, TerminationError> {
            self.terminate_exact(Duration::ZERO)
        }

        /// Panics when a panic is the next thing left to do.
        fn cleanup(&mut self) {
            self.cleanups
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if let Some(Poll::Panic) = self.polls.front() {
                self.polls.clear();
                panic!("injected cleanup panic");
            }
        }

        fn cleanup_until(&mut self, _deadline: Instant) -> bool {
            self.cleanup();
            true
        }

        fn detach_after_bounded_shutdown(&mut self) {}

        fn last_termination_snapshot(&self) -> Option<ProcessTreeSnapshot> {
            self.snapshot.clone()
        }

        fn terminate_exact_evidence(
            &mut self,
            timeout: Duration,
        ) -> crate::process::TerminationEvidence {
            let result = self.terminate_exact(timeout);
            crate::process::TerminationEvidence {
                result,
                snapshot: self.snapshot.clone(),
            }
        }

        fn terminate_exact_until_evidence(
            &mut self,
            deadline: Instant,
        ) -> crate::process::TerminationEvidence {
            let result = self.terminate_exact_until(deadline);
            crate::process::TerminationEvidence {
                result,
                snapshot: self.snapshot.clone(),
            }
        }

        fn exact_identity(&self) -> Option<LaunchedProcessIdentity> {
            Some(LaunchedProcessIdentity {
                instance: ProcessInstance {
                    pid: self.pid,
                    birth: self.birth,
                },
                uid: current_task_uid(),
            })
        }
    }

    enum SpawnPlan {
        Failure,
        #[allow(dead_code)]
        LiveFailure(Box<LaunchAuthority>),
        Process(FakeProcess),
        Panic(&'static str),
    }

    fn plan_spawner(plans: VecDeque<SpawnPlan>) -> QueueProcessSpawner {
        let plans = Mutex::new(plans);
        Arc::new(
            move |_, _, _| match plans.lock().expect("fake plans").pop_front() {
                Some(SpawnPlan::Failure) => Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand)),
                Some(SpawnPlan::LiveFailure(authority)) => Err(QueueSpawnFailure::Live(authority)),
                Some(SpawnPlan::Process(process)) => Ok(Arc::new(Mutex::new(Box::new(process)))),
                Some(SpawnPlan::Panic(msg)) => panic!("{msg}"),
                None => panic!("missing fake process plan"),
            },
        )
    }

    fn gated_plan(
        arrived: Arc<Barrier>,
        release: Arc<Barrier>,
        cleanups: Arc<std::sync::atomic::AtomicUsize>,
    ) -> SpawnPlan {
        SpawnPlan::Process(FakeProcess::gated(arrived, release, cleanups))
    }

    fn queue(ready: bool, cap: u64, plans: VecDeque<SpawnPlan>) -> TaskQueue {
        queue_with_sink(ready, cap, plans, None)
    }

    fn ended(queue: &TaskQueue, command: &str, exit_status: &str, ended_at: SystemTime) {
        let record = TaskHistoryRecord {
            partition: Partition::new("segment"),
            command: command.split(' ').map(str::to_owned).collect(),
            reference: "task".into(),
            ended_at,
            exit_status: exit_status.into(),
            scheduler_name: None,
        };
        let mut state = queue.inner.state.lock().unwrap();
        state.recovery.record(&record, None);
        state.history.push_back(record);
    }

    /// Thinking that keeps failing lets one discovered task try it after a
    /// rest, and its success lets the backlog go. Other work never speaks for
    /// thinking, and nothing discards the ranking meanwhile.
    #[test]
    fn a_failing_run_of_thinking_narrows_discovered_work_to_one_trial() {
        let queue = queue(false, 10, VecDeque::new());
        let open = |at| discovered_open(&queue.inner.state.lock().unwrap(), at);
        let start = SystemTime::now();
        assert!(open(start));
        let repair = "journal think --day 20260101 --segment 120000_60 --repair-segment";
        ended(&queue, repair, "error", start);
        ended(&queue, repair, "error", start);
        ended(&queue, "journal indexer", "ok", start);
        ended(&queue, "journal think --cadence", "ok", start);
        ended(&queue, repair, "cancelled", start);
        assert!(open(start), "two");
        ended(&queue, repair, "error", start);
        assert_eq!(queue.thinking_failing_since(), Some(start));
        assert!(!open(start));
        let first = queue
            .collect_status_snapshot(Instant::now())
            .thinking_retry_at_ms;
        assert!(first.is_some());
        assert_eq!(
            queue
                .collect_status_snapshot(Instant::now())
                .thinking_retry_at_ms,
            first
        );
        let rest = THINKING_RETRY_AFTER;
        assert!(open(start + rest));
        // A task already under way is the trial, whatever else is due.
        queue.submit(command_request(
            &["journal", "think", "--day", "20260101"],
            "trial",
            None,
        ));
        assert!(!open(start + rest));
        ended(&queue, "journal think --cadence", "ok", start + rest);
        assert_eq!(queue.thinking_failing_since(), Some(start));
        ended(&queue, repair, "ok", start + rest);
        assert_eq!(queue.thinking_failing_since(), None);
        assert_eq!(
            queue
                .collect_status_snapshot(Instant::now())
                .thinking_retry_at_ms,
            None
        );
        assert!(open(start + rest));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_light_catch_all_and_daily_thinking_never_dispatch_together() {
        let daily = ["journal", "think", "--day", "20260101"];
        let catch_all = ["solstone", "journal", "indexer", "--rescan"];
        for (first, second) in [(&daily[..], &catch_all[..]), (&catch_all[..], &daily[..])] {
            let queue = queue(false, 10, VecDeque::new());
            queue.submit(command_request(first, "first", None));
            let mut state = queue.inner.state.lock().unwrap();
            for submission in std::mem::take(&mut state.pending) {
                enqueue_locked(&mut state, submission);
            }
            state.ready = true;
            assert_eq!(
                take_ready(
                    &mut state,
                    selection(selection_day(Path::new("")), local_spending())
                )
                .len(),
                1
            );
            state.ready = false;
            drop(state);
            queue.submit(command_request(second, "second", None));
            let mut state = queue.inner.state.lock().unwrap();
            for submission in std::mem::take(&mut state.pending) {
                enqueue_locked(&mut state, submission);
            }
            state.ready = true;
            assert!(
                take_ready(
                    &mut state,
                    selection(selection_day(Path::new("")), local_spending())
                )
                .is_empty()
            );
            state.running.clear();
            assert_eq!(
                take_ready(
                    &mut state,
                    selection(selection_day(Path::new("")), local_spending())
                )
                .len(),
                1
            );
        }
        assert!(!index_daily_pair_conflicts(
            &daily.map(str::to_owned),
            &["journal".into(), "indexer".into(), "drain".into()]
        ));
    }

    struct UnreachableProcessStateProbe;

    impl ProcessStateProbe for UnreachableProcessStateProbe {
        fn state(&self, _pid: u32) -> ProcessState {
            panic!("routine queue unit tests must not reach the process-state probe");
        }
    }

    fn queue_with_sink(
        ready: bool,
        cap: u64,
        plans: VecDeque<SpawnPlan>,
        queue_sink: Option<Arc<dyn TaskQueueEventSink>>,
    ) -> TaskQueue {
        let observer = Arc::new(FakeTreeObserver::default());
        queue_with_sink_and_observer(ready, cap, plans, queue_sink, observer)
    }

    fn queue_with_sink_and_observer(
        ready: bool,
        cap: u64,
        plans: VecDeque<SpawnPlan>,
        queue_sink: Option<Arc<dyn TaskQueueEventSink>>,
        observer: Arc<FakeTreeObserver>,
    ) -> TaskQueue {
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: PathBuf::new(),
            cap_resolver: Arc::new(FixedCap(cap)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink,
            process_sink: None,
            ready,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        *queue.inner.work_policy_override.lock().unwrap() = Some(local_spending());
        queue.set_tree_observer(observer);
        queue.set_worker_spawner(plan_spawner(plans));
        queue
    }

    fn local_spending() -> WorkPolicy {
        WorkPolicy {
            lane: ThinkingLane::Bundled,
            history_confirmed: false,
            backfill_paused: false,
        }
    }

    #[cfg(feature = "full-tests")]
    fn selection(today: jiff::civil::Date, spending: WorkPolicy) -> Selection {
        Selection {
            allowed: true,
            own_endpoint: false,
            today,
            spending,
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn provider_switch_before_launch_holds_history_until_confirmed() {
        let root = tempfile::tempdir().unwrap();
        set_processing(root.path(), false);
        let queue = processing_test_queue(root.path(), false, VecDeque::new());
        let (sent, received) = mpsc::channel();
        queue.set_worker_spawner(Arc::new(move |_, options, _| {
            sent.send(options.reference).unwrap();
            Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand))
        }));
        queue.submit(ranked_request("history", "--segment", "5:1"));
        let reserved = {
            let mut state = queue.inner.state.lock().unwrap();
            for source in std::mem::take(&mut state.pending) {
                enqueue_locked(&mut state, source);
            }
            state.ready = true;
            take_ready(
                &mut state,
                selection(selection_day(root.path()), local_spending()),
            )
            .pop()
            .unwrap()
        };
        fs::write(
            root.path().join("config/journal.json"),
            serde_json::json!({"providers":{"active":{"provider":"openai","model":"model"}}})
                .to_string(),
        )
        .unwrap();
        start_dispatch(Arc::clone(&queue.inner), reserved);
        assert!(received.try_recv().is_err());
        assert!(queue.contains_reference("history"));
        // A permitted task really reaches the worker while history is held.
        queue.submit(ranked_request("current", "--segment", "1:2"));
        assert_eq!(
            received.recv_timeout(TEST_TRANSITION_TIMEOUT).unwrap(),
            "current"
        );
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
        assert!(queue.contains_reference("history"));
        fs::write(root.path().join("config/journal.json"), serde_json::json!({"providers":{"active":{"provider":"openai","model":"model"}},"processing":{"history_confirmed":true}}).to_string()).unwrap();
        queue.resume_processing();
        assert_eq!(
            received.recv_timeout(TEST_TRANSITION_TIMEOUT).unwrap(),
            "history"
        );
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn confidential_history_runs_without_spending_confirmation() {
        use sha2::{Digest, Sha256};
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("config")).unwrap();
        fs::write(root.path().join("config/journal.json"), serde_json::json!({"providers":{"active":{"provider":"local"},"local":{"endpoint_url":"https://example.test","served_model_id":"model","credential":"test"}},"services":{"confidential":{"endpoint_url":"https://example.test","served_model_id":"model","credential_fingerprint_sha256":format!("{:x}", Sha256::digest(b"test"))}}}).to_string()).unwrap();
        let queue = processing_test_queue(root.path(), false, VecDeque::new());
        let (sent, received) = mpsc::channel();
        queue.set_worker_spawner(Arc::new(move |_, options, _| {
            sent.send(options.reference).unwrap();
            Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand))
        }));
        queue.submit(ranked_request("unconfirmed", "--segment", "4:3"));
        queue.replace_discovered(vec![discovered("confirmed", "4:2")]);
        queue.submit(ranked_request("history", "--segment", "5:1"));
        queue.set_ready();
        let mut started = Vec::new();
        for _ in 0..3 {
            started.push(received.recv_timeout(TEST_TRANSITION_TIMEOUT).unwrap());
        }
        queue.join_test_workers(3, TEST_TRANSITION_TIMEOUT).unwrap();
        assert_eq!(started, ["unconfirmed", "confirmed", "history"]);
        assert!(!queue.contains_reference("history"));
    }

    const TEST_TRANSITION_TIMEOUT: Duration = Duration::from_secs(5);

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum StatusSeam {
        SentinelStarted = 1,
        SentinelCompleted = 2,
        FollowerPopped = 3,
        FollowerStarted = 4,
        FollowerReleased = 5,
    }

    impl StatusSeam {
        fn rank(self) -> u8 {
            self as u8
        }
    }

    #[derive(Default)]
    struct SeamControl {
        released: u8,
        cancelled: bool,
    }

    struct StatusSeamSink {
        events: mpsc::Sender<StatusSeam>,
        control: StatusSeamControl,
    }

    type StatusSeamControl = Arc<(Mutex<SeamControl>, Condvar)>;
    type StatusSeamParts = (
        Arc<dyn TaskQueueEventSink>,
        mpsc::Receiver<StatusSeam>,
        StatusSeamControl,
    );

    impl TaskQueueEventSink for StatusSeamSink {
        fn emit(&self, event: TaskQueueEvent) {
            let seam = match event {
                TaskQueueEvent::Started { reference, .. } if reference == "sentinel" => {
                    Some(StatusSeam::SentinelStarted)
                }
                TaskQueueEvent::Stopped { reference, .. } if reference == "sentinel" => {
                    Some(StatusSeam::SentinelCompleted)
                }
                TaskQueueEvent::QueueChanged {
                    running_reference: Some(reference),
                    queued_depth: 0,
                    ..
                } if reference == "follower" => Some(StatusSeam::FollowerPopped),
                TaskQueueEvent::Started { reference, .. } if reference == "follower" => {
                    Some(StatusSeam::FollowerStarted)
                }
                TaskQueueEvent::QueueChanged {
                    running_reference: None,
                    queued_depth: 0,
                    ..
                } => Some(StatusSeam::FollowerReleased),
                _ => None,
            };
            let Some(seam) = seam else {
                return;
            };
            if self.events.send(seam).is_err() {
                return;
            }
            let (lock, changed) = &*self.control;
            let control = lock.lock().expect("status seam control poisoned");
            let (control, wait) = changed
                .wait_timeout_while(control, TEST_TRANSITION_TIMEOUT, |control| {
                    !control.cancelled && control.released < seam.rank()
                })
                .expect("status seam control poisoned");
            assert!(
                control.cancelled || control.released >= seam.rank() || !wait.timed_out(),
                "timed out waiting to release status seam {seam:?}"
            );
        }
    }

    struct StatusSeamHarness {
        queue: TaskQueue,
        events: mpsc::Receiver<StatusSeam>,
        control: StatusSeamControl,
        expected_workers: usize,
        finished: bool,
    }

    impl StatusSeamHarness {
        fn new(
            queue: TaskQueue,
            events: mpsc::Receiver<StatusSeam>,
            control: StatusSeamControl,
        ) -> Self {
            Self {
                queue,
                events,
                control,
                expected_workers: 0,
                finished: false,
            }
        }

        fn expect_workers(&mut self, expected: usize) {
            self.expected_workers = expected;
        }

        fn wait_for(&self, expected: StatusSeam) {
            let actual = self
                .events
                .recv_timeout(TEST_TRANSITION_TIMEOUT)
                .unwrap_or_else(|error| {
                    panic!("timed out waiting for status seam {expected:?}: {error}")
                });
            assert_eq!(actual, expected, "unexpected queue status seam");
        }

        fn release(&self, seam: StatusSeam) {
            let (lock, changed) = &*self.control;
            let mut control = lock.lock().expect("status seam control poisoned");
            control.released = control.released.max(seam.rank());
            changed.notify_all();
        }

        fn finish(mut self) {
            let result = self
                .queue
                .join_test_workers(self.expected_workers, TEST_TRANSITION_TIMEOUT);
            self.finished = true;
            result.unwrap_or_else(|error| panic!("failed to join queue workers: {error}"));
        }
    }

    impl Drop for StatusSeamHarness {
        fn drop(&mut self) {
            if self.finished {
                return;
            }
            let (lock, changed) = &*self.control;
            lock.lock().expect("status seam control poisoned").cancelled = true;
            changed.notify_all();
            let _ = self
                .queue
                .join_test_workers(self.expected_workers, TEST_TRANSITION_TIMEOUT);
        }
    }

    fn status_seam_sink() -> StatusSeamParts {
        let (events, receiver) = mpsc::channel();
        let control = Arc::new((Mutex::new(SeamControl::default()), Condvar::new()));
        (
            Arc::new(StatusSeamSink {
                events,
                control: Arc::clone(&control),
            }),
            receiver,
            control,
        )
    }

    fn dispatch(reference: &str) -> Dispatch {
        Dispatch {
            generation: 0,
            sources: Vec::new(),
            submission: Submission {
                discovered: false,
                cap: Duration::from_secs(10),
                partition: Partition::new("svc"),
                command: vec!["svc".to_owned()],
                reference: reference.to_owned(),
                day: None,
                scheduler_name: None,
                daily_catchup_provenance: None,
                priority: PriorityIntent::default(),
            },
            references: vec![reference.to_owned()],
            daily_catchup_admission: None,
            preflight: None,
            day_request: None,
            priority: WorkPriority::default(),
        }
    }

    fn add_active(queue: &TaskQueue, reference: &str) {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let process: QueueProcessHandle =
            Arc::new(Mutex::new(Box::new(FakeProcess::idle(1, cleanups))));
        add_active_process(queue, reference, process);
    }

    fn add_active_process(queue: &TaskQueue, reference: &str, process: QueueProcessHandle) {
        queue
            .inner
            .state
            .lock()
            .expect("queue state")
            .active
            .insert(
                reference.to_owned(),
                ActiveEntry {
                    cap: queue
                        .inner
                        .options
                        .cap_resolver
                        .cap_for(&Partition::new("svc")),
                    partition: Partition::new("svc"),
                    command: vec!["svc".to_owned()],
                    started_at: Instant::now(),
                    pid: 1,
                    owner_uid: current_task_uid(),
                    process,
                    termination_error: None,
                    snapshot_unavailable: false,
                    bound_identities: Vec::new(),
                },
            );
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn ranked_request(reference: &str, mode: &str, priority: &str) -> ExecutionRequest {
        let mut command = vec!["journal", "think", "--day", "20260101"];
        if !mode.is_empty() {
            command.extend([mode, reference]);
        }
        let ExecutionRequest::Bus(mut request) = command_request(&command, reference, None) else {
            unreachable!()
        };
        request.priority = Some(priority.parse().unwrap());
        ExecutionRequest::Bus(request)
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn discovered(reference: &str, priority: &str) -> DiscoveredTask {
        let ExecutionRequest::Bus(request) = ranked_request(reference, "--segment", priority)
        else {
            unreachable!()
        };
        DiscoveredTask {
            request,
            day_request: None,
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn recovery_trial_serves_untried_requests_before_six_eligible_retries() {
        fn ask(n: u8, segment: &str, id: &str) -> DiscoveredTask {
            let day = format!("202601{n:02}");
            let reference = format!("{day}-{segment}");
            let ExecutionRequest::Bus(mut request) = command_request(
                &["journal", "think", "--day", &day, "--segment", segment],
                &reference,
                None,
            ) else {
                unreachable!()
            };
            request.day = Some(day);
            request.priority = Some(WorkPriority {
                band: WorkBand::Waiting,
                source_time: u64::from(n),
            });
            DiscoveredTask {
                request,
                day_request: Some(Arc::from(id)),
            }
        }
        let queue = queue(false, 10, VecDeque::new());
        let selection = selection(selection_day(Path::new("")), local_spending());
        let pick = || {
            let mut state = queue.inner.state.lock().unwrap();
            state.ready = true;
            let pick = take_ready(&mut state, selection).pop();
            state.ready = false;
            pick
        };
        let fail = |dispatch: &Dispatch| {
            record_completion(&queue.inner, dispatch, 1, "error".into());
            queue.inner.state.lock().unwrap().running.clear();
        };
        let advance = || {
            let mut state = queue.inner.state.lock().unwrap();
            state.recovery.last_failure = Some(SystemTime::now() - THINKING_RETRY_AFTER);
        };
        let tried = (3..=8)
            .rev()
            .map(|n| ask(n, "120000_60", "first"))
            .collect::<Vec<_>>();
        queue.replace_discovered(tried.clone());
        for n in (3..=8).rev() {
            let running = pick().unwrap();
            assert_eq!(running.submission.day, Some(format!("202601{n:02}")));
            fail(&running);
            if n <= 6 {
                assert!(
                    pick().is_none(),
                    "the failure starts a new five-minute wait"
                );
                advance();
            }
        }
        let sibling = ask(8, "130000_60", "first");
        let mut tasks = tried.clone();
        tasks.extend([
            sibling,
            ask(2, "120000_60", "second"),
            ask(1, "120000_60", "oldest"),
        ]);
        queue.replace_discovered(tasks.clone());
        let failed = queue.failed_day_requests();
        let mut capped = tasks.clone();
        capped.sort_by_key(|t| t.request.priority.unwrap().sort_key());
        failed.truncate(&mut capped, 3);
        assert_eq!(
            capped
                .iter()
                .map(|t| t.request.day.as_deref().unwrap())
                .collect::<Vec<_>>(),
            ["20260108", "20260102", "20260101"]
        );

        let mut dense = vec![
            ask(2, "130000_60", "second"),
            ask(2, "120000_60", "second"),
            ask(1, "120000_60", "oldest"),
        ];
        failed.truncate(&mut dense, 2);
        assert_eq!(dense[1].day_request.as_deref(), Some("oldest"));
        let before = queue.thinking_failing_since().unwrap();
        for _ in 0..=HISTORY_LIMIT {
            record_completion(&queue.inner, &dispatch("housekeeping"), 0, "ok".into());
        }
        assert_eq!(queue.thinking_failing_since(), Some(before));
        let trial = pick().unwrap();
        assert_eq!(trial.submission.day.as_deref(), Some("20260102"));
        requeue_dispatch_at_head(&queue.inner, trial);
        let trial = pick().unwrap();
        assert!(
            trial.preflight.is_some(),
            "resuming permission rechecks the request"
        );
        assert_eq!(trial.day_request.as_deref(), Some("second"));
        assert!(pick().is_none(), "only one trial may run");
        fail(&trial);
        advance();
        queue.replace_discovered(tasks.clone());
        let oldest = pick().unwrap();
        assert_eq!(oldest.submission.day.as_deref(), Some("20260101"));
        fail(&oldest);
        advance();
        queue.replace_discovered(tasks.clone());
        let retry = pick().unwrap();
        assert_eq!(retry.submission.day.as_deref(), Some("20260108"));
        // Its late failure belongs to its original request. Reoffering its
        // sibling at equal priority must carry the replacement's identity.
        let replacement = ask(8, "120000_60", "replacement");
        queue.add_discovered(vec![replacement]);
        fail(&retry);
        advance();
        let new = pick().unwrap();
        assert_eq!(new.day_request.as_deref(), Some("replacement"));
        record_completion(&queue.inner, &new, 0, "ok".into());
        assert!(queue.thinking_failing_since().is_none());
        assert!(!queue.failed_day_requests().contains("20260108", "first"));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn discovered_work_is_bounded_across_passes_and_preserves_other_producers() {
        let queue = queue(false, 10, VecDeque::new());
        for pass in 0..3 {
            queue.replace_discovered(
                (0..12)
                    .map(|n| discovered(&format!("{pass}-{n}"), "5:1"))
                    .collect(),
            );
            let state = queue.inner.state.lock().unwrap();
            assert_eq!(state.discovered.len(), 12, "each pass replaces the last");
            assert!(state.pending.is_empty() && state.queues.is_empty());
        }
        // Ordinary ownership of the same command survives removal of discovery.
        queue.submit(ranked_request("mixed", "--segment", "5:1"));
        {
            let mut state = queue.inner.state.lock().unwrap();
            for source in std::mem::take(&mut state.pending) {
                enqueue_locked(&mut state, source);
            }
            state.ready = true;
            state.queue_hold = Some(QueueHoldStatus {
                reason: QueueHoldReason::RecordsUnavailable,
                detail: "fixture".into(),
            });
        }
        queue.replace_discovered(vec![discovered("mixed", "2:1")]);
        {
            let state = queue.inner.state.lock().unwrap();
            assert_eq!(state.queues[&Partition::new("segment")][0].sources.len(), 1);
            assert_eq!(state.discovered.len(), 1);
        }
        queue.replace_discovered(Vec::new());
        {
            let state = queue.inner.state.lock().unwrap();
            assert!(state.discovered.is_empty());
            let entry = &state.queues[&Partition::new("segment")][0];
            assert_eq!(entry.references, ["mixed"]);
            assert_eq!(entry.sources.len(), 1);
        }
        // Picked through discovery, the direct submission runs with it, at the
        // better priority, once, and is not subject to discovery's check.
        queue.replace_discovered(vec![discovered("mixed", "2:1")]);
        let mut state = queue.inner.state.lock().unwrap();
        state.queue_hold = None;
        let picked = take_ready(
            &mut state,
            selection(selection_day(Path::new("")), local_spending()),
        );
        assert_eq!(picked.len(), 1);
        assert_eq!(picked[0].references, ["mixed", "mixed"]);
        assert_eq!(picked[0].priority.band as u8, 2);
        assert!(picked[0].preflight.is_none());
        assert!(state.queues.is_empty() && state.discovered.is_empty());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn discovery_never_replaces_reserved_work_or_adds_after_shutdown() {
        let queue = queue(false, 10, VecDeque::new());
        queue.replace_discovered(vec![discovered("reserved", "5:2")]);
        {
            let mut state = queue.inner.state.lock().unwrap();
            state.ready = true;
            let reserved = take_ready(
                &mut state,
                selection(selection_day(Path::new("")), local_spending()),
            );
            assert_eq!(reserved.len(), 1);
            assert!(reserved[0].preflight.is_some());
        }
        queue.replace_discovered(vec![
            discovered("reserved", "5:2"),
            discovered("next", "5:1"),
        ]);
        {
            let mut state = queue.inner.state.lock().unwrap();
            assert_eq!(
                state.running[&Partition::new("segment")].reference,
                "reserved"
            );
            let waiting = state
                .discovered
                .iter()
                .map(|entry| entry.submission.reference.as_str())
                .collect::<Vec<_>>();
            assert_eq!(waiting, ["next"]);
            state.shutdown = true;
        }
        queue.replace_discovered(vec![discovered("late", "1:3")]);
        assert!(!queue.contains_reference("late"));
    }

    #[cfg(all(test, feature = "full-tests"))]
    fn discovered_daily(reference: &str, priority: &str) -> DiscoveredTask {
        let ExecutionRequest::Bus(request) = ranked_request(reference, "", priority) else {
            unreachable!()
        };
        DiscoveredTask {
            request,
            day_request: None,
        }
    }

    /// A ranked backlog keeps the lane busy from one task to the next, however
    /// slow the still-owed check, work no longer owed never runs or counts, and
    /// newer work arriving meanwhile wins the very next pick.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_ranked_backlog_runs_back_to_back_while_newer_work_wins_each_pick() {
        let root = tempfile::tempdir().unwrap();
        let (sent, received) = mpsc::channel();
        let callable = Arc::new(move |_: &[String], context: CallableTaskContext| {
            sent.send(context.reference.clone()).unwrap();
            0
        });
        let queue = TaskQueue::with_callable_worker(
            TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: root.path().to_path_buf(),
                cap_resolver: Arc::new(FixedCap(10)),
                process_state_probe: Arc::new(UnreachableProcessStateProbe),
                queue_sink: None,
                process_sink: None,
                ready: true,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            },
            callable,
        );
        *queue.inner.work_policy_override.lock().unwrap() = Some(local_spending());
        let (checking, checked) = mpsc::channel::<()>();
        let (release, released) = mpsc::channel::<()>();
        let released = Mutex::new(released);
        queue.install_discovered_preflight(Arc::new(move |task| {
            if task.request.reference == "done" {
                checking.send(()).unwrap();
                released.lock().unwrap().recv().unwrap();
                return false;
            }
            thread::sleep(Duration::from_millis(30));
            true
        }));
        let mut ranking = vec![discovered("done", "5:20")];
        ranking.extend((0..8).map(|n| discovered(&format!("old-{n}"), &format!("5:{}", 10 - n))));
        queue.replace_discovered(ranking);
        // The best entry is being checked and holds its lane; newer work
        // arrives meanwhile.
        checked.recv_timeout(Duration::from_secs(10)).unwrap();
        queue.submit(ranked_request("now", "--segment", "1:1"));
        release.send(()).unwrap();
        let ran = (0..9)
            .map(|_| received.recv_timeout(Duration::from_secs(10)).unwrap())
            .collect::<Vec<_>>();
        let mut expected = vec!["now".to_owned()];
        expected.extend((0..8).map(|n| format!("old-{n}")));
        assert_eq!(ran, expected);
        queue.join_callable_workers().unwrap();
        assert_eq!(queue.discovered_len(), 0);
        assert!(
            !queue
                .history()
                .iter()
                .any(|record| record.reference == "done")
        );
    }

    /// Urgent work found during a pass joins the ranking the queue holds; it
    /// never withdraws the older work, which keeps running meanwhile.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn urgent_discovered_work_joins_the_ranking_without_evicting_it() {
        let queue = queue(false, 10, VecDeque::new());
        queue.replace_discovered(vec![discovered("a", "5:1"), discovered("b", "5:2")]);
        queue.add_discovered(vec![discovered("c", "2:1"), discovered("b", "5:2")]);
        queue.add_discovered(Vec::new());
        let state = queue.inner.state.lock().unwrap();
        let order = state
            .discovered
            .iter()
            .map(|entry| entry.submission.reference.as_str())
            .collect::<Vec<_>>();
        assert_eq!(order, ["c", "b", "a"]);
    }

    /// Work found again at a better place moves up: an owner's ask raises a
    /// day's band mid-pass without changing its command.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn work_found_again_keeps_its_better_place() {
        let queue = queue(false, 10, VecDeque::new());
        queue.replace_discovered(vec![discovered("x", "5:1"), discovered("y", "5:2")]);
        queue.add_discovered(vec![discovered("x", "2:1"), discovered("y", "6:9")]);
        let state = queue.inner.state.lock().unwrap();
        let order = state
            .discovered
            .iter()
            .map(|entry| {
                (
                    entry.submission.reference.as_str(),
                    entry.priority.band as u8,
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(order, [("x", 2), ("y", 5)]);
    }

    /// Direct work picked ahead of discovery's copy of it takes that copy out,
    /// so the same work never runs twice in a row.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn direct_work_picked_first_takes_discoverys_copy_with_it() {
        let queue = queue(false, 10, VecDeque::new());
        let mut state = ready_state(&queue);
        state.queue_hold = Some(QueueHoldStatus {
            reason: QueueHoldReason::RecordsUnavailable,
            detail: "fixture".into(),
        });
        enqueue_ranked(&queue, &mut state, &[("x", "--segment", "5:1")]);
        drop(state);
        queue.replace_discovered(vec![discovered("x", "5:1")]);
        let mut state = queue.inner.state.lock().unwrap();
        state.queue_hold = None;
        let today = selection_day(Path::new(""));
        let picked = take_ready(&mut state, selection(today, local_spending()));
        assert_eq!(picked.len(), 1);
        assert!(state.discovered.is_empty());
        assert!(state.queues.is_empty());
    }

    /// While thinking keeps failing the ranking waits rather than being thrown
    /// away, and the first success releases it without another pass.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_thinking_outage_holds_the_ranking_and_a_success_releases_it() {
        let queue = queue(false, 10, VecDeque::new());
        queue.replace_discovered(vec![discovered("a", "5:1"), discovered("b", "5:2")]);
        let now = SystemTime::now();
        let repair = "journal think --day 20260101 --segment 120000_60 --repair-segment";
        for _ in 0..3 {
            ended(&queue, repair, "error", now);
        }
        let mut state = ready_state(&queue);
        let today = selection_day(Path::new(""));
        assert!(take_ready(&mut state, selection(today, local_spending())).is_empty());
        assert_eq!(state.discovered.len(), 2);
        assert_eq!(
            state.idle.map(|(reason, _)| reason),
            Some("thinking failing")
        );
        let record = TaskHistoryRecord {
            partition: Partition::new("segment"),
            command: repair.split(' ').map(str::to_owned).collect(),
            reference: "live".into(),
            ended_at: now,
            exit_status: "ok".into(),
            scheduler_name: None,
        };
        state.recovery.record(&record, None);
        state.history.push_back(record);
        let picked = take_ready(&mut state, selection(today, local_spending()));
        assert_eq!(picked.len(), 1);
        assert_eq!(picked[0].submission.reference, "b");
        assert!(picked[0].preflight.is_some());
        assert!(state.idle.is_none());
    }

    /// Other work busy in the best thinking task's lane holds lower thinking
    /// back too: the best waits for its lane rather than being overtaken.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn the_best_thinking_waits_for_its_lane_instead_of_being_overtaken() {
        let queue = queue(false, 10, VecDeque::new());
        let mut state = ready_state(&queue);
        state.running.insert(
            Partition::new("segment"),
            RunningSlot {
                day_request: None,
                reference: "other".into(),
                command: ["journal", "segment", "other"]
                    .iter()
                    .map(|arg| (*arg).to_owned())
                    .collect(),
            },
        );
        enqueue_ranked(
            &queue,
            &mut state,
            &[("now", "--segment", "1:2"), ("remake", "", "6:1")],
        );
        assert!(select_on(&mut state, ThinkingLane::Confidential).is_empty());
        state.running.clear();
        assert_eq!(select_on(&mut state, ThinkingLane::Confidential), ["now"]);
    }

    /// A running thinking task holds back every other, on every lane alike,
    /// whether the waiting work is queued or discovered.
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn a_running_thinking_task_holds_back_all_other_thinking_on_every_lane() {
        let queue = queue(false, 10, VecDeque::new());
        let mut state = ready_state(&queue);
        let busy = ["journal", "think", "--day", "20260101", "--segment", "busy"];
        state.running.insert(
            Partition::new("segment"),
            RunningSlot {
                day_request: None,
                reference: "busy".into(),
                command: busy.iter().map(|arg| (*arg).to_owned()).collect(),
            },
        );
        enqueue_ranked(&queue, &mut state, &[("now", "--segment", "1:2")]);
        drop(state);
        queue.replace_discovered(vec![discovered_daily("recent", "3:1")]);
        let mut state = queue.inner.state.lock().unwrap();
        let today = selection_day(Path::new(""));
        assert!(take_ready(&mut state, selection(today, local_spending())).is_empty());
        for lane in [ThinkingLane::OwnKeys, ThinkingLane::Confidential] {
            assert!(select_on(&mut state, lane).is_empty(), "{lane:?}");
        }
        state.running.clear();
        assert_eq!(select_on(&mut state, ThinkingLane::Confidential), ["now"]);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn explicit_missing_day_priority_survives_submission_and_queue_selection() {
        use solstone_core_journal_config::work_priority::WorkBand;
        let queue = queue(false, 10, VecDeque::new());
        for (reference, day, segment, priority) in [
            (
                "older-recording",
                "19990101",
                Some("120000_60"),
                "5:19990101120000",
            ),
            ("missing-day", "19990102", None, "5:19990102000000"),
            (
                "own-recording",
                "19990102",
                Some("120000_60"),
                "5:19990102120000",
            ),
            ("remake-day", "19990103", None, "6:19990103000000"),
        ] {
            let mut command = vec!["journal", "think", "--day", day];
            if let Some(segment) = segment {
                command.extend(["--segment", segment]);
            }
            let ExecutionRequest::Bus(mut request) = command_request(&command, reference, None)
            else {
                unreachable!()
            };
            request.priority = Some(priority.parse().unwrap());
            queue.submit(ExecutionRequest::Bus(request));
        }
        let mut state = queue.inner.state.lock().unwrap();
        for submission in std::mem::take(&mut state.pending) {
            enqueue_locked(&mut state, submission);
        }
        state.ready = true;
        let mut order = Vec::new();
        while !state.queues.is_empty() {
            let dispatches = take_ready(
                &mut state,
                selection(selection_day(Path::new("")), local_spending()),
            );
            assert!(!dispatches.is_empty());
            for dispatch in dispatches {
                order.push((dispatch.submission.reference, dispatch.priority.band));
            }
            state.running.clear();
        }
        assert_eq!(
            order,
            [
                ("own-recording".into(), WorkBand::Completing),
                ("missing-day".into(), WorkBand::Completing),
                ("older-recording".into(), WorkBand::Completing),
                ("remake-day".into(), WorkBand::Remake),
            ]
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn ladder_selects_globally_and_each_completion_starts_the_next_best() {
        let queue = queue(false, 10, VecDeque::new());
        for (reference, mode, priority) in [
            ("old", "", "6:1"),
            ("missing", "--segment", "5:1"),
            ("import", "--activity", "4:1"),
            ("recent", "--segment", "3:1"),
            ("owner", "--activity", "2:1"),
            ("live-older", "--segment", "1:1"),
            ("live-newer", "--segment", "1:2"),
        ] {
            queue.submit(ranked_request(reference, mode, priority));
        }
        let first = {
            let mut state = queue.inner.state.lock().unwrap();
            for submission in std::mem::take(&mut state.pending) {
                enqueue_locked(&mut state, submission);
            }
            state.ready = true;
            take_ready(
                &mut state,
                selection(selection_day(Path::new("")), local_spending()),
            )
        };
        assert_eq!(
            first
                .iter()
                .map(|d| d.submission.reference.as_str())
                .collect::<Vec<_>>(),
            ["live-newer"]
        );
        // Each completion starts the single best task waiting, on any lane.
        let mut running = ("segment", "live-newer");
        for (lane, next) in [
            ("segment", "live-older"),
            ("activity", "owner"),
            ("segment", "recent"),
            ("activity", "import"),
            ("segment", "missing"),
            ("daily", "old"),
        ] {
            let started = finish_worker(&queue.inner, &Partition::new(running.0), running.1);
            assert_eq!(
                started
                    .iter()
                    .map(|d| d.submission.reference.as_str())
                    .collect::<Vec<_>>(),
                [next]
            );
            running = (lane, next);
        }
        assert!(finish_worker(&queue.inner, &Partition::new(running.0), running.1).is_empty());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn requeued_dispatch_recomputes_derived_priority_and_keeps_owner_intent() {
        let queue = queue(false, 10, VecDeque::new());
        let command = [
            "journal",
            "think",
            "--day",
            "20261011",
            "--segment",
            "120000_300",
        ];
        queue.submit(command_request(&command, "derived", None));
        let date = |day| jiff::civil::date(2026, 10, day);
        let selected = {
            let mut state = queue.inner.state.lock().unwrap();
            for submission in std::mem::take(&mut state.pending) {
                enqueue_locked(&mut state, submission);
            }
            state.ready = true;
            take_ready(&mut state, selection(date(11), local_spending()))
                .pop()
                .unwrap()
        };
        assert_eq!(selected.priority.to_string(), "1:20261011120000");
        requeue_dispatch_at_head(&queue.inner, selected);
        let mut state = queue.inner.state.lock().unwrap();
        let ExecutionRequest::Bus(mut owner) = command_request(&command, "derived", None) else {
            unreachable!()
        };
        owner.priority = Some("2:20261011120000".parse().unwrap());
        assert_eq!(
            enqueue_locked(
                &mut state,
                normalize_request(
                    ExecutionRequest::Bus(owner),
                    queue.inner.options.cap_resolver.as_ref()
                )
            ),
            SubmitOutcome::DuplicateQueuedReference
        );
        let newer = normalize_request(
            command_request(
                &[
                    "journal",
                    "think",
                    "--day",
                    "20261019",
                    "--segment",
                    "120000_300",
                ],
                "today",
                None,
            ),
            queue.inner.options.cap_resolver.as_ref(),
        );
        enqueue_locked(&mut state, newer);
        let first = take_ready(&mut state, selection(date(19), local_spending()));
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].submission.reference, "today");
        assert_eq!(first[0].priority.to_string(), "1:20261019120000");
        state.running.clear();
        let second = take_ready(&mut state, selection(date(19), local_spending()));
        assert_eq!(second[0].priority.to_string(), "2:20261011120000");
        assert_eq!(second[0].references, ["derived"]);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn safety_held_analysis_is_not_a_priority_barrier_for_other_lanes() {
        let queue = queue(false, 10, VecDeque::new());
        queue.submit(ranked_request("held-live", "--segment", "1:1"));
        queue.submit(ranked_request("old-day", "", "6:1"));
        let mut state = queue.inner.state.lock().unwrap();
        for submission in std::mem::take(&mut state.pending) {
            enqueue_locked(&mut state, submission);
        }
        state.ready = true;
        state.held.insert(
            Partition::new("segment"),
            HeldEntry {
                dispatch: dispatch("safety-held"),
                process: None,
                owner_uid: current_task_uid(),
                bound_identities: Vec::new(),
                bound_first_terminate_at: BTreeMap::new(),
                first_held_at: Instant::now(),
                first_held_at_unix: 0,
                reasons: vec![ReasonCode::RootLive],
                exit_code: 0,
                termination_error: None,
                snapshot_unavailable: true,
                persisted: false,
                records: Vec::new(),
            },
        );
        let selected = take_ready(
            &mut state,
            selection(selection_day(Path::new("")), local_spending()),
        );
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].submission.reference, "old-day");
        assert!(state.held.contains_key(&Partition::new("segment")));
        assert_eq!(
            state.queues[&Partition::new("segment")][0].references,
            ["held-live"]
        );
    }

    #[test]
    fn local_work_tells_the_scheduled_check_from_everything_else() {
        let holding = |commands: &[&[&str]]| {
            let queue = queue(false, 10, VecDeque::new());
            for (index, command) in commands.iter().enumerate() {
                queue.submit(command_request(command, &format!("ref-{index}"), None));
            }
            let pending = queue.local_work();
            let mut state = queue.inner.state.lock().unwrap();
            for submission in std::mem::take(&mut state.pending) {
                enqueue_locked(&mut state, submission);
            }
            drop(state);
            assert_eq!(queue.local_work(), pending, "{commands:?}");
            pending
        };
        // As shipped now, and as older journals still schedule it.
        let shipped = crate::partition::canonical_journal_command(["think", "--cadence"]);
        let shipped = shipped.iter().map(String::as_str).collect::<Vec<_>>();
        let older = &["journal", "think", "--cadence"][..];
        let upkeep = &["journal", "maintenance"][..];
        for (commands, expected) in [
            (&[][..], LocalWork::None),
            (&[upkeep], LocalWork::None),
            (&[&shipped], LocalWork::DueCheck),
            (&[older], LocalWork::DueCheck),
            (&[upkeep, older], LocalWork::DueCheck),
            (
                &[&["journal", "think", "--cadence", "--refresh"]],
                LocalWork::Other,
            ),
            (&[&["journal", "think", "--settle"]], LocalWork::Other),
            (&[&["journal", "brain", "refresh"]], LocalWork::Other),
            (
                &[older, &["journal", "think", "--day", "20260101"]],
                LocalWork::Other,
            ),
            (
                &[&["journal", "describe", "segment"], older],
                LocalWork::Other,
            ),
        ] {
            assert_eq!(holding(commands), expected, "{commands:?}");
        }
    }

    /// Selects on the given lane, where history is permitted.
    #[cfg(feature = "full-tests")]
    fn select_on(state: &mut QueueState, lane: ThinkingLane) -> Vec<String> {
        take_ready(
            state,
            Selection {
                allowed: true,
                own_endpoint: false,
                today: selection_day(Path::new("")),
                spending: WorkPolicy {
                    lane,
                    history_confirmed: true,
                    backfill_paused: false,
                },
            },
        )
        .into_iter()
        .map(|dispatch| dispatch.submission.reference)
        .collect()
    }

    #[cfg(feature = "full-tests")]
    fn ready_state(queue: &TaskQueue) -> std::sync::MutexGuard<'_, QueueState> {
        let mut state = queue.inner.state.lock().unwrap();
        state.ready = true;
        state
    }

    /// Each reference is its own work, daily included: unlike `ranked_request`,
    /// the reference stays in the command so same-day daily work does not merge.
    #[cfg(feature = "full-tests")]
    fn enqueue_ranked(queue: &TaskQueue, state: &mut QueueState, work: &[(&str, &str, &str)]) {
        for &(reference, mode, priority) in work {
            let mut command = vec!["journal", "think", "--day", "20260101"];
            command.extend([mode, reference].into_iter().filter(|arg| !arg.is_empty()));
            let ExecutionRequest::Bus(mut request) = command_request(&command, reference, None)
            else {
                unreachable!()
            };
            request.priority = Some(priority.parse().unwrap());
            let request = ExecutionRequest::Bus(request);
            enqueue_locked(
                state,
                normalize_request(request, queue.inner.options.cap_resolver.as_ref()),
            );
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn own_endpoint_health_waits_as_a_task_then_checks_before_more_thinking_even_when_paused() {
        use crate::request::{ScheduledArgv, ScheduledRequest};
        for action in ["refresh", "renew-prerequisites"] {
            let queue = queue(false, 10, VecDeque::new());
            let mut state = ready_state(&queue);
            let mut selection = selection(selection_day(Path::new("")), local_spending());
            selection.own_endpoint = true;
            enqueue_ranked(&queue, &mut state, &[("running", "--segment", "1:1")]);
            assert_eq!(take_ready(&mut state, selection).len(), 1);
            enqueue_ranked(&queue, &mut state, &[("background", "--segment", "5:1")]);
            let mut check = ScheduledRequest::new(
                ScheduledArgv::from_wire(vec!["journal".into(), "brain".into(), action.into()])
                    .unwrap(),
                "check",
                "brain-refresh",
            );
            check.max_runtime = Some(Duration::from_secs(300));
            enqueue_locked(
                &mut state,
                normalize_request(
                    ExecutionRequest::Scheduled(check),
                    queue.inner.options.cap_resolver.as_ref(),
                ),
            );
            assert!(take_ready(&mut state, selection).is_empty());
            assert!(!state.running.values().any(|slot| slot.reference == "check"));
            // No check process or callable frame exists yet, so its five-minute
            // runtime cap cannot tick while the first task keeps working.
            state.running.clear();
            selection.allowed = false;
            selection.spending.lane = ThinkingLane::Unavailable;
            let selected = take_ready(&mut state, selection);
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].submission.reference, "check");
            assert_eq!(selected[0].submission.cap, Duration::from_secs(300));
            assert_eq!(selected[0].priority, WorkPriority::default());
            selection.allowed = true;
            selection.spending = local_spending();
            assert!(take_ready(&mut state, selection).is_empty());
            state.running.clear();
            assert_eq!(
                take_ready(&mut state, selection)[0].submission.reference,
                "background"
            );
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn other_lanes_keep_health_checks_available_beside_thinking() {
        let queue = queue(false, 10, VecDeque::new());
        let mut state = ready_state(&queue);
        enqueue_ranked(&queue, &mut state, &[("running", "--segment", "1:1")]);
        let selection = selection(selection_day(Path::new("")), local_spending());
        assert_eq!(take_ready(&mut state, selection).len(), 1);
        enqueue_locked(
            &mut state,
            normalize_request(
                command_request(&["journal", "brain", "refresh"], "check", None),
                queue.inner.options.cap_resolver.as_ref(),
            ),
        );
        assert_eq!(
            take_ready(&mut state, selection)[0].submission.reference,
            "check"
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn every_lane_runs_one_thinking_task_at_a_time_best_band_first() {
        for lane in [
            ThinkingLane::Bundled,
            ThinkingLane::OwnKeys,
            ThinkingLane::Confidential,
        ] {
            let queue = queue(false, 10, VecDeque::new());
            let mut state = ready_state(&queue);
            enqueue_ranked(
                &queue,
                &mut state,
                &[
                    ("import", "--activity", "4:1"),
                    ("history", "--segment", "5:1"),
                    ("remake", "", "6:1"),
                    ("recent", "", "3:2"),
                    ("waiting", "--activity", "2:2"),
                    ("now", "--segment", "1:2"),
                ],
            );
            for expected in ["now", "waiting", "recent", "import", "history", "remake"] {
                assert_eq!(select_on(&mut state, lane), [expected], "{lane:?}");
                assert!(
                    select_on(&mut state, lane).is_empty(),
                    "{lane:?}: nothing starts beside a running thinking task"
                );
                state.running.clear();
            }
            assert!(state.queues.is_empty(), "{lane:?}");
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn an_owner_request_promotes_waiting_older_work_once() {
        let queue = queue(false, 10, VecDeque::new());
        let mut state = ready_state(&queue);
        enqueue_ranked(&queue, &mut state, &[("history", "--segment", "5:1")]);
        enqueue_ranked(&queue, &mut state, &[("history", "--segment", "1:2")]);
        let dispatched = take_ready(
            &mut state,
            selection(
                selection_day(Path::new("")),
                WorkPolicy {
                    lane: ThinkingLane::Confidential,
                    history_confirmed: false,
                    backfill_paused: false,
                },
            ),
        );
        assert_eq!(dispatched.len(), 1);
        assert_eq!(dispatched[0].references, ["history"]);
        assert_eq!(dispatched[0].priority.to_string(), "1:2");
        assert!(state.queues.is_empty());
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn pending_priority_promotion_deduplicates_before_real_worker_spawn() {
        let queue = queue(false, 10, VecDeque::new());
        let (sent, received) = mpsc::channel();
        queue.set_worker_spawner(Arc::new(move |_, options, _| {
            sent.send((
                options.reference,
                options.environment[std::ffi::OsStr::new(WORK_PRIORITY_ENV)].clone(),
            ))
            .unwrap();
            Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand))
        }));
        queue.submit(ranked_request("older", "--segment", "6:1"));
        queue.submit(ranked_request("newer", "--segment", "5:2"));
        // Same queued command and reference, now explicitly requested by owner.
        queue.submit(ranked_request("older", "--segment", "2:1"));
        queue.set_ready();
        let first = received.recv_timeout(TEST_TRANSITION_TIMEOUT).unwrap();
        let second = received.recv_timeout(TEST_TRANSITION_TIMEOUT).unwrap();
        assert_eq!(first, ("older".into(), "2:1".into()));
        assert_eq!(second, ("newer".into(), "5:2".into()));
        queue.join_test_workers(2, TEST_TRANSITION_TIMEOUT).unwrap();
        assert_eq!(queue.history().len(), 2);
        assert!(
            queue
                .collect_queue_counts()
                .values()
                .all(|count| *count == 0)
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn startup_derives_newest_segment_first_and_retains_child_context() {
        let queue = queue(false, 10, VecDeque::new());
        let (sent, received) = mpsc::channel();
        queue.set_worker_spawner(Arc::new(move |_, options, _| {
            sent.send((
                options.reference,
                options.environment[std::ffi::OsStr::new(WORK_PRIORITY_ENV)].clone(),
            ))
            .unwrap();
            Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand))
        }));
        for time in ["090000_300", "120000_300"] {
            queue.submit(command_request(
                &["journal", "think", "--day", "20260101", "--segment", time],
                time,
                None,
            ));
        }
        queue.set_ready();
        assert_eq!(
            received.recv_timeout(TEST_TRANSITION_TIMEOUT).unwrap(),
            ("120000_300".into(), "5:20260101120000".into())
        );
        assert_eq!(
            received.recv_timeout(TEST_TRANSITION_TIMEOUT).unwrap(),
            ("090000_300".into(), "5:20260101090000".into())
        );
        queue.join_test_workers(2, TEST_TRANSITION_TIMEOUT).unwrap();
    }

    #[test]
    fn shutdown_reports_forced_worker_termination() {
        let queue = queue(true, 10, VecDeque::new());
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut process = FakeProcess::idle(1, cleanups);
        process.terminate_error = true;
        add_active_process(
            &queue,
            "escalating",
            Arc::new(Mutex::new(Box::new(process))),
        );

        let inner = Arc::clone(&queue.inner);
        let reaper = thread::spawn(move || {
            loop {
                let mut state = inner.state.lock().expect("queue state lock poisoned");
                if state.shutdown {
                    state.active.remove("escalating");
                    inner.reaped.notify_all();
                    return;
                }
                drop(state);
                thread::sleep(Duration::from_millis(1));
            }
        });

        let report = queue.shutdown();
        reaper.join().expect("test reaper");
        assert_eq!(report.active_count, 1);
        assert!(report.forced);
    }

    fn request(reference: &str) -> ExecutionRequest {
        ExecutionRequest::Bus(BusTaskRequest {
            cmd: TaskArgv::from_wire(vec!["svc".to_owned()]).expect("command"),
            reference: reference.to_owned(),
            day: None,
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: None,
            daily_catchup_provenance: None,
        })
    }

    #[test]
    fn local_analysis_recognizes_think_and_every_queued_describe_form() {
        for command in [
            vec!["journal", "think"],
            vec!["solstone", "journal", "think"],
            vec!["journal", "describe"],
            vec!["/installed/solstone-core-journal", "describe"],
            vec!["solstone", "journal", "describe"],
            vec!["/installed/solstone-core-describe"],
        ] {
            assert!(is_local_analysis_command(
                &command.into_iter().map(String::from).collect::<Vec<_>>()
            ));
        }
        assert!(!is_local_analysis_command(&[
            "journal".into(),
            "maintenance".into()
        ]));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn nightly_work_drains_oldest_first_while_owner_work_can_start() {
        let queue = queue(false, 10, VecDeque::new());
        let mut state = ready_state(&queue);
        let pick = |state: &mut QueueState| {
            take_ready(
                state,
                selection(jiff::civil::date(2026, 1, 11), local_spending()),
            )
        };
        for (name, command, millis) in [
            ("nightly-rescan", vec!["journal", "indexer", "--rescan"], 10),
            (
                "nightly-backup",
                vec!["journal", "maintenance", "run", "backup:prune"],
                20,
            ),
        ] {
            let mut submission = normalize_request(
                command_request(&command, &format!("sched:{name}:{millis}@2026-01-10"), None),
                queue.inner.options.cap_resolver.as_ref(),
            );
            submission.scheduler_name = Some(name.into());
            enqueue_locked(&mut state, submission);
        }
        enqueue_locked(
            &mut state,
            normalize_request(
                command_request(&["journal", "heartbeat"], "owner-check", None),
                queue.inner.options.cap_resolver.as_ref(),
            ),
        );
        let first = pick(&mut state);
        assert_eq!(
            first
                .iter()
                .map(|job| job.submission.reference.as_str())
                .collect::<Vec<_>>(),
            ["owner-check", "sched:nightly-rescan:10@2026-01-10"]
        );
        assert!(pick(&mut state).is_empty());
        state.running.remove(&first[1].submission.partition);
        let next = pick(&mut state);
        assert_eq!(next.len(), 1);
        assert_eq!(
            next[0].submission.reference,
            "sched:nightly-backup:20@2026-01-10"
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn incoming_index_work_can_pass_a_rescan_blocked_by_daily_thinking() {
        let queue = queue(false, 10, VecDeque::new());
        let mut state = ready_state(&queue);
        let normalize = |cmd: &[&str], reference: &str| {
            normalize_request(
                command_request(cmd, reference, None),
                queue.inner.options.cap_resolver.as_ref(),
            )
        };
        let pick = |state: &mut QueueState| {
            take_ready(
                state,
                selection(jiff::civil::date(2026, 1, 11), local_spending()),
            )
        };
        enqueue_locked(
            &mut state,
            normalize(&["journal", "think", "--day", "20260110"], "thinking"),
        );
        let thinking = pick(&mut state);
        assert_eq!(thinking[0].submission.partition.as_str(), "daily");
        let mut nightly = normalize(
            &["journal", "indexer", "--rescan"],
            "sched:rescan:10@2026-01-10",
        );
        nightly.scheduler_name = Some("rescan".into());
        enqueue_locked(&mut state, nightly);
        enqueue_locked(
            &mut state,
            normalize(&["journal", "indexer", "drain"], "new-capture"),
        );
        let next = pick(&mut state);
        assert_eq!(next.len(), 1);
        assert_eq!(next[0].submission.reference, "new-capture");
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn local_analysis_pause_drains_reserved_work_and_atomically_excludes_new_work() {
        let queue = queue(false, 10, VecDeque::new());
        let enqueue = |state: &mut QueueState, command: &[&str], reference: &str| {
            enqueue_locked(
                state,
                normalize_request(
                    command_request(command, reference, None),
                    queue.inner.options.cap_resolver.as_ref(),
                ),
            );
        };
        {
            let mut state = ready_state(&queue);
            enqueue(
                &mut state,
                &["journal", "think", "--day", "20260101"],
                "already-reserved",
            );
            let selected = take_ready(
                &mut state,
                selection(jiff::civil::date(2026, 1, 11), local_spending()),
            );
            assert_eq!(selected.len(), 1);
            state.ready = false;
        }
        let pause = queue.pause_local_analysis();
        assert!(!pause.is_idle(), "reservation precedes worker launch");
        {
            let mut state = ready_state(&queue);
            enqueue(
                &mut state,
                &["journal", "think", "--day", "20260102"],
                "later-think",
            );
            enqueue(
                &mut state,
                &["journal", "describe", "segment"],
                "later-describe",
            );
            enqueue(&mut state, &["journal", "maintenance"], "maintenance");
            let selected = take_ready(
                &mut state,
                selection(jiff::civil::date(2026, 1, 11), local_spending()),
            );
            assert_eq!(
                selected
                    .iter()
                    .map(|dispatch| dispatch.submission.reference.as_str())
                    .collect::<Vec<_>>(),
                ["maintenance"]
            );
            state.running.clear();
            state.ready = false;
        }
        assert!(
            pause.is_idle(),
            "pending work cannot bypass paused admission"
        );
        let another_pause = queue.pause_local_analysis();
        drop(pause);
        {
            let mut state = ready_state(&queue);
            assert!(
                take_ready(
                    &mut state,
                    selection(jiff::civil::date(2026, 1, 11), local_spending())
                )
                .is_empty()
            );
            state.ready = false;
        }
        drop(another_pause);
        {
            let mut state = ready_state(&queue);
            let selected = take_ready(
                &mut state,
                selection(jiff::civil::date(2026, 1, 11), local_spending()),
            );
            assert_eq!(selected.len(), 2);
            state.running.clear();
            state.ready = false;
            state.shutdown = true;
        }
        let pause = queue.pause_local_analysis();
        assert!(!pause.is_idle(), "shutdown never admits a replacement");
    }

    #[test]
    fn only_unaccompanied_automatically_admitted_dailies_batch_their_statistics() {
        use solstone_core_journal_config::work_priority::WorkBand;
        let command = [
            "solstone",
            "journal",
            "think",
            "--day",
            "20260101",
            "--daily-only",
        ];
        let mut source = normalize_request(
            command_request(&command, "automatic", None),
            &DefaultCapResolver::default(),
        );
        source.discovered = true;
        let mut dispatch = Dispatch {
            generation: 1,
            sources: vec![source.clone()],
            priority: WorkPriority {
                band: WorkBand::Remake,
                source_time: 0,
            },
            submission: source.clone(),
            references: vec!["automatic".into()],
            daily_catchup_admission: None,
            preflight: None,
            day_request: None,
        };
        let marked = |d: &Dispatch| {
            worker_argv(d)
                .iter()
                .any(|s| s == "--batch-historical-stats")
        };
        assert!(!marked(&dispatch), "no admission");
        dispatch.daily_catchup_admission = Some(DailyCatchupAdmission {
            generation: 1,
            fingerprint: String::new(),
        });
        assert!(marked(&dispatch));
        dispatch.priority.band = WorkBand::Waiting;
        assert!(!marked(&dispatch), "owner-promoted work");
        dispatch.priority.band = WorkBand::Remake;
        source.discovered = false;
        dispatch.sources.push(source);
        assert!(
            !marked(&dispatch),
            "direct request coalesced into the same run"
        );
    }

    fn command_request(
        command: &[&str],
        reference: &str,
        provenance: Option<DailyCatchupProvenance>,
    ) -> ExecutionRequest {
        ExecutionRequest::Bus(BusTaskRequest {
            cmd: TaskArgv::from_wire(command.iter().map(|value| (*value).to_owned()).collect())
                .expect("command"),
            reference: reference.to_owned(),
            day: provenance.as_ref().map(|value| value.day.clone()),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: None,
            daily_catchup_provenance: provenance,
        })
    }

    #[cfg(feature = "full-tests")]
    mod daily_read_proofs {
        use super::*;
        const ID: &str = "0123456789abcdef0123456789abcdef";

        fn fixture() -> (TaskQueue, Vec<String>, String) {
            let queue = queue(false, 10, VecDeque::new());
            let command = crate::partition::canonical_journal_command([
                "think",
                "--day",
                "20260104",
                "--from-scratch",
                "--work-intent",
                ID,
            ]);
            let reference = format!("supervisor-work-20260104-{ID}");
            let args: Vec<_> = command.iter().map(String::as_str).collect();
            let mut submission = normalize_request(
                command_request(&args, &reference, None),
                queue.inner.options.cap_resolver.as_ref(),
            );
            submission.day = Some("20260104".into());
            {
                let mut state = queue.inner.state.lock().unwrap();
                state.ready = true;
                enqueue_locked(&mut state, submission);
            }
            (queue, command, reference)
        }

        #[test]
        fn current_membership_is_exact_and_read_preserves_the_queue() {
            let (queue, command, reference) = fixture();
            let before = queue.collect_status_snapshot(Instant::now());
            let read = queue.try_read_daily().unwrap();
            assert!(read.ready && !read.shutdown && !read.running_or_reserved);
            assert!(!read.held && !read.global_hold && !read.index_conflict);
            assert!(read.read_finished >= read.read_started);
            assert_eq!(read.queued.len(), 1);
            assert_eq!(read.queued[0].request_id.as_deref(), Some(ID));
            assert_eq!(read.queued[0].reference, reference);
            assert_eq!(read.queued[0].command, command);
            assert_eq!(queue.collect_status_snapshot(Instant::now()), before);
        }

        #[test]
        fn reserved_slot_is_visible_without_an_active_process_and_rescan_conflict_is_preserved() {
            let (queue, command, reference) = fixture();
            {
                let mut state = queue.inner.state.lock().unwrap();
                state.queues.clear();
                state.running.insert(
                    Partition::new("daily"),
                    RunningSlot {
                        reference,
                        command,
                        day_request: None,
                    },
                );
                state.running.insert(
                    Partition::new("indexer"),
                    RunningSlot {
                        day_request: None,
                        reference: "PRIVATE-OTHER-REFERENCE".into(),
                        command: crate::partition::canonical_journal_command([
                            "indexer", "--rescan",
                        ]),
                    },
                );
                assert!(state.active.is_empty());
            }
            let read = queue.try_read_daily().unwrap();
            assert!(read.running_or_reserved && read.index_conflict);
            assert!(read.queued.is_empty());
            assert_eq!(read.slot.unwrap().request_id.as_deref(), Some(ID));
            queue.inner.state.lock().unwrap().running.clear();
        }

        #[test]
        fn contention_poison_capacity_and_unknown_membership_refuse() {
            let (queue, _, _) = fixture();
            {
                let _state = queue.inner.state.lock().unwrap();
                assert_eq!(
                    queue.try_read_daily(),
                    Err("queue_observation_busy_or_poisoned")
                );
            }
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _state = queue.inner.state.lock().unwrap();
                panic!("deliberate local poison control");
            }));
            assert_eq!(
                queue.try_read_daily(),
                Err("queue_observation_busy_or_poisoned")
            );
            queue.inner.state.clear_poison();
            {
                let mut state = queue.inner.state.lock().unwrap();
                let rows = state.queues.get_mut(&Partition::new("daily")).unwrap();
                let row = rows[0].clone();
                rows.extend(std::iter::repeat_n(row, DAILY_OBSERVATION_LIMIT));
            }
            assert_eq!(queue.try_read_daily(), Err("queue_observation_capacity"));
            {
                let mut state = queue.inner.state.lock().unwrap();
                let rows = state.queues.get_mut(&Partition::new("daily")).unwrap();
                rows.truncate(1);
                rows[0].references.push("PRIVATE-COALESCED".into());
            }
            assert_eq!(queue.try_read_daily(), Err("queue_observation_ambiguous"));
        }

        #[test]
        fn active_ownership_and_oversized_or_wrong_partition_slots_refuse() {
            let (queue, command, reference) = fixture();
            for (partition, reference) in [
                ("segment".to_owned(), reference.clone()),
                ("daily".to_owned(), "x".repeat(4096)),
                ("x".repeat(4096), reference.clone()),
            ] {
                queue.inner.state.lock().unwrap().running.insert(
                    Partition::new(partition),
                    RunningSlot {
                        day_request: None,
                        reference,
                        command: command.clone(),
                    },
                );
                assert_eq!(queue.try_read_daily(), Err("queue_observation_ambiguous"));
                queue.inner.state.lock().unwrap().running.clear();
            }
            add_active(&queue, "active");
            queue.inner.state.lock().unwrap().running.insert(
                Partition::new("svc"),
                RunningSlot {
                    day_request: None,
                    reference: "active".into(),
                    command: vec!["svc".into()],
                },
            );
            assert!(queue.try_read_daily().is_ok());
            queue
                .inner
                .state
                .lock()
                .unwrap()
                .active
                .get_mut("active")
                .unwrap()
                .command = vec!["different".into()];
            assert_eq!(queue.try_read_daily(), Err("queue_observation_ambiguous"));
            let mut state = queue.inner.state.lock().unwrap();
            state.active.clear();
            state.running.clear();
        }

        #[test]
        fn readiness_shutdown_and_safety_holds_remain_distinct() {
            let (queue, _, _) = fixture();
            {
                let mut state = queue.inner.state.lock().unwrap();
                state.ready = false;
            }
            assert_eq!(queue.try_read_daily(), Err("queue_observation_pre_ready"));
            {
                let mut state = queue.inner.state.lock().unwrap();
                state.ready = true;
                state.shutdown = true;
            }
            assert_eq!(queue.try_read_daily(), Err("queue_observation_shutdown"));
            {
                let mut state = queue.inner.state.lock().unwrap();
                state.shutdown = false;
                state.queue_hold = Some(QueueHoldStatus {
                    reason: QueueHoldReason::RecordsUnavailable,
                    detail: "PRIVATE-HOLD".into(),
                });
                state.held.insert(
                    Partition::new("daily"),
                    HeldEntry {
                        dispatch: dispatch("PRIVATE-HELD"),
                        process: None,
                        owner_uid: current_task_uid(),
                        bound_identities: Vec::new(),
                        bound_first_terminate_at: BTreeMap::new(),
                        first_held_at: Instant::now(),
                        first_held_at_unix: 0,
                        reasons: vec![ReasonCode::RootLive],
                        exit_code: 0,
                        termination_error: None,
                        snapshot_unavailable: true,
                        persisted: false,
                        records: Vec::new(),
                    },
                );
            }
            let read = queue.try_read_daily().unwrap();
            assert!(read.held && read.global_hold);
            assert!(!format!("{read:?}").contains("PRIVATE"));
            let mut state = queue.inner.state.lock().unwrap();
            state.held.clear();
            state.queue_hold = None;
        }
    }

    #[derive(Default)]
    struct RecordingEventSink(Mutex<Vec<TaskQueueEvent>>);

    impl TaskQueueEventSink for RecordingEventSink {
        fn emit(&self, event: TaskQueueEvent) {
            self.0.lock().expect("recording sink").push(event);
        }
    }

    #[test]
    fn status_snapshot_is_ordered_coherent_and_stable() {
        let queue = queue(true, 10, VecDeque::new());
        add_active(&queue, "z");
        add_active(&queue, "a");
        record_completion(&queue.inner, &dispatch("old"), 0, "ok".to_owned());
        queue
            .inner
            .state
            .lock()
            .expect("queue state")
            .queues
            .insert(
                Partition::new("svc"),
                VecDeque::from([QueuedEntry {
                    day_request: None,
                    sources: Vec::new(),
                    cap: Duration::from_secs(10),
                    references: vec!["queued".to_owned()],
                    command: vec!["svc".to_owned()],
                    day: None,
                    scheduler_name: None,
                    daily_catchup_provenance: None,
                    priority: PriorityIntent::default(),
                }]),
            );
        let now = Instant::now();
        let first = queue.collect_status_snapshot(now);
        assert_eq!(
            first
                .tasks
                .iter()
                .map(|task| task.reference.as_str())
                .collect::<Vec<_>>(),
            ["a", "z"]
        );
        assert_eq!(first.recent_tasks[0].reference, "old");
        assert_eq!(first.queues.get("svc"), Some(&1));
        assert_eq!(first, queue.collect_status_snapshot(now));
    }

    #[test]
    fn status_flags_keep_thresholds_without_saturation() {
        assert_eq!(task_status_flags(2, 4), (false, false));
        assert_eq!(task_status_flags(3, 4), (true, false));
        assert_eq!(task_status_flags(4, 4), (true, false));
        assert_eq!(task_status_flags(5, 4), (true, true));
        assert_eq!(task_status_flags(0, 0), (true, false));
        assert_eq!(task_status_flags(1, 0), (true, true));
        let cap = u64::MAX;
        let below = 13_835_058_055_282_163_711;
        let oracle = cap - cap / 4;
        assert_eq!(below < oracle, !task_status_flags(below, cap).0);
        assert_eq!(below + 1 >= oracle, task_status_flags(below + 1, cap).0);
    }

    #[test]
    fn snapshot_history_is_fifo_and_keeps_active_reference() {
        let queue = queue(true, 10, VecDeque::new());
        for index in 0..101 {
            record_completion(
                &queue.inner,
                &dispatch(&format!("ref-{index}")),
                0,
                "ok".to_owned(),
            );
        }
        add_active(&queue, "ref-1");
        let snapshot = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snapshot.recent_tasks.len(), HISTORY_LIMIT);
        for (record, reference) in [
            (&snapshot.recent_tasks[0], "ref-1"),
            (&snapshot.recent_tasks[99], "ref-100"),
        ] {
            assert_eq!(record.reference, reference);
            assert_eq!(record.partition, Partition::new("svc"));
            assert_eq!(record.command, ["svc"]);
            assert!(record.ended_at.duration_since(UNIX_EPOCH).is_ok());
            assert_eq!(record.exit_status, "ok");
            assert_eq!(record.scheduler_name, None);
        }
        assert_eq!(snapshot.tasks[0].reference, "ref-1");
        assert!(
            snapshot
                .recent_tasks
                .iter()
                .any(|record| record.reference == "ref-1")
        );
    }

    #[test]
    fn legacy_projections_preserve_queue_count_rules() {
        let pending = queue(false, 10, VecDeque::new());
        assert_eq!(
            pending.collect_status_snapshot(Instant::now()),
            TaskQueueStatusSnapshot {
                thinking_retry_at_ms: None,
                tasks: Vec::new(),
                recent_tasks: Vec::new(),
                queues: BTreeMap::new(),
                held: Vec::new(),
                queue_hold: None,
            }
        );
        pending.submit(request("pending"));
        assert_eq!(pending.collect_queue_counts().get("pending"), Some(&1));
        let queue = queue(true, 10, VecDeque::new());
        queue
            .inner
            .state
            .lock()
            .expect("queue state")
            .running
            .insert(
                Partition::new("svc"),
                RunningSlot {
                    day_request: None,
                    reference: "running".to_owned(),
                    command: Vec::new(),
                },
            );
        queue.submit(request("one"));
        queue.submit(request("two"));
        let snapshot = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snapshot.queues.get("svc"), Some(&1));
        assert_eq!(queue.collect_queue_counts(), snapshot.queues);
        assert_eq!(queue.history(), snapshot.recent_tasks);
        assert_eq!(queue.collect_task_status(Instant::now()), snapshot.tasks);
    }

    #[test]
    fn status_snapshot_covers_every_normal_completion_seam_and_rejects_torn_reads() {
        let (sink, events, control) = status_seam_sink();
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let queue = queue_with_sink(
            true,
            10,
            VecDeque::from([
                SpawnPlan::Process(FakeProcess::complete(1, Arc::clone(&cleanups))),
                SpawnPlan::Process(FakeProcess::complete(2, cleanups)),
            ]),
            Some(sink),
        );
        let mut harness = StatusSeamHarness::new(queue.clone(), events, control);
        harness.expect_workers(1);

        queue.submit(request("sentinel"));
        harness.wait_for(StatusSeam::SentinelStarted);
        queue.submit(request("follower"));
        harness.expect_workers(2);
        let active = queue.collect_status_snapshot(Instant::now());
        assert_eq!(
            active
                .tasks
                .iter()
                .map(|task| task.reference.as_str())
                .collect::<Vec<_>>(),
            ["sentinel"]
        );
        assert!(active.recent_tasks.is_empty());
        assert_eq!(active.queues.get("svc"), Some(&1));
        harness.release(StatusSeam::SentinelStarted);

        harness.wait_for(StatusSeam::SentinelCompleted);
        let completed = queue.collect_status_snapshot(Instant::now());
        assert!(completed.tasks.is_empty());
        assert_eq!(completed.recent_tasks[0].reference, "sentinel");
        assert_eq!(completed.queues.get("svc"), Some(&1));
        harness.release(StatusSeam::SentinelCompleted);

        harness.wait_for(StatusSeam::FollowerPopped);
        let popped = queue.collect_status_snapshot(Instant::now());
        assert!(popped.tasks.is_empty());
        assert_eq!(popped.recent_tasks[0].reference, "sentinel");
        assert!(popped.queues.is_empty());

        let legacy_torn = TaskQueueStatusSnapshot {
            thinking_retry_at_ms: None,
            tasks: active.tasks.clone(),
            recent_tasks: popped.recent_tasks.clone(),
            queues: popped.queues.clone(),
            held: Vec::new(),
            queue_hold: None,
        };
        assert_eq!(legacy_torn.tasks[0].reference, "sentinel");
        assert_eq!(legacy_torn.recent_tasks[0].reference, "sentinel");
        assert!(legacy_torn.queues.is_empty());
        assert_ne!(legacy_torn, active);
        assert_ne!(legacy_torn, completed);
        assert_ne!(legacy_torn, popped);
        harness.release(StatusSeam::FollowerPopped);

        harness.wait_for(StatusSeam::FollowerStarted);
        let follower = queue.collect_status_snapshot(Instant::now());
        assert_eq!(follower.tasks[0].reference, "follower");
        assert_eq!(follower.recent_tasks[0].reference, "sentinel");
        assert!(follower.queues.is_empty());
        harness.release(StatusSeam::FollowerStarted);

        harness.wait_for(StatusSeam::FollowerReleased);
        let idle = queue.collect_status_snapshot(Instant::now());
        assert!(idle.tasks.is_empty());
        assert_eq!(
            idle.recent_tasks
                .iter()
                .map(|task| task.reference.as_str())
                .collect::<Vec<_>>(),
            ["sentinel", "follower"]
        );
        assert!(idle.queues.is_empty());
        harness.release(StatusSeam::FollowerReleased);
        harness.finish();
    }

    #[test]
    fn spawn_failure_completes_and_advances_the_follower() {
        let arrived = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let queue = queue(
            true,
            10,
            VecDeque::from([
                SpawnPlan::Failure,
                gated_plan(Arc::clone(&arrived), Arc::clone(&release), cleanups),
            ]),
        );
        queue.submit(request("failed"));
        queue.submit(request("follower"));
        arrived.wait();
        let snapshot = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snapshot.recent_tasks[0].reference, "failed");
        assert_eq!(snapshot.recent_tasks[0].exit_status, "error");
        assert_eq!(snapshot.tasks[0].reference, "follower");
        assert!(snapshot.queues.is_empty());
        release.wait();
    }

    #[cfg(unix)]
    #[test]
    fn catchup_child_spawn_failure_records_one_primary_terminal_outcome() {
        let journal = tempfile::tempdir().expect("journal");
        let day = "20260101";
        let health = journal.path().join("chronicle").join(day).join("health");
        fs::create_dir_all(&health).expect("health");
        fs::write(
            health.join("stream.updated"),
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        )
        .expect("stream marker");
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_worker_spawner(plan_spawner(VecDeque::from([SpawnPlan::Failure])));
        let provenance = DailyCatchupProvenance {
            day: day.to_owned(),
        };

        assert_eq!(
            queue.submit(command_request(
                &["svc", "catchup"],
                "catchup",
                Some(provenance),
            )),
            SubmitOutcome::Dispatched,
        );
        queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .expect("catchup worker");

        let state: serde_json::Value = serde_json::from_slice(
            &fs::read(crate::catchup::catchup_state_path(journal.path())).expect("catchup state"),
        )
        .expect("catchup JSON");
        let record = &state["entries"]
            [crate::catchup::catchup_state_key(day, crate::catchup::KIND_DAILY_CATCHUP)];
        assert_eq!(record["attempts"], 1);
        assert_eq!(record["active"], serde_json::Value::Null);
        assert_eq!(record["last_outcome"], "error");
        assert!(record["next_retry_at"].as_f64().unwrap() > 0.0);
    }

    #[cfg(unix)]
    #[test]
    fn queued_catchup_samples_primary_admission_and_retains_it_for_terminal_correlation() {
        let journal = tempfile::tempdir().expect("journal");
        crate::daily_coverage::configure_no_daily_work(journal.path());
        let day = "20260101";
        let health = journal.path().join("chronicle").join(day).join("health");
        fs::create_dir_all(&health).expect("health");
        assert_eq!(
            solstone_core_journal_io::bump_stream_marker(journal.path(), day)
                .expect("initial generation"),
            1
        );
        let first_arrived = Arc::new(Barrier::new(2));
        let first_release = Arc::new(Barrier::new(2));
        let catchup_arrived = Arc::new(Barrier::new(2));
        let catchup_release = Arc::new(Barrier::new(2));
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(Arc::new(FakeTreeObserver::default()));
        queue.set_worker_spawner(plan_spawner(VecDeque::from([
            gated_plan(
                Arc::clone(&first_arrived),
                Arc::clone(&first_release),
                Arc::clone(&cleanups),
            ),
            gated_plan(
                Arc::clone(&catchup_arrived),
                Arc::clone(&catchup_release),
                cleanups,
            ),
        ])));
        assert_eq!(
            queue.submit(command_request(&["svc", "blocker"], "blocker", None)),
            SubmitOutcome::Dispatched,
        );
        first_arrived.wait();
        assert_eq!(
            queue.submit(command_request(
                &["svc", "catchup"],
                "catchup",
                Some(DailyCatchupProvenance {
                    day: day.to_owned(),
                }),
            )),
            SubmitOutcome::Queued,
        );

        let segment = journal.path().join("chronicle").join(day).join("120000_60");
        fs::create_dir_all(&segment).expect("segment");
        fs::write(segment.join("chat.jsonl"), b"new while queued\n").expect("raw mutation");
        assert_eq!(
            solstone_core_journal_io::bump_stream_marker(journal.path(), day)
                .expect("queued mutation generation"),
            2
        );
        let admitted_fingerprint =
            crate::catchup::read_raw_input_fingerprint(journal.path(), day).expect("fingerprint");
        first_release.wait();
        catchup_arrived.wait();

        let active: serde_json::Value = serde_json::from_slice(
            &fs::read(crate::catchup::catchup_state_path(journal.path())).expect("catchup state"),
        )
        .expect("catchup JSON");
        let active = &active["entries"]
            [crate::catchup::catchup_state_key(day, crate::catchup::KIND_DAILY_CATCHUP)];
        assert_eq!(active["admitted_generation"], 2);
        assert_eq!(active["fingerprint"], admitted_fingerprint);
        assert_eq!(active["active"]["ref"], "catchup");

        fs::write(
            health.join("daily.updated"),
            serde_json::to_vec(&serde_json::json!({
                "version": 1,
                "generation": 2,
                "fingerprint": admitted_fingerprint,
            }))
            .expect("daily marker"),
        )
        .expect("publish admitted generation");
        assert_eq!(
            solstone_core_journal_io::bump_stream_marker(journal.path(), day)
                .expect("later dirty generation"),
            3
        );
        catchup_release.wait();
        queue
            .join_test_workers(2, TEST_TRANSITION_TIMEOUT)
            .expect("queue workers");

        let terminal: serde_json::Value = serde_json::from_slice(
            &fs::read(crate::catchup::catchup_state_path(journal.path())).expect("catchup state"),
        )
        .expect("catchup JSON");
        let terminal = &terminal["entries"]
            [crate::catchup::catchup_state_key(day, crate::catchup::KIND_DAILY_CATCHUP)];
        assert_eq!(terminal["admitted_generation"], 2);
        assert_eq!(terminal["last_outcome"], "completed");
        assert_eq!(terminal["active"], serde_json::Value::Null);
    }

    #[cfg(unix)]
    #[test]
    fn unreadable_primary_admission_records_terminal_backoff_without_spawning_child() {
        let journal = tempfile::tempdir().expect("journal");
        let day = "20260101";
        let health = journal.path().join("chronicle").join(day).join("health");
        fs::create_dir_all(&health).expect("health");
        fs::write(health.join("stream.updated"), b"malformed").expect("malformed marker");
        let child_spawns = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let spawn_count = Arc::clone(&child_spawns);
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_worker_spawner(Arc::new(move |_, _, _| {
            spawn_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand))
        }));

        assert_eq!(
            queue.submit(command_request(
                &["svc", "catchup"],
                "catchup",
                Some(DailyCatchupProvenance {
                    day: day.to_owned(),
                }),
            )),
            SubmitOutcome::Dispatched,
        );
        assert_eq!(
            child_spawns.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "unreadable admission must fail before child spawn"
        );
        let state: serde_json::Value = serde_json::from_slice(
            &fs::read(crate::catchup::catchup_state_path(journal.path())).expect("catchup state"),
        )
        .expect("catchup JSON");
        let record = &state["entries"]
            [crate::catchup::catchup_state_key(day, crate::catchup::KIND_DAILY_CATCHUP)];
        assert_eq!(record["active"], serde_json::Value::Null);
        assert_eq!(record["last_outcome"], "error");
        assert_eq!(record["reason_code"], "admission_unreadable");
        assert!(record["next_retry_at"].as_f64().unwrap() > 0.0);
    }

    #[test]
    fn capability_unavailable_primary_admission_keeps_the_ledger_untouched_without_spawning() {
        let journal = tempfile::tempdir().expect("journal");
        let day = "20260101";
        let state_path = crate::catchup::catchup_state_path(journal.path());
        fs::create_dir_all(state_path.parent().expect("health directory")).expect("health");
        fs::write(
            &state_path,
            br#"{"version":1,"entries":{"20260101:daily-catchup":{"sentinel":"keep"}}}"#,
        )
        .expect("seed catchup state");
        let before = fs::read(&state_path).expect("seeded catchup state");
        let child_spawns = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let spawn_count = Arc::clone(&child_spawns);
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_worker_spawner(Arc::new(move |_, _, _| {
            spawn_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Err(QueueSpawnFailure::Clean(SpawnError::EmptyCommand))
        }));
        queue.set_catchup_admission_capability(Arc::new(|| {
            Err(CatchupError::CapabilityUnavailable)
        }));
        assert_eq!(
            queue.submit(command_request(
                &["svc", "catchup"],
                "catchup",
                Some(DailyCatchupProvenance {
                    day: day.to_owned(),
                }),
            )),
            SubmitOutcome::Dispatched,
        );

        assert_eq!(
            child_spawns.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "capability refusal must happen before worker spawn"
        );
        assert_eq!(fs::read(&state_path).expect("catchup state"), before);
        assert_eq!(queue.history()[0].exit_status, "capability_unavailable");
    }

    #[cfg(unix)]
    #[test]
    fn catchup_worker_thread_spawn_failure_records_terminal_outcome() {
        let journal = tempfile::tempdir().expect("journal");
        let day = "20260101";
        let health = journal.path().join("chronicle").join(day).join("health");
        fs::create_dir_all(&health).expect("health");
        fs::write(
            health.join("stream.updated"),
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        )
        .expect("stream marker");
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_worker_thread_spawner(Arc::new(|_| {
            Err(io::Error::other("injected worker-thread spawn failure"))
        }));
        let provenance = DailyCatchupProvenance {
            day: day.to_owned(),
        };

        assert_eq!(
            queue.submit(command_request(
                &["svc", "catchup"],
                "catchup",
                Some(provenance),
            )),
            SubmitOutcome::Dispatched,
        );

        let state: serde_json::Value = serde_json::from_slice(
            &fs::read(crate::catchup::catchup_state_path(journal.path())).expect("catchup state"),
        )
        .expect("catchup JSON");
        let record = &state["entries"]
            [crate::catchup::catchup_state_key(day, crate::catchup::KIND_DAILY_CATCHUP)];
        assert_eq!(record["attempts"], 1);
        assert_eq!(record["active"], serde_json::Value::Null);
        assert_eq!(record["last_outcome"], "error");
    }

    #[test]
    fn coalesced_follower_stops_without_owning_catchup_lifecycle() {
        let journal = tempfile::tempdir().expect("journal");
        let day = "20260101";
        let health = journal.path().join("chronicle").join(day).join("health");
        fs::create_dir_all(&health).expect("health");
        fs::write(
            health.join("stream.updated"),
            br#"{"version":1,"generation":1,"fingerprint":null}"#,
        )
        .expect("stream marker");
        let arrived = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let sink = Arc::new(RecordingEventSink::default());
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: Some(Arc::clone(&sink) as Arc<dyn TaskQueueEventSink>),
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(Arc::new(FakeTreeObserver::default()));
        queue.set_worker_spawner(plan_spawner(VecDeque::from([
            gated_plan(
                Arc::clone(&arrived),
                Arc::clone(&release),
                Arc::clone(&cleanups),
            ),
            SpawnPlan::Process(FakeProcess::complete(2, cleanups)),
        ])));
        assert_eq!(
            queue.submit(command_request(&["svc", "blocker"], "blocker", None)),
            SubmitOutcome::Dispatched,
        );
        arrived.wait();
        let provenance = DailyCatchupProvenance {
            day: day.to_owned(),
        };
        assert_eq!(
            queue.submit(command_request(
                &["svc", "catchup"],
                "primary",
                Some(provenance),
            )),
            SubmitOutcome::Queued,
        );
        assert_eq!(
            queue.submit(command_request(&["svc", "catchup"], "follower", None,)),
            SubmitOutcome::Coalesced,
        );
        release.wait();
        queue
            .join_test_workers(2, TEST_TRANSITION_TIMEOUT)
            .expect("queue workers");

        let events = sink.0.lock().expect("recorded events");
        let started = events
            .iter()
            .filter_map(|event| match event {
                TaskQueueEvent::Started { reference, .. } => Some(reference.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let stopped = events
            .iter()
            .filter_map(|event| match event {
                TaskQueueEvent::Stopped { reference, .. } => Some(reference.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(started.contains(&"primary"));
        assert!(!started.contains(&"follower"));
        assert!(stopped.contains(&"primary"));
        assert!(stopped.contains(&"follower"));

        let state: serde_json::Value = serde_json::from_slice(
            &fs::read(crate::catchup::catchup_state_path(journal.path())).expect("catchup state"),
        )
        .expect("catchup JSON");
        let record = &state["entries"]
            [crate::catchup::catchup_state_key(day, crate::catchup::KIND_DAILY_CATCHUP)];
        assert_eq!(record["attempts"], 1);
        assert_eq!(record["active"], serde_json::Value::Null);
    }

    #[test]
    fn scheduled_budgets_survive_pending_queueing_and_do_not_coalesce_different_caps() {
        use crate::request::{ScheduledArgv, ScheduledRequest};
        let queue = queue(false, 42, VecDeque::new());
        let captured = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&captured);
        queue.set_worker_spawner(Arc::new(move |_, options, timeout| {
            recorded
                .lock()
                .expect("captured budgets")
                .push((options.reference, timeout));
            Ok(Arc::new(Mutex::new(Box::new(FakeProcess::complete(
                1,
                Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            )))))
        }));
        for (reference, cap) in [("short", 3), ("long", 7), ("zero", 0)] {
            let mut scheduled = ScheduledRequest::new(
                ScheduledArgv::from_wire(vec!["svc".to_owned()]).expect("argv"),
                reference,
                "scheduled",
            );
            scheduled.max_runtime = Some(Duration::from_secs(cap));
            assert_eq!(
                queue.submit(ExecutionRequest::Scheduled(scheduled)),
                SubmitOutcome::Pending
            );
        }
        assert_eq!(queue.submit(request("bus")), SubmitOutcome::Pending);
        queue.set_ready();
        // The bus request keeps its own identity even at the same effective cap:
        // only the scheduled completion satisfies the named schedule.
        queue
            .join_test_workers(4, TEST_TRANSITION_TIMEOUT)
            .expect("workers");
        let mut actual = captured.lock().expect("budgets").clone();
        actual.sort();
        assert_eq!(
            actual,
            vec![
                ("bus".to_owned(), Duration::from_secs(42)),
                ("long".to_owned(), Duration::from_secs(7)),
                ("short".to_owned(), Duration::from_secs(3)),
                ("zero".to_owned(), Duration::from_secs(42)),
            ]
        );
    }

    #[test]
    fn file_scoped_index_requests_stay_distinct_while_an_indexer_is_running() {
        let queue = queue(true, 42, VecDeque::new());
        let request = |path: &str| {
            ExecutionRequest::Bus(BusTaskRequest {
                cmd: TaskArgv::from_wire(vec![
                    "journal".to_owned(),
                    "indexer".to_owned(),
                    "--rescan-file".to_owned(),
                    path.to_owned(),
                ])
                .expect("indexer argv"),
                reference: format!("indexer:browser:{}", path.replace('/', ":")),
                day: Some("20260804".to_owned()),
                scheduler_name: None,
                // The live supervisor submits directly to this queue without
                // the older request classifier or its wire flag.
                queue_if_active_cmd_differs: false,
                priority: None,
                daily_catchup_provenance: None,
            })
        };
        let first = "chronicle/20260804/device_browser/120000_1/browser_pages.jsonl";
        let second = "chronicle/20260804/device_browser/120001_1/browser_pages.jsonl";
        let ExecutionRequest::Bus(first_request) = request(first) else {
            unreachable!();
        };
        let partition = first_request.cmd.partition();
        queue
            .inner
            .state
            .lock()
            .expect("queue state")
            .running
            .insert(
                partition.clone(),
                RunningSlot {
                    day_request: None,
                    reference: "already-running-indexer".to_owned(),
                    command: Vec::new(),
                },
            );

        assert_eq!(queue.submit(request(first)), SubmitOutcome::Queued);
        assert_eq!(queue.submit(request(second)), SubmitOutcome::Queued);
        assert_eq!(
            queue.submit(request(second)),
            SubmitOutcome::DuplicateQueuedReference
        );
        let mut state = queue.inner.state.lock().expect("queue state");
        let pending = state.queues.get(&partition).expect("indexer queue");
        assert_eq!(pending.len(), 2);
        assert_eq!(pending[0].command[3], first);
        assert_eq!(pending[1].command[3], second);
        assert_eq!(pending[0].references, [first_request.reference]);
        state.shutdown = true;
        drop(state);
        assert_eq!(queue.submit(request(first)), SubmitOutcome::Rejected);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn stop_signals_active_children_while_another_is_being_registered() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let queue = queue(true, 10, VecDeque::new());
        let observer = Arc::new(FakeTreeObserver::default());
        *observer.job_quiescent.lock().unwrap() = Some(Ok(false));
        observer.verdicts.lock().unwrap().insert(
            2,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        queue.set_tree_observer(observer);
        let old = Arc::new(AtomicUsize::new(0));
        let new = Arc::new(AtomicUsize::new(0));
        let observed = new.clone();
        let (started, wait) = std::sync::mpsc::channel();
        let (release, resume) = std::sync::mpsc::channel();
        let resume = Mutex::new(resume);
        queue.set_worker_spawner(Arc::new(move |_, options, _| {
            assert_eq!(
                options.environment[std::ffi::OsStr::new(IMPORT_REFERENCE)],
                "import:launching"
            );
            let mut child = FakeProcess::idle(2, observed.clone());
            child.terminate_error = true;
            started.send(()).unwrap();
            resume
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5))
                .unwrap();
            Ok(Arc::new(Mutex::new(Box::new(child))))
        }));
        queue.submit(request("import:launching"));
        wait.recv_timeout(Duration::from_secs(3)).unwrap();
        add_active_process(
            &queue,
            "old",
            Arc::new(Mutex::new(Box::new(FakeProcess::idle(1, old.clone())))),
        );
        let deadline = Instant::now() + Duration::from_secs(2);
        let stopping = queue.clone();
        let stop = thread::spawn(move || stopping.shutdown_until(deadline));
        while old.load(Ordering::Acquire) == 0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(2));
        }
        let signalled = old.load(Ordering::Acquire) > 0;
        queue.inner.state.lock().unwrap().active.remove("old");
        queue.inner.reaped.notify_all();
        release.send(()).unwrap();
        assert!(stop.join().unwrap().forced);
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
        let state = queue.inner.state.lock().unwrap();
        let held = state.held.values().next().unwrap();
        assert_eq!(held.records[0].root.unwrap().pid, 2);
        assert!(signalled);
        assert_eq!(new.load(Ordering::Acquire), 1);
        assert!(state.active.is_empty());
    }

    #[test]
    fn shutdown_prevents_a_reserved_spawn_and_a_deferred_admission() {
        let queue = queue(true, 10, VecDeque::new());
        let deferred = queue.defer_submission(request("deferred"));
        let selection = Selection::read(&queue.inner);
        let reserved = {
            let mut state = queue.inner.state.lock().unwrap();
            let submission = normalize_request(
                request("reserved"),
                queue.inner.options.cap_resolver.as_ref(),
            );
            enqueue_locked(&mut state, submission);
            take_ready(&mut state, selection).pop().unwrap()
        };
        queue.set_worker_spawner(Arc::new(|_, _, _| panic!("spawned after stop")));
        queue.shutdown_until(Instant::now() + Duration::from_secs(1));
        run_worker(queue.inner.clone(), reserved);
        assert_eq!(deferred(&|| true), SubmitOutcome::Rejected);
    }

    #[test]
    fn worker_spawner_receives_the_resolver_cap_for_the_dispatched_partition() {
        let partition = Partition::new("svc");
        let override_cap = Duration::from_secs(42);
        assert_ne!(override_cap, DEFAULT_TASK_MAX_RUNTIME);
        let mut resolver = DefaultCapResolver::default();
        resolver.set_override(partition.clone(), override_cap);
        let resolver = Arc::new(resolver);
        let captured = Arc::new(Mutex::new(None));
        let recorded = Arc::clone(&captured);
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: PathBuf::new(),
            cap_resolver: Arc::clone(&resolver) as Arc<dyn CapResolver + Send + Sync>,
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(Arc::new(FakeTreeObserver::default()));
        queue.set_worker_spawner(Arc::new(move |_, _, timeout| {
            *recorded.lock().expect("captured timeout") = Some(timeout);
            Ok(Arc::new(Mutex::new(Box::new(FakeProcess::complete(
                1,
                Arc::clone(&cleanups),
            )))))
        }));
        queue.submit(request("cap-check"));
        queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .expect("queue worker");
        assert_eq!(
            *captured.lock().expect("captured timeout"),
            Some(resolver.cap_for(&partition))
        );
    }

    #[test]
    fn hold_reasons_snapshot_wire_and_health_rendering() {
        let queue = queue(true, 10, VecDeque::new());
        let mut state = queue.inner.state.lock().unwrap();
        state.held.insert(
            Partition::new("svc"),
            HeldEntry {
                dispatch: dispatch("held-task"),
                process: Some(Arc::new(Mutex::new(Box::new(FakeProcess::idle(
                    1,
                    Arc::new(std::sync::atomic::AtomicUsize::new(0)),
                ))))),
                owner_uid: current_task_uid(),
                bound_identities: Vec::new(),
                bound_first_terminate_at: BTreeMap::new(),
                first_held_at: Instant::now(),
                first_held_at_unix: 0,
                reasons: vec![ReasonCode::RootLive, ReasonCode::GroupMemberLive],
                exit_code: 0,
                termination_error: None,
                snapshot_unavailable: false,
                persisted: false,
                records: Vec::new(),
            },
        );
        drop(state);

        queue.submit(request("queued-behind-safety-hold"));
        queue.resume_processing();
        assert!(queue.contains_reference("queued-behind-safety-hold"));
        let snapshot = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snapshot.held.len(), 1);
        assert_eq!(snapshot.held[0].partition, Partition::new("svc"));
        assert_eq!(snapshot.held[0].reference, "held-task");
        assert_eq!(
            snapshot.held[0].reasons,
            vec![ReasonCode::RootLive, ReasonCode::GroupMemberLive]
        );
    }

    fn processing_test_queue(root: &Path, ready: bool, plans: VecDeque<SpawnPlan>) -> TaskQueue {
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: root.to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(Arc::new(FakeTreeObserver::default()));
        queue.set_worker_spawner(plan_spawner(plans));
        queue
    }

    fn set_processing(root: &Path, deferred: bool) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            serde_json::json!({"providers":{"active":{"provider":"local"}},"processing":{
                "mode":if deferred {"deferred"} else {"realtime"},
                "gate":{"time_window":{"enabled":false},"display_powersave":{"enabled":false}}
            }})
            .to_string(),
        )
        .unwrap();
    }

    #[test]
    fn processing_gate_preserves_priority_deduplication_and_safety_holds() {
        for ready in [false, true] {
            let root = tempfile::tempdir().unwrap();
            set_processing(root.path(), true);
            let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let queue = processing_test_queue(
                root.path(),
                ready,
                VecDeque::from([
                    SpawnPlan::Process(FakeProcess::complete(1, Arc::clone(&cleanups))),
                    SpawnPlan::Process(FakeProcess::complete(2, Arc::clone(&cleanups))),
                    SpawnPlan::Process(FakeProcess::complete(3, Arc::clone(&cleanups))),
                ]),
            );
            let command = ["solstone", "journal", "think", "--day", "20260101"];
            queue.submit(command_request(&command, "first", None));
            if !ready {
                queue.resume_processing();
                queue.set_ready();
            }
            assert_eq!(
                queue.submit(command_request(&command, "first", None)),
                SubmitOutcome::DuplicateQueuedReference
            );
            assert_eq!(
                queue.submit(command_request(&command, "coalesced", None)),
                SubmitOutcome::Coalesced
            );
            queue.submit(command_request(
                &["journal", "think", "--day", "20260102"],
                "second",
                None,
            ));
            // Maintenance is still admitted in its own partition.
            queue.submit(command_request(
                &["journal", "indexer", "refresh"],
                "maintenance",
                None,
            ));
            queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
            let snapshot = queue.collect_status_snapshot(Instant::now());
            assert_eq!(snapshot.recent_tasks.len(), 1);
            assert_eq!(snapshot.recent_tasks[0].reference, "maintenance");
            assert!(queue.contains_reference("coalesced"));
            assert!(!crate::catchup::catchup_state_path(root.path()).exists());
            set_processing(root.path(), false);
            // Neither shutdown nor a queue-wide forensic hold may be bypassed.
            {
                queue.inner.state.lock().unwrap().shutdown = true;
            }
            queue.resume_processing();
            assert!(queue.contains_reference("first"));
            {
                let mut state = queue.inner.state.lock().unwrap();
                assert!(state.running.is_empty());
                state.shutdown = false;
                state.queue_hold = Some(QueueHoldStatus {
                    reason: QueueHoldReason::RecordsUnreadable,
                    detail: "fixture".into(),
                });
            }
            queue.resume_processing();
            {
                let mut state = queue.inner.state.lock().unwrap();
                assert!(state.running.is_empty());
                state.queue_hold = None;
            }
            queue.resume_processing();
            queue.join_test_workers(2, TEST_TRANSITION_TIMEOUT).unwrap();
            let snapshot = queue.collect_status_snapshot(Instant::now());
            assert_eq!(
                snapshot
                    .recent_tasks
                    .iter()
                    .map(|task| task.reference.as_str())
                    .collect::<Vec<_>>(),
                vec!["maintenance", "second", "first"]
            );
            assert!(!queue.contains_reference("coalesced"));
        }
    }

    #[test]
    fn processing_gate_holds_follower_before_catchup_admission_then_resumes_once() {
        let root = tempfile::tempdir().unwrap();
        set_processing(root.path(), false);
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let arrived = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let queue = processing_test_queue(
            root.path(),
            true,
            VecDeque::from([
                gated_plan(
                    Arc::clone(&arrived),
                    Arc::clone(&release),
                    Arc::clone(&cleanups),
                ),
                SpawnPlan::Process(FakeProcess::complete(2, Arc::clone(&cleanups))),
            ]),
        );
        queue.submit(command_request(
            &["journal", "think", "--day", "20260101"],
            "running",
            None,
        ));
        arrived.wait();
        let day = "20260102";
        queue.submit(command_request(
            &["journal", "think", "--day", day],
            "follower",
            Some(DailyCatchupProvenance { day: day.into() }),
        ));
        set_processing(root.path(), true);
        release.wait();
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
        assert!(queue.contains_reference("follower"));
        assert_eq!(
            queue
                .collect_status_snapshot(Instant::now())
                .recent_tasks
                .len(),
            1
        );
        assert!(!crate::catchup::catchup_state_path(root.path()).exists());
        // Keep the production admission record, but use the existing capability seam.
        queue.set_catchup_admission_capability(Arc::new(|| Ok(())));
        set_processing(root.path(), false);
        queue.resume_processing();
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
        queue.resume_processing();
        assert!(!queue.contains_reference("follower"));
        assert_eq!(
            queue
                .collect_status_snapshot(Instant::now())
                .recent_tasks
                .len(),
            2
        );
        assert!(crate::catchup::catchup_state_path(root.path()).exists());
    }

    #[test]
    fn processing_gate_recognizes_native_thinking_forms_only() {
        for command in [
            vec!["solstone", "journal", "think"],
            vec!["journal", "think"],
            vec!["/bin/solstone-core-journal", "think"],
            vec!["/bin/solstone.exe", "journal", "think"],
            vec!["/bin/solstone", "journal", "think"],
        ] {
            assert!(is_analysis_command(
                &command.into_iter().map(str::to_owned).collect::<Vec<_>>()
            ));
        }
        assert!(!is_analysis_command(&[
            "journal".into(),
            "indexer".into(),
            "refresh".into()
        ]));
    }

    #[test]
    fn clean_worker_exit_releases_partition_and_dispatches_follower() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        let arrived = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([
                gated_plan(
                    Arc::clone(&arrived),
                    Arc::clone(&release),
                    Arc::clone(&cleanups),
                ),
                SpawnPlan::Process(FakeProcess::complete(2, Arc::clone(&cleanups))),
            ]),
            None,
            observer,
        );

        assert_eq!(queue.submit(request("sentinel")), SubmitOutcome::Dispatched);
        arrived.wait();
        let follower = queue.submit(request("follower"));
        release.wait();
        assert_eq!(follower, SubmitOutcome::Queued);

        queue
            .join_test_workers(2, TEST_TRANSITION_TIMEOUT)
            .expect("workers");

        let snapshot = queue.collect_status_snapshot(Instant::now());
        assert!(snapshot.held.is_empty());
        assert_eq!(snapshot.recent_tasks.len(), 2);
        assert_eq!(snapshot.recent_tasks[0].reference, "sentinel");
        assert_eq!(snapshot.recent_tasks[1].reference, "follower");
    }

    #[test]
    fn queue_tests_never_reach_the_host_observer() {
        let obs = TestDefaultTreeObserver;
        let res = std::panic::catch_unwind(AssertUnwindSafe(|| {
            obs.observe(&ProcessInstance {
                pid: 1,
                birth: test_birth(1),
            });
        }));
        assert!(res.is_err());
    }

    #[test]
    fn termination_evidence_reaches_the_queue() {
        let queue = queue(true, 10, VecDeque::new());
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut fake = FakeProcess::idle(1, cleanups);
        fake.terminate_error = true;
        let mut births = HashMap::new();
        births.insert(2, test_birth(200));
        fake.snapshot = Some(ProcessTreeSnapshot {
            parent_pid: 1,
            parent_pgid: Some(1),
            descendants: vec![Descendant {
                pid: 2,
                ppid: 1,
                pgid: Some(1),
                uid: current_task_uid(),
            }],
            descendant_births: births,
        });
        let proc_handle: QueueProcessHandle = Arc::new(Mutex::new(Box::new(fake)));
        add_active_process(&queue, "t1", Arc::clone(&proc_handle));

        terminate_process(
            &queue.inner,
            "t1",
            0,
            proc_handle,
            Duration::from_millis(10),
        );

        let state = queue.inner.state.lock().unwrap();
        let active = state.active.get("t1").unwrap();
        assert!(active.termination_error.is_some());
        assert!(!active.snapshot_unavailable);
        assert_eq!(active.bound_identities.len(), 1);
        assert_eq!(active.bound_identities[0].instance.pid, 2);
    }

    #[test]
    fn spawn_error_mapping_separates_post_spawn_failures() {
        let clean_queue = queue(true, 10, VecDeque::from([SpawnPlan::Failure]));
        clean_queue.submit(request("clean-fail"));
        clean_queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .unwrap();
        let snap = clean_queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
        assert_eq!(snap.recent_tasks[0].exit_status, "error");

        #[cfg(unix)]
        {
            let observer = Arc::new(FakeTreeObserver::default());
            observer.verdicts.lock().unwrap().insert(
                1,
                InstanceVerdict::SameLive {
                    execution: ExecutionState::Running,
                },
            );
            let authority =
                LaunchAuthority::without_process(Disposition::IndependentBoundedHelper {
                    timeout: Duration::from_secs(10),
                });
            let live_queue = queue_with_sink_and_observer(
                true,
                10,
                VecDeque::from([SpawnPlan::LiveFailure(Box::new(authority))]),
                None,
                observer,
            );
            live_queue.submit(request("live-fail"));
            live_queue
                .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
                .unwrap();
            let snap = live_queue.collect_status_snapshot(Instant::now());
            assert_eq!(snap.held.len(), 1);
            assert_eq!(snap.held[0].reference, "live-fail");
        }
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn poll_error_with_live_root_holds_partition() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        observer.verdicts.lock().unwrap().insert(
            1,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([SpawnPlan::Process(FakeProcess::poll_error(1, cleanups))]),
            None,
            observer,
        );
        assert_eq!(queue.submit(request("poll-err")), SubmitOutcome::Dispatched);
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();

        let snap = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snap.held.len(), 1);
        assert_eq!(snap.held[0].reference, "poll-err");
        assert_eq!(snap.held[0].reasons, vec![ReasonCode::RootLive]);
    }

    #[test]
    fn poll_error_with_clean_observations_releases_despite_termination_error() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([SpawnPlan::Process(FakeProcess::poll_error(1, cleanups))]),
            None,
            observer,
        );
        assert_eq!(
            queue.submit(request("poll-err-clean")),
            SubmitOutcome::Dispatched
        );
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();

        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
        assert_eq!(snap.recent_tasks.len(), 1);
        assert_eq!(snap.recent_tasks[0].reference, "poll-err-clean");
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn ordinary_exit_with_live_group_member_holds_partition() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        *observer.census.lock().unwrap() = Some(InstanceCensus::Complete(vec![CensusRow {
            instance: ProcessInstance {
                pid: 10,
                birth: test_birth(500),
            },
            uid: current_task_uid(),
            ppid: 1,
            pgid: 1,
            execution: ExecutionState::Running,
        }]));

        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([SpawnPlan::Process(FakeProcess::complete(
                1,
                Arc::clone(&cleanups),
            ))]),
            None,
            Arc::clone(&observer),
        );

        assert_eq!(
            queue.submit(request("group-task")),
            SubmitOutcome::Dispatched
        );
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();

        let snap = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snap.held.len(), 1);
        assert_eq!(snap.held[0].reasons, vec![ReasonCode::GroupMemberLive]);

        *observer.census.lock().unwrap() = Some(InstanceCensus::Complete(Vec::new()));
        queue.enforce_deadlines(Instant::now() + Duration::from_secs(60));

        let snap2 = queue.collect_status_snapshot(Instant::now());
        assert!(snap2.held.is_empty());
        assert_eq!(snap2.recent_tasks[0].reference, "group-task");
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn each_unproven_observation_holds_and_its_changed_observation_releases() {
        // 1. RootLive -> Gone
        {
            let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let observer = Arc::new(FakeTreeObserver::default());
            observer.verdicts.lock().unwrap().insert(
                1,
                InstanceVerdict::SameLive {
                    execution: ExecutionState::Running,
                },
            );
            let queue = queue_with_sink_and_observer(
                true,
                10,
                VecDeque::from([SpawnPlan::Process(FakeProcess::complete(1, cleanups))]),
                None,
                Arc::clone(&observer),
            );
            queue.submit(request("t-root"));
            queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
            assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);
            observer
                .verdicts
                .lock()
                .unwrap()
                .insert(1, InstanceVerdict::NotSameOrExited);
            queue.enforce_deadlines(Instant::now() + Duration::from_secs(60));
            assert!(
                queue
                    .collect_status_snapshot(Instant::now())
                    .held
                    .is_empty()
            );
        }
        // 2. BoundLive -> Gone
        {
            let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let observer = Arc::new(FakeTreeObserver::default());
            observer.verdicts.lock().unwrap().insert(
                2,
                InstanceVerdict::SameLive {
                    execution: ExecutionState::Running,
                },
            );
            let mut fake = FakeProcess::complete(1, cleanups);
            let mut births = HashMap::new();
            births.insert(2, test_birth(200));
            fake.snapshot = Some(ProcessTreeSnapshot {
                parent_pid: 1,
                parent_pgid: Some(1),
                descendants: vec![Descendant {
                    pid: 2,
                    ppid: 1,
                    pgid: Some(1),
                    uid: current_task_uid(),
                }],
                descendant_births: births,
            });
            let queue = queue_with_sink_and_observer(
                true,
                10,
                VecDeque::from([SpawnPlan::Process(fake)]),
                None,
                Arc::clone(&observer),
            );
            queue.submit(request("t-bound"));
            queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
            assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);
            observer
                .verdicts
                .lock()
                .unwrap()
                .insert(2, InstanceVerdict::NotSameOrExited);
            queue.enforce_deadlines(Instant::now() + Duration::from_secs(60));
            assert!(
                queue
                    .collect_status_snapshot(Instant::now())
                    .held
                    .is_empty()
            );
        }
        // 3. Incomplete group -> Complete
        {
            let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let observer = Arc::new(FakeTreeObserver::default());
            *observer.census.lock().unwrap() = Some(InstanceCensus::Incomplete(Vec::new()));
            let queue = queue_with_sink_and_observer(
                true,
                10,
                VecDeque::from([SpawnPlan::Process(FakeProcess::complete(1, cleanups))]),
                None,
                Arc::clone(&observer),
            );
            queue.submit(request("t-group"));
            queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();
            assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);
            *observer.census.lock().unwrap() = Some(InstanceCensus::Complete(Vec::new()));
            queue.enforce_deadlines(Instant::now() + Duration::from_secs(60));
            assert!(
                queue
                    .collect_status_snapshot(Instant::now())
                    .held
                    .is_empty()
            );
        }
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn recovery_signals_only_bound_identities() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        observer.verdicts.lock().unwrap().insert(
            2,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        let mut fake = FakeProcess::complete(1, cleanups);
        let mut births = HashMap::new();
        births.insert(2, test_birth(200));
        fake.snapshot = Some(ProcessTreeSnapshot {
            parent_pid: 1,
            parent_pgid: Some(1),
            descendants: vec![Descendant {
                pid: 2,
                ppid: 1,
                pgid: Some(1),
                uid: current_task_uid(),
            }],
            descendant_births: births,
        });
        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([SpawnPlan::Process(fake)]),
            None,
            Arc::clone(&observer),
        );
        queue.submit(request("t-sig"));
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();

        queue.enforce_deadlines(Instant::now());

        let signals = observer.signals.lock().unwrap().clone();
        assert_eq!(signals.len(), 1);
        assert_eq!(signals[0].0.pid, 2);
        assert_eq!(signals[0].1, SignalKind::Terminate);
    }

    #[test]
    fn live_root_is_terminated_through_a_snapshot_before_any_signal() {
        let observer = Arc::new(FakeTreeObserver::default());
        observer.verdicts.lock().unwrap().insert(
            1,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        let queue =
            queue_with_sink_and_observer(true, 10, VecDeque::new(), None, Arc::clone(&observer));
        let proc_handle: QueueProcessHandle = Arc::new(Mutex::new(Box::new(FakeProcess::idle(
            1,
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        ))));
        {
            let mut state = queue.inner.state.lock().unwrap();
            state.held.insert(
                Partition::new("svc"),
                HeldEntry {
                    dispatch: dispatch("t-root-term"),
                    process: Some(proc_handle),
                    owner_uid: current_task_uid(),
                    bound_identities: Vec::new(),
                    bound_first_terminate_at: BTreeMap::new(),
                    first_held_at: Instant::now(),
                    first_held_at_unix: 0,
                    reasons: vec![ReasonCode::RootLive],
                    exit_code: -1,
                    termination_error: None,
                    snapshot_unavailable: false,
                    persisted: false,
                    records: Vec::new(),
                },
            );
        }
        queue.enforce_deadlines(Instant::now());
        assert!(observer.signals.lock().unwrap().is_empty());
    }

    #[test]
    fn reused_pids_never_become_bound_or_signalled() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        *observer.census.lock().unwrap() = Some(InstanceCensus::Complete(vec![
            CensusRow {
                instance: ProcessInstance {
                    pid: 1,
                    birth: test_birth(999),
                },
                uid: current_task_uid(),
                ppid: 0,
                pgid: 1,
                execution: ExecutionState::Running,
            },
            CensusRow {
                instance: ProcessInstance {
                    pid: 2,
                    birth: test_birth(200),
                },
                uid: 99999,
                ppid: 1,
                pgid: 1,
                execution: ExecutionState::Running,
            },
        ]));

        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([SpawnPlan::Process(FakeProcess::complete(1, cleanups))]),
            None,
            Arc::clone(&observer),
        );
        queue.submit(request("reused"));
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();

        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
        assert_eq!(snap.recent_tasks.len(), 1);
        assert!(observer.signals.lock().unwrap().is_empty());
    }

    #[test]
    fn deadline_snapshot_is_bound_before_the_worker_can_prove() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        observer.verdicts.lock().unwrap().insert(
            2,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        let mut fake = FakeProcess::idle(1, cleanups);
        let mut births = HashMap::new();
        births.insert(2, test_birth(200));
        fake.snapshot = Some(ProcessTreeSnapshot {
            parent_pid: 1,
            parent_pgid: Some(1),
            descendants: vec![Descendant {
                pid: 2,
                ppid: 1,
                pgid: Some(1),
                uid: current_task_uid(),
            }],
            descendant_births: births,
        });
        let proc_handle: QueueProcessHandle = Arc::new(Mutex::new(Box::new(fake)));
        let queue = queue_with_sink_and_observer(true, 10, VecDeque::new(), None, observer);
        add_active_process(&queue, "t-dl", proc_handle.clone());

        terminate_process(
            &queue.inner,
            "t-dl",
            0,
            proc_handle,
            Duration::from_millis(10),
        );

        let state = queue.inner.state.lock().unwrap();
        let active = state.active.get("t-dl").unwrap();
        assert_eq!(active.bound_identities.len(), 1);
        assert_eq!(active.bound_identities[0].instance.pid, 2);
    }

    #[test]
    fn deadline_termination_error_is_kept_and_surfaces_on_hold() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut fake = FakeProcess::idle(1, cleanups);
        fake.terminate_error = true;
        let proc_handle: QueueProcessHandle = Arc::new(Mutex::new(Box::new(fake)));
        let queue = queue(true, 10, VecDeque::new());
        add_active_process(&queue, "t-err", proc_handle.clone());

        terminate_process(
            &queue.inner,
            "t-err",
            0,
            proc_handle,
            Duration::from_millis(10),
        );

        let state = queue.inner.state.lock().unwrap();
        let active = state.active.get("t-err").unwrap();
        assert!(active.termination_error.is_some());
    }

    #[test]
    fn deadline_termination_thread_spawn_failure_is_recorded() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let fake = FakeProcess::idle(1, cleanups);
        let proc_handle: QueueProcessHandle = Arc::new(Mutex::new(Box::new(fake)));
        let queue = queue(true, 10, VecDeque::new());
        queue
            .set_worker_thread_spawner(Arc::new(|_| Err(io::Error::other("injected spawn error"))));
        add_active_process(&queue, "t-spawn-fail", proc_handle.clone());

        start_termination(
            Arc::clone(&queue.inner),
            "t-spawn-fail".to_owned(),
            0,
            proc_handle,
            Duration::from_millis(10),
        );

        let state = queue.inner.state.lock().unwrap();
        let active = state.active.get("t-spawn-fail").unwrap();
        assert_eq!(
            active.termination_error.as_deref(),
            Some("failed to spawn termination thread")
        );
    }

    #[test]
    fn coalesced_references_get_one_held_and_one_stopped() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        observer.verdicts.lock().unwrap().insert(
            1,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        let sink = Arc::new(RecordingEventSink::default());
        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([SpawnPlan::Process(FakeProcess::complete(1, cleanups))]),
            Some(Arc::clone(&sink) as Arc<dyn TaskQueueEventSink>),
            observer,
        );
        queue.inner.state.lock().unwrap().running.insert(
            Partition::new("svc"),
            RunningSlot {
                day_request: None,
                reference: "primary".to_owned(),
                command: Vec::new(),
            },
        );
        assert_eq!(queue.submit(request("follower")), SubmitOutcome::Queued);
        assert_eq!(
            queue.submit(request("follower-2")),
            SubmitOutcome::Coalesced
        );

        let mut dispatch_multi = dispatch("primary");
        dispatch_multi.references.push("follower-2".to_owned());
        let events_before = sink.0.lock().unwrap().len();
        for reference in &dispatch_multi.references {
            emit_queue_event(
                &queue.inner.options.queue_sink,
                Some(TaskQueueEvent::Held {
                    partition: dispatch_multi.submission.partition.clone(),
                    reference: reference.clone(),
                    command: dispatch_multi.submission.command.clone(),
                    reasons: vec![ReasonCode::RootLive],
                }),
            );
        }
        let events = sink.0.lock().unwrap().clone();
        assert_eq!(events.len() - events_before, 2);
    }

    #[test]
    fn worker_panic_leaves_partition_held_and_tick_survives() {
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        let queue = queue_with_sink_and_observer(
            true,
            10,
            VecDeque::from([SpawnPlan::Process(FakeProcess::poll_panic(1, cleanups))]),
            None,
            observer,
        );

        assert_eq!(queue.submit(request("panicker")), SubmitOutcome::Dispatched);
        queue.join_test_workers(1, TEST_TRANSITION_TIMEOUT).unwrap();

        let snapshot = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snapshot.held.len(), 1);
        assert_eq!(
            snapshot.held[0].reasons,
            vec![ReasonCode::WorkerEndedWithoutProof]
        );
    }

    #[test]
    fn recovery_pass_panic_does_not_disable_recovery() {
        let queue = queue(true, 10, VecDeque::new());
        struct PanickingObserver;
        impl TreeObserver for PanickingObserver {
            #[cfg(unix)]
            fn census_group(&self, _pgid: i32, _deadline: Option<Instant>) -> InstanceCensus {
                panic!("injected observer panic")
            }
            fn observe(&self, _instance: &ProcessInstance) -> InstanceVerdict {
                panic!("injected observer panic")
            }
            #[cfg(unix)]
            fn process_owner(&self, _pid: u32) -> ProcessOwner {
                panic!("injected observer panic")
            }
            fn signal_exact(
                &self,
                _target: ProcessInstance,
                _signal: SignalKind,
            ) -> Result<(), TerminationError> {
                panic!("injected observer panic")
            }
            fn job_quiescent(&self) -> Result<bool, io::Error> {
                panic!("injected observer panic")
            }
            fn boot_identity(&self) -> Option<String> {
                panic!("injected observer panic")
            }
            fn supervisor_identity(&self) -> Option<ProcessInstance> {
                panic!("injected observer panic")
            }
            fn descendant_tree(
                &self,
                _root: &ProcessInstance,
                _owner_uid: u32,
            ) -> Result<Vec<ProcessInstance>, ()> {
                panic!("injected observer panic")
            }
        }
        queue.set_tree_observer(Arc::new(PanickingObserver));
        {
            let mut state = queue.inner.state.lock().unwrap();
            state.held.insert(
                Partition::new("svc"),
                HeldEntry {
                    dispatch: dispatch("held-panic"),
                    process: None,
                    owner_uid: current_task_uid(),
                    bound_identities: Vec::new(),
                    bound_first_terminate_at: BTreeMap::new(),
                    first_held_at: Instant::now(),
                    first_held_at_unix: 0,
                    reasons: vec![ReasonCode::RootLive],
                    exit_code: 0,
                    termination_error: None,
                    snapshot_unavailable: false,
                    persisted: false,
                    records: Vec::new(),
                },
            );
        }
        queue.enforce_deadlines(Instant::now());
        assert!(
            !queue
                .inner
                .recovery_in_progress
                .load(std::sync::atomic::Ordering::SeqCst)
        );

        queue.set_tree_observer(Arc::new(FakeTreeObserver::default()));
        queue.enforce_deadlines(Instant::now());
        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
    }

    #[test]
    fn recovery_never_waits_on_a_termination_thread() {
        let queue = queue(true, 10, VecDeque::new());
        let spawned_thread = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let spawned_flag = Arc::clone(&spawned_thread);
        queue.set_worker_thread_spawner(Arc::new(move |_| {
            spawned_flag.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(thread::spawn(|| {
                thread::sleep(Duration::from_millis(50));
            }))
        }));
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let fake = FakeProcess::idle(1, cleanups);
        let proc_handle: QueueProcessHandle = Arc::new(Mutex::new(Box::new(fake)));
        {
            let mut state = queue.inner.state.lock().unwrap();
            state.held.insert(
                Partition::new("svc"),
                HeldEntry {
                    dispatch: dispatch("held-async"),
                    process: Some(proc_handle),
                    owner_uid: current_task_uid(),
                    bound_identities: Vec::new(),
                    bound_first_terminate_at: BTreeMap::new(),
                    first_held_at: Instant::now(),
                    first_held_at_unix: 0,
                    reasons: vec![ReasonCode::RootLive],
                    exit_code: 0,
                    termination_error: None,
                    snapshot_unavailable: false,
                    persisted: false,
                    records: Vec::new(),
                },
            );
        }
        let start = Instant::now();
        queue.enforce_deadlines(Instant::now());
        assert!(start.elapsed() < Duration::from_millis(40));
    }

    /// Recovery visits a held child about once a second, so the first time it
    /// was asked to end has to outlast a visit, or it is never made to.
    #[test]
    fn a_held_child_is_asked_once_then_made_to_end() {
        let queue = queue(true, 10, VecDeque::new());
        let observer = Arc::new(FakeTreeObserver::default());
        *observer.job_quiescent.lock().unwrap() = Some(Ok(false));
        let live = InstanceVerdict::SameLive {
            execution: ExecutionState::Running,
        };
        observer.verdicts.lock().unwrap().insert(105, live);
        observer
            .verdicts
            .lock()
            .unwrap()
            .insert(106, InstanceVerdict::NotSameOrExited);
        queue.set_tree_observer(observer.clone());
        let bound = |pid| LaunchedProcessIdentity {
            instance: ProcessInstance {
                pid,
                birth: test_birth(u64::from(pid)),
            },
            uid: current_task_uid(),
        };
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        queue.inner.state.lock().unwrap().held.insert(
            Partition::new("svc"),
            HeldEntry {
                dispatch: dispatch("held-child"),
                process: Some(Arc::new(Mutex::new(Box::new(FakeProcess::idle(
                    1, cleanups,
                ))))),
                owner_uid: current_task_uid(),
                bound_identities: vec![bound(105), bound(106)],
                bound_first_terminate_at: BTreeMap::new(),
                first_held_at: Instant::now(),
                first_held_at_unix: 0,
                reasons: vec![ReasonCode::BoundLive],
                exit_code: 0,
                termination_error: None,
                snapshot_unavailable: false,
                persisted: false,
                records: Vec::new(),
            },
        );

        let start = Instant::now();
        let sent = |after: Duration| {
            queue.enforce_deadlines(start + after);
            let held = !queue.collect_status_snapshot(start + after).held.is_empty();
            assert!(held, "a live child keeps the hold");
            observer.signals.lock().unwrap().clone()
        };
        let asked = (bound(105).instance, SignalKind::Terminate);
        let made = (bound(105).instance, SignalKind::Kill);
        assert_eq!(sent(Duration::ZERO), [asked]);
        assert_eq!(sent(Duration::from_secs(1)), [asked]);
        assert_eq!(sent(CAP_TERMINATION_TIMEOUT), [asked, made]);
    }

    #[test]
    fn status_and_submission_do_not_observe() {
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: PathBuf::new(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
        assert_eq!(queue.collect_queue_counts(), BTreeMap::new());
    }

    #[test]
    fn shutdown_and_shutdown_until_hold_forced_and_termination() {
        let q1 = queue(true, 10, VecDeque::new());
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let proc_handle: QueueProcessHandle =
            Arc::new(Mutex::new(Box::new(FakeProcess::idle(1, cleanups))));
        {
            let mut state = q1.inner.state.lock().unwrap();
            state.held.insert(
                Partition::new("svc"),
                HeldEntry {
                    dispatch: dispatch("held-shutdown"),
                    process: Some(proc_handle),
                    owner_uid: current_task_uid(),
                    bound_identities: Vec::new(),
                    bound_first_terminate_at: BTreeMap::new(),
                    first_held_at: Instant::now(),
                    first_held_at_unix: 0,
                    reasons: vec![ReasonCode::RootLive],
                    exit_code: 0,
                    termination_error: None,
                    snapshot_unavailable: false,
                    persisted: false,
                    records: Vec::new(),
                },
            );
        }
        let report = q1.shutdown_with_timeout(Duration::from_millis(50));
        assert_eq!(report.active_count, 1);
        assert!(report.forced);

        let q2 = queue(true, 10, VecDeque::new());
        {
            let mut state = q2.inner.state.lock().unwrap();
            state.held.insert(
                Partition::new("svc"),
                HeldEntry {
                    dispatch: dispatch("held-shutdown-2"),
                    process: None,
                    owner_uid: current_task_uid(),
                    bound_identities: Vec::new(),
                    bound_first_terminate_at: BTreeMap::new(),
                    first_held_at: Instant::now(),
                    first_held_at_unix: 0,
                    reasons: vec![ReasonCode::RootLive],
                    exit_code: 0,
                    termination_error: None,
                    snapshot_unavailable: false,
                    persisted: false,
                    records: Vec::new(),
                },
            );
        }
        let report2 = q2.shutdown_until(Instant::now() + Duration::from_millis(100));
        assert_eq!(report2.active_count, 1);
        assert!(report2.forced);
    }

    #[test]
    fn shutdown_does_not_wait_out_its_deadline_for_a_live_hold() {
        for bounded in [false, true] {
            let queue = queue(true, 10, VecDeque::new());
            let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let process: QueueProcessHandle =
                Arc::new(Mutex::new(Box::new(FakeProcess::idle(1, cleanups))));
            queue.inner.state.lock().unwrap().held.insert(
                Partition::new("svc"),
                HeldEntry {
                    dispatch: dispatch("held-live-shutdown"),
                    process: Some(process),
                    owner_uid: current_task_uid(),
                    bound_identities: Vec::new(),
                    bound_first_terminate_at: BTreeMap::new(),
                    first_held_at: Instant::now(),
                    first_held_at_unix: 0,
                    reasons: vec![ReasonCode::RootLive],
                    exit_code: 0,
                    termination_error: None,
                    snapshot_unavailable: false,
                    persisted: false,
                    records: Vec::new(),
                },
            );
            let (sender, receiver) = std::sync::mpsc::channel();
            thread::spawn(move || {
                let report = if bounded {
                    queue.shutdown_until(Instant::now() + Duration::from_secs(60))
                } else {
                    queue.shutdown_with_timeout(Duration::from_secs(60))
                };
                let _ = sender.send(report);
            });
            let report = receiver
                .recv_timeout(Duration::from_secs(5))
                .expect("a held partition must not hold shutdown until its deadline");
            assert_eq!(report.active_count, 1);
            assert!(report.forced);
        }
    }

    #[test]
    fn intent_is_persisted_before_spawn() {
        let journal = tempfile::tempdir().expect("journal");
        let arrived = Arc::new(Barrier::new(2));
        let release = Arc::new(Barrier::new(2));
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);
        queue.set_worker_spawner(plan_spawner(VecDeque::from([SpawnPlan::Process(
            FakeProcess::gated(Arc::clone(&arrived), Arc::clone(&release), cleanups),
        )])));

        queue.submit(request("t-intent"));
        arrived.wait();

        let in_flight_dir = crate::queue_hold_store::in_flight_directory(journal.path());
        assert!(in_flight_dir.exists());
        let scopes = std::fs::read_dir(&in_flight_dir)
            .expect("read in-flight dir")
            .flatten()
            .collect::<Vec<_>>();
        assert_eq!(scopes.len(), 1);
        let records = std::fs::read_dir(scopes[0].path())
            .expect("read scope dir")
            .flatten()
            .collect::<Vec<_>>();
        assert_eq!(records.len(), 1);
        let rec = crate::queue_hold_store::read_in_flight_record(&records[0].path())
            .expect("read intent record");
        assert_eq!(rec.phase, "running");
        assert!(!rec.held);

        release.wait();
        queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .expect("worker");
    }

    #[test]
    fn unwritable_records_hold_the_queue_without_spawning_or_history() {
        let journal = tempfile::tempdir().expect("journal");
        let observer = Arc::new(FakeTreeObserver::default());

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);
        queue.set_worker_spawner(plan_spawner(VecDeque::from([SpawnPlan::Panic(
            "must not spawn when record write fails",
        )])));

        let in_flight = crate::queue_hold_store::in_flight_directory(journal.path());
        std::fs::create_dir_all(in_flight.parent().unwrap()).unwrap();
        std::fs::write(&in_flight, b"blocking file").unwrap();

        assert_eq!(
            queue.submit(request("t-unwritable")),
            SubmitOutcome::Dispatched
        );
        queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .expect("worker");

        let snap = queue.collect_status_snapshot(Instant::now());
        assert_eq!(
            snap.queue_hold.as_ref().map(|h| h.reason),
            Some(QueueHoldReason::RecordsUnavailable)
        );
        assert!(snap.recent_tasks.is_empty());
        assert_eq!(snap.queues.get("svc"), Some(&1));
    }

    #[test]
    fn record_is_removed_only_after_proof() {
        let journal = tempfile::tempdir().expect("journal");
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);
        queue.set_worker_spawner(plan_spawner(VecDeque::from([SpawnPlan::Process(
            FakeProcess::complete(1, cleanups),
        )])));

        queue.submit(request("t-proof"));
        queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .expect("worker");

        let in_flight_dir = crate::queue_hold_store::in_flight_directory(journal.path());
        if in_flight_dir.exists() {
            for scope in std::fs::read_dir(&in_flight_dir).unwrap().flatten() {
                if scope.path().is_dir() {
                    let files = std::fs::read_dir(scope.path())
                        .unwrap()
                        .flatten()
                        .collect::<Vec<_>>();
                    assert!(files.is_empty());
                }
            }
        }
        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
        assert_eq!(snap.recent_tasks.len(), 1);
    }

    #[test]
    fn restart_loads_record_as_hold_and_queues_same_partition_work() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h1".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-held".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 10,
                birth: test_birth(10),
            }),
            group_id: Some(10),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });

        let snap = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snap.held.len(), 1);
        assert_eq!(snap.held[0].partition.as_str(), "svc");

        assert_eq!(queue.submit(request("t-next")), SubmitOutcome::Queued);
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn restart_hold_signals_only_recorded_bound_identities() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-bound".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-bound".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 100,
                birth: test_birth(100),
            }),
            group_id: Some(100),
            bound: vec![crate::queue_hold_store::PersistedBoundIdentity {
                pid: 200,
                birth: test_birth(200),
                uid: current_task_uid(),
            }],
            exit_code: Some(0),
            reasons: vec![ReasonCode::BoundLive],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());
        observer
            .verdicts
            .lock()
            .unwrap()
            .insert(100, InstanceVerdict::NotSameOrExited);
        observer.verdicts.lock().unwrap().insert(
            200,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer.clone());

        queue.enforce_deadlines(Instant::now());
        let signals = observer.signals.lock().unwrap().clone();
        assert_eq!(signals.len(), 1);
        assert_eq!(signals[0].0.pid, 200);
        assert_eq!(signals[0].1, SignalKind::Terminate);
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn unreadable_record_holds_across_two_restarts() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        std::fs::create_dir_all(rec_path.parent().unwrap()).unwrap();
        std::fs::write(&rec_path, b"invalid json content").unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());

        let q1 = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        q1.set_tree_observer(observer.clone());
        assert_eq!(q1.collect_status_snapshot(Instant::now()).held.len(), 1);
        q1.enforce_deadlines(Instant::now());
        assert_eq!(q1.collect_status_snapshot(Instant::now()).held.len(), 1);

        let q2 = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        q2.set_tree_observer(observer);
        assert_eq!(q2.collect_status_snapshot(Instant::now()).held.len(), 1);
    }

    #[test]
    fn record_from_an_earlier_boot_is_released_with_basis_reboot() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-boot".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-boot".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 100,
                birth: test_birth(100),
            }),
            group_id: Some(100),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("new-boot-id".to_owned());

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer.clone());

        assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);
        queue.enforce_deadlines(Instant::now());
        assert!(
            queue
                .collect_status_snapshot(Instant::now())
                .held
                .is_empty()
        );
        assert!(observer.signals.lock().unwrap().is_empty());
        assert!(!rec_path.exists());
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn held_persist_and_recovery_release_do_not_resurrect_a_record() {
        let journal = tempfile::tempdir().expect("journal");
        let cleanups = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observer = Arc::new(FakeTreeObserver::default());
        observer.verdicts.lock().unwrap().insert(
            100,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer.clone());
        queue.set_worker_spawner(plan_spawner(VecDeque::from([SpawnPlan::Process(
            FakeProcess::poll_error(100, cleanups),
        )])));

        let queue_clone = queue.clone();
        queue.set_held_persist_hook(Some(Arc::new(move || {
            let snap = queue_clone.collect_status_snapshot(Instant::now());
            let _ = snap;
        })));

        queue.submit(request("t-resurrect"));
        queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .expect("worker");

        assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);
    }

    #[test]
    fn unlistable_records_hold_the_whole_queue() {
        #[cfg(unix)]
        {
            if nix::unistd::getuid().is_root() {
                println!("skipping unlistable_records_hold_the_whole_queue: running as root");
                return;
            }
            use std::os::unix::fs::PermissionsExt;
            let journal = tempfile::tempdir().expect("journal");
            let in_flight = crate::queue_hold_store::in_flight_directory(journal.path());
            std::fs::create_dir_all(&in_flight).unwrap();
            std::fs::set_permissions(&in_flight, std::fs::Permissions::from_mode(0o000)).unwrap();

            let queue = TaskQueue::new(TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: journal.path().to_path_buf(),
                cap_resolver: Arc::new(FixedCap(10)),
                process_state_probe: Arc::new(UnreachableProcessStateProbe),
                queue_sink: None,
                process_sink: None,
                ready: true,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            });

            let snap = queue.collect_status_snapshot(Instant::now());
            assert_eq!(
                snap.queue_hold.as_ref().map(|h| h.reason),
                Some(QueueHoldReason::RecordsUnreadable)
            );
            std::fs::set_permissions(&in_flight, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn newly_listable_directory_is_loaded_before_clearing() {
        let journal = tempfile::tempdir().expect("journal");
        let observer = Arc::new(FakeTreeObserver::default());
        observer.verdicts.lock().unwrap().insert(
            10,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);

        {
            let mut state = queue.inner.state.lock().unwrap();
            state.queue_hold = Some(QueueHoldStatus {
                reason: QueueHoldReason::RecordsUnreadable,
                detail: "simulated unlistable".to_owned(),
            });
        }

        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-p1".to_owned(),
            partition: "p1".to_owned(),
            references: vec!["t-p1".to_owned()],
            command: vec!["p1".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 10,
                birth: test_birth(10),
            }),
            group_id: Some(10),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("p1"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        queue.enforce_deadlines(Instant::now());
        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.queue_hold.is_none());
        assert_eq!(snap.held.len(), 1);
        assert_eq!(snap.held[0].partition.as_str(), "p1");
    }

    #[test]
    fn identity_unavailable_hold_does_not_flap() {
        let journal = tempfile::tempdir().expect("journal");
        let observer = Arc::new(FakeTreeObserver::default());
        *observer.supervisor_id.lock().unwrap() = None;

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);

        queue.submit(request("t-flap"));
        queue
            .join_test_workers(1, TEST_TRANSITION_TIMEOUT)
            .expect("worker");

        assert_eq!(
            queue
                .collect_status_snapshot(Instant::now())
                .queue_hold
                .as_ref()
                .map(|h| h.reason),
            Some(QueueHoldReason::RecordsUnavailable)
        );

        queue.enforce_deadlines(Instant::now());
        assert_eq!(
            queue
                .collect_status_snapshot(Instant::now())
                .queue_hold
                .as_ref()
                .map(|h| h.reason),
            Some(QueueHoldReason::RecordsUnavailable)
        );
    }

    #[test]
    fn debris_is_not_a_record() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let scope_dir = crate::queue_hold_store::in_flight_directory(journal.path()).join(scope);
        std::fs::create_dir_all(&scope_dir).unwrap();
        std::fs::write(scope_dir.join(".DS_Store"), b"junk").unwrap();
        std::fs::write(scope_dir.join(".tmp_hold_probe_1.tmp"), b"junk").unwrap();
        std::fs::write(scope_dir.join("other.txt"), b"junk").unwrap();
        std::fs::create_dir_all(scope_dir.join("subfolder")).unwrap();

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });

        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
        assert!(snap.queue_hold.is_none());
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn two_records_for_one_partition_hold_until_both_are_proven() {
        let journal = tempfile::tempdir().expect("journal");
        let scope1 = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let scope2 = "05060708_p00000002_b00000000000000020000000000000064";

        let rec1 = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h1".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["ref-1".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: 100,
            root: Some(ProcessInstance {
                pid: 100,
                birth: test_birth(100),
            }),
            group_id: Some(100),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec2 = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h2".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["ref-2".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: 200,
            root: Some(ProcessInstance {
                pid: 200,
                birth: test_birth(200),
            }),
            group_id: Some(200),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };

        let p1 = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope1,
            &Partition::new("svc"),
        );
        let p2 = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope2,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&p1, &rec1).unwrap();
        crate::queue_hold_store::write_in_flight_record(&p2, &rec2).unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());
        observer
            .verdicts
            .lock()
            .unwrap()
            .insert(100, InstanceVerdict::NotSameOrExited);
        observer.verdicts.lock().unwrap().insert(
            200,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer.clone());

        assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);

        queue.enforce_deadlines(Instant::now());
        assert!(!p1.exists());
        assert!(p2.exists());
        assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);

        observer
            .verdicts
            .lock()
            .unwrap()
            .insert(200, InstanceVerdict::NotSameOrExited);
        queue.enforce_deadlines(Instant::now());
        assert!(!p2.exists());
        assert!(
            queue
                .collect_status_snapshot(Instant::now())
                .held
                .is_empty()
        );
    }

    #[test]
    fn restarted_hold_releases_one_stopped_per_recorded_reference() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-multi-ref".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["ref-a".to_owned(), "ref-b".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 100,
                birth: test_birth(100),
            }),
            group_id: Some(100),
            bound: Vec::new(),
            exit_code: Some(42),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        struct EventRecorder(Mutex<Vec<TaskQueueEvent>>);
        impl TaskQueueEventSink for EventRecorder {
            fn emit(&self, event: TaskQueueEvent) {
                self.0.lock().unwrap().push(event);
            }
        }
        let sink = Arc::new(EventRecorder(Mutex::new(Vec::new())));

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());
        observer
            .verdicts
            .lock()
            .unwrap()
            .insert(100, InstanceVerdict::NotSameOrExited);

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: Some(sink.clone()),
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);

        queue.enforce_deadlines(Instant::now());
        let events = sink.0.lock().unwrap().clone();
        let stopped_refs = events
            .iter()
            .filter_map(|e| match e {
                TaskQueueEvent::Stopped {
                    reference,
                    exit_code,
                    ..
                } => Some((reference.clone(), *exit_code)),
                _ => None,
            })
            .collect::<Vec<_>>();

        assert_eq!(
            stopped_refs,
            vec![("ref-a".to_owned(), 42), ("ref-b".to_owned(), 42)]
        );
    }

    #[test]
    fn exited_before_identity_record_releases_on_observation() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-exit".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-exit".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 100,
                birth: test_birth(100),
            }),
            group_id: Some(100),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());
        observer
            .verdicts
            .lock()
            .unwrap()
            .insert(100, InstanceVerdict::NotSameOrExited);

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);

        queue.enforce_deadlines(Instant::now());
        assert!(
            queue
                .collect_status_snapshot(Instant::now())
                .held
                .is_empty()
        );
        assert!(!rec_path.exists());
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn termination_bound_identities_survive_a_restart() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-term-survive".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-term-survive".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 100,
                birth: test_birth(100),
            }),
            group_id: Some(100),
            bound: vec![crate::queue_hold_store::PersistedBoundIdentity {
                pid: 105,
                birth: test_birth(105),
                uid: current_task_uid(),
            }],
            exit_code: Some(0),
            reasons: vec![ReasonCode::BoundLive],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());
        observer
            .verdicts
            .lock()
            .unwrap()
            .insert(100, InstanceVerdict::NotSameOrExited);
        observer.verdicts.lock().unwrap().insert(
            105,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer.clone());

        let t0 = Instant::now();
        queue.enforce_deadlines(t0);
        assert_eq!(observer.signals.lock().unwrap().len(), 1);
        assert_eq!(observer.signals.lock().unwrap()[0].1, SignalKind::Terminate);

        queue.enforce_deadlines(t0 + CAP_TERMINATION_TIMEOUT + Duration::from_millis(10));
        assert_eq!(observer.signals.lock().unwrap().len(), 2);
        assert_eq!(observer.signals.lock().unwrap()[1].1, SignalKind::Kill);
    }

    #[test]
    fn failed_rewrite_is_visible_and_retried() {
        let journal = tempfile::tempdir().expect("journal");
        let observer = Arc::new(FakeTreeObserver::default());

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer);

        queue.enforce_deadlines(Instant::now());
        let snap = queue.collect_status_snapshot(Instant::now());
        assert!(snap.held.is_empty());
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn handle_less_live_root_is_snapshotted_before_it_is_signalled() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-snap-first".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-snap-first".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 100,
                birth: test_birth(100),
            }),
            group_id: Some(100),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::RootLive],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());
        observer.verdicts.lock().unwrap().insert(
            100,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        observer.verdicts.lock().unwrap().insert(
            101,
            InstanceVerdict::SameLive {
                execution: ExecutionState::Running,
            },
        );
        observer.descendant_trees.lock().unwrap().insert(
            100,
            Ok(vec![ProcessInstance {
                pid: 101,
                birth: test_birth(101),
            }]),
        );

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer.clone());

        queue.enforce_deadlines(Instant::now());
        let signals = observer.signals.lock().unwrap().clone();
        assert_eq!(signals.len(), 2);
        assert_eq!(signals[0].0.pid, 100);
        assert_eq!(signals[0].1, SignalKind::Terminate);
        assert_eq!(signals[1].0.pid, 101);
        assert_eq!(signals[1].1, SignalKind::Terminate);
    }

    // Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
    #[cfg(unix)]
    #[test]
    fn intent_without_root_holds_until_reboot() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "intent".to_owned(),
            hold_id: "h-intent-noroot".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-intent-noroot".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: None,
            group_id: None,
            bound: Vec::new(),
            exit_code: None,
            reasons: Vec::new(),
            termination_error: None,
            snapshot_unavailable: false,
            held: false,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let observer = Arc::new(FakeTreeObserver::default());
        *observer.boot_id.lock().unwrap() = Some("boot".to_owned());

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(observer.clone());

        let snap = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snap.held.len(), 1);
        assert_eq!(snap.held[0].reasons, vec![ReasonCode::RootUnknown]);

        queue.enforce_deadlines(Instant::now());
        assert_eq!(queue.collect_status_snapshot(Instant::now()).held.len(), 1);

        *observer.boot_id.lock().unwrap() = Some("boot-after-reboot".to_owned());
        queue.enforce_deadlines(Instant::now());
        assert!(
            queue
                .collect_status_snapshot(Instant::now())
                .held
                .is_empty()
        );
        assert!(!rec_path.exists());
    }

    #[test]
    fn new_and_collect_status_snapshot_on_recorded_journal_do_not_panic() {
        let journal = tempfile::tempdir().expect("journal");
        let scope = &crate::queue_hold_store::format_scope_dir_name(
            Some("boot"),
            &ProcessInstance {
                pid: 1,
                birth: ProcessBirth::linux(1, 0, 100),
            },
        );
        let record = crate::queue_hold_store::InFlightRecord {
            phase: "running".to_owned(),
            hold_id: "h-nopanic".to_owned(),
            partition: "svc".to_owned(),
            references: vec!["t-nopanic".to_owned()],
            command: vec!["svc".to_owned()],
            day: None,
            scheduler_name: None,
            uid: current_task_uid(),
            created_unix: unix_seconds(),
            root: Some(ProcessInstance {
                pid: 10,
                birth: test_birth(10),
            }),
            group_id: Some(10),
            bound: Vec::new(),
            exit_code: Some(0),
            reasons: vec![ReasonCode::UnprovenAtStart],
            termination_error: None,
            snapshot_unavailable: false,
            held: true,
        };
        let rec_path = crate::queue_hold_store::partition_record_path(
            journal.path(),
            scope,
            &Partition::new("svc"),
        );
        crate::queue_hold_store::write_in_flight_record(&rec_path, &record).unwrap();

        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.path().to_path_buf(),
            cap_resolver: Arc::new(FixedCap(10)),
            process_state_probe: Arc::new(UnreachableProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });

        let snap = queue.collect_status_snapshot(Instant::now());
        assert_eq!(snap.held.len(), 1);
        assert_eq!(snap.held[0].partition.as_str(), "svc");
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_worker_preserves_unavailable_policy_and_runs_available_twin() {
        use solstone_core_journal_config::work_priority::WorkBand;

        let root = tempfile::tempdir().unwrap();
        let (sent, received) = mpsc::channel();
        let callable = Arc::new(move |command: &[String], _control: CallableTaskContext| {
            sent.send(command.to_vec()).unwrap();
            0
        });
        let queue = TaskQueue::with_callable_worker(
            TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: root.path().to_path_buf(),
                cap_resolver: Arc::new(FixedCap(10)),
                process_state_probe: Arc::new(UnreachableProcessStateProbe),
                queue_sink: None,
                process_sink: None,
                ready: true,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            },
            callable,
        );
        assert_eq!(
            read_work_policy(&queue.inner).lane,
            ThinkingLane::Unavailable
        );

        let command = vec![
            "solstone".to_owned(),
            "journal".to_owned(),
            "think".to_owned(),
            "--day".to_owned(),
            "20261012".to_owned(),
        ];
        let submission = Submission {
            discovered: false,
            partition: Partition::new("think"),
            cap: Duration::from_secs(60),
            command: command.clone(),
            reference: "analysis-test-ref".to_owned(),
            day: Some("20261012".to_owned()),
            scheduler_name: None,
            daily_catchup_provenance: None,
            priority: PriorityIntent::default(),
        };
        let dispatch = Dispatch {
            generation: 0,
            priority: WorkPriority {
                band: WorkBand::Recent,
                source_time: 20261012000000,
            },
            sources: vec![submission.clone()],
            submission,
            references: vec!["analysis-test-ref".to_owned()],
            daily_catchup_admission: None,
            preflight: None,
            day_request: None,
        };

        start_dispatch(Arc::clone(&queue.inner), dispatch);
        assert!(received.recv_timeout(Duration::from_millis(30)).is_err());
        assert!(queue.contains_reference("analysis-test-ref"));
        *queue.inner.work_policy_override.lock().unwrap() = Some(local_spending());
        queue.resume_processing();
        let dispatched = received
            .recv_timeout(Duration::from_secs(5))
            .expect("command should be dispatched to callable worker");
        assert_eq!(dispatched, command);
        let _ = queue.shutdown();
        queue.join_callable_workers().unwrap();
    }
    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_deadline_shutdown_retains_the_real_worker_until_join() {
        let root = tempfile::tempdir().unwrap();
        let (entered_send, entered) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let released = Mutex::new(released);
        let worker: CallableQueueWorker = Arc::new(move |_, stop| {
            entered_send.send(stop.cancelled).unwrap();
            released.lock().unwrap().recv().unwrap();
            0
        });
        let queue = TaskQueue::with_callable_worker(
            TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: root.path().to_path_buf(),
                cap_resolver: Arc::new(FixedCap(10)),
                process_state_probe: Arc::new(UnreachableProcessStateProbe),
                queue_sink: None,
                process_sink: None,
                ready: true,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            },
            worker,
        );
        queue.submit(request("callable-held"));
        let stop = entered.recv_timeout(Duration::from_secs(5)).unwrap();
        let started = Instant::now();
        let report = queue.shutdown_until(Instant::now() + Duration::from_millis(20));
        assert!(started.elapsed() < Duration::from_millis(500));
        assert!(report.forced);
        assert!(stop.load(std::sync::atomic::Ordering::Acquire));
        {
            let workers = queue.inner.callable_workers.lock().unwrap();
            let entry = workers
                .iter()
                .find(|entry| entry.reference == "callable-held")
                .unwrap();
            assert!(
                !entry.joined.load(std::sync::atomic::Ordering::Acquire)
                    && entry.observer.is_some(),
                "pending shutdown must retain the observer owning the actual native join"
            );
        }
        release.send(()).unwrap();
        queue.join_callable_workers().unwrap();
        assert!(queue.inner.callable_workers.lock().unwrap().is_empty());
        assert!(!queue.contains_reference("callable-held"));
    }

    #[test]
    fn callable_admission_refuses_held_daily_before_catchup_attempt() {
        let root = tempfile::tempdir().unwrap();
        let queue = TaskQueue::with_callable_worker_and_admission(
            TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: root.path().to_path_buf(),
                cap_resolver: Arc::new(FixedCap(10)),
                process_state_probe: Arc::new(UnreachableProcessStateProbe),
                queue_sink: None,
                process_sink: None,
                ready: true,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            },
            Arc::new(|_, _| panic!("held work must not execute")),
            Arc::new(|_| false),
            None,
        );
        let outcome = queue.submit(command_request(
            &[
                "solstone",
                "journal",
                "think",
                "--day",
                "20261012",
                "--daily-only",
            ],
            "held-daily",
            Some(DailyCatchupProvenance {
                day: "20261012".into(),
            }),
        ));
        assert!(matches!(outcome, SubmitOutcome::Rejected));
        assert!(!queue.contains_reference("held-daily"));
        assert!(!root.path().join("health/catchup-state.json").exists());
        let _ = queue.shutdown();
        queue.join_callable_workers().unwrap();
    }

    #[cfg(feature = "full-tests")]
    impl TaskQueue {
        pub(crate) fn reserve_fixture(
            &self,
            allowed: bool,
            own_endpoint: bool,
            jobs: &[(&str, &[&str])],
        ) -> Vec<String> {
            let mut state = ready_state(self);
            for (reference, command) in jobs {
                enqueue_locked(
                    &mut state,
                    normalize_request(
                        command_request(command, reference, None),
                        self.inner.options.cap_resolver.as_ref(),
                    ),
                );
            }
            let mut policy = selection(jiff::civil::date(2026, 1, 11), local_spending());
            policy.allowed = allowed;
            policy.own_endpoint = own_endpoint;
            let dispatches = take_ready(&mut state, policy);
            state.ready = false;
            dispatches
                .into_iter()
                .map(|d| d.submission.reference)
                .collect()
        }

        pub(crate) fn nothing_running(&self) -> bool {
            self.inner.state.lock().unwrap().running.is_empty()
        }

        pub(crate) fn finish_fixture(&self) {
            self.inner.state.lock().unwrap().running.clear();
        }
    }

    #[cfg(feature = "full-tests")]
    fn callable_control_queue(
        worker: CallableQueueWorker,
        cap: Duration,
        sink: Option<Arc<dyn TaskQueueEventSink>>,
    ) -> TaskQueue {
        struct TestCap(Duration);
        impl CapResolver for TestCap {
            fn cap_for(&self, _: &Partition) -> Duration {
                self.0
            }
        }
        let queue = TaskQueue::with_callable_worker(
            TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: PathBuf::new(),
                cap_resolver: Arc::new(TestCap(cap)),
                process_state_probe: Arc::new(UnreachableProcessStateProbe),
                queue_sink: sink,
                process_sink: None,
                ready: true,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            },
            worker,
        );
        *queue.inner.work_policy_override.lock().unwrap() = Some(local_spending());
        queue
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_pause_cancels_pending_and_owns_generation_resume_and_retry() {
        let (sent, received) = mpsc::channel();
        let queue = callable_control_queue(
            Arc::new(move |_, _| {
                sent.send(()).unwrap();
                0
            }),
            Duration::from_secs(30),
            None,
        );
        queue.inner.state.lock().unwrap().ready = false;
        assert_eq!(
            queue.submit(request("pending-before-restore")),
            SubmitOutcome::Pending
        );
        let first = queue.pause_callable_work().unwrap();
        queue.set_ready();
        assert_eq!(
            queue.submit(request("during-restore")),
            SubmitOutcome::Rejected
        );
        assert_eq!(queue.history()[0].exit_status, "cancelled");
        assert_eq!(queue.history()[0].reference, "pending-before-restore");
        assert!(!queue.contains_reference("pending-before-restore"));
        let current = queue.pause_callable_work().unwrap();
        assert!(first.resume().is_err());
        queue.inner.state.lock().unwrap().queue_hold = Some(QueueHoldStatus {
            reason: QueueHoldReason::RecordsUnavailable,
            detail: "controlled unresolved hold".into(),
        });
        assert!(current.resume().is_err());
        assert_eq!(
            queue.submit(request("still-closed")),
            SubmitOutcome::Rejected
        );
        // Only the safety owner may resolve this separate hold. The failed
        // resume retains the same token and can then actually be retried.
        queue.inner.state.lock().unwrap().queue_hold = None;
        current.resume().unwrap();
        queue.submit(request("fresh-after-restore"));
        received.recv_timeout(Duration::from_secs(5)).unwrap();
        current.resume().unwrap();
        let dropped = queue.pause_callable_work().unwrap();
        drop(dropped);
        assert_eq!(
            queue.submit(request("dropped-token")),
            SubmitOutcome::Rejected
        );
        let stopped = queue.pause_callable_work().unwrap();
        queue.shutdown();
        stopped.resume().unwrap();
        assert_eq!(queue.submit(request("after-stop")), SubmitOutcome::Rejected);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_pause_rejects_entry_preludes_that_cross_recovery() {
        let mut violations = Vec::new();
        for discovered in [false, true] {
            let (executed_send, executed) = mpsc::channel();
            let mut queue = callable_control_queue(
                Arc::new(move |args, _| {
                    executed_send.send(args[1].clone()).unwrap();
                    0
                }),
                Duration::from_secs(30),
                None,
            );
            let gate = CallableRetirementGate::default();
            let release = ReleaseCallableRetirement(gate.clone());
            let first = std::sync::atomic::AtomicBool::new(true);
            let (entered_send, entered) = mpsc::channel();
            Arc::get_mut(&mut queue.inner).unwrap().callable_admission =
                Some(Arc::new(move |_| {
                    if first.swap(false, std::sync::atomic::Ordering::AcqRel) {
                        entered_send.send(()).unwrap();
                        gate.wait();
                    }
                    true
                }));
            let old_queue = queue.clone();
            let old = thread::spawn(move || {
                let request = command_request(&["svc", "old"], "old-admission", None);
                if discovered {
                    let ExecutionRequest::Bus(request) = request else {
                        unreachable!()
                    };
                    old_queue.replace_discovered(vec![DiscoveredTask {
                        request,
                        day_request: None,
                    }]);
                    None
                } else {
                    Some(old_queue.submit(request))
                }
            });
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            let pause = queue.pause_callable_work().unwrap();
            pause.drain().unwrap();
            pause.resume().unwrap();
            queue.submit(command_request(&["svc", "fresh"], "fresh-admission", None));
            assert_eq!(
                executed.recv_timeout(Duration::from_secs(5)).unwrap(),
                "fresh"
            );
            queue.join_callable_workers().unwrap();
            drop(release);
            let outcome = old.join().unwrap();
            queue.join_callable_workers().unwrap();
            queue.shutdown();
            let late = executed.try_iter().collect::<Vec<_>>();
            if !late.is_empty() || (!discovered && outcome != Some(SubmitOutcome::Rejected)) {
                violations.push(format!(
                    "discovered={discovered}, stale_outcome={outcome:?}, late_native_calls={late:?}"
                ));
            }
        }
        assert!(
            violations.is_empty(),
            "entry admitted old native work after full pause/resume: {violations:?}"
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_pause_old_drainer_cannot_join_a_resumed_generation() {
        for same_token in [false, true] {
            let body = CallableRetirementGate::default();
            let body_release = ReleaseCallableRetirement(body.clone());
            let (worker_sent, worker_entered) = mpsc::channel();
            let queue = callable_control_queue(
                Arc::new(move |_, control| {
                    worker_sent.send(control.cancelled).unwrap();
                    body.wait();
                    0
                }),
                Duration::from_secs(30),
                None,
            );
            let old = Arc::new(queue.pause_callable_work().unwrap());
            let old_gate = CallableRetirementGate::default();
            let old_release = ReleaseCallableRetirement(old_gate.clone());
            let (old_sent, old_entered) = mpsc::channel();
            *queue.inner.callable_before_drain_join.lock().unwrap() = Some(Arc::new(move || {
                old_sent.send(()).unwrap();
                old_gate.wait();
            }));
            let (old_done_sent, old_done) = mpsc::channel();
            let old_drain = Arc::clone(&old);
            let old_owner = thread::spawn(move || {
                old_done_sent.send(old_drain.drain()).unwrap();
            });
            old_entered.recv_timeout(Duration::from_secs(5)).unwrap();
            let successor_queue = queue.clone();
            let (resumed_sent, resumed) = mpsc::channel();
            let successor = thread::spawn(move || {
                let pause = if same_token {
                    old
                } else {
                    Arc::new(successor_queue.pause_callable_work().unwrap())
                };
                pause.resume().unwrap();
                successor_queue.submit(request("fresh-generation-worker"));
                resumed_sent.send(()).unwrap();
            });
            let early = resumed.recv_timeout(Duration::from_millis(100));
            drop(old_release);
            if early.is_err() {
                resumed.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            let cancelled = worker_entered.recv_timeout(Duration::from_secs(5)).unwrap();
            // With the parent race the old join owns this live fresh worker and
            // cannot return until we release its body. Capture the actual stop flag
            // before cleanup. The repaired transition retires old before reopening.
            if early.is_ok() {
                let until = Instant::now() + Duration::from_secs(5);
                while !cancelled.load(std::sync::atomic::Ordering::Acquire)
                    && Instant::now() < until
                {
                    thread::yield_now();
                }
            } else {
                old_done
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap()
                    .unwrap();
            }
            let wrongly_cancelled = cancelled.load(std::sync::atomic::Ordering::Acquire);
            drop(body_release);
            successor.join().unwrap();
            old_owner.join().unwrap();
            queue.shutdown();
            queue.join_callable_workers().unwrap();
            assert!(
                !wrongly_cancelled,
                "old drainer cancelled an actual fresh-generation worker; successor_resumed_before_old_release={}",
                early.is_ok()
            );
            assert!(
                matches!(early, Err(mpsc::RecvTimeoutError::Timeout)),
                "new generation resumed while old retirement ownership was held"
            );
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_pause_cancels_every_coalesced_queued_reference() {
        let sink = Arc::new(RecordingEventSink(Mutex::new(Vec::new())));
        let queue = callable_control_queue(
            Arc::new(|_, _| panic!("old queued work executed")),
            Duration::from_secs(30),
            Some(sink.clone()),
        );
        let analysis = queue.pause_local_analysis();
        for reference in ["queued-one", "queued-two"] {
            queue.submit(command_request(
                &["journal", "think", "--day", "20261012"],
                reference,
                None,
            ));
            assert!(queue.contains_reference(reference));
        }
        let pause = queue.pause_callable_work().unwrap();
        pause.drain().unwrap();
        drop(analysis);
        for reference in ["queued-one", "queued-two"] {
            assert!(!queue.contains_reference(reference));
            let events = sink.0.lock().unwrap();
            assert_eq!(events.iter().filter(|event| matches!(event, TaskQueueEvent::Stopped { reference: stopped, exit_code: -15, .. } if stopped == reference)).count(), 1);
        }
        pause.resume().unwrap();
        queue.shutdown();
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_pause_drains_reserved_frames_before_any_worker_can_start() {
        let queue = callable_control_queue(
            Arc::new(|_, _| panic!("old reservation executed")),
            Duration::from_secs(30),
            None,
        );
        let selection = Selection::read(&queue.inner);
        let dispatch = {
            let mut state = queue.inner.state.lock().unwrap();
            enqueue_locked(
                &mut state,
                normalize_request(
                    request("reserved-before-restore"),
                    queue.inner.options.cap_resolver.as_ref(),
                ),
            );
            take_ready(&mut state, selection).pop().unwrap()
        };
        let pause = Arc::new(queue.pause_callable_work().unwrap());
        let drain_pause = Arc::clone(&pause);
        let (sent, received) = mpsc::channel();
        let drainer = thread::spawn(move || {
            sent.send(drain_pause.drain()).unwrap();
        });
        let early = received.recv_timeout(Duration::from_millis(100));
        start_dispatch(Arc::clone(&queue.inner), dispatch);
        let result = if early.is_err() {
            received.recv_timeout(Duration::from_secs(5)).unwrap()
        } else {
            early.clone().unwrap()
        };
        drainer.join().unwrap();
        assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
        result.unwrap();
        assert_eq!(queue.history()[0].exit_status, "cancelled");
        pause.resume().unwrap();
        queue.shutdown();
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_pause_drains_preparation_and_reports_its_unwind() {
        for unwind in [false, true] {
            let queue = callable_control_queue(
                Arc::new(|_, _| panic!("refused preparation executed")),
                Duration::from_secs(30),
                None,
            );
            let gate = CallableRetirementGate::default();
            let release = ReleaseCallableRetirement(gate.clone());
            let (entered_send, entered) = mpsc::channel();
            queue.set_catchup_admission_capability(Arc::new(move || {
                entered_send.send(()).unwrap();
                gate.wait();
                if unwind {
                    panic!("controlled preparation unwind");
                }
                Err(CatchupError::CapabilityUnavailable)
            }));
            let submit_queue = queue.clone();
            let submitter = thread::spawn(move || {
                submit_queue.submit(command_request(
                    &["svc", "catchup"],
                    "preparing",
                    Some(DailyCatchupProvenance {
                        day: "20261012".into(),
                    }),
                ))
            });
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            let pause = Arc::new(queue.pause_callable_work().unwrap());
            let drain_pause = Arc::clone(&pause);
            let (sent, received) = mpsc::channel();
            let drainer = thread::spawn(move || {
                sent.send(drain_pause.drain()).unwrap();
            });
            let early = received.recv_timeout(Duration::from_millis(100));
            drop(release);
            submitter.join().unwrap();
            let outcome = if early.is_err() {
                received.recv_timeout(Duration::from_secs(5)).unwrap()
            } else {
                early.clone().unwrap()
            };
            drainer.join().unwrap();
            assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
            assert_eq!(outcome.is_err(), unwind);
            assert!(!queue.contains_reference("preparing"));
            assert_eq!(queue.callable_workers_failed(), unwind);
            if !unwind {
                pause.resume().unwrap();
            }
            queue.shutdown();
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_pause_joins_actual_tls_retirement() {
        struct ExitWait {
            entered: mpsc::Sender<()>,
            gate: CallableRetirementGate,
        }
        impl Drop for ExitWait {
            fn drop(&mut self) {
                if self.entered.send(()).is_ok() {
                    self.gate.wait();
                }
            }
        }
        thread_local! { static EXIT_WAIT: std::cell::RefCell<Option<ExitWait>> = const { std::cell::RefCell::new(None) }; }
        let body = CallableRetirementGate::default();
        let tls = CallableRetirementGate::default();
        let body_release = ReleaseCallableRetirement(body.clone());
        let tls_release = ReleaseCallableRetirement(tls.clone());
        let (entered_send, entered) = mpsc::channel();
        let queue = callable_control_queue(
            Arc::new(move |_, _| {
                EXIT_WAIT.with(|s| {
                    *s.borrow_mut() = Some(ExitWait {
                        entered: entered_send.clone(),
                        gate: tls.clone(),
                    })
                });
                body.wait();
                0
            }),
            Duration::from_secs(30),
            None,
        );
        queue.submit(request("actual-tls"));
        let stop_queue = queue.clone();
        let stop_join = thread::spawn(move || stop_queue.join_callable_workers());
        let until = Instant::now() + Duration::from_secs(5);
        while !queue.inner.callable_workers.lock().unwrap().is_empty() {
            assert!(
                Instant::now() < until,
                "Stop did not take actual retirement ownership"
            );
            thread::yield_now();
        }
        let pause = Arc::new(queue.pause_callable_work().unwrap());
        let drain_pause = Arc::clone(&pause);
        let (sent, received) = mpsc::channel();
        // Spawn every participant before TLS teardown can own a loader lock.
        let drainer = thread::spawn(move || {
            sent.send(drain_pause.drain()).unwrap();
        });
        drop(body_release);
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(!queue.contains_reference("actual-tls"));
        let early = received.recv_timeout(Duration::from_millis(100));
        drop(tls_release);
        let outcome = if early.is_err() {
            received.recv_timeout(Duration::from_secs(5)).unwrap()
        } else {
            early.clone().unwrap()
        };
        drainer.join().unwrap();
        stop_join.join().unwrap().unwrap();
        assert!(matches!(early, Err(mpsc::RecvTimeoutError::Timeout)));
        outcome.unwrap();
        pause.resume().unwrap();
        queue.shutdown();
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_context_preserves_explicit_priority_and_expires_at_the_task_cap() {
        use solstone_core_journal_config::work_priority::WorkBand;
        let (send, received) = mpsc::channel();
        let worker: CallableQueueWorker = Arc::new(move |_, context| {
            thread::sleep(
                context.deadline.saturating_duration_since(Instant::now())
                    + Duration::from_millis(5),
            );
            send.send((context.priority, context.is_cancelled()))
                .unwrap();
            0
        });
        let sink = Arc::new(RecordingEventSink(Mutex::new(Vec::new())));
        let queue = callable_control_queue(worker, Duration::from_millis(50), Some(sink.clone()));
        let expected = WorkPriority {
            band: WorkBand::Import,
            source_time: 20200101120000,
        };
        let mut request = request("callable-cap");
        let ExecutionRequest::Bus(bus) = &mut request else {
            unreachable!()
        };
        bus.priority = Some(expected);
        let began = Instant::now();
        queue.submit(request);
        let (priority, cancelled) = received.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(priority, expected);
        assert!(
            cancelled,
            "the actual task cap must reach the callable checkpoint"
        );
        assert!(began.elapsed() < Duration::from_secs(1));
        queue.join_callable_workers().unwrap();
        assert!(sink.0.lock().unwrap().iter().any(|event| matches!(event,
            TaskQueueEvent::Stopped { reference, exit_code: -1, .. } if reference == "callable-cap")));
    }

    #[cfg(feature = "full-tests")]
    #[derive(Clone, Default)]
    struct CallableRetirementGate(Arc<(Mutex<bool>, Condvar)>);

    #[cfg(feature = "full-tests")]
    impl CallableRetirementGate {
        fn wait(&self) {
            let (lock, ready) = &*self.0;
            let mut released = lock.lock().unwrap_or_else(|p| p.into_inner());
            let deadline = Instant::now() + Duration::from_secs(10);
            while !*released {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return;
                }
                released = ready
                    .wait_timeout(released, remaining)
                    .unwrap_or_else(|p| p.into_inner())
                    .0;
            }
        }

        fn release(&self) {
            *self.0.0.lock().unwrap_or_else(|p| p.into_inner()) = true;
            self.0.1.notify_all();
        }
    }

    #[cfg(feature = "full-tests")]
    struct ReleaseCallableRetirement(CallableRetirementGate);

    #[cfg(feature = "full-tests")]
    impl Drop for ReleaseCallableRetirement {
        fn drop(&mut self) {
            self.0.release();
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_reference_reuse_retains_both_handles_until_observers_join() {
        struct Completed(mpsc::Sender<()>);
        impl TaskQueueEventSink for Completed {
            fn emit(&self, event: TaskQueueEvent) {
                if matches!(
                    event,
                    TaskQueueEvent::QueueChanged {
                        running_reference: None,
                        ..
                    }
                ) {
                    let _ = self.0.send(());
                }
            }
        }
        let (completed_send, completed) = mpsc::channel();
        let queue = callable_control_queue(
            Arc::new(|_, _| 0),
            Duration::from_secs(30),
            Some(Arc::new(Completed(completed_send))),
        );
        let gate = CallableRetirementGate::default();
        let release = ReleaseCallableRetirement(gate.clone());
        let (entered_send, entered) = mpsc::channel();
        // Gate observers outside TLS: Windows holds the loader lock in TLS
        // destructors, so a blocked destructor cannot await a new thread.
        queue.set_worker_thread_spawner(Arc::new(move |join| {
            let gate = gate.clone();
            let entered_send = entered_send.clone();
            thread::Builder::new().spawn(move || {
                let _ = entered_send.send(());
                gate.wait();
                join();
            })
        }));
        queue.submit(request("reused-reference"));
        completed.recv_timeout(Duration::from_secs(5)).unwrap();
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(
            !queue.contains_reference("reused-reference"),
            "logical completion precedes native join"
        );
        queue.submit(request("reused-reference"));
        completed.recv_timeout(Duration::from_secs(5)).unwrap();
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        let retained = {
            let workers = queue.inner.callable_workers.lock().unwrap();
            workers
                .iter()
                .filter(|entry| !entry.joined.load(std::sync::atomic::Ordering::Acquire))
                .count()
        };
        let began = Instant::now();
        let report = queue.shutdown_until(Instant::now() + Duration::from_millis(20));
        let elapsed = began.elapsed();
        drop(release);
        queue.join_callable_workers().unwrap();
        assert!(
            elapsed < Duration::from_millis(500),
            "pending native joins must not block bounded shutdown: {elapsed:?}"
        );
        assert_eq!(
            retained, 2,
            "a reused reference must not replace the first live handle"
        );
        assert!(report.forced, "unjoined workers are real pending work");
        assert!(queue.inner.callable_workers.lock().unwrap().is_empty());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_tls_retirement_retains_native_join_and_bounds_shutdown() {
        struct ExitWait {
            entered: mpsc::Sender<()>,
            gate: CallableRetirementGate,
        }
        impl Drop for ExitWait {
            fn drop(&mut self) {
                if self.entered.send(()).is_ok() {
                    self.gate.wait();
                }
            }
        }
        thread_local! { static EXIT_WAIT: std::cell::RefCell<Option<ExitWait>> = const { std::cell::RefCell::new(None) }; }
        let gate = CallableRetirementGate::default();
        let body_gate = CallableRetirementGate::default();
        let (entered_send, entered) = mpsc::channel();
        let release = ReleaseCallableRetirement(gate.clone());
        let body_release = ReleaseCallableRetirement(body_gate.clone());
        let queue = callable_control_queue(
            Arc::new(move |_, _| {
                EXIT_WAIT.with(|slot| {
                    *slot.borrow_mut() = Some(ExitWait {
                        entered: entered_send.clone(),
                        gate: gate.clone(),
                    })
                });
                body_gate.wait();
                0
            }),
            Duration::from_secs(30),
            None,
        );
        let (observer_send, observer_started) = mpsc::channel();
        queue.set_worker_thread_spawner(Arc::new(move |join| {
            let observer_send = observer_send.clone();
            thread::Builder::new().spawn(move || {
                let _ = observer_send.send(());
                join();
            })
        }));
        queue.submit(request("tls-retirement"));
        // Start the actual native-join owner before entering the Windows TLS
        // loader lock. No second worker or observer is spawned while it is held.
        observer_started
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        drop(body_release);
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(!queue.contains_reference("tls-retirement"));
        {
            let workers = queue.inner.callable_workers.lock().unwrap();
            assert_eq!(workers.len(), 1);
            assert!(workers[0].observer.is_some());
            assert!(!workers[0].joined.load(std::sync::atomic::Ordering::Acquire));
        }
        let began = Instant::now();
        let report = queue.shutdown_until(Instant::now() + Duration::from_millis(20));
        let elapsed = began.elapsed();
        drop(release);
        queue.join_callable_workers().unwrap();
        assert!(
            elapsed < Duration::from_millis(500),
            "TLS teardown must not block bounded shutdown: {elapsed:?}"
        );
        assert!(report.forced, "TLS retirement is real pending work");
        assert!(queue.inner.callable_workers.lock().unwrap().is_empty());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_observer_spawn_failure_retains_the_original_worker_for_retirement() {
        let (entered_send, entered) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let released = Mutex::new(released);
        let queue = callable_control_queue(
            Arc::new(move |_, _| {
                entered_send.send(()).unwrap();
                released
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(10))
                    .unwrap();
                0
            }),
            Duration::from_secs(30),
            None,
        );
        queue.set_worker_thread_spawner(Arc::new(|_| {
            Err(io::Error::other("join observer spawn refused"))
        }));
        queue.submit(request("observer-failure"));
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        let began = Instant::now();
        let report = queue.shutdown_until(Instant::now() + Duration::from_millis(20));
        assert!(began.elapsed() < Duration::from_millis(500));
        assert!(report.forced);
        {
            let workers = queue.inner.callable_workers.lock().unwrap();
            assert_eq!(workers.len(), 1);
            assert!(workers[0].observer.is_none());
            assert!(workers[0].worker.lock().unwrap().is_some());
            assert!(!workers[0].joined.load(std::sync::atomic::Ordering::Acquire));
        }
        release.send(()).unwrap();
        assert!(
            queue.join_callable_workers().is_err(),
            "observer failure stays failed after real drain"
        );
        assert!(queue.inner.callable_workers.lock().unwrap().is_empty());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn callable_panic_payload_is_retained_and_failure_stays_sticky() {
        use std::sync::atomic::{AtomicBool, Ordering};
        struct Payload(Arc<AtomicBool>);
        impl Drop for Payload {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Release);
            }
        }
        let dropped = Arc::new(AtomicBool::new(false));
        let payload_flag = Arc::clone(&dropped);
        let queue = callable_control_queue(
            Arc::new(move |_, _| std::panic::panic_any(Payload(Arc::clone(&payload_flag)))),
            Duration::from_secs(30),
            None,
        );
        queue.submit(request("callable-panic"));
        assert!(queue.join_callable_workers().is_err());
        assert!(queue.callable_workers_failed());
        assert_eq!(queue.inner.callable_panics.lock().unwrap().len(), 1);
        assert!(!dropped.load(Ordering::Acquire));
        assert!(queue.join_callable_workers().is_err());
    }

    #[test]
    fn thinking_recovery_treats_exit_empty_on_retry_unit_as_breaker_neutral() {
        let retry_cmd = vec![
            "solstone".to_owned(),
            "journal".to_owned(),
            "think".to_owned(),
            "--day".to_owned(),
            "20261209".to_owned(),
            "--retry-unit".to_owned(),
            "a".repeat(64),
            "--retry-cause".to_owned(),
            "transient:1".to_owned(),
        ];
        assert!(asks_for_thinking(&retry_cmd));
        let make_record = |exit_code: i32| TaskHistoryRecord {
            partition: Partition::new("daily"),
            command: retry_cmd.clone(),
            reference: "supervisor-retry-talent-20261209-test".into(),
            ended_at: SystemTime::now(),
            exit_status: exit_status_for_code(exit_code).to_owned(),
            scheduler_name: None,
        };

        // 1. Closed breaker: >= 3 consecutive EXIT_EMPTY (66 -> "empty") retries never trip it.
        let mut recovery = ThinkingRecovery::default();
        for _ in 0..5 {
            recovery.record(&make_record(crate::process::EXIT_EMPTY), None);
        }
        assert_eq!(recovery.failures, 0);
        assert!(recovery.last_failure.is_none());

        // 2. Open breaker (3 real failures): EXIT_EMPTY (66 -> "empty") keeps it open
        //    (neither resets to 0 nor alters the failure count), while exit 0 ("ok") resets it.
        for _ in 0..THINKING_FAILURE_RUN {
            recovery.record(&make_record(1), None);
        }
        assert_eq!(recovery.failures, THINKING_FAILURE_RUN);
        let opened_at = recovery.last_failure;
        recovery.record(&make_record(crate::process::EXIT_EMPTY), None);
        assert_eq!(
            recovery.failures, THINKING_FAILURE_RUN,
            "EXIT_EMPTY must not reset an already-open ThinkingRecovery breaker"
        );
        assert_eq!(recovery.last_failure, opened_at);

        // Real error keeps it open; real success ("ok") resets it.
        recovery.record(&make_record(1), None);
        assert_eq!(recovery.failures, THINKING_FAILURE_RUN);
        recovery.record(&make_record(0), None);
        assert_eq!(recovery.failures, 0);
        assert!(recovery.last_failure.is_none());
    }
}
