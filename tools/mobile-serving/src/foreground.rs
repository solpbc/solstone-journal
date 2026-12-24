// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! App-owned processing using the maintained discovery, Sense, think and schedule owners.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_backup_web::BackupWebDeps;
use solstone_core_cortex::{CallableCortex, CallableRoots};
use solstone_core_cortex_client::{
    CortexRequest, CortexRequestClient, CortexRequestPolicy, WaitForUsesReport,
};
use solstone_core_depict::WireClient;
use solstone_core_describe::session::{DescribeSession, DescribeSessionFactory};
use solstone_core_generate::{
    ClientError, GenerateExecutor, GenerateRequest, GenerateResponse, SessionCloseError,
    SessionCompletion, SessionFailure, SessionFailureReason, SessionReceiveError,
    SessionSubmitError,
};
use solstone_core_journal_config::work_priority::{WorkBand, WorkPriority};
use solstone_core_journal_io::JournalRoot;
use solstone_core_sense::{SenseExecutor, SenseJobResult};
use solstone_core_system::cap::DefaultCapResolver;
use solstone_core_system::process::ChildLaunchContext;
use solstone_core_system::queue::{
    CallableQueuePause, CallableQueueWorker, CallableTaskContext, ProcessState, ProcessStateProbe,
    TaskQueue, TaskQueueEvent, TaskQueueEventSink, TaskQueueOptions,
};

use solstone_core_system::request::{BusTaskRequest, ExecutionRequest, ScheduledRequest, TaskArgv};
use solstone_core_system::schedule::{
    CheckReport, ScheduleEngine, ScheduleError, ScheduleNow, ScheduleSubmissionSink,
};
use solstone_core_system::status_wire::{
    ServiceCandidate, SupervisorStatusWireInput, project_supervisor_status,
};
use solstone_core_think_cli::planner::{
    FlushState, PendingFlush, WorkDiscovery, check_activity_settle, check_segment_flush,
    day_still_closing,
};
use solstone_core_think_cli::{CortexBoundary, DispatchFailure, IndexBoundary, ThinkContext};

/// Persist the explicit owner hold through the bound journal even before the
/// foreground host starts. Generic lifecycle cancellation never calls this.
pub fn persist_owner_stop(root: &JournalRoot) -> Result<(), String> {
    root.revalidate_canonical_binding()
        .map_err(|e| e.to_string())?;
    solstone_core_system::work_intent::stop_rebuilds(root.canonical_path())?;
    root.revalidate_canonical_binding()
        .map_err(|e| e.to_string())
}

static HOST_ACTIVE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static HOST_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(all(test, feature = "full-tests"))]
pub(super) static TEST_LOCK: Mutex<()> = Mutex::new(());
#[cfg(all(test, feature = "full-tests"))]
static DESCRIBE_CANCEL_AT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(all(test, feature = "full-tests"))]
static DESCRIBE_POLLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(all(test, feature = "full-tests"))]
static DESCRIBE_TEST_LOCK: Mutex<()> = Mutex::new(());
#[cfg(all(test, feature = "full-tests"))]
static DESCRIBE_AFTER_ENTRY: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);
#[cfg(all(test, feature = "full-tests"))]
static TEST_DEPICT_DETECTION: Mutex<Option<Value>> = Mutex::new(None);
#[cfg(all(test, feature = "full-tests"))]
type StartupCatchUpHook = Box<dyn FnOnce() -> Result<(), String> + Send>;
#[cfg(all(test, feature = "full-tests"))]
static STARTUP_AFTER_CATCH_UP: Mutex<Option<StartupCatchUpHook>> = Mutex::new(None);
#[cfg(all(test, feature = "full-tests"))]
static STARTUP_BEFORE_QUEUE_READY: Mutex<Option<StartupCatchUpHook>> = Mutex::new(None);
#[cfg(all(test, feature = "full-tests"))]
static REQUEST_SUBMITTED: Mutex<
    Option<std::sync::mpsc::Sender<(String, solstone_core_system::queue::SubmitOutcome)>>,
> = Mutex::new(None);
type Checkpoint = Arc<dyn Fn() -> bool + Send + Sync>;
#[allow(clippy::type_complexity)]
type ForegroundRestart = Arc<dyn Fn() -> Result<(), String> + Send + Sync>;
type DiscoveryStarter = Arc<dyn Fn() -> Result<bool, String> + Send + Sync>;
struct OwnerQueue {
    generation: u64,
    root: Weak<JournalRoot>,
    queue: Weak<TaskQueue>,
    cancelled: Weak<dyn Fn() -> bool + Send + Sync>,
}
static OWNER_QUEUE: Mutex<Option<OwnerQueue>> = Mutex::new(None);
static OWNER_REQUEST_SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Submit to this process's one live foreground queue. A Weak capability owns
/// no runtime; checked Stop revokes it before joining admitted work.
pub(super) fn submit_owner_think(
    root: &JournalRoot,
    args: Vec<String>,
) -> Result<String, &'static str> {
    submit_owner_command(
        root,
        solstone_core_system::partition::canonical_journal_command(
            std::iter::once("think".to_owned()).chain(args),
        ),
    )
}
pub(super) fn submit_owner_maintenance(
    root: &JournalRoot,
    routine: &str,
) -> Result<String, &'static str> {
    submit_owner_command(
        root,
        solstone_core_system::partition::canonical_journal_command(["maintenance", "run", routine]),
    )
}

pub(super) fn submit_owner_offload(
    root: &JournalRoot,
    reference: String,
) -> Result<String, &'static str> {
    let (owner, queue, cancelled) = owner_queue(root)?;
    submit_bound_owner_command(
        &owner,
        &queue,
        &cancelled,
        solstone_core_system::partition::canonical_journal_command([
            "maintenance",
            "run",
            "backup:offload",
        ]),
        Some(reference),
    )
}

pub(super) fn owner_offload_state(
    root: &JournalRoot,
    reference: &str,
) -> Result<Option<&'static str>, &'static str> {
    let (owner, queue, cancelled) = owner_queue(root)?;
    let snapshot = queue.collect_status_snapshot(Instant::now());
    let state = if snapshot
        .held
        .iter()
        .any(|row| row.reference == reference || row.references.iter().any(|r| r == reference))
    {
        Some("held")
    } else if snapshot.tasks.iter().any(|row| row.reference == reference) {
        Some("running")
    } else if queue.contains_reference(reference) {
        Some("accepted")
    } else {
        None
    };
    if cancelled() || owner.revalidate_canonical_binding().is_err() {
        return Err("queue unavailable");
    }
    Ok(state)
}
fn owner_queue(
    root: &JournalRoot,
) -> Result<(Arc<JournalRoot>, Arc<TaskQueue>, Checkpoint), &'static str> {
    let (owner, queue, cancelled) = {
        let slot = OWNER_QUEUE.lock().map_err(|_| "queue unavailable")?;
        let owner = slot.as_ref().ok_or("queue unavailable")?;
        (
            owner.root.upgrade().ok_or("queue unavailable")?,
            owner.queue.upgrade().ok_or("queue unavailable")?,
            owner.cancelled.upgrade().ok_or("queue unavailable")?,
        )
    };
    if cancelled()
        || owner.canonical_path() != root.canonical_path()
        || owner.revalidate_canonical_binding().is_err()
        || root.revalidate_canonical_binding().is_err()
    {
        return Err("queue unavailable");
    }
    Ok((owner, queue, cancelled))
}

fn submit_owner_command(root: &JournalRoot, command: Vec<String>) -> Result<String, &'static str> {
    let (owner, queue, cancelled) = owner_queue(root)?;
    submit_bound_owner_command(&owner, &queue, &cancelled, command, None)
}
fn submit_bound_owner_command(
    owner: &JournalRoot,
    queue: &TaskQueue,
    cancelled: &Checkpoint,
    command: Vec<String>,
    reference: Option<String>,
) -> Result<String, &'static str> {
    if cancelled() || owner.revalidate_canonical_binding().is_err() {
        return Err("queue unavailable");
    }
    if !admit_command(owner.canonical_path(), &command) {
        return Err("command refused");
    }
    let reference = reference.unwrap_or_else(|| {
        format!(
            "owner-think-{}-{}",
            now_ms(),
            OWNER_REQUEST_SERIAL.fetch_add(1, Ordering::Relaxed)
        )
    });
    let request = BusTaskRequest::decode(
        solstone_core_system::request::WireTaskRequest {
            cmd: Some(command),
            reference: Some(reference.clone()),
            ..Default::default()
        },
        reference.clone(),
    )
    .map_err(|_| "command refused")?;
    if cancelled()
        || matches!(
            queue.submit(ExecutionRequest::Bus(request)),
            solstone_core_system::queue::SubmitOutcome::Rejected
        )
    {
        return Err("queue unavailable");
    }
    Ok(reference)
}

pub(super) fn source_sync_command(source: &str) -> Option<Vec<String>> {
    // Body sources retain the migration/approval prerequisite. This is the
    // existing source whitelist and fixed argv, shared by recurrence and run.
    (source == "plaud").then(|| {
        solstone_core_system::partition::canonical_journal_command([
            "importer", "--sync", source, "--save",
        ])
    })
}
pub(super) fn source_sync_reference(source: &str, request_id: &str) -> Option<String> {
    source_sync_command(source)?;
    (!request_id.is_empty()
        && request_id.len() <= 64
        && request_id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')))
    .then(|| format!("owner-source-{source}-request-{request_id}"))
}
pub(super) fn submit_owner_source_sync(
    root: &JournalRoot,
    source: &str,
    request_id: &str,
) -> Result<(String, bool), &'static str> {
    let command = source_sync_command(source).ok_or("command refused")?;
    let reference = source_sync_reference(source, request_id).ok_or("command refused")?;
    let (owner, queue, cancelled) = owner_queue(root)?;
    // Only the existing serial owner worker calls this producer. Retain the
    // captured owner through lookup and admission; never switch to a successor.
    // Check live ownership before history so completion between the two reads
    // cannot turn an immediately repeated request into a new execution.
    let known = queue.contains_reference(&reference)
        || queue
            .history()
            .iter()
            .any(|row| row.reference == reference && row.command == command);
    if cancelled() || owner.revalidate_canonical_binding().is_err() {
        return Err("queue unavailable");
    }
    if known {
        return Ok((reference, true));
    }
    submit_bound_owner_command(&owner, &queue, &cancelled, command, Some(reference))
        .map(|reference| (reference, false))
}
pub(super) fn owner_source_sync_status(
    root: &JournalRoot,
    source: &str,
    request_id: &str,
) -> Result<Option<Value>, &'static str> {
    let command = source_sync_command(source).ok_or("command refused")?;
    let reference = source_sync_reference(source, request_id).ok_or("command refused")?;
    let (owner, queue, cancelled) = owner_queue(root)?;
    let snapshot = queue.collect_status_snapshot(Instant::now());
    let state = if snapshot.held.iter().any(|row| {
        (row.reference == reference || row.references.iter().any(|r| r == &reference))
            && row.command == command
    }) {
        Some(
            json!({"source":source,"request_id":request_id,"reference":reference,"state":"held","terminal":false}),
        )
    } else if snapshot
        .tasks
        .iter()
        .any(|row| row.reference == reference && row.command == command)
    {
        Some(
            json!({"source":source,"request_id":request_id,"reference":reference,"state":"running","terminal":false}),
        )
    } else if let Some(row) = snapshot
        .recent_tasks
        .iter()
        .find(|row| row.reference == reference && row.command == command)
    {
        Some(
            json!({"source":source,"request_id":request_id,"reference":reference,"state":"finished","terminal":true,"exit_status":row.exit_status}),
        )
    } else if queue.contains_reference(&reference) {
        Some(
            json!({"source":source,"request_id":request_id,"reference":reference,"state":"accepted","terminal":false}),
        )
    } else {
        None
    };
    if cancelled() || owner.revalidate_canonical_binding().is_err() {
        return Err("queue unavailable");
    }
    Ok(state)
}

pub(super) const UNCOMPLETED_HOLD_EXIT: i32 = 4;

struct InstalledWorkers {
    generation: u64,
    root: Arc<JournalRoot>,
    discovery: Arc<Mutex<Option<WorkDiscovery>>>,
    discovery_start: DiscoveryStarter,
    queue: Weak<TaskQueue>,
    queue_pause: Mutex<Option<CallableQueuePause>>,
    journal: PathBuf,
    sense_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    schedule_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    restart: Mutex<Option<ForegroundRestart>>,
}

fn installed_workers() -> &'static Mutex<Option<Arc<InstalledWorkers>>> {
    static INSTALLED: Mutex<Option<Arc<InstalledWorkers>>> = Mutex::new(None);
    &INSTALLED
}

fn same_bound_journal(bound: &Path, requested: &Path) -> bool {
    match (bound.canonicalize(), requested.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => bound == requested,
    }
}

fn current_installed(journal: &Path) -> Result<Arc<InstalledWorkers>, String> {
    let installed = installed_workers()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .as_ref()
        .cloned()
        .ok_or_else(|| "foreground workers are not installed".to_owned())?;
    if !same_bound_journal(&installed.journal, journal) {
        return Err("foreground host is bound to a different journal".into());
    }
    Ok(installed)
}

fn relinquish_installed_workers(
    installed: &InstalledWorkers,
    journal: &Path,
) -> Result<(), String> {
    if !same_bound_journal(&installed.journal, journal) {
        return Err("foreground host is bound to a different journal".into());
    }
    // Close every callable ingress/reservation and invalidate old queued
    // references before waiting for any producer or native frame.
    let mut pause = installed
        .queue_pause
        .lock()
        .map_err(|_| "queue pause poisoned")?;
    if let Some(queue) = installed.queue.upgrade() {
        *pause = Some(queue.pause_callable_work()?);
    }
    if let Some(discovery) = installed.discovery.lock().unwrap().as_ref() {
        discovery.stop();
    }
    for slot in [&installed.sense_handle, &installed.schedule_handle] {
        if let Some(handle) = slot.lock().unwrap().as_ref() {
            handle.thread().unpark();
        }
    }
    for slot in [&installed.sense_handle, &installed.schedule_handle] {
        let handle = slot.lock().unwrap().take();
        if let Some(handle) = handle {
            handle
                .join()
                .map_err(|_| "foreground worker failed to join".to_owned())?;
        }
    }
    let discovery = installed.discovery.lock().unwrap().take();
    if let Some(mut discovery) = discovery {
        discovery.shutdown_checked()?;
    }
    if let Some(pause) = pause.as_ref() {
        pause.drain()?;
    }
    Ok(())
}

fn resume_installed_workers(installed: &InstalledWorkers, journal: &Path) -> Result<(), String> {
    if !same_bound_journal(&installed.journal, journal) {
        return Err("foreground host is bound to a different journal".into());
    }
    if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(journal) {
        return Ok(());
    }
    // Keep recreation and publication inside the same transition as pause.
    // Deliberate Stop signals before joining this transition in shutdown.
    let mut paused = installed
        .queue_pause
        .lock()
        .map_err(|_| "queue pause poisoned")?;
    let _resume_use = solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(
        Arc::clone(&installed.root),
    )
    .map_err(|_| {
        solstone_core_journal_io::whole_journal_restore::WHOLE_JOURNAL_RESTORE_NOT_READY.to_owned()
    })?;
    if !(installed.discovery_start)()? {
        return Ok(());
    }
    // resume validates and drains a closed current token. If a producer failed
    // to restart after reopening, the same token's resume is idempotent.
    if let Some(pause) = paused.as_ref() {
        pause.resume()?;
    }
    let restart = installed
        .restart
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    if let Some(restart) = restart {
        restart()?;
    } else if let Some(discovery) = installed.discovery.lock().unwrap().as_ref() {
        discovery.request();
    }
    // A failed restart keeps retry custody even if the queue is already open.
    paused.take();
    Ok(())
}

struct WorkerParts {
    journal: PathBuf,
    discovery: Arc<Mutex<Option<WorkDiscovery>>>,
    sense_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    schedule_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    executor: Arc<HostSenseExecutor>,
    cancelled: Checkpoint,
    engine: Arc<Mutex<ScheduleEngine>>,
    queue: Arc<TaskQueue>,
    flush: Arc<Mutex<FlushState>>,
    running: RunningUses,
    failed: Arc<AtomicBool>,
}

#[cfg(all(test, feature = "full-tests"))]
type ScheduleSpawnFault = Option<fn() -> Result<(), String>>;
#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static BEFORE_SCHEDULE_SPAWN: std::cell::Cell<ScheduleSpawnFault> = const { std::cell::Cell::new(None) };
}

#[allow(clippy::too_many_lines)]
fn spawn_foreground_workers(parts: &WorkerParts) -> Result<(), String> {
    if (parts.cancelled)() {
        return Err("thinking cancelled".into());
    }
    if let Some(discovery) = parts.discovery.lock().unwrap().as_ref() {
        discovery.request();
    }
    if parts.sense_handle.lock().unwrap().is_none() {
        let journal = parts.journal.clone();
        let executor = Arc::clone(&parts.executor);
        let cancelled = Arc::clone(&parts.cancelled);
        let sense = std::thread::Builder::new()
            .name("journal-sense".into())
            .spawn(move || {
                while !cancelled() {
                    let restore_use = match solstone_core_journal_io::whole_journal_restore::begin_target_use(
                        &journal,
                    ) {
                        Ok(guard) => guard,
                        Err(_) => break,
                    };
                    if let Err(error) = ForegroundProcessingHost::sense_pass(&journal, executor.clone())
                    {
                        log::warn!("foreground Sense: {error}");
                    }
                    drop(restore_use);
                    if cancelled()
                        || solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
                            &journal,
                        )
                    {
                        break;
                    }
                    std::thread::park_timeout(Duration::from_secs(2));
                }
            })
            .map_err(|e| e.to_string())?;
        *parts.sense_handle.lock().unwrap() = Some(sense);
    }
    if parts.schedule_handle.lock().unwrap().is_none() {
        #[cfg(all(test, feature = "full-tests"))]
        BEFORE_SCHEDULE_SPAWN.with(|hook| hook.take().map_or(Ok(()), |run| run()))?;
        let engine = Arc::clone(&parts.engine);
        let queue = Arc::clone(&parts.queue);
        let journal = parts.journal.clone();
        let cancelled = Arc::clone(&parts.cancelled);
        let flush = Arc::clone(&parts.flush);
        let running = parts.running.clone();
        let failed = Arc::clone(&parts.failed);
        let schedule = std::thread::Builder::new()
            .name("journal-schedule".into())
            .spawn(move || {
                let started = Instant::now();
                let mut last_settle_scan = Instant::now();
                let mut last_index_check = Instant::now() - Duration::from_secs(30);
                let mut last_status = Instant::now() - STATUS_INTERVAL;
                while !cancelled() {
                    let restore_use = match solstone_core_journal_io::whole_journal_restore::begin_target_use(
                        &journal,
                    ) {
                        Ok(guard) => guard,
                        Err(_) => break,
                    };
                    let tick = Instant::now();
                    if last_status.elapsed() >= STATUS_INTERVAL
                        && !failed.load(Ordering::Acquire)
                        && !queue.callable_workers_failed()
                    {
                        last_status = tick;
                        publish_status(&journal, &queue, &engine, &running, started);
                    }
                    queue.resume_processing();
                    let today = Timestamp::now()
                        .to_zoned_datetime(solstone_core_journal_config::owner_zone(&journal))
                        .strftime("%Y%m%d")
                        .to_string();
                    if let Ok(mut flush) = flush.lock()
                        && !cancelled()
                    {
                        let force = day_still_closing(&journal, &queue, SystemTime::now());
                        check_segment_flush(&journal, &queue, &mut flush, force.as_deref(), tick);
                    }
                    if !cancelled() {
                        check_activity_settle(
                            &journal,
                            &queue,
                            &mut last_settle_scan,
                            tick,
                            now_ms(),
                            &today,
                        );
                    }
                    if last_index_check.elapsed() >= Duration::from_secs(30) {
                        last_index_check = tick;
                        if let Err(error) =
                            solstone_core_indexer_store::todo::queue_upgrade_if_needed(&journal)
                        {
                            log::warn!("foreground search index upgrade check: {error}");
                        }
                        match solstone_core_indexer_store::todo::has_due(&journal, now_ms() as u64) {
                            Ok(true) if !queue.contains_reference("index-todo") => {
                                let _ = queue.submit(ExecutionRequest::Bus(BusTaskRequest {
                                    cmd: TaskArgv::from_wire(vec![
                                        "journal".into(),
                                        "indexer".into(),
                                        "drain".into(),
                                    ])
                                    .expect("fixed command"),
                                    reference: "index-todo".into(),
                                    day: None,
                                    scheduler_name: None,
                                    queue_if_active_cmd_differs: false,
                                    priority: None,
                                    daily_catchup_provenance: None,
                                }));
                            }
                            Ok(_) => {}
                            Err(error) => log::warn!("foreground search work list: {error}"),
                        }
                    }
                    if let Ok(mut engine) = engine.lock() {
                        if cancelled() {
                            break;
                        }
                        let now = ScheduleNow::in_zone(
                            Timestamp::now(),
                            solstone_core_journal_config::owner_zone(&journal),
                        );
                        if let Err(error) = engine.check(
                            now,
                            &HostScheduleSink {
                                queue: queue.clone(),
                            },
                        ) {
                            log::warn!("foreground schedule: {error}");
                        }
                    }
                    drop(restore_use);
                    if cancelled()
                        || solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
                            &journal,
                        )
                    {
                        break;
                    }
                    std::thread::park_timeout(Duration::from_secs(1));
                }
            })
            .map_err(|e| e.to_string())?;
        *parts.schedule_handle.lock().unwrap() = Some(schedule);
    }
    Ok(())
}

#[path = "scheduled_commands.rs"]
mod scheduled_commands;

#[path = "import_commands.rs"]
mod import_commands;
pub use import_commands::{
    FolderCopyError, FolderCopyResult, ImportContext, ImportKeepalive, ImportPreparation,
    ImportRequest, ImportSeamFactory, PreparedImport,
};
type ImportFactorySlot = Arc<Mutex<Option<Arc<ImportSeamFactory>>>>;

const MAINTENANCE_ROUTINE_IDS: &[&str] = &[
    "speakers:discover-voices",
    "speakers:candidate-pair-suggestions",
    "speakers:name-variants",
    "speakers:consolidate-pool",
    "speakers:backfill-pool",
    "speakers:backfill-labels",
    "backup:run",
    "backup:verify",
    "backup:prune",
    "backup:offload",
    "health:mark-raw",
    "health:prune-logs",
    "trash:erase",
    "retention:owner-voice-originals",
];

struct NoProcesses;
impl ProcessStateProbe for NoProcesses {
    fn state(&self, _: u32) -> ProcessState {
        panic!("a callable queue must not launch a child process")
    }
}

pub struct ProductionGenerateExecutor {
    observation: Option<solstone_core_brain_owner::BrainObservationSink>,
    root: Arc<JournalRoot>,
    cancelled: Checkpoint,
    priority: WorkPriority,
}
impl GenerateExecutor for ProductionGenerateExecutor {
    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        self.execute_talent_request(request, None)
    }

    fn execute_with_mobile_local_timeout(
        &self,
        request: &GenerateRequest,
        timeout: Duration,
    ) -> Result<GenerateResponse, ClientError> {
        self.execute_talent_request(request, Some(timeout))
    }
}

impl ProductionGenerateExecutor {
    fn execute_talent_request(
        &self,
        request: &GenerateRequest,
        mobile_local_timeout: Option<Duration>,
    ) -> Result<GenerateResponse, ClientError> {
        let cancellation = solstone_core_generate::Cancellation::from_fn(self.cancelled.as_ref());
        let runtime = solstone_core_generate_wire::EndpointRuntime::default()
            .with_brain_observation(self.observation.clone());
        solstone_core_generate_wire::respond_with_mobile_local_timeout(
            request,
            &runtime,
            self.root.canonical_path(),
            crate::local_provider::authority,
            &solstone_core_generate_wire::GenerateCallContext {
                priority: self.priority,
                cancellation: &cancellation,
            },
            mobile_local_timeout,
        )
        .map_err(ClientError::Decode)
    }
}

#[derive(Clone)]
struct HostGenerator {
    payload: PathBuf,
    observation: Option<solstone_core_brain_owner::BrainObservationSink>,
    root: Arc<JournalRoot>,
    injected: Option<Arc<dyn GenerateExecutor + Send + Sync>>,
}
impl HostGenerator {
    fn executor(
        &self,
        cancelled: Checkpoint,
        priority: WorkPriority,
    ) -> Arc<dyn GenerateExecutor + Send + Sync> {
        self.injected.clone().unwrap_or_else(|| {
            Arc::new(ProductionGenerateExecutor {
                root: Arc::clone(&self.root),
                observation: self.observation.clone(),
                cancelled,
                priority,
            })
        })
    }
}

struct HostWireClient<'a> {
    generator: &'a HostGenerator,
    checkpoint: &'a (dyn Fn() -> bool + Send + Sync),
    priority: WorkPriority,
}
impl WireClient for HostWireClient<'_> {
    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        if (self.checkpoint)() || !media_work_permitted(self.generator, self.priority) {
            return Ok(GenerateResponse::Cancelled);
        }
        if let Some(executor) = self.generator.injected.as_ref() {
            return executor.execute(request);
        }
        let cancellation = solstone_core_generate::Cancellation::from_fn(self.checkpoint);
        solstone_core_generate_wire::respond_with_context(
            request,
            &solstone_core_generate_wire::EndpointRuntime::default()
                .with_brain_observation(self.generator.observation.clone()),
            self.generator.root.canonical_path(),
            crate::local_provider::authority,
            &solstone_core_generate_wire::GenerateCallContext {
                priority: self.priority,
                cancellation: &cancellation,
            },
        )
        .map_err(ClientError::Decode)
    }
}

impl solstone_core_import_sources::image::WireClient for HostWireClient<'_> {
    fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
        use solstone_core_system::work_policy::{ThinkingLane, WorkPolicy};
        // This input records an explicit thinking-off observation. No request
        // goes to the generator when no engine is configured.
        if !(self.checkpoint)()
            && WorkPolicy::read(self.generator.root.canonical_path())
                .is_ok_and(|p| p.lane == ThinkingLane::Unavailable)
        {
            return Ok(GenerateResponse::Refused(
                solstone_core_generate_wire::refusal_for(
                    &solstone_core_generate_wire::LaneOutcome::NoEngine,
                    "",
                    request.id.clone(),
                ),
            ));
        }
        WireClient::execute(self, request)
    }
}

fn media_work_permitted(generator: &HostGenerator, priority: WorkPriority) -> bool {
    solstone_core_system::work_policy::WorkPolicy::read(generator.root.canonical_path())
        .is_ok_and(|policy| policy.permits(priority.band))
}

#[cfg(test)]
struct NoDetector;
#[cfg(test)]
impl solstone_core_depict::Detector for NoDetector {
    fn detect(&self, _: &[u8]) -> Result<Option<Value>, String> {
        Ok(None)
    }
}

#[cfg(all(test, feature = "full-tests"))]
struct FixedDetector(Value);
#[cfg(all(test, feature = "full-tests"))]
impl solstone_core_depict::Detector for FixedDetector {
    fn detect(&self, _: &[u8]) -> Result<Option<Value>, String> {
        Ok(Some(self.0.clone()))
    }
}

fn stamp_missing_id(request_id: Option<&str>, response: &mut GenerateResponse) {
    let Some(request_id) = request_id else {
        return;
    };
    match response {
        GenerateResponse::Generated(generated) if generated.id.is_none() => {
            generated.id = Some(request_id.to_owned());
        }
        GenerateResponse::Refused(refused) if refused.id.is_none() => {
            refused.id = Some(request_id.to_owned());
        }
        _ => {}
    }
}

struct InProcessDescribeSession<'a> {
    generator: &'a HostGenerator,
    checkpoint: &'a (dyn Fn() -> bool + Send + Sync),
    priority: WorkPriority,
    cap: usize,
    closed: AtomicBool,
    queue: Mutex<VecDeque<GenerateRequest>>,
}

impl DescribeSession for InProcessDescribeSession<'_> {
    fn submit(&self, request: GenerateRequest) -> Result<(), SessionSubmitError> {
        let mut queue = self
            .queue
            .lock()
            .map_err(|_| SessionSubmitError::WriterUnavailable)?;
        if self.closed.load(Ordering::Acquire) {
            return Err(SessionSubmitError::Closed);
        }
        if queue.len() >= self.cap {
            return Err(SessionSubmitError::WriterUnavailable);
        }
        queue.push_back(request);
        Ok(())
    }

    fn recv(&self) -> Result<SessionCompletion, SessionReceiveError> {
        let request = {
            let mut queue = self
                .queue
                .lock()
                .map_err(|_| SessionReceiveError::Disconnected)?;
            queue.pop_front()
        };
        let Some(request) = request else {
            return Err(if self.closed.load(Ordering::Acquire) {
                SessionReceiveError::Disconnected
            } else {
                SessionReceiveError::TimedOut
            });
        };
        if self.closed.load(Ordering::Acquire)
            || (self.checkpoint)()
            || !media_work_permitted(self.generator, self.priority)
        {
            return Ok(SessionCompletion::Response(GenerateResponse::Cancelled));
        }
        let executed = if let Some(executor) = self.generator.injected.as_ref() {
            executor.execute(&request)
        } else {
            let cancellation = solstone_core_generate::Cancellation::from_fn(self.checkpoint);
            solstone_core_generate_wire::respond_with_context(
                &request,
                &solstone_core_generate_wire::EndpointRuntime::default()
                    .with_brain_observation(self.generator.observation.clone()),
                self.generator.root.canonical_path(),
                crate::local_provider::authority,
                &solstone_core_generate_wire::GenerateCallContext {
                    priority: self.priority,
                    cancellation: &cancellation,
                },
            )
            .map_err(ClientError::Decode)
        };
        match executed {
            Ok(GenerateResponse::Cancelled) => {
                Ok(SessionCompletion::Response(GenerateResponse::Cancelled))
            }
            Ok(mut response) => {
                stamp_missing_id(request.id.as_deref(), &mut response);
                Ok(SessionCompletion::Response(response))
            }
            Err(error) => Ok(SessionCompletion::Failure(SessionFailure {
                id: request.id.unwrap_or_default(),
                reason: SessionFailureReason::Desynchronized(error.to_string()),
                retryable: false,
                blocking: true,
            })),
        }
    }

    fn close(&self) -> Result<(), SessionCloseError> {
        if self.closed.swap(true, Ordering::AcqRel) {
            return Err(SessionCloseError::AlreadyClosed);
        }
        if let Ok(mut queue) = self.queue.lock() {
            queue.clear();
        }
        Ok(())
    }
}

struct InProcessDescribeFactory<'a> {
    generator: &'a HostGenerator,
    checkpoint: &'a (dyn Fn() -> bool + Send + Sync),
    priority: WorkPriority,
}

impl DescribeSessionFactory for InProcessDescribeFactory<'_> {
    fn spawn(
        &self,
        max_in_flight: usize,
        _explicit_journal: Option<&Path>,
    ) -> Result<Box<dyn DescribeSession + '_>, solstone_core_generate::SessionLaunchError> {
        Ok(Box::new(InProcessDescribeSession {
            generator: self.generator,
            checkpoint: self.checkpoint,
            priority: self.priority,
            cap: max_in_flight.saturating_mul(2).max(1),
            closed: AtomicBool::new(false),
            queue: Mutex::new(VecDeque::new()),
        }))
    }
}

fn map_depict(
    result: Result<solstone_core_depict::RunOutcome, solstone_core_depict::DepictError>,
) -> SenseJobResult {
    match result {
        Ok(solstone_core_depict::RunOutcome::Written) => SenseJobResult::Finished(0),
        Ok(_) => SenseJobResult::Hold,
        Err(solstone_core_depict::DepictError::Cancelled) => SenseJobResult::Hold,
        Err(_) => SenseJobResult::Finished(1),
    }
}

fn depict_job(
    journal: &Path,
    payload: &Path,
    input: &Path,
    wire: &HostWireClient<'_>,
    checkpoint: &dyn Fn() -> bool,
    attempt: Option<&solstone_core_system::work_retry::Attempt>,
) -> SenseJobResult {
    #[cfg(all(test, feature = "full-tests"))]
    if let Some(value) = TEST_DEPICT_DETECTION
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone()
    {
        return map_depict(solstone_core_depict::run_with_clients_and_checkpoint(
            input,
            false,
            wire,
            &FixedDetector(value),
            checkpoint,
            attempt,
        ));
    }
    let detector = crate::rfdetr::RfdetrDetector::from_payload(journal, payload);
    map_depict(solstone_core_depict::run_with_clients_and_checkpoint(
        input, false, wire, &detector, checkpoint, attempt,
    ))
}

struct HostIndexBoundary {
    cancelled: Checkpoint,
}
impl IndexBoundary for HostIndexBoundary {
    fn drain_pending(
        &self,
        journal: &Path,
        force: bool,
        budget: Duration,
        checkpoint: &dyn Fn() -> Result<(), String>,
    ) -> Result<(), String> {
        let report = solstone_core_indexer_store::todo::drain_with_checkpoint(
            journal,
            solstone_core_indexer_store::todo::DrainOptions { force, budget },
            checkpoint,
        )
        .map_err(|error| error.to_string())?;
        if report.timed_out || report.failed != 0 {
            Err("search updates are still pending".into())
        } else {
            Ok(())
        }
    }
    fn enqueue_path(&self, journal: &Path, path: &Path) -> Result<(), String> {
        if (self.cancelled)() {
            return Err("thinking cancelled".into());
        }
        solstone_core_indexer_store::todo::enqueue_path(journal, path).map_err(|e| e.to_string())
    }
}

/// The talents the cortex boundary is running now, for the status Health reads.
#[derive(Clone, Default)]
struct RunningUses(Arc<Mutex<BTreeMap<String, RunningUse>>>);
struct RunningUse {
    name: String,
    provider: Value,
    started: Instant,
}
struct RunningUseGuard {
    uses: RunningUses,
    use_id: String,
}
impl RunningUses {
    fn begin(&self, use_id: &str, request: &CortexRequest) -> RunningUseGuard {
        let provider = request
            .config
            .get("provider")
            .cloned()
            .unwrap_or_else(|| Value::String("unknown".into()));
        if let Ok(mut running) = self.0.lock() {
            running.insert(
                use_id.to_owned(),
                RunningUse {
                    name: request.name.clone(),
                    provider,
                    started: Instant::now(),
                },
            );
        }
        RunningUseGuard {
            uses: self.clone(),
            use_id: use_id.to_owned(),
        }
    }
    /// The cortex status fields. Talents run in-process here, so there is no
    /// separate cortex queue.
    fn status(&self) -> Option<Map<String, Value>> {
        let running = self.0.lock().ok()?;
        let uses = running
            .iter()
            .map(|(use_id, running)| {
                json!({
                    "use_id": use_id,
                    "name": running.name,
                    "provider": running.provider,
                    "elapsed_seconds": running.started.elapsed().as_secs(),
                })
            })
            .collect::<Vec<_>>();
        Some(Map::from_iter([
            ("running_uses".into(), json!(running.len())),
            ("uses".into(), Value::Array(uses)),
            ("queue_depth".into(), json!(0)),
        ]))
    }
}
impl Drop for RunningUseGuard {
    fn drop(&mut self) {
        if let Ok(mut running) = self.uses.0.lock() {
            running.remove(&self.use_id);
        }
    }
}

const STATUS_INTERVAL: Duration = Duration::from_secs(5);

/// Publish what this runtime holds, in the shape Health reads from the desktop
/// supervisor and cortex. On a phone the runtime is the journal's one service:
/// it runs the task queue, the schedules and every talent in-process, so it is
/// the only service row. Called while the runtime runs, never after it stops
/// or fails, so Health's own staleness rule clears the panels then.
fn publish_status(
    journal: &Path,
    queue: &TaskQueue,
    engine: &Mutex<ScheduleEngine>,
    running: &RunningUses,
    started: Instant,
) {
    let Ok(schedules) = engine.lock().map(|engine| {
        engine.collect_status(ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(journal),
        ))
    }) else {
        return;
    };
    let Some(cortex) = running.status() else {
        return;
    };
    let supervisor = project_supervisor_status(SupervisorStatusWireInput {
        services: vec![ServiceCandidate::SupervisorSelf {
            reference: "journal".into(),
            pid: std::process::id(),
            uptime_seconds: started.elapsed().as_secs(),
        }],
        crashed: Vec::new(),
        queue: queue.collect_status_snapshot(Instant::now()),
        stale_heartbeats: Vec::new(),
        schedules,
        callosum_clients: 0,
        sense_pending_queue_depth: None,
        sense_pending_age_ms: None,
        sense_pending_received: false,
    });
    for (tract, fields) in [("supervisor", supervisor), ("cortex", cortex)] {
        let envelope = solstone_core_callosum::CallosumEnvelope {
            tract: tract.into(),
            event: "status".into(),
            ts: Some(now_ms()),
            extra: fields,
        };
        if let Ok(mut line) = serde_json::to_string(&envelope) {
            line.push('\n');
            let _ = solstone_core_callosum::CallosumOneShotSender::new(
                journal.join("health/callosum.sock"),
                Duration::from_secs(1),
            )
            .send_line(&line);
        }
    }
}

struct HostCortexBoundary {
    journal: PathBuf,
    talent_root: PathBuf,
    apps_root: PathBuf,
    templates_dir: PathBuf,
    generator: Arc<dyn GenerateExecutor + Send + Sync>,
    client: CortexRequestClient,
    cancelled: Checkpoint,
    owner: Arc<CallableCortex>,
    running: RunningUses,
}
impl CortexBoundary for HostCortexBoundary {
    fn dispatch(
        &self,
        runtime: &tokio::runtime::Runtime,
        request: &CortexRequest,
    ) -> Result<String, DispatchFailure> {
        self.dispatch_prepared(runtime, request, None, &mut |_| Ok(()))
    }
    fn dispatch_prepared(
        &self,
        _: &tokio::runtime::Runtime,
        request: &CortexRequest,
        reserved: Option<&str>,
        prepare: &mut (dyn FnMut(&str) -> std::io::Result<()> + Send),
    ) -> Result<String, DispatchFailure> {
        if (self.cancelled)() {
            return Err(DispatchFailure::Unavailable);
        }
        let now_ms = now_ms();
        let use_id = match reserved {
            Some(id) => id.to_owned(),
            None => {
                solstone_core_journal_io::cortex_use::allocate_cortex_use_id(&self.journal, now_ms)
                    .map_err(|_| DispatchFailure::Unavailable)?
                    .to_string()
            }
        };
        prepare(&use_id).map_err(|_| DispatchFailure::Unavailable)?;
        if (self.cancelled)() {
            return Err(DispatchFailure::Unavailable);
        }
        let mut extra = Map::new();
        extra.insert("prompt".into(), Value::String(request.prompt.clone()));
        extra.extend(request.config.clone());
        extra.insert("name".into(), Value::String(request.name.clone()));
        extra.insert("use_id".into(), Value::String(use_id.clone()));
        let _running = self.running.begin(&use_id, request);
        let outcome = self
            .owner
            .execute(
                CallableRoots {
                    talent_root: &self.talent_root,
                    apps_root: &self.apps_root,
                    templates_dir: &self.templates_dir,
                },
                extra,
                self.generator.as_ref(),
                now_ms,
                self.cancelled.as_ref(),
            )
            .map_err(|_| DispatchFailure::Unavailable)?;
        if !outcome.completed || (self.cancelled)() {
            return Err(DispatchFailure::Unavailable);
        }
        Ok(use_id)
    }
    fn wait(
        &self,
        _: &tokio::runtime::Runtime,
        ids: &[String],
        _: Option<Duration>,
    ) -> Result<WaitForUsesReport, String> {
        if (self.cancelled)() {
            return Err("thinking cancelled".into());
        }
        self.client
            .wait_for_uses_from_disk(ids)
            .map_err(|e| format!("cortex wait failed: {e:?}"))
    }
}

struct HostScheduleSink {
    queue: Arc<TaskQueue>,
}
impl ScheduleSubmissionSink for HostScheduleSink {
    fn has_active_schedule(&self, name: &str) -> bool {
        self.queue.has_active_schedule(name)
    }

    fn submit(&self, request: ScheduledRequest) -> bool {
        if solstone_core_maintenance::schedule_sync::is_retired_audio_sync_command(
            request.cmd.as_wire(),
        ) {
            return false;
        }
        !matches!(
            self.queue.submit(ExecutionRequest::Scheduled(request)),
            solstone_core_system::queue::SubmitOutcome::Rejected
        )
    }
}
struct HostQueueSink {
    root: Arc<JournalRoot>,
    daily_observation: Option<Arc<crate::daily_queue_observation::DailyQueueTap>>,
    queue: Arc<OnceLock<Weak<TaskQueue>>>,
    schedule_engine: Arc<Mutex<ScheduleEngine>>,
    flush: Arc<Mutex<FlushState>>,
    cancelled: Checkpoint,
}
impl TaskQueueEventSink for HostQueueSink {
    fn emit(&self, event: TaskQueueEvent) {
        crate::execution::offload_receiving::record_completion(&self.root, &event);
        if (self.cancelled)() {
            return;
        }
        if let Some(tap) = &self.daily_observation {
            tap.record(&event);
        }
        if let TaskQueueEvent::Stopped {
            reference,
            exit_code,
            command,
            ..
        } = event
        {
            if exit_code == 0
                && let Some(args) = admit_argv(&command)
                && !args
                    .iter()
                    .any(|arg| matches!(arg.as_str(), "--flush" | "--settle"))
            {
                let value = |flag: &str| {
                    args.windows(2)
                        .find(|pair| pair[0] == flag)
                        .map(|pair| pair[1].clone())
                };
                if let (Some(day), Some(segment)) = (value("--day"), value("--segment"))
                    && let Ok(mut flush) = self.flush.lock()
                    && !(self.cancelled)()
                {
                    let stream = value("--stream");
                    if flush
                        .pending
                        .get(&stream)
                        .is_none_or(|pending| (&day, &segment) >= (&pending.day, &pending.segment))
                    {
                        flush.pending.insert(
                            stream,
                            PendingFlush {
                                last_segment_ts: Instant::now(),
                                day,
                                segment,
                            },
                        );
                    }
                }
            }
            if (self.cancelled)() {
                return;
            }
            let Some(queue) = self.queue.get().and_then(Weak::upgrade) else {
                log::warn!("foreground schedule stopped before its queue was installed");
                return;
            };
            let Some(name) = queue
                .history()
                .into_iter()
                .rev()
                .find(|record| record.reference == reference)
                .and_then(|record| record.scheduler_name)
            else {
                return;
            };
            if let Ok(engine) = self.schedule_engine.lock() {
                let checkpoint = || {
                    if (self.cancelled)() {
                        Err("cancelled".to_owned())
                    } else {
                        Ok(())
                    }
                };
                if checkpoint().is_err() {
                    return;
                }
                let ended_at = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0., |d| d.as_secs_f64());
                let status = if exit_code == 0 {
                    "success"
                } else if exit_code == UNCOMPLETED_HOLD_EXIT {
                    "uncompleted-hold"
                } else {
                    "failed"
                };
                let _ = engine.record_completion_checked(
                    &name,
                    ended_at,
                    status,
                    &reference,
                    &checkpoint,
                );
            }
        }
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}
fn strip_launcher(args: &[String]) -> Vec<String> {
    let mut args = args.to_vec();
    while args
        .first()
        .is_some_and(|arg| arg == "solstone" || arg == "journal")
    {
        args.remove(0);
    }
    args
}

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|pair| pair[0] == flag)
        .map(|pair| pair[1].as_str())
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|arg| arg == flag)
}

fn think_admitted(args: &[String]) -> bool {
    if has_flag(args, "--from-scratch") {
        return flag_value(args, "--day").is_some()
            && flag_value(args, "--work-intent").is_some_and(|id| !id.is_empty())
            && !has_flag(args, "--weekly")
            && !has_flag(args, "--daily-only");
    }
    // The shared hosted parser validates options and mode combinations. Keep
    // rebuild intent admission above, but do not exclude portable repair modes.
    !has_flag(args, "--work-intent")
}

fn exact_command(args: &[String]) -> bool {
    match args {
        [command]
            if matches!(
                command.as_str(),
                "heartbeat" | "facet-candidates" | "journal-stats"
            ) =>
        {
            true
        }
        [command, verb] if command == "brain" && verb == "refresh" => true,
        [command, flag]
            if command == "indexer"
                && ["--rebuild-edges", "--rescan", "drain"].contains(&flag.as_str()) =>
        {
            true
        }
        [command, verb, id]
            if command == "maintenance"
                && verb == "run"
                && MAINTENANCE_ROUTINE_IDS.contains(&id.as_str()) =>
        {
            true
        }
        _ => false,
    }
}

fn admit_argv(args: &[String]) -> Option<Vec<String>> {
    let args = strip_launcher(args);
    let [command, rest @ ..] = args.as_slice() else {
        return None;
    };
    if command != "think" || !think_admitted(rest) {
        return None;
    }
    Some(rest.to_vec())
}

pub(super) fn admit_command(journal: &Path, raw: &[String]) -> bool {
    if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(journal) {
        return false;
    }
    let args = strip_launcher(raw);
    let [command, rest @ ..] = args.as_slice() else {
        return false;
    };
    if command == "importer" {
        return import_commands::admit(rest);
    }
    if command == "think" {
        if !think_admitted(rest) {
            return false;
        }
        if let Some(id) = flag_value(rest, "--retry-unit") {
            return matches!(
                solstone_core_system::work_retry::read(journal, id),
                Ok(Some(record)) if matches!(
                    record.unit,
                    solstone_core_system::work_retry::Unit::Raw { .. }
                        | solstone_core_system::work_retry::Unit::Segment { .. }
                        | solstone_core_system::work_retry::Unit::Activity { .. }
                        | solstone_core_system::work_retry::Unit::Daily { .. }
                )
            );
        }
        return true;
    }
    exact_command(&args)
}

#[cfg(feature = "audio")]
#[derive(Clone)]
struct AudioConfig {
    worker: Arc<crate::audio::AudioWorker>,
}

fn attachment_due(
    journal: &Path,
    item: &solstone_core_sense::registry::PendingRawAttachment,
    now: i64,
) -> bool {
    use solstone_core_sense::{config, registry};
    !registry::email_attachment_held(journal, &item.path)
        && (item.retry_after.is_none_or(|at| at <= now)
            || registry::attachment_wakes(
                item,
                || !config::no_thinking_engine(&config::read_config(journal)),
                || false, // No bounded reader for mail PDFs on this host.
            ))
}

struct HostSenseExecutor {
    owner_repair: bool,
    journal: PathBuf,
    payload: PathBuf,
    generator: HostGenerator,
    admitted_priority: Option<WorkPriority>,
    cancelled: Checkpoint,
    failed: Arc<AtomicBool>,
    #[cfg(feature = "audio")]
    audio_state: Arc<Mutex<Option<AudioConfig>>>,
}
impl SenseExecutor for HostSenseExecutor {
    fn admit_attachment(&self, item: &solstone_core_sense::registry::PendingRawAttachment) -> bool {
        self.owner_repair || attachment_due(&self.journal, item, Timestamp::now().as_second())
    }

    fn worker_scope(
        &self,
        handler: &str,
    ) -> Option<Box<dyn solstone_core_sense::dispatch::SenseWorkerScope>> {
        #[cfg(feature = "audio")]
        if handler == "transcribe" {
            return self
                .audio_state
                .lock()
                .unwrap()
                .as_ref()
                .and_then(|config| config.worker.worker_scope());
        }
        let _ = handler;
        None
    }

    fn cancelled(&self) -> bool {
        (self.cancelled)()
    }
    fn execute(
        &self,
        handler: &str,
        input: &Path,
        context: &solstone_core_sense::work::SegmentContext,
        attempt: Option<&solstone_core_system::work_retry::Attempt>,
        stop: &AtomicBool,
    ) -> SenseJobResult {
        let interrupted = || (self.cancelled)() || stop.load(Ordering::Acquire);
        // A library still or raw email attachment has its own identity and
        // commit-time fences. Its raw file is consumed once settled (unless kept).
        let library_photo =
            handler == "depict" && solstone_core_sense::registry::is_library_photo_raw(input);
        let email_attachment =
            handler == "depict" && solstone_core_sense::registry::is_email_attachment_raw(input);
        let accepted =
            if !library_photo && !email_attachment && matches!(handler, "depict" | "describe") {
                match crate::custody::AcceptedInput::capture(&self.journal, input, &interrupted) {
                    Ok(Some(accepted)) => Some(accepted),
                    _ => return SenseJobResult::Hold,
                }
            } else {
                None
            };
        let checkpoint = || {
            #[cfg(all(test, feature = "full-tests"))]
            if handler == "describe" {
                let n = DESCRIBE_POLLS.fetch_add(1, Ordering::SeqCst) + 1;
                if n == 2
                    && let Some(hook) = DESCRIBE_AFTER_ENTRY
                        .lock()
                        .unwrap_or_else(|poison| poison.into_inner())
                        .take()
                {
                    hook();
                }
                let fire = DESCRIBE_CANCEL_AT.load(Ordering::SeqCst);
                if fire != 0 && n >= fire {
                    return true;
                }
            }
            interrupted()
                || (library_photo
                    && solstone_core_sense::registry::library_photo_held(&self.journal, input))
                || (email_attachment
                    && solstone_core_sense::registry::email_attachment_held(&self.journal, input))
                || accepted
                    .as_ref()
                    .is_some_and(|accepted| !accepted.still_current(input))
        };
        if checkpoint() || !solstone_core_system::processing::processing_allowed(&self.journal) {
            return SenseJobResult::Hold;
        }
        let mut priority = self.admitted_priority.unwrap_or_else(|| {
            solstone_core_system::priority::classify(
                &[
                    "journal".into(),
                    "think".into(),
                    "--day".into(),
                    context.key.day.clone(),
                    "--segment".into(),
                    context.key.segment.clone(),
                ],
                Timestamp::now()
                    .to_zoned_datetime(solstone_core_journal_config::owner_zone(&self.journal))
                    .date(),
            )
        });
        if self.admitted_priority.is_none()
            && let Some(attempt) = attempt
        {
            priority.band = if attempt.cause.starts_with("owner:") {
                WorkBand::Waiting
            } else {
                WorkBand::Completing
            };
        }
        if (library_photo
            && solstone_core_sense::registry::is_historical_library_photo(&self.journal, input))
            || (email_attachment
                && solstone_core_sense::registry::is_historical_email_attachment(
                    &self.journal,
                    input,
                ))
        {
            priority.band = WorkBand::Import;
        }
        if !library_photo
            && !email_attachment
            && matches!(handler, "depict" | "describe")
            && !solstone_core_system::work_policy::WorkPolicy::read(&self.journal)
                .is_ok_and(|policy| policy.permits(priority.band))
        {
            return SenseJobResult::Hold;
        }
        let result = match handler {
            "depict" if library_photo => {
                match solstone_core_photos_library::process_raw_photo_with(
                    &self.journal,
                    input,
                    &HostWireClient {
                        generator: &self.generator,
                        checkpoint: &checkpoint,
                        priority,
                    },
                    &solstone_core_import_sources::photo_faces::SystemPhotoFaceDetector,
                    &checkpoint,
                ) {
                    Ok(true) => SenseJobResult::Finished(0),
                    Ok(false) => SenseJobResult::Hold,
                    Err(_) => SenseJobResult::Finished(1),
                }
            }
            "depict" if email_attachment => {
                use solstone_core_describe::OcrWorkerFactory as _;
                use solstone_core_import::publish::{
                    NativePublicationOperations, PublicationOperations as _,
                };
                use solstone_core_import_sources::attachment::SenseAttachmentFailure;

                struct WireProbe<'a, W> {
                    inner: &'a W,
                    called: std::cell::Cell<bool>,
                }
                impl<W: solstone_core_import_sources::image::WireClient>
                    solstone_core_import_sources::image::WireClient for WireProbe<'_, W>
                {
                    fn execute(
                        &self,
                        req: &solstone_core_generate::GenerateRequest,
                    ) -> Result<
                        solstone_core_generate::GenerateResponse,
                        solstone_core_generate::ClientError,
                    > {
                        self.called.set(true);
                        self.inner.execute(req)
                    }
                }
                let payload = self.payload.clone();
                let host_wire = HostWireClient {
                    generator: &self.generator,
                    checkpoint: &checkpoint,
                    priority,
                };
                let wire = WireProbe {
                    inner: &host_wire,
                    called: std::cell::Cell::new(false),
                };
                let reader = |name: &str, mime: &str, bytes: &[u8]| {
                    wire.called.set(false);
                    if checkpoint() {
                        return Err(SenseAttachmentFailure::Unavailable);
                    }
                    let mut ocr = |png: &[u8]| {
                        let mut worker = crate::screen_ocr::ScreenOcrFactory::new(&payload)
                            .create()
                            .ok()
                            .flatten()
                            .ok_or(SenseAttachmentFailure::ReaderUnavailable {
                                pdf_worker_missing: false,
                            })?;
                        solstone_core_describe::read_still_ocr_text(worker.as_mut(), png)
                            .map_err(|_| SenseAttachmentFailure::Unavailable)
                    };
                    // Mail from other people needs a bounded PDF reader. Mobile PDFium
                    // runs in-process with no address-space, CPU or wall-time limit.
                    let res = solstone_core_import_sources::attachment::prepare_sense(
                        name,
                        mime,
                        bytes,
                        &|| {
                            Err(SenseAttachmentFailure::ReaderUnavailable {
                                pdf_worker_missing: true,
                            })
                        },
                        &wire,
                        &mut ocr,
                    );
                    if checkpoint() {
                        return Err(SenseAttachmentFailure::Unavailable);
                    }
                    if wire.called.get() && res == Err(SenseAttachmentFailure::Unavailable) {
                        let cfg = solstone_core_sense::config::read_config(&self.journal);
                        if solstone_core_sense::config::no_thinking_engine(&cfg) {
                            return Err(SenseAttachmentFailure::Blocked { thinking_off: true });
                        }
                    }
                    res
                };
                match solstone_core_import_sources::email_attachment::process_raw_email_attachment_with(
                    &self.journal,
                    input,
                    Timestamp::now().as_second(),
                    &reader,
                    &|root, transcript| {
                        NativePublicationOperations
                            .enqueue_path(root, transcript)
                            .map(|_| ())
                    },
                ) {
                    Ok(true) => SenseJobResult::Finished(0),
                    Ok(false) => SenseJobResult::Hold,
                    Err(_) => SenseJobResult::Finished(1),
                }
            }
            "depict" => depict_job(
                &self.journal,
                &self.payload,
                input,
                &HostWireClient {
                    generator: &self.generator,
                    checkpoint: &checkpoint,
                    priority,
                },
                &checkpoint,
                attempt,
            ),
            "describe" => self.describe_job(input, context, attempt, priority, &checkpoint),
            "transcribe" => {
                #[cfg(feature = "audio")]
                {
                    let config = self.audio_state.lock().unwrap().clone();
                    match config {
                        Some(config) => {
                            match config.worker.process_host_input(
                                input,
                                attempt,
                                priority,
                                &checkpoint,
                            ) {
                                Ok(true) => SenseJobResult::Finished(0),
                                Ok(false) => SenseJobResult::Hold,
                                Err(_) => SenseJobResult::Finished(1),
                            }
                        }
                        None => SenseJobResult::Hold,
                    }
                }
                #[cfg(not(feature = "audio"))]
                SenseJobResult::Hold
            }
            _ => SenseJobResult::Hold,
        };
        if checkpoint() {
            SenseJobResult::Hold
        } else {
            result
        }
    }
}

impl HostSenseExecutor {
    fn describe_job(
        &self,
        input: &Path,
        context: &solstone_core_sense::work::SegmentContext,
        attempt: Option<&solstone_core_system::work_retry::Attempt>,
        priority: WorkPriority,
        checkpoint: &(dyn Fn() -> bool + Send + Sync),
    ) -> SenseJobResult {
        let settings = match solstone_core_describe::read_config(&self.journal) {
            Ok(settings) => settings,
            Err(_) => return SenseJobResult::Finished(1),
        };
        let sense_config = solstone_core_sense::config::read_config(&self.journal);
        let workers = solstone_core_sense::config::resolve_concurrency(&sense_config, "describe");
        let jobs = solstone_core_sense::config::describe_per_proc_jobs(
            &sense_config,
            workers,
            &self.journal,
        );
        let factory = InProcessDescribeFactory {
            generator: &self.generator,
            checkpoint,
            priority,
        };
        let mut ocr = crate::screen_ocr::ScreenOcrFactory::new(&self.payload);
        let detector = crate::rfdetr::RfdetrDetector::from_payload(&self.journal, &self.payload);
        match solstone_core_describe::pipeline::run_with_clients(
            solstone_core_describe::pipeline::DescribeOptions {
                video: input,
                journal: &self.journal,
                explicit_journal: Some(&self.journal),
                jobs,
                redo: false,
                config: settings.winnow,
                redact_rules: settings.redact_rules,
                max_extractions: settings.max_extractions,
                category_overrides: settings.category_overrides,
                capture: solstone_core_describe::pipeline::CaptureContext {
                    meta: context.meta.clone(),
                    observer: None,
                },
            },
            &factory,
            &detector,
            &mut ocr,
            checkpoint,
            attempt,
        ) {
            Ok(()) => {
                if solstone_core_sense::unfinished_output(input, "describe").is_none() {
                    SenseJobResult::Finished(0)
                } else {
                    SenseJobResult::Finished(1)
                }
            }
            Err(solstone_core_describe::pipeline::RunError::Cancelled) => SenseJobResult::Hold,
            Err(_) => SenseJobResult::Finished(1),
        }
    }
}

struct HostedCommand {
    rebuild_recovery: bool,
    journal: PathBuf,
    payload: PathBuf,
    root: Arc<JournalRoot>,
    talent_root: PathBuf,
    apps_root: PathBuf,
    templates_dir: PathBuf,
    generator: HostGenerator,
    cancelled: Checkpoint,
    cortex_owner: Arc<CallableCortex>,
    running: RunningUses,
    failed: Arc<AtomicBool>,
    backup: BackupWebDeps,
    imports: ImportFactorySlot,
    #[cfg(feature = "audio")]
    audio_state: Arc<Mutex<Option<AudioConfig>>>,
}
pub struct ForegroundProcessingHost {
    generation: u64,
    daily_observation: Option<Arc<crate::daily_queue_observation::DailyQueueTap>>,
    journal: PathBuf,
    payload: PathBuf,
    /// Held so the canonical root stays bound until the host drops.
    #[allow(dead_code)]
    root: Arc<JournalRoot>,
    queue: Arc<TaskQueue>,
    schedule_engine: Arc<Mutex<ScheduleEngine>>,
    flush: Arc<Mutex<FlushState>>,
    discovery: Arc<Mutex<Option<WorkDiscovery>>>,
    sense_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    schedule_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    request_handle: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    recovery_hooks: solstone_core_convey_shell::recovery_drain::RecoveryHooks,
    running: RunningUses,
    stop: Arc<AtomicBool>,
    cancelled: Checkpoint,
    request_stop: Arc<tokio::sync::Notify>,
    failed: Arc<AtomicBool>,
    generator: HostGenerator,
    imports: ImportFactorySlot,
    #[cfg(test)]
    worker: CallableQueueWorker,
    #[cfg(feature = "audio")]
    audio_state: Arc<Mutex<Option<AudioConfig>>>,
}

// One stored permit covers Stop racing the next receive registration.
async fn next_request_event(
    stop: &tokio::sync::Notify,
    receive: impl std::future::Future<Output = Option<solstone_core_callosum::CallosumReceiveEvent>>,
) -> Option<solstone_core_callosum::CallosumReceiveEvent> {
    tokio::select! {
        biased;
        () = stop.notified() => None,
        event = receive => event,
    }
}

impl ForegroundProcessingHost {
    pub fn open(journal: &Path, payload: &Path, backup: BackupWebDeps) -> Result<Self, String> {
        let now = ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(journal),
        );
        Self::open_internal(journal, payload, now, None, backup)
    }
    pub fn open_at(
        journal: &Path,
        payload: &Path,
        now: ScheduleNow,
        backup: BackupWebDeps,
    ) -> Result<Self, String> {
        Self::open_internal(journal, payload, now, None, backup)
    }
    pub fn open_with_executor(
        journal: &Path,
        payload: &Path,
        now: ScheduleNow,
        executor: Arc<dyn GenerateExecutor + Send + Sync>,
        backup: BackupWebDeps,
    ) -> Result<Self, String> {
        Self::open_internal(journal, payload, now, Some(executor), backup)
    }
    fn open_internal(
        journal: &Path,
        payload: &Path,
        now: ScheduleNow,
        executor: Option<Arc<dyn GenerateExecutor + Send + Sync>>,
        backup: BackupWebDeps,
    ) -> Result<Self, String> {
        let root = Arc::new(JournalRoot::open(journal).map_err(|e| e.to_string())?);
        Self::open_bound(
            root,
            payload,
            now,
            executor,
            Arc::new(|| false),
            Arc::new(AtomicBool::new(false)),
            backup,
            false,
        )
    }
    pub fn open_with_cancellation(
        root: Arc<JournalRoot>,
        payload: &Path,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
    ) -> Result<Self, String> {
        let now = ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(root.canonical_path()),
        );
        Self::open_bound(root, payload, now, None, external, stop, backup, false)
    }
    pub fn open_with_rebuild_recovery(
        root: Arc<JournalRoot>,
        payload: &Path,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
    ) -> Result<Self, String> {
        let now = ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(root.canonical_path()),
        );
        Self::open_bound(root, payload, now, None, external, stop, backup, true)
    }
    /// Install a development-only event observation before any queue can start.
    /// Its emissions never reserve work or authorize a processing-mode change.
    pub fn open_with_rebuild_recovery_observed(
        root: Arc<JournalRoot>,
        payload: &Path,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
    ) -> Result<Self, String> {
        let now = ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(root.canonical_path()),
        );
        Self::open_bound_observed(
            root, payload, now, None, external, stop, backup, true, true, None,
        )
    }

    /// Install native imports before startup catch-up can dispatch any work.
    /// Native preparation still runs only on its retained callable worker.
    #[allow(clippy::too_many_arguments)]
    pub fn open_with_imports(
        root: Arc<JournalRoot>,
        payload: &Path,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
        imports: Arc<ImportSeamFactory>,
        rebuild_recovery: bool,
        observe_daily: bool,
    ) -> Result<Self, String> {
        let now = ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(root.canonical_path()),
        );
        Self::open_bound_observed(
            root,
            payload,
            now,
            None,
            external,
            stop,
            backup,
            rebuild_recovery,
            observe_daily,
            Some(imports),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn open_with_imports_observed(
        root: Arc<JournalRoot>,
        payload: &Path,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
        imports: Arc<ImportSeamFactory>,
        rebuild_recovery: bool,
        observe_daily: bool,
        observation: Option<solstone_core_brain_owner::BrainObservationSink>,
    ) -> Result<Self, String> {
        let now = ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(root.canonical_path()),
        );
        Self::open_bound_with_brain(
            root,
            payload,
            now,
            None,
            external,
            stop,
            backup,
            rebuild_recovery,
            observe_daily,
            Some(imports),
            observation,
        )
    }

    #[cfg(all(test, feature = "full-tests", target_os = "linux"))]
    #[allow(
        clippy::too_many_arguments,
        reason = "Test-only composition of the existing import and Generate constructor inputs."
    )]
    pub(crate) fn open_with_imports_and_executor_for_test(
        root: Arc<JournalRoot>,
        payload: &Path,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
        imports: Arc<ImportSeamFactory>,
        executor: Arc<dyn GenerateExecutor + Send + Sync>,
        rebuild_recovery: bool,
        observe_daily: bool,
    ) -> Result<Self, String> {
        let now = ScheduleNow::in_zone(
            Timestamp::now(),
            solstone_core_journal_config::owner_zone(root.canonical_path()),
        );
        Self::open_bound_observed(
            root,
            payload,
            now,
            Some(executor),
            external,
            stop,
            backup,
            rebuild_recovery,
            observe_daily,
            Some(imports),
        )
    }

    /// Historical emissions and a separate current owner read, never a reservation.
    pub fn daily_queue_observation(&self) -> Result<Option<Value>, &'static str> {
        let Some(tap) = &self.daily_observation else {
            return Ok(None);
        };
        if (self.cancelled)() {
            tap.close();
            return Err("observer_stopped");
        }
        let mut observation = match tap.read() {
            Ok(value) => value,
            // A stale emission stays unavailable; it must not hide the separate
            // current read used to corroborate later request-owned progress.
            Err("observer_emission_stale") => {
                let (root, host) = tap.binding()?;
                json!({"native_root":root,"host_instance":host,
                    "historical_error":"observer_emission_stale","authorizes_release":false})
            }
            Err(error) => return Err(error),
        };
        let current = self.queue.try_read_daily()?;
        // No config/root I/O or serialization runs under the queue state lock.
        let policy_now = Timestamp::now();
        let (settings, gate) =
            solstone_core_system::processing::policy_at(&self.journal, policy_now)
                .map_err(|_| "observer_policy_unavailable")?;
        if (self.cancelled)() {
            tap.close();
            return Err("observer_stopped");
        }
        let (root, host) = tap.binding()?;
        if observation["native_root"] != root || observation["host_instance"] != host {
            return Err("observer_binding_changed");
        }
        let age = crate::daily_queue_observation::live_read_age(
            current.read_started,
            current.read_finished,
            Instant::now(),
        )?;
        observation["current"] = json!({
            "native_root":root,"host_instance":host,"read_start_age_us":age,
            "ready":current.ready,"shutdown":current.shutdown,"global_hold":current.global_hold,
            "held":current.held,"running_or_reserved":current.running_or_reserved,
            "slot":current.slot,"index_conflict":current.index_conflict,"queued":current.queued,
            "policy_checked_at":solstone_core_time::utc_rfc3339(policy_now),
            "policy":{"deferred":settings.deferred,"gate_open":gate.open,
                "time_window":{"enabled":gate.time_window.enabled,"available":gate.time_window.available,
                    "open":gate.time_window.open,"start":solstone_core_time::time_display(settings.gate.time_window.start),
                    "end":solstone_core_time::time_display(settings.gate.time_window.end)},
                "display_powersave":{"enabled":gate.display_powersave.enabled,
                    "available":gate.display_powersave.available,"open":gate.display_powersave.open}},
            "atomic_with_policy_or_settings":false,"authorizes_release":false
        });
        // Check age again after bounded serialization; completion never resets it.
        if (self.cancelled)() {
            tap.close();
            return Err("observer_stopped");
        }
        let final_age = crate::daily_queue_observation::live_read_age(
            current.read_started,
            current.read_finished,
            Instant::now(),
        )?;
        observation["current"]["read_start_age_us"] = serde_json::json!(final_age);
        Ok(Some(observation))
    }
    #[allow(clippy::too_many_arguments)]
    fn open_bound(
        root: Arc<JournalRoot>,
        payload: &Path,
        now: ScheduleNow,
        executor: Option<Arc<dyn GenerateExecutor + Send + Sync>>,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
        rebuild_recovery: bool,
    ) -> Result<Self, String> {
        Self::open_bound_observed(
            root,
            payload,
            now,
            executor,
            external,
            stop,
            backup,
            rebuild_recovery,
            false,
            None,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn open_bound_observed(
        root: Arc<JournalRoot>,
        payload: &Path,
        now: ScheduleNow,
        executor: Option<Arc<dyn GenerateExecutor + Send + Sync>>,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
        rebuild_recovery: bool,
        observe_daily: bool,
        initial_imports: Option<Arc<ImportSeamFactory>>,
    ) -> Result<Self, String> {
        Self::open_bound_with_brain(
            root,
            payload,
            now,
            executor,
            external,
            stop,
            backup,
            rebuild_recovery,
            observe_daily,
            initial_imports,
            None,
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn open_bound_with_brain(
        root: Arc<JournalRoot>,
        payload: &Path,
        now: ScheduleNow,
        executor: Option<Arc<dyn GenerateExecutor + Send + Sync>>,
        external: Checkpoint,
        stop: Arc<AtomicBool>,
        backup: BackupWebDeps,
        rebuild_recovery: bool,
        observe_daily: bool,
        initial_imports: Option<Arc<ImportSeamFactory>>,
        observation: Option<solstone_core_brain_owner::BrainObservationSink>,
    ) -> Result<Self, String> {
        let generation = HOST_GENERATION
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |current| {
                current.checked_add(1)
            })
            .map_err(|_| "foreground generation exhausted".to_owned())?
            .checked_add(1)
            .ok_or_else(|| "foreground generation exhausted".to_owned())?;
        if HOST_ACTIVE
            .compare_exchange(0, generation, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err("foreground processing host already active".into());
        }
        let result = (|| {
            root.revalidate_canonical_binding()
                .map_err(|e| e.to_string())?;
            let journal = root.canonical_path().to_path_buf();
            let daily_observation = observe_daily.then(|| {
                Arc::new(crate::daily_queue_observation::DailyQueueTap::new(
                    Arc::clone(&root),
                ))
            });
            let failed = Arc::new(AtomicBool::new(false));
            let request_stop = Arc::new(tokio::sync::Notify::new());
            let cancelled: Checkpoint = {
                let stop = Arc::clone(&stop);
                let failed = Arc::clone(&failed);
                let root = Arc::clone(&root);
                let request_stop = Arc::clone(&request_stop);
                Arc::new(move || {
                    if failed.load(Ordering::Acquire)
                        || external()
                        || root.revalidate_canonical_binding().is_err()
                    {
                        stop.store(true, Ordering::Release);
                        request_stop.notify_one();
                    }
                    stop.load(Ordering::Acquire)
                })
            };
            if cancelled() {
                return Err("thinking cancelled".into());
            }
            // Recovery is a startup action, before any callable use can be live.
            let cortex_owner = Arc::new(CallableCortex::open(&journal)?);
            let generator = HostGenerator {
                payload: payload.to_path_buf(),
                observation,
                root: Arc::clone(&root),
                injected: executor,
            };
            let config = journal.join("config/schedules.json");
            let state = journal.join("health/scheduler.json");
            solstone_core_system::schedule::initialize_schedule_config(&config)
                .map_err(|e| e.to_string())?;
            // Let the existing tolerant loader handle damaged config first.
            let (mut engine, _) =
                ScheduleEngine::init(&config, &state, now.clone()).map_err(|e| e.to_string())?;
            let mut fresh = BTreeSet::new();
            match engine.register_defaults_at(now.unix_millis) {
                Ok(added) => fresh.extend(added),
                Err(error) => log::warn!("foreground schedule defaults: {error}"),
            }
            // A summary is immediately useful, so keep this entry out of
            // `fresh`: normal catch-up may run it on adoption. Existing owner
            // edits and disable survive; optional registration cannot make a
            // previously recoverable schedule problem prevent startup.
            match scheduled_commands::register_stats_schedule(Arc::clone(&root), &|| {
                if cancelled() {
                    Err("thinking cancelled".into())
                } else {
                    Ok(())
                }
            }) {
                Ok(()) => {
                    engine = ScheduleEngine::init(&config, &state, now.clone())
                        .map_err(|e| e.to_string())?
                        .0;
                }
                Err(error) if cancelled() => return Err(error),
                Err(error) => log::warn!("foreground summary schedule: {error}"),
            }
            match solstone_core_maintenance::schedule_sync::sync_at(
                &config,
                solstone_core_maintenance::registry::routines(),
                now.unix_millis,
            ) {
                Ok(summary) => {
                    fresh.extend(
                        summary
                            .added
                            .iter()
                            .map(|id| solstone_core_maintenance::schedule_sync::schedule_name(id)),
                    );
                    match ScheduleEngine::init(&config, &state, now.clone()) {
                        Ok((reloaded, _)) => engine = reloaded,
                        Err(error) => log::warn!("foreground schedule reload: {error}"),
                    }
                }
                Err(error) => log::warn!("foreground schedule sync: {error}"),
            }
            let schedule_engine = Arc::new(Mutex::new(engine));
            let flush = Arc::new(Mutex::new(FlushState::default()));
            #[cfg(feature = "audio")]
            let audio_state = Arc::new(Mutex::new(None));
            let running = RunningUses::default();
            let imports = Arc::new(Mutex::new(initial_imports));
            let payload_path = payload.to_path_buf();
            let hosted = Arc::new(HostedCommand {
                rebuild_recovery,
                journal: journal.clone(),
                payload: payload_path.clone(),
                root: Arc::clone(&root),
                talent_root: payload.join("solstone/talent"),
                apps_root: payload.join("solstone/apps"),
                templates_dir: payload.join("solstone/think/templates"),
                generator: generator.clone(),
                cancelled: Arc::clone(&cancelled),
                cortex_owner,
                running: running.clone(),
                failed: Arc::clone(&failed),
                backup,
                imports: Arc::clone(&imports),
                #[cfg(feature = "audio")]
                audio_state: Arc::clone(&audio_state),
            });
            let worker: CallableQueueWorker =
                Arc::new(move |args, stop| Self::execute_command(&hosted, args, stop));
            let admitted_cancelled = Arc::clone(&cancelled);
            let admitted_journal = journal.clone();
            let queue_slot = Arc::new(OnceLock::new());
            let queue = Arc::new(TaskQueue::with_callable_worker_and_admission(
                TaskQueueOptions {
                    #[cfg(windows)]
                    read_file_grants: Vec::new(),
                    journal_root: journal.clone(),
                    cap_resolver: Arc::new(DefaultCapResolver::default()),
                    process_state_probe: Arc::new(NoProcesses),
                    queue_sink: Some(Arc::new(HostQueueSink {
                        root: Arc::clone(&root),
                        daily_observation: daily_observation.clone(),
                        queue: Arc::clone(&queue_slot),
                        schedule_engine: Arc::clone(&schedule_engine),
                        flush: Arc::clone(&flush),
                        cancelled: Arc::clone(&cancelled),
                    })),
                    process_sink: None,
                    ready: false,
                    before_deadline_commit: None,
                    child_environment: BTreeMap::new(),
                    task_binary: None,
                },
                Arc::clone(&worker),
                Arc::new(move |_args| {
                    !admitted_cancelled()
                        && !solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
                            &admitted_journal,
                        )
                }),
                Some((
                    payload.join("solstone/talent"),
                    payload.join("solstone/apps"),
                )),
            ));
            let admission_root = Arc::clone(&root);
            queue
                .install_submission_admission(Arc::new(move |command| {
                    let Ok(_use) =
                        solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(
                            Arc::clone(&admission_root),
                        )
                    else {
                        return false;
                    };
                    solstone_core_import_host::call::revoke_saved_first_start_command(
                        command,
                        admission_root.canonical_path(),
                    )
                    .is_ok()
                }))
                .expect("new queue has no submission hook");
            if queue_slot.set(Arc::downgrade(&queue)).is_err() {
                log::warn!("foreground schedule queue was already installed");
            }
            let discovery = Arc::new(Mutex::new(None::<WorkDiscovery>));
            let discovery_start: DiscoveryStarter = {
                let slot = Arc::clone(&discovery);
                let root = Arc::clone(&root);
                let queue = Arc::downgrade(&queue);
                let cancelled = Arc::clone(&cancelled);
                let stop = Arc::clone(&stop);
                let talent = payload.join("solstone/talent");
                let apps = payload.join("solstone/apps");
                Arc::new(move || {
                    if cancelled() {
                        return Err("thinking cancelled".into());
                    }
                    if slot.lock().unwrap().is_some() {
                        return Ok(true);
                    }
                    let use_guard = match solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(Arc::clone(&root)) {
                        Ok(guard) => guard,
                        Err(_) if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(root.canonical_path()) => return Ok(false),
                        Err(_) => return Err(solstone_core_journal_io::whole_journal_restore::WHOLE_JOURNAL_RESTORE_NOT_READY.to_owned()),
                    };
                    let queue = queue.upgrade().ok_or("queue unavailable")?;
                    let journal = root.canonical_path().to_path_buf();
                    let checkpoint = Arc::clone(&cancelled);
                    let mut worker = WorkDiscovery::new_with_talent_roots_and_checkpoint(
                        journal,
                        queue.as_ref().clone(),
                        true,
                        solstone_core_think_cli::planner::DiscoveryTalentRoots {
                            rebuild_recovery,
                            talent: talent.clone(),
                            apps: apps.clone(),
                        },
                        Arc::new(move || {
                            // This closure belongs only to the actual background
                            // thread. Its admission survives until real retirement.
                            let _owned_use = &use_guard;
                            // Temporary recovery owns stop+join through the
                            // registered hook. A marker alone must not leave a
                            // retired child in this live slot after an aborted retry.
                            if checkpoint() {
                                Err("thinking cancelled".into())
                            } else {
                                Ok(())
                            }
                        }),
                    );
                    // Stop publishes before waiting on this slot: never install
                    // a new generation beyond its completed shutdown.
                    if cancelled() {
                        worker.shutdown_checked()?;
                        return Err("thinking cancelled".into());
                    }
                    let mut slot = slot.lock().unwrap();
                    if stop.load(Ordering::Acquire) {
                        drop(slot);
                        worker.shutdown_checked()?;
                        return Err("thinking cancelled".into());
                    }
                    *slot = Some(worker);
                    Ok(true)
                })
            };
            let sense_handle = Arc::new(Mutex::new(None));
            let schedule_handle = Arc::new(Mutex::new(None));
            let installed = Arc::new(InstalledWorkers {
                generation,
                root: Arc::clone(&root),
                discovery: Arc::clone(&discovery),
                discovery_start,
                queue: Arc::downgrade(&queue),
                queue_pause: Mutex::new(None),
                journal: journal.clone(),
                sense_handle: Arc::clone(&sense_handle),
                schedule_handle: Arc::clone(&schedule_handle),
                restart: Mutex::new(None),
            });
            *installed_workers()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Arc::clone(&installed));
            let pause_installed = Arc::clone(&installed);
            let resume_installed = Arc::clone(&installed);
            let recovery_hooks =
                solstone_core_convey_shell::recovery_drain::register_recovery_hooks(
                    "foreground",
                    Arc::clone(&root),
                    move |journal| relinquish_installed_workers(&pause_installed, journal),
                    move |journal| resume_installed_workers(&resume_installed, journal),
                );
            let request_handle = Arc::new(Mutex::new(None));
            *OWNER_QUEUE
                .lock()
                .map_err(|_| "owner queue unavailable".to_owned())? = Some(OwnerQueue {
                generation,
                root: Arc::downgrade(&root),
                queue: Arc::downgrade(&queue),
                cancelled: Arc::downgrade(&cancelled),
            });
            let host = Self {
                generation,
                daily_observation,
                journal,
                payload: payload_path,
                root,
                queue,
                schedule_engine,
                flush,
                discovery,
                sense_handle,
                schedule_handle,
                request_handle,
                recovery_hooks,
                running,
                stop,
                cancelled,
                request_stop,
                failed,
                generator,
                imports,
                #[cfg(test)]
                worker,
                #[cfg(feature = "audio")]
                audio_state,
            };
            // Register the drain and own Self before any background admission.
            // Pending restoration keeps the host/router available without a worker.
            {
                let paused = installed
                    .queue_pause
                    .lock()
                    .map_err(|_| "queue pause poisoned")?;
                if paused.is_none() {
                    (installed.discovery_start)()?;
                }
            }
            // Dispatch only after this owner can cancel and join every callable.
            if (host.cancelled)() {
                return Err("thinking cancelled".into());
            }
            #[cfg(all(test, feature = "full-tests"))]
            if let Some(hook) = STARTUP_BEFORE_QUEUE_READY.lock().unwrap().take() {
                hook()?;
            }
            host.queue.set_ready();
            if let Ok(mut engine) = host.schedule_engine.lock() {
                engine.catch_up(
                    now,
                    &HostScheduleSink {
                        queue: Arc::clone(&host.queue),
                    },
                    &fresh,
                );
            }
            #[cfg(all(test, feature = "full-tests"))]
            {
                let hook = STARTUP_AFTER_CATCH_UP.lock().unwrap().take();
                if let Some(hook) = hook {
                    hook()?;
                }
            }
            if (host.cancelled)() {
                host.shutdown()?;
                return Err("thinking cancelled".into());
            }
            Ok(host)
        })();
        if result.is_err() {
            let _ =
                HOST_ACTIVE.compare_exchange(generation, 0, Ordering::AcqRel, Ordering::Acquire);
        }
        result
    }
    fn execute_command(
        hosted: &HostedCommand,
        raw: &[String],
        control: CallableTaskContext,
    ) -> i32 {
        let root = match hosted.backup.retained_root() {
            Ok(root) => root,
            Err(_) => return UNCOMPLETED_HOLD_EXIT,
        };
        let _restore_use =
            match solstone_core_journal_io::whole_journal_restore::begin_target_use_bound(root) {
                Ok(guard) => guard,
                Err(_) => return UNCOMPLETED_HOLD_EXIT,
            };
        let checkpoint: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = {
            let host = Arc::clone(&hosted.cancelled);
            let control = control.clone();
            Arc::new(move || {
                if control.is_cancelled() || host() {
                    Err("cancelled".into())
                } else {
                    Ok(())
                }
            })
        };
        if control.is_cancelled() || (hosted.cancelled)() {
            return 1;
        }
        if !admit_command(&hosted.journal, raw) {
            return UNCOMPLETED_HOLD_EXIT;
        }
        let command = strip_launcher(raw);
        if let [name, args @ ..] = command.as_slice()
            && name == "importer"
        {
            return import_commands::execute(hosted, args, &control, Arc::clone(&checkpoint));
        }
        let Some(args) = admit_argv(raw) else {
            return scheduled_commands::run(hosted, &command, &checkpoint, &control.reference);
        };
        let today = Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(&hosted.journal))
            .date();
        let day = match solstone_core_think_cli::hosted_command_day(&args, today) {
            Ok(day) => day,
            Err(error) => {
                log::warn!("foreground thinking arguments: {error}");
                return 2;
            }
        };
        let cancelled: Checkpoint = {
            let host = Arc::clone(&hosted.cancelled);
            let control = control.clone();
            Arc::new(move || control.is_cancelled() || host())
        };
        let cortex = Arc::new(HostCortexBoundary {
            journal: hosted.journal.clone(),
            talent_root: hosted.talent_root.clone(),
            apps_root: hosted.apps_root.clone(),
            templates_dir: hosted.templates_dir.clone(),
            generator: hosted
                .generator
                .executor(Arc::clone(&cancelled), control.priority),
            client: CortexRequestClient::new(&hosted.journal, CortexRequestPolicy::think()),
            cancelled: Arc::clone(&cancelled),
            owner: Arc::clone(&hosted.cortex_owner),
            running: hosted.running.clone(),
        });
        let executor = Arc::new(HostSenseExecutor {
            owner_repair: control.reference.starts_with("owner-think-"),
            journal: hosted.journal.clone(),
            payload: hosted.payload.clone(),
            generator: hosted.generator.clone(),
            admitted_priority: Some(control.priority),
            cancelled: Arc::clone(&cancelled),
            failed: Arc::clone(&hosted.failed),
            #[cfg(feature = "audio")]
            audio_state: Arc::clone(&hosted.audio_state),
        });
        let generator = hosted.generator.clone();
        let priority = control.priority;
        let context = ThinkContext::hosted(
            &hosted.journal,
            day.clone(),
            hosted.journal.join("chronicle").join(&day),
            now_ms(),
            hosted.talent_root.clone(),
            hosted.apps_root.clone(),
            cortex,
            Arc::new(HostIndexBoundary {
                cancelled: Arc::clone(&cancelled),
            }),
            Arc::new(now_ms),
            None,
            cancelled,
        )
        .with_generate_executor(Arc::new(move |req, stop| {
            generator.executor(stop, priority).execute(req)
        }))
        .with_sense_executor(executor)
        .with_rebuild_recovery(hosted.rebuild_recovery);
        let result = solstone_core_think_cli::run_hosted_command(
            &context,
            &args,
            &ChildLaunchContext::default(),
        )
        .exit_code;
        let options = solstone_core_indexer_store::todo::DrainOptions {
            force: false,
            budget: Duration::from_secs(600),
        };
        if let Err(error) = solstone_core_indexer_store::todo::drain_with_checkpoint(
            &hosted.journal,
            options,
            checkpoint.as_ref(),
        ) {
            log::warn!("foreground search update: {error}");
        }
        result
    }
    #[cfg(all(test, feature = "full-tests"))]
    pub(super) fn stop_discovery_for_test(&self) {
        if let Some(mut discovery) = self.discovery.lock().unwrap().take() {
            discovery.shutdown_checked().unwrap();
        }
        self.queue.resume_processing();
    }
    #[cfg(test)]
    pub fn execute_worker_command(&self, args: &[String]) -> i32 {
        self.execute_test_worker(args, "manual-test-callable")
    }
    #[cfg(test)]
    fn execute_test_worker(&self, args: &[String], reference: &str) -> i32 {
        (self.worker)(
            args,
            CallableTaskContext {
                reference: reference.into(),
                cancelled: Arc::clone(&self.stop),
                priority: solstone_core_system::priority::classify(
                    args,
                    Timestamp::now()
                        .to_zoned_datetime(solstone_core_journal_config::owner_zone(&self.journal))
                        .date(),
                ),
                deadline: Instant::now() + Duration::from_secs(480),
            },
        )
    }
    /// One discovery wake, then the host queue. Joining stops callable workers,
    /// so it waits until a command submitted by this wake has finished.
    ///
    /// Analysis stays deferred until this pass publishes. The pass admits a
    /// daily retry and then reads that unit again under the execution claim;
    /// the command must not be between its own claims during that read.
    #[cfg(all(test, feature = "full-tests"))]
    pub fn deliver_discovery_once(&self) {
        let completed_discovery = || {
            self.queue
                .history()
                .iter()
                .filter(|record| record.reference.starts_with("supervisor-"))
                .count()
        };
        let finished = completed_discovery();
        let promised = discovery_promise(&self.journal);
        hold_analysis(&self.journal, true);
        if let Some(discovery) = self.discovery.lock().unwrap().as_ref() {
            discovery.request();
        }
        let discovered_by = Instant::now() + Duration::from_secs(10);
        loop {
            if completed_discovery() > finished {
                break;
            }
            if discovery_promise(&self.journal).is_some_and(|promise| Some(promise) != promised) {
                break;
            }
            assert!(
                Instant::now() < discovered_by,
                "discovery did not publish its pass"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        hold_analysis(&self.journal, false);
        self.queue.resume_processing();
        if self
            .queue
            .any_reference(|reference| reference.starts_with("supervisor-"))
        {
            let finished_by = Instant::now() + Duration::from_secs(10);
            while completed_discovery() <= finished {
                assert!(
                    Instant::now() < finished_by,
                    "discovered command did not finish"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        self.queue.resume_processing();
        self.queue
            .join_callable_workers()
            .expect("callable workers");
    }
    fn executor(&self) -> Arc<HostSenseExecutor> {
        Arc::new(HostSenseExecutor {
            owner_repair: false,
            journal: self.journal.clone(),
            payload: self.payload.clone(),
            generator: self.generator.clone(),
            admitted_priority: None,
            cancelled: Arc::clone(&self.cancelled),
            failed: Arc::clone(&self.failed),
            #[cfg(feature = "audio")]
            audio_state: Arc::clone(&self.audio_state),
        })
    }
    pub fn start_workers(&mut self) -> Result<(), String> {
        let installed = current_installed(&self.journal)?;
        let paused = installed
            .queue_pause
            .lock()
            .map_err(|_| "queue pause poisoned")?;
        if self.sense_handle.lock().unwrap().is_some()
            || self.schedule_handle.lock().unwrap().is_some()
            || self.request_handle.lock().unwrap().is_some()
        {
            return Err("foreground workers already active".into());
        }
        let parts = WorkerParts {
            journal: self.journal.clone(),
            discovery: Arc::clone(&self.discovery),
            sense_handle: Arc::clone(&self.sense_handle),
            schedule_handle: Arc::clone(&self.schedule_handle),
            executor: self.executor(),
            cancelled: Arc::clone(&self.cancelled),
            engine: Arc::clone(&self.schedule_engine),
            queue: Arc::clone(&self.queue),
            flush: Arc::clone(&self.flush),
            running: self.running.clone(),
            failed: Arc::clone(&self.failed),
        };
        let restart: ForegroundRestart = Arc::new(move || spawn_foreground_workers(&parts));
        *installed
            .restart
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(Arc::clone(&restart));
        if paused.is_none()
            && !solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
                &self.journal,
            )
            && (installed.discovery_start)()?
        {
            restart()?;
        }
        self.spawn_request_subscription()
    }
    fn spawn_request_subscription(&self) -> Result<(), String> {
        let journal = self.journal.clone();
        let queue = Arc::clone(&self.queue);
        let cancelled = Arc::clone(&self.cancelled);
        let request_stop = Arc::clone(&self.request_stop);
        let marker = self.generation;
        let (registered, registration) = std::sync::mpsc::sync_channel(1);
        let requests = std::thread::Builder::new()
            .name("journal-requests".into())
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("foreground request runtime");
                runtime.block_on(async move {
                    let mut connection = solstone_core_callosum::CallosumSocketConnection::new(
                        journal.join("health/callosum.sock"),
                        Map::new(),
                    );
                    connection.start();
                    let mut serial = 0_u64;
                    let mut registered = Some(registered);
                    while !cancelled() {
                        match next_request_event(&request_stop, connection.next_event()).await {
                            None => break,
                            Some(event) => {
                                let envelope = match event {
                                    solstone_core_callosum::CallosumReceiveEvent::Continuity {
                                        phase: solstone_core_callosum::CallosumConnectionPhase::Connected,
                                        ..
                                    } => {
                                        connection.emit(
                                            "supervisor",
                                            "subscriber-ready",
                                            Map::from_iter([(
                                                "embedded_requests_start".into(),
                                                json!(marker),
                                            )]),
                                        );
                                        continue;
                                    }
                                    solstone_core_callosum::CallosumReceiveEvent::Continuity { .. } => {
                                        continue;
                                    }
                                    solstone_core_callosum::CallosumReceiveEvent::Envelope {
                                        envelope,
                                        ..
                                    } => envelope,
                                };
                                if envelope.tract == "supervisor"
                                    && envelope.event == "subscriber-ready"
                                    && envelope.extra.get("embedded_requests_start")
                                        == Some(&json!(marker))
                                {
                                    if let Some(registered) = registered.take() {
                                        let _ = registered.send(());
                                    }
                                    continue;
                                }
                                if registered.is_some()
                                    || cancelled()
                                    || envelope.tract != "supervisor"
                                    || envelope.event != "request"
                                {
                                    continue;
                                }
                                let Ok(wire) = serde_json::from_value::<
                                    solstone_core_system::request::WireTaskRequest,
                                >(Value::Object(envelope.extra)) else {
                                    continue;
                                };
                                serial = serial.saturating_add(1);
                                let Ok(request) = BusTaskRequest::decode(
                                    wire,
                                    format!("mobile-request-{}-{serial}", now_ms()),
                                ) else {
                                    continue;
                                };
                                let args = strip_launcher(request.cmd.as_wire());
                                // Manual backup requests already have their own service owner.
                                // This subscriber supplies ordinary general Journal requests.
                                let general = match args.as_slice() {
                                    [command, ..]
                                        if matches!(
                                            command.as_str(),
                                            "think" | "importer" | "indexer"
                                        ) =>
                                    {
                                        true
                                    }
                                    [command]
                                        if matches!(
                                            command.as_str(),
                                            "facet-candidates" | "heartbeat"
                                        ) =>
                                    {
                                        true
                                    }
                                    [command, verb, id]
                                        if command == "maintenance"
                                            && verb == "run"
                                            && !id.starts_with("backup:") =>
                                    {
                                        true
                                    }
                                    _ => false,
                                };
                                if !general || cancelled() {
                                    continue;
                                }
                                // The queue owns admission. A restore refusal must not
                                // leave a second subscriber-owned backlog to run later.
                                #[cfg(all(test, feature = "full-tests"))]
                                let reference = request.reference.clone();
                                let outcome = queue.submit(ExecutionRequest::Bus(request));
                                #[cfg(all(test, feature = "full-tests"))]
                                if let Some(observed) = REQUEST_SUBMITTED.lock().unwrap().as_ref() {
                                    let _ = observed.send((reference, outcome));
                                }
                                #[cfg(not(all(test, feature = "full-tests")))]
                                let _ = outcome;
                            }
                        }
                    }
                    connection.stop().await;
                });
            })
            .map_err(|error| error.to_string())?;
        *self.request_handle.lock().unwrap() = Some(requests);
        if registration.recv_timeout(Duration::from_secs(10)).is_err() {
            self.request_stop();
            return Err("foreground request subscription did not become ready".into());
        }
        Ok(())
    }
    pub fn check_schedule(&self, now: ScheduleNow) -> Result<CheckReport, ScheduleError> {
        self.schedule_engine.lock().unwrap().check(
            now,
            &HostScheduleSink {
                queue: self.queue.clone(),
            },
        )
    }
    /// Capture this owner's preparation lifetime before snapshot or metadata effects.
    /// Bind final importer arguments on the retained worker after those inputs exist.
    pub fn import_preparation(
        &self,
        stop: solstone_core_import::WorkStop,
        priority: WorkPriority,
    ) -> Result<ImportPreparation, String> {
        import_commands::preparation(
            Arc::clone(&self.root),
            &self.generator,
            &self.imports,
            Arc::clone(&self.cancelled),
            stop,
            priority,
        )
    }
    /// Capture the owner import authority before handing it to a retained worker.
    /// Call prepare, preview and run on that worker; preparation may block.
    pub fn import_request(
        &self,
        args: Vec<String>,
        stop: solstone_core_import::WorkStop,
        priority: WorkPriority,
    ) -> Result<ImportRequest, String> {
        import_commands::request(
            Arc::clone(&self.root),
            &self.generator,
            &self.imports,
            Arc::clone(&self.cancelled),
            args,
            stop,
            priority,
        )
    }
    pub fn queue(&self) -> &TaskQueue {
        &self.queue
    }
    #[cfg(feature = "audio")]
    pub(crate) fn packaged_speech_setup(
        &self,
        root: &solstone_core_journal_io::JournalRoot,
    ) -> Result<Arc<dyn solstone_core_convey_shell::PackagedSpeechSetup>, String> {
        if self.root.identity() != root.identity()
            || self.root.canonical_path() != root.canonical_path()
        {
            return Err("speech setup journal binding changed".into());
        }
        root.revalidate_canonical_binding()
            .map_err(|error| error.to_string())?;
        self.audio_state
            .lock()
            .map_err(|_| "speech setup owner unavailable")?
            .as_ref()
            .and_then(|config| config.worker.packaged_speech_setup())
            .ok_or_else(|| "packaged speech has not been configured".into())
    }
    #[cfg(feature = "audio")]
    pub fn enable_audio(
        &self,
        models: PathBuf,
        model: PathBuf,
        scratch: PathBuf,
    ) -> Result<(), String> {
        if (self.cancelled)() {
            return Err("thinking cancelled".into());
        }
        let mut state = self.audio_state.lock().unwrap();
        if (self.cancelled)() {
            return Err("thinking cancelled".into());
        }
        if state.is_none() {
            // Startup needs this inert handshake before it can show recovery.
            // for_host retains paths without opening a model or starting work.
            *state = Some(AudioConfig {
                worker: Arc::new(crate::audio::AudioWorker::for_host(
                    Arc::clone(&self.root),
                    models,
                    model,
                    scratch,
                    Arc::clone(&self.cancelled),
                    self.generator.observation.clone(),
                )),
            });
        }
        if !solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
            &self.journal,
        ) && let Some(handle) = self.sense_handle.lock().unwrap().as_ref()
        {
            handle.thread().unpark();
        }
        Ok(())
    }
    #[cfg(feature = "audio")]
    pub fn cancel_audio(&self) {
        if let Some(config) = self.audio_state.lock().unwrap().as_ref() {
            config.worker.cancel();
        }
    }
    #[cfg(feature = "audio")]
    pub fn resume_audio(&self) -> Result<(), String> {
        if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
            &self.journal,
        ) {
            return Err(
                solstone_core_journal_io::whole_journal_restore::WHOLE_JOURNAL_RESTORE_NOT_READY
                    .into(),
            );
        }
        if let Some(config) = self.audio_state.lock().unwrap().as_ref() {
            config.worker.resume();
        }
        Ok(())
    }
    #[cfg(feature = "audio")]
    pub fn audio_status(&self) -> Value {
        self.audio_state
            .lock()
            .unwrap()
            .as_ref()
            .map(|c| c.worker.status())
            .unwrap_or_else(|| serde_json::json!({"state":"disabled"}))
    }
    /// A positive observation is useful after signalling cancellation. Busy,
    /// absent and unobserved states are unknown, without delaying Stop.
    #[cfg(feature = "audio")]
    pub fn native_call_active(&self) -> Option<bool> {
        self.audio_state
            .try_lock()
            .ok()?
            .as_ref()?
            .worker
            .native_call_active()
    }
    pub fn run_sense_pass(&self) -> Result<(), String> {
        Self::sense_pass(&self.journal, self.executor())
    }
    fn sense_pass(journal: &Path, executor: Arc<HostSenseExecutor>) -> Result<(), String> {
        let _restore_use =
            match solstone_core_journal_io::whole_journal_restore::begin_target_use(journal) {
                Ok(guard) => guard,
                Err(_) => return Ok(()),
            };
        if executor.cancelled() {
            return Ok(());
        }
        let chronicle = journal.join("chronicle");
        if !chronicle.exists() {
            return Ok(());
        }
        let mut days = fs::read_dir(&chronicle)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        // Visit current captures before historical media, newest day first.
        days.sort_by_key(|e| std::cmp::Reverse(e.file_name()));
        for day in days {
            if executor.cancelled() {
                break;
            }
            if !day.file_type().map_err(|e| e.to_string())?.is_dir() {
                continue;
            }
            let day = day.file_name().to_string_lossy().into_owned();
            let request = solstone_core_sense::batch::BatchRequest {
                day,
                jobs: 1,
                reprocess: None,
                segment: None,
                stream: None,
                dry_run: false,
                verbose: false,
                debug: false,
            };
            match solstone_core_sense::batch::run_batch_with_executor(
                journal,
                &request,
                &ChildLaunchContext::default(),
                None,
                executor.clone(),
                solstone_core_sense::dispatch::BatchMarkerPolicy::AdvanceStream,
            ) {
                Ok(()) | Err(solstone_core_sense::batch::BatchError::LeaseContended { .. }) => {}
                Err(solstone_core_sense::batch::BatchError::WorkerJoin) => {
                    executor.failed.store(true, Ordering::Release);
                    return Err("Sense worker did not stop cleanly".into());
                }
                Err(error) => log::warn!("foreground Sense day: {error}"),
            }
        }
        Ok(())
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire) || self.queue.callable_workers_failed()
    }
    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::Release);
        self.request_stop.notify_one();
        if let Ok(mut owner) = OWNER_QUEUE.lock()
            && owner
                .as_ref()
                .is_some_and(|owner| owner.generation == self.generation)
        {
            owner.take();
        }
        if let Some(tap) = &self.daily_observation {
            tap.close();
        }
        if let Some(discovery) = self.discovery.lock().unwrap().as_ref() {
            discovery.stop();
        }
        for slot in [
            &self.sense_handle,
            &self.schedule_handle,
            &self.request_handle,
        ] {
            if let Some(handle) = slot.lock().unwrap().as_ref() {
                handle.thread().unpark();
            }
        }
    }
    pub fn shutdown(&self) -> Result<(), String> {
        use crate::stop_diagnostics::Phase;
        self.request_stop();
        let installed = installed_workers()
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .as_ref()
            .filter(|owner| owner.generation == self.generation)
            .cloned();
        // Signal first, then join any in-flight recreation before taking handles.
        // A repeated old Stop never locks the successor's transition.
        let _transition = Phase::ForegroundTransition.run(|| {
            installed
                .as_ref()
                .map(|owner| owner.queue_pause.lock().unwrap_or_else(|p| p.into_inner()))
        });
        let mut failed = false;
        let discovery = self.discovery.lock().unwrap().take();
        if let Some(mut discovery) = discovery {
            failed |= Phase::DiscoveryJoin
                .run(|| discovery.shutdown_checked())
                .is_err();
        }
        let _ = Phase::QueueShutdown.run(|| self.queue.shutdown());
        failed |= Phase::CallableJoin
            .run(|| self.queue.join_callable_workers())
            .is_err();
        for (slot, phase) in [
            (&self.sense_handle, Phase::SenseJoin),
            (&self.schedule_handle, Phase::ScheduleJoin),
            (&self.request_handle, Phase::RequestJoin),
        ] {
            let handle = slot.lock().unwrap().take();
            if let Some(handle) = handle {
                failed |= phase.run(|| handle.join()).is_err();
            }
        }
        if failed || self.failed() {
            return Err("foreground worker failed to join".into());
        }
        self.recovery_hooks.clear();
        let mut slot = installed_workers()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if slot
            .as_ref()
            .is_some_and(|installed| installed.generation == self.generation)
        {
            *slot = None;
        }
        drop(slot);
        let _ =
            HOST_ACTIVE.compare_exchange(self.generation, 0, Ordering::AcqRel, Ordering::Acquire);
        Ok(())
    }
}

#[cfg(all(test, feature = "full-tests"))]
fn discovery_promise(journal: &Path) -> Option<i64> {
    solstone_core_system::work_inventory::read(journal)
        .ok()
        .flatten()
        .and_then(|report| report.next_pass_ms)
}

#[cfg(all(test, feature = "full-tests"))]
fn hold_analysis(journal: &Path, held: bool) {
    let path = journal.join("config/journal.json");
    let mut value: Value =
        serde_json::from_slice(&fs::read(&path).expect("journal config")).expect("journal config");
    let processing = value
        .as_object_mut()
        .expect("journal config object")
        .entry("processing")
        .or_insert_with(|| Value::Object(Map::new()));
    let processing = processing.as_object_mut().expect("processing object");
    processing.insert("history_confirmed".into(), Value::Bool(true));
    if held {
        processing.insert("mode".into(), Value::String("deferred".into()));
        processing.insert(
            "gate".into(),
            serde_json::json!({
                "time_window": {"enabled": true, "start": "00:00", "end": "00:00"},
                "display_powersave": {"enabled": false}
            }),
        );
    } else {
        processing.remove("mode");
        processing.remove("gate");
    }
    fs::write(&path, serde_json::to_vec(&value).expect("journal config")).expect("journal config");
}

impl Drop for ForegroundProcessingHost {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod detector_contract {
    #[test]
    fn no_detector_reports_no_detection() {
        assert_eq!(
            solstone_core_depict::Detector::detect(&super::NoDetector, b""),
            Ok(None)
        );
    }

    #[cfg(not(feature = "rfdetr-native"))]
    #[test]
    fn unlinked_detector_is_an_error_not_an_absent_run() {
        let detector = crate::rfdetr::RfdetrDetector::new(std::path::Path::new("."));
        assert!(solstone_core_depict::Detector::detect(&detector, b"").is_err());
    }
}

#[cfg(all(test, feature = "processing", feature = "full-tests"))]
mod tests {
    use super::*;
    use solstone_core_generate::GeneratedResponse;
    use solstone_core_system::work_retry::{self, Unit};

    const TINY_PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0a, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    fn write_admitted(path: &Path, bytes: &[u8]) {
        use sha2::{Digest, Sha256};
        use solstone_core_callosum::{
            DeviceIngestEvent, DurableEvent, FileDescriptor, append_durable_event,
        };
        fs::write(path, bytes).unwrap();
        let segment = path.parent().unwrap();
        let stream = segment.parent().unwrap();
        let day = stream.parent().unwrap();
        let filename = path.file_name().unwrap().to_str().unwrap();
        append_durable_event(
            segment,
            &DurableEvent::DeviceIngest(DeviceIngestEvent {
                record_type: "device_ingest".into(),
                record_version: 1,
                outcome: "accepted".into(),
                protocol_version: 3,
                cid: "fixture".into(),
                source: "image".into(),
                day: day.file_name().unwrap().to_str().unwrap().into(),
                stream: stream.file_name().unwrap().to_str().unwrap().into(),
                segment: segment.file_name().unwrap().to_str().unwrap().into(),
                meta: Default::default(),
                extra: Default::default(),
                files: vec![FileDescriptor {
                    submitted: filename.into(),
                    written: filename.into(),
                    size: bytes.len() as u64,
                    sha256: format!("{:x}", Sha256::digest(bytes)),
                    extra: Default::default(),
                }],
            }),
        )
        .unwrap();
    }

    fn write_image(path: &Path) {
        write_admitted(path, TINY_PNG);
    }

    struct StubGenerateExecutor;

    impl GenerateExecutor for StubGenerateExecutor {
        fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            let text = if request.context == "observe.depict" {
                "foreground summary phrase".to_string()
            } else {
                serde_json::json!({
                    "density": "active",
                    "content_type": "writing",
                    "activity_summary": "foreground summary phrase",
                    "entities": [],
                    "facets": [],
                    "speculative_facet": null,
                    "meeting_detected": false,
                    "speakers": [],
                    "recommend": {
                        "screen_record": false,
                        "speaker_attribution": false
                    },
                                        "topics": [],
                    "quotes": []
                })
                .to_string()
            };
            Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
                id: None,
                text,
                model: "stub-model".to_string(),
                usage: serde_json::json!({}),
                finish_reason: "stop".to_string(),
                thinking: None,
                schema_validation: None,
                input_budget: None,
                request_budget: None,
                inference: None,
                hints_applied: Vec::new(),
            })))
        }
    }

    fn backup_deps(journal: &Path) -> BackupWebDeps {
        BackupWebDeps::new(journal.to_path_buf())
    }

    fn setup_test_journal() -> (tempfile::TempDir, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let payload = temp.path().join("journal-payload");
        fs::create_dir_all(payload.join("solstone/talent")).unwrap();
        fs::create_dir_all(payload.join("solstone/apps")).unwrap();
        fs::create_dir_all(payload.join("solstone/think/templates")).unwrap();
        fs::create_dir_all(temp.path().join("config")).unwrap();
        fs::write(
            temp.path().join("config/journal.json"),
            serde_json::json!({
                "identity": { "timezone": "UTC" },
                "providers": { "active": { "provider": "openai", "model": "fixture" } },
                "processing": { "history_confirmed": true }
            })
            .to_string(),
        )
        .unwrap();
        (temp, payload)
    }

    #[test]
    fn request_wait_keeps_early_stop_wakes_pending_receive_and_ends_on_close() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let stop = tokio::sync::Notify::new();
            stop.notify_one();
            assert!(
                tokio::time::timeout(
                    Duration::from_secs(1),
                    next_request_event(&stop, std::future::pending())
                )
                .await
                .unwrap()
                .is_none()
            );

            let mut waiting = Box::pin(next_request_event(&stop, std::future::pending()));
            let pending = std::future::poll_fn(|cx| {
                std::task::Poll::Ready(waiting.as_mut().poll(cx).is_pending())
            })
            .await;
            assert!(pending);
            stop.notify_one();
            assert!(
                tokio::time::timeout(Duration::from_secs(1), waiting)
                    .await
                    .unwrap()
                    .is_none()
            );

            let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
            drop(sender);
            assert!(
                tokio::time::timeout(
                    Duration::from_secs(1),
                    next_request_event(&stop, receiver.recv())
                )
                .await
                .unwrap()
                .is_none()
            );

            stop.notify_one();
            let event = solstone_core_callosum::CallosumReceiveEvent::Continuity {
                generation: 1,
                epoch: 1,
                phase: solstone_core_callosum::CallosumConnectionPhase::Connected,
            };
            assert!(
                next_request_event(&stop, std::future::ready(Some(event)))
                    .await
                    .is_none()
            );
        });
    }

    #[test]
    fn idle_request_subscriber_joins_on_owner_stop_and_failed_checkpoint() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        for checkpoint_failure in [false, true] {
            let (temp, payload) = setup_test_journal();
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .unwrap();
            let bus = runtime
                .block_on(solstone_core_callosum::CallosumSocketServer::bind(
                    temp.path().join("health/callosum.sock"),
                ))
                .unwrap();
            let host = ForegroundProcessingHost::open_with_executor(
                temp.path(),
                &payload,
                ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
                Arc::new(StubGenerateExecutor),
                backup_deps(temp.path()),
            )
            .unwrap();
            host.stop_discovery_for_test();
            // No Sense or schedule worker can supply the wake in this test.
            host.spawn_request_subscription().unwrap();
            if checkpoint_failure {
                host.failed.store(true, Ordering::Release);
                assert!((host.cancelled)());
            } else {
                host.request_stop();
            }
            let request = host.request_handle.lock().unwrap().take().unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            while !request.is_finished() {
                assert!(Instant::now() < deadline, "idle subscriber did not wake");
                std::thread::park_timeout(Duration::from_millis(10));
            }
            request.join().unwrap();
            let shutdown = host.shutdown();
            if checkpoint_failure {
                assert!(shutdown.is_err(), "a failed checkpoint stays a failure");
                // All real workers have joined. Clear only the injected failure
                // so this test releases the retained owner for the next case.
                host.failed.store(false, Ordering::Release);
                host.shutdown().unwrap();
            } else {
                shutdown.unwrap();
            }
            runtime.block_on(bus.stop());
        }
    }

    #[test]
    fn running_uses_report_what_the_cortex_boundary_is_running() {
        let running = RunningUses::default();
        let mut request = CortexRequest::new("prompt", "sense");
        request.config.insert("provider".into(), json!("google"));
        let guard = running.begin("use-1", &request);
        let status = running.status().unwrap();
        assert_eq!(status["running_uses"], 1);
        assert_eq!(status["uses"][0]["use_id"], "use-1");
        assert_eq!(status["uses"][0]["name"], "sense");
        assert_eq!(status["uses"][0]["provider"], "google");
        drop(guard);
        let status = running.status().unwrap();
        assert_eq!(status["running_uses"], 0);
        assert_eq!(status["uses"], json!([]));
    }

    #[test]
    fn the_runtime_publishes_its_status_while_it_runs_and_not_after_stop() {
        use solstone_core_callosum::{
            CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
        };
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let socket = temp.path().join("health/callosum.sock");
        fs::create_dir_all(socket.parent().unwrap()).unwrap();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let bus = runtime
            .block_on(solstone_core_callosum::CallosumSocketServer::bind(&socket))
            .unwrap();
        let mut observer = runtime.block_on(async {
            let mut observer = CallosumSocketConnection::new(&socket, Map::new());
            observer.start();
            tokio::time::timeout(Duration::from_secs(20), async {
                loop {
                    match observer.next_event().await {
                        Some(CallosumReceiveEvent::Continuity {
                            phase: CallosumConnectionPhase::Connected,
                            ..
                        }) => {
                            assert!(
                                observer.emit(
                                    "supervisor",
                                    "subscriber-ready",
                                    Map::from_iter([(
                                        "ref".into(),
                                        json!("foreground-status-observer"),
                                    )]),
                                ),
                                "status observer readiness emission is accepted"
                            );
                        }
                        Some(CallosumReceiveEvent::Envelope { envelope, .. })
                            if envelope.tract == "supervisor"
                                && envelope.event == "subscriber-ready"
                                && envelope.extra.get("ref")
                                    == Some(&json!("foreground-status-observer")) =>
                        {
                            break;
                        }
                        None => panic!("status observer closed before readiness"),
                        _ => {}
                    }
                }
            })
            .await
            .expect("status observer readiness within the existing bound");
            observer
        });
        let mut host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();
        host.discovery
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .shutdown_checked()
            .unwrap();
        host.start_workers().unwrap();
        let (supervisor, cortex) = runtime.block_on(async {
            let mut supervisor = None;
            let mut cortex = None;
            let _ = tokio::time::timeout(Duration::from_secs(20), async {
                while supervisor.is_none() || cortex.is_none() {
                    match observer.next_event().await {
                        Some(CallosumReceiveEvent::Envelope { envelope, .. })
                            if envelope.event == "status" =>
                        {
                            match envelope.tract.as_str() {
                                "supervisor" => supervisor = Some(envelope.extra),
                                "cortex" => cortex = Some(envelope.extra),
                                _ => {}
                            }
                        }
                        Some(_) => {}
                        None => break,
                    }
                }
            })
            .await;
            (supervisor, cortex)
        });
        let supervisor = supervisor.unwrap_or_else(|| {
            panic!(
                "the runtime publishes its status; cortex={cortex:?}; history={:?}; generation={}; stop={}; failed={}; root_binding={:?}; pending_restore={:?}",
                host.queue().history(),
                host.generation,
                host.stop.load(Ordering::SeqCst),
                host.failed.load(Ordering::SeqCst),
                host.root.revalidate_canonical_binding(),
                solstone_core_journal_io::whole_journal_restore::read_whole_journal_restore(temp.path()),
            )
        });
        let services = supervisor["services"].as_array().unwrap();
        assert_eq!(
            services.len(),
            1,
            "the runtime is the one service: {services:?}"
        );
        assert_eq!(services[0]["name"], "supervisor");
        assert_eq!(services[0]["pid"], std::process::id());
        assert_eq!(supervisor["crashed"], json!([]));
        assert!(supervisor["queues"].is_object());
        assert!(supervisor["schedules"].is_array());
        let cortex = cortex.expect("the runtime publishes what it is thinking");
        assert_eq!(cortex["running_uses"], 0);
        assert_eq!(cortex["uses"], json!([]));

        host.shutdown().unwrap();
        let shutdown_returned_at = now_ms();
        let mut after_stop_envelope = None;
        let mut buffered_pre_stop = None;
        let after_stop = runtime.block_on(async {
            tokio::time::timeout(STATUS_INTERVAL * 2, async {
                loop {
                    match observer.next_event().await {
                        Some(CallosumReceiveEvent::Envelope { envelope, .. })
                            if envelope.event == "status" =>
                        {
                            // Arrival may follow Stop even when publication preceded it.
                            // Missing publication time cannot establish a buffered event.
                            if envelope.ts.is_none_or(|ts| ts >= shutdown_returned_at) {
                                after_stop_envelope = Some(envelope);
                                return true;
                            }
                            buffered_pre_stop = Some(envelope);
                        }
                        Some(_) => {}
                        None => return false,
                    }
                }
            })
            .await
            .unwrap_or(false)
        });
        assert!(
            !after_stop,
            "a stopped runtime publishes no status; observed={after_stop_envelope:?}; shutdown_returned_at={shutdown_returned_at}; buffered_pre_stop={buffered_pre_stop:?}"
        );
        runtime.block_on(observer.stop());
        runtime.block_on(bus.stop());
    }

    #[test]
    fn schedule_check_submits_cadence_and_records_outcome_without_writing_cadence_timestamp() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let start_time = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            start_time,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();

        let check_time = ScheduleNow::in_zone(
            "2026-10-17T12:05:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let report = host.check_schedule(check_time).unwrap();
        assert!(
            report.submitted.contains(&"cadence".to_string()),
            "cadence entry should be submitted at 12:05"
        );
        wait_for_file(&temp.path().join("health/scheduler.json"));
        host.shutdown().unwrap();

        // A no-input twin writes no segment output and no health/cadence.json timestamp
        assert!(
            !temp.path().join("health/cadence.json").exists(),
            "health/cadence.json must not be written by host or no-input cadence"
        );

        // The scheduler state still records that command's outcome in health/scheduler.json
        assert!(
            temp.path().join("health/scheduler.json").exists(),
            "health/scheduler.json must exist"
        );
    }

    #[test]
    fn admitted_image_runs_depict_and_indexes_phrase_while_audio_phrase_is_absent() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        fs::write(
            payload.join("solstone/talent/sense.md"),
            "{\n\"type\": \"generate\",\n\"schedule\": \"segment\",\n\"priority\": 1,\n\"output\": \"json\",\n\"max_output_tokens\": 1024\n}\n\nAnalyze segment\n",
        )
        .unwrap();
        let segment_dir = temp.path().join("chronicle/20261012/notes/120000_1");
        fs::create_dir_all(&segment_dir).unwrap();

        let image_path = segment_dir.join("depict.png");
        write_image(&image_path);

        let audio_path = segment_dir.join("audio.jsonl");
        fs::write(
            &audio_path,
            b"{}\n{\"start\":\"00:00:01\",\"text\":\"exclusive audio only phrase transcript\"}\n",
        )
        .unwrap();

        let now = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            now,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();

        assert_eq!(
            host.execute_worker_command(&[
                "think".into(),
                "--sense-batch".into(),
                "--day".into(),
                "20261012".into(),
            ]),
            0,
            "the maintained Sense batch caller must execute on eligible input"
        );

        let depict_output = segment_dir.join("depict.jsonl");
        assert!(
            depict_output.exists(),
            "depict.jsonl must be written for admitted image"
        );
        let depict_content = fs::read_to_string(&depict_output).unwrap();
        assert!(
            depict_content.contains("foreground summary phrase"),
            "depict output must contain foreground summary phrase"
        );

        let think_res = host.execute_worker_command(&[
            "think".into(),
            "--day".into(),
            "20261012".into(),
            "--segment".into(),
            "120000_1".into(),
            "--stream".into(),
            "notes".into(),
        ]);
        assert_eq!(think_res, 0, "segment think command must succeed");

        let activity_path = segment_dir.join("talents/activity.md");
        assert!(
            activity_path.exists(),
            "talents/activity.md must exist after segment think"
        );
        let activity_content = fs::read_to_string(&activity_path).unwrap();
        assert!(
            activity_content.contains("foreground summary phrase"),
            "activity.md must contain foreground summary phrase"
        );

        solstone_core_indexer_store::scan::scan_journal(temp.path(), true).unwrap();

        let conn = solstone_core_indexer_store::open_index_reader(temp.path()).unwrap();
        let mut stmt = conn
            .prepare("SELECT content, path FROM chunks WHERE content MATCH ?")
            .unwrap();
        let rows = stmt
            .query_map(["\"foreground summary phrase\""], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert!(
            !rows.is_empty(),
            "index must contain an entry for foreground summary phrase"
        );
        assert!(
            rows.iter()
                .any(|(_content, path)| path.contains("120000_1")),
            "indexed row path must contain the source segment identity 120000_1"
        );

        // A phrase that exists only in an audio.jsonl transcript is absent from depict's chunks
        let mut audio_stmt = conn
            .prepare("SELECT content FROM chunks WHERE content MATCH ?")
            .unwrap();
        let audio_rows = audio_stmt
            .query_map(["\"exclusive audio only phrase transcript\""], |row| {
                row.get::<_, String>(0)
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert!(
            audio_rows.is_empty(),
            "phrase that exists only in audio.jsonl must be absent from depict index"
        );
    }

    #[test]
    fn automatic_refusals_wait_for_each_deadline() {
        use solstone_core_format::content::segment_items as items;
        use solstone_core_import_sources::{attachment::SenseAttachmentFailure, email_attachment};
        let (root, _) = setup_test_journal();
        let journal = root.path();
        let dir = journal.join("chronicle/20261012/import.email/120000_1");
        let id = "a".repeat(64);
        let item = dir.join("items").join(&id);
        fs::create_dir_all(&item).unwrap();
        fs::write(dir.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        fs::write(
            item.join(items::INPUT_FILE),
            r#"{"name":"a.jpg","mime":"image/jpeg","keep_original":false}"#,
        )
        .unwrap();
        let path = dir.join(format!("att_{id}.jpg"));
        fs::write(&path, b"synthetic").unwrap();
        let calls = std::cell::Cell::new(0);
        let pass = |now| {
            let pending = items::pending_raw_attachments(&dir);
            for file in pending.unread.iter().chain(&pending.waiting) {
                if attachment_due(journal, file, now) {
                    email_attachment::process_raw_email_attachment_with(
                        journal,
                        &file.path,
                        now,
                        &|_, _, _| {
                            calls.set(calls.get() + 1);
                            Err(SenseAttachmentFailure::VisionRefused)
                        },
                        &|_, _| panic!("unexpected publication"),
                    )
                    .unwrap();
                }
            }
        };
        for (index, minute) in [0, 1, 3, 7, 15, 31, 63].into_iter().enumerate() {
            if index != 0 {
                pass(60 * minute - 1);
                assert_eq!(calls.get(), index);
                assert!(path.is_file());
            }
            pass(60 * minute);
            for _ in 0..7 {
                pass(60 * minute + 1);
            }
            assert_eq!(calls.get(), index + 1);
        }
        assert!(!path.exists());
        assert_eq!(
            items::read_state(&dir, &id).unwrap().reason.as_deref(),
            Some("vision_refused")
        );
    }

    #[test]
    fn foreground_honors_attachment_waits_and_finishes_cleanup() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let root = temp.path();
        let dir = root.join("chronicle/20261012/import.email/120000_1");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("conversation_transcript.jsonl"), "{}\n").unwrap();
        let stage = |digit: &str, state: serde_json::Value| {
            let id = digit.repeat(64);
            let item = dir.join("items").join(&id);
            fs::create_dir_all(&item).unwrap();
            fs::write(item.join("state.json"), state.to_string()).unwrap();
            let raw = dir.join(format!("att_{id}.txt"));
            fs::write(&raw, b"synthetic attachment").unwrap();
            raw
        };
        let wait = |count| {
            serde_json::json!({"state":"pending","settled":false,
            "wait":"transient","vision_refusals":count,"retry_after":4102444800_i64})
        };
        let first = stage("a", wait(1));
        let last = stage("b", wait(6));
        let clean = stage(
            "c",
            serde_json::json!({"state":"failed","settled":true,"keep_original":false}),
        );
        let pdf = stage(
            "d",
            serde_json::json!({"state":"pending","settled":false,
            "wait":"reader","pdf_worker_missing":true,"retry_after":4102444800_i64}),
        );
        let actual_pdf = pdf.with_extension("pdf");
        fs::rename(pdf, &actual_pdf).unwrap();
        let pdf = actual_pdf;
        let wake = stage(
            "e",
            serde_json::json!({"state":"pending","settled":false,
            "wait":"blocked","thinking_off":true,"retry_after":4102444800_i64}),
        );
        let host = open_stub(root, &payload);
        for _ in 0..7 {
            host.run_sense_pass().unwrap();
        }
        for path in [&first, &last, &pdf] {
            let id = &path.file_name().unwrap().to_str().unwrap()[4..68];
            assert_eq!(
                solstone_core_format::content::segment_items::read_state(&dir, id)
                    .unwrap()
                    .retry_after,
                Some(4102444800)
            );
            assert!(path.is_file());
        }
        assert!(!clean.exists());
        assert!(solstone_core_format::content::segment_items::raw_attachment_is_complete(&wake));
        assert_eq!(
            solstone_core_sense::batch::scan_unprocessed(
                root,
                dir.parent().unwrap().parent().unwrap(),
                None,
                None,
                None
            )
            .unwrap()
            .len(),
            3
        );
        let command = ["think", "--sense-batch", "--day", "20261012"].map(str::to_owned);
        assert_eq!(host.execute_test_worker(&command, "automatic-test"), 0);
        assert!(last.is_file());
        let _ = host.execute_test_worker(&command, "owner-think-test");
        assert!(solstone_core_format::content::segment_items::raw_attachment_is_complete(&last));

        for (stream, parent) in [
            ("import.facebook".into(), "social_transcript.md"),
            (
                "import.facebook_messenger.0123456789ab".into(),
                "conversation_transcript.jsonl",
            ),
            (format!("import.bluesky.{}", "a".repeat(64)), "social.json"),
        ] {
            let seg = root
                .join("chronicle/20261012")
                .join(stream)
                .join("120000_1");
            let id = "9".repeat(64);
            let item = seg.join("items").join(&id);
            fs::create_dir_all(&item).unwrap();
            fs::write(seg.join(parent), "{}").unwrap();
            fs::write(item.join("state.json"),r#"{"state":"pending","settled":false,"wait":"blocked","thinking_off":true,"retry_after":4102444800}"#).unwrap();
            let raw = seg.join(format!("att_{id}.txt"));
            fs::write(&raw, b"synthetic").unwrap();
            host.run_sense_pass().unwrap();
            assert!(solstone_core_format::content::segment_items::raw_attachment_is_complete(&raw));
        }
    }

    #[test]
    fn cancel_leaves_paths_unchanged_while_uncancelled_writes_them() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let segment_dir = temp.path().join("chronicle/20261012/notes/120000_2");
        fs::create_dir_all(&segment_dir).unwrap();

        let image_path = segment_dir.join("depict.png");
        write_image(&image_path);

        let now = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            now,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();

        // 1. Cancel true leaves paths unchanged
        host.stop.store(true, Ordering::Release);
        host.run_sense_pass().unwrap();

        let depict_output = segment_dir.join("depict.jsonl");
        assert!(
            !depict_output.exists(),
            "depict.jsonl must not be written when cancelled"
        );

        // 2. Uncancelled twin writes them
        host.stop.store(false, Ordering::Release);
        host.run_sense_pass().unwrap();
        assert!(
            depict_output.exists(),
            "depict.jsonl must be written when uncancelled"
        );
    }

    #[test]
    fn missing_sense_json_exits_early_and_leaves_seeded_cadence_timestamp_unchanged() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let segment_dir = temp.path().join("chronicle/20261012/notes/120000_3");
        fs::create_dir_all(&segment_dir).unwrap();

        // Seed health/cadence.json with a timestamp
        fs::create_dir_all(temp.path().join("health")).unwrap();
        let cadence_path = temp.path().join("health/cadence.json");
        let seeded = serde_json::json!({
            "talents": {
                "schedule": 1700000000
            }
        });
        fs::write(&cadence_path, seeded.to_string()).unwrap();

        let now = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            now,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();

        // Submit segment think command where sense.json does NOT exist
        let _ = host.execute_worker_command(&[
            "think".into(),
            "--day".into(),
            "20261012".into(),
            "--segment".into(),
            "120000_3".into(),
            "--stream".into(),
            "notes".into(),
        ]);

        // A later talent (e.g. schedule.jsonl) is not published
        assert!(
            !segment_dir.join("schedule.jsonl").exists(),
            "later talent schedule.jsonl must not be published when sense.json is missing"
        );

        // Seeded health/cadence.json timestamp stays put
        let current_cadence: Value =
            serde_json::from_str(&fs::read_to_string(&cadence_path).unwrap()).unwrap();
        assert_eq!(
            current_cadence["talents"]["schedule"], 1700000000,
            "seeded cadence timestamp must remain unchanged"
        );
    }

    #[test]
    fn unbound_retry_permission_cannot_publish_or_consume() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let segment = temp.path().join("chronicle/20261012/notes/120000_4");
        fs::create_dir_all(&segment).unwrap();
        write_image(&segment.join("depict.png"));
        let unit = Unit::Raw {
            day: "20261012".into(),
            stream: "notes".into(),
            segment: "120000_4".into(),
            handler: "depict".into(),
            output: "depict.jsonl".into(),
            direct: false,
        };
        work_retry::observe_held(temp.path(), &unit, "generate-wire-failed", "unbound-input")
            .unwrap();
        work_retry::request(temp.path(), &unit).unwrap();
        let id = unit.id().unwrap();
        let record = work_retry::read(temp.path(), &id).unwrap().unwrap();
        let permission = record.permission("unbound-input", &[]).unwrap();
        let ledger = temp
            .path()
            .join("health/work-retry")
            .join(format!("{id}.json"));
        let before = fs::read(&ledger).unwrap();
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            ScheduleNow::in_zone(
                "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
                jiff::tz::TimeZone::UTC,
            ),
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();
        assert_ne!(
            host.execute_worker_command(&[
                "think".into(),
                "--day".into(),
                "20261012".into(),
                "--retry-unit".into(),
                id,
                "--retry-cause".into(),
                permission.cause,
            ]),
            0
        );
        assert!(!segment.join("depict.jsonl").exists());
        assert_eq!(fs::read(ledger).unwrap(), before);
    }

    #[test]
    fn direct_describe_stays_held_and_ordinary_daily_think_is_admitted() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let segment_dir = temp.path().join("chronicle/20261012/notes/120000_5");
        fs::create_dir_all(&segment_dir).unwrap();

        let unit = Unit::Raw {
            day: "20261012".into(),
            stream: "notes".into(),
            segment: "120000_5".into(),
            handler: "describe".into(),
            output: "describe.jsonl".into(),
            direct: false,
        };
        let id = unit.id().unwrap();
        work_retry::observe_held(temp.path(), &unit, "generate-wire-failed", "sample.png").unwrap();

        let now = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            now,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();

        // Submit describe command - should be held (exit code non-zero)
        let describe_res = host.execute_worker_command(&["describe".into(), "sample.png".into()]);
        assert_ne!(
            describe_res, 0,
            "describe command must exit with non-zero code"
        );

        // Ordinary daily thinking uses the shared parser/executor. Missing
        // media retry consent remains held independently.
        let daily_res =
            host.execute_worker_command(&["think".into(), "--day".into(), "20261012".into()]);
        assert_eq!(daily_res, 0, "ordinary daily thinking is supported");

        // The retry record is still held
        let record = work_retry::read(temp.path(), &id).unwrap().unwrap();
        assert!(record.held, "retry record must remain held");
    }

    #[test]
    fn retry_raw_unit_depict_executes_in_foreground_host_and_clears_permission() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let segment_dir = temp.path().join("chronicle/20261012/notes/120000_6");
        fs::create_dir_all(&segment_dir).unwrap();
        let image_path = segment_dir.join("depict.png");
        write_image(&image_path);

        let unit = Unit::Raw {
            day: "20261012".into(),
            stream: "notes".into(),
            segment: "120000_6".into(),
            handler: "depict".into(),
            output: "depict.jsonl".into(),
            direct: false,
        };
        let id = unit.id().unwrap();

        let depict_output = segment_dir.join("depict.jsonl");
        let header = serde_json::json!({
            "raw": "depict.png",
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "failed",
                "handler": "depict",
                "reason_code": "generate-wire-failed",
                "attempts": 3,
            }
        });
        fs::write(&depict_output, format!("{header}\n")).unwrap();

        let evidence =
            solstone_core_system::work_retry::raw::inspect_output(temp.path(), &depict_output)
                .unwrap()
                .unwrap();
        solstone_core_system::work_retry::raw::observe(temp.path(), &evidence).unwrap();
        let record = work_retry::read(temp.path(), &id).unwrap().unwrap();
        assert!(record.held, "retry record must be held");

        work_retry::request(temp.path(), &unit).unwrap();
        let perm = work_retry::read(temp.path(), &id)
            .unwrap()
            .unwrap()
            .permission(&evidence.input, &[])
            .expect("retry permission must be granted");

        let now = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            now,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();

        let exit_code = host.execute_worker_command(&[
            "think".into(),
            "--day".into(),
            "20261012".into(),
            "--retry-unit".into(),
            id.clone(),
            "--retry-cause".into(),
            perm.cause.clone(),
        ]);
        assert_eq!(exit_code, 0, "worker retry depict command must exit with 0");

        assert!(depict_output.exists(), "depict.jsonl must exist");
        let content = fs::read_to_string(&depict_output).unwrap();
        assert!(
            content.contains("foreground summary phrase"),
            "depict.jsonl must contain foreground summary phrase"
        );

        let post_record = work_retry::read(temp.path(), &id).unwrap().unwrap();
        assert!(
            !post_record.held,
            "retry record must not be held after finish"
        );
        assert!(
            post_record.permission(&evidence.input, &[]).is_none(),
            "permission must be gone after finish"
        );

        // Run identical command a second time
        let second_exit = host.execute_worker_command(&[
            "think".into(),
            "--day".into(),
            "20261012".into(),
            "--retry-unit".into(),
            id.clone(),
            "--retry-cause".into(),
            perm.cause.clone(),
        ]);
        assert_ne!(
            second_exit, 0,
            "second retry attempt must not finish successfully"
        );
        let second_content = fs::read_to_string(&depict_output).unwrap();
        assert_eq!(
            content, second_content,
            "output bytes must not be rewritten on second run"
        );
    }

    #[test]
    fn retry_raw_unit_describe_stays_held_in_foreground_host() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let segment_dir = temp.path().join("chronicle/20261012/notes/120000_7");
        fs::create_dir_all(&segment_dir).unwrap();
        let image_path = segment_dir.join("sample.png");
        write_image(&image_path);

        let unit = Unit::Raw {
            day: "20261012".into(),
            stream: "notes".into(),
            segment: "120000_7".into(),
            handler: "describe".into(),
            output: "describe.jsonl".into(),
            direct: false,
        };
        let id = unit.id().unwrap();

        work_retry::observe_held(temp.path(), &unit, "generate-wire-failed", "sample.png").unwrap();
        let record = work_retry::read(temp.path(), &id).unwrap().unwrap();
        assert!(record.held, "retry record must be held");

        work_retry::request(temp.path(), &unit).unwrap();
        let perm = work_retry::read(temp.path(), &id)
            .unwrap()
            .unwrap()
            .permission("sample.png", &[])
            .expect("retry permission must be granted");

        let now = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            now,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();

        let exit_code = host.execute_worker_command(&[
            "think".into(),
            "--day".into(),
            "20261012".into(),
            "--retry-unit".into(),
            id.clone(),
            "--retry-cause".into(),
            perm.cause.clone(),
        ]);
        assert_ne!(exit_code, 0, "describe retry command must exit non-zero");

        let describe_output = segment_dir.join("describe.jsonl");
        assert!(!describe_output.exists(), "describe.jsonl must not exist");

        let post_record = work_retry::read(temp.path(), &id).unwrap().unwrap();
        assert!(post_record.held, "retry record must remain held");
    }

    #[test]
    fn missing_daily_retry_permission_stays_refused() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let now = ScheduleNow::in_zone(
            "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
            jiff::tz::TimeZone::UTC,
        );
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            now,
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();
        let id = "0000000000000000000000000000000000000000000000000000000000000000";
        let exit_code = host.execute_worker_command(&[
            "think".into(),
            "--day".into(),
            "20261012".into(),
            "--retry-unit".into(),
            id.into(),
            "--retry-cause".into(),
            "owner:unused".into(),
        ]);
        assert_ne!(exit_code, 0);
        assert!(work_retry::read(temp.path(), id).unwrap().is_none());
        let health_dir = temp.path().join("chronicle/20261012/health");
        let oplogs = if health_dir.exists() {
            fs::read_dir(&health_dir)
                .unwrap()
                .filter_map(|entry| entry.ok())
                .filter(|entry| {
                    let name = entry.file_name().to_string_lossy().to_string();
                    name.contains("oplog") || name.contains("think")
                })
                .count()
        } else {
            0
        };
        assert_eq!(oplogs, 0);
    }
    fn wait_for_file(path: &Path) {
        let deadline = std::time::Instant::now() + Duration::from_secs(8);
        while !path.is_file() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(
            path.is_file(),
            "automatic publication missing: {}",
            path.display()
        );
    }

    #[test]
    fn sense_worker_processes_new_input_after_its_initial_batch() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let bus = runtime
            .block_on(solstone_core_callosum::CallosumSocketServer::bind(
                temp.path().join("health/callosum.sock"),
            ))
            .unwrap();
        let first = temp
            .path()
            .join("chronicle/20261012/notes/120000_1/depict.png");
        fs::create_dir_all(first.parent().unwrap()).unwrap();
        write_image(&first);
        let mut host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            Arc::new(StubGenerateExecutor),
            backup_deps(temp.path()),
        )
        .unwrap();
        // Isolate the Sense loop: discovery must not supply a second execution.
        host.discovery
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .shutdown_checked()
            .unwrap();
        host.start_workers().unwrap();
        wait_for_file(&first.with_extension("jsonl"));
        let second = temp
            .path()
            .join("chronicle/20261013/notes/120000_2/depict.png");
        fs::create_dir_all(second.parent().unwrap()).unwrap();
        write_image(&second);
        wait_for_file(&second.with_extension("jsonl"));
        host.shutdown().unwrap();
        assert!(host.sense_handle.lock().unwrap().is_none());
        assert!(host.schedule_handle.lock().unwrap().is_none());
        runtime.block_on(bus.stop());
    }

    #[test]
    fn image_waits_for_accepted_identical_custody_before_generate() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let image = temp
            .path()
            .join("chronicle/20261012/notes/120000_1/depict.png");
        fs::create_dir_all(image.parent().unwrap()).unwrap();
        fs::write(&image, TINY_PNG).unwrap();
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = Arc::clone(&calls);
        let executor = move |request: &GenerateRequest| {
            count.fetch_add(1, Ordering::SeqCst);
            StubGenerateExecutor.execute(request)
        };
        let host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            Arc::new(executor),
            backup_deps(temp.path()),
        )
        .unwrap();
        host.run_sense_pass().unwrap();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            0,
            "pre-receipt bytes cannot enter Generate"
        );
        assert!(!image.with_extension("jsonl").exists());
        write_image(&image);
        let mut changed = TINY_PNG.to_vec();
        changed[30] ^= 1;
        fs::write(&image, changed).unwrap();
        host.run_sense_pass().unwrap();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            0,
            "a different hash cannot borrow the accepted receipt"
        );
        assert!(!image.with_extension("jsonl").exists());
        fs::write(&image, TINY_PNG).unwrap();
        host.run_sense_pass().unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(image.with_extension("jsonl").is_file());
        host.shutdown().unwrap();
    }

    #[test]
    fn stop_signals_held_generate_and_keeps_root_until_actual_worker_join() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = setup_test_journal();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let bus = runtime
            .block_on(solstone_core_callosum::CallosumSocketServer::bind(
                temp.path().join("health/callosum.sock"),
            ))
            .unwrap();
        let image = temp
            .path()
            .join("chronicle/20261012/notes/120000_1/depict.png");
        fs::create_dir_all(image.parent().unwrap()).unwrap();
        write_image(&image);
        let (entered_send, entered) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel();
        let released = Mutex::new(released);
        let executor = move |request: &GenerateRequest| {
            entered_send.send(()).unwrap();
            released.lock().unwrap().recv().unwrap();
            StubGenerateExecutor.execute(request)
        };
        let mut host = ForegroundProcessingHost::open_with_executor(
            temp.path(),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            Arc::new(executor),
            backup_deps(temp.path()),
        )
        .unwrap();
        host.discovery
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .shutdown_checked()
            .unwrap();
        let root = Arc::downgrade(&host.root);
        let stop = Arc::clone(&host.stop);
        host.start_workers().unwrap();
        entered.recv_timeout(Duration::from_secs(5)).unwrap();
        // This is the native early Stop token, signalled without the host mutex.
        stop.store(true, Ordering::Release);
        let (drained_send, drained) = std::sync::mpsc::channel();
        let retirement = std::thread::spawn(move || {
            let result = host.shutdown();
            drained_send.send(result).unwrap();
        });
        assert!(drained.recv_timeout(Duration::from_millis(50)).is_err());
        assert!(root.upgrade().is_some());
        assert!(!image.with_extension("jsonl").exists());
        release.send(()).unwrap();
        drained
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        retirement.join().unwrap();
        assert!(!image.with_extension("jsonl").exists());
        assert!(
            root.upgrade().is_none(),
            "original root may drop only after actual drain"
        );
        runtime.block_on(bus.stop());
    }

    const OCR_GAP_DETAIL: &str = crate::screen_ocr::PINNED_MODELS_DETAIL;

    fn corpus(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../core/fixtures/describe_corpus")
            .join(name)
    }

    fn probe_mp4() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../../core/crates/solstone-core-describe/tests/fixtures/delayed_video_probe_screen.mp4",
        )
    }

    fn segment_dir(journal: &Path, name: &str) -> PathBuf {
        let path = journal.join("chronicle/20261012/screen").join(name);
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn admit_copy(segment: &Path, source: &Path) -> PathBuf {
        let bytes = fs::read(source).unwrap();
        let path = segment.join(source.file_name().unwrap());
        write_admitted(&path, &bytes);
        path
    }

    fn context_for(path: &Path) -> solstone_core_sense::work::SegmentContext {
        let segment = path.parent().unwrap();
        let stream = segment.parent().unwrap();
        let day = stream.parent().unwrap();
        solstone_core_sense::work::SegmentContext {
            key: solstone_core_sense::work::SegmentKey {
                day: day.file_name().unwrap().to_str().unwrap().into(),
                stream: Some(stream.file_name().unwrap().to_str().unwrap().into()),
                segment: segment.file_name().unwrap().to_str().unwrap().into(),
            },
            cid: Some("fixture".into()),
            source: Some("screen".into()),
            batch: false,
            meta: None,
        }
    }

    fn open_stub(journal: &Path, payload: &Path) -> ForegroundProcessingHost {
        open_executor(journal, payload, Arc::new(StubGenerateExecutor))
    }

    fn open_executor(
        journal: &Path,
        payload: &Path,
        executor: Arc<dyn GenerateExecutor + Send + Sync>,
    ) -> ForegroundProcessingHost {
        ForegroundProcessingHost::open_with_executor(
            journal,
            payload,
            ScheduleNow::in_zone(
                "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
                jiff::tz::TimeZone::UTC,
            ),
            executor,
            backup_deps(journal),
        )
        .unwrap()
    }

    fn run_handler(host: &ForegroundProcessingHost, handler: &str, input: &Path) -> SenseJobResult {
        host.executor().execute(
            handler,
            input,
            &context_for(input),
            None,
            &AtomicBool::new(false),
        )
    }

    fn reset_describe_probes() -> (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) {
        let host = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let guard = super::DESCRIBE_TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        super::DESCRIBE_CANCEL_AT.store(0, Ordering::SeqCst);
        super::DESCRIBE_POLLS.store(0, Ordering::SeqCst);
        *super::DESCRIBE_AFTER_ENTRY
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = None;
        *super::TEST_DEPICT_DETECTION
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = None;
        (guard, host)
    }

    fn jsonl_rows(path: &Path) -> Vec<Value> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn assert_distinct_frames(path: &Path, at_least: usize) {
        let rows = jsonl_rows(path);
        assert!(
            rows[0]
                .get("_solstone_processing")
                .and_then(Value::as_object)
                .is_some(),
            "processing header missing: {rows:?}"
        );
        let mut seen = BTreeSet::new();
        for row in rows.iter().skip(1) {
            let id = row["frame_id"].as_u64().expect("frame_id");
            let timestamp = row["timestamp"].as_f64().expect("timestamp");
            seen.insert((id, timestamp.to_bits()));
        }
        assert!(seen.len() >= at_least, "frames: {seen:?}");
    }

    fn assert_no_screen_text(segment: &Path) {
        assert!(!segment.join("talents/screen_text.md").exists());
    }

    fn assert_no_index_hint(journal: &Path) {
        let status = solstone_core_indexer_store::todo::inspect(journal).unwrap();
        assert!(
            status.keys.is_empty(),
            "describe must not enqueue a success screen text: {:?}",
            status.keys
        );
    }

    fn ocr_sidecar(segment: &Path) -> Value {
        let mut paths = fs::read_dir(segment)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().unwrap().to_string_lossy();
                name.starts_with(".screen-ocr-v3-")
                    && name.ends_with(".json")
                    && !name.contains("folded")
            })
            .collect::<Vec<_>>();
        assert_eq!(paths.len(), 1, "{paths:?}");
        serde_json::from_slice(&fs::read(paths.remove(0)).unwrap()).unwrap()
    }

    fn generated_text(text: String) -> GenerateResponse {
        GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text,
            model: "stub-model".to_string(),
            usage: json!({}),
            finish_reason: "stop".to_string(),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        }))
    }

    struct MediaFrameExecutor;
    impl GenerateExecutor for MediaFrameExecutor {
        fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            if request.context == "observe.describe.frame" {
                return Ok(generated_text(
                    json!({
                        "primary": "media",
                        "secondary": "none",
                        "overlap": false,
                        "visual_description": "kept screen description",
                        "density": "active",
                        "content_type": "writing",
                        "activity_summary": "foreground summary phrase",
                        "entities": [],
                        "facets": [],
                        "speculative_facet": null,
                        "meeting_detected": false,
                        "speakers": [],
                        "recommend": {"screen_record": false, "speaker_attribution": false},
                                                "topics": [],
                        "quotes": []
                    })
                    .to_string(),
                ));
            }
            GenerateExecutor::execute(&StubGenerateExecutor, request)
        }
    }

    struct BlockingProvider;
    impl GenerateExecutor for BlockingProvider {
        fn execute(&self, _request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            use solstone_core_generate::{RefusalReason, RefusedResponse};
            Ok(GenerateResponse::Refused(RefusedResponse {
                id: None,
                reason: RefusalReason::NoEngineConfigured,
                reason_code: None,
                retryable: false,
                blocking: true,
                reset_at_ms: None,
                provider: Some("fixture".into()),
                detail: "provider refused".into(),
            }))
        }
    }

    struct CancelAfterFirstGenerate;
    impl GenerateExecutor for CancelAfterFirstGenerate {
        fn execute(&self, request: &GenerateRequest) -> Result<GenerateResponse, ClientError> {
            let polls = super::DESCRIBE_POLLS.load(Ordering::SeqCst);
            super::DESCRIBE_CANCEL_AT.store(polls.saturating_add(1), Ordering::SeqCst);
            GenerateExecutor::execute(&StubGenerateExecutor, request)
        }
    }

    fn processing_header(state: &str, reason: &str) -> String {
        format!(
            "{}\n{{\"timestamp\":0.0,\"frame_id\":1}}\n",
            json!({
                "_solstone_processing": {
                    "schema": 1,
                    "state": state,
                    "reason_code": reason,
                    "handler": "describe",
                    "attempts": 1
                }
            })
        )
    }

    #[test]
    fn describe_history_requires_permission_and_import_is_admitted() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let config_path = temp.path().join("config/journal.json");
        let mut config: Value = serde_json::from_slice(&fs::read(&config_path).unwrap()).unwrap();
        config["processing"]["history_confirmed"] = json!(false);
        fs::write(&config_path, config.to_string()).unwrap();
        let policy = solstone_core_system::work_policy::WorkPolicy::read(temp.path()).unwrap();
        assert_eq!(
            policy.lane,
            solstone_core_system::work_policy::ThinkingLane::OwnKeys
        );
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = Arc::clone(&calls);
        let host = open_executor(
            temp.path(),
            &payload,
            Arc::new(move |request: &GenerateRequest| {
                count.fetch_add(1, Ordering::SeqCst);
                StubGenerateExecutor.execute(request)
            }),
        );
        let segment = segment_dir(temp.path(), "history-policy");
        let video = admit_copy(&segment, &probe_mp4());
        assert_eq!(run_handler(&host, "describe", &video), SenseJobResult::Hold);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(!video.with_extension("jsonl").exists());

        let mut executor = host.executor();
        Arc::get_mut(&mut executor).unwrap().admitted_priority = Some(WorkPriority {
            band: WorkBand::Import,
            source_time: 0,
        });
        assert_eq!(
            executor.execute(
                "describe",
                &video,
                &context_for(&video),
                None,
                &AtomicBool::new(false)
            ),
            SenseJobResult::Finished(0)
        );
        assert!(calls.load(Ordering::SeqCst) > 0);

        let confirmed_segment = segment_dir(temp.path(), "history-confirmed");
        let confirmed = admit_copy(&confirmed_segment, &probe_mp4());
        config["processing"]["history_confirmed"] = json!(true);
        fs::write(&config_path, config.to_string()).unwrap();
        assert_eq!(
            run_handler(&host, "describe", &confirmed),
            SenseJobResult::Finished(0)
        );
    }

    #[test]
    fn describe_rechecks_spending_permission_before_each_request() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let config_path = temp.path().join("config/journal.json");
        let path = config_path.clone();
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = Arc::clone(&calls);
        let host = open_executor(
            temp.path(),
            &payload,
            Arc::new(move |request: &GenerateRequest| {
                count.fetch_add(1, Ordering::SeqCst);
                let mut config: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                config["processing"]["history_confirmed"] = json!(false);
                fs::write(&path, config.to_string()).unwrap();
                StubGenerateExecutor.execute(request)
            }),
        );
        let segment = segment_dir(temp.path(), "revoke-history");
        let video = admit_copy(&segment, &corpus("mixed_vp8_screen.webm"));
        assert_ne!(
            run_handler(&host, "describe", &video),
            SenseJobResult::Finished(0)
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(!video.with_extension("jsonl").exists());
        assert_no_screen_text(&segment);
        assert_no_index_hint(temp.path());
    }

    #[test]
    fn callable_describe_binds_each_jobs_capture_metadata_to_requests_and_header() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let requests = Arc::new(Mutex::new(Vec::<GenerateRequest>::new()));
        let seen = Arc::clone(&requests);
        let host = open_executor(
            temp.path(),
            &payload,
            Arc::new(move |request: &GenerateRequest| {
                seen.lock().unwrap().push(request.clone());
                MediaFrameExecutor.execute(request)
            }),
        );
        for (index, meta) in [
            Some(json!({"platform":"ios","sources":["screencast"],"observer":"phone-one"})),
            Some(json!({"platform":"android","sources":["screencast","audio"],"observer":"phone-two"})),
            None,
        ].into_iter().enumerate() {
            requests.lock().unwrap().clear();
            let segment = segment_dir(temp.path(), &format!("capture-context-{index}"));
            let video = admit_copy(&segment, &probe_mp4());
            let original = fs::read(&video).unwrap();
            let mut context = context_for(&video);
            context.meta = meta.as_ref().map(|meta| meta.as_object().unwrap().clone());
            assert_eq!(
                host.executor().execute("describe", &video, &context, None, &AtomicBool::new(false)),
                SenseJobResult::Finished(0)
            );
            assert_eq!(fs::read(&video).unwrap(), original);
            let rows = jsonl_rows(&video.with_extension("jsonl"));
            for name in ["platform", "sources", "observer"] {
                assert_eq!(rows[0].get(name), meta.as_ref().and_then(|meta| meta.get(name)), "job {index} field {name}");
            }
            let phone = meta.as_ref().and_then(solstone_core_describe::phone::PhoneScreen::from_segment_meta);
            let captured = requests.lock().unwrap();
            let frames = captured.iter().filter(|request| request.context == "observe.describe.frame").collect::<Vec<_>>();
            assert!(!frames.is_empty());
            let expected = solstone_core_describe::request::request(0, 0, &[], "", phone);
            for frame in frames {
                assert_eq!(frame.contents.first(), expected.contents.first(), "job {index}");
                if let Some(phone) = phone {
                    assert!(frame.system_instruction.as_ref().unwrap().contains(&phone.describe_note()));
                }
            }
            let category = solstone_core_describe::categories::CATEGORIES_META.iter().find(|category| category.name == "media").unwrap();
            let extractions = captured.iter().filter(|request| request.context == category.context).collect::<Vec<_>>();
            assert!(!extractions.is_empty());
            let expected = solstone_core_describe::extraction::request(0, category, TINY_PNG, 0, &[], phone).unwrap();
            for extraction in extractions {
                assert_eq!(extraction.contents.first(), expected.contents.first(), "job {index}");
            }
        }
        host.shutdown().unwrap();
    }

    #[test]
    fn accepted_screen_videos_publish_rows_and_the_ocr_gap() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let host = open_stub(temp.path(), &payload);
        for (source, at_least) in [
            (corpus("mixed_vp8_screen.webm"), 2),
            (corpus("mixed_h264_screen.mov"), 2),
            (probe_mp4(), 1),
        ] {
            let segment = segment_dir(temp.path(), source.file_stem().unwrap().to_str().unwrap());
            let video = admit_copy(&segment, &source);
            let original = fs::read(&video).unwrap();
            assert_eq!(
                run_handler(&host, "describe", &video),
                SenseJobResult::Finished(0)
            );
            assert_eq!(fs::read(&video).unwrap(), original);
            let output = video.with_extension("jsonl");
            assert_distinct_frames(&output, at_least);
            assert!(solstone_core_sense::unfinished_output(&video, "describe").is_none());
            let again = fs::read(&output).unwrap();
            assert_eq!(
                run_handler(&host, "describe", &video),
                SenseJobResult::Finished(0)
            );
            assert_eq!(fs::read(&output).unwrap(), again);
            let sidecar = ocr_sidecar(&segment);
            assert_eq!(sidecar["detail"], OCR_GAP_DETAIL);
            assert!(
                sidecar["frames"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|frame| frame["error_code"] == "helper_unavailable")
            );
            assert_no_screen_text(&segment);
            assert_no_index_hint(temp.path());
        }
    }

    #[test]
    fn unfinished_output_keeps_failed_describe_unfinished() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let host = open_stub(temp.path(), &payload);
        for (name, state, reason, finished) in [
            ("analyzed", "analyzed", "ok", true),
            ("empty", "empty", "no_decodable_frames", true),
            ("failed", "failed", "corrupt_input", false),
        ] {
            let segment = segment_dir(temp.path(), name);
            let video = segment.join(format!("{name}.webm"));
            write_admitted(&video, b"eligibility");
            let output = video.with_extension("jsonl");
            let header = processing_header(state, reason);
            fs::write(&output, &header).unwrap();
            assert_eq!(
                solstone_core_sense::unfinished_output(&video, "describe").is_none(),
                finished,
                "{name}"
            );
            let before = fs::read(&output).unwrap();
            let result = run_handler(&host, "describe", &video);
            assert_eq!(
                result,
                if finished {
                    SenseJobResult::Finished(0)
                } else {
                    SenseJobResult::Finished(1)
                },
                "{name}"
            );
            assert_eq!(fs::read(&output).unwrap(), before, "{name}");
        }
    }

    #[test]
    fn malformed_decode_finishes_without_a_success_header() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let host = open_stub(temp.path(), &payload);
        let segment = segment_dir(temp.path(), "malformed");
        let video = admit_copy(&segment, &corpus("not_a_video_screen.webm"));
        let original = fs::read(&video).unwrap();
        assert_eq!(
            run_handler(&host, "describe", &video),
            SenseJobResult::Finished(1)
        );
        assert_eq!(fs::read(&video).unwrap(), original);
        let output = video.with_extension("jsonl");
        assert!(output.is_file());
        assert_eq!(
            jsonl_rows(&output)[0]["_solstone_processing"]["state"],
            "failed"
        );
        assert!(solstone_core_sense::unfinished_output(&video, "describe").is_some());
    }

    #[test]
    fn provider_refusal_does_not_promote() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let host = open_executor(temp.path(), &payload, Arc::new(BlockingProvider));
        let segment = segment_dir(temp.path(), "refused");
        let video = admit_copy(&segment, &probe_mp4());
        assert_eq!(
            run_handler(&host, "describe", &video),
            SenseJobResult::Finished(1)
        );
        assert!(!video.with_extension("jsonl").exists());
        assert_no_screen_text(&segment);
        assert_no_index_hint(temp.path());
    }

    #[test]
    fn detector_refusal_keeps_the_description() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let host = open_executor(temp.path(), &payload, Arc::new(MediaFrameExecutor));
        let segment = segment_dir(temp.path(), "detect");
        let video = admit_copy(&segment, &probe_mp4());
        assert_eq!(
            run_handler(&host, "describe", &video),
            SenseJobResult::Finished(0)
        );
        let rows = jsonl_rows(&video.with_extension("jsonl"));
        let row = &rows[1];
        assert_eq!(
            row["analysis"]["visual_description"],
            "kept screen description"
        );
        assert_eq!(row["detection_error"]["reason_code"], "rfdetr-unavailable");
        assert!(row.get("detections").is_none());
    }

    #[test]
    fn a_library_photo_from_the_owners_today_reads_while_older_history_is_paused() {
        use solstone_core_photos_library as photos;
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let journal = temp.path();
        let today = |zone: &str| {
            Timestamp::now()
                .to_zoned_datetime(jiff::tz::TimeZone::get(zone).unwrap())
                .date()
        };
        // These zones never share a date, so one is always unlike this computer's.
        let here = jiff::ZonedDateTime::now().date();
        let zone = ["Pacific/Pago_Pago", "Pacific/Kiritimati"]
            .into_iter()
            .find(|zone| today(zone) != here)
            .unwrap();
        let days = [today(zone).yesterday().unwrap(), today(zone)];

        let album = serde_json::json!({
            "id": "captured", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me",
        });
        let saved = serde_json::json!({
            "id": "saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0,
        });
        photos::scan_start(
            journal,
            "phone",
            "Phone",
            "iphone",
            "authorized",
            days.len(),
            serde_json::from_value(serde_json::json!([album, saved])).unwrap(),
        )
        .unwrap();
        let rows: Vec<_> = days
            .iter()
            .map(|day| {
                serde_json::json!({
                    "id": day.to_string(),
                    "captured_at": format!("{day}T12:00:00Z"),
                    "media_type": "photo",
                    "albums": [album],
                })
            })
            .collect();
        photos::scan_batch(
            journal,
            "phone",
            0,
            serde_json::from_value(rows.into()).unwrap(),
            None,
        )
        .unwrap();
        photos::scan_finish(journal, "phone", None, None, None, None).unwrap();
        photos::choose_range(journal, &photos::types::RangeSpec::Preset("all".into())).unwrap();
        let [yesterday, today] = days.map(|expected| {
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
                .encode_image(&image::RgbImage::from_pixel(
                    64,
                    48,
                    image::Rgb([90, 120, expected.day() as u8 * 8]),
                ))
                .unwrap();
            let photos::CopyIngestOutcome::Received {
                day,
                stream,
                segment,
                ..
            } = photos::receive_photo_copy(
                journal,
                "phone",
                &expected.to_string(),
                None,
                &jpeg,
                None,
            )
            .unwrap()
            else {
                panic!("expected custody");
            };
            assert_eq!(day, expected.strftime("%Y%m%d").to_string());
            journal
                .join("chronicle")
                .join(day)
                .join(stream)
                .join(segment)
                .join(solstone_core_format::content::LIBRARY_PHOTO_RAW)
        });

        let config = journal.join("config/journal.json");
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
        value["identity"]["timezone"] = zone.into();
        value["processing"]["backfill_paused"] = true.into();
        fs::write(&config, value.to_string()).unwrap();

        let host = open_stub(journal, &payload);
        assert_eq!(
            run_handler(&host, "depict", &yesterday),
            SenseJobResult::Hold
        );
        assert!(yesterday.is_file());
        assert_eq!(
            run_handler(&host, "depict", &today),
            SenseJobResult::Finished(0)
        );
        assert!(!today.exists());
    }

    #[test]
    fn cancel_during_decode_and_between_units_holds() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let segment = segment_dir(temp.path(), "decode-cancel");
        let video = admit_copy(&segment, &corpus("mixed_vp8_screen.webm"));
        super::DESCRIBE_CANCEL_AT.store(2, Ordering::SeqCst);
        let host = open_stub(temp.path(), &payload);
        assert_eq!(run_handler(&host, "describe", &video), SenseJobResult::Hold);
        assert!(!video.with_extension("jsonl").exists());
        assert_no_screen_text(&segment);
        assert_no_index_hint(temp.path());

        drop(host);
        super::DESCRIBE_CANCEL_AT.store(0, Ordering::SeqCst);
        super::DESCRIBE_POLLS.store(0, Ordering::SeqCst);
        let between = segment_dir(temp.path(), "between-units");
        let second = admit_copy(&between, &corpus("mixed_h264_screen.mov"));
        let host = open_executor(temp.path(), &payload, Arc::new(CancelAfterFirstGenerate));
        assert_eq!(
            run_handler(&host, "describe", &second),
            SenseJobResult::Hold
        );
        assert!(
            super::DESCRIBE_CANCEL_AT.load(Ordering::SeqCst) > 0,
            "the second case must enter Generate before cancellation"
        );
        assert!(!second.with_extension("jsonl").exists());
        assert_no_index_hint(temp.path());
    }

    #[test]
    fn replacement_after_entry_leaves_the_prior_output_and_the_twin_completes() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let prior = segment_dir(temp.path(), "replaced");
        let video = admit_copy(&prior, &corpus("mixed_vp8_screen.webm"));
        let output = video.with_extension("jsonl");
        let header = processing_header("failed", "analysis_failed");
        fs::write(&output, &header).unwrap();
        let video_path = video.clone();
        *super::DESCRIBE_AFTER_ENTRY
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(Box::new(move || {
            fs::write(&video_path, b"replaced-after-entry").unwrap();
        }));
        let host = open_stub(temp.path(), &payload);
        assert_eq!(run_handler(&host, "describe", &video), SenseJobResult::Hold);
        assert_eq!(fs::read_to_string(&output).unwrap(), header);
        assert_no_screen_text(&prior);
        assert_no_index_hint(temp.path());

        super::DESCRIBE_POLLS.store(0, Ordering::SeqCst);
        super::DESCRIBE_CANCEL_AT.store(0, Ordering::SeqCst);
        let twin_dir = segment_dir(temp.path(), "twin");
        let twin = admit_copy(&twin_dir, &corpus("mixed_vp8_screen.webm"));
        let original = fs::read(&twin).unwrap();
        assert_eq!(
            run_handler(&host, "describe", &twin),
            SenseJobResult::Finished(0)
        );
        assert_eq!(fs::read(&twin).unwrap(), original);
        assert_distinct_frames(&twin.with_extension("jsonl"), 2);
    }

    #[test]
    fn depict_still_records_detection_error_without_the_native_library() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let host = open_stub(temp.path(), &payload);
        let segment = segment_dir(temp.path(), "120001_1");
        let image = segment.join("depict.png");
        write_image(&image);
        assert_eq!(
            run_handler(&host, "depict", &image),
            SenseJobResult::Finished(0)
        );
        let rows = jsonl_rows(&image.with_extension("jsonl"));
        assert!(
            rows[1]["text"]
                .as_str()
                .unwrap()
                .contains("foreground summary phrase")
        );
        assert_eq!(
            rows[1]["detection_error"]["reason_code"],
            "rfdetr-unavailable"
        );
        assert!(rows[1].get("detections").is_none());
    }

    #[test]
    fn depict_records_detections_only_when_the_adapter_returns_some() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        *super::TEST_DEPICT_DETECTION
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(json!({
            "image": {"width": 1, "height": 1},
            "detections": [{"class_id": 85, "score": 0.8}]
        }));
        let host = open_stub(temp.path(), &payload);
        let segment = segment_dir(temp.path(), "120002_1");
        let image = segment.join("depict.png");
        write_image(&image);
        assert_eq!(
            run_handler(&host, "depict", &image),
            SenseJobResult::Finished(0)
        );
        let rows = jsonl_rows(&image.with_extension("jsonl"));
        assert!(
            rows[1]["text"]
                .as_str()
                .unwrap()
                .contains("foreground summary phrase")
        );
        assert!(rows[1].get("detection_error").is_none());
        assert_eq!(rows[1]["detections"]["objects"][0]["class_id"], 85);
    }

    #[cfg(feature = "rfdetr-native")]
    #[test]
    fn native_clock_png_detects_class_85() {
        let path = std::env::var("SOLSTONE_RFDETR_CLOCK_PNG").unwrap();
        let png = fs::read(path).unwrap();
        let value = solstone_core_depict::Detector::detect(
            &crate::rfdetr::RfdetrDetector::new(Path::new(".")),
            &png,
        )
        .unwrap()
        .expect("a real detection is Some");
        let detections = value["detections"].as_array().expect("detections");
        assert!(
            detections.iter().any(|detection| {
                detection["class_id"].as_i64() == Some(85)
                    && detection["score"].as_f64().is_some_and(|score| score > 0.5)
            }),
            "{value}"
        );
    }

    #[cfg(feature = "rfdetr-native")]
    #[test]
    fn native_blank_png_is_an_empty_detection_list() {
        let path = std::env::var("SOLSTONE_RFDETR_BLANK_PNG").unwrap();
        let png = fs::read(path).unwrap();
        let value = solstone_core_depict::Detector::detect(
            &crate::rfdetr::RfdetrDetector::new(Path::new(".")),
            &png,
        )
        .unwrap()
        .expect("an empty detection is Some, not None");
        assert!(value["detections"].as_array().unwrap().is_empty());
        assert!(value.get("detection_error").is_none());
    }

    #[cfg(feature = "rfdetr-native")]
    #[test]
    fn native_replacement_after_entry_leaves_the_prior_output() {
        let _probes = reset_describe_probes();
        let (temp, payload) = setup_test_journal();
        let prior = segment_dir(temp.path(), "native-replaced");
        let video = admit_copy(&prior, &corpus("mixed_vp8_screen.webm"));
        let output = video.with_extension("jsonl");
        let header = processing_header("failed", "analysis_failed");
        fs::write(&output, &header).unwrap();
        let video_path = video.clone();
        *super::DESCRIBE_AFTER_ENTRY
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(Box::new(move || {
            fs::write(&video_path, b"replaced-after-entry").unwrap();
        }));
        let host = open_stub(temp.path(), &payload);
        assert_eq!(run_handler(&host, "describe", &video), SenseJobResult::Hold);
        assert_eq!(fs::read_to_string(&output).unwrap(), header);
        let twin_dir = segment_dir(temp.path(), "native-twin");
        super::DESCRIBE_POLLS.store(0, Ordering::SeqCst);
        let twin = admit_copy(&twin_dir, &corpus("mixed_h264_screen.mov"));
        assert_eq!(
            run_handler(&host, "describe", &twin),
            SenseJobResult::Finished(0)
        );
        assert_distinct_frames(&twin.with_extension("jsonl"), 2);
    }
}

#[cfg(all(test, feature = "processing", feature = "full-tests"))]
mod processing_proofs {
    use super::*;
    use serde_json::json;
    use solstone_core_backup::Destination;
    use solstone_core_journal_io::operational_log::fold_oplogs;
    use solstone_core_maintenance::registry::routines;
    use solstone_core_maintenance::schedule_sync::{
        expected_entry, host_unscheduled, schedule_name,
    };
    use solstone_core_system::partition::canonical_journal_command;
    use solstone_core_system::work_retry::{self, Unit};

    #[test]
    fn saved_import_is_revoked_before_real_pending_queue_acceptance() {
        use solstone_core_import::saved_start::{
            SavedStartState, initialize_saved_start, saved_start_state,
        };
        use solstone_core_system::queue::SubmitOutcome;
        for scheduled in [false, true] {
            for launcher in [
                vec!["solstone", "journal"],
                vec!["solstone"],
                vec!["journal"],
                vec!["/native/solstone-core-journal"],
                vec!["/native/Solstone.EXE", "journal"],
            ] {
                let root = tempfile::tempdir().unwrap();
                let id = "20261029_120000";
                let source = root.path().join("imports").join(id).join("note.txt");
                fs::create_dir_all(source.parent().unwrap()).unwrap();
                fs::write(&source, b"saved note").unwrap();
                let mut metadata = json!({"import_id":id, "source_timestamp":id, "file_path":source,
            "source_hash":solstone_core_import::hash_source(&source).unwrap().as_str(), "file_size":10}).as_object().unwrap().clone();
                initialize_saved_start(&mut metadata, id).unwrap();
                solstone_core_import::write_import_metadata(root.path(), id, &metadata).unwrap();
                let queue = TaskQueue::with_callable_worker_and_admission(
                    TaskQueueOptions {
                        #[cfg(windows)]
                        read_file_grants: Vec::new(),
                        journal_root: root.path().to_path_buf(),
                        cap_resolver: Arc::new(DefaultCapResolver::default()),
                        process_state_probe: Arc::new(NoProcesses),
                        queue_sink: None,
                        process_sink: None,
                        ready: false,
                        before_deadline_commit: None,
                        child_environment: BTreeMap::new(),
                        task_binary: None,
                    },
                    Arc::new(|_, _| panic!("pending work must not execute")),
                    Arc::new(|_| true),
                    None,
                );
                let admission_journal = root.path().to_path_buf();
                queue
                    .install_submission_admission(Arc::new(move |command| {
                        solstone_core_import_host::call::revoke_saved_first_start_command(
                            command,
                            &admission_journal,
                        )
                        .is_ok()
                    }))
                    .unwrap();
                let mut command: Vec<String> =
                    launcher.iter().map(|part| (*part).to_owned()).collect();
                command.extend([
                    "importer".into(),
                    source.to_string_lossy().into_owned(),
                    id.into(),
                ]);
                let path = root.path().join("imports").join(id).join("import.json");
                let before = fs::read(&path).unwrap();
                if matches!(launcher[0], "solstone" | "journal") {
                    assert!(admit_command(root.path(), &command));
                }
                assert_eq!(fs::read(&path).unwrap(), before);
                let request = |reference: &str| {
                    BusTaskRequest::decode(
                        solstone_core_system::request::WireTaskRequest {
                            cmd: Some(command.clone()),
                            reference: Some(reference.into()),
                            ..Default::default()
                        },
                        reference,
                    )
                    .unwrap()
                };
                let submit = |reference: &str| {
                    if scheduled {
                        queue.submit(ExecutionRequest::Scheduled(
                            solstone_core_system::request::ScheduledRequest::new(
                                solstone_core_system::request::ScheduledArgv::from_wire(
                                    command.clone(),
                                )
                                .unwrap(),
                                reference,
                                "saved-import-test",
                            ),
                        ))
                    } else {
                        queue.submit(ExecutionRequest::Bus(request(reference)))
                    }
                };
                assert!(queue.admits_command(&command));
                assert_eq!(fs::read(&path).unwrap(), before);
                assert!(
                    queue
                        .install_submission_admission(Arc::new(|_| true))
                        .is_err()
                );
                assert_eq!(submit("first"), SubmitOutcome::Pending);
                let current = solstone_core_import::read_import_metadata(root.path(), id).unwrap();
                assert_eq!(saved_start_state(&current, id), SavedStartState::Consumed);
                assert!(!current.contains_key("attempt"));
                assert!(queue.contains_reference("first"));
                assert!(
                    solstone_core_import::saved_start::consume_saved_start(root.path(), id, true)
                        .is_err()
                );
                let owner = JournalRoot::open(root.path()).unwrap();
                let cancelled: Checkpoint = Arc::new(|| false);
                if matches!(launcher[0], "solstone" | "journal") {
                    assert_eq!(
                        submit_bound_owner_command(
                            &owner,
                            &queue,
                            &cancelled,
                            command.clone(),
                            Some("owned".into())
                        ),
                        Ok("owned".into())
                    );
                }
                let mut corrupt = current;
                corrupt["saved_start"]["version"] = json!(99);
                fs::write(&path, serde_json::to_vec(&corrupt).unwrap()).unwrap();
                assert_eq!(submit("refused"), SubmitOutcome::Rejected);
                assert!(!queue.contains_reference("refused"));
                assert!(
                    submit_bound_owner_command(
                        &owner,
                        &queue,
                        &cancelled,
                        command.clone(),
                        Some("owned-refused".into())
                    )
                    .is_err()
                );
                assert!(!queue.contains_reference("owned-refused"));
            }
        }
    }

    fn wait_until(mut ready: impl FnMut() -> bool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while std::time::Instant::now() < deadline {
            if ready() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(ready(), "condition did not become ready within 10 seconds");
    }

    fn owned(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| (*arg).to_owned()).collect()
    }

    fn journal_fixture() -> (tempfile::TempDir, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let payload = temp.path().join("journal-payload");
        fs::create_dir_all(payload.join("solstone/talent")).unwrap();
        fs::create_dir_all(payload.join("solstone/apps")).unwrap();
        fs::create_dir_all(payload.join("solstone/think/templates")).unwrap();
        fs::create_dir_all(temp.path().join("config")).unwrap();
        fs::write(
            temp.path().join("config/journal.json"),
            json!({
                "identity": { "timezone": "UTC" },
                "processing": { "history_confirmed": true }
            })
            .to_string(),
        )
        .unwrap();
        (temp, payload)
    }

    fn open_host(journal: &Path, payload: &Path, now: Timestamp) -> ForegroundProcessingHost {
        ForegroundProcessingHost::open_at(
            journal,
            payload,
            ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
            BackupWebDeps::new(journal.to_path_buf()),
        )
        .unwrap()
    }

    #[cfg(feature = "audio")]
    #[test]
    fn audio_configuration_keeps_cancellation_root_and_final_stop_fences() {
        use std::sync::atomic::AtomicUsize;
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        for checkpoint in [1, 2] {
            let (journal, payload) = journal_fixture();
            let armed = Arc::new(AtomicBool::new(false));
            let checks = Arc::new(AtomicUsize::new(0));
            let external = {
                let armed = Arc::clone(&armed);
                let checks = Arc::clone(&checks);
                Arc::new(move || {
                    armed.load(Ordering::Acquire)
                        && checks.fetch_add(1, Ordering::AcqRel) + 1 >= checkpoint
                })
            };
            let host = ForegroundProcessingHost::open_with_cancellation(
                Arc::new(JournalRoot::open(journal.path()).unwrap()),
                &payload,
                external,
                Arc::new(AtomicBool::new(false)),
                BackupWebDeps::new(journal.path().to_path_buf()),
            )
            .unwrap();
            armed.store(true, Ordering::Release);
            let scratch = journal.path().join("uncreated-scratch");
            assert!(
                host.enable_audio(
                    payload.clone(),
                    payload.join("missing.gguf"),
                    scratch.clone()
                )
                .is_err()
            );
            assert!(host.audio_state.lock().unwrap().is_none());
            assert!(!scratch.exists());
            host.shutdown().unwrap();
        }

        let (journal, payload) = journal_fixture();
        let host = open_host(journal.path(), &payload, Timestamp::now());
        let scratch = journal.path().join("uncreated-scratch");
        // A ready journal configures without touching the model or scratch.
        host.enable_audio(
            payload.clone(),
            payload.join("missing.gguf"),
            scratch.clone(),
        )
        .unwrap();
        assert_eq!(host.audio_status()["generation"], 0);
        host.resume_audio().unwrap();
        assert_eq!(host.audio_status()["generation"], 1);
        assert!(!scratch.exists());
        host.shutdown().unwrap();
        assert!(
            host.enable_audio(payload.clone(), payload.join("missing.gguf"), scratch)
                .is_err()
        );
        drop(host);

        let (journal, payload) = journal_fixture();
        let host = open_host(journal.path(), &payload, Timestamp::now());
        let parked = tempfile::tempdir().unwrap();
        fs::rename(journal.path(), parked.path().join("original")).unwrap();
        fs::create_dir(journal.path()).unwrap();
        assert!(
            host.enable_audio(
                payload.clone(),
                payload.join("missing.gguf"),
                journal.path().join("scratch")
            )
            .is_err()
        );
        assert!(host.audio_state.lock().unwrap().is_none());
        assert_eq!(fs::read_dir(journal.path()).unwrap().count(), 0);
        host.shutdown().unwrap();
    }

    #[test]
    fn recovery_producer_join_does_not_block_the_stop_signal() {
        use solstone_core_convey_shell::recovery_drain::{
            relinquish_admitted_work, resume_after_whole_journal_restore,
        };
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (journal, payload) = journal_fixture();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let bus = runtime
            .block_on(solstone_core_callosum::CallosumSocketServer::bind(
                journal.path().join("health/callosum.sock"),
            ))
            .unwrap();
        let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let first = Arc::new(AtomicBool::new(true));
        let (entered_send, entered) = std::sync::mpsc::channel();
        let external: Checkpoint = {
            let gate = Arc::clone(&gate);
            let first = Arc::clone(&first);
            Arc::new(move || {
                if std::thread::current().name() == Some("journal-sense")
                    && first.swap(false, Ordering::AcqRel)
                {
                    entered_send.send(()).unwrap();
                    let (lock, changed) = &*gate;
                    let mut released = lock.lock().unwrap();
                    while !*released {
                        released = changed.wait(released).unwrap();
                    }
                }
                false
            })
        };
        let mut host = ForegroundProcessingHost::open_bound_observed(
            Arc::new(JournalRoot::open(journal.path()).unwrap()),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            None,
            external,
            Arc::new(AtomicBool::new(false)),
            BackupWebDeps::new(journal.path().to_path_buf()),
            true,
            false,
            None,
        )
        .unwrap();
        let installed = current_installed(journal.path()).unwrap();
        struct Release(Arc<(Mutex<bool>, std::sync::Condvar)>);
        impl Drop for Release {
            fn drop(&mut self) {
                let (lock, changed) = &*self.0;
                *lock.lock().unwrap() = true;
                changed.notify_all();
            }
        }
        struct ReleaseRestore(PathBuf);
        impl Drop for ReleaseRestore {
            fn drop(&mut self) {
                resume_after_whole_journal_restore(&self.0);
            }
        }
        let mut signalled_while_join_waited = false;
        std::thread::scope(|scope| {
            let _restore = ReleaseRestore(journal.path().to_path_buf());
            let release = Release(Arc::clone(&gate));
            host.start_workers().unwrap();
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            let drain = scope.spawn(|| relinquish_admitted_work(journal.path()));
            // Observe the actual ownership transfer, not an arbitrary sleep.
            wait_until(|| {
                installed.queue_pause.try_lock().is_err()
                    && match installed.sense_handle.try_lock() {
                        Ok(slot) => slot.is_none(),
                        Err(std::sync::TryLockError::WouldBlock) => true,
                        Err(error) => panic!("sense handle poisoned: {error}"),
                    }
            });
            let (done_send, done) = std::sync::mpsc::channel();
            let host_ref = &host;
            let signal = scope.spawn(move || {
                host_ref.request_stop();
                done_send.send(()).unwrap();
            });
            signalled_while_join_waited = done.recv_timeout(Duration::from_millis(100)).is_ok();
            drop(release);
            signal.join().unwrap();
            drain.join().unwrap().unwrap();
        });
        host.shutdown().unwrap();
        runtime.block_on(bus.stop());
        assert!(
            signalled_while_join_waited,
            "Stop waited on a producer-handle mutex held through the actual recovery join"
        );
    }

    #[test]
    fn recovery_drains_real_discovery_publication_and_rescans_after_retry() {
        use solstone_core_convey_shell::recovery_drain::{
            relinquish_admitted_work, resume_after_whole_journal_restore,
        };
        use solstone_core_journal_io::whole_journal_restore::{
            WholeJournalRestoreSource, clear_whole_journal_restore, publish_whole_journal_restore,
        };
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (journal, payload) = journal_fixture();
        let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let first = Arc::new(AtomicBool::new(true));
        let (entered_send, entered) = std::sync::mpsc::channel();
        let external: Checkpoint = {
            let gate = Arc::clone(&gate);
            let first = Arc::clone(&first);
            Arc::new(move || {
                if std::thread::current().name() == Some("journal-work-discovery")
                    && first.swap(false, Ordering::AcqRel)
                {
                    entered_send.send(std::thread::current().id()).unwrap();
                    let (lock, changed) = &*gate;
                    let mut released = lock.lock().unwrap();
                    while !*released {
                        released = changed.wait(released).unwrap();
                    }
                }
                false
            })
        };
        let host = ForegroundProcessingHost::open_bound_observed(
            Arc::new(JournalRoot::open(journal.path()).unwrap()),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            None,
            external,
            Arc::new(AtomicBool::new(false)),
            BackupWebDeps::new(journal.path().to_path_buf()),
            true,
            false,
            None,
        )
        .unwrap();
        let inventory = journal.path().join("health/work-inventory.json");
        struct ReleaseDiscovery(Arc<(Mutex<bool>, std::sync::Condvar)>);
        impl Drop for ReleaseDiscovery {
            fn drop(&mut self) {
                let (lock, changed) = &*self.0;
                *lock.lock().unwrap() = true;
                changed.notify_all();
            }
        }
        struct ReleaseRestore(Option<PathBuf>);
        impl Drop for ReleaseRestore {
            fn drop(&mut self) {
                if let Some(path) = self.0.take() {
                    resume_after_whole_journal_restore(&path);
                }
            }
        }
        let mut escaped = false;
        let mut late_publication = false;
        std::thread::scope(|scope| {
            let mut restore = ReleaseRestore(Some(journal.path().to_path_buf()));
            let release = ReleaseDiscovery(Arc::clone(&gate));
            host.discovery.lock().unwrap().as_ref().unwrap().request();
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            assert!(
                !inventory.exists(),
                "fixture must precede the actual discovery publication"
            );
            let record = publish_whole_journal_restore(
                journal.path(),
                &WholeJournalRestoreSource::Byo {
                    repository: "repo".into(),
                    backend: "s3".into(),
                },
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "/journal",
            )
            .unwrap();
            let (done_send, done) = std::sync::mpsc::channel();
            let path = journal.path().to_path_buf();
            let drain = scope.spawn(move || {
                done_send.send(relinquish_admitted_work(&path)).unwrap();
            });
            let early = done.recv_timeout(Duration::from_millis(100));
            escaped = early.is_ok();
            drop(release);
            if escaped {
                early.unwrap().unwrap();
                // There is no Sense/schedule worker in this fixture. This is
                // the maintained discovery writer publishing beyond the drain.
                wait_until(|| inventory.is_file());
                late_publication = inventory.is_file();
            } else {
                done.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
            }
            drain.join().unwrap();
            assert!(
                !host.stop.load(Ordering::Acquire),
                "temporary recovery must not become deliberate Stop"
            );
            // An unsuccessful retry keeps the durable obligation and refuses
            // resumption. The successful retry below installs a new corpus.
            resume_after_whole_journal_restore(journal.path());
            assert!(
                solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
                    journal.path()
                )
            );
            if inventory.exists() {
                fs::remove_file(&inventory).unwrap();
            }
            let restored = journal.path().join("chronicle/20000101/notes/120000_1");
            fs::create_dir_all(&restored).unwrap();
            fs::write(
                restored.join("text.jsonl"),
                "{\"start\":0,\"text\":\"restored owner recording\"}\n",
            )
            .unwrap();
            clear_whole_journal_restore(journal.path(), &record).unwrap();
            resume_after_whole_journal_restore(journal.path());
            restore.0.take();
            // The real pass reads the restored corpus; an old snapshot or a
            // merely retained queue does not satisfy this observable effect.
            if !escaped {
                wait_until(|| {
                    fs::read(&inventory)
                        .ok()
                        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                        .is_some_and(|v| v["oldest_day"] == "20000101")
                });
            }
        });
        let installed = current_installed(journal.path()).unwrap();
        host.shutdown().unwrap();
        assert!(
            !escaped,
            "restore drain returned before actual discovery retirement; real publication_after_frontier={late_publication}"
        );
        let stopped = fs::read(&inventory).unwrap();
        assert!(resume_installed_workers(&installed, journal.path()).is_err());
        assert_eq!(fs::read(&inventory).unwrap(), stopped);
    }

    #[test]
    fn discovery_resume_retries_partial_worker_start_without_replacing_live_sense() {
        use solstone_core_convey_shell::recovery_drain::relinquish_admitted_work;
        use solstone_core_journal_io::whole_journal_restore::release_target_for_restore;
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (journal, payload) = journal_fixture();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let bus = runtime
            .block_on(solstone_core_callosum::CallosumSocketServer::bind(
                journal.path().join("health/callosum.sock"),
            ))
            .unwrap();
        let mut host = open_host(journal.path(), &payload, Timestamp::now());
        host.start_workers().unwrap();
        let installed = current_installed(journal.path()).unwrap();
        relinquish_admitted_work(journal.path()).unwrap();
        assert!(host.discovery.lock().unwrap().is_none());
        assert!(host.sense_handle.lock().unwrap().is_none());
        assert!(host.schedule_handle.lock().unwrap().is_none());
        release_target_for_restore(journal.path());
        BEFORE_SCHEDULE_SPAWN.with(|hook| {
            hook.set(Some(|| Err("injected schedule spawn refusal".into())));
        });
        let first = resume_installed_workers(&installed, journal.path()).unwrap_err();
        assert_eq!(first, "injected schedule spawn refusal");
        assert!(
            installed.queue_pause.lock().unwrap().is_some(),
            "failed restart must retain retry custody"
        );
        let sense = host
            .sense_handle
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .thread()
            .id();
        assert!(host.schedule_handle.lock().unwrap().is_none());
        resume_installed_workers(&installed, journal.path()).unwrap();
        assert!(installed.queue_pause.lock().unwrap().is_none());
        assert_eq!(
            host.sense_handle
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .thread()
                .id(),
            sense
        );
        let schedule = host
            .schedule_handle
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .thread()
            .id();
        resume_installed_workers(&installed, journal.path()).unwrap();
        assert_eq!(
            host.sense_handle
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .thread()
                .id(),
            sense
        );
        assert_eq!(
            host.schedule_handle
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .thread()
                .id(),
            schedule
        );
        let log = journal.path().join("tokens/20200101.jsonl");
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        fs::write(&log, b"only a fresh owner request may prune this log\n").unwrap();
        let reference = submit_owner_maintenance(&host.root, "health:prune-logs").unwrap();
        wait_until(|| {
            host.queue
                .history()
                .iter()
                .any(|row| row.reference == reference)
        });
        assert!(!log.exists());
        assert_eq!(
            host.queue
                .history()
                .iter()
                .find(|row| row.reference == reference)
                .unwrap()
                .exit_status,
            "ok"
        );
        host.shutdown().unwrap();
        assert!(resume_installed_workers(&installed, journal.path()).is_err());
        assert!(host.discovery.lock().unwrap().is_none());
        assert!(host.sense_handle.lock().unwrap().is_none());
        assert!(host.schedule_handle.lock().unwrap().is_none());
        runtime.block_on(bus.stop());
    }

    #[test]
    fn deliberate_stop_joins_blocked_discovery_recreation_before_returning() {
        use solstone_core_convey_shell::recovery_drain::relinquish_admitted_work;
        use solstone_core_journal_io::whole_journal_restore::release_target_for_restore;
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (journal, payload) = journal_fixture();
        let gate = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let first = Arc::new(AtomicBool::new(true));
        let (entered_send, entered) = std::sync::mpsc::channel();
        let external: Checkpoint = {
            let gate = Arc::clone(&gate);
            let first = Arc::clone(&first);
            Arc::new(move || {
                if std::thread::current().name() == Some("discovery-resume")
                    && first.swap(false, Ordering::AcqRel)
                {
                    entered_send.send(()).unwrap();
                    let (lock, changed) = &*gate;
                    let mut released = lock.lock().unwrap();
                    while !*released {
                        released = changed.wait(released).unwrap();
                    }
                }
                false
            })
        };
        let host = ForegroundProcessingHost::open_bound_observed(
            Arc::new(JournalRoot::open(journal.path()).unwrap()),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            None,
            external,
            Arc::new(AtomicBool::new(false)),
            BackupWebDeps::new(journal.path().to_path_buf()),
            true,
            false,
            None,
        )
        .unwrap();
        let installed = current_installed(journal.path()).unwrap();
        relinquish_admitted_work(journal.path()).unwrap();
        release_target_for_restore(journal.path());
        struct Release(Arc<(Mutex<bool>, std::sync::Condvar)>);
        impl Drop for Release {
            fn drop(&mut self) {
                let (lock, changed) = &*self.0;
                *lock.lock().unwrap() = true;
                changed.notify_all();
            }
        }
        std::thread::scope(|scope| {
            let release = Release(Arc::clone(&gate));
            let resume = std::thread::Builder::new()
                .name("discovery-resume".into())
                .spawn_scoped(scope, || {
                    resume_installed_workers(&installed, journal.path())
                })
                .unwrap();
            entered.recv_timeout(Duration::from_secs(5)).unwrap();
            host.request_stop();
            assert!(host.stop.load(Ordering::Acquire));
            let (done_send, done) = std::sync::mpsc::channel();
            let host_ref = &host;
            let shutdown = scope.spawn(move || {
                done_send.send(host_ref.shutdown()).unwrap();
            });
            assert!(
                matches!(
                    done.recv_timeout(Duration::from_millis(100)),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                ),
                "shutdown must join the in-flight recreation"
            );
            drop(release);
            assert!(resume.join().unwrap().is_err());
            done.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
            shutdown.join().unwrap();
        });
        assert!(host.discovery.lock().unwrap().is_none());
        assert!(host.sense_handle.lock().unwrap().is_none());
        assert!(host.schedule_handle.lock().unwrap().is_none());
        assert!(resume_installed_workers(&installed, journal.path()).is_err());
    }

    #[test]
    fn recovery_cancels_pending_owner_maintenance_and_reuses_the_same_queue() {
        use solstone_core_convey_shell::recovery_drain::{
            relinquish_admitted_work, resume_after_whole_journal_restore,
        };
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (journal, payload) = journal_fixture();
        let old_log = journal.path().join("tokens/20200101.jsonl");
        fs::create_dir_all(old_log.parent().unwrap()).unwrap();
        fs::write(&old_log, b"retained log until fresh post-restore request\n").unwrap();
        let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
        let pending = Arc::new(Mutex::new(String::new()));
        let accepted = Arc::clone(&pending);
        let held_root = Arc::clone(&root);
        *STARTUP_BEFORE_QUEUE_READY.lock().unwrap() = Some(Box::new(move || {
            let reference = submit_owner_maintenance(&held_root, "health:prune-logs")?;
            *accepted.lock().unwrap() = reference;
            relinquish_admitted_work(held_root.canonical_path())?;
            assert!(submit_owner_maintenance(&held_root, "health:prune-logs").is_err());
            resume_after_whole_journal_restore(held_root.canonical_path());
            Ok(())
        }));
        let host = open_host(journal.path(), &payload, Timestamp::now());
        let reference = pending.lock().unwrap().clone();
        wait_until(|| {
            host.queue
                .history()
                .iter()
                .any(|row| row.reference == reference)
        });
        let old = host
            .queue
            .history()
            .into_iter()
            .find(|row| row.reference == reference)
            .unwrap();
        assert!(
            old_log.is_file(),
            "old accepted request executed after restore: {old:?}"
        );
        assert_eq!(old.exit_status, "cancelled");
        assert!(!host.queue.contains_reference(&reference));
        let fresh = submit_owner_maintenance(&root, "health:prune-logs").unwrap();
        wait_until(|| {
            host.queue
                .history()
                .iter()
                .any(|row| row.reference == fresh)
        });
        assert!(
            !old_log.exists(),
            "fresh owner request must run actual log pruning"
        );
        assert_eq!(
            host.queue
                .history()
                .iter()
                .find(|row| row.reference == fresh)
                .unwrap()
                .exit_status,
            "ok"
        );
        // A failed resume retains its actual token. Superseding that token
        // cannot be mistaken for a successful reopen on a later hook call.
        let installed = current_installed(journal.path()).unwrap();
        relinquish_installed_workers(&installed, journal.path()).unwrap();
        let newer = host.queue.pause_callable_work().unwrap();
        assert!(resume_installed_workers(&installed, journal.path()).is_err());
        assert!(installed.queue_pause.lock().unwrap().is_some());
        assert!(submit_owner_maintenance(&root, "health:prune-logs").is_err());
        drop(newer);
        relinquish_installed_workers(&installed, journal.path()).unwrap();
        resume_installed_workers(&installed, journal.path()).unwrap();
        assert!(installed.queue_pause.lock().unwrap().is_none());
        fs::write(&old_log, b"fresh retry log\n").unwrap();
        let retried = submit_owner_maintenance(&root, "health:prune-logs").unwrap();
        wait_until(|| {
            host.queue
                .history()
                .iter()
                .any(|row| row.reference == retried)
        });
        assert!(!old_log.exists());
        host.shutdown().unwrap();
    }

    #[test]
    fn repeated_old_shutdown_preserves_the_reopened_recovery_owner() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (journal, payload) = journal_fixture();
        let now = Timestamp::now();
        let first = open_host(journal.path(), &payload, now);
        first.shutdown().expect("first retirement");
        let successor = open_host(journal.path(), &payload, now);
        let installed = current_installed(journal.path()).expect("successor installed");
        first.shutdown().expect("repeated old retirement");
        let still_installed = current_installed(journal.path()).expect("successor retained");
        assert!(Arc::ptr_eq(&installed, &still_installed));
        assert_eq!(still_installed.generation, successor.generation);
        successor.shutdown().expect("successor retirement");
    }

    #[test]
    fn optional_daily_observation_reports_real_held_discovery_and_closes_on_stop() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        for enabled in [false, true] {
            let (temp, payload) = journal_fixture();
            write_schedules(temp.path(), quiet_entries());
            fs::write(
                temp.path().join("config/journal.json"),
                json!({
                    "identity":{"timezone":"UTC"},
                    "processing":{"history_confirmed":true},
                    "providers":{"active":{"provider":"local"}}
                })
                .to_string(),
            )
            .unwrap();
            hold_analysis(temp.path(), true);
            let config = fs::read(temp.path().join("config/journal.json")).unwrap();
            let (settings, gate) =
                solstone_core_system::processing::policy_at(temp.path(), Timestamp::now()).unwrap();
            assert!(settings.deferred && !gate.open);
            let day = "20260104";
            fs::create_dir_all(temp.path().join("chronicle").join(day)).unwrap();
            let intent =
                solstone_core_system::work_intent::register(temp.path(), day, true).unwrap();
            let now = ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC);
            let host = ForegroundProcessingHost::open_bound_observed(
                Arc::new(JournalRoot::open(temp.path()).unwrap()),
                &payload,
                now,
                None,
                Arc::new(|| false),
                Arc::new(AtomicBool::new(false)),
                BackupWebDeps::new(temp.path().to_path_buf()),
                true,
                enabled,
                None,
            )
            .unwrap();
            host.discovery.lock().unwrap().as_ref().unwrap().request();
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                let snapshot = host.queue.collect_status_snapshot(Instant::now());
                if snapshot.queues.get("daily").copied().unwrap_or(0) > 0 {
                    break;
                }
                assert!(
                    Instant::now() < deadline,
                    "actual held discovery did not publish"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            // Join this fixture's discovery pass before inspecting its output;
            // the production observer neither stops discovery nor waits for it.
            if let Some(mut discovery) = host.discovery.lock().unwrap().take() {
                discovery.shutdown_checked().unwrap();
            }
            if enabled {
                let observation = host.daily_queue_observation().unwrap().unwrap();
                let queued = observation["event"]["queued"].as_array().unwrap();
                let exact = queued
                    .iter()
                    .find(|row| row["request_id"] == intent.id)
                    .unwrap();
                assert_eq!(exact["day"], day);
                assert_eq!(
                    exact["command"],
                    json!(canonical_journal_command([
                        "think",
                        "--day",
                        day,
                        "--from-scratch",
                        "--work-intent",
                        &intent.id
                    ]))
                );
                assert_eq!(observation["authorizes_release"], false);
                assert_eq!(observation["current"]["queued"][0]["request_id"], intent.id);
                assert_eq!(observation["current"]["running_or_reserved"], false);
                assert_eq!(observation["current"]["policy"]["deferred"], true);
                assert_eq!(
                    observation["current"]["policy"]["time_window"]["open"],
                    false
                );
                assert_eq!(
                    observation["current"]["native_root"],
                    observation["native_root"]
                );
                assert_eq!(
                    observation["current"]["host_instance"],
                    observation["host_instance"]
                );
            } else {
                assert!(host.daily_queue_observation().unwrap().is_none());
            }
            assert!(
                host.queue
                    .collect_status_snapshot(Instant::now())
                    .tasks
                    .is_empty()
            );
            assert!(host.queue.history().is_empty());
            // Discovery initializes its own daily_inputs configuration. Every
            // pre-existing setting must survive that ordinary owner write.
            let before: Value = serde_json::from_slice(&config).unwrap();
            let after: Value =
                serde_json::from_slice(&fs::read(temp.path().join("config/journal.json")).unwrap())
                    .unwrap();
            for (key, value) in before.as_object().unwrap() {
                assert_eq!(&after[key], value);
            }
            assert_eq!(
                solstone_core_system::work_intent::read(temp.path()).unwrap()[day].id,
                intent.id
            );
            host.request_stop();
            if enabled {
                assert_eq!(host.daily_queue_observation(), Err("observer_stopped"));
            } else {
                assert!(host.daily_queue_observation().unwrap().is_none());
            }
            host.shutdown().unwrap();
        }
    }

    #[test]
    fn daily_observation_rechecks_cancellation_after_read() {
        use std::sync::atomic::AtomicUsize;
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        hold_analysis(temp.path(), true);
        let armed = Arc::new(AtomicBool::new(false));
        let checks = Arc::new(AtomicUsize::new(0));
        let caller = std::thread::current().id();
        let external: Checkpoint = {
            let armed = Arc::clone(&armed);
            let checks = Arc::clone(&checks);
            Arc::new(move || {
                armed.load(Ordering::Acquire)
                    && std::thread::current().id() == caller
                    && checks.fetch_add(1, Ordering::AcqRel) > 0
            })
        };
        let host = ForegroundProcessingHost::open_bound_observed(
            Arc::new(JournalRoot::open(temp.path()).unwrap()),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            None,
            external,
            Arc::new(AtomicBool::new(false)),
            BackupWebDeps::new(temp.path().to_path_buf()),
            true,
            true,
            None,
        )
        .unwrap();
        armed.store(true, Ordering::Release);
        assert_eq!(host.daily_queue_observation(), Err("observer_stopped"));
        assert_eq!(checks.load(Ordering::Acquire), 2);
        armed.store(false, Ordering::Release);
        assert_eq!(host.daily_queue_observation(), Err("observer_stopped"));
        host.shutdown().unwrap();
    }

    #[test]
    fn live_observation_binds_each_host_and_refuses_unreadable_policy_and_root_drift() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        hold_analysis(temp.path(), true);
        let mut identities = Vec::new();
        for _ in 0..2 {
            let host = ForegroundProcessingHost::open_bound_observed(
                Arc::new(JournalRoot::open(temp.path()).unwrap()),
                &payload,
                ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
                None,
                Arc::new(|| false),
                Arc::new(AtomicBool::new(false)),
                BackupWebDeps::new(temp.path().to_path_buf()),
                true,
                true,
                None,
            )
            .unwrap();
            // This identity/policy fixture needs a current read, not a race
            // with discovery's valid nonblocking queue-state refusal.
            if let Some(mut discovery) = host.discovery.lock().unwrap().take() {
                discovery.shutdown_checked().unwrap();
            }
            let value = host.daily_queue_observation().unwrap().unwrap();
            identities.push((value["native_root"].clone(), value["host_instance"].clone()));
            assert_eq!(value["current"]["native_root"], value["native_root"]);
            assert_eq!(value["current"]["host_instance"], value["host_instance"]);
            assert_eq!(value["current"]["atomic_with_policy_or_settings"], false);
            assert_eq!(value["authorizes_release"], false);
            host.shutdown().unwrap();
        }
        assert_eq!(identities[0].0, identities[1].0);
        assert_ne!(identities[0].1, identities[1].1);
        let host = ForegroundProcessingHost::open_bound_observed(
            Arc::new(JournalRoot::open(temp.path()).unwrap()),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            None,
            Arc::new(|| false),
            Arc::new(AtomicBool::new(false)),
            BackupWebDeps::new(temp.path().to_path_buf()),
            true,
            true,
            None,
        )
        .unwrap();
        if let Some(mut discovery) = host.discovery.lock().unwrap().take() {
            discovery.shutdown_checked().unwrap();
        }
        let config = temp.path().join("config/journal.json");
        let bytes = fs::read(&config).unwrap();
        fs::write(&config, b"{").unwrap();
        assert_eq!(
            host.daily_queue_observation(),
            Err("observer_policy_unavailable")
        );
        fs::write(config, bytes).unwrap();
        let retained = temp.path().with_extension("observer-retained");
        fs::rename(temp.path(), &retained).unwrap();
        fs::create_dir(temp.path()).unwrap();
        assert_eq!(host.daily_queue_observation(), Err("observer_stopped"));
        fs::remove_dir(temp.path()).unwrap();
        fs::rename(retained, temp.path()).unwrap();
        assert_eq!(host.daily_queue_observation(), Err("observer_stopped"));
        host.shutdown().unwrap();
    }

    #[test]
    fn live_observation_counts_delay_in_its_final_root_checkpoint() {
        use std::sync::atomic::AtomicUsize;
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        hold_analysis(temp.path(), true);
        let armed = Arc::new(AtomicBool::new(false));
        let checks = Arc::new(AtomicUsize::new(0));
        let caller = std::thread::current().id();
        let external: Checkpoint = {
            let armed = Arc::clone(&armed);
            let checks = Arc::clone(&checks);
            Arc::new(move || {
                if armed.load(Ordering::Acquire)
                    && std::thread::current().id() == caller
                    && checks.fetch_add(1, Ordering::AcqRel) == 2
                {
                    std::thread::sleep(Duration::from_millis(5100));
                }
                false
            })
        };
        let host = ForegroundProcessingHost::open_bound_observed(
            Arc::new(JournalRoot::open(temp.path()).unwrap()),
            &payload,
            ScheduleNow::in_zone(Timestamp::now(), jiff::tz::TimeZone::UTC),
            None,
            external,
            Arc::new(AtomicBool::new(false)),
            BackupWebDeps::new(temp.path().to_path_buf()),
            true,
            true,
            None,
        )
        .unwrap();
        armed.store(true, Ordering::Release);
        assert_eq!(
            host.daily_queue_observation(),
            Err("observer_live_read_stale")
        );
        armed.store(false, Ordering::Release);
        assert_eq!(checks.load(Ordering::Acquire), 3);
        host.shutdown().unwrap();
    }

    #[test]
    fn hosted_wrapper_preserves_native_seal_failure_before_discarding_stderr() {
        use sha2::{Digest, Sha256};
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let day = "20261016";
        fs::create_dir_all(temp.path().join("chronicle").join(day)).unwrap();
        let identity = solstone_core_think_cli::ActivityRetry {
            day: day.into(),
            facet: "home".into(),
            activity: "held-writing".into(),
        };
        let bytes = serde_json::to_vec(&identity).unwrap();
        let pending = temp
            .path()
            .join("health/activity-work")
            .join(format!("{:x}.json", Sha256::digest(bytes)));
        fs::create_dir_all(pending.parent().unwrap()).unwrap();
        fs::write(
            &pending,
            json!({"version":1,"identity":identity,"input_hash":"retained",
            "remaining":["work"],"uses":{},"attempts":0,"next_attempt_ms":0})
            .to_string(),
        )
        .unwrap();
        let original = fs::read(&pending).unwrap();
        let request = solstone_core_system::work_intent::register(temp.path(), day, true).unwrap();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = ForegroundProcessingHost::open_bound(
            Arc::new(JournalRoot::open(temp.path()).unwrap()),
            &payload,
            ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
            None,
            Arc::new(|| false),
            Arc::new(AtomicBool::new(false)),
            BackupWebDeps::new(temp.path().to_path_buf()),
            true,
        )
        .unwrap();
        let code = host.execute_worker_command(&owned(&[
            "think",
            "--day",
            day,
            "--from-scratch",
            "--work-intent",
            &request.id,
        ]));
        assert_ne!(code, 0);
        let date = solstone_core_time::parse_day(day).unwrap();
        let events = fold_oplogs(
            JournalRoot::open(temp.path()).unwrap(),
            &[date],
            |events: &mut Vec<Value>, entry, input| {
                if entry.name().source().display_slug() == "think" {
                    for line in std::io::BufRead::lines(std::io::BufReader::new(input)) {
                        let line = line?;
                        events.push(serde_json::from_str(&line).unwrap());
                    }
                }
                Ok(())
            },
        )
        .unwrap();
        let complete = events
            .iter()
            .find(|e| e["event"] == "run.complete")
            .expect("native closing outcome survives wrapper");
        assert!(complete["failed"].as_u64().unwrap() > 0);
        let expected = json!({"stage":"rebuild_segment_seal","detail":"requested day has unfinished activity work"});
        assert!(
            complete["failure_details"]
                .as_array()
                .unwrap()
                .contains(&expected),
            "{events:?}"
        );
        assert!(events.iter().any(|e| {
            e["event"] == "phase.complete"
                && e["failure_details"]
                    .as_array()
                    .is_some_and(|details| details.contains(&expected))
        }));
        assert_eq!(fs::read(pending).unwrap(), original);
        let retained = solstone_core_system::work_intent::read(temp.path()).unwrap()[day].clone();
        assert_eq!(retained.id, request.id);
        assert!(
            !retained.from_scratch,
            "failed forced work becomes ordinary process-now work"
        );
        assert_eq!(
            retained.state,
            solstone_core_system::work_intent::IntentState::Queued
        );
        assert!(
            retained.rebuild.is_none(),
            "no successful segment seal is retained"
        );
    }

    fn quiet_entries() -> Map<String, Value> {
        let mut entries = Map::new();
        for (name, tail, every, max_runtime) in [
            ("heartbeat", &["heartbeat"][..], "daily", "10m"),
            (
                "weekly-agents",
                &["think", "--weekly", "-v"][..],
                "weekly",
                "30m",
            ),
            ("cadence", &["think", "--cadence"][..], "5m", "10m"),
            ("journal-stats", &["journal-stats"][..], "5m", "10m"),
            ("brain", &["brain", "refresh"][..], "daily", "5m"),
            (
                "facet-candidates",
                &["facet-candidates"][..],
                "weekly",
                "10m",
            ),
            (
                "rebuild-edges",
                &["indexer", "--rebuild-edges"][..],
                "weekly",
                "10m",
            ),
        ] {
            entries.insert(
                name.to_owned(),
                json!({
                    "cmd": canonical_journal_command(tail.iter().copied()),
                    "every": every,
                    "enabled": false,
                    "max_runtime": max_runtime,
                }),
            );
        }
        for descriptor in routines() {
            let mut entry = expected_entry(descriptor);
            entry["enabled"] = json!(false);
            entries.insert(schedule_name(descriptor.id), entry);
        }
        entries
    }

    fn write_schedules(journal: &Path, entries: Map<String, Value>) {
        let mut raw = Map::new();
        raw.insert("daily_time".into(), json!("00:15"));
        raw.insert("weekly_time".into(), json!("03:15"));
        raw.extend(entries);
        fs::write(
            journal.join("config/schedules.json"),
            serde_json::to_vec_pretty(&Value::Object(raw)).unwrap(),
        )
        .unwrap();
    }

    fn write_scheduler_state(journal: &Path, state: Value) {
        fs::create_dir_all(journal.join("health")).unwrap();
        fs::write(
            journal.join("health/scheduler.json"),
            serde_json::to_vec_pretty(&state).unwrap(),
        )
        .unwrap();
    }

    fn read_json(path: &Path) -> Value {
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }

    /// An offload run that couldn't go on saves why. It must not say that
    /// anything was marked, and it leaves every other setting alone.
    fn assert_only_stall_saved(config_path: &Path, before: &Value, reason: &str) {
        let mut after = read_json(config_path);
        let mut saved = after["backup"]
            .as_object_mut()
            .unwrap()
            .remove("last_offload")
            .expect("the run saves how it ended");
        assert!(saved["time"].take().is_i64());
        // The error itself, which names no file.
        let error = saved.as_object_mut().unwrap().remove("error_text");
        let shown = error.as_ref().and_then(Value::as_str);
        assert!(
            shown.is_some_and(|text| !text.is_empty() && !text.contains('/')),
            "{error:?}"
        );
        assert_eq!(
            saved,
            json!({
                "time":null, "status":"stalled", "reason":reason, "last_ok_time":null,
                "last_marked_time":null, "files_marked":0, "bytes_marked":0,
                "ran_out_of_markable_media":false,
            })
        );
        assert_eq!(&after, before);
    }

    fn scheduler_field(journal: &Path, name: &str, field: &str) -> Option<String> {
        let path = journal.join("health/scheduler.json");
        let bytes = fs::read(&path).ok()?;
        serde_json::from_slice::<Value>(&bytes)
            .ok()?
            .get(name)?
            .get(field)?
            .as_str()
            .map(str::to_owned)
    }

    fn heartbeat_events(journal: &Path, event: &str) -> usize {
        let root = JournalRoot::open(journal).unwrap();
        let today = jiff::ZonedDateTime::now().date();
        let previous = today.yesterday().unwrap();
        fold_oplogs(
            root,
            &[previous, today],
            |count: &mut usize, entry, input| {
                if entry.name().source().display_slug() != "heartbeat"
                    || entry.name().run().display_slug() != "pass"
                {
                    return Ok(());
                }
                for line in std::io::BufRead::lines(std::io::BufReader::new(input)) {
                    let line = line?;
                    let Ok(value) = serde_json::from_str::<Value>(&line) else {
                        continue;
                    };
                    if value.get("event").and_then(Value::as_str) == Some(event) {
                        *count += 1;
                    }
                }
                Ok(())
            },
        )
        .unwrap()
    }

    #[test]
    fn routed_commands_match_the_closed_set() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        assert!(!MAINTENANCE_ROUTINE_IDS.is_empty());
        let admitted = [
            &["think"][..],
            &["think", "--day", "20261012"][..],
            &["think", "--day", "20261012", "--refresh"][..],
            &["think", "--weekly", "--refresh"][..],
            &["think", "--segments"][..],
            &["think", "--updated"][..],
            &["think", "--sense-batch", "--day", "20261012"][..],
            &["think", "--cadence"][..],
            &["think", "--settle", "--stream", "notes"][..],
            &[
                "think",
                "--day",
                "20261012",
                "--segment",
                "120000_1",
                "--stream",
                "notes",
            ][..],
            &[
                "think",
                "--day",
                "20261012",
                "--segment",
                "120000_1",
                "--stream",
                "notes",
                "--repair-segment",
            ][..],
            &[
                "think",
                "--day",
                "20261012",
                "--activity",
                "stand",
                "--facet",
                "work",
            ][..],
            &["think", "--day", "20261012", "--daily-only"][..],
            &[
                "think",
                "--day",
                "20261012",
                "--from-scratch",
                "--work-intent",
                "abc",
            ][..],
            &["think", "--weekly"][..],
            &["think", "--weekly", "-v"][..],
            &["brain", "refresh"][..],
            &["heartbeat"][..],
            &["facet-candidates"][..],
            &["indexer", "--rebuild-edges"][..],
        ];
        for args in admitted {
            assert!(admit_command(journal, &owned(args)), "{args:?}");
            let mut prefixed = vec!["solstone".to_owned(), "journal".to_owned()];
            prefixed.extend(owned(args));
            assert!(admit_command(journal, &prefixed), "{args:?}");
        }
        for id in MAINTENANCE_ROUTINE_IDS {
            assert!(admit_command(journal, &owned(&["maintenance", "run", id])));
        }
        let daily = Unit::Daily {
            day: "20261012".into(),
            talent: "summary".into(),
            facet: None,
        };
        work_retry::observe_held(journal, &daily, "schema_invalid", "input").unwrap();
        work_retry::request(journal, &daily).unwrap();
        let daily_id = daily.id().unwrap();
        assert!(admit_command(
            journal,
            &owned(&[
                "think",
                "--day",
                "20261012",
                "--retry-unit",
                &daily_id,
                "--retry-cause",
                "owner:unused",
            ])
        ));
        let raw = Unit::Raw {
            day: "20261012".into(),
            stream: "notes".into(),
            segment: "120000_1".into(),
            handler: "describe".into(),
            output: "screen.jsonl".into(),
            direct: false,
        };
        work_retry::observe_held(journal, &raw, "generate-wire-failed", "screen.jsonl").unwrap();
        assert!(admit_command(
            journal,
            &owned(&[
                "think",
                "--day",
                "20261012",
                "--retry-unit",
                &raw.id().unwrap(),
                "--retry-cause",
                "input",
            ])
        ));
        for args in [
            &["describe"][..],
            &["describe", "sample.png"][..],
            &["think", "--day", "20261012", "--from-scratch"][..],
            &[
                "think",
                "--day",
                "20261012",
                "--from-scratch",
                "--work-intent",
                "",
            ][..],
            &[
                "think",
                "--day",
                "20261012",
                "--retry-unit",
                "missing",
                "--retry-cause",
                "owner:unused",
            ][..],
        ] {
            assert!(!admit_command(journal, &owned(args)), "{args:?}");
        }
    }

    #[test]
    fn normal_summary_schedule_refreshes_on_adoption_and_after_new_input() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        let saved = temp.path().join("stats.json");
        fs::write(&saved, br#"{"generated_at":"old","day_count":99}"#).unwrap();
        let now = Timestamp::now();
        let host = open_host(temp.path(), &payload, now);
        wait_until(|| {
            scheduler_field(temp.path(), "journal-stats", "last_status").as_deref()
                == Some("success")
        });
        let first = read_json(&saved);
        assert_ne!(first["generated_at"], "old");
        assert_eq!(first["day_count"], 0);
        let day = (now - jiff::SignedDuration::from_hours(24))
            .strftime("%Y%m%d")
            .to_string();
        let segment = temp
            .path()
            .join("chronicle")
            .join(&day)
            .join("phone/120000_60");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("audio.jsonl"),
            "{\"start\":\"12:00:00\",\"text\":\"new owner recording\"}\n",
        )
        .unwrap();
        fs::write(payload.join("solstone/talent/morning_briefing.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":50,\"hook\":{\"pre\":\"morning_briefing\"}\n}\nBrief the morning.").unwrap();
        let report = host
            .check_schedule(ScheduleNow::in_zone(
                now + jiff::SignedDuration::from_mins(6),
                jiff::tz::TimeZone::UTC,
            ))
            .unwrap();
        assert!(report.submitted.iter().any(|name| name == "journal-stats"));
        wait_until(|| read_json(&saved)["day_count"] == 1);
        let refreshed = read_json(&saved);
        assert!(refreshed["totals"]["day_bytes"].as_u64().unwrap() > 0);
        let backlog = &refreshed["backlog"]["days"][0];
        assert_eq!(
            backlog["state"], "pending",
            "unmade daily work must stay owed"
        );
        host.shutdown().unwrap();
    }

    #[test]
    fn normal_summary_schedule_keeps_damaged_config_startup_recoverable() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        fs::write(temp.path().join("config/schedules.json"), b"{broken").unwrap();
        let host = open_host(temp.path(), &payload, Timestamp::now());
        wait_until(|| {
            scheduler_field(temp.path(), "journal-stats", "last_status").as_deref()
                == Some("success")
        });
        assert_eq!(read_json(&temp.path().join("stats.json"))["day_count"], 0);
        let schedules = read_json(&temp.path().join("config/schedules.json"));
        assert!(schedules.get("maintenance_time").is_none());
        assert_eq!(
            solstone_core_system::schedule::maintenance_time(temp.path()).unwrap(),
            "02:00"
        );
        assert_eq!(schedules["weekly_time"], "03:15");
        host.shutdown().unwrap();
    }

    #[test]
    fn normal_summary_schedule_preserves_owner_disable_and_edits() {
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        let entry = json!({"cmd":["journal","journal-stats"],"every":"hourly","enabled":false,"max_runtime":"3m"});
        write_schedules(
            temp.path(),
            [("journal-stats".into(), entry.clone())]
                .into_iter()
                .collect(),
        );
        let before = b"previous summary";
        fs::write(temp.path().join("stats.json"), before).unwrap();
        let now = Timestamp::now();
        let host = open_host(temp.path(), &payload, now);
        let report = host
            .check_schedule(ScheduleNow::in_zone(
                now + jiff::SignedDuration::from_hours(2),
                jiff::tz::TimeZone::UTC,
            ))
            .unwrap();
        assert!(!report.submitted.iter().any(|name| name == "journal-stats"));
        host.shutdown().unwrap();
        assert_eq!(
            read_json(&temp.path().join("config/schedules.json"))["journal-stats"],
            entry
        );
        assert_eq!(fs::read(temp.path().join("stats.json")).unwrap(), before);
    }

    #[test]
    fn direct_commands_cover_heartbeat_recency_and_empty_skips() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        assert_eq!(host.execute_worker_command(&owned(&["heartbeat"])), 0);
        assert_eq!(heartbeat_events(temp.path(), "pass"), 1);
        assert_eq!(heartbeat_events(temp.path(), "pass.outcome"), 1);
        assert_eq!(host.execute_worker_command(&owned(&["heartbeat"])), 0);
        assert_eq!(heartbeat_events(temp.path(), "pass"), 1);
        assert_eq!(heartbeat_events(temp.path(), "pass.outcome"), 1);
        assert_eq!(
            host.execute_worker_command(&owned(&["facet-candidates"])),
            0
        );
        assert!(!temp.path().join("facets/review-candidates.jsonl").exists());
        assert_eq!(
            host.execute_worker_command(&owned(&["maintenance", "run", "health:mark-raw"])),
            0
        );
        assert_eq!(
            host.execute_worker_command(&owned(&[
                "maintenance",
                "run",
                "speakers:discover-voices"
            ])),
            0
        );
    }

    #[test]
    fn offload_dispatch_keeps_unsupported_shell_held() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let config_path = temp.path().join("config/journal.json");
        let mut config = read_json(&config_path);
        config["backup"] = json!({"enabled":true,"mode":"byo","offload":{"enabled":false}});
        fs::write(&config_path, config.to_string()).unwrap();
        let config_before = fs::read(&config_path).unwrap();
        let mut entries = quiet_entries();
        let name = schedule_name("backup:offload");
        entries.get_mut(&name).unwrap()["enabled"] = json!(true);
        entries.insert(
            "custom-shell".into(),
            json!({
                "cmd": ["echo", "divergent"],
                "every": "daily",
                "enabled": true,
                "max_runtime": "1m",
            }),
        );
        entries.insert("broken".into(), json!("not-an-entry"));
        entries.get_mut("heartbeat").unwrap()["enabled"] = json!(true);
        write_schedules(temp.path(), entries);
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        let schedules = read_json(&temp.path().join("config/schedules.json"));
        let removed = host_unscheduled().contains(&"backup:offload");
        if removed {
            assert!(schedules.get(&name).is_none());
        } else {
            assert_eq!(schedules[&name]["enabled"], json!(true));
            // This plain iOS fixture has no installed original native runner.
            // Other supported hosts can execute the actual disabled skip.
            let expected = if cfg!(target_os = "ios") {
                "failed"
            } else {
                "success"
            };
            wait_until(|| {
                scheduler_field(temp.path(), &name, "last_status").as_deref() == Some(expected)
            });
            let terminal = host
                .queue()
                .history()
                .into_iter()
                .find(|record| record.scheduler_name.as_deref() == Some(name.as_str()))
                .expect("actual offload invocation");
            assert_eq!(
                terminal.exit_status,
                if cfg!(target_os = "ios") {
                    "error"
                } else {
                    "ok"
                }
            );
            assert_eq!(terminal.scheduler_name.as_deref(), Some(name.as_str()));
        }
        assert_eq!(
            schedules["custom-shell"]["cmd"],
            json!(["echo", "divergent"])
        );
        assert_eq!(schedules["broken"], json!("not-an-entry"));
        wait_until(|| {
            scheduler_field(temp.path(), "custom-shell", "last_status")
                == Some("uncompleted-hold".into())
                && scheduler_field(temp.path(), "heartbeat", "last_status")
                    == Some("success".into())
        });
        assert_ne!(
            scheduler_field(temp.path(), "custom-shell", "last_status").as_deref(),
            Some("success")
        );
        let shell = host
            .queue()
            .history()
            .into_iter()
            .find(|record| record.scheduler_name.as_deref() == Some("custom-shell"))
            .expect("shell hold row");
        assert_ne!(shell.exit_status, "ok");
        assert_eq!(heartbeat_events(temp.path(), "pass.outcome"), 1);
        host.shutdown().unwrap();
        assert_eq!(fs::read(&config_path).unwrap(), config_before);
    }

    #[test]
    fn offload_with_unavailable_execution_records_failure() {
        if host_unscheduled().contains(&"backup:offload") {
            return;
        }
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        let config_path = temp.path().join("config/journal.json");
        let mut config = read_json(&config_path);
        config["backup"] = json!({"enabled":true,"mode":"byo","offload":{"enabled":true}});
        fs::write(&config_path, config.to_string()).unwrap();
        let name = schedule_name("backup:offload");
        let mut entries = quiet_entries();
        entries.get_mut(&name).unwrap()["enabled"] = json!(true);
        write_schedules(temp.path(), entries);
        let mut backup = BackupWebDeps::new(temp.path().to_path_buf());
        backup.executable = temp.path().join("missing-restic-owned-test");
        let host = ForegroundProcessingHost::open_at(
            temp.path(),
            &payload,
            ScheduleNow::in_zone(
                "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap(),
                jiff::tz::TimeZone::UTC,
            ),
            backup,
        )
        .unwrap();
        wait_until(|| {
            scheduler_field(temp.path(), &name, "last_status").as_deref() == Some("failed")
        });
        let terminal = host
            .queue()
            .history()
            .into_iter()
            .find(|row| row.scheduler_name.as_deref() == Some(name.as_str()))
            .unwrap();
        assert_ne!(terminal.exit_status, "ok");
        host.shutdown().unwrap();
        assert_only_stall_saved(&config_path, &config, "archive_failed");
    }

    #[test]
    fn second_open_runs_a_due_entry_and_skips_a_name_added_then() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let start = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let mut entries = quiet_entries();
        entries.insert(
            "heartbeat".into(),
            json!({
                "cmd": canonical_journal_command(["heartbeat"]),
                "every": "5m",
                "enabled": true,
                "max_runtime": "10m",
            }),
        );
        write_schedules(temp.path(), entries);
        write_scheduler_state(
            temp.path(),
            json!({"heartbeat": {"last_run": start.as_second() as f64}}),
        );
        let first = open_host(temp.path(), &payload, start);
        assert!(scheduler_field(temp.path(), "heartbeat", "last_status").is_none());
        drop(first);
        let mut schedules = read_json(&temp.path().join("config/schedules.json"));
        schedules.as_object_mut().unwrap().remove("cadence");
        fs::write(
            temp.path().join("config/schedules.json"),
            serde_json::to_vec_pretty(&schedules).unwrap(),
        )
        .unwrap();
        let later = start + jiff::SignedDuration::from_mins(6);
        let second = open_host(temp.path(), &payload, later);
        wait_until(|| {
            scheduler_field(temp.path(), "heartbeat", "last_status") == Some("success".into())
        });
        let reference = scheduler_field(temp.path(), "heartbeat", "last_ref").unwrap();
        assert!(reference.starts_with("sched:heartbeat:"));
        assert!(scheduler_field(temp.path(), "cadence", "last_status").is_none());
        let schedules = read_json(&temp.path().join("config/schedules.json"));
        assert!(schedules.get("cadence").is_some());
        assert_eq!(
            schedules["maintenance:speakers:consolidate-pool"]["enabled"],
            json!(false)
        );
        drop(second);
    }

    #[test]
    fn scheduled_owner_voice_cleanup_deletes_once_and_preserves_owner_choices() {
        use sha2::{Digest, Sha256};
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let now = Timestamp::now();
        let day = now.strftime("%Y%m%d").to_string();
        let segment = temp
            .path()
            .join("chronicle")
            .join(&day)
            .join("voice/120000_300");
        fs::create_dir_all(&segment).unwrap();
        let original = segment.join("120000_300.m4a");
        let transcript = segment.join("120000_300.jsonl");
        let audio = b"synthetic owner-voice original";
        fs::write(&original, audio).unwrap();
        let header = json!({"raw":"120000_300.m4a","_solstone_processing":{
            "schema":solstone_core_processing_record::vocab::SCHEMA,"state":"analyzed","reason_code":"ok","handler":"transcribe",
            "attempted_at":solstone_core_time::utc_rfc3339(now),"input_size":audio.len(),"owner_voice_filter":true,
            "owner_voice":{"version":1,"speech_s":10.0,"kept_s":6.0,"left_out_s":4.0,"windows_scored":5,"windows_kept":3,
                "original":{"name":"120000_300.m4a","size":audio.len(),"sha256":format!("{:x}",Sha256::digest(audio))},"print":{"sha256":"0".repeat(64)}}
        }});
        fs::write(
            &transcript,
            format!("{header}\n{{\"start\":\"12:00:01\",\"text\":\"kept words\"}}\n"),
        )
        .unwrap();
        let name = "maintenance:retention:owner-voice-originals";
        let mut entries = quiet_entries();
        entries.get_mut(name).unwrap()["enabled"] = json!(true);
        write_schedules(temp.path(), entries);
        let config_before = fs::read(temp.path().join("config/journal.json")).unwrap();
        let host = open_host(temp.path(), &payload, now);
        wait_until(|| {
            scheduler_field(temp.path(), name, "last_status").as_deref() == Some("success")
        });
        assert!(!original.exists());
        assert!(
            fs::read_to_string(&transcript)
                .unwrap()
                .contains("kept words")
        );
        let events = fs::read_to_string(segment.join("events.jsonl")).unwrap();
        assert_eq!(events.matches("owner_voice_raw_release").count(), 1);
        assert_eq!(
            read_json(&temp.path().join("config/schedules.json"))["daily_time"],
            "00:15"
        );
        assert_eq!(
            read_json(&temp.path().join("config/schedules.json"))["weekly_time"],
            "03:15"
        );
        assert_eq!(
            fs::read(temp.path().join("config/journal.json")).unwrap(),
            config_before
        );
        host.request_stop();
        host.shutdown().unwrap();
        drop(host);
        let reopened = open_host(temp.path(), &payload, now);
        assert_eq!(
            fs::read_to_string(segment.join("events.jsonl")).unwrap(),
            events
        );
        assert_eq!(
            fs::read(temp.path().join("config/journal.json")).unwrap(),
            config_before
        );
        drop(reopened);
    }

    #[cfg(all(unix, not(target_os = "ios")))]
    #[test]
    fn offload_accepted_primary_ref_waits_for_actual_bus_publication() {
        use solstone_core_backup_web::maintenance::PlannedOffloadDisposition;
        use solstone_core_callosum::{
            CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
            CallosumSocketServer,
        };
        struct ClearHook;
        impl Drop for ClearHook {
            fn drop(&mut self) {
                *super::scheduled_commands::OFFLOAD_RECEIVING_HOOK
                    .lock()
                    .unwrap_or_else(|p| p.into_inner()) = None;
            }
        }
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        let config_path = temp.path().join("config/journal.json");
        let mut config = read_json(&config_path);
        config["backup"] = json!({"enabled":true,"mode":"byo","offload":{"enabled":false}});
        fs::write(&config_path, config.to_string()).unwrap();
        let config_before = fs::read(&config_path).unwrap();
        write_schedules(temp.path(), quiet_entries());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let socket = temp.path().join("health/callosum.sock");
        let bus = runtime
            .block_on(CallosumSocketServer::bind(&socket))
            .unwrap();
        let mut observer = runtime.block_on(async {
            let mut observer = CallosumSocketConnection::new(&socket, Map::new());
            observer.start();
            tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    match observer.next_event().await {
                        Some(CallosumReceiveEvent::Continuity {
                            phase: CallosumConnectionPhase::Connected,
                            ..
                        }) => {
                            assert!(observer.emit(
                                "supervisor",
                                "status",
                                Map::from_iter([("offload_ref_observer".into(), json!(true)),])
                            ));
                        }
                        Some(CallosumReceiveEvent::Envelope { envelope, .. })
                            if envelope.extra.get("offload_ref_observer") == Some(&json!(true)) =>
                        {
                            break;
                        }
                        _ => {}
                    }
                }
            })
            .await
            .unwrap();
            observer
        });
        let host = open_host(
            temp.path(),
            &payload,
            "2030-01-01T12:00:00Z".parse::<Timestamp>().unwrap(),
        );
        let (entered_send, entered) = std::sync::mpsc::channel();
        let wanted = temp.path().to_path_buf();
        *super::scheduled_commands::OFFLOAD_RECEIVING_HOOK
            .lock()
            .unwrap() = Some(Arc::new(move |root, outcome, reference| {
            if root.canonical_path() == wanted {
                entered_send
                    .send((reference.to_owned(), outcome.disposition()))
                    .unwrap();
            }
        }));
        let _hook = ClearHook;
        let reference = submit_owner_maintenance(&host.root, "backup:offload").unwrap();
        let reached = entered.recv_timeout(Duration::from_secs(5));
        // The actual leaf has returned, while the real broker cannot run its
        // accept/publish loop outside block_on on this current-thread runtime.
        std::thread::sleep(Duration::from_millis(100));
        let retired_before_publication = host
            .queue()
            .history()
            .iter()
            .any(|row| row.reference == reference);
        let (terminal, completed) = runtime.block_on(async {
            let receive = async {
                tokio::time::timeout(Duration::from_secs(10), async {
                    loop {
                        if let Some(CallosumReceiveEvent::Envelope { envelope, .. }) =
                            observer.next_event().await
                            && envelope.tract == "supervisor"
                            && envelope.event == "stopped"
                            && envelope.extra.get("service") == Some(&json!("backup"))
                            && envelope.extra.get("routine") == Some(&json!("backup:offload"))
                            && envelope.extra.get("ref") == Some(&json!(&reference))
                        {
                            return envelope;
                        }
                    }
                })
                .await
            };
            let completed = async {
                tokio::time::timeout(Duration::from_secs(10), async {
                    loop {
                        if let Some(row) = host
                            .queue()
                            .history()
                            .into_iter()
                            .find(|row| row.reference == reference)
                        {
                            return row;
                        }
                        tokio::time::sleep(Duration::from_millis(1)).await;
                    }
                })
                .await
            };
            tokio::join!(receive, completed)
        });
        host.shutdown().unwrap();
        runtime.block_on(async {
            observer.stop().await;
            bus.stop().await;
        });
        let reached = reached.expect("actual leaf reached its receiving boundary");
        assert_eq!(reached.0, reference);
        assert_eq!(reached.1, PlannedOffloadDisposition::Skipped);
        assert!(
            !retired_before_publication,
            "accepted callable retired before actual publication"
        );
        let terminal = terminal.expect("actual broker terminal within unchanged10s bound");
        assert_eq!(terminal.extra["ref"], reference);
        assert_eq!(terminal.extra["exit_code"], 0);
        assert_eq!(completed.unwrap().exit_status, "ok");
        assert_eq!(fs::read(&config_path).unwrap(), config_before);
    }

    #[test]
    fn scheduled_backup_dispatch_retains_publication_until_the_real_bus_echoes() {
        use solstone_core_callosum::{
            CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
            CallosumSocketServer,
        };
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        write_schedules(temp.path(), quiet_entries());
        // This runtime has no worker threads. Outside block_on the real bus
        // cannot accept or publish the new terminal, even if its kernel socket
        // has accepted the producer's write.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let socket = temp.path().join("health/callosum.sock");
        let bus = runtime
            .block_on(CallosumSocketServer::bind(&socket))
            .unwrap();
        let (mut observer, host) = runtime.block_on(async {
            let mut observer = CallosumSocketConnection::new(&socket, Map::new());
            observer.start();
            tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    match observer.next_event().await {
                        Some(CallosumReceiveEvent::Continuity {
                            phase: CallosumConnectionPhase::Connected,
                            ..
                        }) => {
                            observer.emit(
                                "supervisor",
                                "status",
                                Map::from_iter([("backup_echo_observer".into(), json!(true))]),
                            );
                        }
                        Some(CallosumReceiveEvent::Envelope { envelope, .. })
                            if envelope.extra.get("backup_echo_observer") == Some(&json!(true)) =>
                        {
                            break;
                        }
                        _ => {}
                    }
                }
            })
            .await
            .unwrap();
            let journal = temp.path().to_path_buf();
            let payload = payload.clone();
            let host = tokio::task::spawn_blocking(move || {
                open_host(
                    &journal,
                    &payload,
                    "2030-01-01T12:00:00Z".parse::<Timestamp>().unwrap(),
                )
            })
            .await
            .unwrap();
            (observer, host)
        });
        let (done_send, done) = std::sync::mpsc::channel();
        let (settled_send, settled) = tokio::sync::oneshot::channel();
        let worker = std::thread::spawn(move || {
            let result =
                host.execute_worker_command(&owned(&["maintenance", "run", "backup:verify"]));
            done_send.send(result).unwrap();
            settled_send.send(result).unwrap();
            host
        });
        let before_bus_progress = done.recv_timeout(Duration::from_millis(100));
        let (terminal, completed) = runtime.block_on(async {
            let terminal = async {
                tokio::time::timeout(Duration::from_secs(10), async {
                    loop {
                        if let Some(CallosumReceiveEvent::Envelope { envelope, .. }) =
                            observer.next_event().await
                            && envelope.tract == "supervisor"
                            && envelope.event == "stopped"
                            && envelope.extra.get("service") == Some(&json!("backup"))
                            && envelope.extra.get("routine") == Some(&json!("backup:verify"))
                        {
                            return envelope;
                        }
                    }
                })
                .await
            };
            tokio::join!(terminal, settled)
        });
        // Settle all native ownership even when the pre-fix control fails.
        let host = worker.join().unwrap();
        host.shutdown().unwrap();
        runtime.block_on(async {
            observer.stop().await;
            bus.stop().await;
        });
        assert!(
            matches!(
                before_bus_progress,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ),
            "dispatcher returned before the real bus could publish: {before_bus_progress:?}; terminal={terminal:?}"
        );
        assert_eq!(completed.unwrap(), 0);
        let terminal = terminal.expect("same10s terminal receipt bound");
        assert_eq!(terminal.extra["exit_code"], 0);
        assert_eq!(terminal.extra["ref"], "scheduled-backup:verify");
    }

    #[cfg(all(unix, not(target_os = "ios")))]
    #[test]
    fn offload_held_receipt_preserves_actual_unused_retirement_custody() {
        use solstone_core_backup_web::{BackupRouteDrain, maintenance::PlannedOffloadDisposition};
        use solstone_core_callosum::{
            CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
            CallosumSocketServer,
        };
        use solstone_core_installed_payload::{
            COMPILED_VERSION, INSTALLED_PAYLOAD_MANIFEST, PRODUCT, compiled_target,
            render_installed_payload,
        };
        use solstone_core_journal_io::{
            activity::{ActivityLease, TeardownLease},
            media::MediaPrimitive,
        };
        struct ClearHooks;
        impl Drop for ClearHooks {
            fn drop(&mut self) {
                *super::scheduled_commands::OFFLOAD_RECEIVING_HOOK
                    .lock()
                    .unwrap_or_else(|p| p.into_inner()) = None;
                *super::scheduled_commands::OFFLOAD_RETIREMENT_FAULT
                    .lock()
                    .unwrap_or_else(|p| p.into_inner()) = None;
            }
        }
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        for primitive in [
            MediaPrimitive::CarrierRetirementRootSync,
            MediaPrimitive::CarrierRetirementConfirmation,
        ] {
            let (temp, payload) = journal_fixture();
            let config_path = temp.path().join("config/journal.json");
            let mut config = read_json(&config_path);
            config["backup"] = json!({
                "enabled":true, "mode":"byo", "daily_key":"synthetic-readback-password", "recovery_key":"0".repeat(64),
                "offload":{"enabled":true,"floor_bytes":null,"budget_bytes":0},
                "destination":{"backend":"s3","repository":"s3:bucket/prefix","credentials":{"access_key_id":"synthetic-access","secret_access_key":"synthetic-secret"}}
            });
            fs::write(&config_path, config.to_string()).unwrap();
            write_schedules(temp.path(), quiet_entries());
            let package = tempfile::tempdir().unwrap();
            fs::create_dir_all(package.path().join("bin")).unwrap();
            fs::create_dir_all(package.path().join("lib/solstone-restic")).unwrap();
            fs::write(package.path().join("bin/solstone"), b"launcher").unwrap();
            // The maintained package admission is real; this preflight-only
            // fixture must retire an unused carrier before any tool invocation.
            fs::write(
                package.path().join("lib/solstone-restic/restic"),
                b"unused preflight tool",
            )
            .unwrap();
            let manifest = render_installed_payload(
                package.path(),
                PRODUCT,
                COMPILED_VERSION,
                compiled_target(),
                "fixture-commit",
            )
            .unwrap();
            let manifest_path = package.path().join(INSTALLED_PAYLOAD_MANIFEST);
            fs::create_dir_all(manifest_path.parent().unwrap()).unwrap();
            fs::write(manifest_path, manifest).unwrap();
            let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
            let mut deps = BackupWebDeps::with_root(Arc::clone(&root)).unwrap();
            deps.executable = package.path().join("bin/solstone");
            let lifetime = deps.lifetime();
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap();
            let socket = temp.path().join("health/callosum.sock");
            let bus = runtime
                .block_on(CallosumSocketServer::bind(&socket))
                .unwrap();
            let mut observer = runtime.block_on(async {
                let mut observer = CallosumSocketConnection::new(&socket, Map::new());
                observer.start();
                tokio::time::timeout(Duration::from_secs(5), async {
                    loop {
                        match observer.next_event().await {
                            Some(CallosumReceiveEvent::Continuity {
                                phase: CallosumConnectionPhase::Connected,
                                ..
                            }) => {
                                observer.emit(
                                    "supervisor",
                                    "status",
                                    Map::from_iter([("held_offload_observer".into(), json!(true))]),
                                );
                            }
                            Some(CallosumReceiveEvent::Envelope { envelope, .. })
                                if envelope.extra.get("held_offload_observer")
                                    == Some(&json!(true)) =>
                            {
                                break;
                            }
                            _ => {}
                        }
                    }
                })
                .await
                .unwrap();
                observer
            });
            let host = ForegroundProcessingHost::open_bound(
                Arc::clone(&root),
                &payload,
                ScheduleNow::in_zone(
                    "2030-01-01T12:00:00Z".parse::<Timestamp>().unwrap(),
                    jiff::tz::TimeZone::UTC,
                ),
                None,
                Arc::new(|| false),
                Arc::new(AtomicBool::new(false)),
                deps,
                false,
            )
            .unwrap();
            let fired = Arc::new(AtomicBool::new(false));
            *super::scheduled_commands::OFFLOAD_RETIREMENT_FAULT
                .lock()
                .unwrap() = Some(super::scheduled_commands::OffloadRetirementFault {
                root: temp.path().to_path_buf(),
                primitive,
                fired: Arc::clone(&fired),
            });
            let (entered_send, entered) = std::sync::mpsc::channel();
            let (release_send, release) = std::sync::mpsc::channel();
            let release = Mutex::new(release);
            let wanted = temp.path().to_path_buf();
            *super::scheduled_commands::OFFLOAD_RECEIVING_HOOK
                .lock()
                .unwrap() = Some(Arc::new(move |root, outcome, reference| {
                if root.canonical_path() == wanted {
                    entered_send
                        .send((
                            reference.to_owned(),
                            outcome.disposition(),
                            crate::backup::offload_outcome_exit(outcome),
                            outcome.report().cloned(),
                        ))
                        .unwrap();
                    release
                        .lock()
                        .unwrap()
                        .recv_timeout(Duration::from_secs(5))
                        .unwrap();
                }
            }));
            let _hooks = ClearHooks;
            let reference = submit_owner_maintenance(&root, "backup:offload").unwrap();
            let reached = entered.recv_timeout(Duration::from_secs(5));
            let activity_busy = ActivityLease::try_acquire(Arc::clone(&root)).is_err();
            let teardown_busy = TeardownLease::try_acquire(Arc::clone(&root)).is_err();
            lifetime.request_stop();
            let before_receive = lifetime.drain(
                runtime.handle(),
                Instant::now() + Duration::from_millis(100),
            );
            let _ = release_send.send(());
            let terminal = runtime.block_on(async {
                tokio::time::timeout(Duration::from_secs(10), async {
                    loop {
                        if let Some(CallosumReceiveEvent::Envelope { envelope, .. }) =
                            observer.next_event().await
                            && envelope.event == "stopped"
                            && envelope.tract == "supervisor"
                            && envelope.extra.get("ref") == Some(&json!(&reference))
                            && envelope.extra.get("routine") == Some(&json!("backup:offload"))
                        {
                            return envelope;
                        }
                    }
                })
                .await
            });
            let until = Instant::now() + Duration::from_secs(5);
            while !host
                .queue()
                .history()
                .iter()
                .any(|row| row.reference == reference)
                && Instant::now() < until
            {
                std::thread::sleep(Duration::from_millis(1));
            }
            let history = host
                .queue()
                .history()
                .into_iter()
                .find(|row| row.reference == reference);
            host.shutdown().unwrap();
            let after_receive = lifetime.clone().drain(
                runtime.handle(),
                Instant::now() + Duration::from_millis(100),
            );
            runtime.block_on(async {
                observer.stop().await;
                bus.stop().await;
            });
            let reached = reached.expect("actual offload leaf returned its current held outcome");
            assert!(
                fired.load(Ordering::Acquire),
                "the actual unused-carrier retirement primitive must run: {primitive:?}; outcome={reached:?}"
            );
            assert_eq!(reached.0, reference);
            assert_eq!(reached.1, PlannedOffloadDisposition::Held, "{reached:?}");
            assert_eq!(reached.2, UNCOMPLETED_HOLD_EXIT);
            assert!(
                reached.3.is_some(),
                "current failed preflight report is retained"
            );
            assert!(
                activity_busy && teardown_busy,
                "actual original-root leases remain held at receiving"
            );
            assert_eq!(before_receive, BackupRouteDrain::Pending);
            assert_eq!(
                after_receive,
                BackupRouteDrain::Pending,
                "receipt and callable join do not settle retained native custody"
            );
            let terminal = terminal.expect("actual accepted-reference held receipt");
            assert_eq!(terminal.extra["service"], "backup");
            assert_eq!(terminal.extra["ref"], reference);
            assert_eq!(terminal.extra["exit_code"], UNCOMPLETED_HOLD_EXIT);
            assert_eq!(
                history.expect("current invocation history").exit_status,
                "error"
            );
            assert!(ActivityLease::try_acquire(Arc::clone(&root)).is_err());
            assert!(TeardownLease::try_acquire(Arc::clone(&root)).is_err());
            // Offload is on without a floor, which the journal never saves.
            assert_only_stall_saved(&config_path, &config, "unexpected_error");
        }
    }

    #[cfg(all(unix, not(target_os = "ios")))]
    #[test]
    fn offload_stop_joins_the_accepted_publisher_without_a_broker_echo() {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixListener;
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        let config_path = temp.path().join("config/journal.json");
        let mut config = read_json(&config_path);
        config["backup"] = json!({"enabled":true,"mode":"byo","offload":{"enabled":false}});
        fs::write(&config_path, config.to_string()).unwrap();
        let config_before = fs::read(&config_path).unwrap();
        write_schedules(temp.path(), quiet_entries());
        let socket = temp.path().join("health/callosum.sock");
        fs::create_dir_all(socket.parent().unwrap()).unwrap();
        let endpoint = solstone_core_callosum::endpoint_path(&socket).unwrap();
        let listener = UnixListener::bind(endpoint.as_ref()).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stopped = Arc::new(AtomicBool::new(false));
        let peer_stop = Arc::clone(&stopped);
        let (reached_send, reached) = std::sync::mpsc::channel();
        let (release_send, release) = std::sync::mpsc::channel();
        let peer = std::thread::spawn(move || {
            while !peer_stop.load(Ordering::Acquire) {
                let (stream, _) = match listener.accept() {
                    Ok(peer) => peer,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(1));
                        continue;
                    }
                    Err(error) => panic!("controlled offload broker accept: {error}"),
                };
                stream
                    .set_read_timeout(Some(Duration::from_millis(100)))
                    .unwrap();
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    continue;
                }
                let fields: serde_json::Value = serde_json::from_str(&line).unwrap();
                if fields["service"] == "backup"
                    && fields["event"] == "stopped"
                    && fields["routine"] == "backup:offload"
                {
                    reached_send.send(fields).unwrap();
                    let _ = release.recv_timeout(Duration::from_secs(5));
                    break;
                }
                let _ = reader.get_mut().write_all(line.as_bytes());
            }
        });
        let host = Arc::new(open_host(
            temp.path(),
            &payload,
            "2030-01-01T12:00:00Z".parse::<Timestamp>().unwrap(),
        ));
        let reference = submit_owner_maintenance(&host.root, "backup:offload").unwrap();
        let frame = reached.recv_timeout(Duration::from_secs(5));
        let retired_without_echo = host
            .queue()
            .history()
            .iter()
            .any(|row| row.reference == reference);
        host.request_stop();
        let stopping = Arc::clone(&host);
        let (joined_send, joined) = std::sync::mpsc::channel();
        let retirement = std::thread::spawn(move || {
            joined_send.send(stopping.shutdown()).unwrap();
        });
        let stop_result = joined.recv_timeout(Duration::from_secs(3));
        let _ = release_send.send(());
        stopped.store(true, Ordering::Release);
        peer.join().unwrap();
        retirement.join().unwrap();
        let frame = frame.expect("accepted offload reached the real withheld broker");
        assert_eq!(frame["ref"], reference);
        assert_eq!(
            frame["exit_code"], 0,
            "actual disabled skip remains the native outcome"
        );
        assert!(
            !retired_without_echo,
            "offload returned before confirmation or timeout"
        );
        stop_result
            .expect("Stop joins within the existing2s publication budget")
            .unwrap();
        assert!(!host.queue().contains_reference(&reference));
        assert_eq!(fs::read(&config_path).unwrap(), config_before);

        // The actual disabled leaf can still be distinguished from its failed
        // receiving boundary. No synthetic success envelope is substituted.
        let deps = BackupWebDeps::with_root(Arc::clone(&host.root)).unwrap();
        let outcome = solstone_core_backup_web::maintenance::run_planned_offload(
            Arc::clone(&host.root),
            &deps,
            Arc::new(|| Ok(())),
        );
        assert_eq!(
            outcome.disposition(),
            solstone_core_backup_web::maintenance::PlannedOffloadDisposition::Skipped
        );
        assert!(
            crate::backup::report_scheduled_offload_terminal(&host.root, &outcome, &reference)
                .is_err()
        );
    }

    #[cfg(all(unix, not(target_os = "ios")))]
    #[test]
    fn offload_receiving_refuses_a_replacement_root_without_writing_it() {
        use solstone_core_backup_web::maintenance::PlannedOffloadDisposition;
        struct ClearHook;
        impl Drop for ClearHook {
            fn drop(&mut self) {
                *super::scheduled_commands::OFFLOAD_RECEIVING_HOOK
                    .lock()
                    .unwrap_or_else(|p| p.into_inner()) = None;
            }
        }
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        let mut config = read_json(&temp.path().join("config/journal.json"));
        config["backup"] = json!({"enabled":true,"mode":"byo","offload":{"enabled":false}});
        fs::write(temp.path().join("config/journal.json"), config.to_string()).unwrap();
        write_schedules(temp.path(), quiet_entries());
        let host = open_host(
            temp.path(),
            &payload,
            "2030-01-01T12:00:00Z".parse::<Timestamp>().unwrap(),
        );
        let (entered_send, entered) = std::sync::mpsc::channel();
        let (release_send, release) = std::sync::mpsc::channel();
        let release = Mutex::new(release);
        let wanted = temp.path().to_path_buf();
        *super::scheduled_commands::OFFLOAD_RECEIVING_HOOK
            .lock()
            .unwrap() = Some(Arc::new(move |root, outcome, reference| {
            if root.canonical_path() == wanted {
                entered_send
                    .send((reference.to_owned(), outcome.disposition()))
                    .unwrap();
                release
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap();
            }
        }));
        let _hook = ClearHook;
        let reference = submit_owner_maintenance(&host.root, "backup:offload").unwrap();
        let reached = entered.recv_timeout(Duration::from_secs(5));
        let parked = tempfile::tempdir().unwrap();
        fs::rename(temp.path(), parked.path().join("original")).unwrap();
        fs::create_dir(temp.path()).unwrap();
        let _ = release_send.send(());
        let until = Instant::now() + Duration::from_secs(5);
        while !host
            .queue()
            .history()
            .iter()
            .any(|row| row.reference == reference)
            && Instant::now() < until
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        host.shutdown().unwrap();
        let reached = reached.expect("actual leaf returned before namespace replacement");
        assert_eq!(reached, (reference, PlannedOffloadDisposition::Skipped));
        assert!(host.root.revalidate_canonical_binding().is_err());
        assert_eq!(
            fs::read_dir(temp.path()).unwrap().count(),
            0,
            "receiving must not create a bus endpoint or other data in a replacement root"
        );
    }

    #[test]
    #[cfg(unix)]
    fn scheduled_backup_broker_failure_is_explicit_and_stop_joins_the_publisher() {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixListener;
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        write_schedules(temp.path(), quiet_entries());
        let socket = temp.path().join("health/callosum.sock");
        fs::create_dir_all(socket.parent().unwrap()).unwrap();
        let endpoint = solstone_core_callosum::endpoint_path(&socket).unwrap();
        let listener = UnixListener::bind(endpoint.as_ref()).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stopped = Arc::new(AtomicBool::new(false));
        let peer_stop = Arc::clone(&stopped);
        let (reached_send, reached) = std::sync::mpsc::channel();
        let (release_send, release) = std::sync::mpsc::channel();
        let peer = std::thread::spawn(move || {
            while !peer_stop.load(Ordering::Acquire) {
                let (stream, _) = match listener.accept() {
                    Ok(peer) => peer,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(1));
                        continue;
                    }
                    Err(error) => panic!("controlled broker accept: {error}"),
                };
                stream
                    .set_read_timeout(Some(Duration::from_millis(100)))
                    .unwrap();
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    continue;
                }
                let fields: serde_json::Value = serde_json::from_str(&line).unwrap();
                if fields["service"] == "backup" && fields["event"] == "stopped" {
                    reached_send.send(fields).unwrap();
                    // Keep a live transport while withholding publication/echo.
                    let _ = release.recv_timeout(Duration::from_secs(5));
                    break;
                }
                let _ = reader.get_mut().write_all(line.as_bytes());
            }
        });
        let now = "2030-01-01T12:00:00Z".parse::<Timestamp>().unwrap();
        let mut entries = quiet_entries();
        entries.get_mut(&schedule_name("backup:verify")).unwrap()["enabled"] = json!(true);
        write_schedules(temp.path(), entries);
        let host = Arc::new(open_host(temp.path(), &payload, now));
        let published_frame = reached.recv_timeout(Duration::from_secs(5));
        host.request_stop();
        let stopping = Arc::clone(&host);
        let (joined_send, joined) = std::sync::mpsc::channel();
        let retirement = std::thread::spawn(move || {
            joined_send.send(stopping.shutdown()).unwrap();
        });
        let stop_result = joined.recv_timeout(Duration::from_secs(3));
        let _ = release_send.send(());
        stopped.store(true, Ordering::Release);
        peer.join().unwrap();
        retirement.join().unwrap();
        let frame = published_frame.expect("actual dispatcher reached withheld publication");
        assert_eq!(frame["routine"], "backup:verify");
        assert_eq!(
            frame["exit_code"], 0,
            "native unconfigured skip disposition remains authoritative"
        );
        stop_result
            .expect("Stop joins within the existing2s publication budget")
            .unwrap();
        // Publication failure is distinct from the already-settled native work.
        let deps = BackupWebDeps::new(temp.path().to_path_buf());
        let checkpoint: Arc<dyn Fn() -> Result<(), String> + Send + Sync> = Arc::new(|| Ok(()));
        let outcome = crate::backup::settle_embedded_backup(
            &host.root,
            solstone_core_maintenance::EmbeddedBackupRoutine::Verify,
            &deps,
            "failed-publication-control",
            &checkpoint,
        );
        assert_eq!(crate::backup::outcome_exit(&outcome), 0);
        assert!(
            crate::backup::report_scheduled_terminal(&host.root, &outcome).is_err(),
            "a closed broker cannot report confirmed publication"
        );
    }

    #[test]
    fn scheduled_backup_terminals_reach_bus_and_general_requests_keep_existing_owners() {
        use solstone_core_callosum::{
            CallosumConnectionPhase, CallosumReceiveEvent, CallosumSocketConnection,
            CallosumSocketServer,
        };
        let _lock = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (temp, payload) = journal_fixture();
        let mut entries = quiet_entries();
        for id in ["backup:run", "backup:verify", "backup:prune"] {
            entries.get_mut(&schedule_name(id)).unwrap()["enabled"] = json!(true);
        }
        write_schedules(temp.path(), entries);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let socket = temp.path().join("health/callosum.sock");
        let bus = runtime
            .block_on(CallosumSocketServer::bind(&socket))
            .unwrap();
        let mut observer = runtime.block_on(async {
            let mut observer = CallosumSocketConnection::new(&socket, Map::new());
            observer.start();
            tokio::time::timeout(Duration::from_secs(5), async {
                loop {
                    match observer.next_event().await {
                        Some(CallosumReceiveEvent::Continuity {
                            phase: CallosumConnectionPhase::Connected,
                            ..
                        }) => {
                            observer.emit(
                                "supervisor",
                                "status",
                                Map::from_iter([("scheduled_backup_observer".into(), json!(true))]),
                            );
                        }
                        Some(CallosumReceiveEvent::Envelope { envelope, .. })
                            if envelope.extra.get("scheduled_backup_observer")
                                == Some(&json!(true)) =>
                        {
                            break;
                        }
                        _ => {}
                    }
                }
            })
            .await
            .unwrap();
            observer
        });
        // Backup is intentionally unconfigured: these are real native skip
        // terminals, testing dispatch/publication separately from FC4's
        // eligible repository and target-native leaf proofs.
        let now = "2030-01-01T12:00:00Z".parse::<Timestamp>().unwrap();
        let mut host = open_host(temp.path(), &payload, now);
        let terminal = runtime.block_on(async {
            let mut terminal = BTreeSet::new();
            tokio::time::timeout(Duration::from_secs(10), async {
                while terminal.len() < 3 {
                    match observer.next_event().await {
                        Some(CallosumReceiveEvent::Envelope { envelope, .. })
                            if envelope.tract == "supervisor"
                                && envelope.event == "stopped"
                                && envelope.extra.get("service") == Some(&json!("backup")) =>
                        {
                            assert_eq!(
                                envelope.extra["exit_code"], 0,
                                "actual scheduled backup terminal: {:?}; history={:?}; generation={}; stop={}; failed={}; root_binding={:?}",
                                envelope.extra,
                                host.queue().history(),
                                host.generation,
                                host.stop.load(Ordering::SeqCst),
                                host.failed.load(Ordering::SeqCst),
                                host.root.revalidate_canonical_binding(),
                            );
                            terminal.insert(envelope.extra["routine"].as_str().unwrap().to_owned());
                        }
                        _ => {}
                    }
                }
            })
            .await
            .unwrap_or_else(|error| panic!(
                "scheduled backup terminal wait: {error}; observed={terminal:?}; history={:?}; scheduler={:?}; bus_clients={}; saturated={}; evictions={}; malformed={}; root={}",
                host.queue().history(),
                fs::read_to_string(temp.path().join("health/scheduler.json")),
                bus.client_count(), bus.broadcast_saturation_drops(), bus.stalled_client_evictions(), bus.malformed_frame_drops(),
                temp.path().display(),
            ));
            terminal
        });
        assert_eq!(
            terminal,
            BTreeSet::from([
                "backup:run".into(),
                "backup:verify".into(),
                "backup:prune".into()
            ])
        );
        wait_until(|| {
            ["backup:run", "backup:verify", "backup:prune"]
                .iter()
                .all(|id| {
                    scheduler_field(temp.path(), &schedule_name(id), "last_status").as_deref()
                        == Some("success")
                })
        });
        host.stop_discovery_for_test();
        host.start_workers().unwrap(); // Reflected subscription witness.
        for (reference, command) in [
            (
                "manual-backup-existing-owner",
                canonical_journal_command(["maintenance", "run", "backup:run"]),
            ),
            (
                "manual-brain-existing-owner",
                canonical_journal_command(["brain", "refresh"]),
            ),
            (
                "manual-general-control",
                canonical_journal_command(["heartbeat"]),
            ),
        ] {
            assert!(observer.emit(
                "supervisor",
                "request",
                Map::from_iter([
                    ("cmd".into(), json!(command)),
                    ("ref".into(), json!(reference)),
                ])
            ));
        }
        wait_until(|| {
            host.queue()
                .history()
                .iter()
                .any(|row| row.reference == "manual-general-control" && row.exit_status == "ok")
        });
        assert!(
            !host.queue().history().iter().any(|row| {
                matches!(
                    row.reference.as_str(),
                    "manual-backup-existing-owner" | "manual-brain-existing-owner"
                )
            }),
            "general subscriber must not duplicate existing service owners"
        );
        assert_eq!(heartbeat_events(temp.path(), "pass.outcome"), 1);
        // Observe the subscriber's real admission result before clearing the
        // hold, so buffering or a delayed client cannot masquerade as refusal.
        let old_log = temp.path().join("tokens/20200101.jsonl");
        fs::create_dir_all(old_log.parent().unwrap()).unwrap();
        fs::write(&old_log, b"keep until a fresh post-restore request\n").unwrap();
        let (submitted, receipts) = std::sync::mpsc::channel();
        *REQUEST_SUBMITTED.lock().unwrap() = Some(submitted);
        struct ClearRequestReceipt;
        impl Drop for ClearRequestReceipt {
            fn drop(&mut self) {
                REQUEST_SUBMITTED.lock().unwrap().take();
            }
        }
        let _receipt = ClearRequestReceipt;
        solstone_core_convey_shell::recovery_drain::relinquish_admitted_work(temp.path()).unwrap();
        let command = canonical_journal_command(["maintenance", "run", "health:prune-logs"]);
        assert!(observer.emit(
            "supervisor",
            "request",
            Map::from_iter([
                ("cmd".into(), json!(command)),
                ("ref".into(), json!("restore-refused-subscriber")),
            ])
        ));
        let refused = receipts.recv_timeout(Duration::from_secs(5));
        // Release even a failed control before asserting its receipt.
        solstone_core_convey_shell::recovery_drain::resume_after_whole_journal_restore(temp.path());
        assert_eq!(
            refused.unwrap(),
            (
                "restore-refused-subscriber".to_owned(),
                solstone_core_system::queue::SubmitOutcome::Rejected
            )
        );
        assert!(old_log.is_file());
        assert!(observer.emit(
            "supervisor",
            "request",
            Map::from_iter([
                ("cmd".into(), json!(command)),
                ("ref".into(), json!("restore-fresh-subscriber")),
            ])
        ));
        let (reference, admitted) = receipts.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(reference, "restore-fresh-subscriber");
        assert_ne!(
            admitted,
            solstone_core_system::queue::SubmitOutcome::Rejected
        );
        wait_until(|| {
            host.queue
                .history()
                .iter()
                .any(|row| row.reference == reference && row.exit_status == "ok")
        });
        assert!(
            !old_log.exists(),
            "fresh subscriber request must perform real pruning"
        );
        assert!(!host.queue.contains_reference("restore-refused-subscriber"));
        assert!(
            !host
                .queue
                .history()
                .iter()
                .any(|row| row.reference == "restore-refused-subscriber")
        );
        host.shutdown().unwrap();
        assert!(host.request_handle.lock().unwrap().is_none());
        runtime.block_on(observer.stop());
        runtime.block_on(bus.stop());
    }

    #[test]
    fn backup_and_speaker_discovery_record_full_names() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let mut entries = quiet_entries();
        for id in ["backup:run", "speakers:discover-voices"] {
            let name = schedule_name(id);
            entries.get_mut(&name).unwrap()["enabled"] = json!(true);
        }
        write_schedules(temp.path(), entries);
        solstone_core_backup::generate_and_store_keys(temp.path()).unwrap();
        solstone_core_backup::set_destination(
            temp.path(),
            &Destination {
                repository: temp.path().join("backup-repo").display().to_string(),
                backend: "s3".into(),
                credentials: Map::new(),
            },
        )
        .unwrap();
        solstone_core_backup::set_enabled(temp.path(), true).unwrap();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        wait_until(|| {
            scheduler_field(temp.path(), "maintenance:backup:run", "last_status").is_some()
                && scheduler_field(
                    temp.path(),
                    "maintenance:speakers:discover-voices",
                    "last_status",
                )
                .is_some()
        });
        assert_eq!(
            scheduler_field(
                temp.path(),
                "maintenance:speakers:discover-voices",
                "last_status"
            )
            .as_deref(),
            Some("success")
        );
        assert_eq!(
            scheduler_field(temp.path(), "maintenance:backup:run", "last_status").as_deref(),
            Some("failed")
        );
        assert!(
            scheduler_field(temp.path(), "maintenance:backup:run", "last_ref")
                .unwrap()
                .starts_with("sched:maintenance:backup:run:")
        );
        assert!(
            scheduler_field(
                temp.path(),
                "maintenance:speakers:discover-voices",
                "last_ref"
            )
            .unwrap()
            .starts_with("sched:maintenance:speakers:discover-voices:")
        );
        let history = host.queue().history();
        assert!(history.iter().any(|record| {
            record.scheduler_name.as_deref() == Some("maintenance:backup:run")
                && record.exit_status != "ok"
                && record
                    .reference
                    .starts_with("sched:maintenance:backup:run:")
        }));
        assert!(history.iter().any(|record| {
            record.scheduler_name.as_deref() == Some("maintenance:speakers:discover-voices")
                && record.exit_status == "ok"
                && record
                    .reference
                    .starts_with("sched:maintenance:speakers:discover-voices:")
        }));
        drop(host);
    }

    #[test]
    fn weekly_schedule_succeeds_without_a_reflection_file() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        fs::write(
            temp.path().join("config/journal.json"),
            json!({
                "identity": { "timezone": "UTC" },
                "processing": { "history_confirmed": true },
                "providers": { "active": { "provider": "local" } }
            })
            .to_string(),
        )
        .unwrap();
        let mut entries = quiet_entries();
        entries.get_mut("weekly-agents").unwrap()["enabled"] = json!(true);
        write_schedules(temp.path(), entries);
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        wait_until(|| {
            scheduler_field(temp.path(), "weekly-agents", "last_status") == Some("success".into())
        });
        let reflections = temp.path().join("reflections/weekly");
        let pages = fs::read_dir(&reflections)
            .map(|entries| entries.filter_map(|entry| entry.ok()).count())
            .unwrap_or(0);
        assert_eq!(pages, 0);
        drop(host);
    }

    fn enable_only(journal: &Path, name: &str) {
        let mut entries = quiet_entries();
        entries.get_mut(name).unwrap()["enabled"] = json!(true);
        write_schedules(journal, entries);
    }

    #[test]
    fn due_facet_candidates_succeed_without_a_review_file() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        enable_only(temp.path(), "facet-candidates");
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        wait_until(|| {
            scheduler_field(temp.path(), "facet-candidates", "last_status")
                == Some("success".into())
        });
        assert!(!temp.path().join("facets/review-candidates.jsonl").exists());
        drop(host);
    }

    #[test]
    fn due_rebuild_edges_records_the_edge_index() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        enable_only(temp.path(), "rebuild-edges");
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        wait_until(|| {
            scheduler_field(temp.path(), "rebuild-edges", "last_status") == Some("success".into())
        });
        let reference = scheduler_field(temp.path(), "rebuild-edges", "last_ref").unwrap();
        assert!(reference.starts_with("sched:rebuild-edges:"));
        assert!(solstone_core_indexer_store::db::db_path(temp.path()).is_file());
        drop(host);
    }

    #[test]
    fn cancelled_brain_schedule_leaves_no_record() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        enable_only(temp.path(), "brain");
        let start = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        write_scheduler_state(
            temp.path(),
            json!({"brain": {"last_run": start.as_second() as f64}}),
        );
        let host = open_host(temp.path(), &payload, start);
        assert!(scheduler_field(temp.path(), "brain", "last_status").is_none());
        host.request_stop();
        let later = "2026-10-18T12:00:00Z".parse::<Timestamp>().unwrap();
        host.check_schedule(ScheduleNow::in_zone(later, jiff::tz::TimeZone::UTC))
            .unwrap();
        assert!(!temp.path().join("health/brain.json").exists());
        assert!(scheduler_field(temp.path(), "brain", "last_status").is_none());
        assert!(
            host.queue()
                .history()
                .iter()
                .all(|record| record.exit_status != "success")
        );
        drop(host);
    }

    #[test]
    fn discovered_daily_retry_consumes_permission_once() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, _empty_payload) = journal_fixture();
        let payload = checkout_payload();
        fs::write(
            temp.path().join("config/journal.json"),
            json!({
                "identity": { "timezone": "UTC" },
                "processing": { "history_confirmed": true },
                "providers": { "active": { "provider": "local" } }
            })
            .to_string(),
        )
        .unwrap();
        fs::create_dir_all(temp.path().join("facets/work")).unwrap();
        fs::write(
            temp.path().join("facets/work/facet.json"),
            "{\"id\":\"11111111-1111-4111-8111-111111111111\"}\n",
        )
        .unwrap();
        let today = solstone_core_system::daily_coverage::local_day(temp.path(), Timestamp::now());
        // A ready health-card segment classifies the facet without requiring
        // processing, so the packaged multi-facet review enters coverage.
        let segment = temp
            .path()
            .join("chronicle")
            .join(&today)
            .join("import.apple_health")
            .join("120000_60");
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(segment.join("imported.md"), "card\n").unwrap();
        fs::write(
            segment.join("talents/facets.json"),
            "[{\"facet\":\"work\"}]\n",
        )
        .unwrap();
        let unit = Unit::Daily {
            day: today.clone(),
            talent: "entities:entities_review".into(),
            facet: Some("work".into()),
        };
        let evidence = work_retry::daily::evidence_with_roots(
            temp.path(),
            &unit,
            &payload.join("solstone/talent"),
            &payload.join("solstone/apps"),
        )
        .unwrap();
        assert_ne!(
            evidence.revision_under(&evidence.contract),
            "stale-revision"
        );
        let identity = solstone_core_journal_io::DailyUnitIdentity::new(
            &today,
            "entities:entities_review",
            Some("work".into()),
        );
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            identity.clone(),
            "stale-revision",
            evidence.contract.clone(),
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Capped;
        record.reason_code = Some("daily_failed".into());
        solstone_core_journal_io::save_daily_unit_record(temp.path(), &record).unwrap();
        write_schedules(temp.path(), quiet_entries());
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        assert!(host.queue().history().is_empty());
        host.deliver_discovery_once();
        let history = host.queue().history();
        assert_eq!(
            history.len(),
            1,
            "status={:?}",
            history.first().map(|record| record.exit_status.as_str())
        );
        let command = &history[0].command;
        let unit_id = unit.id().unwrap();
        assert!(
            command
                .windows(2)
                .any(|pair| { pair[0] == "--retry-unit" && pair[1] == unit_id })
        );
        assert!(command.iter().all(|arg| arg != "--from-scratch"));
        assert!(command.iter().all(|arg| arg != "--work-intent"));
        let cause = command
            .windows(2)
            .find(|pair| pair[0] == "--retry-cause")
            .map(|pair| pair[1].clone())
            .unwrap();
        let stored = work_retry::read(temp.path(), &unit_id).unwrap().unwrap();
        assert!(stored.owner.is_none());
        assert_eq!(
            stored
                .consumed
                .iter()
                .filter(|item| *item == &cause)
                .count(),
            1,
            "cause={cause} consumed={:?} status={} cmd={command:?}",
            stored.consumed,
            history[0].exit_status
        );
        assert_eq!(history[0].exit_status, "ok");
        let unit_record = solstone_core_journal_io::load_daily_unit_record(temp.path(), &identity)
            .unwrap()
            .expect("daily unit");
        assert!(
            matches!(
                unit_record.status,
                solstone_core_journal_io::DailyUnitStatus::Committed
                    | solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput
            ),
            "daily terminal {:?}",
            unit_record.status
        );
        let consumed = stored.consumed.clone();
        host.deliver_discovery_once();
        let again = work_retry::read(temp.path(), &unit_id).unwrap().unwrap();
        assert_eq!(again.consumed, consumed);
        assert_eq!(host.queue().history().len(), 1);
        let again_record = solstone_core_journal_io::load_daily_unit_record(temp.path(), &identity)
            .unwrap()
            .expect("daily unit");
        assert_eq!(again_record.status, unit_record.status);
        drop(host);
    }

    fn checkout_payload() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../core/payload")
    }

    #[test]
    fn packaged_weekly_publishes_a_reflection_the_index_sees() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, _empty_payload) = journal_fixture();
        fs::write(
            temp.path().join("config/journal.json"),
            json!({
                "identity": { "timezone": "UTC" },
                "processing": { "history_confirmed": true },
                "providers": { "active": { "provider": "local" } }
            })
            .to_string(),
        )
        .unwrap();
        let payload = checkout_payload();
        let now = "2026-10-18T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        assert_eq!(
            host.execute_worker_command(&owned(&["think", "--weekly", "--day", "20260104",])),
            0
        );
        let pages = fs::read_dir(temp.path().join("reflections/weekly"))
            .expect("weekly writer publishes the reflection")
            .filter_map(|entry| entry.ok())
            .count();
        assert!(pages >= 2, "markdown and document");
        let conn = solstone_core_indexer_store::db::open_index_reader(temp.path()).unwrap();
        let indexed: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE path LIKE 'reflections/weekly/%'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(indexed >= 1, "index sees the published reflection");
        drop(host);
    }

    #[test]
    fn due_weekly_schedule_publishes_a_reflection_the_index_sees() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, _empty_payload) = journal_fixture();
        fs::write(
            temp.path().join("config/journal.json"),
            json!({
                "identity": { "timezone": "UTC" },
                "processing": { "history_confirmed": true },
                "providers": { "active": { "provider": "local" } }
            })
            .to_string(),
        )
        .unwrap();
        let mut entries = quiet_entries();
        entries.get_mut("weekly-agents").unwrap()["enabled"] = json!(true);
        write_schedules(temp.path(), entries);
        let payload = checkout_payload();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        let mut status = None;
        for _ in 0..2_000_000 {
            status = scheduler_field(temp.path(), "weekly-agents", "last_status");
            if matches!(status.as_deref(), Some("success" | "failed")) {
                break;
            }
            std::thread::yield_now();
        }
        assert_eq!(status.as_deref(), Some("success"), "status={status:?}");
        assert_eq!(
            weekly_selection_statuses(temp.path()),
            vec!["none".to_owned()]
        );
        drop(host);
    }

    fn week_start_for_today() -> String {
        let today = Timestamp::now()
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .date();
        let days_since_saturday = today.weekday().to_sunday_zero_offset() + 1;
        let end = today - jiff::Span::new().days(days_since_saturday);
        let start = end - jiff::Span::new().days(6);
        assert!(end < today);
        assert_eq!(start.weekday(), jiff::civil::Weekday::Sunday);
        start.strftime("%Y%m%d").to_string()
    }

    fn plant_morning_briefing(journal: &Path, day: &str) {
        let day_dir = journal.join("chronicle").join(day);
        fs::create_dir_all(day_dir.join("default/080000_300")).unwrap();
        fs::create_dir_all(day_dir.join("talents")).unwrap();
        fs::write(
            day_dir.join("talents/morning_briefing.json"),
            json!({
                "version": 1,
                "generated_at": "2026-10-12T07:00:00Z",
                "today": {
                    "date": day,
                    "events": [],
                    "reminders": [],
                    "schedule_summary": "Quiet day."
                },
                "yesterday": ["Alpha memory.", "Beta memory."]
            })
            .to_string(),
        )
        .unwrap();
    }

    fn weekly_selection_statuses(journal: &Path) -> Vec<String> {
        let mut statuses = Vec::new();
        let directory = journal.join("reflections/weekly");
        let Ok(entries) = fs::read_dir(&directory) else {
            return statuses;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let document: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            statuses.push(
                document["selection"]["status"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
        statuses.sort();
        statuses
    }

    fn weekly_journal(temp: &tempfile::TempDir) -> PathBuf {
        let journal = temp.path().join("journal");
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            json!({
                "identity": { "timezone": "UTC" },
                "processing": { "history_confirmed": true },
                "providers": { "active": { "provider": "google", "model": "gemini" } }
            })
            .to_string(),
        )
        .unwrap();
        journal
    }

    fn enable_weekly(journal: &Path, max_runtime: &str) {
        let mut entries = quiet_entries();
        let entry = entries.get_mut("weekly-agents").unwrap();
        entry["enabled"] = json!(true);
        entry["max_runtime"] = json!(max_runtime);
        write_schedules(journal, entries);
    }

    fn wait_weekly_status(journal: &Path) -> Option<String> {
        let mut status = None;
        for _ in 0..2_000_000 {
            status = scheduler_field(journal, "weekly-agents", "last_status");
            if matches!(status.as_deref(), Some("success" | "failed")) {
                break;
            }
            std::thread::yield_now();
        }
        status
    }

    fn selection_stub(dir: &Path) -> PathBuf {
        let response = json!({
            "schema": "solstone-generate-response-v2",
            "id": null,
            "outcome": "generated",
            "text": "{\"selections\":{\"S00\":\"M001\"}}",
            "model": "test-model",
            "usage": {},
            "finish_reason": "stop",
            "thinking": null,
            "schema_validation": null,
            "input_budget": null,
            "request_budget": null,
            "inference": null
        });
        let script = dir.join("weekly-one-shot.sh");
        fs::write(
            dir.join("weekly-one-shot.sh.response"),
            serde_json::to_vec(&response).unwrap(),
        )
        .unwrap();
        fs::write(
            &script,
            "#!/bin/sh\ncat >/dev/null\ncat \"$0.response\"\nprintf '\\n'\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        }
        script
    }

    fn selected_reflection(text: &str) -> solstone_core_generate::GenerateResponse {
        use solstone_core_generate::{GenerateResponse, GeneratedResponse};
        GenerateResponse::Generated(Box::new(GeneratedResponse {
            id: None,
            text: text.to_owned(),
            model: "test-model".to_owned(),
            usage: json!({}),
            finish_reason: "stop".to_owned(),
            thinking: None,
            schema_validation: None,
            input_budget: None,
            request_budget: None,
            inference: None,
            hints_applied: Vec::new(),
        }))
    }

    #[test]
    fn due_weekly_schedule_publishes_the_selected_memory_the_index_sees() {
        use solstone_core_generate::OneShotClient;

        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let temp = tempfile::tempdir().unwrap();
        let journal = weekly_journal(&temp);
        let start = week_start_for_today();
        plant_morning_briefing(&journal, &start);
        enable_weekly(&journal, "30m");
        let stub = selection_stub(temp.path());
        let payload = checkout_payload();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = ForegroundProcessingHost::open_with_executor(
            &journal,
            &payload,
            ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
            Arc::new(OneShotClient::at_path(stub)),
            BackupWebDeps::new(journal.clone()),
        )
        .unwrap();
        assert_eq!(wait_weekly_status(&journal).as_deref(), Some("success"));
        let document_path = journal.join(format!("reflections/weekly/{start}.json"));
        let document: Value = serde_json::from_slice(&fs::read(&document_path).unwrap()).unwrap();
        assert_eq!(document["selection"]["status"], "model");
        assert_eq!(document["memories"][0]["text"], "Beta memory.");
        assert_eq!(document["memories"][0]["source"]["kind"], "briefing");
        assert_eq!(document["memories"][0]["source"]["briefing_day"], start);
        let uri = document["memories"][0]["source"]["uri"].as_str().unwrap();
        assert!(uri.contains(&start));
        assert!(uri.contains("morning_briefing"));
        let conn = solstone_core_indexer_store::db::open_index_reader(&journal).unwrap();
        let indexed: String = conn
            .query_row(
                "SELECT path FROM chunks WHERE path LIKE 'reflections/weekly/%' LIMIT 1",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(indexed.contains(&start));
        drop(host);
    }

    #[test]
    fn weekly_stop_during_generate_publishes_neither_reflection_nor_receipt() {
        use solstone_core_generate::{ClientError, GenerateRequest};
        use std::sync::atomic::AtomicBool;

        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let temp = tempfile::tempdir().unwrap();
        let journal = weekly_journal(&temp);
        let start = week_start_for_today();
        plant_morning_briefing(&journal, &start);
        enable_weekly(&journal, "30m");
        let entered = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        let entered_flag = Arc::clone(&entered);
        let release_flag = Arc::clone(&release);
        let executor = move |_request: &GenerateRequest| {
            entered_flag.store(true, Ordering::Release);
            while !release_flag.load(Ordering::Acquire) {
                std::thread::yield_now();
            }
            Ok::<_, ClientError>(selected_reflection(r#"{"selections":{"S00":"M001"}}"#))
        };
        let payload = checkout_payload();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = ForegroundProcessingHost::open_with_executor(
            &journal,
            &payload,
            ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
            Arc::new(executor),
            BackupWebDeps::new(journal.clone()),
        )
        .unwrap();
        wait_until(|| entered.load(Ordering::Acquire));
        host.request_stop();
        release.store(true, Ordering::Release);
        wait_until(|| !host.queue().history().is_empty());
        assert!(weekly_selection_statuses(&journal).is_empty());
        assert!(scheduler_field(&journal, "weekly-agents", "last_status").is_none());
        drop(host);
    }

    #[test]
    fn weekly_root_replacement_during_generate_publishes_on_neither_root() {
        use solstone_core_generate::{ClientError, GenerateRequest};
        use std::sync::atomic::AtomicBool;

        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let temp = tempfile::tempdir().unwrap();
        let journal = weekly_journal(&temp);
        let start = week_start_for_today();
        plant_morning_briefing(&journal, &start);
        enable_weekly(&journal, "30m");
        let entered = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        let entered_flag = Arc::clone(&entered);
        let release_flag = Arc::clone(&release);
        let executor = move |_request: &GenerateRequest| {
            entered_flag.store(true, Ordering::Release);
            while !release_flag.load(Ordering::Acquire) {
                std::thread::yield_now();
            }
            Ok::<_, ClientError>(selected_reflection(r#"{"selections":{"S00":"M001"}}"#))
        };
        let payload = checkout_payload();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = ForegroundProcessingHost::open_with_executor(
            &journal,
            &payload,
            ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
            Arc::new(executor),
            BackupWebDeps::new(journal.clone()),
        )
        .unwrap();
        wait_until(|| entered.load(Ordering::Acquire));
        let parked = temp.path().join("parked");
        fs::rename(&journal, &parked).unwrap();
        fs::create_dir(&journal).unwrap();
        release.store(true, Ordering::Release);
        wait_until(|| !host.queue().history().is_empty());
        assert!(weekly_selection_statuses(&parked).is_empty());
        assert!(weekly_selection_statuses(&journal).is_empty());
        assert!(scheduler_field(&parked, "weekly-agents", "last_status").is_none());
        assert!(scheduler_field(&journal, "weekly-agents", "last_status").is_none());
        drop(host);
    }

    #[test]
    fn weekly_deadline_during_generate_does_not_publish_the_reflection() {
        use solstone_core_generate::{ClientError, GenerateRequest};
        use std::sync::atomic::AtomicBool;
        use std::time::Instant;

        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let temp = tempfile::tempdir().unwrap();
        let journal = weekly_journal(&temp);
        let start = week_start_for_today();
        plant_morning_briefing(&journal, &start);
        enable_weekly(&journal, "8s");
        let entered = Arc::new(AtomicBool::new(false));
        let entered_flag = Arc::clone(&entered);
        let executor = move |_request: &GenerateRequest| {
            let started = Instant::now();
            entered_flag.store(true, Ordering::Release);
            while started.elapsed() < std::time::Duration::from_secs(12) {
                std::thread::yield_now();
            }
            Ok::<_, ClientError>(selected_reflection(r#"{"selections":{"S00":"M001"}}"#))
        };
        let payload = checkout_payload();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = ForegroundProcessingHost::open_with_executor(
            &journal,
            &payload,
            ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
            Arc::new(executor),
            BackupWebDeps::new(journal.clone()),
        )
        .unwrap();
        let wait_until = Instant::now() + std::time::Duration::from_secs(25);
        while Instant::now() < wait_until && host.queue().history().is_empty() {
            std::thread::yield_now();
        }
        assert!(entered.load(Ordering::Acquire));
        assert!(!host.queue().history().is_empty());
        assert!(weekly_selection_statuses(&journal).is_empty());
        assert_ne!(
            scheduler_field(&journal, "weekly-agents", "last_status").as_deref(),
            Some("success")
        );
        drop(host);
    }

    fn awareness_files(journal: &Path) -> BTreeMap<String, Vec<u8>> {
        let mut files = BTreeMap::new();
        let directory = journal.join("awareness");
        let Ok(entries) = fs::read_dir(&directory) else {
            return files;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                files.insert(
                    entry.file_name().to_string_lossy().into_owned(),
                    fs::read(&path).unwrap_or_default(),
                );
            }
        }
        files
    }

    #[test]
    fn backfill_pool_busy_returns_uncompleted_hold() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        enable_only(temp.path(), "maintenance:speakers:backfill-pool");
        fs::create_dir_all(temp.path().join("awareness")).unwrap();
        let progress = temp
            .path()
            .join("awareness/speaker_candidates_backfill.json");
        let _held = solstone_core_journal_io::hold_lock(
            &progress,
            solstone_core_journal_io::LockOptions::default(),
        )
        .unwrap();
        let before = awareness_files(temp.path());
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        let mut status = None;
        for _ in 0..1_000_000 {
            status = scheduler_field(
                temp.path(),
                "maintenance:speakers:backfill-pool",
                "last_status",
            );
            if matches!(
                status.as_deref(),
                Some("uncompleted-hold" | "success" | "failed")
            ) {
                break;
            }
            std::thread::yield_now();
        }
        assert_eq!(
            status.as_deref(),
            Some("uncompleted-hold"),
            "status={status:?}"
        );
        assert_eq!(awareness_files(temp.path()), before);
        drop(host);
    }

    #[test]
    fn backfill_pool_empty_returns_success() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        enable_only(temp.path(), "maintenance:speakers:backfill-pool");
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        let mut status = None;
        for _ in 0..1_000_000 {
            status = scheduler_field(
                temp.path(),
                "maintenance:speakers:backfill-pool",
                "last_status",
            );
            if matches!(status.as_deref(), Some("success" | "failed")) {
                break;
            }
            std::thread::yield_now();
        }
        assert_eq!(status.as_deref(), Some("success"), "status={status:?}");
        drop(host);
    }

    #[test]
    fn bound_cold_or_reconnected_journal_persists_stop_without_a_running_host() {
        let (temp, _) = journal_fixture();
        let first =
            solstone_core_system::work_intent::register(temp.path(), "20260101", true).unwrap();
        let root = JournalRoot::open(temp.path()).unwrap();
        persist_owner_stop(&root).unwrap();
        assert!(
            solstone_core_system::work_intent::read(temp.path()).unwrap()["20260101"].owner_stopped
        );
        assert!(
            solstone_core_system::work_intent::begin_rebuild(
                temp.path(),
                "20260101",
                &first.id,
                &root.identity().observation_id()
            )
            .is_err()
        );
        let second =
            solstone_core_system::work_intent::register(temp.path(), "20260101", true).unwrap();
        drop(root);
        let rebound = JournalRoot::open(temp.path()).unwrap();
        persist_owner_stop(&rebound).unwrap();
        let stored = solstone_core_system::work_intent::read(temp.path()).unwrap();
        assert_eq!(stored["20260101"].id, second.id);
        assert!(stored["20260101"].owner_stopped);
        fs::write(temp.path().join("health/work-intent.json"), "{").unwrap();
        assert!(persist_owner_stop(&rebound).is_err());
    }

    #[test]
    fn queued_from_scratch_is_claimed_and_finished() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        fs::write(
            temp.path().join("config/journal.json"),
            json!({
                "identity": { "timezone": "UTC" },
                "processing": { "history_confirmed": true },
                "providers": { "active": { "provider": "local" } }
            })
            .to_string(),
        )
        .unwrap();
        let day = "20260104";
        fs::create_dir_all(temp.path().join("chronicle").join(day)).unwrap();
        let intent = solstone_core_system::work_intent::register(temp.path(), day, true).unwrap();
        let now = "2026-10-18T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        host.deliver_discovery_once();
        wait_until(|| {
            solstone_core_system::work_intent::read(temp.path())
                .unwrap()
                .get(day)
                .is_none_or(|stored| stored.id != intent.id)
        });
        let stored = solstone_core_system::work_intent::read(temp.path()).unwrap();
        assert!(
            stored.get(day).is_none_or(|item| item.id != intent.id),
            "owner finish removes a successful from-scratch intent: {stored:?}"
        );
        drop(host);
    }

    #[test]
    fn cancelled_rebuild_retains_execution_until_generate_and_publication_drain() {
        use solstone_core_generate::{ClientError, GenerateRequest};
        use solstone_core_system::work_intent;
        use std::sync::mpsc;

        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let journal = temp.path();
        let day = "20260104";
        fs::create_dir_all(journal.join("chronicle").join(day)).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            json!({
                "identity": {"timezone": "UTC"},
                "processing": {"history_confirmed": true},
                "providers": {"active": {"provider": "local"}}
            })
            .to_string(),
        )
        .unwrap();
        write_schedules(journal, quiet_entries());
        fs::write(
            payload.join("solstone/talent/morning_briefing.md"),
            concat!(
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,",
                "\"schedule\":\"daily\",\"priority\":10,\"output\":\"json\",",
                "\"hook\":{\"pre\":\"morning_briefing\"},",
                "\"load\":{\"transcripts\":false}\n}\nWrite the morning briefing."
            ),
        )
        .unwrap();
        let intent = work_intent::register(journal, day, true).unwrap();
        let (entered_tx, entered_rx) = mpsc::sync_channel(1);
        let (release_tx, release_rx) = mpsc::channel();
        let release_rx = Mutex::new(release_rx);
        let executor = move |_request: &GenerateRequest| {
            let _ = entered_tx.send(());
            // A bounded fake transport still returns a successful response after
            // cancellation, exercising the real callable publication boundary.
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(30));
            Ok::<_, ClientError>(selected_reflection(r#"{"summary":"Late result"}"#))
        };
        let root = Arc::new(JournalRoot::open(journal).unwrap());
        let binding = root.identity().observation_id();
        let now = "2026-10-18T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = Arc::new(
            ForegroundProcessingHost::open_bound(
                root,
                &payload,
                ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
                Some(Arc::new(executor)),
                Arc::new(|| false),
                Arc::new(AtomicBool::new(false)),
                BackupWebDeps::new(journal.to_path_buf()),
                true,
            )
            .unwrap(),
        );
        host.queue().submit(ExecutionRequest::Bus(BusTaskRequest {
            cmd: TaskArgv::from_wire(canonical_journal_command([
                "think",
                "--day",
                day,
                "--from-scratch",
                "--work-intent",
                &intent.id,
            ]))
            .unwrap(),
            reference: "blocked-rebuild".into(),
            day: Some(day.into()),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: None,
            daily_catchup_provenance: None,
        }));
        let entered = entered_rx.recv_timeout(Duration::from_secs(10)).is_ok();
        host.request_stop();
        let stored = work_intent::read(journal).unwrap();
        let cannot_resume = !work_intent::can_resume(journal, day, &stored[day]).unwrap();
        let cannot_claim = work_intent::begin_rebuild(journal, day, &intent.id, &binding).is_err();
        let cannot_replace = work_intent::register(journal, day, true).is_err();
        let (drained_tx, drained_rx) = mpsc::channel();
        let draining_host = Arc::clone(&host);
        let drain = std::thread::spawn(move || {
            let result = draining_host.shutdown();
            let _ = drained_tx.send(result);
        });
        let drain_waited = drained_rx.recv_timeout(Duration::from_millis(100)).is_err();
        let reopen_refused = ForegroundProcessingHost::open_at(
            journal,
            &payload,
            ScheduleNow::in_zone(now, jiff::tz::TimeZone::UTC),
            BackupWebDeps::new(journal.to_path_buf()),
        )
        .is_err();
        let _ = release_tx.send(());
        let drained = drained_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        drain.join().unwrap();
        assert!(entered, "the real rebuild must reach Generate");
        assert!(cannot_resume && cannot_claim && cannot_replace);
        assert!(drain_waited && reopen_refused);
        drained.unwrap();
        let identity =
            solstone_core_journal_io::DailyUnitIdentity::new(day, "morning_briefing", None);
        let record = solstone_core_journal_io::load_daily_unit_record(journal, &identity)
            .unwrap()
            .unwrap();
        assert!(!record.status.is_terminal_success());
        assert!(
            !journal
                .join(format!("chronicle/{day}/talents/morning_briefing.json"))
                .exists()
        );
        let stored = work_intent::read(journal).unwrap();
        assert_eq!(stored[day].id, intent.id);
        assert!(
            !stored[day].owner_stopped,
            "generic cancellation is not owner Stop"
        );
        let replacement = work_intent::register(journal, day, true).unwrap();
        assert_ne!(replacement.id, intent.id);
        drop(host);
        drop(open_host(journal, &payload, now));
    }

    #[test]
    fn cancelled_queued_from_scratch_stays_claimed() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let day = "20260104";
        fs::create_dir_all(temp.path().join("chronicle").join(day)).unwrap();
        let intent = solstone_core_system::work_intent::register(temp.path(), day, true).unwrap();
        let now = "2026-10-18T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = std::sync::Arc::new(open_host(temp.path(), &payload, now));
        let journal = temp.path().to_path_buf();
        let intent_id = intent.id.clone();
        let watcher = {
            let host = std::sync::Arc::clone(&host);
            std::thread::spawn(move || {
                let lock_path = journal
                    .join(
                        solstone_core_journal_io::durability::artifact(
                            solstone_core_journal_io::durability::ArtifactId::WorkIntent,
                        )
                        .path,
                    )
                    .with_extension("lock");
                for _ in 0..1_000_000 {
                    let claimed = solstone_core_system::work_intent::read(&journal)
                        .ok()
                        .and_then(|days| days.get(day).cloned())
                        .is_some_and(|item| {
                            item.id == intent_id
                                && item.state
                                    == solstone_core_system::work_intent::IntentState::Claimed
                        });
                    if claimed {
                        let _held = solstone_core_journal_io::hold_lock(
                            &lock_path,
                            solstone_core_journal_io::LockOptions::default(),
                        );
                        host.request_stop();
                        return;
                    }
                    std::thread::yield_now();
                }
            })
        };
        let code = host.execute_worker_command(&owned(&[
            "think",
            "--day",
            day,
            "--from-scratch",
            "--work-intent",
            &intent.id,
        ]));
        watcher.join().unwrap();
        assert_ne!(code, 0);
        let stored = solstone_core_system::work_intent::read(temp.path())
            .unwrap()
            .remove(day)
            .unwrap();
        assert_eq!(stored.id, intent.id);
        assert_eq!(
            stored.state,
            solstone_core_system::work_intent::IntentState::Claimed
        );
    }

    #[test]
    fn fresh_root_syncs_maintenance_and_runs_due_heartbeat() {
        let _lock = TEST_LOCK
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let (temp, payload) = journal_fixture();
        let now = "2026-10-17T12:00:00Z".parse::<Timestamp>().unwrap();
        let host = open_host(temp.path(), &payload, now);
        let schedules = read_json(&temp.path().join("config/schedules.json"));
        assert!(schedules.get("maintenance:health:prune-logs").is_some());
        assert!(schedules.get("heartbeat").is_some());
        assert_eq!(
            schedules["heartbeat"]["enabled"],
            json!(true),
            "the default heartbeat stays enabled"
        );
        assert_eq!(heartbeat_events(temp.path(), "pass.outcome"), 0);
        assert!(scheduler_field(temp.path(), "heartbeat", "last_status").is_none());
        let due = "2026-10-18T02:00:00Z".parse::<Timestamp>().unwrap();
        let report = host
            .check_schedule(ScheduleNow::in_zone(due, jiff::tz::TimeZone::UTC))
            .unwrap();
        assert!(
            report.submitted.iter().any(|name| name == "heartbeat"),
            "daily boundary dispatches the default heartbeat: {report:?}"
        );
        wait_until(|| heartbeat_events(temp.path(), "pass.outcome") >= 1);
        assert!(
            solstone_core_indexer_store::db::db_path(temp.path()).is_file()
                || heartbeat_events(temp.path(), "pass") >= 1
        );
        drop(host);
    }
}

#[cfg(test)]
mod admission {
    use super::admit_command;

    #[test]
    fn indexer_drain_pauses_while_restore_is_pending_and_resumes_after_clear() {
        let journal = tempfile::TempDir::new().expect("journal");
        let args = [
            "journal".to_owned(),
            "indexer".to_owned(),
            "drain".to_owned(),
        ];
        assert!(admit_command(journal.path(), &args));
        let source =
            solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Byo {
                repository: "repo".into(),
                backend: "s3".into(),
            };
        let record =
            solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore(
                journal.path(),
                &source,
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "/journal",
            )
            .expect("obligation");
        assert!(!admit_command(journal.path(), &args));
        solstone_core_journal_io::whole_journal_restore::clear_whole_journal_restore(
            journal.path(),
            &record,
        )
        .expect("clear");
        assert!(admit_command(journal.path(), &args));
    }
}

#[cfg(all(test, feature = "full-tests", unix))]
#[path = "offload_receiving_tests.rs"]
mod offload_receiving_tests;
