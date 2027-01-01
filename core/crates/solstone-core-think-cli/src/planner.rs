// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One coalescing discovery worker. It reconstructs work; TaskQueue executes it.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant, SystemTime};

use crate::retry::SetAsideRecording;
use solstone_core_import::thinking::{Coordinate, ImportThinking};
use solstone_core_journal_config::work_priority::{WorkBand, WorkPriority};
use solstone_core_system::{
    daily_coverage::{self, CoverageState},
    partition::canonical_journal_command,
    queue::{DiscoveredTask, FailedDayRequests, TaskQueue},
    request::{BusTaskRequest, DailyCatchupProvenance, TaskArgv},
    speech_routing::{self, CallosumSpeechWakeSink, SpeechWakeEnvelope, SpeechWakeSink},
    work_intent::{self, IntentState, OwnerIntent},
    work_inventory::{HistoryProgress, HistorySample, WorkHold, WorkInventory},
    work_policy::{ThinkingLane, WorkPolicy},
    work_retry::{self, Unit},
};
use solstone_core_system_health::SegmentReadiness;

/// The least time between automatic passes.
const MIN_REST: Duration = Duration::from_secs(60);
/// An automatic pass then rests nine times as long as it ran, so on any journal
/// discovery holds at most a tenth of one core. A request still wakes it at once.
const REST_PER_PASS: u32 = 9;
/// How often a pass publishes its progress before it finishes.
const PROGRESS_INTERVAL: Duration = Duration::from_secs(30);
/// How much of its ranking a pass hands the queue. The queue offers all of it
/// beside direct submissions at every pick, so a backlog drains at the pace
/// work finishes, and checks each entry as still owed only as it starts.
const RANKED: usize = 1024;
/// A full ranking that the queue has used up starts the next pass early, but no
/// sooner than this many pass-lengths after the last, so discovery stays at
/// most a quarter of one core even if every entry turned out to be done.
const DRAINED_REST_PER_PASS: u32 = 3;

fn rest_after(pass: Duration) -> Duration {
    MIN_REST.max(pass * REST_PER_PASS)
}

/// Automatic rest after a discovery pass of duration `pass`, optionally waking
/// earlier for a policy-permitted pending transient retry while keeping the
/// `[MIN_REST.max(pass * DRAINED_REST_PER_PASS), rest_after(pass)]` bounds so
/// large journals preserve their 25% discovery CPU cap.
fn automatic_rest_duration(
    pass: Duration,
    now_ms: i64,
    earliest_next_retry_ms: Option<i64>,
) -> Duration {
    let cap = rest_after(pass);
    let Some(due_ms) = earliest_next_retry_ms else {
        return cap;
    };
    let floor = MIN_REST.max(pass * DRAINED_REST_PER_PASS);
    let remaining_ms = due_ms.saturating_sub(now_ms).max(0) as u64;
    Duration::from_millis(remaining_ms).clamp(floor, cap)
}

/// Explicit corrections and camera retries wake even when automatic work is off. The normal
/// retry floor only applies to automatic discovery.
fn next_rest(
    automatic: bool,
    pass: Duration,
    now_ms: i64,
    retry: Option<i64>,
    explicit_due: Option<i64>,
) -> Option<Duration> {
    let regular = automatic.then(|| automatic_rest_duration(pass, now_ms, retry));
    let explicit = explicit_due
        .map(|due| Duration::from_millis(due.saturating_sub(now_ms).clamp(0, 90_000) as u64));
    regular.into_iter().chain(explicit).min()
}

/// While it watches the queue, a resting worker checks it this often: for
/// the end of an owner's requested work, and for a used-up ranking.
const QUEUE_POLL: Duration = Duration::from_secs(1);

/// Watch ordinary day work together and each weekly repair separately.
fn owner_days_in_queue(
    journal: &Path,
    queue: &TaskQueue,
    automatic: bool,
) -> BTreeSet<(String, Option<String>)> {
    let mut days = work_intent::read(journal)
        .unwrap_or_default()
        .into_keys()
        .map(|day| (day, None))
        .collect::<BTreeSet<_>>();
    for (day, weeks) in crate::owner_asks::asked_days(journal, automatic) {
        days.insert((day.clone(), None));
        days.extend(weeks.into_iter().map(|week| (day.clone(), Some(week))));
    }
    days.retain(|(day, week)| owner_work_in_queue(queue, day, week.as_deref()));
    days
}

fn owner_work_in_queue(queue: &TaskQueue, day: &str, week: Option<&str>) -> bool {
    if let Some(reference) = week {
        return queue.contains_reference(reference);
    }
    let day = format!("-{day}-");
    queue
        .any_reference(|reference| reference.starts_with("supervisor-") && reference.contains(&day))
}

/// Rest until a wake, the next automatic pass, or an early reason to look
/// again. Each early reason is watched from its own time: the end of an owner's
/// requested work (a day's later steps, such as its daily batch, are found only
/// by a pass, so a finished owner request starts one rather than waiting out the
/// automatic rest), and the queue using up a full ranking. Returns false when
/// the worker must exit.
fn rest(
    receiver: &mpsc::Receiver<()>,
    next_pass: Option<Instant>,
    early: &[(Instant, &dyn Fn() -> bool)],
) -> bool {
    loop {
        let now = Instant::now();
        if next_pass.is_some_and(|due| now >= due)
            || early.iter().any(|(from, due)| now >= *from && due())
        {
            return true;
        }
        let poll = early
            .iter()
            .map(|(from, _)| from.saturating_duration_since(now).max(QUEUE_POLL))
            .min();
        let timeout = match (
            next_pass.map(|due| due.saturating_duration_since(now)),
            poll,
        ) {
            (Some(due), Some(poll)) => Some(due.min(poll)),
            (due, poll) => due.or(poll),
        };
        let received = match timeout {
            Some(timeout) => receiver.recv_timeout(timeout),
            None => receiver
                .recv()
                .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
        };
        match received {
            Ok(()) => return true,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return false,
        }
    }
}

/// Packaged talent resources admitted by an embedded host independently of its executable.
#[derive(Clone)]
pub struct DiscoveryTalentRoots {
    /// The host joins in-process execution and persists explicit owner Stop.
    pub rebuild_recovery: bool,
    pub talent: PathBuf,
    pub apps: PathBuf,
}

impl DiscoveryTalentRoots {
    fn revalidate(&self) -> Result<(), String> {
        for directory in [&self.talent, &self.apps] {
            if !directory.is_dir() {
                return Err(format!(
                    "packaged talent directory is unavailable: {}",
                    directory.display()
                ));
            }
        }
        Ok(())
    }
}

fn resolve_activity_media_prompt_sha(
    roots: Option<&DiscoveryTalentRoots>,
) -> Result<String, String> {
    match roots {
        Some(roots) => {
            roots.revalidate()?;
            solstone_core_talent_runtime::activity_media::installed_prompt_sha256(
                &roots.talent,
                &roots.apps,
            )
        }
        None => {
            let (talent, apps) = daily_coverage::package_roots()?;
            solstone_core_talent_runtime::activity_media::installed_prompt_sha256(&talent, &apps)
        }
    }
}

fn read_coverage(
    journal: &Path,
    day: &str,
    roots: Option<&DiscoveryTalentRoots>,
    coverage_pass: Option<&daily_coverage::DailyCoveragePass>,
) -> Result<daily_coverage::DailyCoverage, String> {
    if let Some(roots) = roots {
        roots.revalidate()?;
    }
    if let Some(pass) = coverage_pass {
        return pass.read_day_for_discovery(journal, day);
    }
    match roots {
        Some(roots) => {
            daily_coverage::read_daily_coverage_with_roots(journal, day, &roots.talent, &roots.apps)
        }
        None => daily_coverage::read_daily_coverage(journal, day),
    }
}

/// The owed units the day's own run would leave as they are, asking no model.
/// Running the day for them alone ends it incomplete, and that failure reads
/// as thinking not being answered, so discovery sets them aside until new
/// evidence or an owner's retry opens them.
fn left_by_run(
    journal: &Path,
    day: &str,
    coverage: &daily_coverage::DailyCoverage,
) -> Result<BTreeSet<solstone_core_journal_io::DailyUnitIdentity>, String> {
    let today = daily_coverage::local_day(journal, jiff::Timestamp::now());
    let mut left = BTreeSet::new();
    for unit in &coverage.units {
        if daily_coverage::automatic_run_leaves(journal, unit, &today)
            .map_err(|error| format!("{day}: {error}"))?
        {
            left.insert(unit.identity.clone());
        }
    }
    Ok(left)
}

/// Whether the day's own run has owed daily work it can take on.
fn runnable_owed(
    journal: &Path,
    day: &str,
    coverage: &daily_coverage::DailyCoverage,
) -> Result<bool, String> {
    let today = daily_coverage::local_day(journal, jiff::Timestamp::now());
    daily_coverage::automatic_run_owes(journal, coverage, &today)
        .map_err(|error| format!("{day}: {error}"))
}

fn observe_daily_retry(
    journal: &Path,
    unit: &Unit,
    roots: Option<&DiscoveryTalentRoots>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Option<String>, String> {
    match roots {
        Some(roots) => {
            roots.revalidate()?;
            work_retry::daily::observe_with_roots_checked(
                journal,
                unit,
                &roots.talent,
                &roots.apps,
                work_retry::daily::EndedDeferral::Release,
                checkpoint,
            )
        }
        None => work_retry::daily::observe_checked(
            journal,
            unit,
            work_retry::daily::EndedDeferral::Release,
            checkpoint,
        ),
    }
}

pub struct WorkDiscovery {
    stopped: Arc<AtomicBool>,
    wake: mpsc::SyncSender<()>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl WorkDiscovery {
    pub fn new(journal: PathBuf, queue: TaskQueue, automatic: bool) -> Self {
        Self::with_reconciler(journal, queue, automatic, move |journal, queue, stopped| {
            reconcile_pass(journal, queue, stopped, automatic)
        })
    }

    fn with_reconciler(
        journal: PathBuf,
        queue: TaskQueue,
        automatic: bool,
        reconcile_pass: impl FnMut(&Path, &TaskQueue, &AtomicBool) -> Result<Backlog, String>
        + Send
        + 'static,
    ) -> Self {
        Self::with_reconciler_and_stop(
            journal,
            queue,
            automatic,
            Arc::new(AtomicBool::new(false)),
            Arc::new(|| Ok(())),
            None,
            reconcile_pass,
        )
    }

    pub fn new_with_checkpoint(
        journal: PathBuf,
        queue: TaskQueue,
        automatic: bool,
        checkpoint: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    ) -> Self {
        let reconcile_checkpoint = Arc::clone(&checkpoint);
        Self::with_reconciler_and_stop(
            journal,
            queue,
            automatic,
            Arc::new(AtomicBool::new(false)),
            checkpoint,
            None,
            move |journal, queue, stopped| {
                reconcile_pass_checked(
                    journal,
                    queue,
                    stopped,
                    automatic,
                    reconcile_checkpoint.as_ref(),
                )
            },
        )
    }

    pub fn new_with_talent_roots_and_checkpoint(
        journal: PathBuf,
        queue: TaskQueue,
        automatic: bool,
        roots: DiscoveryTalentRoots,
        checkpoint: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    ) -> Self {
        let reconcile_checkpoint = Arc::clone(&checkpoint);
        let preflight_roots = Some(roots.clone());
        Self::with_reconciler_and_stop(
            journal,
            queue,
            automatic,
            Arc::new(AtomicBool::new(false)),
            checkpoint,
            preflight_roots,
            move |journal, queue, stopped| {
                reconcile_pass_with_roots(
                    journal,
                    queue,
                    stopped,
                    automatic,
                    Some(&roots),
                    reconcile_checkpoint.as_ref(),
                )
            },
        )
    }

    fn with_reconciler_and_stop(
        journal: PathBuf,
        queue: TaskQueue,
        automatic: bool,
        stopped: Arc<AtomicBool>,
        checkpoint: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
        roots: Option<DiscoveryTalentRoots>,
        mut reconcile_pass: impl FnMut(&Path, &TaskQueue, &AtomicBool) -> Result<Backlog, String>
        + Send
        + 'static,
    ) -> Self {
        let (wake, receiver) = mpsc::sync_channel(1);
        let worker_stop = Arc::clone(&stopped);
        let startup_roots = roots
            .as_ref()
            .map(|roots| (roots.talent.clone(), roots.apps.clone()));
        install_preflight(&journal, &queue, &stopped, &checkpoint, roots);
        let spawned = std::thread::Builder::new()
            .name("journal-work-discovery".into())
            .spawn(move || {
                if receiver.recv().is_err() {
                    return;
                }
                let mut initial = true;
                let mut history_walk = HistoryWalk::default();
                #[cfg(feature = "glow-dev")]
                let mut glow_worker = crate::glow_words::GlowWordsWorker::default();
                loop {
                    if worker_stop.load(Ordering::Acquire) || checkpoint().is_err() {
                        return;
                    }
                    let started = Instant::now();
                    let prior_trials = queue.failed_day_requests();
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        if initial {
                            solstone_core_system::catchup::reconcile_stale_catchup_attempts_with_roots_checked(
                                &journal,
                                SystemTime::now(),
                                checkpoint.as_ref(),
                                startup_roots.as_ref().map(|(talent, apps)| (talent.as_path(), apps.as_path())),
                            )
                            .map_err(|error| error.to_string())?;
                            initial = false;
                        }
                        reconcile_pass(&journal, &queue, &worker_stop)
                    }));
                    let mut backlog = Backlog::default();
                    let error = match result {
                        Ok(Ok(found)) => {
                            backlog = found;
                            None
                        }
                        Ok(Err(error)) => Some(error),
                        Err(_) => Some("work discovery panicked".into()),
                    };
                    if let Some(error) = error {
                        log::warn!("work discovery: {error}");
                        if !worker_stop.load(Ordering::Acquire) && checkpoint().is_ok() {
                            let mut report = WorkInventory::default();
                            report.unreadable.push(error);
                            let _ = report.publish_checked(&journal, checkpoint.as_ref());
                        }
                    }
                    if worker_stop.load(Ordering::Acquire) || checkpoint().is_err() {
                        return;
                    }
                    // The pass ends here: what follows is not part of what
                    // the rests between passes are measured from.
                    let pass = started.elapsed();
                    // A panic in the read ends this read, not work discovery.
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        history_walk.after_pass(&journal, &backlog, &|| {
                            worker_stop.load(Ordering::Acquire) || checkpoint().is_err()
                        });
                    }))
                    .is_err()
                    {
                        log::warn!("history consolidation panicked");
                    }
                    #[cfg(feature = "glow-dev")]
                    if automatic
                        && !worker_stop.load(Ordering::Acquire)
                        && checkpoint().is_ok()
                        && std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            glow_worker.after_discovery_pass(
                                &journal,
                                jiff::Timestamp::now(),
                                &worker_stop,
                                &checkpoint,
                            );
                        }))
                        .is_err()
                    {
                        log::warn!("daily glow words panicked");
                    }
                    if worker_stop.load(Ordering::Acquire) || checkpoint().is_err() {
                        return;
                    }
                    let ended = Instant::now();
                    let owner_days = owner_days_in_queue(&journal, &queue, automatic);
                    let owner_done = || {
                        owner_days
                            .iter()
                            .any(|(day, week)| !owner_work_in_queue(&queue, day, week.as_deref()))
                    };
                    // A ranking cut at its limit leaves owed work unranked; once
                    // the queue has used it up, the rest is worth finding now.
                    let full = backlog.handed >= RANKED;
                    let drained = || queue.discovered_len() == 0;
                    let mut early: Vec<(Instant, &dyn Fn() -> bool)> = Vec::new();
                    if !owner_days.is_empty() {
                        early.push((ended + pass, &owner_done));
                    }
                    // A capped pass may have omitted whole requests. Revisit
                    // its cut when another request has had its first trial,
                    // including when only explicit requests are being worked.
                    let trials_changed = || !prior_trials.same_outage(&queue.failed_day_requests());
                    if full {
                        early.push((ended, &trials_changed));
                    }
                    if automatic && full {
                        early.push((
                            ended + MIN_REST.max(pass * DRAINED_REST_PER_PASS),
                            &drained,
                        ));
                    }
                    // Use the deadline published by this pass. History work
                    // can consume some of the rest before we get here.
                    if !rest(
                        &receiver,
                        backlog.wake.or_else(|| automatic.then(||ended+rest_after(pass))),
                        &early,
                    ) {
                        return;
                    }
                }
            });
        let handle = match spawned {
            Ok(handle) => Some(handle),
            Err(error) => {
                stopped.store(true, Ordering::Release);
                log::warn!("could not start work discovery: {error}");
                None
            }
        };
        Self {
            stopped,
            wake,
            handle,
        }
    }

    pub fn request(&self) {
        let _ = self.wake.try_send(());
    }
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        self.request();
    }
    /// Desktop shutdown waits inside the supervisor's remaining budget.
    /// Embedded callers still join unconditionally before returning ownership.
    pub fn is_finished(&self) -> bool {
        self.handle
            .as_ref()
            .is_none_or(std::thread::JoinHandle::is_finished)
    }
    pub fn shutdown_checked(&mut self) -> Result<(), String> {
        self.stop();
        if let Some(handle) = self.handle.take() {
            handle
                .join()
                .map_err(|_| "work discovery failed to join".to_owned())?;
        }
        Ok(())
    }
    pub fn shutdown(&mut self) {
        let _ = self.shutdown_checked();
    }
}

impl Drop for WorkDiscovery {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Republish a resting pass's snapshot with a later next pass. It is still the
/// snapshot as of its pass; only the promise moves.
/// What the last pass handed the queue.
#[derive(Default)]
struct Backlog {
    wake: Option<Instant>,
    #[cfg(test)]
    explicit_due_ms: Option<i64>,
    /// How many ranked tasks the pass handed over.
    handed: usize,
    /// What the pass found of import and history work, when it inspected
    /// every day.
    history: Option<HistoryWork>,
    /// Earliest permitted whole-day or segment retry.
    #[cfg(test)]
    earliest_next_retry_ms: Option<i64>,
    /// What the pass handed over, and the snapshot it published.
    #[cfg(test)]
    offered: Vec<DiscoveredTask>,
    #[cfg(test)]
    published: Option<WorkInventory>,
}

struct DayWork {
    daily_retry_ms: Option<i64>,
    pending_speech: Vec<(WorkBand, SpeechWakeEnvelope)>,
    pending_library_stills: Vec<String>,
    pending_email_attachments: Vec<(String, String, Vec<String>)>,
    candidates: Vec<DiscoveredTask>,
    completed_segments: BTreeSet<Coordinate>,
    daily_current: bool,
    history: HistoryDay,
    observed_talent_retries: Vec<String>,
    /// Whether each held step listed on the day still has a retry left or
    /// under way.
    retry_left: BTreeMap<String, bool>,
}

/// Note whether a held step has a retry left or under way. Once a retry has
/// taken its permission, none is left until it finishes, so count it here.
/// A step noted twice keeps a retry either noting found.
fn note_retry_left(retry_left: &mut BTreeMap<String, bool>, id: &str, left: bool) {
    *retry_left.entry(id.to_owned()).or_default() |= left;
}

#[derive(Default)]
struct HistoryDay {
    /// Daily evidence is deferred while the indexed archive prerequisite remains.
    archive_pending: bool,
    owed: u64,
    segments_owed: u64,
    daily_units_owed: u64,
    set_aside: u64,
    segments_set_aside: u64,
    daily_units_set_aside: u64,
}

fn priority(
    day: &str,
    segment: Option<&str>,
    today: jiff::civil::Date,
    explicit: Option<WorkBand>,
) -> WorkPriority {
    let mut command = vec!["journal".into(), "think".into(), "--day".into(), day.into()];
    if let Some(segment) = segment {
        command.extend(["--segment".into(), segment.into()]);
    }
    let mut priority = solstone_core_system::priority::classify(&command, today);
    if let Some(band) = explicit {
        priority.band = band;
    }
    priority
}

/// A past day's daily outputs complete history alongside its recordings when
/// one was never made or its own day's evidence changed, as when the walk
/// re-senses that day. The entity review reads only the seven days before its
/// day, which the newest-first walk re-senses after it, so its re-make waits
/// for band 6 rather than repeating once per day the walk passes. A mixed day
/// takes the same band; explicit owner/import priorities win.
fn daily_priority(
    mut priority: WorkPriority,
    coverage: &daily_coverage::DailyCoverage,
) -> WorkPriority {
    if priority.band == WorkBand::Remake && owes_own_day(coverage) {
        priority.band = WorkBand::Completing;
    }
    priority
}

/// The import place a day's daily work takes, if any. An import holds it there
/// until the import is fulfilled. Note history is arriving only while the day
/// owes its own outputs: an entity review re-owed by the days before it is a
/// remake, as on any day, and at the import place it would run again each time
/// the walk re-senses one of those days.
fn imported_daily_band(
    note_history: bool,
    in_import: bool,
    coverage: &daily_coverage::DailyCoverage,
) -> Option<WorkBand> {
    (in_import || (note_history && owes_own_day(coverage))).then_some(WorkBand::Import)
}

/// Whether a day owes a daily output that was never made or whose own day's
/// evidence changed, rather than only ones the days before it re-owe.
fn owes_own_day(coverage: &daily_coverage::DailyCoverage) -> bool {
    coverage.units.iter().any(|unit| {
        unit.state.is_owed()
            && match unit.owed_by.as_deref() {
                Some("never_made") => true,
                Some("evidence_changed") => {
                    solstone_core_system::daily_evidence::evidence_day_offsets(&unit.identity.name)
                        == [0]
                }
                _ => false,
            }
    })
}

/// The queue reference of a from-scratch request's run.
fn from_scratch_reference(day: &str, id: &str) -> String {
    format!("supervisor-work-{day}-{id}")
}

fn waiting_day_request(intent: Option<&OwnerIntent>, priority: WorkPriority) -> Option<Arc<str>> {
    intent
        .filter(|intent| !intent.owner_stopped && priority.band == WorkBand::Waiting)
        .map(|intent| Arc::from(intent.id.as_str()))
}

fn task(
    day: &str,
    segment: Option<(&str, &str)>,
    priority: WorkPriority,
    intent: Option<&OwnerIntent>,
) -> DiscoveredTask {
    let mut tail = vec!["think".to_owned(), "--day".into(), day.into()];
    let from_scratch = intent.is_some_and(|intent| intent.from_scratch);
    if let Some((segment, stream)) = segment {
        tail.extend([
            "--segment".into(),
            segment.into(),
            "--stream".into(),
            stream.into(),
            "--repair-segment".into(),
        ]);
    } else if let Some(intent) = intent.filter(|intent| intent.from_scratch) {
        tail.extend([
            "--from-scratch".into(),
            "--work-intent".into(),
            intent.id.clone(),
        ]);
    } else {
        tail.push("--daily-only".into());
    }
    let reference = match (segment, intent.filter(|i| i.from_scratch)) {
        (Some((segment, stream)), _) => format!("supervisor-work-{day}-{stream}-{segment}"),
        (None, Some(intent)) => from_scratch_reference(day, &intent.id),
        (None, None) => format!("supervisor-work-{day}-daily"),
    };
    DiscoveredTask {
        day_request: waiting_day_request(intent, priority),
        request: BusTaskRequest {
            cmd: TaskArgv::from_wire(canonical_journal_command(tail))
                .expect("nonempty journal command"),
            reference,
            day: Some(day.into()),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: Some(priority),
            daily_catchup_provenance: (segment.is_none() && !from_scratch)
                .then(|| DailyCatchupProvenance { day: day.into() }),
        },
    }
}

fn held(
    report: &mut WorkInventory,
    day: &str,
    segment: Option<(&str, &str)>,
    band: WorkBand,
    reason: &str,
) {
    report.holds.push(WorkHold {
        retry_unit: None,
        day: day.into(),
        segment: segment.map(|(s, _)| s.into()),
        stream: segment.map(|(_, s)| s.into()),
        band,
        reason: reason.into(),
    });
}

/// Segment work held on a Strava tile: body data, which no talent reads.
fn is_body_data_hold(unit: &Unit) -> bool {
    matches!(unit, Unit::Segment { stream, .. }
        if stream == solstone_core_format::content::strava_body::STRAVA_STREAM)
}

// A legacy callback job is superseded only after its joined result
// has landed. No extra permission is spent and no other hold is reset.
fn replaced_glow_hold(journal: &Path, unit: &Unit) -> bool {
    use solstone_core_segment::glow::{self, runs};
    let Unit::Raw {
        handler, output, ..
    } = unit
    else {
        return false;
    };
    if handler != "transcribe"
        || !output.ends_with(".gtext")
        || runs::is_run_output(Path::new(output))
    {
        return false;
    }
    let Ok(dir) = unit.segment_directory(journal) else {
        return false;
    };
    let Some(g) = glow::load(&dir) else {
        return false;
    };
    let raw = Path::new(output).with_extension("gwav");
    g.voice_runs().into_iter().any(|run| {
        run.len() > 1
            && run.iter().any(|m| Path::new(&m.file) == raw)
            && runs::accepted(&dir, &run).is_some()
    })
}

/// End segment work held on a Strava tile as its retry would, accepted and
/// released, under the unit's execution claim, so it is neither dispatched nor
/// shown as held. A run holding the claim ends it itself.
fn settle_body_data_holds(
    journal: &Path,
    records: Vec<work_retry::Record>,
    errors: &mut Vec<String>,
) -> Vec<work_retry::Record> {
    records
        .into_iter()
        .filter(|record| {
            if !is_body_data_hold(&record.unit) {
                if replaced_glow_hold(journal, &record.unit)
                    && let Ok(_claim) = work_retry::execution_claim(journal, &record.unit)
                    && replaced_glow_hold(journal, &record.unit)
                {
                    match work_retry::reconcile_accepted(journal, &record.unit) {
                        Ok(()) => return false,
                        Err(error) => errors.push(format!("{}: {error}", record.unit.day())),
                    }
                }
                return true;
            }
            if let Ok(_claim) = work_retry::execution_claim(journal, &record.unit)
                && let Err(error) = work_retry::reconcile_accepted(journal, &record.unit)
            {
                errors.push(format!("{}: {error}", record.unit.day()));
            }
            false
        })
        .collect()
}

fn retry_imported(unit: &Unit, imports: &[ImportThinking]) -> bool {
    imports.iter().any(|import| match unit {
        Unit::Raw {
            day,
            segment,
            stream,
            ..
        }
        | Unit::Segment {
            day,
            segment,
            stream,
            ..
        } => import.segments.contains(&Coordinate {
            day: day.clone(),
            segment: segment.clone(),
            stream: stream.clone(),
        }),
        Unit::Daily { day, talent, .. } if talent != "daily_schedule" => import.days.contains(day),
        _ => false,
    })
}

/// The place a held unit's retry takes: an owner's ask is waited on, a
/// declared fix completes the journal, and imported material keeps its own.
fn retry_band(cause: Option<&str>, imported: bool) -> Option<WorkBand> {
    match cause {
        Some(cause) if cause.starts_with("owner:") => Some(WorkBand::Waiting),
        Some(cause) if cause.starts_with("fix:") => Some(WorkBand::Completing),
        _ => imported.then_some(WorkBand::Import),
    }
}

/// The run that retries one held unit under the cause that granted it.
fn retry_task(
    intent: Option<&OwnerIntent>,
    kind: &str,
    day: &str,
    id: &str,
    cause: &str,
    priority: WorkPriority,
) -> DiscoveredTask {
    DiscoveredTask {
        // A unit's existing grant authorizes execution. If the work also
        // serves a waiting day request, this attempt is its recovery turn.
        day_request: waiting_day_request(intent, priority),
        request: BusTaskRequest {
            cmd: TaskArgv::from_wire(canonical_journal_command([
                "think",
                "--day",
                day,
                "--retry-unit",
                id,
                "--retry-cause",
                cause,
            ]))
            .expect("retry command"),
            reference: format!("supervisor-retry-{kind}-{day}-{id}"),
            day: Some(day.into()),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: Some(priority),
            daily_catchup_provenance: None,
        },
    }
}

fn waiting_audio<'a>(output: &Path, header: &'a serde_json::Value) -> Option<&'a str> {
    use solstone_core_processing_record::{expected_handler, vocab};
    let record = header.get("_solstone_processing")?;
    if record["schema"] != vocab::SCHEMA
        || record["state"] != vocab::STATE_FAILED
        || record["handler"] != vocab::HANDLER_TRANSCRIBE
        || !matches!(
            record["reason_code"].as_str(),
            Some("server_not_ready" | "no_port")
        )
    {
        return None;
    }
    use solstone_core_segment::glow;
    let name = header.get("raw")?.as_str()?;
    if !speech_routing::is_safe_filename(name) {
        return None;
    }
    let source = output.with_file_name(name);
    (glow::output(&source) == output
        && (expected_handler(source.extension()?.to_str()?) == Some(vocab::HANDLER_TRANSCRIBE)
            || (glow::ENABLED && glow::handler(&source) == Some(vocab::HANDLER_TRANSCRIBE))))
    .then_some(name)
}

// Only the original, single failed header may still be waiting. An existing
// intent has its own wake coordinator. Leave any words or corrections alone.
fn still_waiting(
    journal: &Path,
    raw: &Path,
    unreadable: &mut Vec<String>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, String> {
    use solstone_core_segment::glow::{self, runs};
    let output = glow::output(raw);
    let Ok(id) =
        work_retry::raw::unit_for_output(journal, &output, "transcribe").and_then(|u| u.id())
    else {
        return Ok(false);
    };
    if !matches!(speech_routing::read_intent_strict(journal, &id), Ok(None))
        || !output.symlink_metadata().is_ok_and(|m| {
            m.is_file()
                && m.len() <= solstone_core_processing_record::vocab::MAX_FIRST_ROW_BYTES as u64
        })
        || !raw.symlink_metadata().is_ok_and(|m| m.is_file())
    {
        return Ok(false);
    }
    let Some(header) = std::fs::read(&output)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
    else {
        return Ok(false);
    };
    let record = &header["_solstone_processing"];
    let eligible = waiting_audio(&output, &header)
        == raw.file_name().and_then(|name| name.to_str())
        && header
            .get(solstone_core_processing_record::vocab::AUDIO_TRANSCRIPT_ROW_KEY)
            .is_none()
        && header.get("text").is_none()
        && header.get("granola").is_none()
        && (!runs::is_run_output(&output)
            || runs::voice_run(raw).is_some_and(|run| record.get(runs::RUN) == Some(&run.proof)))
        && raw
            .metadata()
            .is_ok_and(|m| record["input_size"] == m.len())
        && solstone_core_processing_record::outputs_naming(raw).is_empty();
    if !eligible {
        return Ok(false);
    }
    let Some(hash) = record.get("input_sha256") else {
        return Ok(true);
    };
    // The fingerprint reader returns both checkpoint and I/O errors as
    // strings. Only an I/O error is local to this source.
    let cancelled = std::cell::Cell::new(false);
    match work_retry::file_fingerprint_checked(raw, &|| {
        checkpoint().inspect_err(|_| cancelled.set(true))
    }) {
        Ok(actual) => Ok(hash == &actual),
        Err(error) if cancelled.get() => Err(error),
        Err(error) => {
            unreadable.push(format!("{}: {error}", raw.display()));
            Ok(false)
        }
    }
}

fn dispatch_waiting_speech(
    journal: &Path,
    pending: Vec<(WorkBand, SpeechWakeEnvelope)>,
    left: &mut usize,
    unreadable: &mut Vec<String>,
    sink: &dyn SpeechWakeSink,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    for (band, mut wake) in pending {
        if *left == 0 {
            break;
        }
        checkpoint()?;
        let allowed = || -> Result<bool, String> {
            let policy = WorkPolicy::read(journal)?;
            Ok(policy.lane == ThinkingLane::Unavailable
                && !(policy.backfill_paused && band >= WorkBand::Import)
                && solstone_core_journal_config::no_thinking_engine_chosen(journal)
                && !work_intent::read(journal)?
                    .get(&wake.day)
                    .is_some_and(|ask| ask.owner_stopped || ask.from_scratch)
                && solstone_core_system::processing::processing_allowed(journal))
        };
        if !allowed()? {
            continue;
        }
        let mut dir = journal.join("chronicle").join(&wake.day);
        if let Some(stream) = &wake.stream {
            dir.push(stream);
        }
        dir.push(&wake.segment);
        for name in std::mem::take(&mut wake.files) {
            if still_waiting(journal, &dir.join(&name), unreadable, checkpoint)? {
                wake.files.push(name);
            }
        }
        if wake.files.is_empty() {
            continue;
        }
        checkpoint()?;
        if speech_routing::segment_is_tombstoned(&dir) || !allowed()? {
            continue;
        }
        if let Err(error) = sink.emit_wake(&wake) {
            log::warn!("could not wake waiting speech: {error}");
            *left = 0;
            break;
        }
        *left -= 1;
    }
    Ok(())
}

/// Read native writer evidence on the discovery worker. The permission ledger
/// keeps the original failed input; it does not make this scan authoritative.
#[allow(clippy::too_many_arguments)]
fn raw_retries(
    journal: &Path,
    day: &str,
    today: jiff::civil::Date,
    segment: &solstone_core_system_health::DaySegment,
    intent: Option<&OwnerIntent>,
    imports: &[ImportThinking],
    policy: WorkPolicy,
    capped: &BTreeSet<solstone_core_system_health::TerminalUnit>,
    permanently_held: &mut bool,
    retry_left: &mut BTreeMap<String, bool>,
    speech: &mut Vec<String>,
    report: &mut WorkInventory,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<DiscoveredTask>, String> {
    let directory = match segment.stream_layout {
        solstone_core_journal_io::SegmentLayout::Direct => {
            journal.join("chronicle").join(day).join(&segment.key)
        }
        solstone_core_journal_io::SegmentLayout::Named => journal
            .join("chronicle")
            .join(day)
            .join(&segment.stream)
            .join(&segment.key),
    };
    let mut tasks = Vec::new();
    if segment.stream != solstone_core_format::content::strava_body::STRAVA_STREAM {
        for talent in solstone_core_system_health::SEGMENT_FLOOR_TALENTS {
            let unit = Unit::Segment {
                day: day.into(),
                stream: segment.stream.clone(),
                segment: segment.key.clone(),
                talent: (*talent).into(),
                direct: matches!(
                    segment.stream_layout,
                    solstone_core_journal_io::SegmentLayout::Direct
                ),
            };
            // Only a capped talent is observed here, so test that before reading.
            if capped.contains(&solstone_core_system_health::TerminalUnit {
                day: day.into(),
                mode: "segment".into(),
                name: (*talent).into(),
                facet: None,
                stream: Some(segment.stream.clone()),
                segment: Some(segment.key.clone()),
                activity: None,
            }) && work_retry::read(journal, &unit.id()?)?.is_none()
            {
                match work_retry::input::current(journal, &unit) {
                    Ok(input) => work_retry::observe_held_checked(
                        journal,
                        &unit,
                        "floor_failed",
                        &input,
                        checkpoint,
                    )?,
                    Err(error) => report.unreadable.push(error),
                }
            }
        }
    }
    // Inspect camera frames, recordings and joined speech outputs, never superseded callback attempts.
    let glow_outputs = std::cell::OnceCell::new();
    for entry in std::fs::read_dir(&directory).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let camera = match path.extension().and_then(|p| p.to_str()) {
            Some("jsonl") => false,
            Some("gtext") if solstone_core_segment::glow::ENABLED => {
                let outputs = glow_outputs.get_or_init(|| {
                    use solstone_core_segment::glow;
                    glow::load(&directory)
                        .into_iter()
                        .flat_map(|g| g.analysis().media)
                        .filter_map(|item| {
                            let source = directory.join(item.file);
                            let camera = matches!(item.kind.as_str(), "front" | "rear");
                            if camera || item.recording || glow::runs::run_output(&source).is_some()
                            {
                                Some((glow::output(&source), (source, camera)))
                            } else {
                                None
                            }
                        })
                        .collect::<BTreeMap<_, _>>()
                });
                let Some((source, camera)) = outputs.get(&path) else {
                    continue;
                };
                // The reading can outlive its original after retention.
                let regular = |p: &std::path::Path| match std::fs::symlink_metadata(p) {
                    Ok(meta) => Ok(meta.is_file()),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
                    Err(error) => Err(format!("{}: {error}", p.display())),
                };
                if !camera && solstone_core_segment::glow::handler(source) != Some("transcribe") {
                    continue;
                }
                if !regular(&path)? || !regular(source)? {
                    continue;
                }
                *camera
            }
            _ => continue,
        };
        let evidence = match work_retry::raw::inspect_output_with_header(
            journal,
            &path,
            checkpoint,
            |header| {
                if policy.lane == ThinkingLane::Unavailable
                    && let Some(name) = waiting_audio(&path, header)
                {
                    speech.push(name.to_owned());
                }
            },
        )
        .map_err(String::from)
        {
            Ok(Some(evidence)) => evidence,
            Ok(None) => continue,
            Err(error) => {
                report
                    .unreadable
                    .push(format!("{}: {error}", path.display()));
                continue;
            }
        };
        work_retry::raw::observe_checked(journal, &evidence, checkpoint)?;
        let id = evidence.unit.id()?;
        // A durable day ask is expanded idempotently, never renewed by ticks.
        if let Some(intent) = intent {
            work_retry::request_with_id_checked(journal, &evidence.unit, &intent.id, checkpoint)?;
        }
        let record = work_retry::read(journal, &id)?.ok_or("missing native hold")?;
        let grant = if camera {
            record.camera_frame_permission(&evidence.input)
        } else {
            record.permission(&evidence.input, work_retry::DECLARED_FIXES)
        };
        let imported = retry_imported(&record.unit, imports);
        let explicit = retry_band(grant.as_ref().map(|a| a.cause.as_str()), imported);
        let p = priority(day, Some(&segment.key), today, explicit);
        report.holds.push(WorkHold {
            retry_unit: Some(id.clone()),
            day: day.into(),
            segment: Some(segment.key.clone()),
            stream: Some(segment.stream.clone()),
            band: p.band,
            reason: record.reason.clone(),
        });
        note_retry_left(retry_left, &id, grant.is_some() || record.attempt.is_some());
        let now = jiff::Timestamp::now().as_millisecond();
        let resting = camera && record.camera_resting(now);
        // Health sends one wake before dispatch. Unlike a day request, an
        // individual owner grant isn't in owner_days_in_queue. Schedule a
        // check on offering it too, before the handler can return it.
        if camera
            && policy.permits(WorkBand::Waiting)
            && grant
                .as_ref()
                .or(record.attempt.as_ref())
                .is_some_and(|a| a.cause.starts_with("owner:"))
        {
            let due = record
                .camera_retry_after_ms
                .filter(|due| *due > now)
                .unwrap_or_else(|| now.saturating_add(MIN_REST.as_millis() as i64));
            report.next_pass_ms = Some(report.next_pass_ms.unwrap_or(due).min(due));
        }
        let Some(grant) = grant else {
            *permanently_held = true;
            continue;
        };
        if !policy.permits(p.band) {
            report.band(p.band).permission_held += 1;
            continue;
        }
        if resting {
            continue;
        }
        report.band(p.band).eligible += 1;
        tasks.push(retry_task(intent, "raw", day, &id, &grant.cause, p));
    }
    Ok(tasks)
}

#[allow(clippy::too_many_arguments)]
fn daily_retries(
    journal: &Path,
    day: &str,
    coverage: &daily_coverage::DailyCoverage,
    roots: Option<&DiscoveryTalentRoots>,
    intent: Option<&OwnerIntent>,
    imports: &[ImportThinking],
    policy: WorkPolicy,
    ready: bool,
    ask: crate::owner_asks::DayAsk,
    permanently_held: &mut BTreeSet<String>,
    retry_left: &mut BTreeMap<String, bool>,
    report: &mut WorkInventory,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<DiscoveredTask>, String> {
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date();
    let mut candidates = Vec::new();
    for covered in &coverage.units {
        let unit = Unit::Daily {
            day: day.into(),
            talent: covered.identity.name.clone(),
            facet: covered.identity.facet.clone(),
        };
        let Some(input) = observe_daily_retry(journal, &unit, roots, checkpoint)? else {
            continue;
        };
        let id = unit.id()?;
        if let Some(intent) = intent {
            work_retry::request_with_id_checked(journal, &unit, &intent.id, checkpoint)?;
        }
        let record = work_retry::read(journal, &id)?.ok_or("daily permission missing")?;
        let grant = record.permission(&input, work_retry::DECLARED_FIXES);
        let imported = retry_imported(&record.unit, imports);
        let explicit = retry_band(grant.as_ref().map(|a| a.cause.as_str()), imported);
        let mut p = priority(day, None, today, explicit);
        p.band = ask.band(p.band);
        if !covered.state.is_owed() {
            report.band(p.band).daily_units_owed += 1;
        }
        report.holds.push(WorkHold {
            retry_unit: Some(id.clone()),
            day: day.into(),
            segment: None,
            stream: None,
            band: p.band,
            reason: record.reason.clone(),
        });
        note_retry_left(retry_left, &id, grant.is_some() || record.attempt.is_some());
        let Some(grant) = grant else {
            permanently_held.insert(id);
            continue;
        };
        if !ready {
            report.band(p.band).prerequisite_held += 1;
            continue;
        }
        if !policy.permits(p.band) {
            report.band(p.band).permission_held += 1;
            continue;
        }
        report.band(p.band).eligible += 1;
        candidates.push(retry_task(intent, "daily", day, &id, &grant.cause, p));
    }
    Ok(candidates)
}

#[allow(
    clippy::too_many_arguments,
    reason = "The discovery inputs and bound publication checkpoint remain explicit."
)]
fn talent_retries(
    journal: &Path,
    day: &str,
    prelisted: Option<&[work_retry::Record]>,
    extra_unit_ids: &[String],
    intent: Option<&OwnerIntent>,
    imports: &[ImportThinking],
    policy: WorkPolicy,
    ask: crate::owner_asks::DayAsk,
    permanently_held_activities: &mut u64,
    retry_left: &mut BTreeMap<String, bool>,
    report: &mut WorkInventory,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Vec<DiscoveredTask>, String> {
    let records: Vec<work_retry::Record> = match prelisted {
        Some(day_records) => {
            let mut combined = Vec::with_capacity(day_records.len() + extra_unit_ids.len());
            let mut seen = BTreeSet::new();
            for record in day_records {
                if let Ok(id) = record.unit.id() {
                    seen.insert(id);
                }
                combined.push(record.clone());
            }
            for extra_id in extra_unit_ids {
                if !seen.insert(extra_id.clone()) {
                    continue;
                }
                if let Some(record) =
                    work_retry::read(journal, extra_id)?.filter(|record| record.held)
                    && record.unit.day() == day
                    && matches!(record.unit, Unit::Segment { .. } | Unit::Activity { .. })
                    && !is_body_data_hold(&record.unit)
                {
                    combined.push(record);
                }
            }
            combined
        }
        None => {
            let (listed, errors) = work_retry::list(journal);
            report.unreadable.extend(errors);
            listed
                .into_iter()
                .filter(|r| {
                    r.unit.day() == day
                        && matches!(r.unit, Unit::Segment { .. } | Unit::Activity { .. })
                        && !is_body_data_hold(&r.unit)
                })
                .collect()
        }
    };
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date();
    let mut candidates = Vec::new();
    for record in records {
        let id = record.unit.id()?;
        let Some(record) = work_retry::read(journal, &id)?.filter(|record| record.held) else {
            continue;
        };
        match crate::retry::set_aside_recording(journal, &record.unit) {
            SetAsideRecording::Kept => {}
            // There is nothing to try until the owner recovers it.
            SetAsideRecording::Deleted => continue,
            // Nothing is left to try, and nothing the owner could do about it.
            SetAsideRecording::Gone => {
                work_retry::release_gone_checked(journal, &record.unit, checkpoint)?;
                continue;
            }
        }
        let current = match &record.unit {
            Unit::Activity { .. } => crate::activity_held_input(journal, &record.unit),
            _ => work_retry::input::current(journal, &record.unit).map(Some),
        };
        let input = match current {
            Ok(Some(input)) => Some(input),
            Ok(None) => continue,
            Err(error) => {
                report.unreadable.push(format!("{day}: {error}"));
                None
            }
        };
        let record = if let Some(intent) = intent {
            work_retry::request_with_id_checked(journal, &record.unit, &intent.id, checkpoint)?;
            let Some(refreshed) = work_retry::read(journal, &id)?.filter(|record| record.held)
            else {
                continue;
            };
            refreshed
        } else {
            record
        };
        let grant = input
            .as_ref()
            .and_then(|input| record.permission(input, work_retry::DECLARED_FIXES));
        let imported = retry_imported(&record.unit, imports);
        let explicit = retry_band(grant.as_ref().map(|a| a.cause.as_str()), imported);
        let (segment, stream) = match &record.unit {
            Unit::Segment {
                segment, stream, ..
            } => (Some(segment.clone()), Some(stream.clone())),
            _ => (None, None),
        };
        let mut p = priority(day, segment.as_deref(), today, explicit);
        // Spend is permitted on the band the ask gives the day, whatever
        // place a correction takes.
        let mut spend = p.band;
        if matches!(record.unit, Unit::Activity { .. }) {
            spend = ask.band(p.band);
            p = ask.priority(p, day);
        }
        report.holds.push(WorkHold {
            retry_unit: Some(id.clone()),
            day: day.into(),
            segment,
            stream,
            band: p.band,
            reason: record.reason.clone(),
        });
        if matches!(record.unit, Unit::Activity { .. }) {
            report.band(p.band).activities_owed += 1;
        }
        // A step whose input can't be read keeps a retry: nothing proves it spent.
        note_retry_left(
            retry_left,
            &id,
            grant.is_some() || input.is_none() || record.attempt.is_some(),
        );
        let Some(grant) = grant else {
            if matches!(record.unit, Unit::Activity { .. }) {
                *permanently_held_activities += 1;
            }
            continue;
        };
        if !policy.permits(spend) {
            report.band(p.band).permission_held += 1;
            continue;
        }
        report.band(p.band).eligible += 1;
        candidates.push(retry_task(intent, "talent", day, &id, &grant.cause, p));
    }
    Ok(candidates)
}

#[derive(Default)]
struct TransientRetryPass {
    candidates: Vec<DiscoveredTask>,
    active_segments: BTreeSet<Coordinate>,
    earliest_next_retry_ms: Option<i64>,
}

fn transient_segment_explicit_band(
    journal: &Path,
    day: &str,
    stream: &str,
    segment: &str,
    today: jiff::civil::Date,
    intent: Option<&OwnerIntent>,
    imports: &[ImportThinking],
) -> Option<WorkBand> {
    let age_days = solstone_core_time::parse_day(day)
        .map(|date| today.duration_since(date).as_hours() / 24)
        .unwrap_or(0);
    let is_note_history = (age_days > 7
        && solstone_core_segment::is_obsidian_stream(journal, stream))
        || (age_days > 0
            && !solstone_core_segment::is_obsidian_stream(journal, stream)
            && solstone_core_segment::is_syncing_source_stream(journal, stream));
    let coordinate = Coordinate {
        day: day.into(),
        stream: stream.into(),
        segment: segment.into(),
    };
    let imported = is_note_history
        || imports
            .iter()
            .any(|import| import.segments.contains(&coordinate) || import.days.contains(day));
    intent
        .map(|_| WorkBand::Waiting)
        .or_else(|| (stream == "import.archive").then_some(WorkBand::Import))
        .or_else(|| imported.then_some(WorkBand::Import))
}

#[allow(clippy::too_many_arguments)]
fn transient_talent_retries(
    journal: &Path,
    day: &str,
    records: &[work_retry::Record],
    intent: Option<&OwnerIntent>,
    imports: &[ImportThinking],
    policy: WorkPolicy,
    report: &mut WorkInventory,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<TransientRetryPass, String> {
    let mut pass = TransientRetryPass::default();
    if records.is_empty() {
        return Ok(pass);
    }
    let now = jiff::Timestamp::now();
    let now_ms = now.as_millisecond();
    let today = now
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date();
    for record in records {
        if !crate::retry::is_transient_retry_unit(&record.unit) || is_body_data_hold(&record.unit) {
            continue;
        }
        let id = record.unit.id()?;
        let Some(record) =
            work_retry::read(journal, &id)?.filter(work_retry::Record::is_pending_transient_retry)
        else {
            continue;
        };
        let Unit::Segment {
            segment, stream, ..
        } = &record.unit
        else {
            continue;
        };
        match crate::retry::inspect_transient_segment(journal, &record.unit) {
            crate::retry::TransientSegmentState::Live => {}
            crate::retry::TransientSegmentState::Stale => {
                work_retry::dismiss_stale_transient_checked(journal, &record.unit, checkpoint)?;
                continue;
            }
            crate::retry::TransientSegmentState::Unreadable(error) => {
                report.unreadable.push(format!("{day}: {error}"));
                continue;
            }
        }
        pass.active_segments.insert(Coordinate {
            day: day.into(),
            stream: stream.clone(),
            segment: segment.clone(),
        });
        let explicit =
            transient_segment_explicit_band(journal, day, stream, segment, today, intent, imports);
        let p = priority(day, Some(segment), today, explicit);
        if let Some(count) = record.pending_retry_due(now_ms) {
            if policy.permits(p.band) {
                report.band(p.band).eligible += 1;
                pass.candidates.push(retry_task(
                    intent,
                    "talent",
                    day,
                    &id,
                    &work_retry::transient_retry_cause(count),
                    p,
                ));
            } else {
                report.band(p.band).permission_held += 1;
            }
        } else if let Some(due_ms) = record.next_retry_ms
            && policy.permits(p.band)
        {
            pass.earliest_next_retry_ms = Some(
                pass.earliest_next_retry_ms
                    .map_or(due_ms, |prev| prev.min(due_ms)),
            );
        }
    }
    Ok(pass)
}

type DayHealthPair = (
    solstone_core_system_health::FoldRead<
        BTreeMap<
            solstone_core_system_health::SegmentIdentity,
            solstone_core_system_health::SegmentProgress,
        >,
    >,
    solstone_core_system_health::FoldRead<solstone_core_system_health::SegmentTalentFailures>,
);

struct DaySources<'a> {
    imports: &'a [ImportThinking],
    archive_coordinates: &'a BTreeSet<Coordinate>,
    roots: Option<&'a DiscoveryTalentRoots>,
    coverage_pass: Option<&'a daily_coverage::DailyCoveragePass>,
    day_health: Option<Result<DayHealthPair, String>>,
    ask: crate::owner_asks::DayAsk,
}

#[derive(Default)]
struct EmailAttachmentCapabilities {
    thinking_engine: std::cell::Cell<Option<bool>>,
    pdf_worker: std::cell::Cell<Option<bool>>,
}

impl EmailAttachmentCapabilities {
    fn has_thinking_engine(&self, journal: &Path) -> bool {
        if let Some(cached) = self.thinking_engine.get() {
            return cached;
        }
        let config = solstone_core_sense::config::read_config(journal);
        let ready = !solstone_core_sense::config::no_thinking_engine(&config);
        self.thinking_engine.set(Some(ready));
        ready
    }

    fn has_pdf_worker(&self) -> bool {
        if let Some(cached) = self.pdf_worker.get() {
            return cached;
        }
        let ready = solstone_core_import_sources::document::pdf_worker_available();
        self.pdf_worker.set(Some(ready));
        ready
    }
}

#[cfg(test)]
#[allow(
    clippy::too_many_arguments,
    reason = "The discovery inputs and bound publication checkpoint remain explicit."
)]
fn inspect_day(
    journal: &Path,
    day: &str,
    queue: &TaskQueue,
    intent: Option<&OwnerIntent>,
    sources: DaySources<'_>,
    policy: WorkPolicy,
    report: &mut WorkInventory,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<DayWork, String> {
    inspect_day_with_capabilities(
        journal,
        day,
        queue,
        intent,
        sources,
        policy,
        report,
        checkpoint,
        &EmailAttachmentCapabilities::default(),
    )
}

#[allow(
    clippy::too_many_arguments,
    reason = "The discovery inputs, pass-memoized capabilities, and bound checkpoint remain explicit."
)]
fn inspect_day_with_capabilities(
    journal: &Path,
    day: &str,
    queue: &TaskQueue,
    intent: Option<&OwnerIntent>,
    sources: DaySources<'_>,
    policy: WorkPolicy,
    report: &mut WorkInventory,
    checkpoint: &dyn Fn() -> Result<(), String>,
    email_caps: &EmailAttachmentCapabilities,
) -> Result<DayWork, String> {
    let now = jiff::Timestamp::now();
    let today = now
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date();
    let mut work = DayWork {
        daily_retry_ms: None,
        pending_speech: Vec::new(),
        pending_library_stills: Vec::new(),
        pending_email_attachments: Vec::new(),
        candidates: Vec::new(),
        completed_segments: BTreeSet::new(),
        daily_current: false,
        history: HistoryDay::default(),
        observed_talent_retries: Vec::new(),
        retry_left: BTreeMap::new(),
    };
    if intent.is_some_and(|intent| intent.owner_stopped) {
        work.history.owed = 1;
        held(report, day, None, WorkBand::Waiting, "owner_stopped");
        return Ok(work);
    }
    if let Some(intent) = intent.filter(|intent| intent.from_scratch) {
        work.history.owed = 1;
        let resumable = sources.roots.is_some_and(|r| r.rebuild_recovery)
            && work_intent::can_resume(journal, day, intent)?;
        if !intent.owner_stopped && (intent.state == IntentState::Queued || resumable) {
            let p = priority(day, None, today, Some(WorkBand::Waiting));
            report.band(p.band).owner_requests += 1;
            if policy.permits(p.band) {
                work.candidates.push(task(day, None, p, Some(intent)));
                report.band(p.band).eligible += 1;
            } else {
                report.band(p.band).permission_held += 1;
                held(report, day, None, p.band, "thinking_unavailable");
            }
        } else {
            // A claim no run holds was abandoned by a crash, shutdown or
            // cancellation: it starts over once, then becomes the ordinary ask.
            // One the queue stopped at its time cap becomes the ordinary ask at
            // once, since a restart stops at the same point. A failed one
            // becomes the ordinary ask. The next pass takes it. Until the queue
            // has reaped the run, its outcome is not known yet.
            let reference = from_scratch_reference(day, &intent.id);
            if !queue.contains_reference(&reference) {
                let cap_reached = queue.history().iter().any(|record| {
                    record.reference == reference
                        && record.exit_status == solstone_core_system::queue::TIMEOUT_EXIT_STATUS
                });
                work_intent::recover_interrupted(
                    journal,
                    day,
                    &intent.id,
                    cap_reached,
                    checkpoint,
                )?;
            }
            held(
                report,
                day,
                None,
                WorkBand::Waiting,
                if intent.owner_stopped {
                    "owner_stopped"
                } else if intent.state == IntentState::Claimed {
                    "interrupted_from_scratch"
                } else {
                    "failed_from_scratch"
                },
            );
        }
        return Ok(work);
    }
    let selected: Vec<_> = sources
        .archive_coordinates
        .iter()
        .filter(|c| c.day == day)
        .map(|c| (c.stream.clone(), c.segment.clone()))
        .collect();
    let (_, _, segments) = solstone_core_system_health::scan_day(
        &solstone_core_system_health::ArchiveFrontierSegmentSource {
            selected: &selected,
        },
        journal,
        day,
        now,
    )
    .map_err(|error| error.to_string())?;
    let (progress, failures) = match sources.day_health {
        Some(day_health) => day_health?,
        None => {
            let folds = solstone_core_system_health::read_day_health_folds(
                &solstone_core_system_health::FilesystemHealthLogSource::new(journal),
                day,
            )
            .map_err(|error| error.to_string())?;
            (folds.progress, folds.failures)
        }
    };
    if progress.malformed_line_count != 0 {
        return Err("segment progress contains unreadable records".into());
    }
    if failures.malformed_line_count != 0 {
        return Err("floor failure evidence is unreadable".into());
    }
    // Ready also needs every segment's saved outputs published; thought does
    // not, as daily work publishes those itself.
    let mut prerequisites_ready = true;
    let mut segments_thought = true;
    let mut recorded_seconds = 0_u64;
    let mut set_aside_seconds = 0_u64;
    let mut owed_segments = Vec::new();
    // A vault's notes from before the last week, and other syncing sources
    // (screenshots, granola, email, photos) from before today, are history
    // arriving, and take the ladder's import place (Band 4), as an equally
    // large import would.
    let age_days = solstone_core_time::parse_day(day)
        .map(|date| today.duration_since(date).as_hours() / 24)
        .unwrap_or(0);
    // Each stream's record is read once per day, not once per segment.
    let mut note_streams: HashMap<String, bool> = HashMap::new();
    let mut is_note_stream = |stream: &str| {
        *note_streams.entry(stream.to_owned()).or_insert_with(|| {
            (age_days > 7 && solstone_core_segment::is_obsidian_stream(journal, stream))
                || (age_days > 0
                    && !solstone_core_segment::is_obsidian_stream(journal, stream)
                    && solstone_core_segment::is_syncing_source_stream(journal, stream))
        })
    };
    let mut day_holds_note_history = false;
    let mut unpublished_library_stills = 0;
    for segment in &segments {
        let Some(seconds) = solstone_core_system_health::segment_recorded_seconds(segment) else {
            continue;
        };
        recorded_seconds += seconds;
        // Archive ASR belongs to the shared Sense workers. A segment repair
        // would create a second handler pool and bypass live-file priority.
        if segment.stream == "import.archive"
            && !solstone_core_system_health::segment_fully_sensed(&segment.data_state)
        {
            prerequisites_ready = false;
            segments_thought = false;
            work.history.owed += 1;
            continue;
        }
        let mut permanently_held = false;
        let mut speech = Vec::new();
        work.candidates.extend(raw_retries(
            journal,
            day,
            today,
            segment,
            intent,
            sources.imports,
            policy,
            &failures.value.capped,
            &mut permanently_held,
            &mut work.retry_left,
            &mut speech,
            report,
            checkpoint,
        )?);
        let coordinate = Coordinate {
            day: day.into(),
            stream: segment.stream.clone(),
            segment: segment.key.clone(),
        };
        let is_note_history = is_note_stream(&segment.stream);
        day_holds_note_history |= is_note_history;
        let imported = is_note_history
            || sources
                .imports
                .iter()
                .any(|import| import.segments.contains(&coordinate));
        let explicit = intent
            .map(|_| WorkBand::Waiting)
            .or_else(|| (segment.stream == "import.archive").then_some(WorkBand::Import))
            .or_else(|| imported.then_some(WorkBand::Import));
        let p = priority(day, Some(&segment.key), today, explicit);
        if !speech.is_empty() {
            work.pending_speech.push((
                p.band,
                SpeechWakeEnvelope {
                    day: day.to_owned(),
                    stream: matches!(
                        segment.stream_layout,
                        solstone_core_journal_io::SegmentLayout::Named
                    )
                    .then(|| segment.stream.clone()),
                    segment: segment.key.clone(),
                    files: speech,
                },
            ));
        }
        // Ask the live Sense pool to resume its still, never a second repair
        // pool. A kept photo with an optional retry remains a usable input to
        // ordinary segment/daily work even while the retry is outstanding.
        if segment.stream == solstone_core_segment::PHOTOS_SOURCE {
            let dir = journal
                .join("chronicle")
                .join(day)
                .join(&segment.stream)
                .join(&segment.key);
            if solstone_core_segment::photo_observation::library_photo_is_pending(&dir) {
                let held = solstone_core_sense::registry::library_photo_held(
                    journal,
                    &dir.join(solstone_core_format::content::LIBRARY_PHOTO_RAW),
                );
                if !held {
                    work.pending_library_stills.push(segment.key.clone());
                }
                // The private still is a separate obligation. When audio or
                // video shares its coordinate, health reports that public
                // recording's own state and ordinary repair can proceed.
                if segment.data_state.0.contains_key("image")
                    && solstone_core_segment::photo_observation::library_photo_is_private(&dir)
                {
                    let band = if day < solstone_core_time::day_key(today).as_str() {
                        WorkBand::Import
                    } else {
                        p.band
                    };
                    let reason = if policy.backfill_paused && band >= WorkBand::Import {
                        "backfill_paused"
                    } else {
                        "photo"
                    };
                    report.band(band).count_owed_segment(reason);
                    if held {
                        report.band(band).permission_held += 1;
                    } else {
                        report.band(band).eligible += 1;
                    }
                    work.history.owed += 1;
                    unpublished_library_stills += 1;
                    recorded_seconds -= seconds;
                    continue;
                }
            }
        }
        if solstone_core_format::content::segment_items::thinking_waits_for_attachments(
            &segment.stream,
        ) {
            let dir = journal
                .join("chronicle")
                .join(day)
                .join(&segment.stream)
                .join(&segment.key);
            let pending =
                solstone_core_format::content::segment_items::pending_raw_attachments(&dir);
            let now_secs = now.as_second();
            let mut due_files = Vec::new();
            for item in &pending.needs_cleanup {
                if !solstone_core_sense::registry::email_attachment_held(journal, &item.path) {
                    due_files.push(item.file_name.clone());
                }
            }
            // Once a post's pictures can be read, all of them are read before it
            // is thought about again: once more, not once a picture. An engine
            // that turns pictures away reads none, so it holds nothing.
            let mut being_read = false;
            let some_read = segment.stream != "import.email"
                && solstone_core_format::content::segment_items::list(&dir)
                    .is_ok_and(|read| !read.is_empty());
            for item in pending.unread.iter().chain(&pending.waiting) {
                if solstone_core_sense::registry::email_attachment_held(journal, &item.path) {
                    continue;
                }
                let wake = solstone_core_sense::registry::attachment_wakes(
                    item,
                    || email_caps.has_thinking_engine(journal),
                    || email_caps.has_pdf_worker(),
                );
                let due = item.retry_after.is_none_or(|at| at <= now_secs);
                if due || wake {
                    due_files.push(item.file_name.clone());
                    being_read |= segment.stream != "import.email" && (wake || some_read);
                }
            }
            due_files.sort();
            due_files.dedup();
            if !due_files.is_empty() {
                work.pending_email_attachments.push((
                    segment.stream.clone(),
                    segment.key.clone(),
                    due_files,
                ));
            }
            if !pending.unread.is_empty() || being_read {
                let band = if day < solstone_core_time::day_key(today).as_str() {
                    WorkBand::Import
                } else {
                    p.band
                };
                let any_held = pending.unread.iter().any(|item| {
                    solstone_core_sense::registry::email_attachment_held(journal, &item.path)
                });
                let reason = if policy.backfill_paused && band >= WorkBand::Import {
                    "backfill_paused"
                } else {
                    "email_attachment"
                };
                report.band(band).count_owed_segment(reason);
                if any_held {
                    report.band(band).permission_held += 1;
                } else {
                    report.band(band).eligible += 1;
                }
                work.history.owed += 1;
                prerequisites_ready = false;
                segments_thought = false;
                continue;
            }
        }
        let readiness =
            solstone_core_system_health::segment_readiness(journal, day, segment, &progress.value)?;
        if readiness == SegmentReadiness::Ready {
            report.band(p.band).segments_complete += 1;
            work.completed_segments.insert(coordinate);
            continue;
        }
        prerequisites_ready = false;
        let thinking_held = if readiness == SegmentReadiness::Owed {
            held_thinking(
                journal,
                day,
                segment,
                &progress.value,
                &failures.value.repeated,
                &mut work.observed_talent_retries,
                checkpoint,
            )?
        } else {
            None
        };
        if permanently_held || thinking_held == Some(HeldThinking::SetAside) {
            work.history.set_aside += 1;
            work.history.segments_set_aside += u64::from(p.band == WorkBand::Completing);
        } else {
            work.history.owed += 1;
        }
        // Set-aside thinking is the one unfinished work a day may close over,
        // within the share daily execution also allows.
        if thinking_held == Some(HeldThinking::SetAside) {
            set_aside_seconds += seconds;
        } else if readiness == SegmentReadiness::Owed {
            segments_thought = false;
        }
        // Held thinking is retried one talent at a time, by its own cause.
        // Repairing the segment again would only repeat its failures.
        if thinking_held.is_some() {
            continue;
        }
        owed_segments.push((segment, p, readiness));
    }
    // Raw custody alone cannot create a day, and an undecided library still
    // is not a prerequisite for thinking about the day's published sources.
    if unpublished_library_stills > 0 && recorded_seconds == 0 {
        prerequisites_ready = false;
        segments_thought = false;
    }
    if set_aside_seconds * solstone_core_system_health::SET_ASIDE_CLOSE_SHARE > recorded_seconds {
        segments_thought = false;
    }
    work.history.archive_pending =
        solstone_core_import::audio_archive::archive_day_has_pending(journal, day)
            .map_err(|error| error.to_string())?;
    let closes_day = if work.history.archive_pending {
        // Coverage projects the whole day's sources. Pending archive parts
        // already prohibit daily work, so do not walk their unselected tiles
        // just to rediscover that prerequisite. Segment work still proceeds.
        held(report, day, None, WorkBand::Import, "segment_prerequisites");
        false
    } else {
        let closing = day_still_closing(journal, queue, SystemTime::now()).as_deref() == Some(day);
        let mut coverage = read_coverage(journal, day, sources.roots, sources.coverage_pass)?;
        let in_import = sources
            .imports
            .iter()
            .any(|import| import.days.contains(day));
        let explicit = intent
            .map(|_| WorkBand::Waiting)
            .or_else(|| imported_daily_band(day_holds_note_history, in_import, &coverage));
        let mut p = daily_priority(priority(day, None, today, explicit), &coverage);
        p.band = sources.ask.band(p.band);
        // Finish the previous generation under its execution claim before
        // offering another attempt. Diagnostic coverage reads never publish.
        if day < solstone_core_time::day_key(today).as_str()
            && prerequisites_ready
            && !closing
            && !sources.ask.holds
            && policy.permits(p.band)
        {
            let mut recovered = false;
            for unit in &coverage.units {
                recovered |= solstone_core_talent_runtime::daily_recovery::finish_interrupted(
                    journal, unit, checkpoint,
                );
            }
            checkpoint()?;
            if recovered {
                coverage = read_coverage(journal, day, sources.roots, sources.coverage_pass)?;
                p = daily_priority(priority(day, None, today, explicit), &coverage);
                p.band = sources.ask.band(p.band);
            }
        }
        if let Some(bad) = coverage
            .units
            .iter()
            .find(|u| u.state == CoverageState::Unreadable)
        {
            // A prior pass may have stopped after acceptance but before
            // clearing the hold. Do not let a different unit prevent that.
            let mut errors = vec![
                bad.reason_code
                    .clone()
                    .unwrap_or_else(|| "daily coverage is unreadable".into()),
            ];
            for covered in coverage
                .units
                .iter()
                .filter(|u| u.state != CoverageState::Unreadable)
            {
                let retry = Unit::Daily {
                    day: day.into(),
                    talent: covered.identity.name.clone(),
                    facet: covered.identity.facet.clone(),
                };
                checkpoint()?;
                let settle = || -> Result<(), String> {
                    if work_retry::read(journal, &retry.id()?)?.is_some_and(|r| r.held) {
                        observe_daily_retry(journal, &retry, sources.roots, checkpoint)?;
                    }
                    Ok(())
                };
                if let Err(error) = settle() {
                    checkpoint()?;
                    errors.push(error);
                }
            }
            return Err(errors.join(", "));
        }
        let mut permanently_held_daily = BTreeSet::new();
        work.candidates.extend(daily_retries(
            journal,
            day,
            &coverage,
            sources.roots,
            intent,
            sources.imports,
            policy,
            prerequisites_ready && !closing && !sources.ask.holds,
            sources.ask,
            &mut permanently_held_daily,
            &mut work.retry_left,
            report,
            checkpoint,
        )?);
        // A daily output waiting solely on set-aside recordings, or on more
        // set-aside thinking than the day closes over, is also set aside for
        // the range. Ordinary prerequisites remain work owed.
        let permanently_blocked =
            !segments_thought && work.history.owed == 0 && work.history.set_aside > 0;
        let left = left_by_run(journal, day, &coverage)?;
        for covered in &coverage.units {
            let unit = Unit::Daily {
                day: day.into(),
                talent: covered.identity.name.clone(),
                facet: covered.identity.facet.clone(),
            };
            let id = unit.id()?;
            let hold = report
                .holds
                .iter()
                .find(|hold| hold.retry_unit.as_ref() == Some(&id));
            if covered.state.is_owed() || hold.is_some() {
                // One with its own retry to come is work owed until that ends.
                if permanently_blocked
                    || permanently_held_daily.contains(&id)
                    || (hold.is_none() && left.contains(&covered.identity))
                {
                    work.history.set_aside += 1;
                    work.history.daily_units_set_aside += u64::from(p.band >= WorkBand::Completing);
                } else if p.band != WorkBand::Remake {
                    // Updating an older day's outputs (band 6) is still counted as
                    // left, but it runs after history and must not hold the range.
                    work.history.owed += 1;
                }
            }
        }
        let queued = day < solstone_core_time::day_key(today).as_str()
            && queue_daily(
                journal,
                day,
                &coverage,
                &left,
                segments_thought && !closing,
                prerequisites_ready,
                intent,
                sources.ask,
                p,
                policy,
                failures.value.daily_retry_at,
                &mut work,
                report,
            )?
            && work
                .candidates
                .last()
                .is_some_and(|candidate| queue.admits_command(candidate.request.cmd.as_wire()));
        // A band-6 daily runs only after all history, so a segment owed only
        // its publication must not wait for it: the range would stop there.
        queued && p.band != WorkBand::Remake
    };
    for (segment, p, readiness) in owed_segments {
        // The day's daily work publishes the segments only owed publication.
        if closes_day && readiness == SegmentReadiness::Unpublished {
            report.band(p.band).count_owed_segment("daily");
            continue;
        }
        let coordinate = Coordinate {
            day: day.into(),
            stream: segment.stream.clone(),
            segment: segment.key.clone(),
        };
        if segment.stream == "import.archive" && !sources.archive_coordinates.contains(&coordinate)
        {
            report.band(p.band).count_owed_segment("archive_frontier");
            continue;
        }
        if failures.value.segment_resting(
            Some(segment.stream.clone()),
            segment.key.clone(),
            now.as_millisecond(),
            intent.and_then(|intent| intent.asked_at_ms),
        ) {
            report.band(p.band).count_owed_segment("retry");
            continue;
        }
        if policy.permits(p.band) {
            // A repair moves an unsensed segment by handing Sense a recording,
            // or by publishing thinking that already covers its input. With
            // neither to do, it would only skip the segment again, every pass
            // (an owner's ask included), writing two run logs each time.
            if readiness == SegmentReadiness::Owed
                && segment.stream != solstone_core_segment::PHOTOS_SOURCE
                && !solstone_core_system_health::segment_fully_sensed(&segment.data_state)
                && !sense_has_work(journal, day, &segment.key, &segment.stream)
                && !solstone_core_system_health::segment_publication_behind(
                    journal,
                    day,
                    segment,
                    &progress.value,
                )?
            {
                report.band(p.band).count_owed_segment("raw_media_pending");
                continue;
            }
            report.band(p.band).count_owed_segment("queued");
            report.band(p.band).eligible += 1;
            work.candidates
                .push(task(day, Some((&segment.key, &segment.stream)), p, intent));
        } else {
            let reason = policy.hold_reason(p.band);
            report.band(p.band).count_owed_segment(reason);
            report.band(p.band).permission_held += 1;
            held(
                report,
                day,
                Some((&segment.key, &segment.stream)),
                p.band,
                reason,
            );
        }
    }
    Ok(work)
}

/// Whether the segment repair's Sense batch would find a recording to process
/// here: the same scan, with the same coordinates, that the repair runs. A scan
/// that cannot be read leaves the decision to the repair, as before.
fn sense_has_work(journal: &Path, day: &str, segment: &str, stream: &str) -> bool {
    solstone_core_sense::batch::scan_unprocessed(
        journal,
        &journal.join("chronicle").join(day),
        Some(segment),
        Some(stream),
        None,
    )
    .map_or(true, |work| !work.is_empty())
}

/// Account for a closed day's daily units and queue its daily work when its
/// segments are thought. Returns whether that work was queued.
#[allow(clippy::too_many_arguments)]
fn queue_daily(
    journal: &Path,
    day: &str,
    coverage: &daily_coverage::DailyCoverage,
    left: &BTreeSet<solstone_core_journal_io::DailyUnitIdentity>,
    segments_thought: bool,
    prerequisites_ready: bool,
    intent: Option<&OwnerIntent>,
    ask: crate::owner_asks::DayAsk,
    p: WorkPriority,
    policy: WorkPolicy,
    outage_retry_at: Option<i64>,
    work: &mut DayWork,
    report: &mut WorkInventory,
) -> Result<bool, String> {
    let owed = coverage
        .units
        .iter()
        .filter(|unit| unit.state.is_owed())
        .count() as u64;
    report.band(p.band).daily_units_complete += coverage
        .units
        .iter()
        .filter(|unit| unit.state.is_current())
        .count() as u64;
    if coverage
        .units
        .iter()
        .any(|unit| unit.state == CoverageState::HistoricalUnverified)
    {
        report
            .unreadable
            .push(format!("{day}: unsupported daily evidence contract"));
    }
    report.band(p.band).daily_units_owed += owed;
    // A held step on the day also keeps it from counting as fulfilled; the
    // pass checks that once every step on the day is listed.
    work.daily_current = coverage.state.is_current() && prerequisites_ready;
    if coverage.state == CoverageState::Unreadable {
        return Err("daily coverage is unreadable".into());
    }
    if owed == 0 {
        return Ok(false);
    }
    // Only units the run can take on are work: one it would leave as it is
    // stays owed, and waits for new evidence or the owner's retry.
    let owed = owed - left.len() as u64;
    if owed == 0 {
        // A unit the owner can retry already shows as its own held step.
        let shown = |identity: &solstone_core_journal_io::DailyUnitIdentity| {
            let unit = Unit::Daily {
                day: day.into(),
                talent: identity.name.clone(),
                facet: identity.facet.clone(),
            };
            unit.id().is_ok_and(|id| {
                report
                    .holds
                    .iter()
                    .any(|hold| hold.retry_unit.as_ref() == Some(&id))
            })
        };
        if !left.iter().all(shown) {
            held(report, day, None, p.band, "awaits_owner");
        }
        return Ok(false);
    }
    if ask.holds {
        // The owner's asked activities run first; the day's daily work reads them.
        report.band(p.band).prerequisite_held += owed;
        held(report, day, None, p.band, "owner_ask_activities");
    } else if !segments_thought {
        report.band(p.band).prerequisite_held += owed;
        held(report, day, None, p.band, "segment_prerequisites");
    } else if !policy.permits(p.band) {
        report.band(p.band).permission_held += owed;
        held(report, day, None, p.band, policy.hold_reason(p.band));
    } else {
        use solstone_core_system::catchup::{DrainStatus, drain_status_since_ask};
        let status = drain_status_since_ask(
            journal,
            day,
            SystemTime::now(),
            // A request to process the day waives only the wait earned before it,
            // as an ask to think it again does. Owed units it cannot finish, such
            // as an owner conflict, stay with their own recovery, and the day
            // rests on its retry wait rather than running again at once. A day
            // that failed only because thinking was not answered waives it the
            // same way once its shorter rest is over: that wait grows for a day,
            // and an outage says nothing about the day's own work.
            ask.asked_at_ms
                .max(intent.and_then(|intent| intent.asked_at_ms))
                .max(outage_retry_at.filter(|at| jiff::Timestamp::now().as_millisecond() >= *at)),
        );
        if status != DrainStatus::Ready {
            if let DrainStatus::WaitUntilMs(at) = status {
                // An outage can waive a long backoff before its own
                // watermark. Re-evaluate the exemption when it matures.
                work.daily_retry_ms = Some(
                    outage_retry_at
                        .filter(|due| *due > jiff::Timestamp::now().as_millisecond())
                        .map_or(at, |due| at.min(due)),
                );
            }
            held(report, day, None, p.band, "retry_wait");
            return Ok(false);
        }
        report.band(p.band).eligible += owed;
        work.candidates.push(task(day, None, p, intent));
        return Ok(true);
    }
    Ok(false)
}

fn retain_best(
    candidates: &mut Vec<DiscoveredTask>,
    new: Vec<DiscoveredTask>,
    failed: &FailedDayRequests,
) {
    candidates.extend(new);
    candidates.sort_by_key(|candidate| {
        candidate
            .request
            .priority
            .expect("discovery priority")
            .sort_key()
    });
    candidates.dedup_by(|a, b| a.request.cmd == b.request.cmd);
    failed.truncate(candidates, RANKED);
}

/// Days at most this old hold the newest work (bands 1-3). The same line as
/// `solstone_core_system::priority::classify`, pinned by a test.
const NEWEST_DAYS: i64 = 7;

/// The days a pass inspects first: the newest week, and every day the owner
/// asked about or asked to retry. Their work runs ahead of imports, so no
/// imported work goes to the queue until they have all been inspected.
fn front_days<'a>(
    days: &BTreeMap<String, PathBuf>,
    pass_day: &str,
    asked: impl IntoIterator<Item = &'a String>,
) -> BTreeSet<String> {
    let newest = solstone_core_time::parse_day(pass_day)
        .and_then(|day| day.checked_sub(jiff::Span::new().days(NEWEST_DAYS)).ok())
        .map(solstone_core_time::day_key);
    let asked = asked.into_iter().collect::<BTreeSet<_>>();
    days.keys()
        .filter(|day| {
            newest
                .as_deref()
                .is_some_and(|newest| day.as_str() >= newest)
                || asked.contains(day)
        })
        .cloned()
        .collect()
}

/// The order a pass inspects days in: the front days (see [`front_days`]),
/// then the days an import still owes thinking, then the rest, each newest
/// first. An owner who just imported is waiting to see it begin, and on a
/// long history a walk of every day before reaching them takes many minutes.
fn inspection_order<'a>(
    days: &BTreeMap<String, PathBuf>,
    front: &BTreeSet<String>,
    owed_by_imports: impl IntoIterator<Item = &'a String>,
) -> VecDeque<String> {
    let owed = owed_by_imports.into_iter().collect::<BTreeSet<_>>();
    let mut ordered = days.keys().rev().collect::<Vec<_>>();
    // A stable sort keeps each group newest first.
    ordered.sort_by_key(|day| {
        if front.contains(*day) {
            0
        } else if owed.contains(day) {
            1
        } else {
            2
        }
    });
    ordered.into_iter().cloned().collect()
}

/// Whether a pass hands work to the queue as soon as it finds it rather than
/// when the pass ends. Work of the newest week and the owner's (bands 1-3) is
/// handed over as found. Imported work (band 4) is handed over once every
/// front day has been inspected, so it reaches the queue after the work the
/// pass knew of at its start that runs ahead of it. Work made only at the
/// pass end (an ask's week page runs) and day requests arriving mid-pass can
/// find imported jobs already running; the queue never stops a running job.
fn handed_over_early(priority: Option<WorkPriority>, front_inspected: bool) -> bool {
    priority.is_some_and(|priority| {
        priority.band <= WorkBand::Recent || (priority.band == WorkBand::Import && front_inspected)
    })
}

#[cfg(test)]
thread_local! {
    /// How many times this thread checked whether a candidate is still owed.
    static STILL_OWED_CHECKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The days this thread's passes inspected, in order.
    static INSPECTED_DAYS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A candidate's readiness depends on its own coordinate, never its siblings.
struct ExactSegmentSource<'a> {
    stream: &'a str,
    key: &'a str,
}

impl solstone_core_system_health::SegmentSource for ExactSegmentSource<'_> {
    fn segments(
        &self,
        journal: &Path,
        day: &str,
    ) -> Result<Vec<solstone_core_journal_io::Segment>, solstone_core_system_health::HealthError>
    {
        solstone_core_journal_io::Segment::resolve_exact(journal, day, self.stream, self.key)
            .map(|segment| segment.into_iter().collect())
            .map_err(|error| solstone_core_system_health::HealthError::Source(error.to_string()))
    }
}

/// Have the queue check discovered work as still owed just before it starts,
/// with the same reading a pass uses. Unreadable work does not start; the next
/// pass reports it. The check holds discovery's checkpoint only weakly: it may
/// own a restore's in-use guard, which must end when discovery does, and the
/// queue outlives discovery.
fn install_preflight(
    journal: &Path,
    queue: &TaskQueue,
    stopped: &Arc<AtomicBool>,
    checkpoint: &Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    roots: Option<DiscoveryTalentRoots>,
) {
    queue.install_discovered_preflight(discovered_preflight(journal, stopped, checkpoint, roots));
}

fn discovered_preflight(
    journal: &Path,
    stopped: &Arc<AtomicBool>,
    checkpoint: &Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    roots: Option<DiscoveryTalentRoots>,
) -> solstone_core_system::queue::DiscoveredPreflight {
    let journal = journal.to_path_buf();
    let stopped = Arc::clone(stopped);
    let checkpoint = Arc::downgrade(checkpoint);
    Arc::new(move |task| {
        let checkpoint = || match checkpoint.upgrade() {
            Some(checkpoint) if !stopped.load(Ordering::Acquire) => checkpoint(),
            _ => Err("work discovery stopped".to_owned()),
        };
        if checkpoint().is_err() {
            return false;
        }
        match still_owed(&journal, task, roots.as_ref(), &checkpoint) {
            Ok(owed) => owed,
            // Each pass reports unreadable days in its inventory; one line per
            // pick would repeat that for every entry of the day.
            Err(error) => {
                log::debug!("work discovery: not started: {error}");
                false
            }
        }
    })
}

fn still_owed(
    journal: &Path,
    candidate: &DiscoveredTask,
    roots: Option<&DiscoveryTalentRoots>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, String> {
    #[cfg(test)]
    STILL_OWED_CHECKS.with(|checks| checks.set(checks.get() + 1));
    let day = candidate.request.day.as_deref().ok_or("work has no day")?;
    let argv = candidate.request.cmd.as_wire();
    let argument = |flag: &str| {
        argv.windows(2)
            .find(|pair| pair[0] == flag)
            .map(|pair| pair[1].as_str())
    };
    if let Some(id) = argument("--work-intent") {
        let intents = work_intent::read(journal)?;
        let Some(intent) = intents
            .get(day)
            .filter(|i| i.id == id && i.from_scratch && !i.owner_stopped)
        else {
            return Ok(false);
        };
        return Ok(intent.state == IntentState::Queued
            || (roots.is_some_and(|r| r.rebuild_recovery)
                && work_intent::can_resume(journal, day, intent)?));
    }
    if let Some(id) = &candidate.day_request {
        let intents = work_intent::read(journal)?;
        let current = intents.get(day);
        // A separate unit grant survives the retirement of a day request.
        // The unit's own preflight below verifies that grant is still unspent.
        let separate_grant = argument("--retry-cause")
            .is_some_and(|cause| cause.strip_prefix("owner:") != Some(id.as_ref()));
        if current.is_some_and(|intent| intent.owner_stopped || intent.from_scratch)
            || (!separate_grant && current.is_none_or(|intent| intent.id != **id))
        {
            return Ok(false);
        }
    }
    if let Some(id) = argument("--retry-unit") {
        let Some(record) = work_retry::read(journal, id)? else {
            return Ok(false);
        };
        if let Some(expected_count) =
            argument("--retry-cause").and_then(work_retry::parse_transient_retry_cause)
        {
            if !crate::retry::is_transient_retry_unit(&record.unit) {
                return Ok(false);
            }
            let intents = work_intent::read(journal)?;
            if intents
                .get(day)
                .is_some_and(|intent| intent.owner_stopped || intent.from_scratch)
            {
                return Ok(false);
            }
            if record.pending_retry_due(jiff::Timestamp::now().as_millisecond())
                != Some(expected_count)
            {
                return Ok(false);
            }
            return match crate::retry::inspect_transient_segment(journal, &record.unit) {
                crate::retry::TransientSegmentState::Live => {
                    let _ = work_retry::input::current(journal, &record.unit)?;
                    Ok(true)
                }
                crate::retry::TransientSegmentState::Stale => Ok(false),
                crate::retry::TransientSegmentState::Unreadable(error) => Err(error),
            };
        }
        let (input, reason) = match &record.unit {
            Unit::Raw { output, .. } => {
                if record.camera_resting(jiff::Timestamp::now().as_millisecond()) {
                    return Ok(false);
                }
                let output = record.unit.segment_directory(journal)?.join(output);
                let Some(evidence) = work_retry::raw::inspect_output(journal, &output)? else {
                    return Ok(false);
                };
                (evidence.input, evidence.reason)
            }
            Unit::Daily { .. } => {
                if solstone_core_import::audio_archive::archive_day_has_pending(journal, day)
                    .map_err(|error| error.to_string())?
                    || !solstone_core_system_health::day_segments_ready(journal, day)?
                {
                    return Ok(false);
                }
                let Some(input) = observe_daily_retry(journal, &record.unit, roots, checkpoint)?
                else {
                    return Ok(false);
                };
                (input, record.reason.clone())
            }
            Unit::Segment { .. } => (
                work_retry::input::current(journal, &record.unit)?,
                record.reason.clone(),
            ),
            Unit::Activity { .. } => {
                let Some(input) = crate::activity_held_input(journal, &record.unit)? else {
                    return Ok(false);
                };
                (input, record.reason.clone())
            }
        };
        return Ok(record
            .permission(&input, work_retry::DECLARED_FIXES)
            .is_some_and(|a| {
                Some(a.cause.as_str()) == argument("--retry-cause") && a.reason == reason
            }));
    }
    if let Some(activity) = argument("--activity") {
        return crate::activity_retry_due(
            journal,
            &crate::ActivityRetry {
                day: day.into(),
                facet: argument("--facet").ok_or("activity has no facet")?.into(),
                activity: activity.into(),
            },
            jiff::Timestamp::now().as_millisecond(),
        );
    }
    if let Some(id) = argument("--experience") {
        return crate::owner_asks::experience_still_owed(
            journal,
            &solstone_core_system::owner_ask::AskedExperience {
                anchor_day: day.into(),
                facet: argument("--facet").ok_or("experience has no facet")?.into(),
                experience_id: id.into(),
            },
        );
    }
    if argv.iter().any(|arg| arg == "--weekly") {
        // Older queued commands lack an exact target. Leave the ask in
        // place for discovery to reissue it with the saved page's dates.
        let Some(start) = argument("--repair-week") else {
            return Ok(false);
        };
        return crate::owner_asks::week_still_owed(journal, day, start);
    }
    if let Some(segment) = argument("--segment") {
        let stream = argument("--stream").ok_or("work has no stream")?;
        let (_, _, segments) = solstone_core_system_health::scan_day(
            &ExactSegmentSource {
                stream,
                key: segment,
            },
            journal,
            day,
            jiff::Timestamp::now(),
        )
        .map_err(|error| error.to_string())?;
        let Some(segment) = segments
            .iter()
            .find(|entry| entry.key == segment && entry.stream == stream)
        else {
            return Ok(false);
        };
        let progress = solstone_core_system_health::read_segment_progress(
            &solstone_core_system_health::FilesystemHealthLogSource::new(journal),
            day,
        )
        .map_err(|error| error.to_string())?;
        if progress.malformed_line_count != 0 {
            return Err("segment progress contains unreadable records".into());
        }
        return solstone_core_system_health::segment_work_ready(
            journal,
            day,
            segment,
            &progress.value,
        )
        .map(|ready| !ready);
    }
    if argv.iter().any(|arg| arg == "--activity-media") {
        let intents = work_intent::read(journal)?;
        if intents
            .get(day)
            .is_some_and(|intent| intent.owner_stopped || intent.from_scratch)
        {
            return Ok(false);
        }
        let prompt_sha = resolve_activity_media_prompt_sha(roots)?;
        let now = jiff::Timestamp::now();
        let today = daily_coverage::local_day(journal, now);
        return Ok(
            solstone_core_talent_runtime::activity_media::day_needs_media_backfill(
                journal,
                day,
                &prompt_sha,
                &today,
                now.as_millisecond(),
            ),
        );
    }
    if !argv.iter().any(|arg| arg == "--daily-only") {
        return Err("unknown discovered work command".into());
    }
    if solstone_core_import::audio_archive::archive_day_has_pending(journal, day)
        .map_err(|error| error.to_string())?
    {
        return Ok(false);
    }
    let coverage = read_coverage(journal, day, roots, None)?;
    Ok(coverage.state.is_owed()
        && runnable_owed(journal, day, &coverage)?
        && solstone_core_system_health::day_unpublished_segments(journal, day)?.is_some())
}

/// Where a segment's unfinished thinking stands when every talent it still
/// waits on is held after failing again and again on the same input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeldThinking {
    /// Nothing will retry it until its input changes, the owner asks, or a
    /// release fixes the reason.
    SetAside,
    /// One of its holds has a cause to retry, which talent retries run.
    Retrying,
}

/// Hold each talent this segment still waits on that keeps failing on its
/// current input, then say whether all of its waiting thinking is held.
/// `None` is ordinary work: something it waits on is not held, its input is
/// newer than its last Sense read, or the evidence cannot be read.
#[allow(
    clippy::too_many_arguments,
    reason = "Segment thinking-hold observation needs day, segment, health folds, and checkpoint explicitly."
)]
fn held_thinking(
    journal: &Path,
    day: &str,
    segment: &solstone_core_system_health::DaySegment,
    progress: &BTreeMap<
        solstone_core_system_health::SegmentIdentity,
        solstone_core_system_health::SegmentProgress,
    >,
    repeated: &BTreeMap<
        solstone_core_system_health::TerminalUnit,
        solstone_core_system_health::RepeatedFailure,
    >,
    observed_talent_retries: &mut Vec<String>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Option<HeldThinking>, String> {
    if !solstone_core_system_health::segment_fully_sensed(&segment.data_state) {
        return Ok(None);
    }
    let thought = solstone_core_system_health::lookup_segment_progress(
        progress,
        &segment.stream,
        &segment.key,
    );
    let pending = solstone_core_system_health::segment_pending_talents(thought);
    if pending.is_empty()
        || pending.iter().any(|name| {
            name == "facet_routing"
                || solstone_core_system_health::SEGMENT_FLOOR_TALENTS.contains(&name.as_str())
        })
    {
        return Ok(None);
    }
    let direct = matches!(
        segment.stream_layout,
        solstone_core_journal_io::SegmentLayout::Direct
    );
    // Only a segment with a failure pattern or a hold reads its files: an
    // ordinary backlog costs one lookup per waiting talent.
    let mut held_talents = Vec::new();
    for name in &pending {
        let unit = Unit::Segment {
            day: day.into(),
            stream: segment.stream.clone(),
            segment: segment.key.clone(),
            talent: name.clone(),
            direct,
        };
        let id = unit.id()?;
        let failing = repeated.get(&solstone_core_system_health::TerminalUnit {
            day: day.into(),
            mode: "segment".into(),
            name: name.clone(),
            facet: None,
            stream: Some(segment.stream.clone()),
            segment: Some(segment.key.clone()),
            activity: None,
        });
        let is_held = work_retry::read(journal, &id)?.is_some_and(|record| record.held);
        if failing.is_none() && !is_held {
            return Ok(None);
        }
        held_talents.push((unit, id, failing, is_held));
    }
    let directory = if direct {
        journal.join("chronicle").join(day).join(&segment.key)
    } else {
        journal
            .join("chronicle")
            .join(day)
            .join(&segment.stream)
            .join(&segment.key)
    };
    let newest = solstone_core_system_health::newest_segment_input_ms(&directory)
        .map_err(|error| error.to_string())?;
    let read_current = thought
        .and_then(|progress| progress.sense_input_ms)
        .is_some_and(|read| newest.is_none_or(|newest| newest < read));
    // Input newer than the last Sense read is ordinary work: Sense reads it first.
    if !pending.contains("sense") && !read_current {
        return Ok(None);
    }
    let mut held = HeldThinking::SetAside;
    for (unit, id, failing, is_held) in held_talents {
        let Ok(input) = work_retry::input::current(journal, &unit) else {
            return Ok(None);
        };
        // Failures on input older than what the segment holds now say
        // nothing about it.
        if let Some(failure) =
            failing.filter(|failure| newest.is_none_or(|newest| failure.qualifying_since > newest))
            && !is_held
        {
            work_retry::observe_held_checked(
                journal,
                &unit,
                &failure.reason_code,
                &input,
                checkpoint,
            )?;
        }
        match work_retry::read(journal, &id)?.filter(|record| record.held) {
            None => return Ok(None),
            Some(record) => {
                observed_talent_retries.push(id.clone());
                if record
                    .permission(&input, work_retry::DECLARED_FIXES)
                    .is_some()
                {
                    held = HeldThinking::Retrying;
                }
            }
        }
    }
    Ok(Some(held))
}

/// The import and history work (bands 4-6) one pass found.
#[derive(Clone, Copy)]
struct HistoryWork {
    /// Some of it is still to do.
    left: bool,
    /// How much work on days before today the pass counted as done (bands
    /// 2-6). It is wider than the walk: a day of the past week that holds
    /// only what a synced source brought is filled in ahead of the walk, and
    /// history is read after it as well.
    finished: u64,
}

/// Says, pass by pass, when a walk through older days has ended: the moment
/// to read what all of history earns, once, and not after each of its days.
///
/// It is kept in memory only. A walk ends on the first pass that finds none
/// of its work left after a pass that found some, or after more of it was
/// finished between two passes, or after a start: a walk the journal stopped
/// in the middle of is noticed then. A resting journal is asked nothing.
struct HistoryWalk {
    open: bool,
    finished: Option<u64>,
}

impl Default for HistoryWalk {
    fn default() -> Self {
        Self {
            open: true,
            finished: None,
        }
    }
}

impl HistoryWalk {
    fn ended(&mut self, history: Option<HistoryWork>) -> bool {
        let Some(history) = history else {
            return false;
        };
        if history.left {
            self.open = true;
            return false;
        }
        let ended = self.open || self.finished != Some(history.finished);
        self.open = false;
        self.finished = Some(history.finished);
        ended
    }

    /// After a pass: read all of history if its walk just ended. History that
    /// has not changed is not read again, and what could not be written is
    /// said once. No model is asked, and a failure holds nothing else back.
    /// The pass has published and handed over its work by now, so this holds
    /// no lock and no part of the queue.
    ///
    /// A read that was stopped, or that failed, is still owed: the next pass
    /// to find none of the walk left makes it again. One that could not write
    /// everything has stamped that, and is not made again until its inputs
    /// change.
    fn after_pass(&mut self, journal: &Path, backlog: &Backlog, stopped: &dyn Fn() -> bool) {
        if !self.ended(backlog.history) {
            return;
        }
        // Owed until it returns, so a panic part way leaves it owed too.
        self.open = true;
        let read = crate::segment::consolidate_historical_backfill_span_until(
            journal,
            jiff::Timestamp::now().as_millisecond(),
            stopped,
        );
        if let Err(error) = &read {
            log::warn!("history consolidation: {error}");
        }
        self.open = read.is_err() || stopped();
    }
}

/// Whether a pass found no import or history work to hand over: the walk
/// through older days has nothing left to do.
fn no_history_left(candidates: &[DiscoveredTask]) -> bool {
    !candidates.iter().any(|task| {
        task.request
            .priority
            .is_some_and(|priority| priority.band.is_background())
    })
}

/// All historical days after the newest day still owed its recordings or its
/// first daily outputs are caught up. Today and
/// yesterday are outside this range; unreadable days and permanent holds are
/// counted separately. This folds only evidence already read by the pass.
fn history_progress(
    report: &WorkInventory,
    days: &BTreeMap<String, (HistoryDay, bool)>,
    today: jiff::civil::Date,
    previous: Option<&HistorySample>,
) -> HistoryProgress {
    let through = today
        .checked_sub(jiff::Span::new().days(2))
        .expect("two days before today is a real date");
    let through_day = solstone_core_time::day_key(through);
    let historical = days
        .iter()
        .filter(|(day, _)| *day <= &through_day)
        .collect::<Vec<_>>();
    let is_owed = |(work, unreadable): &(HistoryDay, bool)| {
        !unreadable && (work.owed > 0 || work.archive_pending)
    };
    let newest_owed = historical
        .iter()
        .rev()
        .find(|(_, state)| is_owed(state))
        .map(|(day, _)| day.as_str());
    let caught_up_since = match newest_owed {
        Some(day) if day == through_day => None,
        Some(day) => solstone_core_time::parse_day(day)
            .and_then(|day| day.tomorrow().ok())
            .map(solstone_core_time::day_key),
        None => historical.first().map(|(day, _)| (*day).clone()),
    };
    let readable = days
        .values()
        .filter(|(_, unreadable)| !unreadable)
        .map(|(work, _)| work)
        .collect::<Vec<_>>();
    let segments_set_aside = readable.iter().map(|work| work.segments_set_aside).sum();
    let daily_units_set_aside = readable.iter().map(|work| work.daily_units_set_aside).sum();
    let segments_owed = readable
        .iter()
        .map(|work| work.segments_owed)
        .sum::<u64>()
        .saturating_sub(segments_set_aside);
    let daily_units_owed = readable
        .iter()
        .map(|work| work.daily_units_owed)
        .sum::<u64>()
        .saturating_sub(daily_units_set_aside);
    let mut unreadable = report.unreadable.clone();
    unreadable.sort();
    unreadable.dedup();
    let sample = (report.days_inspected == report.days_total
        && !days.values().any(|(work, _)| work.archive_pending))
    .then(|| HistorySample {
        local_day: solstone_core_time::day_key(today),
        journal_version: env!("CARGO_PKG_VERSION").into(),
        as_of_ms: report.as_of_ms,
        owed: segments_owed + daily_units_owed,
        set_aside: segments_set_aside + daily_units_set_aside,
        unreadable,
    });
    let net_per_hour = sample
        .as_ref()
        .zip(previous)
        .and_then(|(current, previous)| current.net_per_hour(previous));
    HistoryProgress {
        caught_up_since,
        through_day,
        segments_owed,
        daily_units_owed,
        set_aside_units: historical.iter().map(|(_, (work, _))| work.set_aside).sum(),
        unreadable_days: historical
            .iter()
            .filter(|(_, (_, unreadable))| *unreadable)
            .count(),
        owed_days: Some(
            days.iter()
                .filter(|(_, state)| is_owed(state))
                .map(|(day, _)| day.clone())
                .collect(),
        ),
        sample,
        net_per_hour,
    }
}

/// Fold the per-day snapshots into the published totals. Built only when it
/// is about to be published: the holds grow with the journal.
fn aggregate(
    report: &mut WorkInventory,
    day_reports: &BTreeMap<String, WorkInventory>,
    carried: &[WorkHold],
    import_errors: &[String],
    days: &BTreeMap<String, PathBuf>,
    days_inspected: usize,
) {
    report.bands = std::array::from_fn(|_| Default::default());
    report.holds.clear();
    report.unreadable = import_errors.to_vec();
    for day_report in day_reports.values() {
        for (total, day) in report.bands.iter_mut().zip(&day_report.bands) {
            total.add(day);
        }
        report.holds.extend(day_report.holds.iter().cloned());
        report
            .unreadable
            .extend(day_report.unreadable.iter().cloned());
    }
    report
        .holds
        .extend(unreached_holds(carried, day_reports, days));
    report.days_inspected = days_inspected;
    report.days_total = days.len();
    report.oldest_day = days.keys().next().cloned();
    report.newest_day = days.keys().next_back().cloned();
    report.as_of_ms = jiff::Timestamp::now().as_millisecond();
}

/// The last published set-aside units that are still set aside, so a pass
/// shows them until it reaches their day instead of dropping them when it
/// starts. Holds that policy or an owner's request decide are never carried:
/// this pass works those out afresh.
fn carried_holds(last: Vec<WorkHold>, held: &[work_retry::Record]) -> Vec<WorkHold> {
    let held = held
        .iter()
        .filter(|record| record.held)
        .filter_map(|record| record.unit.id().ok())
        .collect::<BTreeSet<_>>();
    last.into_iter()
        .filter(|hold| hold.retry_unit.as_ref().is_some_and(|id| held.contains(id)))
        .collect()
}

/// Carried holds for days this pass hasn't inspected yet and still owns.
fn unreached_holds<'a>(
    carried: &'a [WorkHold],
    day_reports: &'a BTreeMap<String, WorkInventory>,
    days: &'a BTreeMap<String, PathBuf>,
) -> impl Iterator<Item = WorkHold> + 'a {
    carried
        .iter()
        .filter(|hold| days.contains_key(&hold.day) && !day_reports.contains_key(&hold.day))
        .cloned()
}

#[cfg(test)]
fn reconcile(journal: &Path, queue: &TaskQueue, stopped: &AtomicBool) -> Result<(), String> {
    reconcile_pass(journal, queue, stopped, false).map(|_| ())
}

/// An automatic pass says when the next one is due, so its snapshot stays
/// current while discovery rests rather than being rewritten to look fresh.
fn reconcile_pass(
    journal: &Path,
    queue: &TaskQueue,
    stopped: &AtomicBool,
    automatic: bool,
) -> Result<Backlog, String> {
    reconcile_pass_checked(journal, queue, stopped, automatic, &|| {
        if stopped.load(Ordering::Acquire) {
            Err("work discovery stopped".into())
        } else {
            Ok(())
        }
    })
}

fn reconcile_pass_checked(
    journal: &Path,
    queue: &TaskQueue,
    stopped: &AtomicBool,
    automatic: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Backlog, String> {
    reconcile_pass_with_roots(journal, queue, stopped, automatic, None, checkpoint)
}

fn reconcile_pass_with_roots(
    journal: &Path,
    queue: &TaskQueue,
    stopped: &AtomicBool,
    automatic: bool,
    roots: Option<&DiscoveryTalentRoots>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Backlog, String> {
    if let Some(roots) = roots {
        roots.revalidate()?;
    }
    let external_checkpoint = checkpoint;
    let checkpoint = &|| {
        if stopped.load(Ordering::Acquire) {
            Err("work discovery stopped".into())
        } else {
            external_checkpoint()
        }
    };
    checkpoint()?;
    let pass_started = Instant::now();
    // One small reporting snapshot, before this pass publishes its progress.
    // No day or segment is read again to obtain the rate baseline.
    let (last_history, last_current, last_holds) =
        match solstone_core_system::work_inventory::read(journal) {
            Ok(inventory) => (
                inventory
                    .as_ref()
                    .and_then(|inventory| inventory.history.clone()),
                inventory.as_ref().is_some_and(|inventory| {
                    inventory.current_at(jiff::Timestamp::now().as_millisecond())
                }),
                inventory
                    .map(|inventory| inventory.holds)
                    .unwrap_or_default(),
            ),
            Err(error) => {
                log::warn!("previous history progress unreadable: {error}");
                (None, false, Vec::new())
            }
        };
    let policy = WorkPolicy::read(journal)?;
    // A day holding only calendar notes or body records holds nothing the owner
    // did, so it owes no work.
    let mut days = solstone_core_journal_io::day_dirs(journal)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|(day, _)| !solstone_core_segment::day_holds_nothing_the_owner_did(journal, day))
        .collect::<BTreeMap<_, _>>();
    let imports = solstone_core_import::thinking::read(journal)?;
    let pending_archives =
        match solstone_core_import::audio_archive::update_pending_archive_tiles_checked(
            journal, 64, checkpoint,
        ) {
            Ok(batch) => {
                for tile in &batch.tiles {
                    days.entry(tile.day.clone())
                        .or_insert_with(|| journal.join("chronicle").join(&tile.day));
                }
                batch
            }
            Err(error) => {
                log::warn!("pending audio archive batch unreadable: {error}");
                solstone_core_import::audio_archive::PendingArchiveBatch {
                    errors: vec![("archive".to_string(), error.to_string())],
                    ..Default::default()
                }
            }
        };
    // Meetings already written follow what the owner has since said about a
    // name. No model is asked, and a failure here holds nothing else back.
    if let Err(error) = crate::name_answers::pass(journal, checkpoint) {
        log::warn!("name answers not applied: {error}");
    }
    // The owner's asks seed their activities before activity work is read,
    // so this pass's snapshot already holds them.
    let mut asks = crate::owner_asks::AskPass::seed(
        journal,
        &work_intent::read(journal)?,
        roots.map(|roots| (roots.talent.as_path(), roots.apps.as_path())),
        policy,
        jiff::Timestamp::now().as_millisecond(),
        checkpoint,
    )?;
    let crate::activity_work::ActivityWorkSnapshot {
        due: activities,
        unfinished: unfinished_activities,
        errors: activity_errors,
    } = crate::activity_work::snapshot_activity_work(
        journal,
        jiff::Timestamp::now().as_millisecond(),
    );
    asks.hold(journal, &unfinished_activities);
    let (held_activities, held_errors) = crate::discover_held_activities(journal);
    let (held_records, pending_transient_records, mut retry_errors) =
        work_retry::list_with_pending(journal);
    let held_records = settle_body_data_holds(journal, held_records, &mut retry_errors);
    let carried = carried_holds(last_holds, &held_records);
    let mut held_talent_by_day: BTreeMap<String, Vec<work_retry::Record>> = BTreeMap::new();
    for record in &held_records {
        if matches!(record.unit, Unit::Segment { .. } | Unit::Activity { .. })
            && !is_body_data_hold(&record.unit)
        {
            held_talent_by_day
                .entry(record.unit.day().to_owned())
                .or_default()
                .push(record.clone());
        }
    }
    let mut pending_transient_by_day: BTreeMap<String, Vec<work_retry::Record>> = BTreeMap::new();
    for record in &pending_transient_records {
        if crate::retry::is_transient_retry_unit(&record.unit) && !is_body_data_hold(&record.unit) {
            pending_transient_by_day
                .entry(record.unit.day().to_owned())
                .or_default()
                .push(record.clone());
        }
    }
    let now = jiff::Timestamp::now();
    let pass_day = daily_coverage::local_day(journal, now);
    let media_prompt_sha = match resolve_activity_media_prompt_sha(roots) {
        Ok(sha) => Some(sha),
        Err(error) => {
            log::warn!("activity media backfill skipped: {error}");
            None
        }
    };
    solstone_core_system::daily_coverage::activate_daily_inputs_checked(journal, now, checkpoint)?;
    let coverage_pass = match roots {
        Some(roots) => {
            daily_coverage::DailyCoveragePass::load_with_roots(journal, &roots.talent, &roots.apps)
                .ok()
        }
        None => daily_coverage::DailyCoveragePass::load(journal).ok(),
    };
    for unit in held_activities
        .iter()
        .chain(held_records.iter().map(|r| &r.unit))
        .chain(
            pending_transient_records
                .iter()
                .filter(|r| crate::retry::is_transient_retry_unit(&r.unit))
                .map(|r| &r.unit),
        )
    {
        days.entry(unit.day().into())
            .or_insert_with(|| journal.join("chronicle").join(unit.day()));
    }
    for activity in &activities {
        days.entry(activity.day.clone())
            .or_insert_with(|| journal.join("chronicle").join(&activity.day));
    }
    for day in asks.days() {
        days.entry(day.clone())
            .or_insert_with(|| journal.join("chronicle").join(day));
    }
    let mut report = WorkInventory {
        days_total: days.len(),
        oldest_day: days.keys().next().cloned(),
        newest_day: days.keys().next_back().cloned(),
        unreadable: imports.unreadable,
        ..WorkInventory::default()
    };
    report.unreadable.extend(activity_errors);
    report.unreadable.extend(asks.unreadable());
    report.unreadable.extend(asks.errors().iter().cloned());
    report.unreadable.extend(held_errors);
    report.unreadable.extend(retry_errors);
    for (id, error) in pending_archives.errors {
        report.unreadable.push(format!("{id}: {error}"));
    }
    let mut archive_coordinates = BTreeSet::new();
    for tile in &pending_archives.tiles {
        archive_coordinates.insert(Coordinate {
            day: tile.day.clone(),
            stream: tile.stream.clone(),
            segment: tile.segment_key.clone(),
        });
    }
    // Until this pass can say more, its progress carries the last finished
    // pass's history line: only while that line was still current, and not
    // when this pass could not have produced one.
    if last_current && report.unreadable.is_empty() {
        report.history = last_history.clone();
    }
    // Set-aside work found by the last pass stays listed until this one
    // reaches its day; the same rule applies to every progress publish.
    report
        .holds
        .extend(unreached_holds(&carried, &BTreeMap::new(), &days));
    report.publish_checked(journal, checkpoint)?;
    let mut last_publish = Instant::now();
    let mut candidates = Vec::new();
    let mut day_reports = BTreeMap::<String, WorkInventory>::new();
    let mut history_days = BTreeMap::new();
    let import_errors = report.unreadable.clone();
    let mut inspected = BTreeSet::new();
    let mut observed_intents = BTreeMap::new();
    let mut media_notices_left = RANKED;
    let mut fulfilled_segments = BTreeSet::new();
    let mut fulfilled_days = BTreeSet::new();
    let mut earliest_next_retry_by_day: BTreeMap<String, i64> = BTreeMap::new();
    // The early work last handed to the queue. It is handed again only when
    // it changes, and never withdraws the ranking the queue already holds.
    let mut early_considered: Option<BTreeSet<String>> = None;
    // Check owner requests before the history pass and between days. Source
    // reads run only here, never on the supervisor's event loop.
    // A hold the owner asked to retry, whose ask has not been spent, runs in
    // band 2 (`retry_band`) on any day.
    let owner_retry_days = held_records
        .iter()
        .filter(|record| {
            record
                .owner
                .as_ref()
                .is_some_and(|owner| !record.consumed.contains(&format!("owner:{owner}")))
        })
        .map(|record| record.unit.day().to_owned())
        .collect::<Vec<_>>();
    let front = front_days(&days, &pass_day, asks.days().chain(&owner_retry_days));
    let mut ordered = inspection_order(
        &days,
        &front,
        imports.imports.iter().flat_map(|import| {
            import
                .segments
                .iter()
                .map(|coordinate| &coordinate.day)
                .chain(&import.days)
        }),
    );
    let email_caps = EmailAttachmentCapabilities::default();
    loop {
        if stopped.load(Ordering::Acquire) || checkpoint().is_err() {
            return Ok(Backlog::default());
        }
        let intents = work_intent::read(journal)?;
        let failed = queue.failed_day_requests();
        let mut pending_intents = intents
            .iter()
            .rev()
            .filter(|(day, intent)| observed_intents.get(*day) != Some(&intent.id));
        // A partial offer can start a trial immediately. Look for untried
        // requests before offering a retry, even on the first pass.
        let owner_day = pending_intents
            .clone()
            .find(|(day, intent)| !failed.contains(day, &intent.id))
            .or_else(|| pending_intents.next())
            .map(|(day, _)| day.clone());
        let owner_wakeup = owner_day.is_some();
        let day = match owner_day.or_else(|| {
            while let Some(day) = ordered.pop_front() {
                if !inspected.contains(&day) {
                    return Some(day);
                }
            }
            None
        }) {
            Some(day) => day,
            None => break,
        };
        if let Some(intent) = intents.get(&day) {
            observed_intents.insert(day.clone(), intent.id.clone());
        }
        // An owner can replace an intent while its day is being inspected.
        // Replace that day's snapshot and queued contribution; never add it twice.
        candidates
            .retain(|candidate: &DiscoveredTask| candidate.request.day.as_deref() != Some(&day));
        fulfilled_segments.retain(|coordinate: &Coordinate| coordinate.day != day);
        fulfilled_days.remove(&day);
        earliest_next_retry_by_day.remove(&day);
        days.entry(day.clone())
            .or_insert_with(|| journal.join("chronicle").join(&day));
        let mut day_report = WorkInventory::default();
        let day_health = match solstone_core_system_health::read_day_health_folds(
            &solstone_core_system_health::FilesystemHealthLogSource::new(journal),
            &day,
        ) {
            Ok(folds) => {
                if let Err(error) = crate::activity_work::seed_activity_retries_from_states_checked(
                    journal,
                    &day,
                    folds.terminal_states,
                    jiff::Timestamp::now().as_millisecond(),
                    checkpoint,
                ) {
                    day_report.unreadable.push(format!("{day}: {error}"));
                }
                Ok((folds.progress, folds.failures))
            }
            Err(error) => {
                let message = error.to_string();
                day_report.unreadable.push(format!("{day}: {message}"));
                Err(message)
            }
        };
        let mut history_day = HistoryDay::default();
        let mut day_candidates = Vec::new();
        let mut observed_talent_retries = Vec::new();
        let mut retry_left = BTreeMap::new();
        match inspect_day_with_capabilities(
            journal,
            &day,
            queue,
            intents.get(&day),
            DaySources {
                imports: &imports.imports,
                archive_coordinates: &archive_coordinates,
                roots,
                coverage_pass: coverage_pass.as_ref(),
                day_health: Some(day_health),
                ask: asks.day(&day),
            },
            policy,
            &mut day_report,
            checkpoint,
            &email_caps,
        ) {
            Ok(mut work) => {
                // The pass already visits newest days first. Re-announce a
                // bounded number of the newest stills through the receipt's
                // ordinary event; the durable segment remains owed until proof.
                work.pending_library_stills
                    .sort_unstable_by(|a, b| b.cmp(a));
                for segment in work.pending_library_stills.iter().take(media_notices_left) {
                    checkpoint()?;
                    if solstone_core_ingest::notify_ingested_files(
                        journal,
                        "",
                        solstone_core_segment::PHOTOS_SOURCE,
                        &day,
                        solstone_core_segment::PHOTOS_SOURCE,
                        segment,
                        &[solstone_core_format::content::LIBRARY_PHOTO_RAW.to_owned()],
                    )
                    .is_err()
                    {
                        media_notices_left = 0;
                        break;
                    }
                    media_notices_left -= 1;
                }
                work.pending_email_attachments
                    .sort_unstable_by(|a, b| b.1.cmp(&a.1));
                for (stream, segment, files) in work
                    .pending_email_attachments
                    .iter()
                    .take(media_notices_left)
                {
                    checkpoint()?;
                    if solstone_core_ingest::notify_ingested_files(
                        journal,
                        "",
                        stream.strip_prefix("import.").unwrap_or(stream),
                        &day,
                        stream,
                        segment,
                        files,
                    )
                    .is_err()
                    {
                        media_notices_left = 0;
                        break;
                    }
                    media_notices_left -= 1;
                }
                if !work.pending_speech.is_empty() {
                    dispatch_waiting_speech(
                        journal,
                        work.pending_speech,
                        &mut media_notices_left,
                        &mut day_report.unreadable,
                        &CallosumSpeechWakeSink::for_journal(journal),
                        checkpoint,
                    )?;
                }
                history_day = work.history;
                observed_talent_retries = work.observed_talent_retries;
                for tile in pending_archives.tiles.iter().filter(|tile| tile.day == day) {
                    let coordinate = Coordinate {
                        day: tile.day.clone(),
                        stream: tile.stream.clone(),
                        segment: tile.segment_key.clone(),
                    };
                    if !work.completed_segments.contains(&coordinate) {
                        continue;
                    }
                    let directory = journal
                        .join("chronicle")
                        .join(&tile.day)
                        .join(&tile.stream)
                        .join(&tile.segment_key);
                    for part in &tile.parts {
                        // Text-row existence proves neither current thinking
                        // nor saved-output publication. Both are required by
                        // completed_segments before retiring durable backlog.
                        if solstone_core_sense::archive::transcription_state(
                            journal,
                            &directory.join(&part.stored_name),
                        ) == solstone_core_sense::archive::ArchiveTranscription::Complete
                            && let Err(error) =
                                solstone_core_import::audio_archive::finish_archive_part_checked(
                                    journal,
                                    &tile.import_id,
                                    &tile.day,
                                    &tile.segment_key,
                                    &part.stored_name,
                                    false,
                                    checkpoint,
                                )
                        {
                            day_report
                                .unreadable
                                .push(format!("{}: {error}", tile.import_id));
                        }
                    }
                }
                retry_left.append(&mut work.retry_left);
                fulfilled_segments.extend(work.completed_segments);
                if work.daily_current {
                    fulfilled_days.insert(day.clone());
                }
                if let Some(at) = work.daily_retry_ms {
                    earliest_next_retry_by_day.insert(day.clone(), at);
                }
                day_candidates.extend(work.candidates);
            }
            Err(error) => day_report.unreadable.push(format!("{day}: {error}")),
        }
        let mut permanent_activities = 0;
        // Records the work-retry listing could not read, from any day.
        let mut listed_errors = Vec::new();
        let ordinary_work = !intents
            .get(&day)
            .is_some_and(|intent| intent.from_scratch || intent.owner_stopped);
        if ordinary_work {
            let (fresh_held, fresh_pending) = if owner_wakeup {
                let (listed_held, listed_pending, errors) = work_retry::list_with_pending(journal);
                listed_errors.clone_from(&errors);
                day_report.unreadable.extend(errors);
                let held_day = listed_held
                    .into_iter()
                    .filter(|r| {
                        r.unit.day() == day
                            && matches!(r.unit, Unit::Segment { .. } | Unit::Activity { .. })
                            && !is_body_data_hold(&r.unit)
                    })
                    .collect::<Vec<_>>();
                let pending_day = listed_pending
                    .into_iter()
                    .filter(|r| {
                        r.unit.day() == day
                            && crate::retry::is_transient_retry_unit(&r.unit)
                            && !is_body_data_hold(&r.unit)
                    })
                    .collect::<Vec<_>>();
                (Some(held_day), Some(pending_day))
            } else {
                (None, None)
            };
            let prelisted_held = match &fresh_held {
                Some(records) => Some(records.as_slice()),
                None => Some(
                    held_talent_by_day
                        .get(&day)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                ),
            };
            match talent_retries(
                journal,
                &day,
                prelisted_held,
                &observed_talent_retries,
                intents.get(&day),
                &imports.imports,
                policy,
                asks.day(&day),
                &mut permanent_activities,
                &mut retry_left,
                &mut day_report,
                checkpoint,
            ) {
                Ok(work) => day_candidates.extend(work),
                Err(error) => day_report.unreadable.push(format!("{day}: {error}")),
            }
            let prelisted_pending = match &fresh_pending {
                Some(records) => records.as_slice(),
                None => pending_transient_by_day
                    .get(&day)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]),
            };
            match transient_talent_retries(
                journal,
                &day,
                prelisted_pending,
                intents.get(&day),
                &imports.imports,
                policy,
                &mut day_report,
                checkpoint,
            ) {
                Ok(transient) => {
                    day_candidates.extend(transient.candidates);
                    if !transient.active_segments.is_empty() {
                        for coord in &transient.active_segments {
                            fulfilled_segments.remove(coord);
                        }
                        fulfilled_days.remove(&day);
                    }
                    if let Some(due_ms) = transient.earliest_next_retry_ms {
                        earliest_next_retry_by_day
                            .entry(day.clone())
                            .and_modify(|at| *at = (*at).min(due_ms))
                            .or_insert(due_ms);
                    }
                }
                Err(error) => day_report.unreadable.push(format!("{day}: {error}")),
            }
        }
        // An ordinary ask has done what it can once the day is current and no
        // held step left on it has a retry: unreadable media whose input is
        // unchanged, an owner retry already spent, no declared fix. Such a
        // step waits for new input, not for the ask, as history counts it.
        // Anything the pass could not read on the day may still hold a retry.
        // A work-retry record the listing could not read is journal-wide, and
        // a step whose record can't be read has no retry to give.
        let held_steps = day_report
            .holds
            .iter()
            .filter_map(|hold| hold.retry_unit.as_ref())
            .collect::<Vec<_>>();
        let ask_done = fulfilled_days.contains(&day)
            && (held_steps.is_empty()
                || (day_report
                    .unreadable
                    .iter()
                    .all(|error| listed_errors.contains(error))
                    && held_steps
                        .iter()
                        .all(|id| retry_left.get(*id) == Some(&false))));
        if day_report
            .holds
            .iter()
            .any(|hold| hold.retry_unit.is_some())
        {
            fulfilled_days.remove(&day);
        }
        // An activity still to be finished may be waiting for its next try, and
        // one with nothing left to run may still be due to have it recorded.
        if ask_done
            && !activities.iter().any(|a| a.day == day)
            && !unfinished_activities.iter().any(|a| a.day == day)
            && let Some(intent) = intents.get(&day).filter(|intent| !intent.from_scratch)
        {
            work_intent::retire_current_checked(journal, &day, &intent.id, checkpoint)?;
        }
        for activity in activities.iter().filter(|a| ordinary_work && a.day == day) {
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
                .date();
            let natural = priority(
                &day,
                None,
                today,
                intents.get(&day).map(|_| WorkBand::Waiting),
            );
            // Spend is permitted on the band the ask gives the day, whatever
            // place a correction takes.
            let spend = asks.day(&day).band(natural.band);
            let p = asks.day(&day).priority(natural, &day);
            day_report.band(p.band).activities_owed += 1;
            if !policy.permits(spend) {
                day_report.band(p.band).permission_held += 1;
                held(
                    &mut day_report,
                    &day,
                    None,
                    p.band,
                    policy.hold_reason(spend),
                );
                continue;
            }
            day_report.band(p.band).eligible += 1;
            let identity = solstone_core_system::work_retry::Unit::Activity {
                day: day.clone(),
                facet: activity.facet.clone(),
                activity: activity.activity.clone(),
                talent: "activity".into(),
            };
            let reference = format!("supervisor-activity-{day}-{}", identity.id()?);
            let candidate = DiscoveredTask {
                day_request: waiting_day_request(intents.get(&day), p),
                request: BusTaskRequest {
                    cmd: TaskArgv::from_wire(canonical_journal_command([
                        "think",
                        "--day",
                        &day,
                        "--facet",
                        &activity.facet,
                        "--activity",
                        &activity.activity,
                    ]))
                    .expect("activity command"),
                    reference,
                    day: Some(day.clone()),
                    scheduler_name: None,
                    queue_if_active_cmd_differs: false,
                    priority: Some(p),
                    daily_catchup_provenance: None,
                },
            };
            day_candidates.push(candidate);
        }
        // Independent automatic activity media backfill discovery:
        // live/recent days (age <= 7) run in Bands 1-3; historical overlap days (age > 7)
        // with at least one non-media activity on `day` and at least one live ready still
        // across `[day - 1, day, day + 1]` run in Band 4 (`WorkBand::Import`), honoring
        // `policy.permits(band)` and `processing.backfill_paused`. Deliberately NOT counted
        // in `activities_owed` and never blocks `fulfilled_days` or day close.
        if ordinary_work
            && let Some(prompt_sha) = media_prompt_sha.as_deref()
            && solstone_core_talent_runtime::activity_media::day_needs_media_backfill(
                journal,
                &day,
                prompt_sha,
                &pass_day,
                jiff::Timestamp::now().as_millisecond(),
            )
        {
            let today_media = jiff::Timestamp::now()
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
                .date();
            let argv =
                canonical_journal_command(["think", "-v", "--activity-media", "--day", &day]);
            let p = solstone_core_system::priority::classify(&argv, today_media);
            if policy.permits(p.band) {
                let reference = format!("supervisor-media-{day}");
                let candidate = DiscoveredTask {
                    day_request: None,
                    request: BusTaskRequest {
                        cmd: TaskArgv::from_wire(argv).expect("activity media command"),
                        reference,
                        day: Some(day.clone()),
                        scheduler_name: None,
                        queue_if_active_cmd_differs: false,
                        priority: Some(p),
                        daily_catchup_provenance: None,
                    },
                };
                day_candidates.push(candidate);
            }
        }
        retain_best(&mut candidates, day_candidates, &failed);
        history_day.owed += day_report
            .bands
            .iter()
            .map(|band| band.activities_owed)
            .sum::<u64>();
        history_day.segments_owed = day_report.bands[4].segments_owed;
        history_day.daily_units_owed =
            day_report.bands[4].daily_units_owed + day_report.bands[5].daily_units_owed;
        // Only holds without renewed permission are permanent exceptions.
        history_day.owed = history_day.owed.saturating_sub(permanent_activities);
        history_day.set_aside += permanent_activities;
        history_days.insert(
            day.clone(),
            (history_day, !day_report.unreadable.is_empty()),
        );
        #[cfg(test)]
        INSPECTED_DAYS.with(|days| days.borrow_mut().push(day.clone()));
        inspected.insert(day.clone());
        day_reports.insert(day, day_report);
        if stopped.load(Ordering::Acquire) || checkpoint().is_err() {
            return Ok(Backlog::default());
        }
        // Progress, not a rewrite of the whole inventory after every day.
        if last_publish.elapsed() >= PROGRESS_INTERVAL {
            aggregate(
                &mut report,
                &day_reports,
                &carried,
                &import_errors,
                &days,
                inspected.len(),
            );
            report.publish_checked(journal, checkpoint)?;
            last_publish = Instant::now();
        }
        // The newest week's and the owner's work go to the queue as soon as
        // they are found, and imported work once all of that has been found,
        // beside the older work the queue already holds, which keeps running
        // while the pass walks history. The queue checks each as still
        // owed when it starts, so handing it over again changes nothing.
        let front_inspected = front.iter().all(|day| inspected.contains(day));
        let early = candidates
            .iter()
            .filter(|task| handed_over_early(task.request.priority, front_inspected))
            .cloned()
            .collect::<Vec<_>>();
        let considered = early
            .iter()
            .map(|task| task.request.reference.clone())
            .collect::<BTreeSet<_>>();
        if !early.is_empty() && (owner_wakeup || early_considered.as_ref() != Some(&considered)) {
            checkpoint()?;
            queue.add_discovered(early);
            early_considered = Some(considered);
        }
    }
    let seed_errors = asks.errors().len();
    let week_tasks = asks.finish(
        journal,
        roots.map(|roots| (roots.talent.as_path(), roots.apps.as_path())),
        solstone_core_time::parse_day(&pass_day).ok_or("day must be YYYYMMDD")?,
        policy,
        jiff::Timestamp::now().as_millisecond(),
        checkpoint,
    )?;
    retain_best(&mut candidates, week_tasks, &queue.failed_day_requests());
    aggregate(
        &mut report,
        &day_reports,
        &carried,
        &import_errors,
        &days,
        inspected.len(),
    );
    report
        .unreadable
        .extend(asks.errors()[seed_errors..].iter().cloned());
    report.owner_asks = asks.progress();
    for import in imports.imports {
        let segments = import
            .segments
            .intersection(&fulfilled_segments)
            .cloned()
            .collect::<BTreeSet<_>>();
        let days = import
            .days
            .intersection(&fulfilled_days)
            .cloned()
            .collect::<BTreeSet<_>>();
        if !segments.is_empty() || !days.is_empty() {
            solstone_core_import::thinking::fulfill_checked(
                journal, &import, segments, days, checkpoint,
            )?;
        }
    }
    report.unreadable.sort();
    report.unreadable.dedup();
    report.complete = report.unreadable.is_empty() && report.days_inspected == report.days_total;
    if stopped.load(Ordering::Acquire) {
        return Ok(Backlog::default());
    }
    checkpoint()?;
    let handed = candidates.len();
    // Only a pass that inspected every day can say none of it is left.
    let history = (report.days_inspected == report.days_total).then(|| HistoryWork {
        left: !no_history_left(&candidates),
        finished: report.bands[WorkBand::Waiting as usize - 1..]
            .iter()
            .map(|band| band.segments_complete + band.daily_units_complete)
            .sum(),
    });
    #[cfg(test)]
    let offered = candidates.clone();
    queue.replace_discovered(candidates);
    log::info!(
        "{}",
        solstone_core_cli_copy::display_for(
            solstone_core_cli_copy::ENGLISH,
            "journal.cli.think.log.work.discovery",
            [
                ("elapsed", &(pass_started.elapsed().as_millis())),
                ("inspected", &(report.days_inspected)),
                ("days", &(report.days_total)),
                ("handed", &(handed))
            ]
        )
    );
    let explicit_due_ms = day_reports
        .values()
        .filter_map(|day| day.next_pass_ms)
        .chain(asks.line_due_ms)
        .min();
    let earliest_next_retry_ms = earliest_next_retry_by_day.values().copied().min();
    report.as_of_ms = jiff::Timestamp::now().as_millisecond();
    let rest_start = Instant::now();
    let delay = next_rest(
        automatic,
        pass_started.elapsed(),
        report.as_of_ms,
        earliest_next_retry_ms,
        explicit_due_ms,
    );
    report.next_pass_ms =
        delay.map(|delay| report.as_of_ms.saturating_add(delay.as_millis() as i64));
    let ended = jiff::Timestamp::now();
    // A pass that crossed midnight keeps the last line until the next pass.
    if import_errors.is_empty() && daily_coverage::local_day(journal, ended) == pass_day {
        let today = solstone_core_time::parse_day(&pass_day).ok_or("day must be YYYYMMDD")?;
        report.history = Some(history_progress(
            &report,
            &history_days,
            today,
            last_history
                .as_ref()
                .and_then(|history| history.sample.as_ref()),
        ));
    }
    report.publish_checked(journal, checkpoint)?;
    Ok(Backlog {
        wake: delay.map(|delay| rest_start + delay),
        #[cfg(test)]
        explicit_due_ms,
        handed,
        history,
        #[cfg(test)]
        earliest_next_retry_ms,
        #[cfg(test)]
        offered,
        #[cfg(test)]
        published: Some(report),
    })
}

/// The idle flush still owed to each stream, keyed by stream.
#[derive(Default)]
pub struct FlushState {
    pub pending: BTreeMap<Option<String>, PendingFlush>,
}

/// The last segment a stream delivered, not yet flushed.
pub struct PendingFlush {
    pub last_segment_ts: Instant,
    pub day: String,
    pub segment: String,
}

pub const FLUSH_TIMEOUT: Duration = Duration::from_secs(3600);
pub const SETTLE_SCAN_INTERVAL: Duration = Duration::from_secs(30);
pub const DAY_CLOSE_GRACE: Duration = Duration::from_secs(10 * 60);
pub const DAY_CLOSE_LIMIT: Duration = Duration::from_secs(60 * 60);

pub fn flush_think_argv(day: &str, segment: &str, stream: Option<&str>) -> Vec<String> {
    let mut tail = vec![
        "think".to_owned(),
        "-v".to_owned(),
        "--day".to_owned(),
        day.to_owned(),
        "--segment".to_owned(),
        segment.to_owned(),
        "--flush".to_owned(),
    ];
    if let Some(stream) = stream {
        tail.extend(["--stream".to_owned(), stream.to_owned()]);
    }
    canonical_journal_command(tail)
}

pub fn settle_think_argv(stream: &str) -> Vec<String> {
    canonical_journal_command(["think", "-v", "--settle", "--stream", stream])
}

pub fn submit_think(
    queue: &TaskQueue,
    argv: Vec<String>,
    day: &str,
    reference: String,
) -> solstone_core_system::queue::SubmitOutcome {
    submit_task(queue, argv, reference, Some(day), None)
}

pub fn submit_task(
    queue: &TaskQueue,
    argv: Vec<String>,
    reference: String,
    day: Option<&str>,
    daily_catchup_provenance: Option<DailyCatchupProvenance>,
) -> solstone_core_system::queue::SubmitOutcome {
    let cmd = TaskArgv::from_wire(argv).expect("supervisor constructs a non-empty argv");
    queue.submit(solstone_core_system::queue::ExecutionRequest::Bus(
        BusTaskRequest {
            cmd,
            reference,
            day: day.map(str::to_owned),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: None,
            daily_catchup_provenance,
        },
    ))
}

pub fn check_segment_flush(
    journal: &Path,
    queue: &TaskQueue,
    flush: &mut FlushState,
    force_day: Option<&str>,
    now: Instant,
) {
    if flush.pending.is_empty()
        || !solstone_core_system::processing::processing_allowed(journal)
        || solstone_core_journal_config::no_thinking_engine_chosen(journal)
    {
        return;
    }
    flush.pending.retain(|stream, pending| {
        let due = force_day == Some(pending.day.as_str())
            || now.saturating_duration_since(pending.last_segment_ts) >= FLUSH_TIMEOUT;
        if due {
            let _ = submit_think(
                queue,
                flush_think_argv(&pending.day, &pending.segment, stream.as_deref()),
                &pending.day,
                format!("supervisor-flush-{}-{}", pending.day, pending.segment),
            );
        }
        !due
    });
}

pub fn check_activity_settle(
    journal: &Path,
    queue: &TaskQueue,
    last_scan: &mut Instant,
    tick: Instant,
    now_ms: i64,
    today: &str,
) {
    if tick.saturating_duration_since(*last_scan) < SETTLE_SCAN_INTERVAL
        || !solstone_core_system::processing::processing_allowed(journal)
        || solstone_core_journal_config::no_thinking_engine_chosen(journal)
    {
        return;
    }
    *last_scan = tick;
    for stream in crate::activity_settle_due(journal, now_ms) {
        let reference = format!("supervisor-settle-{stream}");
        if queue.contains_reference(&reference) {
            continue;
        }
        let _ = submit_think(queue, settle_think_argv(&stream), today, reference);
    }
}

/// Submit `think --activity-media --day <day>` for coalesced dirty-day markers whose
/// live debounce (2 minutes on today) or exponential retry backoff has elapsed.
///
/// Newly arrived late photos captured `> 7` days ago (`live_arrival == true`) receive
/// explicit `WorkBand::Recent` priority so they still reach their activity even while
/// bulk historical backfill (`WorkBand::Import`, Band 4) is paused.
pub fn check_activity_media(
    journal: &Path,
    queue: &TaskQueue,
    last_scan: &mut Instant,
    tick: Instant,
    now_ms: i64,
    today: &str,
) {
    use solstone_core_journal_config::work_priority::{WorkBand, WorkPriority};
    use solstone_core_segment::visual_still::{
        DEFAULT_MAX_MEDIA_DAY_ATTEMPTS, DEFAULT_MEDIA_LIVE_DEBOUNCE_MS, list_due_media_pending_days,
    };

    if tick.saturating_duration_since(*last_scan) < SETTLE_SCAN_INTERVAL
        || !solstone_core_system::processing::processing_allowed(journal)
        || solstone_core_journal_config::no_thinking_engine_chosen(journal)
    {
        return;
    }
    *last_scan = tick;
    let today_date = solstone_core_time::parse_day(today).unwrap_or_else(|| {
        jiff::Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
            .date()
    });
    let policy = solstone_core_system::work_policy::WorkPolicy::read(journal);
    let intents = match work_intent::read(journal) {
        Ok(intents) => intents,
        Err(error) => {
            log::warn!("activity media pending scan skipped: work intent unreadable: {error}");
            return;
        }
    };
    for pending in list_due_media_pending_days(
        journal,
        today,
        now_ms,
        DEFAULT_MEDIA_LIVE_DEBOUNCE_MS,
        DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
    ) {
        if intents
            .get(&pending.day)
            .is_some_and(|intent| intent.owner_stopped || intent.from_scratch)
        {
            continue;
        }
        let reference = format!("supervisor-media-{}", pending.day);
        if queue.contains_reference(&reference) {
            continue;
        }
        let argv =
            canonical_journal_command(["think", "-v", "--activity-media", "--day", &pending.day]);
        let mut prio = solstone_core_system::priority::classify(&argv, today_date);
        if pending.live_arrival && prio.band >= WorkBand::Import {
            prio = WorkPriority {
                band: WorkBand::Recent,
                source_time: prio.source_time,
            };
        }
        if let Ok(ref wp) = policy
            && !wp.permits(prio.band)
        {
            continue;
        }
        let _ = queue.submit(solstone_core_system::queue::ExecutionRequest::Bus(
            BusTaskRequest {
                cmd: TaskArgv::from_wire(argv).expect("activity media command"),
                reference,
                day: Some(pending.day),
                scheduler_name: None,
                queue_if_active_cmd_differs: false,
                priority: Some(prio),
                daily_catchup_provenance: None,
            },
        ));
    }
}

pub fn is_mcp_audit_segment(stream: Option<&str>) -> bool {
    stream == Some("mcp.agent")
}

pub fn day_still_closing(journal: &Path, queue: &TaskQueue, now: SystemTime) -> Option<String> {
    let local_day = |at: SystemTime| {
        jiff::Timestamp::try_from(at)
            .ok()
            .map(|at| solstone_core_system::daily_coverage::local_day(journal, at))
    };
    let day = local_day(now.checked_sub(DAY_CLOSE_LIMIT)?)?;
    if Some(&day) == local_day(now).as_ref() {
        return None;
    }
    let within_grace = now
        .checked_sub(DAY_CLOSE_GRACE)
        .is_some_and(|at| local_day(at).as_ref() == Some(&day));
    let flush = format!("supervisor-flush-{day}-");
    let observed = format!("supervisor-observed-{day}-");
    let activity = format!("\"day\":\"{day}\"");
    let busy = || {
        queue.any_reference(|reference| {
            reference.starts_with(&flush)
                || reference.starts_with(&observed)
                || reference.starts_with("supervisor-settle-")
                || reference.starts_with(&format!("supervisor-retry-raw-{day}-"))
                || reference.starts_with(&format!("supervisor-retry-talent-{day}-"))
                || reference.starts_with(&format!("supervisor-activity-{day}-"))
                || (reference.starts_with("supervisor-activity-") && reference.contains(&activity))
        })
    };
    (within_grace || busy() || crate::activity_settle_holds_day(journal, &day)).then_some(day)
}

pub fn plan_observed_segment(
    journal: &Path,
    queue: &TaskQueue,
    flush: &mut FlushState,
    day: &str,
    segment: &str,
    stream: Option<&str>,
    batch: bool,
) -> bool {
    if batch {
        log::debug!("planner: batch observed segment held for daily catchup: {day}/{segment}");
        return false;
    }
    if solstone_core_system::processing::is_deferred(journal).unwrap_or(true)
        || solstone_core_journal_config::no_thinking_engine_chosen(journal)
    {
        log::debug!("planner: observed segment held by processing configuration: {day}/{segment}");
        return false;
    }
    if is_mcp_audit_segment(stream) {
        log::debug!("planner: MCP audit segment is not enriched: {day}/{segment}");
        return false;
    }
    let stream_key = stream.map(str::to_owned);
    if flush
        .pending
        .get(&stream_key)
        .is_none_or(|pending| (day, segment) >= (pending.day.as_str(), pending.segment.as_str()))
    {
        flush.pending.insert(
            stream_key,
            PendingFlush {
                last_segment_ts: Instant::now(),
                day: day.to_owned(),
                segment: segment.to_owned(),
            },
        );
    }
    let mut tail = vec![
        "think".to_owned(),
        "-v".to_owned(),
        "--day".to_owned(),
        day.to_owned(),
        "--segment".to_owned(),
        segment.to_owned(),
    ];
    if let Some(stream) = stream {
        tail.extend(["--stream".to_owned(), stream.to_owned()]);
    }
    tail.push("--live".to_owned());
    let argv = canonical_journal_command(tail);
    let _ = submit_think(
        queue,
        argv,
        day,
        format!("supervisor-observed-{day}-{segment}"),
    );
    true
}

#[cfg(test)]
#[path = "planner_owner_ask_tests.rs"]
mod owner_ask_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn owner_today(journal: &Path) -> jiff::civil::Date {
        jiff::Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
            .date()
    }
    use solstone_core_system::queue::{ProcessState, ProcessStateProbe, TaskQueueOptions};

    struct NoProcesses;
    impl ProcessStateProbe for NoProcesses {
        fn state(&self, _: u32) -> ProcessState {
            panic!("unready fixture must not launch")
        }
    }
    fn queue(journal: &Path) -> TaskQueue {
        TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: journal.into(),
            cap_resolver: Arc::new(solstone_core_system::cap::DefaultCapResolver::default()),
            process_state_probe: Arc::new(NoProcesses),
            queue_sink: None,
            process_sink: None,
            ready: false,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        })
    }
    fn fixture(provider: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("config")).unwrap();
        std::fs::write(root.path().join("config/journal.json"), serde_json::json!({
            "identity":{"timezone":"UTC"}, "providers":{"active":{"provider":provider,"model":"fixture"}}
        }).to_string()).unwrap();
        root
    }
    #[test]
    fn recovery_trial_tracks_the_day_request_through_discovery_and_preflight() {
        let root = fixture("local");
        let journal = root.path();
        let day = "19990101";
        thought_without_receipt(journal, day, &["130000_600"]);
        let queue = queue(journal);
        let stopped = AtomicBool::new(false);
        let offer = || {
            reconcile_pass(journal, &queue, &stopped, false)
                .unwrap()
                .offered
        };
        let ordinary = work_intent::register(journal, day, false).unwrap();
        let p = WorkPriority {
            band: WorkBand::Waiting,
            source_time: 1,
        };
        let held = |cause: &str| retry_task(Some(&ordinary), "talent", day, "unit", cause, p);
        let borrowed = held("owner:independent-unit-ask");
        assert_eq!(borrowed.day_request.as_deref(), Some(ordinary.id.as_str()));
        assert!(
            borrowed
                .request
                .cmd
                .as_wire()
                .iter()
                .any(|arg| arg == "owner:independent-unit-ask")
        );
        assert_eq!(
            held(&format!("owner:{}", ordinary.id))
                .day_request
                .as_deref(),
            Some(ordinary.id.as_str())
        );
        let prior = offer()
            .into_iter()
            .find(|t| t.request.day.as_deref() == Some(day))
            .unwrap();
        assert_eq!(prior.day_request.as_deref(), Some(ordinary.id.as_str()));
        let fresh = work_intent::register(journal, day, true).unwrap();
        assert!(!still_owed(journal, &prior, None, &|| Ok(())).unwrap());
        let scratch = offer().pop().unwrap();
        assert_eq!(scratch.day_request.as_deref(), Some(fresh.id.as_str()));
        drop(work_intent::claim_from_scratch(journal, day, &fresh.id).unwrap());
        work_intent::finish_from_scratch(journal, day, &fresh.id, false).unwrap();
        assert!(!still_owed(journal, &scratch, None, &|| Ok(())).unwrap());
        let retry = offer().pop().unwrap();
        assert_eq!(retry.day_request, scratch.day_request);
        assert_ne!(retry.request.cmd, scratch.request.cmd);
    }

    /// A segment that reads as unsensed while Sense finds nothing in it to
    /// process gets no repair, which could only skip it again on every pass.
    /// A recording still owed its transcript, whether or not another program
    /// left a sidecar with no speech beside it, or a transcript whose failure
    /// is due another attempt, still gets one.
    #[test]
    fn discovery_queues_no_repair_that_sense_has_nothing_to_do_for() {
        let day = "19990101";
        let key = "192700_60";
        let reference = format!("supervisor-work-{day}-mentra-live-{key}");
        let pass = |files: &[(&str, &str)]| {
            let root = fixture("local");
            let dir = root
                .path()
                .join("chronicle")
                .join(day)
                .join("mentra-live")
                .join(key);
            std::fs::create_dir_all(&dir).unwrap();
            for (name, contents) in files {
                std::fs::write(dir.join(name), contents).unwrap();
            }
            let (inv, queue) = inventory_after_a_pass(root.path());
            let pending = inv
                .bands
                .iter()
                .filter_map(|band| band.segment_waits.get("raw_media_pending"))
                .sum::<u64>();
            (
                queue.contains_reference(&reference),
                pending,
                format!("{inv:?}"),
            )
        };
        let recording = ("audio.flac", "recording");

        // A screen sidecar with no frames, no processing record and no
        // recording beside it: Sense has no file to run, yet it reads as owed.
        let (queued, pending, inv) = pass(&[("screen.jsonl", "{\"raw\":\"screen.webm\"}\n")]);
        assert!(!queued, "{inv}");
        assert_eq!(pending, 1, "{inv}");

        let (queued, pending, inv) = pass(&[recording]);
        assert!(queued, "{inv}");
        assert_eq!(pending, 0, "{inv}");

        // Written beside its recording by another program, with no speech:
        // the recording is still to transcribe.
        let (queued, pending, inv) = pass(&[
            recording,
            (
                "audio.jsonl",
                "{\"raw\":\"audio.flac\",\"source\":\"bridge\"}\n",
            ),
        ]);
        assert!(queued, "{inv}");
        assert_eq!(pending, 0, "{inv}");

        let (queued, pending, inv) = pass(&[
            recording,
            (
                "audio.jsonl",
                concat!(
                    r#"{"raw":"audio.flac","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"failed","reason_code":"analysis_failed","attempts":1}}"#,
                    "\n"
                ),
            ),
        ]);
        assert!(queued, "{inv}");
        assert_eq!(pending, 0, "{inv}");
    }

    /// Segment work held on a Strava tile is ended by the discovery pass, never
    /// shown as held or offered to run; held work on a capture segment stays.
    #[test]
    fn discovery_ends_segment_work_held_on_a_strava_tile() {
        let root = fixture("local");
        let journal = root.path();
        let day = "20260102";
        let mut units = Vec::new();
        for (stream, key, file) in [
            ("import.strava", "120000_300", "workout.json"),
            ("notes", "120000_300", "audio.jsonl"),
            ("import.strava", "130000_300", "workout.json"),
        ] {
            let dir = journal.join("chronicle").join(day).join(stream).join(key);
            std::fs::create_dir_all(dir.join("talents")).unwrap();
            std::fs::write(dir.join(file), "{}\n").unwrap();
            std::fs::write(dir.join("talents/sense.json"), "{}").unwrap();
            let unit = Unit::Segment {
                day: day.into(),
                stream: stream.into(),
                segment: key.into(),
                talent: "entities:detection".into(),
                direct: false,
            };
            let input = work_retry::input::current(journal, &unit).unwrap();
            work_retry::observe_held(journal, &unit, "send_failed", &input).unwrap();
            work_retry::request(journal, &unit).unwrap();
            units.push(unit);
        }
        // A run already holds the last one: it ends that work itself, and this
        // pass still neither shows it as held nor offers it.
        let running = work_retry::execution_claim(journal, &units[2]).unwrap();
        let queue = queue(journal);
        let stopped = AtomicBool::new(false);
        let backlog = reconcile_pass(journal, &queue, &stopped, false).unwrap();
        drop(running);
        let held = |unit: &Unit| {
            work_retry::read(journal, &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .held
        };
        assert!(!held(&units[0]), "the Strava tile's work is no longer held");
        assert!(held(&units[1]), "capture work stays held");
        assert!(held(&units[2]), "the running claim's work is left to it");
        let holds = backlog
            .published
            .unwrap()
            .holds
            .into_iter()
            .filter_map(|hold| hold.retry_unit)
            .collect::<Vec<_>>();
        assert_eq!(holds, vec![units[1].id().unwrap()]);
        let offered = backlog
            .offered
            .iter()
            .map(|task| task.request.reference.clone())
            .collect::<Vec<_>>();
        assert!(
            offered
                .iter()
                .all(|reference| !reference.contains("import.strava")),
            "{offered:?}"
        );
    }

    #[test]
    fn a_batch_observed_segment_waits_for_the_daily_catch_up() {
        let root = fixture("local");
        let queue = queue(root.path());
        let mut flush = FlushState::default();
        let planned = plan_observed_segment(
            root.path(),
            &queue,
            &mut flush,
            "20260102",
            "120000_60",
            None,
            true,
        );
        assert!(!planned, "a batch segment is not planned on its own");
        assert!(
            flush.pending.is_empty(),
            "a batch segment owes no idle flush"
        );
        // Observed live, the same segment is planned at once, so the hold above
        // comes from the batch flag and not from this journal's configuration.
        plan_observed_segment(
            root.path(),
            &queue,
            &mut flush,
            "20260102",
            "120000_60",
            None,
            false,
        );
        assert!(flush.pending.contains_key(&None));
    }

    fn segment(root: &Path, day: &str, key: &str) {
        let path = root.join("chronicle").join(day).join("notes").join(key);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(
            path.join("audio.jsonl"),
            "{}\n{\"start\":0,\"text\":\"A meeting about a garden.\"}\n",
        )
        .unwrap();
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn embedded_resources_survive_discovery_and_refill_outside_a_checkout() {
        const CHILD: &str = "SOLSTONE_DISCOVERY_RESOURCE_TEST";
        if let Some(payload) = std::env::var_os(CHILD) {
            // The executable has no checkout or installed-share ancestor. This
            // reproduces an app process even though the host supplied its assets.
            assert!(daily_coverage::package_roots().is_err());
            let resources = DiscoveryTalentRoots {
                rebuild_recovery: false,
                talent: PathBuf::from(&payload).join("solstone/talent"),
                apps: PathBuf::from(&payload).join("solstone/apps"),
            };
            let root = fixture("local");
            for second in 0..6 {
                segment(root.path(), "19990101", &format!("1200{second:02}_60"));
            }
            let queue = queue(root.path());
            let stopped = AtomicBool::new(false);
            let negative = reconcile_pass(root.path(), &queue, &stopped, false).unwrap();
            assert!(
                negative
                    .published
                    .unwrap()
                    .unreadable
                    .iter()
                    .any(|error| { error.contains("could not locate packaged talent roots") })
            );
            let backlog = reconcile_pass_with_roots(
                root.path(),
                &queue,
                &stopped,
                false,
                Some(&resources),
                &|| Ok(()),
            )
            .unwrap();
            let inventory = backlog.published.as_ref().unwrap();
            assert!(inventory.complete, "{:?}", inventory.unreadable);
            assert!(inventory.unreadable.is_empty());
            // The queue holds the whole ranking, not a few tasks of it.
            assert!(backlog.offered.len() >= 6, "{}", backlog.offered.len());
            assert_eq!(queue.discovered_len(), backlog.offered.len());
            for task in &backlog.offered {
                assert!(queue.contains_reference(&task.request.reference));
            }
            let preflight_stop = Arc::new(AtomicBool::new(false));
            let preflight_checkpoint: Arc<dyn Fn() -> Result<(), String> + Send + Sync> =
                Arc::new(|| Ok(()));
            let preflight = discovered_preflight(
                root.path(),
                &preflight_stop,
                &preflight_checkpoint,
                Some(resources.clone()),
            );
            assert!(preflight(&backlog.offered[0]));

            // The daily refill/retry reads must use those same resources, rather
            // than falling back to current_exe after the first pass succeeds.
            let today = daily_coverage::local_day(root.path(), jiff::Timestamp::now());
            let unit = Unit::Daily {
                day: today.clone(),
                talent: "morning_briefing".into(),
                facet: None,
            };
            let evidence = work_retry::daily::evidence_with_roots(
                root.path(),
                &unit,
                &resources.talent,
                &resources.apps,
            )
            .unwrap();
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                work_retry::daily::identity(&unit).unwrap(),
                &evidence.revision,
                &evidence.contract,
            );
            record.status = solstone_core_journal_io::DailyUnitStatus::Capped;
            record.reason_code = Some("schema_invalid".into());
            solstone_core_journal_io::save_daily_unit_record(root.path(), &record).unwrap();
            assert!(observe_daily_retry(root.path(), &unit, None, &|| Ok(())).is_err());
            let input = observe_daily_retry(root.path(), &unit, Some(&resources), &|| Ok(()))
                .unwrap()
                .unwrap();
            assert!(
                work_retry::read(root.path(), &unit.id().unwrap())
                    .unwrap()
                    .unwrap()
                    .permission(&input, work_retry::DECLARED_FIXES)
                    .is_none()
            );
            work_retry::request(root.path(), &unit).unwrap();
            let granted = work_retry::read(root.path(), &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .permission(&input, work_retry::DECLARED_FIXES)
                .unwrap();
            let retry = DiscoveredTask {
                day_request: None,
                request: BusTaskRequest {
                    cmd: TaskArgv::from_wire(canonical_journal_command([
                        "think",
                        "--day",
                        &today,
                        "--retry-unit",
                        &unit.id().unwrap(),
                        "--retry-cause",
                        &granted.cause,
                    ]))
                    .unwrap(),
                    reference: "resource-retry".into(),
                    day: Some(today),
                    scheduler_name: None,
                    queue_if_active_cmd_differs: false,
                    priority: None,
                    daily_catchup_provenance: None,
                },
            };
            assert!(still_owed(root.path(), &retry, Some(&resources), &|| Ok(())).unwrap());
            assert!(still_owed(root.path(), &retry, None, &|| Ok(())).is_err());
            reconcile_pass_with_roots(
                root.path(),
                &queue,
                &stopped,
                false,
                Some(&resources),
                &|| Ok(()),
            )
            .unwrap();
            assert!(queue.contains_reference(&format!(
                "supervisor-retry-daily-{}-{}",
                unit.day(),
                unit.id().unwrap()
            )));
            // The start-time check reads with the same resources, and a
            // stopped discovery starts nothing.
            assert!(preflight(&retry));
            preflight_stop.store(true, Ordering::Release);
            assert!(!preflight(&retry));
            // Once discovery is gone the check starts nothing, and keeps no
            // part of discovery's checkpoint alive.
            preflight_stop.store(false, Ordering::Release);
            drop(preflight_checkpoint);
            assert!(!preflight(&retry));
            let missing = DiscoveryTalentRoots {
                rebuild_recovery: false,
                talent: root.path().join("missing-payload"),
                apps: resources.apps.clone(),
            };
            assert!(read_coverage(root.path(), unit.day(), Some(&missing), None).is_err());
            assert!(
                reconcile_pass_with_roots(
                    root.path(),
                    &queue,
                    &AtomicBool::new(false),
                    false,
                    Some(&missing),
                    &|| Ok(())
                )
                .is_err()
            );
            queue.shutdown();
            return;
        }
        fn copy_tree(from: &Path, to: &Path) {
            std::fs::create_dir_all(to).unwrap();
            for entry in std::fs::read_dir(from).unwrap() {
                let entry = entry.unwrap();
                let target = to.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copy_tree(&entry.path(), &target);
                } else {
                    std::fs::copy(entry.path(), target).unwrap();
                }
            }
        }
        let isolated = tempfile::tempdir().unwrap();
        let executable = isolated.path().join("discovery-test");
        std::fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
        let payload = isolated.path().join("payload");
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload"),
            &payload,
        );
        let output = std::process::Command::new(executable)
            .args(["--exact", "planner::tests::embedded_resources_survive_discovery_and_refill_outside_a_checkout", "--nocapture"])
            .env(CHILD, payload)
            .output().unwrap();
        assert!(
            output.status.success(),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn history_range_keeps_prerequisites_but_excepts_young_and_unreadable_days() {
        let today = jiff::civil::date(2026, 10, 13);
        let mut days = BTreeMap::from([
            (
                "20260901".into(),
                (
                    HistoryDay {
                        owed: 10,
                        set_aside: 0,
                        ..HistoryDay::default()
                    },
                    false,
                ),
            ),
            (
                "20260902".into(),
                (
                    HistoryDay {
                        owed: 0,
                        set_aside: 5,
                        ..HistoryDay::default()
                    },
                    false,
                ),
            ),
            (
                "20261009".into(),
                (
                    HistoryDay {
                        owed: 0,
                        set_aside: 0,
                        ..HistoryDay::default()
                    },
                    false,
                ),
            ),
            (
                "20261010".into(),
                (
                    HistoryDay {
                        owed: 9,
                        set_aside: 0,
                        ..HistoryDay::default()
                    },
                    true,
                ),
            ),
            (
                "20261011".into(),
                (
                    HistoryDay {
                        owed: 0,
                        set_aside: 0,
                        ..HistoryDay::default()
                    },
                    false,
                ),
            ),
            (
                "20261012".into(),
                (
                    HistoryDay {
                        owed: 30,
                        set_aside: 0,
                        ..HistoryDay::default()
                    },
                    false,
                ),
            ),
            (
                "20261013".into(),
                (
                    HistoryDay {
                        owed: 40,
                        set_aside: 0,
                        ..HistoryDay::default()
                    },
                    false,
                ),
            ),
        ]);
        let mut report = WorkInventory {
            complete: true,
            ..WorkInventory::default()
        };
        report.bands[3].segments_owed = 100;
        report.bands[4].segments_owed = 20;
        report.bands[5].segments_owed = 200;
        report.bands[4].daily_units_owed = 3;
        report.bands[5].daily_units_owed = 4;
        days.get_mut("20260901").unwrap().0.segments_owed = 20;
        days.get_mut("20260901").unwrap().0.daily_units_owed = 7;
        days.get_mut("20261010").unwrap().0.segments_owed = 100;
        days.get_mut("20261010").unwrap().0.daily_units_owed = 100;
        let progress = history_progress(&report, &days, today, None);
        assert_eq!(progress.caught_up_since.as_deref(), Some("20260902"));
        assert_eq!(progress.through_day, "20261011");
        assert_eq!(progress.set_aside_units, 5);
        assert_eq!(progress.unreadable_days, 1);
        // A set-aside day and an unreadable one have nothing to wait for.
        assert_eq!(
            progress.owed_days.as_deref().unwrap(),
            ["20260901", "20261012", "20261013"]
        );
        assert_eq!(progress.segments_owed, 20);
        assert_eq!(progress.daily_units_owed, 7);
        assert!(progress.net_per_hour.is_none());
        // A real prerequisite on a readable day moves the range forward.
        days.get_mut("20261009").unwrap().0.owed = 1;
        assert_eq!(
            history_progress(&report, &days, today, None)
                .caught_up_since
                .as_deref(),
            Some("20261010")
        );
        days.get_mut("20261011").unwrap().0.owed = 1;
        assert!(
            history_progress(&report, &days, today, None)
                .caught_up_since
                .is_none()
        );
        // A full pass with stable unreadable exceptions is comparable even
        // though the inventory's stronger complete flag remains false.
        report.complete = false;
        report.unreadable.push("20261010: unreadable".into());
        assert!(
            history_progress(&report, &days, today, None)
                .sample
                .is_some()
        );
        report.days_total = 1;
        assert!(
            history_progress(&report, &days, today, progress.sample.as_ref())
                .sample
                .is_none()
        );
    }

    #[test]
    fn missing_old_daily_outputs_follow_their_recordings_before_older_history() {
        let root = fixture("local");
        let day = "19990102";
        segment(root.path(), day, "120000_60");
        let today = jiff::civil::date(2026, 10, 13);
        let mut coverage = daily_coverage::read_daily_coverage(root.path(), day).unwrap();
        assert!(coverage.units.iter().any(|unit| unit.state.is_owed()));
        let missing = daily_priority(priority(day, None, today, None), &coverage);
        assert_eq!(missing.band, WorkBand::Completing);
        assert_eq!(missing.source_time, 19990102000000);
        // Re-sensed recordings re-owe the made outputs, which follow them too.
        for unit in &mut coverage.units {
            unit.owed_by = Some("evidence_changed".into());
        }
        assert_eq!(
            daily_priority(priority(day, None, today, None), &coverage),
            missing
        );
        // An entity review re-owed by the days before it waits for band 6.
        for unit in &mut coverage.units {
            unit.identity.name = "entities:entities_review".into();
        }
        let remake = daily_priority(priority(day, None, today, None), &coverage);
        assert_eq!(remake.band, WorkBand::Remake);
        for owed_by in ["contract_changed", "retry", "conflict", "unconfirmed_write"] {
            for unit in &mut coverage.units {
                unit.owed_by = Some(owed_by.into());
            }
            assert_eq!(daily_priority(remake, &coverage), remake, "{owed_by}");
        }
        let index = coverage
            .units
            .iter()
            .position(|unit| unit.state.is_owed())
            .unwrap();
        coverage.units[index].owed_by = Some("never_made".into());
        assert_eq!(daily_priority(remake, &coverage), missing);
        coverage.units[index].state = CoverageState::Current;
        assert_eq!(daily_priority(remake, &coverage), remake);
        coverage.units[index].state = CoverageState::Outstanding;
        for band in [
            WorkBand::Now,
            WorkBand::Waiting,
            WorkBand::Recent,
            WorkBand::Import,
        ] {
            let explicit = priority(day, None, today, Some(band));
            assert_eq!(daily_priority(explicit, &coverage), explicit);
        }
        // A day holding note history takes the import place while it owes its
        // own outputs, and an import holds it there, but a review re-owed by
        // the days before it waits for band 6 as on any day.
        assert_eq!(
            imported_daily_band(true, false, &coverage),
            Some(WorkBand::Import)
        );
        coverage.units[index].owed_by = Some("evidence_changed".into());
        assert_eq!(imported_daily_band(true, false, &coverage), None);
        assert_eq!(
            imported_daily_band(false, true, &coverage),
            Some(WorkBand::Import)
        );
        assert_eq!(imported_daily_band(false, false, &coverage), None);
        coverage.units[index].owed_by = Some("never_made".into());
        let mut ranked = Vec::new();
        retain_best(
            &mut ranked,
            vec![
                task(
                    "19990101",
                    Some(("120000_60", "notes")),
                    priority("19990101", Some("120000_60"), today, None),
                    None,
                ),
                task(
                    "19990103",
                    None,
                    priority("19990103", None, today, None),
                    None,
                ),
                task(day, None, missing, None),
                task(
                    day,
                    Some(("120000_60", "notes")),
                    priority(day, Some("120000_60"), today, None),
                    None,
                ),
            ],
            &FailedDayRequests::default(),
        );
        assert_eq!(
            ranked
                .iter()
                .map(|task| task.request.reference.as_str())
                .collect::<Vec<_>>(),
            [
                "supervisor-work-19990102-notes-120000_60",
                "supervisor-work-19990102-daily",
                "supervisor-work-19990101-notes-120000_60",
                "supervisor-work-19990103-daily",
            ]
        );
    }

    #[test]
    fn retired_maintenance_hold_does_not_enqueue_a_retry() {
        let root = fixture("local");
        let today = daily_coverage::local_day(root.path(), jiff::Timestamp::now());
        let unit = Unit::Daily {
            day: today.clone(),
            talent: "daily_schedule".into(),
            facet: None,
        };
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            work_retry::daily::identity(&unit).unwrap(),
            "old evidence",
            "old contract",
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Capped;
        record.reason_code = Some("schema_invalid".into());
        solstone_core_journal_io::save_daily_unit_record(root.path(), &record).unwrap();
        work_retry::observe_held(root.path(), &unit, "schema_invalid", "old evidence").unwrap();
        work_retry::request(root.path(), &unit).unwrap();
        let (held, errors) = work_retry::list(root.path());
        assert!(errors.is_empty());
        assert!(held.iter().all(|record| record.unit != unit));
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let id = unit.id().unwrap();
        assert!(!queue.contains_reference(&format!("supervisor-retry-daily-{today}-{id}")));
        assert!(!queue.contains_reference(&format!("supervisor-work-{today}-daily")));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn an_independent_raw_hold_does_not_hide_the_import_segments_model_wait() {
        let root = fixture("openai");
        let day = "19990101";
        let key = "120000_60";
        let dir = root
            .path()
            .join("chronicle")
            .join(day)
            .join("import.email")
            .join(key);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("audio.wav"), "failed source").unwrap();
        std::fs::write(dir.join("audio.jsonl"), concat!(
            r#"{"raw":"audio.wav","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"failed","reason_code":"analysis_failed","attempts":3}}"#, "\n"
        )).unwrap();
        let (inv, _) = inventory_after_a_pass(root.path());
        assert_eq!(inv.bands[3].segments_owed, 1, "{inv:?}");
        assert!(
            inv.holds
                .iter()
                .any(|h| h.retry_unit.is_some() && h.segment.as_deref() == Some(key)),
            "{inv:?}"
        );
        assert_eq!(inv.bands[3].segment_waits.get("queued"), Some(&1));
        std::fs::write(
            dir.join("audio.jsonl"),
            "{}\n{\"start\":0,\"text\":\"garden meeting\"}\n",
        )
        .unwrap();
        std::fs::write(root.path().join("config/journal.json"), "{}").unwrap();
        let (inv, _) = inventory_after_a_pass(root.path());
        assert_eq!(inv.bands[3].segments_owed, 1, "{inv:?}");
        assert_eq!(inv.bands[3].eligible, 0, "{inv:?}");
        assert_eq!(
            inv.bands[3].segment_waits.get("thinking_unavailable"),
            Some(&1)
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn history_excepts_only_permanently_held_input_and_its_blocked_outputs() {
        let root = fixture("local");
        let day = "19990101";
        let directory = root
            .path()
            .join("chronicle")
            .join(day)
            .join("notes/120000_60");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("audio.wav"), "failed source").unwrap();
        std::fs::write(
            directory.join("audio.jsonl"),
            format!(
                "{}\n",
                serde_json::json!({
                    "raw":"audio.wav", "_solstone_processing": {
                        "schema":"solstone.processing.v1", "handler":"transcribe",
                        "state":"failed", "reason_code":"analysis_failed", "attempts":3
                    }
                })
            ),
        )
        .unwrap();
        let queue = queue(root.path());
        let policy = WorkPolicy::read(root.path()).unwrap();
        let mut report = WorkInventory::default();
        let work = inspect_day(
            root.path(),
            day,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(work.history.owed, 0);
        assert_eq!(work.history.segments_set_aside, 1);
        assert!(work.history.daily_units_set_aside > 0);
        // The given-up file is listed as set-aside work with its own retry.
        let listed = |report: &WorkInventory| {
            report.holds.iter().any(|hold| {
                hold.segment.as_deref() == Some("120000_60") && hold.retry_unit.is_some()
            })
        };
        assert!(listed(&report));
        let today = jiff::civil::date(2026, 10, 13);
        let mut history_day = work.history;
        history_day.segments_owed = report.bands[4].segments_owed;
        history_day.daily_units_owed =
            report.bands[4].daily_units_owed + report.bands[5].daily_units_owed;
        let history = history_progress(
            &report,
            &BTreeMap::from([(day.into(), (history_day, false))]),
            today,
            None,
        );
        assert_eq!(history.segments_owed, 0);
        assert_eq!(history.daily_units_owed, 0);
        assert!(history.set_aside_units > 1);
        // Another, ordinary prerequisite on the same day still pins the range.
        segment(root.path(), day, "120100_60");
        let mut report = WorkInventory::default();
        let work = inspect_day(
            root.path(),
            day,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert!(work.history.owed > 1);
        assert_eq!(work.history.segments_set_aside, 1);
        assert_eq!(work.history.daily_units_set_aside, 0);
        // Fresh input permits a retry. It is real work again, not an exception.
        std::fs::write(directory.join("audio.wav"), "changed source for retry").unwrap();
        let mut report = WorkInventory::default();
        let work = inspect_day(
            root.path(),
            day,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(work.history.segments_set_aside, 0);
        assert_eq!(work.history.set_aside, 0);
        assert!(work.history.owed > 0);
        // Once the file is processed, it leaves the list.
        std::fs::write(
            directory.join("audio.jsonl"),
            format!(
                "{}\n",
                serde_json::json!({
                    "raw":"audio.wav", "_solstone_processing": {
                        "schema":"solstone.processing.v1", "handler":"transcribe",
                        "state":"analyzed", "reason_code":"ok"
                    }
                })
            ),
        )
        .unwrap();
        let mut report = WorkInventory::default();
        inspect_day(
            root.path(),
            day,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert!(!listed(&report));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn old_parakeet_availability_failure_discovers_ordinary_segment_work() {
        for (reason, previous_hold) in [
            ("server_not_ready", false),
            ("no_port", false),
            ("server_not_ready", true),
            ("no_port", true),
        ] {
            let root = fixture("local");
            let day = daily_coverage::local_day(root.path(), jiff::Timestamp::now());
            let directory = root
                .path()
                .join("chronicle")
                .join(&day)
                .join("notes/120000_60");
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join("audio.wav"), b"retained audio").unwrap();
            let header = serde_json::json!({"raw":"audio.wav","_solstone_processing":{
                "schema":"solstone.processing.v1","handler":"transcribe","state":"failed",
                "reason_code":reason,"attempts":3,"input_size":14
            }});
            std::fs::write(directory.join("audio.jsonl"), format!("{header}\n")).unwrap();
            if previous_hold {
                let unit = work_retry::raw::unit_for_output(
                    root.path(),
                    &directory.join("audio.jsonl"),
                    "transcribe",
                )
                .unwrap();
                let fingerprint =
                    work_retry::file_fingerprint(&directory.join("audio.wav")).unwrap();
                work_retry::observe_held(root.path(), &unit, reason, &fingerprint).unwrap();
            }
            let queue = queue(root.path());
            let mut report = WorkInventory::default();
            let work = inspect_day(
                root.path(),
                &day,
                &queue,
                None,
                DaySources {
                    imports: &[],
                    archive_coordinates: &BTreeSet::new(),
                    roots: None,
                    coverage_pass: None,
                    day_health: None,
                    ask: Default::default(),
                },
                WorkPolicy::read(root.path()).unwrap(),
                &mut report,
                &|| Ok(()),
            )
            .unwrap();
            assert!(
                work.candidates.iter().any(|task| task.request.reference
                    == format!("supervisor-work-{day}-notes-120000_60"))
            );
            assert_eq!(work.history.set_aside, 0);
            assert_eq!(
                root.path().join("health/work-retry").exists(),
                previous_hold
            );
            assert_eq!(
                std::fs::read(directory.join("audio.wav")).unwrap(),
                b"retained audio"
            );
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn waiting_speech_reaches_sense_without_starting_thinking() {
        #[derive(Default)]
        struct Sink(std::sync::Mutex<Vec<SpeechWakeEnvelope>>);
        impl SpeechWakeSink for Sink {
            fn emit_wake(&self, wake: &SpeechWakeEnvelope) -> Result<(), String> {
                self.0.lock().unwrap().push(wake.clone());
                Ok(())
            }
        }
        let root = fixture("");
        let journal = root.path();
        let config = journal.join("config/journal.json");
        let today = daily_coverage::local_day(journal, jiff::Timestamp::now());
        let past = "19990101";
        let key = "120000_60";
        let current = recording_in(journal, &today, key, None);
        let old = journal.join("chronicle").join(past).join(key);
        std::fs::create_dir_all(&old).unwrap();
        let failure = |dir: &Path, name: &str, reason: &str| {
            let audio = dir.join(name);
            std::fs::write(&audio, b"retained audio").unwrap();
            let header = serde_json::json!({"raw":name,"_solstone_processing":{
                "schema":"solstone.processing.v1","handler":"transcribe","state":"failed",
                "reason_code":reason,"attempts":3,"input_size":14,
                "input_sha256":work_retry::file_fingerprint(&audio).unwrap()
            }});
            std::fs::write(audio.with_extension("jsonl"), format!("{header}\n")).unwrap();
        };
        failure(&old, "audio.wav", "server_not_ready");
        failure(&current, "audio.wav", "server_not_ready");
        failure(&current, "second.flac", "no_port");
        failure(&current, "broken.wav", "analysis_failed");
        failure(&current, "missing.wav", "server_not_ready");
        std::fs::remove_file(current.join("missing.wav")).unwrap();
        failure(&current, "changed.wav", "server_not_ready");
        std::fs::write(current.join("changed.wav"), b"modified audio").unwrap();
        failure(&current, "edited.wav", "server_not_ready");
        let edit = current.join("edited.jsonl");
        std::fs::write(
            &edit,
            std::fs::read_to_string(&edit).unwrap()
                + "{\"start\":\"12:00:01\",\"text\":\"my words\"}\n",
        )
        .unwrap();
        let bound = recording_in(journal, &today, "123000_60", Some("en"));
        failure(&bound, "audio.wav", "server_not_ready");
        let queue = queue(journal);
        let discover = |day: &str| {
            let work = inspect_day(
                journal,
                day,
                &queue,
                None,
                DaySources {
                    imports: &[],
                    archive_coordinates: &BTreeSet::new(),
                    roots: None,
                    coverage_pass: None,
                    day_health: None,
                    ask: Default::default(),
                },
                WorkPolicy::read(journal).unwrap(),
                &mut WorkInventory::default(),
                &|| Ok(()),
            )
            .unwrap();
            assert!(work.candidates.is_empty());
            work.pending_speech
        };
        let send = |pending, left: &mut usize| {
            let sink = Sink::default();
            dispatch_waiting_speech(journal, pending, left, &mut Vec::new(), &sink, &|| Ok(()))
                .unwrap();
            sink.0.into_inner().unwrap()
        };
        let mut unreadable = Vec::new();
        assert_eq!(
            still_waiting(
                journal,
                &current.join("audio.wav"),
                &mut unreadable,
                &|| Err("stop".into())
            ),
            Err("stop".into())
        );
        assert!(unreadable.is_empty());
        let mut first = send(discover(&today), &mut 2);
        assert_eq!(first.len(), 1);
        let unit =
            work_retry::raw::unit_for_output(journal, &current.join("broken.jsonl"), "transcribe")
                .unwrap();
        assert!(
            work_retry::read(journal, &unit.id().unwrap())
                .unwrap()
                .is_some()
        );
        let saved = speech_routing::list_intents(journal).0;
        assert_eq!(saved.len(), 1);
        std::fs::write(
            speech_routing::intent_path(journal, &saved[0].unit_id().unwrap()),
            "bad",
        )
        .unwrap();
        let mut corrupt = send(discover(&today), &mut 2);
        assert_eq!(corrupt.len(), 1);
        for wake in [&mut first[0], &mut corrupt[0]] {
            wake.files.sort();
            assert_eq!(wake.files, ["audio.wav", "second.flac"]);
            assert_eq!(wake.stream.as_deref(), Some("notes"));
            assert_eq!(wake.segment, key);
        }
        let mut left = 1;
        assert_eq!(send(discover(&today), &mut left).len(), 1);
        assert!(send(discover(past), &mut left).is_empty());
        let older = send(discover(past), &mut 1);
        assert_eq!(older.len(), 1);
        assert_eq!(older[0].stream, None);
        #[cfg(feature = "glow-dev")]
        {
            use solstone_core_segment::glow::{self, runs};
            let dir = runs::fixture(journal, &[(0, &[1; 3200]), (100, &[1; 3200])], &[]);
            let first = dir.join("glow-0.gwav");
            let output = glow::output(&first);
            let proof = runs::voice_run(&first).unwrap().proof;
            let mut header = serde_json::json!({"raw":"glow-0.gwav","_solstone_processing":{
                "schema":"solstone.processing.v1","handler":"transcribe","state":"failed",
                "reason_code":"server_not_ready","attempts":1,"input_size":3244,"glow_run_v1":proof
            }});
            std::fs::write(&output, format!("{header}\n")).unwrap();
            let pending = discover("20260101");
            let wakes = send(pending.clone(), &mut 1);
            assert_eq!(wakes.len(), 1);
            assert_eq!(wakes[0].files, ["glow-0.gwav"]);
            header["_solstone_processing"]["glow_run_v1"] = serde_json::Value::Null;
            std::fs::write(&output, format!("{header}\n")).unwrap();
            assert!(send(pending, &mut 1).is_empty());
        }
        let waiting = discover(&today);
        let hour = (jiff::Timestamp::now().as_second() / 3600 + 4) % 24;
        std::fs::write(
            &config,
            serde_json::json!({
                "identity":{"timezone":"UTC"},
                "processing":{"mode":"deferred","gate":{"time_window":{
                    "enabled":true,"start":format!("{hour:02}:00"),"end":format!("{hour:02}:01")
                }}}
            })
            .to_string(),
        )
        .unwrap();
        assert!(send(waiting.clone(), &mut 1).is_empty());
        std::fs::write(
            &config,
            r#"{"providers":{"active":{"provider":"invalid"}}}"#,
        )
        .unwrap();
        assert!(send(waiting.clone(), &mut 1).is_empty());
        std::fs::write(&config, "{}").unwrap();
        std::fs::write(
            current.join("audio.jsonl"),
            "{}\n{\"start\":\"12:00:01\",\"text\":\"finished\"}\n",
        )
        .unwrap();
        assert_eq!(send(waiting.clone(), &mut 1)[0].files, ["second.flac"]);
        std::fs::write(current.join("tombstone.json"), "{}").unwrap();
        assert!(send(waiting, &mut 1).is_empty());
        // With no stored hash there are exactly two checkpoints, before
        // validation and immediately before sending the notice.
        let output = old.join("audio.jsonl");
        let mut header: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&output).unwrap()).unwrap();
        header["_solstone_processing"]
            .as_object_mut()
            .unwrap()
            .remove("input_sha256");
        std::fs::write(output, format!("{header}\n")).unwrap();
        let pending = discover(past);
        let sink = Sink::default();
        let entered = std::cell::Cell::new(false);
        dispatch_waiting_speech(journal, pending, &mut 1, &mut Vec::new(), &sink, &|| {
            if entered.replace(true) {
                work_intent::register(journal, past, false)?;
                work_intent::stop_rebuilds(journal)?;
            }
            Ok(())
        })
        .unwrap();
        assert!(work_intent::read(journal).unwrap()[past].owner_stopped);
        assert!(sink.0.into_inner().unwrap().is_empty());
        assert!(send(discover(past), &mut 1).is_empty());
    }

    /// A saved recording, bound to `language` when one is given, as a first try leaves it.
    fn recording_in(
        root: &Path,
        day: &str,
        segment: &str,
        language: Option<&str>,
    ) -> std::path::PathBuf {
        use solstone_core_journal_config::speech_language::SpeechLanguageOrigin;
        use solstone_core_system::speech_routing::{
            bind_intent_at_admission, hash_raw_file, unit_for_segment_raw,
        };
        let directory = root.join("chronicle").join(day).join("notes").join(segment);
        std::fs::create_dir_all(&directory).unwrap();
        let raw = directory.join("audio.wav");
        std::fs::write(&raw, b"retained audio").unwrap();
        if let Some(language) = language {
            let digest = hash_raw_file(&raw).unwrap();
            bind_intent_at_admission(
                root,
                &unit_for_segment_raw(day, "notes", segment, "audio.wav", false).unwrap(),
                "audio.wav",
                &digest.sha256,
                digest.size,
                language,
                SpeechLanguageOrigin::JournalFollow,
            )
            .unwrap();
        }
        directory
    }

    #[test]
    fn a_recording_waiting_for_its_language_starts_no_work_until_it_is_offered() {
        let root = fixture("local");
        let day = daily_coverage::local_day(root.path(), jiff::Timestamp::now());
        let has_work = |segment: &str| sense_has_work(root.path(), &day, segment, "notes");

        // It runs once, which binds it. After that only the offer brings it back.
        recording_in(root.path(), &day, "120000_60", None);
        assert!(has_work("120000_60"));
        let waiting = recording_in(root.path(), &day, "130000_60", Some("mr"));
        assert!(!has_work("130000_60"));
        // Every other language keeps its turn, and so does what sits beside the recording.
        recording_in(root.path(), &day, "140000_60", Some("te"));
        assert!(has_work("140000_60"));
        std::fs::write(waiting.join("screen.webm"), b"retained screen").unwrap();
        assert!(has_work("130000_60"));
    }

    /// Its segment is thought about and its day is written up without the words. The words
    /// make both out of date, so both are done again.
    #[test]
    fn a_day_finishes_without_a_recording_waiting_for_its_language_and_reopens_for_its_words() {
        let day = "19990101";
        let daily = "supervisor-work-19990101-daily";
        let waiting_segment = "supervisor-work-19990101-notes-130000_60";
        for (language, finishes) in [("mr", true), ("te", false)] {
            let root = fixture("local");
            // Both segments were thought about: one has its words, the other has none yet.
            thought_without_receipt(root.path(), day, &["120000_600", "130000_60"]);
            let waiting = recording_in(root.path(), day, "130000_60", Some(language));
            std::fs::remove_file(waiting.join("audio.jsonl")).unwrap();
            let closes = || {
                solstone_core_system_health::day_unpublished_segments(root.path(), day)
                    .unwrap()
                    .is_some()
            };
            assert_eq!(closes(), finishes, "{language}");
            let queue = queue(root.path());
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert_eq!(queue.contains_reference(daily), finishes, "{language}");
            assert_eq!(
                queue.contains_reference(waiting_segment),
                !finishes,
                "{language}"
            );
            if !finishes {
                continue;
            }
            // Its words arrive after the segment was last thought about.
            let words = waiting.join("audio.jsonl");
            std::fs::write(
                &words,
                "{\"start\":\"00:00:01\",\"text\":\"A late meeting.\"}\n",
            )
            .unwrap();
            std::fs::File::options()
                .write(true)
                .open(&words)
                .unwrap()
                .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(7_200))
                .unwrap();
            assert!(!closes());
            let queue = super::tests::queue(root.path());
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert!(queue.contains_reference(waiting_segment));
            assert!(!queue.contains_reference(daily));
        }
    }

    #[test]
    fn recordings_waiting_out_a_speech_overload_do_not_hide_an_older_one() {
        let root = fixture("local");
        let day = daily_coverage::local_day(root.path(), jiff::Timestamp::now());
        let notes = root.path().join("chronicle").join(&day).join("notes");
        // Newest first: forty waiting, one held at the shared bound, one never tried.
        let waiting = (0..40)
            .map(|minute| format!("14{minute:02}00_60"))
            .collect::<Vec<_>>();
        let (held, ready) = ("130000_60".to_owned(), "120000_60".to_owned());
        for (segment, attempts) in waiting
            .iter()
            .map(|segment| (segment, Some(2)))
            .chain([(&held, Some(3)), (&ready, None)])
        {
            let directory = notes.join(segment);
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join("audio.wav"), b"retained audio").unwrap();
            if let Some(attempts) = attempts {
                let header = serde_json::json!({"raw":"audio.wav","_solstone_processing":{
                    "schema":"solstone.processing.v1","handler":"transcribe","state":"failed",
                    "reason_code":"hosted_transcribe_backpressure","attempts":attempts,
                    "attempted_at":jiff::Timestamp::now().to_string(),"input_size":14
                }});
                std::fs::write(directory.join("audio.jsonl"), format!("{header}\n")).unwrap();
            }
        }
        for segment in waiting.iter().chain([&held, &ready]) {
            assert_eq!(
                sense_has_work(root.path(), &day, segment, "notes"),
                *segment != held,
                "{segment}"
            );
        }
        let queue = queue(root.path());
        let mut report = WorkInventory::default();
        let work = inspect_day(
            root.path(),
            &day,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            WorkPolicy::read(root.path()).unwrap(),
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        for segment in waiting.iter().chain([&ready]) {
            assert!(
                work.candidates.iter().any(|task| task.request.reference
                    == format!("supervisor-work-{day}-notes-{segment}")),
                "{segment}"
            );
        }
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn glow_speech_discovery_replaces_only_covered_holds() {
        use serde_json::json;
        use solstone_core_segment::glow::{self, runs};
        use solstone_core_system::work_retry;
        let root = fixture("local");
        let journal = root.path();
        let data = vec![1; 3200];
        let dir = runs::fixture(journal, &[(0, &data), (100, &data), (5000, &data)], &[]);
        let first = dir.join("glow-0.gwav");
        let second = dir.join("glow-1.gwav");
        let other = dir.join("glow-2.gwav");
        let old = |raw: &Path, state: &str| {
            let output = raw.with_extension("gtext");
            let header = json!({"raw":raw.file_name().unwrap().to_str().unwrap(),"_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":state,"input_size":3244,"reason_code":"analysis_failed","attempts":3}});
            std::fs::write(&output, format!("{header}\n")).unwrap();
            work_retry::raw::unit_for_output(journal, &output, "transcribe").unwrap()
        };
        old(&first, "empty");
        let covered = old(&second, "failed");
        let unrelated = old(&other, "failed");
        for unit in [&covered, &unrelated] {
            work_retry::observe_held(journal, unit, "analysis_failed", "unchanged").unwrap();
        }
        let scan = || {
            solstone_core_sense::batch::scan_unprocessed(
                journal,
                &journal.join("chronicle/20260101"),
                None,
                Some("lab_glow"),
                None,
            )
            .unwrap()
            .into_iter()
            .map(|w| w.path)
            .collect::<Vec<_>>()
        };
        let settle = || {
            let (holds, mut errors) = work_retry::list(journal);
            settle_body_data_holds(journal, holds, &mut errors);
            assert!(errors.is_empty());
        };
        let held = |unit: &Unit| {
            work_retry::read(journal, &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .held
        };
        for _ in 0..2 {
            assert_eq!(scan(), std::slice::from_ref(&first));
            settle();
            assert!(held(&covered));
        }
        let run = runs::voice_run(&first).unwrap();
        let output = glow::output(&first);
        let mut header = json!({"raw":"glow-0.gwav","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"failed","reason_code":"analysis_failed","attempts":3,"input_size":3244,"glow_run_v1":run.proof}});
        std::fs::write(&output, format!("{header}\n")).unwrap();
        assert!(
            work_retry::raw::inspect_output(journal, &output)
                .unwrap()
                .is_some()
        );
        let saved = std::fs::read(&second).unwrap();
        std::fs::remove_file(&second).unwrap();
        for _ in 0..2 {
            assert!(
                work_retry::raw::inspect_output(journal, &output)
                    .unwrap()
                    .is_none()
            );
            settle();
            assert!(held(&covered));
        }
        std::fs::write(&second, saved).unwrap();
        header["_solstone_processing"]["state"] = json!("empty");
        header["_solstone_processing"]["reason_code"] = json!("no_speech");
        let mut unknown = header.clone();
        unknown["_solstone_processing"]["schema"] = json!("unknown");
        std::fs::write(&output, format!("{unknown}\n")).unwrap();
        settle();
        assert!(held(&covered));
        std::fs::write(&output, format!("{header}\n")).unwrap();
        for _ in 0..2 {
            assert!(scan().is_empty());
            settle();
            assert!(!held(&covered));
            assert!(held(&unrelated));
        }
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn glow_retries_find_recordings_without_granting_an_extra_attempt() {
        use solstone_core_system::work_retry;
        let root = fixture("local");
        let journal = root.path();
        let dir = solstone_core_segment::glow::runs::voice_fixture(
            journal,
            &[(0, &[1; 3200])],
            &[],
            true,
        );
        let output = dir.join("glow-0.gtext");
        let header = serde_json::json!({"raw":"glow-0.gwav","_solstone_processing":{"schema":"solstone.processing.v1","handler":"transcribe","state":"failed","input_size":3244,"reason_code":"analysis_failed","attempts":3}});
        std::fs::write(
            &output,
            format!(
                "{header}
"
            ),
        )
        .unwrap();
        let evidence = work_retry::raw::inspect_output(journal, &output)
            .unwrap()
            .unwrap();
        let id = evidence.unit.id().unwrap();
        let day = "20260101";
        let (_, _, segments) = solstone_core_system_health::scan_day(
            &solstone_core_system_health::FilesystemSegmentSource,
            journal,
            day,
            jiff::Timestamp::now(),
        )
        .unwrap();
        let segment = segments
            .iter()
            .find(|seg| seg.stream == "lab_glow")
            .unwrap();
        assert!(work_retry::read(journal, &id).unwrap().is_none());
        for _ in 0..2 {
            let mut report = WorkInventory::default();
            let tasks = raw_retries(
                journal,
                day,
                owner_today(journal),
                segment,
                None,
                &[],
                WorkPolicy::read(journal).unwrap(),
                &BTreeSet::new(),
                &mut false,
                &mut BTreeMap::new(),
                &mut Vec::new(),
                &mut report,
                &|| Ok(()),
            )
            .unwrap();
            assert!(report.unreadable.is_empty(), "{:?}", report.unreadable);
            assert!(tasks.is_empty());
            assert!(work_retry::read(journal, &id).unwrap().is_some());
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(all(feature = "glow-dev", unix))]
    #[test]
    fn camera_busy_rests_only_the_released_grant() {
        use solstone_core_sense::{SenseExecutor, SenseJobResult};
        use solstone_core_system::work_retry::{self, raw};
        use std::os::unix::fs::PermissionsExt;
        use std::{fs, process::Command};
        const TEST: &str = "planner::tests::camera_busy_rests_only_the_released_grant";
        const CHILD: &str = "SOLSTONE_TEST_CAMERA_HANDLER";
        let exe = std::env::current_exe().unwrap();
        if std::env::var_os(CHILD).is_none() {
            let dir = tempfile::tempdir_in(exe.parent().unwrap()).unwrap();
            let test = dir.path().join("test");
            fs::copy(exe, &test).unwrap();
            let program = dir.path().join("solstone-core-journal");
            fs::write(&program,format!("#!/bin/sh\n{CHILD}=handler exec \"$(dirname \"$0\")/test\" --exact {TEST} --nocapture\n")).unwrap();
            fs::set_permissions(&program, fs::Permissions::from_mode(0o700)).unwrap();
            let result = Command::new(test)
                .args(["--exact", TEST, "--nocapture"])
                .env(CHILD, "parent")
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&result.stdout);
            assert!(
                result.status.success() && stdout.contains("1 passed"),
                "{stdout}\n{}",
                String::from_utf8_lossy(&result.stderr)
            );
            return;
        }
        if std::env::var(CHILD).unwrap() == "handler" {
            let journal = PathBuf::from(std::env::var_os(raw::JOURNAL_ENV).unwrap());
            let output = journal.join("chronicle/20260101/phone_glow_2/120000_60/glow-0.gtext");
            assert!(raw::consume_for_output(&output, "depict").unwrap());
            raw::release_uncommitted_for_output_checked(&journal, &output, "depict", None, &|| {
                Ok(())
            })
            .unwrap();
            std::process::exit(69);
        }
        struct Handler(i32, bool);
        impl SenseExecutor for Handler {
            fn execute(
                &self,
                handler: &str,
                path: &Path,
                _: &solstone_core_sense::work::SegmentContext,
                attempt: Option<&work_retry::Attempt>,
                _: &AtomicBool,
            ) -> SenseJobResult {
                if self.1 {
                    let journal = path.ancestors().nth(5).unwrap();
                    let output = path.with_extension("gtext");
                    let context = raw::context_for_output(journal, &output, handler)
                        .unwrap()
                        .unwrap();
                    assert_eq!(Some(&context.attempt), attempt);
                    raw::consume_context(journal, &output, handler, &context).unwrap();
                    raw::release_uncommitted_for_output_checked(
                        journal,
                        &output,
                        handler,
                        attempt,
                        &|| Ok(()),
                    )
                    .unwrap();
                }
                SenseJobResult::Finished(self.0)
            }
        }
        for child in [false, true] {
            let root = fixture("local");
            let journal = root.path();
            let dir = solstone_core_segment::glow::fixture_frames(
                journal,
                &[("rear", 250, b"photo"), ("rear", 1250, b"other")],
            );
            for n in 0..2 {
                fs::write(
                    dir.join(format!("glow-{n}.gtext")),
                    serde_json::json!({
                        "raw":format!("glow-{n}.gframe"), "_solstone_processing":{
                            "schema":"solstone.processing.v1","handler":"depict","state":"failed",
                            "reason_code":"analysis_failed","attempts":3,"input_size":5
                        }
                    })
                    .to_string()
                        + "\n",
                )
                .unwrap();
            }
            let day = "20260101";
            let (_, _, segments) = solstone_core_system_health::scan_day(
                &solstone_core_system_health::FilesystemSegmentSource,
                journal,
                day,
                jiff::Timestamp::now(),
            )
            .unwrap();
            let segment = segments
                .iter()
                .find(|seg| seg.stream == "phone_glow_2")
                .unwrap();
            let discover = || {
                raw_retries(
                    journal,
                    day,
                    owner_today(journal),
                    segment,
                    None,
                    &[],
                    WorkPolicy::read(journal).unwrap(),
                    &BTreeSet::new(),
                    &mut false,
                    &mut BTreeMap::new(),
                    &mut Vec::new(),
                    &mut WorkInventory::default(),
                    &|| Ok(()),
                )
                .unwrap()
            };
            let tasks = discover();
            assert_eq!(tasks.len(), 2);
            let output = dir.join("glow-0.gtext");
            let unit = raw::unit_for_output(journal, &output, "depict").unwrap();
            work_retry::request(journal, &unit).unwrap();
            let tasks = discover();
            let grant = raw::context_for_output(journal, &output, "depict")
                .unwrap()
                .unwrap();
            let id = &grant.unit_id;
            let run = |handler: Option<Handler>| {
                let mut ctx = crate::context::ThinkContext::new(
                    journal,
                    day.into(),
                    journal.join("chronicle").join(day),
                    jiff::Timestamp::now().as_millisecond(),
                )
                .unwrap();
                if let Some(h) = handler {
                    ctx = ctx.with_sense_executor(Arc::new(h));
                }
                let mut log = crate::run_log::RunLogWriter::open(journal, day, "retry");
                crate::retry::run(
                    &ctx,
                    &mut log,
                    id,
                    &grant.attempt.cause,
                    &Default::default(),
                )
            };
            assert!(run(Some(Handler(0, false))).is_err());
            assert!(run(Some(Handler(69, false))).is_err());
            let queue = queue(journal);
            let (tx, rx) = mpsc::channel();
            let retry_id = id.clone();
            let (resume, wait) = mpsc::channel();
            let mut first = true;
            let worker = WorkDiscovery::with_reconciler(
                journal.into(),
                queue.clone(),
                false,
                move |root, q, stop| {
                    let mut backlog = reconcile_pass(root, q, stop, false)?;
                    let offered = backlog
                        .offered
                        .iter()
                        .any(|t| t.request.reference.ends_with(&retry_id));
                    tx.send((offered, backlog.explicit_due_ms)).unwrap();
                    if first {
                        first = false;
                        // Let the handler finish before entering rest. Shorten
                        // only the first scheduled wait in this test.
                        wait.recv_timeout(Duration::from_secs(10)).unwrap();
                        if backlog.explicit_due_ms.is_some() {
                            backlog.wake = Some(Instant::now());
                        }
                    }
                    Ok(backlog)
                },
            );
            worker.request();
            let (offered, first_due) = rx.recv_timeout(Duration::from_secs(10)).unwrap();
            assert!(offered && first_due.is_some());
            assert!(
                run((!child).then_some(Handler(69, true)))
                    .unwrap()
                    .deferred_exit
            );
            let mut record = work_retry::read(journal, id).unwrap().unwrap();
            let until = record.camera_retry_after_ms.unwrap();
            assert!(record.camera_resting(until - 1));
            assert!(!record.camera_resting(until));
            for _ in 0..4 {
                assert_eq!(discover().len(), 1);
                assert_eq!(
                    tasks
                        .iter()
                        .filter(|task| still_owed(journal, task, None, &|| Ok(())).unwrap())
                        .count(),
                    1
                );
            }
            // Advance this frame's deadline in the disposable journal.
            record.camera_retry_after_ms = Some(jiff::Timestamp::now().as_millisecond() + 1200);
            fs::write(
                journal.join("health/work-retry").join(format!("{id}.json")),
                serde_json::to_vec(&record).unwrap(),
            )
            .unwrap();
            resume.send(()).unwrap();
            assert_eq!(
                rx.recv_timeout(Duration::from_secs(10)).unwrap(),
                (false, record.camera_retry_after_ms)
            );
            assert!(rx.recv_timeout(Duration::from_secs(10)).unwrap().0);
            drop(worker);
            queue.shutdown();
            assert_eq!(discover().len(), 2);
            assert!(raw::waiting_context(journal, &output, "depict", &grant));
            assert!(run(Some(Handler(0, true))).is_err());
        }
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn glow_retries_discover_exhausted_camera_frames_and_spend_each_fix_once() {
        use solstone_core_system::work_retry::{self, DECLARED_FIXES};
        for lens in ["front", "rear"] {
            let root = fixture("local");
            let journal = root.path();
            let frame = solstone_core_segment::glow::fixture_camera(journal, lens, b"photo");
            let output = frame.with_extension("gtext");
            std::fs::write(
                &output,
                format!(
                    "{}\n",
                    serde_json::json!({
                        "raw":"glow-0.gframe", "_solstone_processing": {
                            "schema":"solstone.processing.v1", "handler":"depict", "state":"failed",
                            "reason_code":"analysis_failed", "attempts":3, "input_size":5
                        }
                    })
                ),
            )
            .unwrap();
            let day = "20260101";
            let (_, _, segments) = solstone_core_system_health::scan_day(
                &solstone_core_system_health::FilesystemSegmentSource,
                journal,
                day,
                jiff::Timestamp::now(),
            )
            .unwrap();
            let segment = segments
                .iter()
                .find(|seg| seg.stream == "phone_glow_2")
                .unwrap();
            let discover = || {
                let mut report = WorkInventory::default();
                let tasks = raw_retries(
                    journal,
                    day,
                    owner_today(journal),
                    segment,
                    None,
                    &[],
                    WorkPolicy::read(journal).unwrap(),
                    &BTreeSet::new(),
                    &mut false,
                    &mut BTreeMap::new(),
                    &mut Vec::new(),
                    &mut report,
                    &|| Ok(()),
                )
                .unwrap();
                assert!(report.unreadable.is_empty(), "{:?}", report.unreadable);
                tasks
            };
            let evidence = work_retry::raw::inspect_output(journal, &output)
                .unwrap()
                .unwrap();
            let id = evidence.unit.id().unwrap();
            assert!(work_retry::read(journal, &id).unwrap().is_none());
            assert_eq!(discover().len(), 1, "{lens}");
            if lens == "front" {
                // A journal that already spent the earlier front-camera fixes gets
                // one more attempt from each newer one.
                let held = || work_retry::read(journal, &id).unwrap().unwrap();
                let (unit, input) = (&evidence.unit, &evidence.input);
                for (next, cause) in [
                    ("glow-screens-in-scene", "fix:glow-front-observations"),
                    ("glow-faces-refused-at-start", "fix:glow-screens-in-scene"),
                ] {
                    let position = DECLARED_FIXES
                        .iter()
                        .position(|fix| fix.id == next)
                        .unwrap();
                    let earlier = &DECLARED_FIXES[..position];
                    let spent = held().permission(input, earlier).unwrap();
                    assert_eq!(spent.cause, cause);
                    work_retry::consume(journal, unit, &spent, "analysis_failed", input, earlier)
                        .unwrap();
                    work_retry::finish(journal, unit, &spent, Some("analysis_failed")).unwrap();
                    assert!(held().permission(input, earlier).is_none());
                    assert_eq!(discover().len(), 1);
                }
                assert_eq!(
                    held().permission(input, DECLARED_FIXES).unwrap().cause,
                    "fix:glow-faces-refused-at-start"
                );
            }
            let check = |unit: &Unit, input: &str, reason: &str, eligible: bool| {
                let id = unit.id().unwrap();
                work_retry::observe_held(journal, unit, reason, input).unwrap();
                let permission = || {
                    work_retry::read(journal, &id)
                        .unwrap()
                        .unwrap()
                        .permission(input, DECLARED_FIXES)
                };
                let grant = permission();
                assert_eq!(grant.is_some(), eligible);
                if let Some(grant) = grant {
                    work_retry::consume(journal, unit, &grant, reason, input, DECLARED_FIXES)
                        .unwrap();
                    work_retry::finish(journal, unit, &grant, Some(reason)).unwrap();
                    assert!(permission().is_none());
                }
            };
            check(&evidence.unit, &evidence.input, "analysis_failed", true);
            assert!(discover().is_empty());
            std::fs::remove_file(&frame).unwrap();
            assert!(discover().is_empty());
            for (stream, talent, eligible) in [
                ("phone_glow_2", "entities:detection", true),
                ("phone_glow_2", "screen", false),
                ("notes", "entities:detection", false),
            ] {
                check(
                    &Unit::Segment {
                        day: day.into(),
                        stream: stream.into(),
                        segment: segment.key.clone(),
                        direct: false,
                        talent: talent.into(),
                    },
                    "same",
                    "talent_stage_failed",
                    eligible,
                );
            }
            for (handler, output) in [("depict", "photo.jsonl"), ("transcribe", "glow-1.gtext")] {
                check(
                    &Unit::Raw {
                        day: day.into(),
                        stream: segment.stream.clone(),
                        segment: segment.key.clone(),
                        direct: false,
                        handler: handler.into(),
                        output: output.into(),
                    },
                    "same",
                    "analysis_failed",
                    false,
                );
            }
        }
    }

    #[test]
    fn native_readmissions_keep_today_owner_and_background_priority_and_spend() {
        use solstone_core_system::work_policy::ThinkingLane;
        let root = fixture("local");
        let today = daily_coverage::local_day(root.path(), jiff::Timestamp::now());
        let local = WorkPolicy {
            lane: ThinkingLane::Bundled,
            history_confirmed: false,
            backfill_paused: false,
        };
        let own_keys = WorkPolicy {
            lane: ThinkingLane::OwnKeys,
            history_confirmed: false,
            backfill_paused: false,
        };
        let confidential = WorkPolicy {
            lane: ThinkingLane::Confidential,
            history_confirmed: false,
            backfill_paused: false,
        };
        let mut selected = Vec::new();
        for (day, expected) in [
            (today.as_str(), WorkBand::Now),
            ("19990101", WorkBand::Completing),
        ] {
            let directory = root
                .path()
                .join("chronicle")
                .join(day)
                .join("notes/120000_60");
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(directory.join("audio.wav"), "changed source").unwrap();
            std::fs::write(directory.join("audio.jsonl"), format!("{}\n", serde_json::json!({
                "raw":"audio.wav", "_solstone_processing": {
                    "schema":"solstone.processing.v1",
                    "handler":"transcribe", "state":"failed", "reason_code":"analysis_failed", "attempts":3,
                    "input_sha256":"a".repeat(64)
                }
            }))).unwrap();
            let (_, _, segments) = solstone_core_system_health::scan_day(
                &solstone_core_system_health::FilesystemSegmentSource,
                root.path(),
                day,
                jiff::Timestamp::now(),
            )
            .unwrap();
            assert_eq!(segments.len(), 1);
            let mut report = WorkInventory::default();
            let tasks = raw_retries(
                root.path(),
                day,
                owner_today(root.path()),
                &segments[0],
                None,
                &[],
                local,
                &BTreeSet::new(),
                &mut false,
                &mut BTreeMap::new(),
                &mut Vec::new(),
                &mut report,
                &|| Ok(()),
            )
            .unwrap();
            assert_eq!(tasks.len(), 1);
            assert_eq!(tasks[0].request.priority.unwrap().band, expected);
            selected.extend(tasks);
            if day != today {
                let mut report = WorkInventory::default();
                assert!(
                    raw_retries(
                        root.path(),
                        day,
                        owner_today(root.path()),
                        &segments[0],
                        None,
                        &[],
                        own_keys,
                        &BTreeSet::new(),
                        &mut false,
                        &mut BTreeMap::new(),
                        &mut Vec::new(),
                        &mut report,
                        &|| Ok(())
                    )
                    .unwrap()
                    .is_empty()
                );
                assert_eq!(report.bands[4].permission_held, 1);
                let mut report = WorkInventory::default();
                let tasks = raw_retries(
                    root.path(),
                    day,
                    owner_today(root.path()),
                    &segments[0],
                    None,
                    &[],
                    confidential,
                    &BTreeSet::new(),
                    &mut false,
                    &mut BTreeMap::new(),
                    &mut Vec::new(),
                    &mut report,
                    &|| Ok(()),
                )
                .unwrap();
                assert_eq!(tasks.len(), 1);
                assert_eq!(tasks[0].request.priority.unwrap().band, expected);
                assert_eq!(report.bands[4].permission_held, 0);
                let intent = work_intent::register(root.path(), day, false).unwrap();
                let tasks = raw_retries(
                    root.path(),
                    day,
                    owner_today(root.path()),
                    &segments[0],
                    Some(&intent),
                    &[],
                    own_keys,
                    &BTreeSet::new(),
                    &mut false,
                    &mut BTreeMap::new(),
                    &mut Vec::new(),
                    &mut WorkInventory::default(),
                    &|| Ok(()),
                )
                .unwrap();
                assert_eq!(tasks.len(), 1);
                assert_eq!(tasks[0].request.priority.unwrap().band, WorkBand::Waiting);
                selected.extend(tasks);
            }
        }
        let mut ranked = Vec::new();
        retain_best(&mut ranked, selected, &FailedDayRequests::default());
        assert_eq!(
            ranked
                .iter()
                .map(|task| task.request.priority.unwrap().band)
                .collect::<Vec<_>>(),
            [WorkBand::Now, WorkBand::Waiting, WorkBand::Completing]
        );
    }

    #[test]
    fn discovery_reaches_old_segments_and_never_queues_their_day_first() {
        let root = fixture("local");
        for day in [
            "19990101", "20000101", "20010101", "20020101", "20030101", "20040101",
        ] {
            segment(root.path(), day, "120000_60");
        }
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.days_total, 6);
        assert_eq!(report.days_inspected, 6);
        assert_eq!(report.oldest_day.as_deref(), Some("19990101"));
        assert_eq!(report.bands[4].segments_owed, 6);
        // The queue holds the whole ranking, the oldest segment included.
        assert_eq!(queue.discovered_len(), 6);
        assert!(queue.contains_reference("supervisor-work-20040101-notes-120000_60"));
        assert!(queue.contains_reference("supervisor-work-19990101-notes-120000_60"));
        assert!(!queue.contains_reference("supervisor-work-20040101-daily"));
    }

    #[test]
    fn a_day_holding_only_calendar_notes_owes_no_work() {
        let root = fixture("local");
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join("streams/phone_calendar.json"),
            r#"{"name":"phone_calendar","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"calendar"}"#,
        )
        .unwrap();
        let notes = root
            .path()
            .join("chronicle/19990101/phone_calendar/094000_300");
        std::fs::create_dir_all(&notes).unwrap();
        std::fs::write(
            notes.join(format!("calendar_{}.jsonl", "a".repeat(64))),
            "{}\n",
        )
        .unwrap();
        // The twin: an ordinary capture day still owes its work.
        segment(root.path(), "20000101", "120000_60");
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.days_total, 1);
        assert_eq!(report.oldest_day.as_deref(), Some("20000101"));
        assert!(queue.contains_reference("supervisor-work-20000101-notes-120000_60"));
        assert!(!queue.contains_reference("supervisor-work-19990101-daily"));
    }

    #[test]
    fn a_vaults_old_notes_take_the_import_place_on_the_ladder() {
        let root = fixture("local");
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join("streams/mac_obsidian.json"),
            r#"{"name":"mac_obsidian","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"obsidian"}"#,
        )
        .unwrap();
        let notes = root
            .path()
            .join("chronicle/19990101/mac_obsidian/094000_300");
        std::fs::create_dir_all(&notes).unwrap();
        std::fs::write(
            notes.join("note_transcript.md"),
            "## a\nSource: a.md\n\nwords\n",
        )
        .unwrap();
        let (mut report, _queue) = inventory_after_a_pass(root.path());
        let import = report.band(WorkBand::Import).segments_owed
            + report.band(WorkBand::Import).segments_complete;
        assert!(import > 0, "{report:?}");
        let completing = report.band(WorkBand::Completing).segments_owed;
        assert_eq!(completing, 0, "{report:?}");
    }

    #[test]
    fn screenshots_from_before_today_take_the_import_place_on_the_ladder() {
        let root = fixture("local");
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join("streams/phone_screenshots.json"),
            r#"{"name":"phone_screenshots","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"screenshots"}"#,
        )
        .unwrap();
        let shot = root
            .path()
            .join("chronicle/19990101/phone_screenshots/094000_1");
        std::fs::create_dir_all(&shot).unwrap();
        std::fs::write(shot.join("screenshot_screen.png"), b"png").unwrap();
        let (mut report, _queue) = inventory_after_a_pass(root.path());
        let import = report.band(WorkBand::Import).segments_owed
            + report.band(WorkBand::Import).segments_complete;
        assert!(import > 0, "{report:?}");
        let completing = report.band(WorkBand::Completing).segments_owed;
        assert_eq!(completing, 0, "{report:?}");
    }

    /// A body window as the real writer leaves it, with a chosen facet.
    fn body_window(root: &Path, day: &str, key: &str) {
        let dir = root
            .join("chronicle")
            .join(day)
            .join("import.apple_health")
            .join(key);
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        std::fs::write(dir.join("body.jsonl"), "{}\n").unwrap();
        std::fs::write(dir.join("body.jsonl.lock"), "").unwrap();
        std::fs::write(dir.join("stream.json"), "{}").unwrap();
        std::fs::write(dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    }

    fn inventory_after_a_pass(
        root: &Path,
    ) -> (
        solstone_core_system::work_inventory::WorkInventory,
        TaskQueue,
    ) {
        let queue = queue(root);
        reconcile(root, &queue, &AtomicBool::new(false)).unwrap();
        (
            solstone_core_system::work_inventory::read(root)
                .unwrap()
                .unwrap(),
            queue,
        )
    }

    #[test]
    fn history_is_read_once_when_a_pass_has_none_of_it_left_to_hand_over() {
        let root = fixture("local");
        body_window(root.path(), "19990101", "063000_300");
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join("streams/phone_screenshots.json"),
            r#"{"name":"phone_screenshots","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"screenshots"}"#,
        )
        .unwrap();
        let older_day = |day: &str| {
            let shot = root
                .path()
                .join("chronicle")
                .join(day)
                .join("phone_screenshots/094000_1");
            std::fs::create_dir_all(&shot).unwrap();
            std::fs::write(shot.join("screenshot_screen.png"), b"png").unwrap();
        };
        let stamp = root.path().join("awareness/backfill_span_state.json");
        let queue = queue(root.path());
        let stopped = AtomicBool::new(false);
        let reads = || crate::segment::SPAN_READS.with(|reads| reads.get());
        let before = reads();
        // What the worker does after each of its passes.
        let pass = |walk: &mut HistoryWalk| {
            let backlog = reconcile_pass(root.path(), &queue, &stopped, false).unwrap();
            walk.after_pass(root.path(), &backlog, &|| false);
            backlog.history.unwrap().left
        };

        // A walk with an older day still to do reads nothing, however many
        // passes find it so.
        older_day("19990102");
        let mut walk = HistoryWalk::default();
        for _ in 0..2 {
            assert!(pass(&mut walk));
            assert_eq!(reads(), before);
            assert!(!stamp.exists());
        }

        // A journal stopped there remembers nothing of the walk. Started
        // again with its last day done (here, gone), the first pass to find
        // none left reads all of history, once, and later passes not again.
        std::fs::remove_dir_all(root.path().join("chronicle/19990102")).unwrap();

        // A stop that lands while history is being read: the read is given
        // up part way and stamps nothing, so the next start makes it again.
        let asked = std::cell::Cell::new(0);
        let backlog = reconcile_pass(root.path(), &queue, &stopped, false).unwrap();
        HistoryWalk::default().after_pass(root.path(), &backlog, &|| {
            asked.set(asked.get() + 1);
            asked.get() > 1
        });
        assert_eq!(reads(), before + 1);
        assert!(!stamp.exists());
        // Asked before the read, at its first day, after it, and by the walk:
        // it went no further than that day.
        assert_eq!(asked.get(), 4);
        let before = reads();

        let mut walk = HistoryWalk::default();
        for _ in 0..3 {
            assert!(!pass(&mut walk));
            assert_eq!(reads(), before + 1);
            assert!(stamp.exists());
        }

        // A day that arrives alone later: nothing while it is still to do,
        // one read on the pass after it.
        older_day("19990103");
        assert!(pass(&mut walk));
        assert_eq!(reads(), before + 1);
        std::fs::remove_dir_all(root.path().join("chronicle/19990103")).unwrap();
        body_window(root.path(), "19990104", "063000_300");
        for _ in 0..2 {
            assert!(!pass(&mut walk));
            assert_eq!(reads(), before + 2);
        }
    }

    #[test]
    fn a_walk_ends_once_and_work_finished_between_passes_ends_one_too() {
        let found = |left, finished| Some(HistoryWork { left, finished });
        let mut walk = HistoryWalk::default();
        // A pass that could not inspect every day says nothing either way.
        assert!(!walk.ended(None));
        // After a start, the first pass with none left ends whatever walk
        // was under way before it.
        assert!(walk.ended(found(false, 4)));
        assert!(!walk.ended(found(false, 4)));
        // A day worked start to finish between two passes was never seen
        // still to do; the pass counts more work finished.
        assert!(walk.ended(found(false, 6)));
        assert!(!walk.ended(found(false, 6)));
        // A walk in progress ends on the first pass that finds none left.
        assert!(!walk.ended(found(true, 6)));
        assert!(!walk.ended(None));
        assert!(!walk.ended(found(true, 9)));
        assert!(walk.ended(found(false, 12)));
        assert!(!walk.ended(found(false, 12)));
    }

    #[test]
    fn a_day_holding_only_body_windows_owes_nothing_at_any_age() {
        let root = fixture("local");
        let today = solstone_core_time::day_key(jiff::ZonedDateTime::now().date());
        for day in ["19990101", today.as_str()] {
            body_window(root.path(), day, "063000_300");
            body_window(root.path(), day, "063500_300");
        }
        // A tombstoned window doesn't flip the day.
        let deleted = root
            .path()
            .join("chronicle/19990101/import.apple_health/064000_300");
        std::fs::create_dir_all(&deleted).unwrap();
        std::fs::write(
            deleted.join("tombstone.json"),
            r#"{"manifest":["chronicle/19990101/import.apple_health/064000_300/body.jsonl"]}"#,
        )
        .unwrap();
        let (report, queue) = inventory_after_a_pass(root.path());
        assert_eq!(report.days_total, 0);
        assert_eq!(report.oldest_day, None);
        assert!(report.bands.iter().all(|band| band.segments_owed == 0));
        assert!(!queue.contains_reference("supervisor-work-19990101-daily"));
        assert!(!queue.contains_reference("supervisor-work-19990101-notes-063000_300"));
    }

    #[test]
    fn deleting_an_older_card_leaves_its_day_owed() {
        let root = fixture("local");
        let card = root
            .path()
            .join("chronicle/20000101/import.apple_health/000000_300");
        std::fs::create_dir_all(&card).unwrap();
        std::fs::write(
            card.join("tombstone.json"),
            r#"{"manifest":["chronicle/20000101/import.apple_health/000000_300/day_summary_transcript.md"]}"#,
        )
        .unwrap();
        let (report, _) = inventory_after_a_pass(root.path());
        assert_eq!(report.days_total, 1);
        assert!(report.bands.iter().any(|band| band.daily_units_owed > 0));
    }

    #[test]
    fn body_windows_beside_real_segments_change_nothing_a_pass_decides() {
        let without = fixture("local");
        segment(without.path(), "20000101", "120000_60");
        let with = fixture("local");
        segment(with.path(), "20000101", "120000_60");
        body_window(with.path(), "20000101", "063000_300");
        body_window(with.path(), "20000101", "120000_300");

        let (plain, plain_queue) = inventory_after_a_pass(without.path());
        let (beside, beside_queue) = inventory_after_a_pass(with.path());
        assert_eq!(beside.days_total, plain.days_total);
        for (left, right) in plain.bands.iter().zip(&beside.bands) {
            assert_eq!(left.segments_owed, right.segments_owed);
            assert_eq!(left.segments_complete, right.segments_complete);
        }
        for queue in [&plain_queue, &beside_queue] {
            assert!(queue.contains_reference("supervisor-work-20000101-notes-120000_60"));
        }
        assert!(!beside_queue.contains_reference("supervisor-work-20000101-notes-063000_300"));
    }

    #[test]
    fn other_importers_records_and_oversized_capture_rows_leave_the_inventory_complete() {
        let root = fixture("local");
        segment(root.path(), "19990101", "120000_60");
        // A captured page whose first row is longer than any processing header.
        let row = serde_json::json!({"text": "x".repeat(64 * 1024)});
        std::fs::write(
            root.path()
                .join("chronicle/19990101/notes/120000_60/browser_mail-example-com.jsonl"),
            format!("{row}\n"),
        )
        .unwrap();
        let import = root.path().join("imports/19990101_120000");
        std::fs::create_dir_all(&import).unwrap();
        std::fs::write(
            import.join("imported.json"),
            serde_json::json!({
                "processed_timestamp": "19990101_120000",
                "target_day": "19990101",
                "segments": ["120000_60"]
            })
            .to_string(),
        )
        .unwrap();
        reconcile(root.path(), &queue(root.path()), &AtomicBool::new(false)).unwrap();
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert!(report.unreadable.is_empty(), "{:?}", report.unreadable);
        assert_eq!(report.days_inspected, report.days_total);
        assert!(report.complete);
    }

    #[test]
    fn historical_activity_retries_share_the_bound_and_survive_a_malformed_sibling() {
        use sha2::{Digest, Sha256};
        let root = fixture("local");
        let directory = root.path().join("health/activity-work");
        std::fs::create_dir_all(&directory).unwrap();
        for day in [
            "19990101", "20000101", "20010101", "20020101", "20030101", "20040101",
        ] {
            let identity = crate::ActivityRetry {
                day: day.into(),
                facet: "work".into(),
                activity: "reading_090000".into(),
            };
            let path = directory.join(format!(
                "{:x}.json",
                Sha256::digest(serde_json::to_vec(&identity).unwrap())
            ));
            std::fs::write(path, serde_json::json!({"version":1,"identity":identity,"input_hash":"fixture","remaining":["participation"],"uses":{},"attempts":1,"next_attempt_ms":0}).to_string()).unwrap();
        }
        std::fs::write(directory.join("broken.json"), "{").unwrap();
        let queue = queue(root.path());
        for _ in 0..3 {
            let backlog =
                reconcile_pass(root.path(), &queue, &AtomicBool::new(false), false).unwrap();
            // Six never-made dailies, then the six old activity retries.
            assert_eq!(queue.discovered_len(), 12);
            let bands = backlog
                .offered
                .iter()
                .map(|task| task.request.priority.unwrap().band)
                .collect::<Vec<_>>();
            assert!(bands.is_sorted(), "{bands:?}");
            let report = solstone_core_system::work_inventory::read(root.path())
                .unwrap()
                .unwrap();
            assert!(!report.complete);
            assert!(
                report
                    .unreadable
                    .iter()
                    .any(|error| error.contains("broken.json"))
            );
            assert_eq!(report.bands[5].activities_owed, 6);
            // Never-made daily outputs now precede these old activity retries.
            assert!(report.bands[4].daily_units_owed > 0);
            assert!(queue.contains_reference("supervisor-work-20040101-daily"));
            assert_eq!(bands.last(), Some(&WorkBand::Remake));
        }
        work_intent::register(root.path(), "19990101", false).unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(
            queue.any_reference(|reference| reference.starts_with("supervisor-activity-19990101-"))
        );
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.bands[1].activities_owed, 1);
        assert_eq!(queue.discovered_len(), 12);
        work_intent::stop_rebuilds(root.path()).unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(
            !queue
                .any_reference(|reference| reference.starts_with("supervisor-activity-19990101-"))
        );
    }

    #[test]
    fn owner_request_replaces_old_waiting_work_and_own_key_history_waits_for_confirmation() {
        let root = fixture("openai");
        segment(root.path(), "19990101", "120000_60");
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert_eq!(
            queue
                .collect_queue_counts()
                .get("pending")
                .copied()
                .unwrap_or(0),
            0
        );
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.bands[4].permission_held, 1);
        work_intent::register(root.path(), "19990101", false).unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference("supervisor-work-19990101-notes-120000_60"));
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.bands[1].segments_owed, 1);
        assert_eq!(report.bands[4].segments_owed, 0);
    }

    #[test]
    fn claimed_from_scratch_is_visible_and_shutdown_prevents_admission() {
        let root = fixture("local");
        segment(root.path(), "19990101", "120000_60");
        let intent = work_intent::register(root.path(), "19990101", true).unwrap();
        // The run is live: it holds its claim's lease.
        let _lease = work_intent::claim_from_scratch(root.path(), "19990101", &intent.id).unwrap();
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert!(
            report
                .holds
                .iter()
                .any(|hold| hold.reason == "interrupted_from_scratch")
        );
        assert_eq!(
            queue
                .collect_queue_counts()
                .get("pending")
                .copied()
                .unwrap_or(0),
            0
        );
        work_intent::register(root.path(), "19990101", true).unwrap();
        assert_eq!(
            reconcile(root.path(), &queue, &AtomicBool::new(true)).unwrap_err(),
            "work discovery stopped"
        );
        assert_eq!(
            queue
                .collect_queue_counts()
                .get("pending")
                .copied()
                .unwrap_or(0),
            0
        );
    }

    #[test]
    fn a_listed_evernote_note_from_today_takes_the_import_place() {
        use solstone_core_import::publish::*;
        let root = fixture("local");
        let today = solstone_core_time::day_key(
            jiff::Timestamp::now()
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .date(),
        );
        let notes = root
            .path()
            .join("chronicle")
            .join(&today)
            .join("import.evernote")
            .join("120000_300");
        std::fs::create_dir_all(&notes).unwrap();
        std::fs::write(
            notes.join("note_transcript.md"),
            "## a\nSource: a.md\n\nwords\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join("streams/import.evernote.json"),
            r#"{"name":"import.evernote","kind":"import","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"source":"evernote"}"#,
        )
        .unwrap();
        assert!(!solstone_core_segment::is_obsidian_stream(
            root.path(),
            "import.evernote"
        ));
        let directory = root.path().join("imports/fixture");
        std::fs::create_dir_all(&directory).unwrap();
        let record = PublicationRecord {
            schema: PUBLICATION_SCHEMA.into(),
            status: PublicationStatus::Success,
            segments: vec![SegmentPublicationOutcome {
                day: today.clone(),
                stream: "import.evernote".into(),
                segment: "120000_300".into(),
                outcome: SegmentBindingOutcome::Bound {
                    prev_day: None,
                    prev_segment: None,
                    seq: 1,
                },
                body_only: false,
            }],
            indexing: IndexPublicationOutcomes::default(),
            day_markers: Vec::new(),
        };
        write_publication_record(Some(&directory), &record).unwrap();
        let (mut report, _) = inventory_after_a_pass(root.path());
        let import = report.band(WorkBand::Import).segments_owed
            + report.band(WorkBand::Import).segments_complete;
        assert!(import > 0, "{report:?}");
    }

    #[test]
    fn an_old_evernote_note_is_not_obsidian_history() {
        let root = fixture("local");
        let notes = root
            .path()
            .join("chronicle/19990101/import.evernote/094000_300");
        std::fs::create_dir_all(&notes).unwrap();
        std::fs::write(
            notes.join("note_transcript.md"),
            "## a\nSource: a.md\n\nwords\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join("streams/import.evernote.json"),
            r#"{"name":"import.evernote","kind":"import","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"source":"evernote"}"#,
        )
        .unwrap();
        let (mut report, _) = inventory_after_a_pass(root.path());
        let import = report.band(WorkBand::Import).segments_owed
            + report.band(WorkBand::Import).segments_complete;
        assert_eq!(import, 0, "{report:?}");
    }

    #[test]
    fn import_priority_does_not_authorize_an_unrelated_segment_on_the_same_day() {
        use solstone_core_import::publish::*;
        let root = fixture("openai");
        let day = "19990101";
        segment(root.path(), day, "120000_60");
        segment(root.path(), day, "130000_60");
        let directory = root.path().join("imports/fixture");
        std::fs::create_dir_all(&directory).unwrap();
        let record = PublicationRecord {
            schema: PUBLICATION_SCHEMA.into(),
            status: PublicationStatus::Success,
            segments: vec![SegmentPublicationOutcome {
                day: day.into(),
                stream: "notes".into(),
                segment: "120000_60".into(),
                outcome: SegmentBindingOutcome::Bound {
                    prev_day: None,
                    prev_segment: None,
                    seq: 1,
                },
                body_only: false,
            }],
            indexing: IndexPublicationOutcomes::default(),
            day_markers: Vec::new(),
        };
        write_publication_record(Some(&directory), &record).unwrap();
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference("supervisor-work-19990101-notes-120000_60"));
        assert!(!queue.contains_reference("supervisor-work-19990101-notes-130000_60"));
        assert!(!queue.contains_reference("supervisor-work-19990101-daily"));
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.bands[3].segments_owed, 1);
        assert_eq!(report.bands[4].permission_held, 1);
    }

    /// Record transcribed segments as thought, after their input, the way an
    /// earlier version did: no publication receipt beside their outputs.
    fn thought_without_receipt(root: &Path, day: &str, keys: &[&str]) {
        use solstone_core_journal_io::{
            JournalRoot,
            operational_log::{OplogFormat, create_oplog_at},
        };
        use std::io::Write;
        let mut log = create_oplog_at(
            JournalRoot::open(root).unwrap(),
            "think",
            "segment",
            OplogFormat::Jsonl,
            &solstone_core_time::at_offset(
                solstone_core_time::parse_day(day)
                    .unwrap()
                    .at(12, 0, 0, 0)
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .unwrap()
                    .timestamp(),
                jiff::tz::Offset::UTC,
            ),
        )
        .unwrap();
        let sensed = jiff::Timestamp::now().as_millisecond() + 3_600_000;
        for key in keys {
            segment(root, day, key);
            std::fs::write(
                root.join("chronicle")
                    .join(day)
                    .join("notes")
                    .join(key)
                    .join("audio.jsonl"),
                "{\"start\":\"00:00:01\",\"text\":\"A meeting about a garden.\"}\n",
            )
            .unwrap();
            let row = serde_json::json!({"event":"sense.complete","ts":sensed,"mode":"segment","stream":"notes","segment":key,"density":"idle"});
            writeln!(log, "{row}").unwrap();
        }
    }

    #[test]
    fn refused_daily_execution_does_not_suppress_existing_segment_publication_recovery() {
        let root = fixture("local");
        let day = "19990101";
        thought_without_receipt(root.path(), day, &["120000_60"]);
        let queue = TaskQueue::with_callable_worker_and_admission(
            TaskQueueOptions {
                #[cfg(windows)]
                read_file_grants: Vec::new(),
                journal_root: root.path().to_path_buf(),
                cap_resolver: Arc::new(solstone_core_system::cap::DefaultCapResolver::default()),
                process_state_probe: Arc::new(NoProcesses),
                queue_sink: None,
                process_sink: None,
                ready: false,
                before_deadline_commit: None,
                child_environment: BTreeMap::new(),
                task_binary: None,
            },
            Arc::new(|_, _| panic!("unready planning control cannot execute")),
            Arc::new(|args| !args.iter().any(|arg| arg == "--daily-only")),
            None,
        );
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(!queue.contains_reference("supervisor-work-19990101-daily"));
        assert!(
            queue.contains_reference("supervisor-work-19990101-notes-120000_60"),
            "held daily work must leave segment publication independently recoverable"
        );
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert!(
            report.bands.iter().any(|band| band.daily_units_owed > 0),
            "daily remains owed"
        );
    }

    /// A Strava tile holding a stray file the body-only test rejects, on a day
    /// with capture, published by an import as owing thinking: the day's
    /// daily work is queued as it is without the tile, nothing is sent for the
    /// tile, and the import's request is retired rather than left owed.
    #[test]
    fn a_strava_tile_the_body_only_test_rejects_neither_runs_nor_holds_its_day() {
        use solstone_core_import::publish::*;
        for stray in ["workout (1).json", "notes.md"] {
            let root = fixture("local");
            let day = "19990101";
            thought_without_receipt(root.path(), day, &["120000_60"]);
            let tile = root
                .path()
                .join("chronicle")
                .join(day)
                .join("import.strava/070000_300");
            std::fs::create_dir_all(&tile).unwrap();
            for file in ["workout.json", "stream.json", stray] {
                std::fs::write(tile.join(file), "{}\n").unwrap();
            }
            let directory = root.path().join("imports/strava");
            std::fs::create_dir_all(&directory).unwrap();
            let record = PublicationRecord {
                schema: PUBLICATION_SCHEMA.into(),
                status: PublicationStatus::Success,
                segments: vec![SegmentPublicationOutcome {
                    day: day.into(),
                    stream: "import.strava".into(),
                    segment: "070000_300".into(),
                    outcome: SegmentBindingOutcome::Bound {
                        prev_day: None,
                        prev_segment: None,
                        seq: 1,
                    },
                    body_only: false,
                }],
                indexing: IndexPublicationOutcomes::default(),
                day_markers: Vec::new(),
            };
            write_publication_record(Some(&directory), &record).unwrap();

            let queue = queue(root.path());
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();

            assert!(
                queue.contains_reference("supervisor-work-19990101-daily"),
                "{stray}"
            );
            assert!(
                !queue.any_reference(|reference: &str| reference.contains("import.strava")),
                "{stray}"
            );
            assert!(
                solstone_core_import::thinking::read(root.path())
                    .unwrap()
                    .imports
                    .is_empty(),
                "{stray}"
            );
        }
    }

    #[test]
    fn torn_oplog_does_not_hide_historical_daily_work() {
        use solstone_core_journal_io::{
            JournalRoot,
            operational_log::{OplogFormat, create_oplog_at},
        };
        use std::io::Write;

        let day = "19990101";
        for terminated in [false, true] {
            let root = fixture("local");
            thought_without_receipt(root.path(), day, &["090000_60"]);
            let opened = jiff::civil::date(1999, 1, 1)
                .at(13, 0, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap();
            let mut log = create_oplog_at(
                JournalRoot::open(root.path()).unwrap(),
                "think",
                "segment",
                OplogFormat::Jsonl,
                &opened,
            )
            .unwrap();
            log.write_all(&[0; 2817]).unwrap();
            if terminated {
                log.write_all(b"\n").unwrap();
            }
            drop(log);

            let queue = queue(root.path());
            let pass = reconcile_pass(root.path(), &queue, &AtomicBool::new(false), false).unwrap();
            let report = solstone_core_system::work_inventory::read(root.path())
                .unwrap()
                .unwrap();
            let reference = "supervisor-work-19990101-daily";
            if terminated {
                assert!(report.unreadable.iter().any(|reason| reason.contains(day)));
                assert!(!queue.contains_reference(reference));
                continue;
            }
            assert!(report.unreadable.is_empty(), "{:?}", report.unreadable);
            assert!(report.history.unwrap().daily_units_owed > 0);
            assert!(queue.contains_reference(reference));
            assert!(pass.offered.iter().any(|task| {
                task.request.reference == reference
                    && task
                        .request
                        .cmd
                        .as_wire()
                        .iter()
                        .any(|arg| arg == "--daily-only")
            }));
        }
    }

    /// Segments thought before their publication was recorded must not hold
    /// their day's close behind one repair each: the daily work that closes
    /// the day is queued in the first pass, and publishes them itself.
    #[test]
    fn a_thought_day_without_publication_receipts_is_closed_in_the_first_pass() {
        let root = fixture("local");
        let day = "19990101";
        let keys = [
            "090000_60",
            "100000_60",
            "110000_60",
            "120000_60",
            "130000_60",
            "140000_60",
        ];
        thought_without_receipt(root.path(), day, &keys);
        // Every segment is sensed and thought on its current input.
        let (_, _, segments) = solstone_core_system_health::scan_day(
            &solstone_core_system_health::FilesystemSegmentSource,
            root.path(),
            day,
            jiff::Timestamp::now(),
        )
        .unwrap();
        let progress = solstone_core_system_health::read_segment_progress(
            &solstone_core_system_health::FilesystemHealthLogSource::new(root.path()),
            day,
        )
        .unwrap()
        .value;
        assert_eq!(segments.len(), keys.len());
        for segment in &segments {
            let directory = root
                .path()
                .join("chronicle")
                .join(day)
                .join("notes")
                .join(&segment.key);
            assert!(solstone_core_system_health::segment_fully_sensed(
                &segment.data_state
            ));
            assert!(solstone_core_system_health::segment_thinking_is_current(
                solstone_core_system_health::lookup_segment_progress(
                    &progress,
                    "notes",
                    &segment.key
                ),
                solstone_core_system_health::newest_segment_input_ms(&directory).unwrap(),
            ));
        }
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference("supervisor-work-19990101-daily"));
        let repairs = |reference: &str| reference.starts_with("supervisor-work-19990101-notes-");
        assert!(!queue.any_reference(repairs));
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.bands[4].segments_owed, keys.len() as u64);
        assert!(
            !report
                .holds
                .iter()
                .any(|hold| hold.reason == "segment_prerequisites")
        );
    }

    /// Imported work used to reach the queue only when a pass had walked every
    /// day, and an import on an old day was found only near the walk's end.
    #[test]
    fn a_pass_reaches_imported_days_right_after_the_newest_week_and_asked_days() {
        let days = [
            "20240101", "20250301", "20250415", "20251120", "20251124", "20251125", "20251130",
            "20251201", "20251202",
        ]
        .into_iter()
        .map(|day| (day.to_owned(), PathBuf::from(day)))
        .collect::<BTreeMap<_, _>>();
        let asked = ["20250415".to_owned(), "19990101".to_owned()];
        let front = front_days(&days, "20251201", &asked);
        assert_eq!(
            front.iter().map(String::as_str).collect::<Vec<_>>(),
            [
                "20250415", "20251124", "20251125", "20251130", "20251201", "20251202"
            ]
        );
        let imported = [
            "20240101".to_owned(),
            "20251124".to_owned(),
            "20250301".to_owned(),
        ];
        assert_eq!(
            Vec::from(inspection_order(&days, &front, &imported)),
            [
                "20251202", "20251201", "20251130", "20251125", "20251124", "20250415", "20250301",
                "20240101", "20251120",
            ]
        );
        assert_eq!(
            Vec::from(inspection_order(&days, &BTreeSet::new(), &[])),
            days.keys().rev().cloned().collect::<Vec<_>>()
        );

        let priority = |band| {
            Some(WorkPriority {
                band,
                source_time: 0,
            })
        };
        for band in [WorkBand::Now, WorkBand::Waiting, WorkBand::Recent] {
            assert!(handed_over_early(priority(band), false), "{band:?}");
        }
        assert!(!handed_over_early(priority(WorkBand::Import), false));
        assert!(handed_over_early(priority(WorkBand::Import), true));
        for band in [WorkBand::Completing, WorkBand::Remake] {
            assert!(!handed_over_early(priority(band), true), "{band:?}");
        }
        assert!(!handed_over_early(None, true));

        // The newest week ends where priority's recent band does.
        let today = solstone_core_time::parse_day("20251201").unwrap();
        let segment_on = |day: &str| {
            ["think", "--day", day, "--segment", "090000_60"]
                .map(str::to_owned)
                .to_vec()
        };
        assert_eq!(
            solstone_core_system::priority::classify(&segment_on("20251124"), today).band,
            WorkBand::Recent
        );
        assert!(
            solstone_core_system::priority::classify(&segment_on("20251123"), today).band
                > WorkBand::Recent
        );
        assert!(front_days(&days, "20251201", &[]).contains("20251124"));
    }

    /// Imported work used to reach the queue only when the pass ended, after
    /// a walk over every day newest first. A pass now inspects the newest
    /// week and the owner's days first, then the days an import owes, then
    /// the rest, and hands imported work over once that front is inspected.
    #[test]
    fn a_pass_inspects_the_front_then_imported_days_and_hands_imports_over_after_the_front() {
        use solstone_core_import::publish::{
            IndexPublicationOutcomes, PUBLICATION_SCHEMA, PublicationRecord, PublicationStatus,
            SegmentBindingOutcome, SegmentPublicationOutcome, write_publication_record,
        };
        let root = fixture("local");
        let today = jiff::Timestamp::now()
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .date();
        let ago = |days: i64| {
            solstone_core_time::day_key(today.checked_sub(jiff::Span::new().days(days)).unwrap())
        };
        let (recent_import, recent) = (ago(1), ago(5));
        let (asked, old_import) = ("19990101".to_owned(), "19990601".to_owned());
        let day_asked = "19990301".to_owned();
        let history = ["20000101", "20000201", "20000301"].map(str::to_owned);
        for day in [&recent_import, &recent, &asked, &day_asked, &old_import]
            .into_iter()
            .chain(&history)
        {
            segment(root.path(), day, "090000_60");
        }
        // The owner asked to retry held work on the oldest day.
        let sensed = root
            .path()
            .join("chronicle")
            .join(&asked)
            .join("notes/090000_60/talents");
        std::fs::create_dir_all(&sensed).unwrap();
        std::fs::write(sensed.join("sense.json"), "{}").unwrap();
        let unit = Unit::Segment {
            day: asked.clone(),
            stream: "notes".into(),
            segment: "090000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let input = work_retry::input::current(root.path(), &unit).unwrap();
        work_retry::observe_held(root.path(), &unit, "send_failed", &input).unwrap();
        work_retry::request(root.path(), &unit).unwrap();
        // The owner asked about another old day.
        solstone_core_system::owner_ask::record(root.path(), &day_asked, &[], true, 1).unwrap();
        // One import owes a recent day and an old one.
        let directory = root.path().join("imports/fixture");
        std::fs::create_dir_all(&directory).unwrap();
        let bound = |day: &String| SegmentPublicationOutcome {
            day: day.clone(),
            stream: "notes".into(),
            segment: "090000_60".into(),
            outcome: SegmentBindingOutcome::Bound {
                prev_day: None,
                prev_segment: None,
                seq: 1,
            },
            body_only: false,
        };
        let record = PublicationRecord {
            schema: PUBLICATION_SCHEMA.into(),
            status: PublicationStatus::Success,
            segments: vec![bound(&recent_import), bound(&old_import)],
            indexing: IndexPublicationOutcomes::default(),
            day_markers: Vec::new(),
        };
        write_publication_record(Some(&directory), &record).unwrap();

        let queue = queue(root.path());
        let imported = format!("supervisor-work-{recent_import}-notes-090000_60");
        let newest_week = format!("supervisor-work-{recent}-notes-090000_60");
        // What the queue held when imported work first reached it.
        let seen = std::cell::Cell::new(None);
        INSPECTED_DAYS.with(|days| days.borrow_mut().clear());
        reconcile_pass_checked(root.path(), &queue, &AtomicBool::new(false), false, &|| {
            if seen.get().is_none() && queue.contains_reference(&imported) {
                seen.set(Some((
                    queue.contains_reference(&newest_week),
                    queue
                        .any_reference(|reference: &str| reference.contains(&format!("-{asked}-"))),
                )));
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(
            INSPECTED_DAYS.with(|days| days.borrow().clone()),
            [
                recent_import.clone(),
                recent.clone(),
                day_asked.clone(),
                asked.clone(),
                old_import.clone(),
                history[2].clone(),
                history[1].clone(),
                history[0].clone(),
            ]
        );
        assert_eq!(
            seen.get(),
            Some((true, true)),
            "(newest week's work queued, the owner's retry queued) when imported work arrived"
        );
        assert!(queue.contains_reference(&format!("supervisor-work-{old_import}-notes-090000_60")));
    }

    /// Owner-requested daily work is early work, and checking whether it is still
    /// owed reads the whole day. A pass hands it to the queue as soon as it is
    /// found and never checks it itself: the queue does, once, as it starts.
    #[test]
    fn early_work_is_not_checked_again_after_every_older_day() {
        let root = fixture("local");
        // Stay clear of yesterday's intentional hold just after UTC midnight,
        // while retaining band-2 early admission through the owner request.
        let recent_day = solstone_core_time::day_key(
            jiff::Timestamp::now()
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .date()
                .checked_sub(jiff::Span::new().days(2))
                .unwrap(),
        );
        thought_without_receipt(root.path(), &recent_day, &["090000_60", "100000_60"]);
        work_intent::register(root.path(), &recent_day, false).unwrap();
        let older = 24;
        for n in 0..older {
            segment(
                root.path(),
                &format!("1999{:02}{:02}", 1 + n / 28, 1 + n % 28),
                "090000_60",
            );
        }
        let queue = queue(root.path());
        STILL_OWED_CHECKS.with(|checks| checks.set(0));
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let checks = STILL_OWED_CHECKS.with(|checks| checks.get());
        assert!(queue.contains_reference(&format!("supervisor-work-{recent_day}-daily")));
        assert_eq!(
            checks, 0,
            "{checks} still-owed checks for {older} older days"
        );
    }

    #[test]
    fn segment_outputs_from_an_earlier_version_are_repaired_not_held() {
        let root = fixture("local");
        let day = "19990101";
        segment(root.path(), day, "120000_60");
        let talents = root
            .path()
            .join("chronicle")
            .join(day)
            .join("notes/120000_60/talents");
        std::fs::create_dir_all(&talents).unwrap();
        // Outputs with no digest file, and a digest file that disagrees with them.
        std::fs::write(talents.join("activity.md"), "an earlier summary").unwrap();
        std::fs::write(
            talents.join("sense.json"),
            r#"{"density":"active","content_type":"work"}"#,
        )
        .unwrap();
        std::fs::write(
            talents.join(".generated-outputs.json"),
            format!(
                r#"{{"version":1,"files":{{"sense.json":"{}"}}}}"#,
                "0".repeat(64)
            ),
        )
        .unwrap();
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference("supervisor-work-19990101-notes-120000_60"));
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert_eq!(report.bands[4].segments_owed, 1);
        assert_eq!(report.bands[4].eligible, 1);
        assert!(
            !report
                .holds
                .iter()
                .any(|hold| hold.segment.as_deref() == Some("120000_60")),
            "{:?}",
            report.holds
        );
    }

    #[test]
    fn only_a_requested_day_with_work_in_the_queue_is_owner_work() {
        let root = fixture("local");
        segment(root.path(), "19990101", "120000_60");
        segment(root.path(), "19990102", "120000_60");
        work_intent::register(root.path(), "19990101", false).unwrap();
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        // Both days have queued work; only the requested one is waited on.
        assert!(queue.contains_reference("supervisor-work-19990102-notes-120000_60"));
        assert_eq!(
            owner_days_in_queue(root.path(), &queue, true),
            BTreeSet::from([("19990101".to_owned(), None)])
        );
        queue.replace_discovered(Vec::new());
        assert!(owner_days_in_queue(root.path(), &queue, true).is_empty());
    }

    /// A requested day's next step is found only by a pass, so the end of its
    /// queued work starts one instead of waiting out the automatic rest.
    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn finished_owner_work_starts_the_next_pass_before_the_rest_ends() {
        use solstone_core_system::lifecycle::{
            CoordinatorBootstrap, DeclaredParent, ParentLossCoordinator,
        };
        use solstone_core_system::queue::{SubmitOutcome, SystemProcessStateProbe};
        use solstone_core_system::request::ExecutionRequest;
        let root = fixture("local");
        let parent = DeclaredParent::capture_current().unwrap();
        let (_coordinator, _) = ParentLossCoordinator::bootstrap(CoordinatorBootstrap {
            journal: root.path().into(),
            supervisor: parent.instance(),
            enabled: Vec::new(),
            supervisor_heartbeat_filename: format!(
                "solstone-v2-owner-wake-test-{}.check",
                std::process::id()
            ),
            capability: format!("owner-wake-test-{}", root.path().display()).into_bytes(),
        })
        .unwrap();
        let queue = TaskQueue::new(TaskQueueOptions {
            journal_root: root.path().into(),
            cap_resolver: Arc::new(solstone_core_system::cap::DefaultCapResolver::default()),
            process_state_probe: Arc::new(SystemProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        let (passes, passed) = mpsc::channel();
        let mut count = 0;
        let worker = WorkDiscovery::with_reconciler(
            root.path().into(),
            queue.clone(),
            true,
            move |journal, queue, _| {
                count += 1;
                if count == 1 {
                    // The owner's request admits the day's segment work.
                    work_intent::register(journal, "19990101", false)?;
                    let mut work = task(
                        "19990101",
                        Some(("120000_60", "notes")),
                        WorkPriority {
                            band: WorkBand::Waiting,
                            source_time: 19990101120000,
                        },
                        None,
                    );
                    work.request.cmd =
                        TaskArgv::from_wire(vec!["/bin/sleep".into(), "0.5".into()]).unwrap();
                    assert_eq!(
                        queue.submit(ExecutionRequest::Bus(work.request)),
                        SubmitOutcome::Dispatched
                    );
                }
                passes.send(count).unwrap();
                Ok(Backlog::default())
            },
        );
        worker.request();
        assert_eq!(passed.recv_timeout(Duration::from_secs(5)).unwrap(), 1);
        // The automatic rest is at least a minute; the owner's work ends sooner.
        assert_eq!(passed.recv_timeout(Duration::from_secs(15)).unwrap(), 2);
        assert!(!owner_work_in_queue(&queue, "19990101", None));
        // With no owner work left, the next pass waits for the rest.
        assert!(passed.recv_timeout(Duration::from_secs(3)).is_err());
        worker.stop();
        queue.shutdown();
    }

    /// Discovery's verdict on a from-scratch claim whose run ended by itself
    /// (`run` exits) or that the queue stopped at its cap (`run` stays up).
    #[cfg(all(unix, feature = "full-tests"))]
    fn intent_after_run_ends(stop_at_cap: bool) -> OwnerIntent {
        use solstone_core_system::lifecycle::{
            CoordinatorBootstrap, DeclaredParent, ParentLossCoordinator,
        };
        use solstone_core_system::queue::SystemProcessStateProbe;
        use std::os::unix::fs::PermissionsExt;
        let day = "19990101";
        let root = fixture("local");
        segment(root.path(), day, "120000_60");
        let parent = DeclaredParent::capture_current().unwrap();
        let (_coordinator, _) = ParentLossCoordinator::bootstrap(CoordinatorBootstrap {
            journal: root.path().into(),
            supervisor: parent.instance(),
            enabled: Vec::new(),
            supervisor_heartbeat_filename: format!(
                "solstone-v2-cap-test-{}-{stop_at_cap}.check",
                std::process::id()
            ),
            capability: format!("cap-test-{}", root.path().display()).into_bytes(),
        })
        .unwrap();
        let bin = tempfile::tempdir().unwrap();
        let started = bin.path().join("started");
        let run = bin.path().join("run");
        let tail = if stop_at_cap {
            "exec sleep 300"
        } else {
            "exit 0"
        };
        std::fs::write(
            &run,
            format!("#!/bin/sh\ntouch '{}'\n{tail}\n", started.display()),
        )
        .unwrap();
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();
        let queue = TaskQueue::new(TaskQueueOptions {
            journal_root: root.path().into(),
            cap_resolver: Arc::new(solstone_core_system::cap::DefaultCapResolver::default()),
            process_state_probe: Arc::new(SystemProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: Some(run),
        });
        let intent = work_intent::register(root.path(), day, true).unwrap();
        let reference = from_scratch_reference(day, &intent.id);
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let wait = |done: &dyn Fn() -> bool| {
            let deadline = Instant::now() + Duration::from_secs(30);
            while !done() {
                assert!(Instant::now() < deadline, "the run did not reach its state");
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        wait(&|| started.exists());
        // The fixture stands in for the run: it claims, and its lease ends with it.
        drop(work_intent::claim_from_scratch(root.path(), day, &intent.id).unwrap());
        if stop_at_cap {
            // A dead lease alone proves nothing while the queue still holds the run.
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            let held = &work_intent::read(root.path()).unwrap()[day];
            assert_eq!(held.state, IntentState::Claimed);
            assert!(held.from_scratch && !held.restarted);
            queue.enforce_deadlines(Instant::now() + Duration::from_secs(30 * 86_400));
        }
        wait(&|| !queue.contains_reference(&reference));
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let after = work_intent::read(root.path()).unwrap()[day].clone();
        queue.shutdown();
        after
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn a_run_stopped_at_its_cap_becomes_the_ordinary_ask_and_any_other_end_starts_over() {
        let cut = intent_after_run_ends(true);
        assert!(!cut.from_scratch && !cut.restarted);
        assert_eq!(cut.state, IntentState::Queued);
        let ended = intent_after_run_ends(false);
        assert!(ended.from_scratch && ended.restarted);
        assert_eq!(ended.state, IntentState::Queued);
    }

    /// The queue admits a few discovered tasks at a time. As they finish, the
    /// pass's next ranked work is admitted in their place, newest first, well
    /// before the automatic rest would start another pass.
    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn ranked_work_past_the_admission_bound_is_admitted_as_the_queue_drains() {
        use solstone_core_system::lifecycle::{
            CoordinatorBootstrap, DeclaredParent, ParentLossCoordinator,
        };
        use solstone_core_system::queue::SystemProcessStateProbe;
        let root = fixture("local");
        let keys = (10..20)
            .map(|hour| format!("{hour}0000_60"))
            .collect::<Vec<_>>();
        for key in &keys {
            segment(root.path(), "19990101", key);
        }
        let parent = DeclaredParent::capture_current().unwrap();
        let (_coordinator, _) = ParentLossCoordinator::bootstrap(CoordinatorBootstrap {
            journal: root.path().into(),
            supervisor: parent.instance(),
            enabled: Vec::new(),
            supervisor_heartbeat_filename: format!(
                "solstone-v2-drain-test-{}.check",
                std::process::id()
            ),
            capability: format!("drain-test-{}", root.path().display()).into_bytes(),
        })
        .unwrap();
        // Each task finishes at once and leaves its segment owed.
        let queue = TaskQueue::new(TaskQueueOptions {
            journal_root: root.path().into(),
            cap_resolver: Arc::new(solstone_core_system::cap::DefaultCapResolver::default()),
            process_state_probe: Arc::new(SystemProcessStateProbe),
            queue_sink: None,
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: Some("true".into()),
        });
        let worker = WorkDiscovery::new(root.path().into(), queue.clone(), true);
        worker.request();
        // The automatic rest is at least a minute.
        let deadline = Instant::now() + Duration::from_secs(30);
        let finished = loop {
            let finished = queue
                .history()
                .into_iter()
                .filter(|record| {
                    record
                        .reference
                        .starts_with("supervisor-work-19990101-notes-")
                })
                .map(|record| record.reference)
                .collect::<Vec<_>>();
            if finished.len() >= keys.len() || Instant::now() >= deadline {
                break finished;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        worker.stop();
        queue.shutdown();
        let expected = keys
            .iter()
            .rev()
            .map(|key| format!("supervisor-work-19990101-notes-{key}"))
            .collect::<Vec<_>>();
        assert_eq!(finished, expected);
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn blocked_discovery_coalesces_wakes_and_does_not_hold_task_admission_or_status() {
        use solstone_core_system::request::ExecutionRequest;
        let root = fixture("local");
        use solstone_core_system::lifecycle::{
            CoordinatorBootstrap, DeclaredParent, ParentLossCoordinator,
        };
        let parent = DeclaredParent::capture_current().unwrap();
        let (_coordinator, _) = ParentLossCoordinator::bootstrap(CoordinatorBootstrap {
            journal: root.path().into(),
            supervisor: parent.instance(),
            enabled: Vec::new(),
            supervisor_heartbeat_filename: format!(
                "solstone-v2-discovery-test-{}.check",
                std::process::id()
            ),
            capability: format!("discovery-test-{}", root.path().display()).into_bytes(),
        })
        .unwrap();
        use solstone_core_system::queue::{
            SystemProcessStateProbe, TaskQueueEvent, TaskQueueEventSink,
        };
        struct Events(mpsc::Sender<TaskQueueEvent>);
        impl TaskQueueEventSink for Events {
            fn emit(&self, event: TaskQueueEvent) {
                let _ = self.0.send(event);
            }
        }
        let (events, observed) = mpsc::channel();
        let queue = TaskQueue::new(TaskQueueOptions {
            journal_root: root.path().into(),
            cap_resolver: Arc::new(solstone_core_system::cap::DefaultCapResolver::default()),
            process_state_probe: Arc::new(SystemProcessStateProbe),
            queue_sink: Some(Arc::new(Events(events))),
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        let (entered, received) = mpsc::channel();
        let (release, blocked) = mpsc::channel();
        let worker = WorkDiscovery::with_reconciler(
            root.path().into(),
            queue.clone(),
            false,
            move |_, _, _| {
                entered.send(()).unwrap();
                blocked.recv().unwrap();
                Ok(Backlog::default())
            },
        );
        // Dropped before the worker, whose drop waits for its pass: if this
        // test panics, the blocked pass ends and the test fails instead of
        // waiting for a release that can no longer come.
        let release = release;
        worker.request();
        received.recv_timeout(Duration::from_secs(5)).unwrap();
        for _ in 0..100 {
            worker.request();
        }
        let mut live = task(
            "20261011",
            Some(("120000_60", "desktop")),
            WorkPriority {
                band: WorkBand::Now,
                source_time: 20261011120000,
            },
            None,
        );
        // A real bounded child reaches the worker while the discovery read is
        // blocked. The separate supervisor race harness covers capture routing.
        live.request.cmd = TaskArgv::from_wire(vec!["/bin/sleep".into(), "0.1".into()]).unwrap();
        let reference = live.request.reference.clone();
        assert_eq!(
            queue.submit(ExecutionRequest::Bus(live.request)),
            solstone_core_system::queue::SubmitOutcome::Dispatched,
            "{:?}",
            queue.collect_status_snapshot(std::time::Instant::now())
        );
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            match observed
                .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
                .unwrap()
            {
                TaskQueueEvent::Started {
                    reference: started, ..
                } if started == reference => break,
                _ => {}
            }
        }
        let _status = queue.collect_status_snapshot(std::time::Instant::now());
        assert!(std::time::Instant::now() < deadline);
        release.send(()).unwrap();
        received.recv_timeout(Duration::from_secs(5)).unwrap();
        worker.stop();
        release.send(()).unwrap();
        assert!(received.recv_timeout(Duration::from_secs(5)).is_err());
        queue.shutdown();
    }

    #[test]
    fn reconcile_pass_persists_the_cutoff_before_inspect_day() {
        let root = fixture("local");
        let journal = root.path();
        let zone = solstone_core_journal_config::owner_zone(journal);
        let now = jiff::Timestamp::now();
        let today =
            solstone_core_time::parse_day(&daily_coverage::local_day(journal, now)).unwrap();
        // The location input's recipients that a closed day can still owe are
        // the facet-scoped entity talents, so each day has an active facet.
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        let mut days = Vec::new();
        for age in 1..=12 {
            let day = solstone_core_time::day_key(
                today.checked_sub(jiff::Span::new().days(age)).unwrap(),
            );
            let talents = journal
                .join("chronicle")
                .join(&day)
                .join("notes/120000_60/talents");
            std::fs::create_dir_all(&talents).unwrap();
            std::fs::write(talents.join("facets.json"), r#"[{"facet":"work"}]"#).unwrap();
            let coverage = daily_coverage::read_daily_coverage(journal, &day).unwrap();
            for unit in &coverage.units {
                if unit.evidence_revision.is_empty() || unit.contract_digest.is_empty() {
                    continue;
                }
                let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                    unit.identity.clone(),
                    &unit.evidence_revision,
                    &unit.contract_digest,
                );
                record.status = solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput;
                record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
                    evidence_revision: unit.evidence_revision.clone(),
                    contract_digest: unit.contract_digest.clone(),
                    status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
                    packet_digest: Some("a".repeat(64)),
                    generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
                    receipts: Vec::new(),
                    committed_at_ms: 1,
                });
                solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
            }
            days.push(day);
        }
        let before = jiff::Timestamp::now();
        let backlog =
            reconcile_pass(journal, &queue(journal), &AtomicBool::new(false), false).unwrap();
        let after = jiff::Timestamp::now();
        let early = daily_coverage::daily_input_since_day(before, &zone, 7);
        let late = daily_coverage::daily_input_since_day(after, &zone, 7);
        let config = solstone_core_journal_config::read_journal_config(journal)
            .unwrap()
            .config
            .unwrap();
        let stored = solstone_core_time::day_key(
            solstone_core_journal_config::daily_input_since(
                &config,
                "location",
                "location-words-1",
            )
            .unwrap()
            .unwrap(),
        );
        assert!(stored == early || stored == late, "{stored} {early} {late}");
        let mut owed = BTreeSet::new();
        for task in backlog.offered.iter() {
            let wire = task.request.cmd.as_wire();
            if wire.iter().any(|arg| arg == "--daily-only")
                && let Some(day) = task.request.day.clone()
            {
                owed.insert(day);
            }
        }
        if let Some(report) = solstone_core_system::work_inventory::read(journal).unwrap() {
            for hold in report.holds {
                if hold.segment.is_none() && hold.retry_unit.is_none() {
                    owed.insert(hold.day);
                }
            }
        }
        let earlier = early.clone().min(late.clone());
        let later = early.max(late);
        for day in &owed {
            assert!(
                day.as_str() >= earlier.as_str(),
                "{day} is before {earlier}: {owed:?}"
            );
        }
        for day in &days {
            if day.as_str() >= later.as_str() {
                assert!(owed.contains(day), "{day} missing from {owed:?}");
            }
            if day.as_str() < earlier.as_str() {
                assert!(!owed.contains(day), "{day} present in {owed:?}");
            }
        }
    }

    /// One old segment, sensed, whose `talent` then failed `failures` times an
    /// hour apart with `reason`. Returns the segment directory.
    fn failing_talent(
        root: &Path,
        talent: &str,
        failures: i64,
        reason: &str,
        sensed: bool,
    ) -> PathBuf {
        // After the input the fixture writes, so the failures read as about it.
        let after_input = jiff::Timestamp::now().as_millisecond() + 3_600_000;
        failing_talent_from(root, talent, failures, reason, sensed, after_input)
    }

    fn failing_talent_from(
        root: &Path,
        talent: &str,
        failures: i64,
        reason: &str,
        sensed: bool,
        after_input: i64,
    ) -> PathBuf {
        use solstone_core_journal_io::{
            JournalRoot,
            operational_log::{OplogFormat, create_oplog_at},
        };
        use std::io::Write;
        let (day, key) = ("19990101", "120000_60");
        segment(root, day, key);
        let directory = root.join("chronicle").join(day).join("notes").join(key);
        std::fs::write(
            directory.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"A meeting about a garden.\"}\n",
        )
        .unwrap();
        std::fs::create_dir_all(directory.join("talents")).unwrap();
        std::fs::write(
            directory.join("talents/sense.json"),
            "{\"density\":\"active\"}",
        )
        .unwrap();
        let mut log = create_oplog_at(
            JournalRoot::open(root).unwrap(),
            "think",
            "segment",
            OplogFormat::Jsonl,
            &solstone_core_time::at_offset(
                solstone_core_time::parse_day(day)
                    .unwrap()
                    .at(12, 0, 0, 0)
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .unwrap()
                    .timestamp(),
                jiff::tz::Offset::UTC,
            ),
        )
        .unwrap();
        if sensed {
            writeln!(log, "{}", serde_json::json!({"event":"sense.complete","ts":after_input,"mode":"segment","stream":"notes","segment":key,"density":"active"})).unwrap();
            writeln!(log, "{}", serde_json::json!({"event":"talent.dispatch","ts":after_input,"mode":"segment","stream":"notes","segment":key,"name":"documents","use_id":"use-documents"})).unwrap();
            writeln!(log, "{}", serde_json::json!({"event":"talent.complete","ts":after_input,"mode":"segment","stream":"notes","segment":key,"name":"documents","use_id":"use-documents"})).unwrap();
        }
        for attempt in 0..failures {
            let ts = after_input + 1 + attempt * 3_600_000;
            let use_id = format!("use-{attempt}");
            writeln!(log, "{}", serde_json::json!({"event":"talent.dispatch","ts":ts,"mode":"segment","stream":"notes","segment":key,"name":talent,"use_id":use_id})).unwrap();
            writeln!(log, "{}", serde_json::json!({"event":"talent.fail","ts":ts + 1,"mode":"segment","stream":"notes","segment":key,"name":talent,"use_id":use_id,"reason_code":reason})).unwrap();
        }
        directory
    }

    fn held_unit(talent: &str) -> Unit {
        Unit::Segment {
            day: "19990101".into(),
            stream: "notes".into(),
            segment: "120000_60".into(),
            talent: talent.into(),
            direct: false,
        }
    }

    /// A watched folder's activity with nothing beside it to process.
    fn folder_activity(root: &Path, day: &str, key: &str) {
        let segment = root
            .join("chronicle")
            .join(day)
            .join("laptop_folder")
            .join(key);
        std::fs::create_dir_all(segment.join("talents")).unwrap();
        std::fs::write(segment.join("events.jsonl"), "").unwrap();
        std::fs::write(
            segment.join("talents/folder_activity.json"),
            serde_json::json!({"v":1,"folder_id":"downloads-1","folder_name":"Downloads","events":[]})
                .to_string(),
        )
        .unwrap();
        assert!(solstone_core_segment::is_activity_only_folder_dir(&segment));
    }

    /// The minutes a watched folder's activity spans are not recorded time, so
    /// they never make a set-aside gap look small, whether discovery asks or
    /// the day's own run does.
    #[test]
    fn folder_activity_never_makes_a_set_aside_gap_look_small() {
        let day = "19990101";
        let mut wrong = Vec::new();
        // 60 s is set aside. A twentieth is 60 s of 1,200 s.
        for (thought, closes) in [(1_080, false), (1_140, true), (1_200, true)] {
            for windows in [1, 12] {
                let root = fixture("local");
                failing_talent(root.path(), "screen", 30, "provider_request_rejected", true);
                thought_without_receipt(root.path(), day, &[&format!("130000_{thought}")]);
                for window in 0..windows {
                    folder_activity(root.path(), day, &format!("15{:02}00_300", window * 5));
                }
                let queue = queue(root.path());
                reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
                let discovery = queue.contains_reference("supervisor-work-19990101-daily");
                let run = solstone_core_system_health::day_unpublished_segments(root.path(), day)
                    .unwrap()
                    .is_some();
                if (discovery, run) != (closes, closes) {
                    wrong.push(format!(
                        "{thought} s thought, {windows} windows of folder activity: discovery {discovery}, run {run}"
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Folder activity saved beside a page or a recording is part of that
    /// entry, whose whole length counts.
    #[test]
    fn folder_activity_beside_a_page_or_a_recording_counts_in_full() {
        let day = "19990101";
        for (file, line) in [
            ("browser_1.jsonl", "{\"text\":\"A page about a garden.\"}\n"),
            (
                "audio.jsonl",
                "{\"start\":\"00:00:01\",\"text\":\"A garden meeting.\"}\n",
            ),
        ] {
            let root = fixture("local");
            folder_activity(root.path(), day, "150000_300");
            let entry = root
                .path()
                .join("chronicle/19990101/laptop_folder/150000_300");
            std::fs::write(entry.join(file), line).unwrap();
            let (_, _, segments) = solstone_core_system_health::scan_day(
                &solstone_core_system_health::FilesystemSegmentSource,
                root.path(),
                day,
                jiff::Timestamp::now(),
            )
            .unwrap();
            assert_eq!(segments.len(), 1, "{file}");
            assert_eq!(
                solstone_core_system_health::segment_recorded_seconds(&segments[0]),
                Some(300),
                "{file}: {:?}",
                segments[0].data_state
            );
        }
    }

    /// A day whose only other entry is a photo still to be read has recorded
    /// nothing, and folder activity beside it doesn't change that.
    #[test]
    fn folder_activity_does_not_stand_in_for_a_photo_still_to_be_read() {
        use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW};
        let root = fixture("local");
        let day = "20200615";
        folder_activity(root.path(), day, "150000_300");
        let ready = || solstone_core_system_health::day_segments_ready(root.path(), day).unwrap();
        assert!(ready());
        let photo = root.path().join("chronicle/20200615/photos/101600_0");
        std::fs::create_dir_all(&photo).unwrap();
        std::fs::write(photo.join(LIBRARY_PHOTO_INPUT), b"{}").unwrap();
        std::fs::write(photo.join(LIBRARY_PHOTO_RAW), b"received reduced copy").unwrap();
        assert!(!ready());
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(!queue.contains_reference("supervisor-work-20200615-daily"));
    }

    /// A day closes over set-aside thinking that is a small share of its
    /// recorded time, for discovery and daily execution alike. A larger share
    /// keeps its daily work waiting.
    #[test]
    fn a_small_set_aside_gap_lets_its_day_close() {
        let root = fixture("local");
        let day = "19990101";
        failing_talent(root.path(), "screen", 30, "provider_request_rejected", true);
        // 60 s set aside beside 600 s thought: more than a twentieth.
        thought_without_receipt(root.path(), day, &["130000_600"]);
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(
            work_retry::read(root.path(), &held_unit("screen").id().unwrap())
                .unwrap()
                .unwrap()
                .held
        );
        assert!(!queue.contains_reference("supervisor-work-19990101-daily"));
        assert!(
            solstone_core_system_health::day_unpublished_segments(root.path(), day)
                .unwrap()
                .is_none()
        );
        // Exactly one twentieth is allowed: 60 s held out of 1,200 s.
        thought_without_receipt(root.path(), day, &["140000_540"]);
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference("supervisor-work-19990101-daily"));
        assert_eq!(
            solstone_core_system_health::day_unpublished_segments(root.path(), day)
                .unwrap()
                .map(|unpublished| unpublished.len()),
            Some(2)
        );
        // The set-aside step itself is still held, not released by the close.
        assert!(
            work_retry::read(root.path(), &held_unit("screen").id().unwrap())
                .unwrap()
                .unwrap()
                .held
        );
    }

    /// Discovery reads every owed step's record and names the day of one it
    /// can't read. The check before a day starts stops at the first step the
    /// run can take on. Neither reads the record of a step that isn't owed.
    #[test]
    fn a_damaged_record_stops_only_a_check_that_reaches_it() {
        let root = fixture("local");
        let journal = root.path();
        let day = "19990101";
        let unit = |facet: &str, owed_by: &str| daily_coverage::UnitCoverage {
            identity: solstone_core_journal_io::DailyUnitIdentity::new(
                day,
                "entities:entities_review",
                Some(facet.into()),
            ),
            evidence_revision: "E".into(),
            contract_digest: "C".into(),
            state: CoverageState::Outstanding,
            reason_code: None,
            earlier_version: None,
            owed_by: Some(owed_by.into()),
        };
        let coverage = |units: &[&daily_coverage::UnitCoverage]| daily_coverage::DailyCoverage {
            maintenance: None,
            day: day.into(),
            as_of_ms: 0,
            state: CoverageState::Outstanding,
            units: units.iter().map(|unit| (*unit).clone()).collect(),
        };
        let runnable = unit("runnable", "never_made");
        let damaged = unit("damaged", "conflict");
        // Another unit's record where this one's should be.
        let path = solstone_core_journal_io::daily_unit_record_path(journal, &damaged.identity);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            serde_json::to_vec(&solstone_core_journal_io::DailyUnitRecord::new(
                runnable.identity.clone(),
                "E",
                "C",
            ))
            .unwrap(),
        )
        .unwrap();

        let names_the_day = |error: String| assert!(error.starts_with(day), "{error}");
        let after = coverage(&[&runnable, &damaged]);
        names_the_day(left_by_run(journal, day, &after).unwrap_err());
        assert!(runnable_owed(journal, day, &after).unwrap());
        let before = coverage(&[&damaged, &runnable]);
        names_the_day(left_by_run(journal, day, &before).unwrap_err());
        names_the_day(runnable_owed(journal, day, &before).unwrap_err());

        // Whatever it is owed for: any owed step may be waiting for its retry.
        let changed = daily_coverage::UnitCoverage {
            owed_by: Some("evidence_changed".into()),
            ..damaged.clone()
        };
        let only = coverage(&[&changed]);
        names_the_day(left_by_run(journal, day, &only).unwrap_err());
        names_the_day(runnable_owed(journal, day, &only).unwrap_err());
        let made = daily_coverage::UnitCoverage {
            state: CoverageState::Current,
            ..damaged.clone()
        };
        let only = coverage(&[&made]);
        assert!(left_by_run(journal, day, &only).unwrap().is_empty());
        assert!(!runnable_owed(journal, day, &only).unwrap());
    }

    fn hold(day: &str, unit: Option<&str>, reason: &str) -> WorkHold {
        WorkHold {
            retry_unit: unit.map(str::to_owned),
            day: day.into(),
            segment: None,
            stream: None,
            band: WorkBand::Import,
            reason: reason.into(),
        }
    }

    /// Progress publishes keep the last pass's set-aside units for days this
    /// pass hasn't reached, and replace them once it has.
    #[test]
    fn aggregate_carries_held_units_only_for_days_this_pass_has_not_reached() {
        let days = BTreeMap::from([
            ("19990101".to_string(), PathBuf::from("a")),
            ("19990102".to_string(), PathBuf::from("b")),
        ]);
        let carried = [
            hold("19990101", Some("unit-a"), "analysis_failed"),
            hold("19990102", Some("unit-b-old"), "analysis_failed"),
            hold("19990103", Some("unit-gone"), "analysis_failed"),
        ];
        let mut fresh = WorkInventory::default();
        fresh.band(WorkBand::Import).segments_owed = 2;
        fresh
            .holds
            .push(hold("19990102", Some("unit-b"), "analysis_failed"));
        let reports = BTreeMap::from([("19990102".to_string(), fresh)]);
        let mut total = WorkInventory::default();
        aggregate(&mut total, &reports, &carried, &[], &days, 1);
        let units = total
            .holds
            .iter()
            .map(|hold| hold.retry_unit.clone().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(units, BTreeSet::from(["unit-a".into(), "unit-b".into()]));
        assert_eq!(total.band(WorkBand::Import).segments_owed, 2);
        // Before any day is inspected, both of this pass's days keep theirs.
        aggregate(&mut total, &BTreeMap::new(), &carried, &[], &days, 0);
        let units = total
            .holds
            .iter()
            .map(|hold| hold.retry_unit.clone().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(
            units,
            BTreeSet::from(["unit-a".into(), "unit-b-old".into()])
        );
    }

    /// Only units still set aside are carried; holds that policy decides are
    /// worked out afresh by every pass.
    #[test]
    fn only_units_still_set_aside_are_carried() {
        let root = tempfile::tempdir().unwrap();
        let unit = |segment: &str| Unit::Raw {
            day: "19990101".into(),
            stream: "desktop".into(),
            segment: segment.into(),
            handler: "describe".into(),
            output: "screen.jsonl".into(),
            direct: false,
        };
        let (kept, released) = (unit("120000_300"), unit("130000_300"));
        for unit in [&kept, &released] {
            work_retry::observe_held(root.path(), unit, "analysis_failed", "input").unwrap();
        }
        {
            let _claim = work_retry::execution_claim(root.path(), &released).unwrap();
            work_retry::reconcile_accepted(root.path(), &released).unwrap();
        }
        let (records, errors) = work_retry::list(root.path());
        assert!(errors.is_empty(), "{errors:?}");
        let (kept_id, released_id) = (kept.id().unwrap(), released.id().unwrap());
        let carried = carried_holds(
            vec![
                hold("19990101", Some(&kept_id), "analysis_failed"),
                hold("19990101", Some(&released_id), "analysis_failed"),
                hold("19990101", None, "thinking_unavailable"),
                hold("19990101", None, "spending_confirmation"),
            ],
            &records,
        );
        assert_eq!(carried.len(), 1, "{carried:?}");
        assert_eq!(carried[0].retry_unit.as_deref(), Some(kept_id.as_str()));
    }

    /// A pass starting over doesn't take set-aside work off the status page
    /// until it reaches that work's day.
    #[test]
    fn a_pass_keeps_the_last_passs_holds_for_days_it_has_not_reached() {
        let root = fixture("local");
        failing_talent(root.path(), "screen", 30, "provider_request_rejected", true);
        segment(root.path(), "19990105", "120000_60");
        let queue = queue(root.path());
        let id = held_unit("screen").id().unwrap();
        let listed = |report: &WorkInventory| {
            report
                .holds
                .iter()
                .any(|hold| hold.retry_unit.as_deref() == Some(&id))
        };
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert!(listed(&report));
        let as_of = report.as_of_ms;
        let mid_pass_reads = std::cell::Cell::new(0);
        let missing = std::cell::Cell::new(false);
        let checkpoint = || {
            if let Ok(Some(report)) = solstone_core_system::work_inventory::read(root.path())
                && report.as_of_ms != as_of
                && report.days_inspected < report.days_total
            {
                mid_pass_reads.set(mid_pass_reads.get() + 1);
                missing.set(missing.get() || !listed(&report));
            }
            Ok(())
        };
        reconcile_pass_checked(
            root.path(),
            &queue,
            &AtomicBool::new(false),
            false,
            &checkpoint,
        )
        .unwrap();
        assert!(mid_pass_reads.get() > 0, "no progress publish was read");
        assert!(
            !missing.get(),
            "a progress publish dropped the set-aside unit"
        );
        let report = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        assert!(listed(&report));
    }

    /// A talent that fails on every attempt is set aside rather than repaired
    /// on every pass, its day's outputs wait with it, and it comes back for
    /// changed input or an owner's ask, one retry per cause.
    #[test]
    fn a_talent_that_keeps_failing_is_set_aside_until_a_cause_to_retry() {
        let root = fixture("local");
        let directory =
            failing_talent(root.path(), "screen", 30, "provider_request_rejected", true);
        let queue = queue(root.path());
        let repair = "supervisor-work-19990101-notes-120000_60";
        let unit = held_unit("screen");
        let id = unit.id().unwrap();
        let retry = format!("supervisor-retry-talent-19990101-{id}");
        for _ in 0..2 {
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert!(!queue.contains_reference(repair));
            assert!(!queue.contains_reference(&retry));
            assert!(!queue.contains_reference("supervisor-work-19990101-daily"));
            let record = work_retry::read(root.path(), &id).unwrap().unwrap();
            assert!(record.held);
            assert_eq!(record.reason, "provider_request_rejected");
            let report = solstone_core_system::work_inventory::read(root.path())
                .unwrap()
                .unwrap();
            assert!(
                report
                    .holds
                    .iter()
                    .any(|hold| hold.retry_unit.as_deref() == Some(&id))
            );
            assert_eq!(
                report
                    .bands
                    .iter()
                    .map(|band| band.segments_owed)
                    .sum::<u64>(),
                0
            );
        }
        let policy = WorkPolicy::read(root.path()).unwrap();
        let mut report = WorkInventory::default();
        let work = inspect_day(
            root.path(),
            "19990101",
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(work.history.owed, 0);
        assert_eq!(work.history.segments_set_aside, 1);
        assert!(work.history.daily_units_set_aside > 0);

        // Its input changes: one retry, still no repeat of the whole segment.
        std::fs::write(
            directory.join("talents/sense.json"),
            "{\"density\":\"busy\"}",
        )
        .unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference(&retry));
        assert!(!queue.contains_reference(repair));

        // That retry spent its cause; it failed again, so it waits again.
        let input = work_retry::input::current(root.path(), &unit).unwrap();
        let attempt = work_retry::read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission(&input, work_retry::DECLARED_FIXES)
            .unwrap();
        work_retry::consume(root.path(), &unit, &attempt, &attempt.reason, &input, &[]).unwrap();
        work_retry::finish(
            root.path(),
            &unit,
            &attempt,
            Some("provider_request_rejected"),
        )
        .unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(!queue.contains_reference(&retry));
        assert!(!queue.contains_reference(repair));

        // The owner asks again from Health: one more retry.
        work_retry::request(root.path(), &unit).unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference(&retry));
        assert!(!queue.contains_reference(repair));
    }

    /// Sense that never succeeds is held against the recording itself.
    #[test]
    fn a_sense_that_keeps_failing_is_held_against_the_recording() {
        let root = fixture("local");
        let directory = failing_talent(root.path(), "sense", 8, "context_window_exceeded", false);
        std::fs::remove_dir_all(directory.join("talents")).unwrap();
        let queue = queue(root.path());
        let unit = held_unit("sense");
        let id = unit.id().unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(work_retry::read(root.path(), &id).unwrap().unwrap().held);
        assert!(!queue.contains_reference("supervisor-work-19990101-notes-120000_60"));
        std::fs::write(
            directory.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"A longer meeting about the garden.\"}\n",
        )
        .unwrap();
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference(&format!("supervisor-retry-talent-19990101-{id}")));
    }

    /// A set-aside step outlives its recording's folder, as when a stream was
    /// renamed. There is nothing left to try again, so it is dropped, and the
    /// day it was on still counts as read.
    #[test]
    fn a_set_aside_step_whose_recording_is_gone_is_dropped() {
        let root = fixture("local");
        let day = "19990101";
        let directory =
            failing_talent(root.path(), "screen", 30, "provider_request_rejected", true);
        thought_without_receipt(root.path(), day, &["130000_600"]);
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        let id = held_unit("screen").id().unwrap();
        let held = || work_retry::read(root.path(), &id).unwrap().unwrap().held;
        assert!(held());
        let unreadable = |report: &WorkInventory| report.unreadable.clone();
        let retries = |report: &mut WorkInventory| {
            talent_retries(
                root.path(),
                day,
                None,
                &[],
                None,
                &[],
                WorkPolicy::read(root.path()).unwrap(),
                crate::owner_asks::DayAsk::default(),
                &mut 0,
                &mut BTreeMap::new(),
                report,
                &|| Ok(()),
            )
            .unwrap()
        };

        // What can't be read stays set aside, and is reported: its input, its
        // folder, or the folder every recording is in.
        let away = root.path().join("away");
        let sense = directory.join("talents/sense.json");
        let chronicle = root.path().join("chronicle");
        for path in [&sense, &directory, &chronicle] {
            std::fs::rename(path, &away).unwrap();
            if path == &directory {
                std::fs::write(path, "not a folder").unwrap();
            }
            let mut report = WorkInventory::default();
            retries(&mut report);
            assert_eq!(unreadable(&report).len(), 1, "{}", path.display());
            assert!(held(), "{}", path.display());
            if path == &directory {
                std::fs::remove_file(path).unwrap();
            }
            std::fs::rename(&away, path).unwrap();
        }

        // One in the trash waits, and is there again once it's recovered.
        std::fs::write(directory.join("tombstone.json"), "{}").unwrap();
        let mut report = WorkInventory::default();
        assert!(retries(&mut report).is_empty());
        assert!(unreadable(&report).is_empty() && report.holds.is_empty());
        assert!(held());
        std::fs::remove_file(directory.join("tombstone.json")).unwrap();
        let mut report = WorkInventory::default();
        retries(&mut report);
        assert_eq!(report.holds.len(), 1);

        std::fs::remove_dir_all(&directory).unwrap();
        let mut report = WorkInventory::default();
        assert!(retries(&mut report).is_empty());
        assert!(unreadable(&report).is_empty(), "{:?}", report.unreadable);
        assert!(report.holds.is_empty());
        assert!(!held());
    }

    /// Four failures before replacement and one after are not a pattern on
    /// the replacement, even when their total span exceeds two hours.
    #[test]
    fn old_sense_failures_cannot_set_aside_replaced_input() {
        let root = fixture("local");
        let start = jiff::Timestamp::now().as_millisecond() - 3 * 3_600_000 - 60_000;
        let directory = failing_talent_from(
            root.path(),
            "sense",
            5,
            "provider_request_rejected",
            false,
            start,
        );
        std::fs::remove_dir_all(directory.join("talents")).unwrap();
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(
            work_retry::read(root.path(), &held_unit("sense").id().unwrap())
                .unwrap()
                .is_none()
        );
    }

    /// An outage or a lost connection says nothing about the recording: its
    /// work keeps its turn.
    #[test]
    fn failures_while_the_lane_is_down_never_set_work_aside() {
        for reason in [
            "local_endpoint_unreachable",
            "network_unreachable",
            "model_not_found",
            "talent_aborted",
            "wait failed: Dispatch(Closed)",
        ] {
            let root = fixture("local");
            failing_talent(root.path(), "screen", 30, reason, true);
            let queue = queue(root.path());
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert!(queue.contains_reference("supervisor-work-19990101-notes-120000_60"));
            assert!(
                work_retry::read(root.path(), &held_unit("screen").id().unwrap())
                    .unwrap()
                    .is_none()
            );
        }
    }

    /// A few recent failures are ordinary work, not yet a pattern.
    #[test]
    fn failures_short_of_the_cap_keep_repairing() {
        let root = fixture("local");
        let rested = jiff::Timestamp::now().as_millisecond() - 10 * 3_600_000;
        failing_talent_from(
            root.path(),
            "screen",
            4,
            "provider_request_rejected",
            true,
            rested,
        );
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference("supervisor-work-19990101-notes-120000_60"));
    }

    /// A segment that just failed waits its rest out instead of going back on
    /// the next pass, for an outage and a billed failure alike. The owner asking
    /// for its day is the exception.
    #[test]
    fn a_segment_that_just_failed_rests_unless_the_owner_asks() {
        let repair = "supervisor-work-19990101-notes-120000_60";
        for reason in ["network_unreachable", "provider_response_invalid"] {
            let root = fixture("local");
            let just_now = jiff::Timestamp::now().as_millisecond() - 1_000;
            failing_talent_from(root.path(), "screen", 1, reason, true, just_now);
            let queue = queue(root.path());
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert!(!queue.contains_reference(repair), "{reason}");
            let report = solstone_core_system::work_inventory::read(root.path())
                .unwrap()
                .unwrap();
            assert_eq!(
                report
                    .bands
                    .iter()
                    .map(|band| band.segments_owed)
                    .sum::<u64>(),
                1,
                "still owed while it rests"
            );
            assert_eq!(report.bands[4].segment_waits.get("retry"), Some(&1));
            work_intent::register(root.path(), "19990101", false).unwrap();
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert!(queue.contains_reference(repair), "{reason}");
        }
        // A failed from-scratch run becomes ordinary with its original ask time.
        let root = fixture("local");
        let intent = work_intent::register(root.path(), "19990101", true).unwrap();
        let lease = work_intent::claim_from_scratch(root.path(), "19990101", &intent.id).unwrap();
        work_intent::finish_from_scratch(root.path(), "19990101", &intent.id, false).unwrap();
        drop(lease);
        failing_talent_from(
            root.path(),
            "screen",
            1,
            "provider_request_rejected",
            true,
            intent.asked_at_ms.unwrap(),
        );
        let queue_after_ask = queue(root.path());
        reconcile(root.path(), &queue_after_ask, &AtomicBool::new(false)).unwrap();
        assert!(!queue_after_ask.contains_reference(repair));
        // A failure stamped far ahead was left by a clock that has moved back.
        let root = fixture("local");
        let ahead = jiff::Timestamp::now().as_millisecond() + 24 * 3_600_000;
        failing_talent_from(root.path(), "screen", 1, "network_unreachable", true, ahead);
        let queue = queue(root.path());
        reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference(repair));
    }

    /// The day's retry wait grows for a day. A day that failed only because
    /// thinking was not answered rests far less, and a day whose own request
    /// failed keeps the wait.
    #[test]
    fn a_daily_wait_sets_the_bounded_automatic_wake() {
        let root = fixture("local");
        let day = "19990101";
        thought_without_receipt(root.path(), day, &["130000_600"]);
        let queue = queue(root.path());
        let stopped = AtomicBool::new(false);
        let now = jiff::Timestamp::now().as_millisecond();
        let due = (now / 1000 + 30) * 1000;
        solstone_core_system::catchup::record_daily_catchup_admission_failure(
            root.path(),
            day,
            (due / 1000 - 600) as f64,
        );
        let backlog = reconcile_pass(root.path(), &queue, &stopped, true).unwrap();
        assert!(!queue.contains_reference("supervisor-work-19990101-daily"));
        assert_eq!(backlog.earliest_next_retry_ms, Some(due));
        assert_eq!(backlog.explicit_due_ms, None);
        let published = backlog.published.as_ref().unwrap();
        assert_eq!(published.next_pass_ms, Some(published.as_of_ms + 60_000));
        assert!(backlog.wake.is_some());
        let pass = Duration::from_millis(591388);
        assert_eq!(
            next_rest(true, pass, now, backlog.earliest_next_retry_ms, None),
            Some(pass * 3)
        );
        assert_eq!(
            next_rest(false, pass, now, backlog.earliest_next_retry_ms, None),
            None
        );
    }

    #[test]
    fn an_outage_does_not_earn_a_day_the_long_retry_wait() {
        use solstone_core_journal_io::{
            JournalRoot,
            operational_log::{OplogFormat, create_oplog_at},
        };
        use std::io::Write;
        let daily = "supervisor-work-19990101-daily";
        let hour = 3_600_000;
        let now = jiff::Timestamp::now().as_millisecond();
        for (reason, age, runs) in [
            ("network_unreachable", hour, true),
            ("network_unreachable", 0, false),
            ("provider_response_invalid", hour, false),
        ] {
            let root = fixture("local");
            thought_without_receipt(root.path(), "19990101", &["130000_600"]);
            let queue = queue(root.path());
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert!(queue.contains_reference(daily), "owed to begin with");
            // Enough attempts, all before the failure below, that the wait
            // still runs for hours.
            for _ in 0..6 {
                solstone_core_system::catchup::record_daily_catchup_admission_failure(
                    root.path(),
                    "19990101",
                    (now - 2 * hour) as f64 / 1000.0,
                );
            }
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert!(!queue.contains_reference(daily), "held by the retry wait");
            let mut log = create_oplog_at(
                JournalRoot::open(root.path()).unwrap(),
                "think",
                "daily",
                OplogFormat::Jsonl,
                &solstone_core_time::at_offset(
                    solstone_core_time::parse_day("19990101")
                        .unwrap()
                        .at(12, 0, 0, 0)
                        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                        .unwrap()
                        .timestamp(),
                    jiff::tz::Offset::UTC,
                ),
            )
            .unwrap();
            writeln!(
                log,
                "{}",
                serde_json::json!({"event":"talent.fail","ts":now - age,"mode":"daily","day":"19990101","name":"morning_briefing","use_id":"use-1","reason_code":reason})
            )
            .unwrap();
            drop(log);
            reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
            assert_eq!(queue.contains_reference(daily), runs, "{reason} age {age}");
            // An attempt since the failure has been paid for: its wait stands,
            // so a day that stops logging failures can't run on every pass.
            if runs {
                solstone_core_system::catchup::record_daily_catchup_admission_failure(
                    root.path(),
                    "19990101",
                    now as f64 / 1000.0,
                );
                reconcile(root.path(), &queue, &AtomicBool::new(false)).unwrap();
                assert!(
                    !queue.contains_reference(daily),
                    "no waiver after an attempt"
                );
            }
        }
    }

    /// A day whose only owed output is a conflict its run would decline asks no
    /// model, so it is not run: running it fails, and three such failures read
    /// as thinking unanswered and pause all discovered work. It waits, held as
    /// awaiting the owner, until the conflict opens again: on new evidence,
    /// or a conflict still open to its retry.
    #[test]
    fn a_day_owing_only_a_declined_conflict_is_not_run() {
        let root = fixture("local");
        let journal = root.path();
        let day = "19990101";
        let daily = "supervisor-work-19990101-daily";
        thought_without_receipt(journal, day, &["130000_600"]);
        let coverage = daily_coverage::read_daily_coverage(journal, day).unwrap();
        let made: Vec<_> = coverage
            .units
            .iter()
            .filter(|unit| !unit.evidence_revision.is_empty() && !unit.contract_digest.is_empty())
            .cloned()
            .collect();
        // A unit whose conflict the owner can't retry: the day itself is held.
        let at = made
            .iter()
            .position(|unit| unit.identity.name != "entities:entities_review")
            .unwrap();
        let conflicted = made[at].clone();
        for unit in made
            .iter()
            .filter(|unit| unit.identity != conflicted.identity)
        {
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                unit.identity.clone(),
                &unit.evidence_revision,
                &unit.contract_digest,
            );
            record.status = solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput;
            record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
                evidence_revision: unit.evidence_revision.clone(),
                contract_digest: unit.contract_digest.clone(),
                status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
                packet_digest: Some("a".repeat(64)),
                generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
                receipts: Vec::new(),
                committed_at_ms: 1,
            });
            solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
        }
        let conflict = |evidence: &str, failures: u32| {
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                conflicted.identity.clone(),
                evidence,
                &conflicted.contract_digest,
            );
            record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
            record.reason_code = Some("daily_owner_conflict".into());
            record.owner_conflict_kind = Some("promotion_owner_state".into());
            record.failure_count = failures;
            solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
        };
        let pass = || {
            let queue = queue(journal);
            reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            let inventory = solstone_core_system::work_inventory::read(journal)
                .unwrap()
                .unwrap();
            let awaits = inventory
                .holds
                .iter()
                .any(|hold| hold.day == day && hold.reason == "awaits_owner");
            let queued = queue.contains_reference(daily);
            queue.shutdown();
            (queued, awaits)
        };
        let candidate = super::task(
            day,
            None,
            priority(
                day,
                None,
                jiff::Timestamp::now()
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .date(),
                None,
            ),
            None,
        );
        // Spent under the evidence it conflicted on: declined, so not run.
        conflict(&conflicted.evidence_revision, 2);
        assert_eq!(pass(), (false, true));
        assert!(!still_owed(journal, &candidate, None, &|| Ok(())).unwrap());
        // Still open to its retry: run.
        conflict(&conflicted.evidence_revision, 1);
        assert_eq!(pass(), (true, false));
        // Spent, but under evidence that has since changed: run afresh.
        conflict(&"0".repeat(64), 2);
        assert_eq!(pass(), (true, false));
        assert!(still_owed(journal, &candidate, None, &|| Ok(())).unwrap());
    }

    #[test]
    fn discovery_finishes_legacy_observations_once_without_retrying_the_day() {
        use serde_json::json;
        use sha2::{Digest, Sha256};
        use solstone_core_journal_io as io;
        let root = fixture("local");
        let journal = root.path();
        let day = "19990110";
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        thought_without_receipt(journal, day, &["120000_60"]);
        let recording = journal.join("chronicle").join(day).join("notes/120000_60");
        std::fs::create_dir_all(recording.join("talents")).unwrap();
        std::fs::write(
            recording.join("talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        )
        .unwrap();
        let input = solstone_core_system_health::newest_segment_input_ms(&recording).unwrap();
        solstone_core_system::segment_publication::publish(journal, &recording, input, |_, _| {
            Ok(())
        })
        .unwrap();
        let coverage = daily_coverage::read_daily_coverage(journal, day).unwrap();
        let name = "entities:entity_observer";
        let unit = coverage
            .units
            .iter()
            .find(|u| u.identity.name == name)
            .unwrap();
        let facet_id = solstone_core_facets::facet_write_identity(journal, "work").unwrap();
        let path = format!("facets/work/entities/{day}_observer_outcome.json");
        let before = json!({"ada":null,"bob":null});
        let packet = json!({"version":1, "prepared":{"name":name, "config":{
            "day":day,"facet":"work","hook":{"pre":name,"post":name},"type":"generate","output":"json",
            "_daily_artifact_before":{(path.clone()):null},"_daily_observation_before":before,"_daily_facet_ids":{"work":facet_id}
        }}, "hook":name, "state":{"EntityObserver":{"context":null,"served_ids":["ada","bob"],"shown_observation_ids":{},"observation_before":before,"resolution":null}}});
        let mut actions = vec![];
        for person in ["Ada", "Bob"] {
            solstone_core_facets::attach_or_reactivate_entity(
                journal, "work", "Person", person, "Engineer",
            )
            .unwrap();
            let mut batch = solstone_core_facets::prepare_observation_batch(
                journal,
                "work",
                &person.to_lowercase(),
                &[json!({"op":"add","content":"First note"})],
                Some(day),
            )
            .unwrap();
            let mut row: serde_json::Value = serde_json::from_str(&batch.after).unwrap();
            row["observed_at"] = json!(10);
            batch.after = format!("{row}\n");
            actions.push(json!({"owner":"observation","batch":batch}));
        }
        // A confirmed note has since been deleted. Another row now holds
        // the pending addition's original ID. Neither is ours to overwrite.
        solstone_core_facets::add_observation(
            journal,
            "work",
            "bob",
            "Later owner note",
            Some("19990111"),
            None,
        )
        .unwrap();
        let owner = journal.join("facets/work/entities/bob/observations.jsonl");
        let original = std::fs::read_to_string(&owner).unwrap();
        let outcome = format!(
            "{}\n",
            json!({"add":2,"refused":0,"relation_unresolved":0,"replace":0,"skip":0,"unselected":0,"served_ids":["ada","bob"],"error":null,"ts":10})
        );
        actions.push(json!({"owner":"output","path":path,"facet_identity":["work",facet_id],"before":null,"after":outcome.as_bytes()}));
        let digest =
            |v: &serde_json::Value| format!("{:x}", Sha256::digest(serde_json::to_vec(v).unwrap()));
        let legacy = json!({"version":1,"identity":unit.identity,"status":"failed",
            "evidence_revision":unit.evidence_revision,"contract_digest":unit.contract_digest,"frozen_packet":packet,"packet_digest":digest(&packet),
            "use_id":"second","lock_token":"second","generated_result":{"response":json!({"entities":[{"entity_id":"ada","decisions":[{"op":"add","content":"First note"}]},{"entity_id":"bob","decisions":[{"op":"add","content":"First note"}]}]}).to_string()},
            "action_plan":{"actions":actions,"no_output":false},"receipts":[
                {"kind":"owner_action","action_id":format!("0:{}",digest(&actions[0])),"token":"first","state":"committed"},
                {"kind":"owner_action","action_id":format!("1:{}",digest(&actions[1])),"token":"second","state":"started"}
            ],"reason_code":"talent_stage_failed","attempts":2,"failure_count":1,"environmental_retry_day":null,"attempt_day":day,"updated_at_ms":1});
        let file = io::daily_unit_record_path(journal, &unit.identity);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let initial = serde_json::to_vec(&legacy).unwrap();
        std::fs::write(&file, &initial).unwrap();
        let run = || {
            let queue = queue(journal);
            reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            queue.shutdown();
        };
        let claim = io::claim_daily_execution(journal, &unit.identity).unwrap();
        run();
        assert_eq!(std::fs::read(&file).unwrap(), initial);
        assert_eq!(std::fs::read_to_string(&owner).unwrap(), original);
        drop(claim);
        // The window after reservation and before worker startup also
        // has a free execution lock. The older prefix does not authorize us.
        let mut reserved = legacy.clone();
        reserved["status"] = json!("unfinished");
        reserved["evidence_revision"] = json!("old");
        reserved["receipts"].as_array_mut().unwrap().pop();
        let waiting = serde_json::to_vec(&reserved).unwrap();
        std::fs::write(&file, &waiting).unwrap();
        run();
        assert_eq!(std::fs::read(&file).unwrap(), waiting);
        assert_eq!(std::fs::read_to_string(&owner).unwrap(), original);
        std::fs::write(&file, &initial).unwrap();

        // A valid start and report cannot authorize a truncated plan.
        let mut missing = legacy.clone();
        missing["receipts"].as_array_mut().unwrap().pop();
        missing["receipts"][0]["state"] = json!("started");
        missing["receipts"][0]["token"] = json!("second");
        missing["action_plan"]["actions"]
            .as_array_mut()
            .unwrap()
            .remove(1);
        let truncated = serde_json::to_vec(&missing).unwrap();
        std::fs::write(&file, &truncated).unwrap();
        run();
        assert_eq!(std::fs::read(&file).unwrap(), truncated);
        assert!(!journal.join(&path).exists());
        std::fs::write(&file, &initial).unwrap();

        // An unreadable sibling must remain unreadable and unmodified,
        // while the valid publication can still finish.
        let sibling = coverage
            .units
            .iter()
            .find(|u| u.identity.name == "entities:entity_suggest")
            .unwrap();
        let broken = io::daily_unit_record_path(journal, &sibling.identity);
        std::fs::write(&broken, b"{").unwrap();
        let retry = Unit::Daily {
            day: day.into(),
            talent: name.into(),
            facet: Some("work".into()),
        };
        let held = || {
            work_retry::read(journal, &retry.id().unwrap())
                .unwrap()
                .is_some_and(|r| r.held)
        };
        work_retry::observe_held(journal, &retry, "talent_stage_failed", "old").unwrap();
        assert!(held());
        assert!(daily_coverage::read_daily_coverage(journal, day).is_err());
        run();
        assert!(!held());
        assert_eq!(std::fs::read(&broken).unwrap(), b"{");
        std::fs::remove_file(&broken).unwrap();
        let saved = io::observe_daily_unit_record(journal, &unit.identity)
            .unwrap()
            .unwrap();
        assert_eq!(saved.status, io::DailyUnitStatus::Committed);
        assert!(saved.accepted.as_ref().unwrap().has_valid_proof());
        assert_eq!(saved.receipts[0], legacy["receipts"][0]);
        assert!(saved.use_id.is_none() && saved.lock_token.is_none());
        assert!(
            !journal
                .join("facets/work/entities/ada/observations.jsonl")
                .exists()
        );
        let finished = std::fs::read_to_string(&owner).unwrap();
        assert!(finished.starts_with(&original));
        let notes = solstone_core_facets::parse_observation_file(
            &finished,
            solstone_core_facets::ObservationParseSource::CapturedSnapshot,
        )
        .unwrap();
        assert_eq!(notes.live_count(), 2);
        assert_eq!(notes.full_rows[1].id, 2);
        assert_eq!(notes.full_rows[1].content, "First note");
        assert_eq!(
            std::fs::read(journal.join(&path)).unwrap(),
            outcome.as_bytes()
        );
        let coverage = daily_coverage::read_daily_coverage(journal, day).unwrap();
        assert!(
            !coverage
                .units
                .iter()
                .find(|u| u.identity == unit.identity)
                .unwrap()
                .state
                .is_owed()
        );
        run();
        assert_eq!(
            io::observe_daily_unit_record(journal, &unit.identity).unwrap(),
            Some(saved)
        );
        assert_eq!(std::fs::read_to_string(&owner).unwrap(), finished);

        // A completed older generation can still owe fresh work. Its
        // previous retry permission must retire even on an unreadable day.
        let other = coverage
            .units
            .iter()
            .find(|u| u.identity.name == "entities:entities_review")
            .unwrap();
        assert!(
            coverage
                .units
                .iter()
                .take_while(|u| u.identity != unit.identity)
                .any(|u| u.identity == other.identity)
        );
        let mut failed = io::DailyUnitRecord::new(other.identity.clone(), "old", "old");
        failed.status = io::DailyUnitStatus::Failed;
        io::save_daily_unit_record(journal, &failed).unwrap();
        let busy = Unit::Daily {
            day: day.into(),
            talent: other.identity.name.clone(),
            facet: other.identity.facet.clone(),
        };
        work_retry::observe_held(journal, &busy, "talent_stage_failed", "old").unwrap();
        let _busy_claim = io::claim_daily_execution(journal, &other.identity).unwrap();
        let mut older = legacy.clone();
        older["evidence_revision"] = json!("older");
        std::fs::write(&file, serde_json::to_vec(&older).unwrap()).unwrap();
        std::fs::write(&broken, b"{").unwrap();
        work_retry::observe_held(journal, &retry, "talent_stage_failed", "old").unwrap();
        assert!(held());
        run();
        let recovered = io::observe_daily_unit_record(journal, &unit.identity)
            .unwrap()
            .unwrap();
        assert_eq!(recovered.status, io::DailyUnitStatus::Committed);
        assert_eq!(recovered.accepted.unwrap().evidence_revision, "older");
        assert!(!held());
        assert_eq!(std::fs::read_to_string(&owner).unwrap(), finished);
    }

    #[test]
    fn committed_observations_resume_only_with_the_original_inputs() {
        let root = fixture("local");
        let journal = root.path();
        let day = "19990110";
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        thought_without_receipt(journal, day, &["120000_60"]);
        let recording = journal.join("chronicle").join(day).join("notes/120000_60");
        std::fs::create_dir_all(recording.join("talents")).unwrap();
        std::fs::write(
            recording.join("talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        )
        .unwrap();
        // Its recording is thought and published, so a retry is ready to run.
        let input = solstone_core_system_health::newest_segment_input_ms(&recording).unwrap();
        solstone_core_system::segment_publication::publish(journal, &recording, input, |_, _| {
            Ok(())
        })
        .unwrap();
        let coverage = daily_coverage::read_daily_coverage(journal, day).unwrap();
        let unit = coverage
            .units
            .iter()
            .find(|u| {
                u.identity.name == "entities:entity_observer" && !u.evidence_revision.is_empty()
            })
            .unwrap();
        let retry = Unit::Daily {
            day: day.into(),
            talent: unit.identity.name.clone(),
            facet: unit.identity.facet.clone(),
        };
        let id = retry.id().unwrap();
        for (evidence, contract, resumes) in [
            ("earlier", unit.contract_digest.as_str(), false),
            (unit.evidence_revision.as_str(), "earlier", false),
            (
                unit.evidence_revision.as_str(),
                unit.contract_digest.as_str(),
                true,
            ),
        ] {
            // Each case starts with nothing holding the step.
            let held = journal.join("health/work-retry").join(format!("{id}.json"));
            let _ = std::fs::remove_file(held);
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                unit.identity.clone(),
                evidence,
                contract,
            );
            record.status = solstone_core_journal_io::DailyUnitStatus::Failed;
            record.receipts.push(serde_json::json!({"kind":"owner_action","state":"committed","action_id":"0:abc","token":"first"}));
            solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
            let mut only = daily_coverage::read_daily_coverage(journal, day).unwrap();
            only.units.retain(|u| u.identity == unit.identity);
            assert_eq!(only.units.len(), 1);
            assert!(only.units[0].state.is_owed());
            assert_eq!(
                left_by_run(journal, day, &only).unwrap().is_empty(),
                resumes
            );
            assert_eq!(
                daily_coverage::automatic_run_owes(journal, &only, "19990112").unwrap(),
                resumes
            );
            let before = work_retry::read(journal, &id).unwrap();
            assert_eq!(work_retry::daily::request(journal, &retry).is_ok(), resumes);
            if !resumes {
                assert_eq!(
                    work_retry::read(journal, &id).unwrap().is_some(),
                    before.is_some()
                );
                // A grant from before the input change cannot bypass discovery.
                work_retry::observe_held(journal, &retry, "talent_stage_failed", "old").unwrap();
                work_retry::request(journal, &retry).unwrap();
            }
            let queue = queue(journal);
            reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            assert_eq!(
                queue.contains_reference(&format!("supervisor-retry-daily-{day}-{id}")),
                resumes
            );
            queue.shutdown();
            let reservation = crate::daily::reserve_daily_attempt(
                journal,
                &unit.identity,
                &unit.evidence_revision,
                &unit.contract_digest,
                &serde_json::json!({}),
                "19990112",
                "second",
                false,
                false,
                2,
                &|| Ok(()),
            );
            assert_eq!(reservation.is_ok(), resumes, "{reservation:?}");
            let after =
                solstone_core_journal_io::observe_daily_unit_record(journal, &unit.identity)
                    .unwrap()
                    .unwrap();
            assert_eq!(after.receipts, record.receipts);
            if !resumes {
                assert_eq!(after, record);
            }
        }
    }

    /// `day`'s recording is thought and published and its other daily work is
    /// accepted, so its entity review is all it owes. Returns that review.
    fn day_owing_only_its_review(journal: &Path, day: &str) -> daily_coverage::UnitCoverage {
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        thought_without_receipt(journal, day, &["120000_60"]);
        let recording = journal.join("chronicle").join(day).join("notes/120000_60");
        std::fs::create_dir_all(recording.join("talents")).unwrap();
        std::fs::write(
            recording.join("talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        )
        .unwrap();
        // Its recording is thought and published, so a retry is ready to run.
        let input = solstone_core_system_health::newest_segment_input_ms(&recording).unwrap();
        solstone_core_system::segment_publication::publish(journal, &recording, input, |_, _| {
            Ok(())
        })
        .unwrap();
        let coverage = daily_coverage::read_daily_coverage(journal, day).unwrap();
        let review = coverage
            .units
            .iter()
            .find(|unit| {
                unit.identity.name == "entities:entities_review"
                    && !unit.evidence_revision.is_empty()
            })
            .cloned()
            .unwrap();
        make(journal, &coverage, |unit| unit.identity != review.identity);
        review
    }

    /// Save an accepted result for each of the day's units that `these` picks.
    fn make(
        journal: &Path,
        coverage: &daily_coverage::DailyCoverage,
        these: impl Fn(&daily_coverage::UnitCoverage) -> bool,
    ) {
        for unit in coverage.units.iter().filter(|unit| {
            these(unit) && !unit.evidence_revision.is_empty() && !unit.contract_digest.is_empty()
        }) {
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                unit.identity.clone(),
                &unit.evidence_revision,
                &unit.contract_digest,
            );
            record.status = solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput;
            record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
                evidence_revision: unit.evidence_revision.clone(),
                contract_digest: unit.contract_digest.clone(),
                status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
                packet_digest: Some("a".repeat(64)),
                generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
                receipts: Vec::new(),
                committed_at_ms: 1,
            });
            solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
        }
    }

    /// An entity review whose spent conflict a fresh preparation can clear is
    /// held as its own step, so the owner's retry on the health page reaches
    /// it; the day is not run, and the retry is.
    #[test]
    fn a_declined_review_conflict_is_held_for_the_owners_retry() {
        let root = fixture("local");
        let journal = root.path();
        let day = "19990110";
        let review = day_owing_only_its_review(journal, day);
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            review.identity.clone(),
            &review.evidence_revision,
            &review.contract_digest,
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
        record.reason_code = Some("daily_owner_conflict".into());
        record.owner_conflict_kind = Some("promotion_owner_state".into());
        record.failure_count = 2;
        solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
        let unit = Unit::Daily {
            day: day.into(),
            talent: review.identity.name.clone(),
            facet: review.identity.facet.clone(),
        };
        let id = unit.id().unwrap();
        let queue = queue(journal);
        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        let holds = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap()
            .holds
            .into_iter()
            .filter(|hold| hold.day == day)
            .collect::<Vec<_>>();
        assert_eq!(holds.len(), 1, "{holds:?}");
        assert_eq!(holds[0].retry_unit.as_deref(), Some(id.as_str()));
        assert!(!queue.contains_reference(&format!("supervisor-work-{day}-daily")));
        // The owner's retry, as the health page sends it, runs that one step.
        work_retry::request(journal, &unit).unwrap();
        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference(&format!("supervisor-retry-daily-{day}-{id}")));
        assert!(!queue.contains_reference(&format!("supervisor-work-{day}-daily")));
        queue.shutdown();
    }

    /// A review put off for the rest of a day is held that day. The next day
    /// its hold ends by itself and the day's own work is queued for it.
    #[test]
    fn a_review_put_off_until_the_next_day_is_queued_with_its_day() {
        let root = fixture("local");
        let journal = root.path();
        let day = "19990110";
        let review = day_owing_only_its_review(journal, day);
        let today = daily_coverage::local_day(journal, jiff::Timestamp::now());
        let yesterday = solstone_core_time::day_key(
            solstone_core_time::parse_day(&today)
                .unwrap()
                .yesterday()
                .unwrap(),
        );
        let put_off_on = |attempt_day: &str| {
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                review.identity.clone(),
                &review.evidence_revision,
                &review.contract_digest,
            );
            record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
            record.reason_code = Some("daily_owner_conflict".into());
            record.owner_conflict_kind = Some("merge_proposals_changed".into());
            record.failure_count = 2;
            record.attempt_day = Some(attempt_day.into());
            solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
        };
        let unit = Unit::Daily {
            day: day.into(),
            talent: review.identity.name.clone(),
            facet: review.identity.facet.clone(),
        };
        let id = unit.id().unwrap();
        let held = || work_retry::read(journal, &id).unwrap().unwrap().held;
        let queue = queue(journal);
        let days_work = format!("supervisor-work-{day}-daily");

        put_off_on(&today);
        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        assert!(held());
        assert!(!queue.contains_reference(&days_work));

        // The health page still offers the owner's retry until then, and
        // looking for it ends nothing.
        put_off_on(&yesterday);
        assert!(
            work_retry::daily::observe(journal, &unit)
                .unwrap()
                .is_some()
        );
        assert!(held());

        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        assert!(!held());
        assert!(queue.contains_reference(&days_work));
        queue.shutdown();
    }

    /// A step that spent its retries before an update changed how it is made, or
    /// that failed its own retry, waits for the owner. Its day's run would leave
    /// it, so the day isn't run for it, stays open, and says which step waits.
    /// The owner's retry runs the step by itself.
    #[test]
    fn a_day_owing_only_what_waits_for_its_retry_is_not_run() {
        use solstone_core_journal_io::DailyUnitStatus;
        use solstone_core_system_health::{
            FilesystemHealthLogSource, FilesystemSegmentSource, read_backlog_view,
        };
        for status in [DailyUnitStatus::Capped, DailyUnitStatus::Failed] {
            let root = fixture("local");
            let journal = root.path();
            let day = "19990110";
            let review = day_owing_only_its_review(journal, day);
            let unit = Unit::Daily {
                day: day.into(),
                talent: review.identity.name.clone(),
                facet: review.identity.facet.clone(),
            };
            let id = unit.id().unwrap();
            let evidence = work_retry::daily::evidence(journal, &unit).unwrap();
            // The same recordings, read by the version before.
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                review.identity.clone(),
                evidence.revision_under("earlier"),
                "earlier",
            );
            record.status = status;
            record.reason_code = Some("schema_invalid".into());
            record.failure_count = 3;
            solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
            if status == DailyUnitStatus::Failed {
                let input = evidence.retry_revision_under(work_retry::daily::INPUT_CONTRACT);
                work_retry::observe_held(journal, &unit, "schema_invalid", &input).unwrap();
            }

            let queue = queue(journal);
            let days_work = format!("supervisor-work-{day}-daily");
            let retry = format!("supervisor-retry-daily-{day}-{id}");
            reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            assert!(!queue.contains_reference(&days_work), "{status:?}");
            assert!(!queue.contains_reference(&retry), "{status:?}");
            let holds = solstone_core_system::work_inventory::read(journal)
                .unwrap()
                .unwrap()
                .holds;
            let step = holds
                .iter()
                .find(|hold| hold.retry_unit.as_deref() == Some(id.as_str()));
            assert_eq!(step.unwrap().reason, "schema_invalid", "{status:?}");
            assert!(
                daily_coverage::read_daily_coverage(journal, day)
                    .unwrap()
                    .state
                    .is_owed()
            );
            let backlog = read_backlog_view(
                &FilesystemHealthLogSource::new(journal),
                &FilesystemSegmentSource,
                journal,
                1,
                jiff::Timestamp::now(),
            )
            .unwrap();
            let waits = backlog.days[0]
                .why
                .iter()
                .find(|step| step.name == review.identity.name);
            assert_eq!(
                waits.and_then(|step| step.reason_code.as_deref()),
                Some("schema_invalid"),
                "{status:?}: {:?}",
                backlog.days[0].why
            );
            assert_eq!(backlog.days[0].state, "stuck", "{status:?}");
            assert_eq!((backlog.pending_days, backlog.stuck_days), (0, 1));

            work_retry::request(journal, &unit).unwrap();
            reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            assert!(queue.contains_reference(&retry), "{status:?}");
            assert!(!queue.contains_reference(&days_work), "{status:?}");
            queue.shutdown();
        }
    }

    /// An owner's ask for a day lasts until the day's activities are finished
    /// too, also while one waits for its next try. One that is out of tries
    /// doesn't keep the ask.
    #[test]
    fn an_ask_for_a_day_lasts_until_its_activities_are_finished() {
        use sha2::{Digest, Sha256};
        let root = fixture("local");
        let journal = root.path();
        let day = "19990110";
        day_owing_only_its_review(journal, day);
        let activities = journal.join("facets/work/activities");
        std::fs::create_dir_all(&activities).unwrap();
        std::fs::write(
            activities.join(format!("{day}.jsonl")),
            r#"{"id":"reading_090000","activity":"reading","segments":["120000_60"]}"#,
        )
        .unwrap();
        let coverage = daily_coverage::read_daily_coverage(journal, day).unwrap();
        make(journal, &coverage, |_| true);
        let coverage = daily_coverage::read_daily_coverage(journal, day).unwrap();
        assert!(coverage.state.is_current(), "{coverage:?}");

        let identity = crate::ActivityRetry {
            day: day.into(),
            facet: "work".into(),
            activity: "reading_090000".into(),
        };
        let unit = Unit::Activity {
            day: day.into(),
            facet: "work".into(),
            activity: identity.activity.clone(),
            talent: "participation".into(),
        };
        let input = work_retry::input::current(journal, &unit).unwrap();
        let directory = journal.join("health/activity-work");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!(
            "{:x}.json",
            Sha256::digest(serde_json::to_vec(&identity).unwrap())
        ));
        let work = |remaining: &[&str], parked: &[&str], next_attempt_ms: i64| {
            let record = serde_json::json!({
                "version": 1, "identity": identity, "input_hash": input, "remaining": remaining,
                "parked": parked, "uses": {}, "attempts": 1, "next_attempt_ms": next_attempt_ms,
            });
            std::fs::write(&path, record.to_string()).unwrap();
        };
        let queue = queue(journal);
        let still_asked = || {
            reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            work_intent::read(journal).unwrap().contains_key(day)
        };

        work_intent::register(journal, day, false).unwrap();
        let in_an_hour = jiff::Timestamp::now().as_millisecond() + 3_600_000;
        work(&["participation"], &[], in_an_hour);
        assert!(still_asked(), "waiting for its next try");
        work(&[], &[], 0);
        assert!(still_asked(), "due, with nothing left to run");

        // Out of tries, it is held, and the ask gives it one more.
        work(&["participation"], &["participation"], in_an_hour);
        assert!(still_asked(), "held, with the ask's own try to come");
        let held = work_retry::read(journal, &unit.id().unwrap());
        let grant = held.unwrap().unwrap();
        let grant = grant
            .permission(&input, work_retry::DECLARED_FIXES)
            .unwrap();
        let (reason, fixes) = ("activity_failed", work_retry::DECLARED_FIXES);
        work_retry::consume(journal, &unit, &grant, reason, &input, fixes).unwrap();
        work_retry::finish(journal, &unit, &grant, Some(reason)).unwrap();
        assert!(!still_asked(), "nothing is left to try");
        queue.shutdown();
    }

    /// The history walk re-senses an older day whose outputs were already made.
    /// Its outputs are re-made in band 5, right after its recordings, and hold
    /// the range until then. Its entity review reads the days before it, which
    /// the walk reaches later: that residual waits for band 6, so the walk
    /// passing those days never re-makes it again, and the range follows the
    /// walk. A pass in progress keeps showing the last finished line.
    #[test]
    fn a_resensed_old_day_is_remade_with_its_recordings_and_its_review_waits() {
        let root = fixture("local");
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        // The walk is on 19990101, an older day still owing a recording.
        segment(journal, "19990101", "120000_60");
        let walked = "19990110";
        thought_without_receipt(journal, walked, &["120000_60"]);
        let recording = journal
            .join("chronicle")
            .join(walked)
            .join("notes/120000_60");
        std::fs::create_dir_all(recording.join("talents")).unwrap();
        std::fs::write(
            recording.join("talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        )
        .unwrap();
        let save = |unit: &daily_coverage::UnitCoverage, evidence: &str| {
            let mut record = solstone_core_journal_io::DailyUnitRecord::new(
                unit.identity.clone(),
                evidence,
                &unit.contract_digest,
            );
            record.status = solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput;
            record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
                evidence_revision: evidence.into(),
                contract_digest: unit.contract_digest.clone(),
                status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
                packet_digest: Some("a".repeat(64)),
                generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
                receipts: Vec::new(),
                committed_at_ms: 1,
            });
            solstone_core_journal_io::save_daily_unit_record(journal, &record).unwrap();
        };
        let review =
            |unit: &daily_coverage::UnitCoverage| unit.identity.name == "entities:entities_review";
        let coverage = daily_coverage::read_daily_coverage(journal, walked).unwrap();
        let made: Vec<_> = coverage
            .units
            .iter()
            .filter(|unit| !unit.evidence_revision.is_empty() && !unit.contract_digest.is_empty())
            .cloned()
            .collect();
        assert!(made.iter().any(review));
        assert!(made.iter().any(|unit| !review(unit)));
        // Made from the earlier sensing: every made output's evidence changed.
        for unit in &made {
            save(unit, &"0".repeat(64));
        }
        // The walk's own day owes its never-made outputs in band 5.
        let walk_owed = daily_coverage::read_daily_coverage(journal, "19990101")
            .unwrap()
            .units
            .iter()
            .filter(|unit| unit.state.is_owed())
            .count() as u64;
        let queue = queue(journal);
        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        let inventory = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap();
        assert!(inventory.bands[4].daily_units_owed > walk_owed);
        assert_eq!(inventory.bands[5].daily_units_owed, 0);
        assert!(queue.contains_reference("supervisor-work-19990110-daily"));
        let history = inventory.history.clone().unwrap();
        assert_eq!(history.caught_up_since.as_deref(), Some("19990111"));
        // Its run re-makes the set, then the walk re-senses the days before it.
        queue.shutdown();
        let queue = super::tests::queue(journal);
        for unit in &made {
            save(unit, &unit.evidence_revision);
        }
        let residual = |coverage: &daily_coverage::DailyCoverage| {
            coverage
                .units
                .iter()
                .filter(|unit| unit.state.is_owed())
                .map(|unit| (unit.identity.name.clone(), unit.owed_by.clone()))
                .collect::<Vec<_>>()
        };
        let mut published = false;
        for older in ["19990109", "19990108", "19990103"] {
            solstone_core_facets::save_detected_entity(
                journal,
                "work",
                older,
                "Person",
                &format!("Wren {older}"),
                "Joined the launch call.",
            )
            .unwrap();
            let coverage = daily_coverage::read_daily_coverage(journal, walked).unwrap();
            assert_eq!(
                residual(&coverage),
                [(
                    "entities:entities_review".to_owned(),
                    Some("evidence_changed".to_owned())
                )]
            );
            assert_eq!(
                daily_priority(
                    priority(
                        walked,
                        None,
                        jiff::Timestamp::now()
                            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                            .date(),
                        None
                    ),
                    &coverage
                )
                .band,
                WorkBand::Remake
            );
            reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            let inventory = solstone_core_system::work_inventory::read(journal)
                .unwrap()
                .unwrap();
            assert_eq!(inventory.bands[4].daily_units_owed, walk_owed);
            assert_eq!(inventory.bands[5].daily_units_owed, 1);
            let history = inventory.history.clone().unwrap();
            if !published {
                // Owed only its publication, the recording does not wait for
                // the band-6 daily: it is published on its own, in band 5.
                assert!(queue.contains_reference("supervisor-work-19990110-notes-120000_60"));
                assert_eq!(history.caught_up_since.as_deref(), Some("19990111"));
                let input =
                    solstone_core_system_health::newest_segment_input_ms(&recording).unwrap();
                solstone_core_system::segment_publication::publish(
                    journal,
                    &recording,
                    input,
                    |_, _| Ok(()),
                )
                .unwrap();
                published = true;
                reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
            }
            let inventory = solstone_core_system::work_inventory::read(journal)
                .unwrap()
                .unwrap();
            let history = inventory.history.clone().unwrap();
            assert_eq!(history.caught_up_since.as_deref(), Some("19990102"));
            assert_eq!(history.segments_owed, 1);
        }
        let inventory = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap();
        let history = inventory.history.clone().unwrap();
        // Stop leaves the last durable snapshot intact; freshness is a read.
        assert_eq!(
            reconcile(journal, &queue, &AtomicBool::new(true)).unwrap_err(),
            "work discovery stopped"
        );
        let progress = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::to_value(&progress).unwrap(),
            serde_json::to_value(&inventory).unwrap()
        );
        assert_eq!(
            serde_json::to_value(&progress.history).unwrap(),
            serde_json::to_value(Some(history)).unwrap()
        );
        let mut old = progress;
        old.as_of_ms = 1;
        old.next_pass_ms = None;
        old.publish(journal).unwrap();
        assert_eq!(
            reconcile(journal, &queue, &AtomicBool::new(true)).unwrap_err(),
            "work discovery stopped"
        );
        let progress = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap();
        assert_eq!(
            serde_json::to_value(&progress).unwrap(),
            serde_json::to_value(&old).unwrap()
        );
        assert!(!progress.current_at(jiff::Timestamp::now().as_millisecond()));
        // A daily output never made on that newer day still holds the range.
        let unmade = made.iter().find(|unit| !review(unit)).unwrap();
        solstone_core_journal_io::save_daily_unit_record(
            journal,
            &solstone_core_journal_io::DailyUnitRecord::new(
                unmade.identity.clone(),
                &unmade.evidence_revision,
                &unmade.contract_digest,
            ),
        )
        .unwrap();
        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        let history = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap()
            .history
            .unwrap();
        assert_eq!(history.caught_up_since.as_deref(), Some("19990111"));
        queue.shutdown();
    }

    /// Top-ups move the next pass back. Readers hear the new time when the
    /// promised one arrives, once; with nothing moved, they hear nothing.
    #[cfg(feature = "full-tests")]
    #[test]
    fn a_resting_worker_wakes_for_each_early_reason_only_from_its_own_time() {
        let (_wake, receiver) = mpsc::sync_channel(1);
        let started = Instant::now();
        let ready = || true;
        let never = || false;
        // A reason already true still waits for its own time.
        assert!(rest(
            &receiver,
            Some(started + Duration::from_secs(30)),
            &[
                (started + Duration::from_millis(300), &ready),
                (started, &never),
            ],
        ));
        let woke = started.elapsed();
        assert!(woke >= Duration::from_millis(300), "{woke:?}");
        assert!(woke < Duration::from_secs(10), "{woke:?}");
        // With no early reason, the automatic pass is the wake.
        let due = Instant::now() + Duration::from_millis(200);
        assert!(rest(&receiver, Some(due), &[]));
        assert!(Instant::now() >= due);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn inspect_day_enqueues_archive_segment_by_coordinate_and_sets_work_band() {
        let root = fixture("local");
        let now = jiff::Timestamp::now();
        let today = daily_coverage::local_day(root.path(), now);
        let archive_key = "120000_60";
        let notes_key = "120100_60";

        // 1. Today: import.archive/<key> and notes/<key>
        let archive_dir = root
            .path()
            .join("chronicle")
            .join(&today)
            .join("import.archive")
            .join(archive_key);
        std::fs::create_dir_all(&archive_dir).unwrap();
        std::fs::write(archive_dir.join("audio.opus"), "audio").unwrap();
        std::fs::write(
            archive_dir.join("audio.jsonl"),
            "{}\n{\"start\":\"12:00:00\",\"text\":\"speech\"}\n",
        )
        .unwrap();

        let notes_dir = root
            .path()
            .join("chronicle")
            .join(&today)
            .join("notes")
            .join(notes_key);
        std::fs::create_dir_all(&notes_dir).unwrap();
        std::fs::write(notes_dir.join("audio.opus"), "audio").unwrap();

        let queue = queue(root.path());
        let policy = WorkPolicy::read(root.path()).unwrap();
        let mut report_today = WorkInventory::default();

        let mut archive_coords_today = BTreeSet::new();
        archive_coords_today.insert(Coordinate {
            day: today.clone(),
            stream: "import.archive".to_string(),
            segment: archive_key.to_string(),
        });

        let work_today = inspect_day(
            root.path(),
            &today,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &archive_coords_today,
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report_today,
            &|| Ok(()),
        )
        .unwrap();

        let archive_c = work_today
            .candidates
            .iter()
            .find(|c| c.request.reference.ends_with("import.archive-120000_60"))
            .expect("archive candidate");
        assert_eq!(archive_c.request.priority.unwrap().band, WorkBand::Import);

        let notes_c = work_today
            .candidates
            .iter()
            .find(|c| c.request.reference.ends_with("notes-120100_60"))
            .expect("notes candidate");
        assert_eq!(notes_c.request.priority.unwrap().band, WorkBand::Now);

        // 2. Day 19990101
        let past_day = "19990101";
        let past_archive_dir = root
            .path()
            .join("chronicle")
            .join(past_day)
            .join("import.archive")
            .join(archive_key);
        std::fs::create_dir_all(&past_archive_dir).unwrap();
        std::fs::write(past_archive_dir.join("audio.opus"), "audio").unwrap();
        std::fs::write(
            past_archive_dir.join("audio.jsonl"),
            "{}\n{\"start\":\"12:00:00\",\"text\":\"speech\"}\n",
        )
        .unwrap();

        let mut report_past_empty = WorkInventory::default();
        let work_past_empty = inspect_day(
            root.path(),
            past_day,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report_past_empty,
            &|| Ok(()),
        )
        .unwrap();
        assert!(
            !work_past_empty
                .candidates
                .iter()
                .any(|c| c.request.reference.contains("import.archive"))
        );

        let mut past_archive_coords = BTreeSet::new();
        past_archive_coords.insert(Coordinate {
            day: past_day.to_string(),
            stream: "import.archive".to_string(),
            segment: archive_key.to_string(),
        });
        let mut report_past_set = WorkInventory::default();
        let work_past_set = inspect_day(
            root.path(),
            past_day,
            &queue,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &past_archive_coords,
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report_past_set,
            &|| Ok(()),
        )
        .unwrap();

        let past_archive_c = work_past_set
            .candidates
            .iter()
            .find(|c| c.request.reference.ends_with("import.archive-120000_60"))
            .expect("past archive candidate");
        assert_eq!(
            past_archive_c.request.priority.unwrap().band,
            WorkBand::Import
        );
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn pending_archive_defers_coverage_without_claiming_finished_history() {
        use solstone_core_import::audio_archive::claims::{
            register_pending_tile, retire_pending_tile,
        };
        let root = fixture("local");
        let day = "19990101";
        let selected = root
            .path()
            .join("chronicle")
            .join(day)
            .join("import.archive/120000_60");
        std::fs::create_dir_all(&selected).unwrap();
        std::fs::write(selected.join("audio.opus"), "audio").unwrap();
        std::fs::write(
            selected.join("audio.jsonl"),
            "{}\n{\"start\":\"12:00:00\",\"text\":\"speech\"}\n",
        )
        .unwrap();
        segment(root.path(), day, "120100_60");
        let other = root
            .path()
            .join("chronicle")
            .join(day)
            .join("import.archive/130000_300");
        std::fs::create_dir_all(&other).unwrap();
        let poison = other.join("unselected-source");
        std::os::unix::fs::symlink(root.path().join("absent"), &poison).unwrap();
        // Positive control: the old daily evidence projection reaches this sibling.
        assert!(daily_coverage::read_daily_coverage(root.path(), day).is_err());
        std::fs::create_dir_all(root.path().join("imports")).unwrap();
        use solstone_core_import::audio_archive::{
            AudioArchiveMemberInput, AudioArchiveSettings, DurationInput, MemberStartEvidence,
            plan_audio_archive,
            record::{plan_to_record, save_audio_archive_record},
        };
        let plan = plan_audio_archive(
            &[AudioArchiveMemberInput {
                original_relative_name: "other.opus".into(),
                byte_len: 1,
                sha256: "a".repeat(64),
                duration: DurationInput::Milliseconds(1000),
                start: MemberStartEvidence {
                    instant: Some("1999-01-01T13:00:00Z".into()),
                    ..Default::default()
                },
                run_note: None,
            }],
            &jiff::tz::TimeZone::UTC,
            AudioArchiveSettings {
                qualifier: "archive".into(),
                archive_identity: "fixture".into(),
            },
        )
        .unwrap();
        save_audio_archive_record(root.path(), "19990101_010101", &plan_to_record(&plan)).unwrap();

        register_pending_tile(root.path(), "19990101_010101", day, "130000_300").unwrap();
        let q = queue(root.path());
        let policy = WorkPolicy::read(root.path()).unwrap();
        let coords = BTreeSet::from([Coordinate {
            day: day.into(),
            stream: "import.archive".into(),
            segment: "120000_60".into(),
        }]);
        let mut report = WorkInventory::default();
        let work = inspect_day(
            root.path(),
            day,
            &q,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &coords,
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert!(!work.daily_current);
        assert!(work.history.archive_pending);
        assert!(
            work.candidates
                .iter()
                .any(|c| c.request.reference.ends_with("import.archive-120000_60"))
        );
        assert!(
            work.candidates
                .iter()
                .any(|c| c.request.reference.ends_with("notes-120100_60"))
        );
        assert!(!work.candidates.iter().any(|c| {
            c.request
                .cmd
                .as_wire()
                .iter()
                .any(|arg| arg == "--daily-only")
        }));
        assert!(
            report
                .holds
                .iter()
                .any(|h| h.day == day && h.reason == "segment_prerequisites")
        );
        let daily = task(
            day,
            None,
            priority(
                day,
                None,
                jiff::Timestamp::now()
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .date(),
                None,
            ),
            None,
        );
        assert!(!still_owed(root.path(), &daily, None, &|| Ok(())).unwrap());
        let unit = Unit::Daily {
            day: day.into(),
            talent: "schedule".into(),
            facet: None,
        };
        work_retry::observe_held(root.path(), &unit, "fixture", "input").unwrap();
        let mut retry = daily.clone();
        let mut wire = retry.request.cmd.as_wire().to_vec();
        wire.extend(["--retry-unit".into(), unit.id().unwrap()]);
        retry.request.cmd = TaskArgv::from_wire(wire).unwrap();
        assert!(!still_owed(root.path(), &retry, None, &|| Ok(())).unwrap());
        // Even a selected Ready tile cannot release the day's other pending
        // archive prerequisite or complete its outstanding owner intent.
        thought_without_receipt(root.path(), day, &["120000_60"]);
        std::fs::remove_dir_all(&selected).unwrap();
        std::fs::rename(
            root.path()
                .join("chronicle")
                .join(day)
                .join("notes/120000_60"),
            &selected,
        )
        .unwrap();
        for entry in
            std::fs::read_dir(root.path().join("chronicle").join(day).join("health")).unwrap()
        {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "jsonl") {
                let text = std::fs::read_to_string(&path)
                    .unwrap()
                    .replace("\"stream\":\"notes\"", "\"stream\":\"import.archive\"");
                std::fs::write(path, text).unwrap();
            }
        }
        // The day has an entity review to make too, which its own run takes up
        // whatever another step waits for.
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        std::fs::create_dir_all(selected.join("talents")).unwrap();
        std::fs::write(
            selected.join("talents/facets.json"),
            r#"[{"facet":"work"}]"#,
        )
        .unwrap();
        let input = solstone_core_system_health::newest_segment_input_ms(&selected).unwrap();
        solstone_core_system::segment_publication::publish(
            root.path(),
            &selected,
            input,
            |_, _| Ok(()),
        )
        .unwrap();
        let intent = work_intent::register(root.path(), day, false).unwrap();
        let mut report = WorkInventory::default();
        let work = inspect_day(
            root.path(),
            day,
            &q,
            Some(&intent),
            DaySources {
                imports: &[],
                archive_coordinates: &coords,
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert!(work.completed_segments.contains(&Coordinate {
            day: day.into(),
            stream: "import.archive".into(),
            segment: "120000_60".into()
        }));
        assert!(!work.daily_current);
        assert!(work.history.archive_pending);
        assert_eq!(work_intent::read(root.path()).unwrap()[day].id, intent.id);
        let days = BTreeMap::from([(day.to_string(), root.path().join("chronicle").join(day))]);
        let reports = BTreeMap::from([(day.to_string(), report)]);
        let mut total = WorkInventory::default();
        aggregate(&mut total, &reports, &[], &[], &days, 1);
        let history = history_progress(
            &total,
            &BTreeMap::from([(day.to_string(), (work.history, false))]),
            jiff::Timestamp::now()
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .date(),
            None,
        );
        assert_eq!(history.caught_up_since.as_deref(), Some("19990102"));
        assert!(history.sample.is_none());
        assert!(history.net_per_hour.is_none());
        assert!(
            total
                .holds
                .iter()
                .any(|h| h.reason == "segment_prerequisites")
        );
        reconcile(root.path(), &q, &AtomicBool::new(false)).unwrap();
        assert_eq!(work_intent::read(root.path()).unwrap()[day].id, intent.id);
        let published = solstone_core_system::work_inventory::read(root.path())
            .unwrap()
            .unwrap();
        let history = published.history.unwrap();
        assert!(history.sample.is_none());
        assert!(history.net_per_hour.is_none());
        assert!(
            published
                .holds
                .iter()
                .any(|h| h.day == day && h.reason == "segment_prerequisites")
        );
        // Clearing the final indexed prerequisite restores the actual coverage
        // read. The poisoned source must still be visible as an error then.
        retire_pending_tile(root.path(), "19990101_010101", day, "130000_300").unwrap();
        assert!(
            inspect_day(
                root.path(),
                day,
                &q,
                None,
                DaySources {
                    imports: &[],
                    archive_coordinates: &coords,
                    roots: None,
                    coverage_pass: None,
                    day_health: None,
                    ask: Default::default(),
                },
                policy,
                &mut WorkInventory::default(),
                &|| Ok(())
            )
            .is_err()
        );
        assert!(still_owed(root.path(), &daily, None, &|| Ok(())).is_err());
        std::fs::remove_file(poison).unwrap();
        let work = inspect_day(
            root.path(),
            day,
            &q,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &coords,
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut WorkInventory::default(),
            &|| Ok(()),
        )
        .unwrap();
        assert!(!work.history.archive_pending);
        assert!(
            !work.daily_current,
            "ordinary unsensed segment still blocks daily readiness"
        );
        assert!(!work.candidates.iter().any(|c| {
            c.request
                .cmd
                .as_wire()
                .iter()
                .any(|arg| arg == "--daily-only")
        }));
        assert!(!still_owed(root.path(), &daily, None, &|| Ok(())).unwrap());
        let coverage = daily_coverage::read_daily_coverage(root.path(), day).unwrap();
        let covered = coverage
            .units
            .iter()
            .find(|u| !u.evidence_revision.is_empty())
            .unwrap();
        let valid_unit = Unit::Daily {
            day: day.into(),
            talent: covered.identity.name.clone(),
            facet: covered.identity.facet.clone(),
        };
        let evidence = work_retry::daily::evidence(root.path(), &valid_unit).unwrap();
        let mut capped = solstone_core_journal_io::DailyUnitRecord::new(
            work_retry::daily::identity(&valid_unit).unwrap(),
            &evidence.revision,
            &evidence.contract,
        );
        capped.status = solstone_core_journal_io::DailyUnitStatus::Capped;
        capped.reason_code = Some("schema_invalid".into());
        solstone_core_journal_io::save_daily_unit_record(root.path(), &capped).unwrap();
        let owner = work_retry::daily::request(root.path(), &valid_unit).unwrap();
        let mut valid_retry = daily.clone();
        let mut wire = valid_retry.request.cmd.as_wire().to_vec();
        wire.extend([
            "--retry-unit".into(),
            valid_unit.id().unwrap(),
            "--retry-cause".into(),
            format!("owner:{owner}"),
        ]);
        valid_retry.request.cmd = TaskArgv::from_wire(wire).unwrap();
        assert!(
            !still_owed(root.path(), &valid_retry, None, &|| Ok(())).unwrap(),
            "ordinary prerequisite also holds a genuinely granted daily retry"
        );
        std::fs::remove_dir_all(
            root.path()
                .join("chronicle")
                .join(day)
                .join("notes/120100_60"),
        )
        .unwrap();
        let work = inspect_day(
            root.path(),
            day,
            &q,
            Some(&intent),
            DaySources {
                imports: &[],
                archive_coordinates: &coords,
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut WorkInventory::default(),
            &|| Ok(()),
        )
        .unwrap();
        assert!(
            work.candidates.iter().any(|c| c
                .request
                .cmd
                .as_wire()
                .iter()
                .any(|arg| arg == "--daily-only")),
            "last archive prerequisite released and real daily work is admitted"
        );
        assert!(still_owed(root.path(), &daily, None, &|| Ok(())).unwrap());
        assert!(
            still_owed(root.path(), &valid_retry, None, &|| Ok(())).unwrap(),
            "granted daily retry resumes once prerequisites are Ready"
        );
        register_pending_tile(root.path(), "19990101_010101", day, "130000_300").unwrap();
        assert!(
            !still_owed(root.path(), &valid_retry, None, &|| Ok(())).unwrap(),
            "pending archive also holds a valid retry grant"
        );
        retire_pending_tile(root.path(), "19990101_010101", day, "130000_300").unwrap();
        assert!(still_owed(root.path(), &valid_retry, None, &|| Ok(())).unwrap());
    }

    #[cfg(all(unix, feature = "full-tests"))]
    #[test]
    fn exact_candidate_recheck_does_not_read_unrelated_segments() {
        use std::os::unix::fs::PermissionsExt;
        let root = fixture("local");
        let day = "19990101";
        segment(root.path(), day, "120000_60");
        let sibling = root
            .path()
            .join("chronicle")
            .join(day)
            .join("notes/130000_60");
        std::fs::create_dir_all(&sibling).unwrap();
        std::fs::write(sibling.join("audio.opus"), "audio").unwrap();
        std::fs::set_permissions(&sibling, std::fs::Permissions::from_mode(0o000)).unwrap();
        let same_key = root
            .path()
            .join("chronicle")
            .join(day)
            .join("import.archive/120000_60");
        std::fs::create_dir_all(&same_key).unwrap();
        std::fs::write(same_key.join("audio.opus"), "other audio").unwrap();
        let whole = solstone_core_system_health::scan_day(
            &solstone_core_system_health::FilesystemSegmentSource,
            root.path(),
            day,
            jiff::Timestamp::now(),
        );
        let ordinary = task(
            day,
            Some(("120000_60", "notes")),
            priority(
                day,
                Some("120000_60"),
                jiff::Timestamp::now()
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .date(),
                None,
            ),
            None,
        );
        let archive = task(
            day,
            Some(("120000_60", "import.archive")),
            priority(
                day,
                Some("120000_60"),
                jiff::Timestamp::now()
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .date(),
                None,
            ),
            None,
        );
        let ordinary_result = still_owed(root.path(), &ordinary, None, &|| Ok(()));
        let archive_result = still_owed(root.path(), &archive, None, &|| Ok(()));
        std::fs::set_permissions(&sibling, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            whole.is_err(),
            "positive control requires denied sibling traversal"
        );
        assert!(ordinary_result.unwrap());
        assert!(archive_result.unwrap());
        thought_without_receipt(root.path(), day, &["120000_60"]);
        assert!(
            still_owed(root.path(), &ordinary, None, &|| Ok(())).unwrap(),
            "thought output still owes publication"
        );
        let target = root
            .path()
            .join("chronicle")
            .join(day)
            .join("notes/120000_60");
        let input = solstone_core_system_health::newest_segment_input_ms(&target).unwrap();
        solstone_core_system::segment_publication::publish(root.path(), &target, input, |_, _| {
            Ok(())
        })
        .unwrap();
        assert!(
            !still_owed(root.path(), &ordinary, None, &|| Ok(())).unwrap(),
            "Ready target is not requeued"
        );
        assert!(
            still_owed(root.path(), &archive, None, &|| Ok(())).unwrap(),
            "same-key archive remains independently owed"
        );
        std::fs::remove_dir_all(&target).unwrap();
        assert!(!still_owed(root.path(), &ordinary, None, &|| Ok(())).unwrap());
        thought_without_receipt(root.path(), day, &["120000_60"]);
        std::fs::remove_dir_all(&same_key).unwrap();
        std::fs::rename(&target, &same_key).unwrap();
        for entry in
            std::fs::read_dir(root.path().join("chronicle").join(day).join("health")).unwrap()
        {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "jsonl") {
                let text = std::fs::read_to_string(&path)
                    .unwrap()
                    .replace("\"stream\":\"notes\"", "\"stream\":\"import.archive\"");
                std::fs::write(path, text).unwrap();
            }
        }
        assert!(
            still_owed(root.path(), &archive, None, &|| Ok(())).unwrap(),
            "archive thinking alone still owes publication"
        );
        let input = solstone_core_system_health::newest_segment_input_ms(&same_key).unwrap();
        solstone_core_system::segment_publication::publish(
            root.path(),
            &same_key,
            input,
            |_, _| Ok(()),
        )
        .unwrap();
        assert!(
            !still_owed(root.path(), &archive, None, &|| Ok(())).unwrap(),
            "Ready archive target is not requeued"
        );
        assert!(
            !still_owed(root.path(), &ordinary, None, &|| Ok(())).unwrap(),
            "other stream does not borrow archive readiness"
        );
        std::fs::remove_dir_all(same_key).unwrap();
        assert!(!still_owed(root.path(), &archive, None, &|| Ok(())).unwrap());
        assert!(!still_owed(root.path(), &ordinary, None, &|| Ok(())).unwrap());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn corrupt_archive_barrier_does_not_admit_daily_work() {
        let root = fixture("local");
        std::fs::create_dir_all(root.path().join("imports")).unwrap();
        std::fs::write(
            solstone_core_import::audio_archive::claim_db_path(root.path()),
            "not sqlite",
        )
        .unwrap();
        let day = "19990101";
        let candidate = task(
            day,
            None,
            priority(
                day,
                None,
                jiff::Timestamp::now()
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .date(),
                None,
            ),
            None,
        );
        assert!(still_owed(root.path(), &candidate, None, &|| Ok(())).is_err());
        assert!(
            inspect_day(
                root.path(),
                day,
                &queue(root.path()),
                None,
                DaySources {
                    imports: &[],
                    archive_coordinates: &BTreeSet::new(),
                    roots: None,
                    coverage_pass: None,
                    day_health: None,
                    ask: Default::default(),
                },
                WorkPolicy::read(root.path()).unwrap(),
                &mut WorkInventory::default(),
                &|| Ok(())
            )
            .is_err()
        );
    }

    #[test]
    fn talent_retries_reuses_prelisted_holds_and_picks_up_newly_observed_ids() {
        let root = tempfile::tempdir().unwrap();
        let day = "20260812";
        let seg_dir = root
            .path()
            .join("chronicle")
            .join(day)
            .join("audio/120000_60");
        std::fs::create_dir_all(seg_dir.join("talents")).unwrap();
        std::fs::write(seg_dir.join("audio.jsonl"), "{}\n").unwrap();
        std::fs::write(seg_dir.join("talents/sense.json"), "{}").unwrap();

        let prelisted_unit = Unit::Segment {
            day: day.into(),
            stream: "audio".into(),
            segment: "120000_60".into(),
            talent: "documents".into(),
            direct: false,
        };
        let prelisted_input = work_retry::input::current(root.path(), &prelisted_unit).unwrap();
        work_retry::observe_held(
            root.path(),
            &prelisted_unit,
            "schema_invalid",
            &prelisted_input,
        )
        .unwrap();
        let (initial_records, errors) = work_retry::list(root.path());
        assert!(errors.is_empty());
        assert_eq!(initial_records.len(), 1);

        // A second hold observed mid-pass (after the pass-top `work_retry::list`).
        let newly_observed_unit = Unit::Segment {
            day: day.into(),
            stream: "audio".into(),
            segment: "120000_60".into(),
            talent: "entities".into(),
            direct: false,
        };
        let newly_observed_id = newly_observed_unit.id().unwrap();
        let newly_observed_input =
            work_retry::input::current(root.path(), &newly_observed_unit).unwrap();
        work_retry::observe_held(
            root.path(),
            &newly_observed_unit,
            "schema_invalid",
            &newly_observed_input,
        )
        .unwrap();

        let mut report = WorkInventory::default();
        let mut perm_activities = 0;
        let _tasks = talent_retries(
            root.path(),
            day,
            Some(&initial_records),
            std::slice::from_ref(&newly_observed_id),
            None,
            &[],
            WorkPolicy::read(root.path()).unwrap(),
            crate::owner_asks::DayAsk::default(),
            &mut perm_activities,
            &mut BTreeMap::new(),
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        let hold_ids: BTreeSet<_> = report
            .holds
            .iter()
            .filter_map(|h| h.retry_unit.as_ref())
            .cloned()
            .collect();
        assert!(hold_ids.contains(&prelisted_unit.id().unwrap()));
        assert!(hold_ids.contains(&newly_observed_id));
        assert_eq!(hold_ids.len(), 2);
    }

    #[test]
    fn activity_only_folder_segment_schedules_zero_talents_even_with_owner_facet() {
        let root = fixture("local");
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "#4A6FA5", "", None)
            .unwrap();
        let stream = "laptop_folder_0123456789ab";
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join(format!("streams/{stream}.json")),
            serde_json::json!({
                "name": stream,
                "kind": "observer",
                "host": null,
                "platform": null,
                "created_at": 1,
                "last_day": null,
                "last_segment": null,
                "seq": 1,
                "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "source": "folder_0123456789ab"
            })
            .to_string(),
        )
        .unwrap();

        let day = "20260812";
        let seg_dir = root
            .path()
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("140000_300");
        std::fs::create_dir_all(seg_dir.join("talents")).unwrap();
        std::fs::write(seg_dir.join("events.jsonl"), "").unwrap();
        std::fs::write(
            seg_dir.join("talents/folder_activity.json"),
            serde_json::json!({
                "v": 1,
                "folder_id": "downloads-1",
                "folder_name": "Downloads",
                "owner_facet": "work",
                "events": []
            })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            seg_dir.join("talents/screen_text.md"),
            "## 01:00 · Folder: Downloads\n- Added installer\\.dmg\n",
        )
        .unwrap();
        std::fs::write(
            seg_dir.join("talents/facets.json"),
            r#"[{"facet":"work","level":"high"}]"#,
        )
        .unwrap();

        assert!(solstone_core_segment::is_activity_only_folder_dir(&seg_dir));
        let (_, screen_ranges, scanned) = solstone_core_system_health::scan_day(
            &solstone_core_system_health::FilesystemSegmentSource,
            root.path(),
            day,
            jiff::Timestamp::now(),
        )
        .unwrap();
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].types, vec!["folder_activity"]);
        assert!(!screen_ranges.is_empty());
        assert!(
            solstone_core_system::activity_state::active_facets(root.path(), day)
                .unwrap()
                .is_empty(),
            "activity-only folder segments must not wake daily facet talents"
        );
        let work = inspect_day(
            root.path(),
            day,
            &queue(root.path()),
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            WorkPolicy::read(root.path()).unwrap(),
            &mut WorkInventory::default(),
            &|| Ok(()),
        )
        .unwrap();
        assert!(
            work.candidates.is_empty(),
            "activity-only folder segment must schedule zero talents, got {} candidates",
            work.candidates.len()
        );
    }

    #[test]
    fn transaction_single_short_payee_schedules_today_and_in_import_history() {
        let root = fixture("local");
        let journal = root.path();
        let stream = "lunchmoney.123.1";
        let today = solstone_core_time::day_key(owner_today(journal));
        for day in ["20200110", today.as_str()] {
            let dir = journal
                .join("chronicle")
                .join(day)
                .join(stream)
                .join("000000_300");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("transaction_rows.jsonl"),
                r#"{"payee":"SQ *CAFE #123"}"#,
            )
            .unwrap();
            let work = inspect_day(
                journal,
                day,
                &queue(journal),
                None,
                DaySources {
                    imports: &[],
                    archive_coordinates: &BTreeSet::new(),
                    roots: None,
                    coverage_pass: None,
                    day_health: None,
                    ask: Default::default(),
                },
                WorkPolicy::read(journal).unwrap(),
                &mut WorkInventory::default(),
                &|| Ok(()),
            )
            .unwrap();
            let task = work
                .candidates
                .iter()
                .find(|c| c.request.reference.contains("000000_300"))
                .expect("transaction segment work");
            assert_eq!(
                task.request.priority.unwrap().band == WorkBand::Import,
                day == "20200110"
            );
            let command = task.request.cmd.as_wire();
            assert!(command.iter().any(|arg| arg == stream));
            assert!(command.iter().any(|arg| arg == "--repair-segment"));
        }
    }

    #[test]
    fn content_folder_segment_from_past_day_schedules_in_import_band_and_preserves_owner_facet() {
        let root = fixture("local");
        for (slug, title) in [("work", "Work"), ("personal", "Personal")] {
            solstone_core_facets::create_facet(root.path(), slug, title, "", "#4A6FA5", "", None)
                .unwrap();
        }
        let stream = "laptop_folder_0123456789ab";
        std::fs::create_dir_all(root.path().join("streams")).unwrap();
        std::fs::write(
            root.path().join(format!("streams/{stream}.json")),
            serde_json::json!({
                "name": stream,
                "kind": "observer",
                "host": null,
                "platform": null,
                "created_at": 1,
                "last_day": null,
                "last_segment": null,
                "seq": 1,
                "cid": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "source": "folder_0123456789ab"
            })
            .to_string(),
        )
        .unwrap();

        let day = "20200110";
        let seg_dir = root
            .path()
            .join("chronicle")
            .join(day)
            .join(stream)
            .join("140000_300");
        std::fs::create_dir_all(seg_dir.join("talents")).unwrap();
        std::fs::write(
            seg_dir.join("note_transcript.md"),
            "# notes/plan.md\n\nMet about launch.\n",
        )
        .unwrap();
        std::fs::write(
            seg_dir.join("talents/folder_activity.json"),
            serde_json::json!({
                "v": 1,
                "folder_id": "notes-1",
                "folder_name": "Notes",
                "owner_facet": "work",
                "events": []
            })
            .to_string(),
        )
        .unwrap();

        assert!(!solstone_core_segment::is_activity_only_folder_dir(
            &seg_dir
        ));
        let work = inspect_day(
            root.path(),
            day,
            &queue(root.path()),
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            WorkPolicy::read(root.path()).unwrap(),
            &mut WorkInventory::default(),
            &|| Ok(()),
        )
        .unwrap();
        let seg_task = work
            .candidates
            .iter()
            .find(|c| c.request.reference.contains("140000_300"))
            .expect("content-bearing folder segment schedules segment work");
        assert_eq!(seg_task.request.priority.unwrap().band, WorkBand::Import);

        let inventory =
            solstone_core_facets::observe_declared_facet_inventory(root.path()).unwrap();
        let merged = crate::segment::merge_folder_owner_facet(
            &seg_dir,
            serde_json::json!([{ "facet": "personal", "level": "high" }]),
            &inventory,
        );
        let names: BTreeSet<_> = merged
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v["facet"].as_str())
            .collect();
        assert!(names.contains("personal"), "{merged}");
        assert!(names.contains("work"), "owner facet preserved: {merged}");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(unix)]
    #[test]
    fn fresh_supervisor_discovers_a_received_photo_without_an_observing_notice() {
        use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW};
        use std::io::Read;
        use std::os::unix::net::UnixListener;
        let root = fixture("local");
        let journal = root.path();
        let segment = journal.join("chronicle/20200615/photos/101600_0");
        std::fs::create_dir_all(&segment).unwrap();
        std::fs::write(segment.join(LIBRARY_PHOTO_INPUT), b"{}").unwrap();
        std::fs::write(segment.join(LIBRARY_PHOTO_RAW), b"received reduced copy").unwrap();

        // A sender cannot leave a prior event at this fresh socket.
        std::fs::create_dir_all(journal.join("health")).unwrap();
        let listener = UnixListener::bind(journal.join("health/callosum.sock")).unwrap();
        listener.set_nonblocking(true).unwrap();
        // No engine is selected; the handler can still record an explicit
        // thinking-off outcome. The supervisor must wake the live pool.
        std::fs::write(journal.join("config/journal.json"), b"{}").unwrap();
        let queue = queue(journal);
        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        let (mut socket, _) = listener.accept().expect("ordinary media notice");
        let mut bytes = Vec::new();
        socket.read_to_end(&mut bytes).unwrap();
        let event: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(event["tract"], "observe");
        assert_eq!(event["event"], "observing");
        assert_eq!(event["stream"], "photos");
        assert_eq!(event["segment"], "101600_0");
        assert_eq!(event["files"], serde_json::json!([LIBRARY_PHOTO_RAW]));
        assert!(!queue.contains_reference("supervisor-work-20200615-photos-101600_0"));
        assert!(!queue.contains_reference("supervisor-work-20200615-daily"));
        let inventory = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap();
        assert_eq!(inventory.bands[3].segments_owed, 1);

        // A different, already-thought recording on this day may close over
        // its own work while the still remains private.
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"providers":{"active":{"provider":"local","model":"fixture"}}}"#,
        )
        .unwrap();
        thought_without_receipt(journal, "20200615", &["130000_600"]);
        reconcile(journal, &queue, &AtomicBool::new(false)).unwrap();
        assert!(queue.contains_reference("supervisor-work-20200615-daily"));
        let owed = solstone_core_system_health::day_unpublished_segments(journal, "20200615")
            .unwrap()
            .unwrap();
        assert_eq!(owed.len(), 1);
        assert!(owed[0].ends_with("130000_600"));

        // The same coordinate can also hold an independent recording. Simulate
        // a crash which has already materialized the pending photo's transcript.
        std::fs::write(segment.join("audio.wav"), b"unprocessed speech").unwrap();
        std::fs::write(segment.join("image_transcript.md"), "PRIVATE STILL READING").unwrap();
        let mixed = self::queue(journal);
        reconcile(journal, &mixed, &AtomicBool::new(false)).unwrap();
        assert!(mixed.contains_reference("supervisor-work-20200615-photos-101600_0"));
        let state = solstone_core_system_health::read_segment_data_state(
            journal,
            "20200615",
            "101600_0",
            Some("photos"),
            jiff::Timestamp::now(),
        );
        assert_eq!(
            state.0,
            BTreeMap::from([("audio".into(), "pending".into())])
        );

        crate::repair::notify_unfinished_recordings(journal, "20200615", "101600_0").unwrap();
        let mut independent = false;
        while let Ok((mut notice, _)) = listener.accept() {
            let mut bytes = Vec::new();
            notice.read_to_end(&mut bytes).unwrap();
            let row: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            independent |= row["tract"] == "observe"
                && row["event"] == "observing"
                && row["files"] == serde_json::json!(["audio.wav"]);
        }
        assert!(
            independent,
            "unprocessed audio was offered to the live pool"
        );
        std::fs::write(
            segment.join("audio.jsonl"),
            "{}\n{\"start\":\"00:00:00\",\"text\":\"independent speech\"}\n",
        )
        .unwrap();
        let state = solstone_core_system_health::read_segment_data_state(
            journal,
            "20200615",
            "101600_0",
            Some("photos"),
            jiff::Timestamp::now(),
        );
        assert!(solstone_core_system_health::segment_fully_sensed(&state));
        let (text, _, _) = solstone_core_transcripts::cluster_period_for_terminal_sense_with_memory(
            journal,
            "20200615",
            "101600_0",
            &solstone_core_transcripts::Sources {
                transcripts: true,
                percepts: true,
                talents: solstone_core_transcripts::TalentSource::Disabled,
                voices: None,
                heard_owner: None,
                candidate_labels: None,
                strava_tiles: false,
            },
            Some("photos"),
        );
        assert!(text.text.contains("independent speech"), "{}", text.text);
        assert!(!text.text.contains("PRIVATE STILL READING"));
    }

    #[test]
    fn historical_import_email_schedules_in_band_four_and_honors_backfill_pause() {
        let root = fixture("local");
        let journal = root.path();
        let old_day = "20200615";
        let seg_dir = journal.join(format!("chronicle/{old_day}/import.email/101600_300"));
        std::fs::create_dir_all(&seg_dir).unwrap();
        std::fs::write(
            seg_dir.join("conversation_transcript.jsonl"),
            concat!(
                "{\"source\":\"email\",\"provider\":\"gmail\",\"run_id\":\"email-1\",\"email\":{\"account\":\"maya@example.com\"}}\n",
                "{\"start\":\"00:00:00\",\"sent_at\":\"2020-06-15T16:16:00Z\",\"speaker\":\"You\",\"is_owner\":true,\"to\":[\"Casey\"],\"subject\":\"Project kickoff\",\"text\":\"Let us kick off the project next Monday morning with the full design packet.\"}\n"
            ),
        )
        .unwrap();

        // 1. Without backfill_paused: segment enters Band 4 (WorkBand::Import), counts in
        // bands[3], and is queued for segment repair; no daily task is queued.
        let q = queue(journal);
        reconcile(journal, &q, &AtomicBool::new(false)).unwrap();
        let inv = solstone_core_system::work_inventory::read(journal)
            .unwrap()
            .unwrap();
        assert_eq!(
            inv.bands[3].segments_owed, 1,
            "import.email at age>0 must populate Band 4 (imports and older history)"
        );
        assert_eq!(
            inv.bands[4].segments_owed, 0,
            "import.email at age>0 must not spill into Band 5 (completing history)"
        );
        assert!(
            q.contains_reference(&format!(
                "supervisor-work-{old_day}-import.email-101600_300"
            )),
            "historical email segment must queue when backfill is unpaused"
        );
        q.shutdown();

        // 2. With processing.backfill_paused = true: Band 4 holds the email segment and does not queue it.
        solstone_core_journal_config_write::mutate_journal_config(
            journal,
            solstone_core_journal_io::LockOptions::default(),
            |cfg| {
                cfg.insert(
                    "processing".to_owned(),
                    serde_json::json!({"backfill_paused": true}),
                );
                solstone_core_journal_config_write::JournalConfigMutation {
                    changed: true,
                    value: (),
                }
            },
        )
        .unwrap();
        let q_paused = queue(journal);
        reconcile(journal, &q_paused, &AtomicBool::new(false)).unwrap();
        assert!(
            !q_paused.contains_reference(&format!(
                "supervisor-work-{old_day}-import.email-101600_300"
            )),
            "backfill_paused must pause historical import.email segments"
        );
        q_paused.shutdown();
    }

    #[test]
    fn a_post_or_a_chat_waits_for_its_pictures_unless_nothing_can_read_them() {
        use solstone_core_format::content::segment_items::{AttachmentStateRecord, STATE_FILE};
        let post = ("import.facebook", "social_transcript.md");
        let chat = (
            "import.facebook_messenger.0123456789ab",
            "conversation_transcript.jsonl",
        );
        for ((stream, file), engine) in [(post, true), (post, false), (chat, true), (chat, false)] {
            let root = fixture("local");
            let journal = root.path();
            if !engine {
                std::fs::write(
                    journal.join("config/journal.json"),
                    r#"{"identity":{"timezone":"UTC"}}"#,
                )
                .unwrap();
            }
            let dir = journal
                .join("chronicle/20200615")
                .join(stream)
                .join("101600_300");
            let id = "1a".repeat(32);
            let item = dir.join("items").join(&id);
            std::fs::create_dir_all(&item).unwrap();
            std::fs::write(
                dir.join(file),
                if stream == "import.facebook" {
                    "**10:16 · post**\n\nWe took the early ferry and watched the kites all morning."
                } else {
                    "{\"imported\":{\"id\":\"20261203_010000\"}}\n{\"start\":\"00:00:00\",\"speaker\":\"Sam\",\"is_owner\":false,\"text\":\"We took the early ferry and watched the kites all morning.\"}\n"
                },
            )
            .unwrap();
            std::fs::write(dir.join(format!("att_{id}.jpg")), b"raw").unwrap();
            let q = queue(journal);
            let now = jiff::Timestamp::now();
            let inspect = || {
                let caps = EmailAttachmentCapabilities::default();
                inspect_day_with_capabilities(
                    journal,
                    "20200615",
                    &q,
                    None,
                    DaySources {
                        imports: &[],
                        archive_coordinates: &BTreeSet::new(),
                        roots: None,
                        coverage_pass: None,
                        day_health: None,
                        ask: Default::default(),
                    },
                    WorkPolicy::read(journal).unwrap(),
                    &mut WorkInventory::default(),
                    &|| Ok(()),
                    &caps,
                )
                .unwrap()
            };
            let notice = vec![(
                stream.to_owned(),
                "101600_300".to_owned(),
                vec![format!("att_{id}.jpg")],
            )];
            let unread = inspect();
            assert!(unread.candidates.is_empty());
            assert_eq!(unread.pending_email_attachments, notice);

            // Parked because no engine was chosen.
            std::fs::write(
                item.join(STATE_FILE),
                serde_json::to_vec(&AttachmentStateRecord {
                    state: "pending".into(),
                    wait: Some("blocked".into()),
                    thinking_off: Some(true),
                    retry_after: Some(now.as_second() + 3600),
                    ..Default::default()
                })
                .unwrap(),
            )
            .unwrap();
            let parked = inspect();
            if engine {
                assert!(parked.candidates.is_empty(), "thought about before reading");
                assert_eq!(parked.pending_email_attachments, notice);
                // An engine that takes no pictures: due again, and holding nothing.
                let refused = AttachmentStateRecord {
                    state: "pending".into(),
                    wait: Some("blocked".into()),
                    retry_after: Some(now.as_second() - 1),
                    ..Default::default()
                };
                std::fs::write(item.join(STATE_FILE), serde_json::to_vec(&refused).unwrap())
                    .unwrap();
                for _ in 0..10 {
                    let pass = inspect();
                    assert_eq!(pass.candidates.len(), 1);
                    assert_eq!(pass.pending_email_attachments, notice);
                }
                // One that does has read the first of two.
                let read = dir.join("items").join("2b".repeat(32));
                std::fs::create_dir_all(&read).unwrap();
                std::fs::write(read.join("image_transcript.md"), "a kite").unwrap();
                assert!(
                    inspect().candidates.is_empty(),
                    "thought about once a picture"
                );
                std::fs::remove_file(dir.join(format!("att_{id}.jpg"))).unwrap();
                std::fs::remove_file(item.join(STATE_FILE)).unwrap();
                std::fs::write(item.join("image_transcript.md"), "a boat").unwrap();
                assert_eq!(inspect().candidates.len(), 1);
            } else {
                assert!(parked.pending_email_attachments.is_empty());
            }
            q.shutdown();
        }
    }

    #[test]
    fn planner_holds_thinking_for_unread_email_attachments_and_wakes_blocked_on_engine_change() {
        use solstone_core_format::content::segment_items::{
            AttachmentStateRecord, ITEMS_DIR, STATE_FILE,
        };

        let root = fixture("local");
        let journal = root.path();
        let old_day = "20200615";
        let seg_dir = journal.join(format!("chronicle/{old_day}/import.email/101600_300"));
        std::fs::create_dir_all(&seg_dir).unwrap();
        std::fs::write(
            seg_dir.join("conversation_transcript.jsonl"),
            concat!(
                "{\"source\":\"email\",\"provider\":\"gmail\",\"run_id\":\"email-1\",\"email\":{\"account\":\"maya@example.com\"}}\n",
                "{\"start\":\"00:00:00\",\"sent_at\":\"2020-06-15T16:16:00Z\",\"speaker\":\"You\",\"is_owner\":true,\"to\":[\"Casey\"],\"subject\":\"Kickoff\",\"text\":\"Attached is the kickoff deck for next week.\"}\n"
            ),
        )
        .unwrap();

        let id = "1a".repeat(32);
        let fname = format!("att_{id}.pdf");
        std::fs::write(seg_dir.join(&fname), b"%PDF-1.7").unwrap();

        let now = jiff::Timestamp::now();
        let q = queue(journal);
        let run_inspect = || {
            let mut report = WorkInventory::default();
            let caps = EmailAttachmentCapabilities::default();
            let policy = WorkPolicy::read(journal).unwrap();
            let work = inspect_day_with_capabilities(
                journal,
                old_day,
                &q,
                None,
                DaySources {
                    imports: &[],
                    archive_coordinates: &BTreeSet::new(),
                    roots: None,
                    coverage_pass: None,
                    day_health: None,
                    ask: Default::default(),
                },
                policy,
                &mut report,
                &|| Ok(()),
                &caps,
            )
            .unwrap();
            (work, report)
        };

        // Unread attachment: holds segment/daily think candidates and queues notice.
        let (work, _report) = run_inspect();
        assert!(
            work.candidates.is_empty(),
            "unread email attachment must hold thinking candidates"
        );
        assert_eq!(
            work.pending_email_attachments,
            vec![(
                "import.email".to_owned(),
                "101600_300".to_owned(),
                vec![fname.clone()]
            )]
        );

        // Waiting with thinking_off: true and future retry_after unblocks thinking,
        // and wakes early because fixture("local") has a thinking engine configured!
        let item_dir = seg_dir.join(ITEMS_DIR).join(&id);
        std::fs::create_dir_all(&item_dir).unwrap();
        std::fs::write(
            item_dir.join(STATE_FILE),
            serde_json::to_vec(&AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("blocked".into()),
                thinking_off: Some(true),
                retry_after: Some(now.as_second() + 3600),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let (work2, _) = run_inspect();
        assert!(
            work2
                .candidates
                .iter()
                .any(|c| c.request.reference.contains("101600_300")),
            "waiting attachment must unblock segment thinking"
        );
        assert_eq!(
            work2.pending_email_attachments,
            vec![(
                "import.email".to_owned(),
                "101600_300".to_owned(),
                vec![fname.clone()]
            )],
            "thinking_off attachment must wake early once an engine is configured"
        );

        // Waiting with thinking_off: false and future retry_after stays calm (no premature notice).
        std::fs::write(
            item_dir.join(STATE_FILE),
            serde_json::to_vec(&AttachmentStateRecord {
                state: "pending".into(),
                settled: false,
                wait: Some("blocked".into()),
                thinking_off: Some(false),
                retry_after: Some(now.as_second() + 3600),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let (work3, _) = run_inspect();
        assert!(!work3.candidates.is_empty());
        assert!(work3.pending_email_attachments.is_empty());

        // Closed deferred processing gate suppresses notice emission and keeps thinking blocked while unread.
        std::fs::remove_file(item_dir.join(STATE_FILE)).unwrap();
        solstone_core_journal_config_write::mutate_journal_config(
            journal,
            solstone_core_journal_io::LockOptions::default(),
            |cfg| {
                cfg.insert(
                    "processing".to_owned(),
                    serde_json::json!({
                        "mode": "deferred",
                        "gate": {
                            "time_window": {"enabled": false, "start": "01:00", "end": "02:00"},
                            "display_powersave": {"enabled": false}
                        }
                    }),
                );
                solstone_core_journal_config_write::JournalConfigMutation {
                    changed: true,
                    value: (),
                }
            },
        )
        .unwrap();
        let (work4, _) = run_inspect();
        assert!(work4.candidates.is_empty());
        assert!(work4.pending_email_attachments.is_empty());
        q.shutdown();
    }

    #[test]
    fn retiring_settled_strava_documents_record_does_not_reseed_hold_while_non_strava_does() {
        use solstone_core_format::content::strava_body::STRAVA_STREAM;
        use solstone_core_journal_io::JournalRoot;
        use solstone_core_journal_io::operational_log::{OplogFormat, create_oplog_at};
        use std::io::Write;

        let root = fixture("local");
        let journal = root.path();
        let day = "19990101";

        let strava_seg = journal
            .join("chronicle")
            .join(day)
            .join(STRAVA_STREAM)
            .join("120000_60");
        let notes_seg = journal
            .join("chronicle")
            .join(day)
            .join("notes")
            .join("120500_60");
        for seg in [&strava_seg, &notes_seg] {
            std::fs::create_dir_all(seg.join("talents")).unwrap();
            std::fs::write(
                seg.join("talents/sense.json"),
                r#"{"density":"active","content_type":"work"}"#,
            )
            .unwrap();
            std::fs::write(seg.join("activity_transcript.md"), "activity text\n").unwrap();
        }

        // Prove scan_day actually surfaces the STRAVA_STREAM segment (non-vacuity).
        let (_, _, scanned) = solstone_core_system_health::scan_day(
            &solstone_core_system_health::FilesystemSegmentSource,
            journal,
            day,
            jiff::Timestamp::now(),
        )
        .unwrap();
        assert!(
            scanned
                .iter()
                .any(|seg| seg.stream == STRAVA_STREAM && seg.key == "120000_60"),
            "scan_day must surface the Strava fixture segment: {scanned:?}"
        );
        assert!(
            scanned
                .iter()
                .any(|seg| seg.stream == "notes" && seg.key == "120500_60"),
            "scan_day must surface the non-Strava twin: {scanned:?}"
        );

        // Seed floor-capped `documents` health logs (6 trailing failures over >2h)
        // for both segments.
        let mut log = create_oplog_at(
            JournalRoot::open(journal).unwrap(),
            "think",
            "segment",
            OplogFormat::Jsonl,
            &solstone_core_time::at_offset(
                solstone_core_time::parse_day(day)
                    .unwrap()
                    .at(12, 0, 0, 0)
                    .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                    .unwrap()
                    .timestamp(),
                jiff::tz::Offset::UTC,
            ),
        )
        .unwrap();
        let base_ts: i64 = 1_760_000_000_000;
        for (stream, key) in [(STRAVA_STREAM, "120000_60"), ("notes", "120500_60")] {
            for attempt in 0..6 {
                let ts = base_ts + attempt * 3_600_000;
                let use_id = format!("use-{stream}-{attempt}");
                writeln!(
                    log,
                    "{}",
                    serde_json::json!({
                        "event": "talent.dispatch",
                        "ts": ts,
                        "mode": "segment",
                        "stream": stream,
                        "segment": key,
                        "name": "documents",
                        "use_id": use_id,
                    })
                )
                .unwrap();
                writeln!(
                    log,
                    "{}",
                    serde_json::json!({
                        "event": "talent.fail",
                        "ts": ts + 1,
                        "mode": "segment",
                        "stream": stream,
                        "segment": key,
                        "name": "documents",
                        "use_id": use_id,
                        "reason_code": "floor_failed",
                    })
                )
                .unwrap();
            }
        }

        // Seed settled (`observe_held` then `reconcile_accepted`) `documents` records
        // for both segments, then retire them via housekeeping.
        let strava_unit = Unit::Segment {
            day: day.into(),
            stream: STRAVA_STREAM.into(),
            segment: "120000_60".into(),
            talent: "documents".into(),
            direct: false,
        };
        let notes_unit = Unit::Segment {
            day: day.into(),
            stream: "notes".into(),
            segment: "120500_60".into(),
            talent: "documents".into(),
            direct: false,
        };
        for unit in [&strava_unit, &notes_unit] {
            let input = work_retry::input::current(journal, unit).unwrap();
            work_retry::observe_held(journal, unit, "floor_failed", &input).unwrap();
            work_retry::reconcile_accepted(journal, unit).unwrap();
        }
        let retired =
            work_retry::retire_inert_at_checked(journal, base_ts + 100_000_000, &|| Ok(()))
                .unwrap();
        assert_eq!(retired.records_removed, 2);
        assert!(
            work_retry::read(journal, &strava_unit.id().unwrap())
                .unwrap()
                .is_none()
        );
        assert!(
            work_retry::read(journal, &notes_unit.id().unwrap())
                .unwrap()
                .is_none()
        );

        let q = queue(journal);
        let policy = WorkPolicy::read(journal).unwrap();
        let mut report = WorkInventory::default();
        inspect_day(
            journal,
            day,
            &q,
            None,
            DaySources {
                imports: &[],
                archive_coordinates: &BTreeSet::new(),
                roots: None,
                coverage_pass: None,
                day_health: None,
                ask: Default::default(),
            },
            policy,
            &mut report,
            &|| Ok(()),
        )
        .unwrap();
        assert!(report.unreadable.is_empty(), "{:?}", report.unreadable);
        assert!(
            work_retry::read(journal, &strava_unit.id().unwrap())
                .unwrap()
                .is_none(),
            "retired Strava documents record must not be re-seeded as held"
        );
        assert!(
            work_retry::read(journal, &notes_unit.id().unwrap())
                .unwrap()
                .is_some_and(|record| record.held),
            "non-Strava positive twin must still re-seed held from capped floor logs"
        );
        q.shutdown();
    }

    fn seed_thought_segment_for_transient(
        journal: &Path,
        day: &str,
        stream: &str,
        segment: &str,
        direct: bool,
    ) -> (PathBuf, Unit, String) {
        let dir = if direct {
            journal.join("chronicle").join(day).join(segment)
        } else {
            journal
                .join("chronicle")
                .join(day)
                .join(stream)
                .join(segment)
        };
        std::fs::create_dir_all(dir.join("talents")).unwrap();
        std::fs::write(
            dir.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"Synthetic meeting notes.\"}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("talents/sense.json"),
            r#"{"density":"active","content_type":"work","facets":[{"facet":"work"}],"entities":[{"name":"Ada","context":"Design"}]}"#,
        )
        .unwrap();
        let unit = Unit::Segment {
            day: day.into(),
            stream: stream.into(),
            segment: segment.into(),
            talent: "entities:detection".into(),
            direct,
        };
        let input = work_retry::input::current(journal, &unit).unwrap();
        (dir, unit, input)
    }

    #[test]
    fn transient_retry_discovery_preflight_policy_and_rest_floor() {
        let root = fixture("local");
        let journal = root.path();
        let now_ms = jiff::Timestamp::now().as_millisecond();
        let today_str = daily_coverage::local_day(journal, jiff::Timestamp::now());
        let (_dir, unit, input) =
            seed_thought_segment_for_transient(journal, &today_str, "desktop", "090000_60", false);
        let id = unit.id().unwrap();

        // 1. Future next_retry_ms: excluded from holds, not enqueued, sets earliest_next_retry_ms.
        work_retry::record_transient_retry_checked(
            journal,
            &unit,
            &input,
            "trust_lock_busy",
            now_ms,
            &|| Ok(()),
        )
        .unwrap();
        let expected_due = work_retry::read(journal, &id)
            .unwrap()
            .unwrap()
            .next_retry_ms
            .unwrap();
        let q = queue(journal);
        let stopped = AtomicBool::new(false);
        let backlog = reconcile_pass(journal, &q, &stopped, true).unwrap();
        let published = backlog.published.as_ref().unwrap();
        assert!(
            published.holds.is_empty(),
            "pending transient retry must not appear in WorkInventory.holds: {:?}",
            published.holds
        );
        assert!(
            !backlog
                .offered
                .iter()
                .any(|t| t.request.cmd.as_wire().iter().any(|a| a == &id)),
            "future pending transient retry must not be enqueued yet"
        );
        assert_eq!(backlog.earliest_next_retry_ms, Some(expected_due));

        // 2. Due transient retry: enqueued with --retry-cause transient:1 and still_owed is Ok(true).
        work_retry::reconcile_accepted_checked(journal, &unit, &|| Ok(())).unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &unit,
            &input,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        let backlog_due = reconcile_pass(journal, &q, &stopped, true).unwrap();
        assert!(backlog_due.published.as_ref().unwrap().holds.is_empty());
        let offered = backlog_due
            .offered
            .iter()
            .find(|t| t.request.cmd.as_wire().iter().any(|a| a == &id))
            .expect("due pending transient retry must be enqueued")
            .clone();
        assert!(
            offered
                .request
                .cmd
                .as_wire()
                .windows(2)
                .any(|w| w[0] == "--retry-cause" && w[1] == "transient:1"),
            "cmd={:?}",
            offered.request.cmd.as_wire()
        );
        assert!(still_owed(journal, &offered, None, &|| Ok(())).unwrap());

        // Mismatched transient count -> Ok(false).
        let mut wrong_count = offered.clone();
        let mut wire = wrong_count.request.cmd.as_wire().to_vec();
        *wire.last_mut().unwrap() = "transient:2".into();
        wrong_count.request.cmd = TaskArgv::from_wire(wire).unwrap();
        assert!(!still_owed(journal, &wrong_count, None, &|| Ok(())).unwrap());

        // from_scratch and owner_stopped both reject still_owed -> Ok(false).
        work_intent::register(journal, &today_str, true).unwrap();
        assert!(!still_owed(journal, &offered, None, &|| Ok(())).unwrap());
        work_intent::stop_rebuilds(journal).unwrap();
        assert!(!still_owed(journal, &offered, None, &|| Ok(())).unwrap());

        // Non-tracked units (Unit::Daily, Unit::Activity, documents) reject transient cause cleanly.
        for bad_unit in [
            Unit::Daily {
                day: today_str.clone(),
                talent: "entities_review".into(),
                facet: Some("work".into()),
            },
            Unit::Activity {
                day: today_str.clone(),
                facet: "work".into(),
                activity: "act-1".into(),
                talent: "activity".into(),
            },
            Unit::Segment {
                day: today_str.clone(),
                stream: "desktop".into(),
                segment: "090000_60".into(),
                talent: "documents".into(),
                direct: false,
            },
        ] {
            let bad_id = bad_unit.id().unwrap();
            work_retry::record_transient_retry_checked(
                journal,
                &bad_unit,
                "inp",
                "trust_lock_busy",
                now_ms - 300_000,
                &|| Ok(()),
            )
            .unwrap();
            let bad_task = retry_task(
                None,
                "talent",
                &today_str,
                &bad_id,
                "transient:1",
                WorkPriority {
                    band: WorkBand::Now,
                    source_time: 1,
                },
            );
            assert!(
                !still_owed(journal, &bad_task, None, &|| Ok(())).unwrap(),
                "non-tracked unit {bad_unit:?} must be rejected cleanly by still_owed"
            );
        }

        // 3. WorkDiscovery rest floor & cap clamping with synthetic pass = 30s (floor = 90s, cap = 270s).
        let pass = Duration::from_secs(30);
        let base_ms = 1_760_000_000_000_i64;
        assert_eq!(
            automatic_rest_duration(pass, base_ms, Some(base_ms + 30_000)),
            Duration::from_secs(90)
        );
        assert_eq!(
            automatic_rest_duration(pass, base_ms, Some(base_ms + 150_000)),
            Duration::from_secs(150)
        );
        assert_eq!(
            automatic_rest_duration(pass, base_ms, Some(base_ms + 400_000)),
            Duration::from_secs(270)
        );
        assert_eq!(
            automatic_rest_duration(pass, base_ms, None),
            Duration::from_secs(270)
        );
        q.shutdown();
    }

    #[test]
    fn transient_retry_own_keys_preserves_import_syncing_source_and_work_intent() {
        use solstone_core_import::publish::{
            IndexPublicationOutcomes, PUBLICATION_SCHEMA, PublicationRecord, PublicationStatus,
            SegmentBindingOutcome, SegmentPublicationOutcome, write_publication_record,
        };

        let root = fixture("openai");
        let journal = root.path();
        let now_ms = jiff::Timestamp::now().as_millisecond();
        let policy = WorkPolicy::read(journal).unwrap();
        assert_eq!(
            policy.lane,
            solstone_core_system::work_policy::ThinkingLane::OwnKeys
        );
        assert!(!policy.history_confirmed);

        // (a) Historical imported segment + day (age > 7d): stays in Band 4 (Import),
        //     excluded from fulfilled_segments AND fulfilled_days until retry clears.
        let mark_sensed = |day: &str, stream: &str, seg: &str| {
            use solstone_core_journal_io::{
                JournalRoot,
                operational_log::{OplogFormat, create_oplog_at},
            };
            use std::io::Write;
            let mut log = create_oplog_at(
                JournalRoot::open(journal).unwrap(),
                "think",
                "segment",
                OplogFormat::Jsonl,
                &solstone_core_time::at_offset(
                    solstone_core_time::parse_day(day)
                        .unwrap()
                        .at(12, 0, 0, 0)
                        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                        .unwrap()
                        .timestamp(),
                    jiff::tz::Offset::UTC,
                ),
            )
            .unwrap();
            let sensed = jiff::Timestamp::now().as_millisecond() + 3_600_000;
            let row = serde_json::json!({
                "event": "sense.complete",
                "ts": sensed,
                "mode": "segment",
                "stream": stream,
                "segment": seg,
                "density": "idle"
            });
            writeln!(log, "{row}").unwrap();
        };
        let import_day = "20240519";
        let (import_dir, import_unit, import_input) = seed_thought_segment_for_transient(
            journal,
            import_day,
            "import.walk",
            "090000_60",
            false,
        );
        mark_sensed(import_day, "import.walk", "090000_60");
        // Mark segment as already published so ordinary inspection counts it in completed_segments.
        let newest = solstone_core_system_health::newest_segment_input_ms(&import_dir).unwrap();
        solstone_core_system::segment_publication::publish_checked(
            journal,
            &import_dir,
            newest,
            |_, _| Ok(()),
            &|| Ok(()),
        )
        .unwrap();
        let import_id = import_unit.id().unwrap();
        let pub_dir = journal.join("imports/walk");
        std::fs::create_dir_all(&pub_dir).unwrap();
        write_publication_record(
            Some(&pub_dir),
            &PublicationRecord {
                schema: PUBLICATION_SCHEMA.into(),
                status: PublicationStatus::Success,
                segments: vec![SegmentPublicationOutcome {
                    day: import_day.into(),
                    stream: "import.walk".into(),
                    segment: "090000_60".into(),
                    outcome: SegmentBindingOutcome::Bound {
                        prev_day: None,
                        prev_segment: None,
                        seq: 1,
                    },
                    body_only: false,
                }],
                indexing: IndexPublicationOutcomes::default(),
                day_markers: Vec::new(),
            },
        )
        .unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &import_unit,
            &import_input,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();

        // (b) Historical syncing-source (import.email) and import.archive segments under OwnKeys (!history_confirmed).
        let sync_day = "20240520";
        let (_sync_dir, sync_unit, sync_input) = seed_thought_segment_for_transient(
            journal,
            sync_day,
            "import.email",
            "100000_60",
            false,
        );
        let sync_id = sync_unit.id().unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &sync_unit,
            &sync_input,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        let archive_day = "20240521";
        let (_arc_dir, arc_unit, arc_input) = seed_thought_segment_for_transient(
            journal,
            archive_day,
            "import.archive",
            "110000_60",
            false,
        );
        let arc_id = arc_unit.id().unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &arc_unit,
            &arc_input,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();

        // (c) Historical owner-requested (WorkIntent) day: stays in Band 2 (Waiting) and
        //     WorkIntent is NOT prematurely retired while pending transient retry is active.
        let intent_day = "20240522";
        let (intent_dir, intent_unit, intent_input) =
            seed_thought_segment_for_transient(journal, intent_day, "desktop", "120000_60", false);
        mark_sensed(intent_day, "desktop", "120000_60");
        let intent_newest =
            solstone_core_system_health::newest_segment_input_ms(&intent_dir).unwrap();
        solstone_core_system::segment_publication::publish_checked(
            journal,
            &intent_dir,
            intent_newest,
            |_, _| Ok(()),
            &|| Ok(()),
        )
        .unwrap();
        let intent_id = intent_unit.id().unwrap();
        let intent = work_intent::register(journal, intent_day, false).unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &intent_unit,
            &intent_input,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();

        // (d) Unpermitted Band 5 historical desktop segment (no import, no intent): permission_held
        //     and does NOT trigger early wake when future.
        let unperm_day = "20240523";
        let (_u_dir, unperm_unit, unperm_input) =
            seed_thought_segment_for_transient(journal, unperm_day, "desktop", "130000_60", false);
        let unperm_id = unperm_unit.id().unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &unperm_unit,
            &unperm_input,
            "trust_lock_busy",
            now_ms,
            &|| Ok(()),
        )
        .unwrap();

        let q = queue(journal);
        let stopped = AtomicBool::new(false);
        let backlog = reconcile_pass(journal, &q, &stopped, true).unwrap();
        let find_band = |uid: &str| {
            backlog
                .offered
                .iter()
                .find(|t| t.request.cmd.as_wire().iter().any(|a| a == uid))
                .and_then(|t| t.request.priority.map(|p| p.band))
        };
        assert_eq!(find_band(&import_id), Some(WorkBand::Import));
        assert_eq!(find_band(&sync_id), Some(WorkBand::Import));
        assert_eq!(find_band(&arc_id), Some(WorkBand::Import));
        assert_eq!(find_band(&intent_id), Some(WorkBand::Waiting));
        assert_eq!(find_band(&unperm_id), None);
        assert_eq!(
            backlog.earliest_next_retry_ms, None,
            "unpermitted Band 5 pending retry must not schedule an early automatic wake"
        );
        // Import segment & day stay unfulfilled, and WorkIntent stays active while retry is pending.
        let remaining_imports = solstone_core_import::thinking::read(journal)
            .unwrap()
            .imports;
        assert!(
            remaining_imports.iter().any(|imp| {
                imp.segments.contains(&Coordinate {
                    day: import_day.into(),
                    stream: "import.walk".into(),
                    segment: "090000_60".into(),
                }) && imp.days.contains(import_day)
            }),
            "import segment/day must stay unfulfilled while transient retry is active"
        );
        assert_eq!(
            work_intent::read(journal)
                .unwrap()
                .get(intent_day)
                .map(|i| i.id.as_str()),
            Some(intent.id.as_str()),
            "WorkIntent must not retire while transient retry is active"
        );

        // Once the import's transient retry resolves, the next pass fulfills the import segment normally.
        work_retry::reconcile_accepted_checked(journal, &import_unit, &|| Ok(())).unwrap();
        let _ = reconcile_pass(journal, &q, &stopped, true).unwrap();
        let after_imports = solstone_core_import::thinking::read(journal)
            .unwrap()
            .imports;
        assert!(
            !after_imports.iter().any(|imp| {
                imp.segments.contains(&Coordinate {
                    day: import_day.into(),
                    stream: "import.walk".into(),
                    segment: "090000_60".into(),
                })
            }),
            "import segment must fulfill once its transient retry settles"
        );
        q.shutdown();
    }

    #[test]
    fn transient_retry_owner_wakeup_rereads_and_clears_obsolete_early_wake() {
        let now_ms = jiff::Timestamp::now().as_millisecond();

        // Case A: owner_wakeup re-reads a newly written pending transient retry AND clears it
        //         when cleared before wakeup -> Backlog.earliest_next_retry_ms == None.
        for clear_before_wakeup in [true, false] {
            let root = fixture("local");
            let journal = root.path();
            let day1 = "20261208";
            let day2 = "20261209";
            let (_d1, unit1, input1) =
                seed_thought_segment_for_transient(journal, day1, "desktop", "090000_60", false);
            let (_d2, _unit2, _input2) =
                seed_thought_segment_for_transient(journal, day2, "desktop", "090000_60", false);
            let id1 = unit1.id().unwrap();
            work_retry::record_transient_retry_checked(
                journal,
                &unit1,
                &input1,
                "trust_lock_busy",
                now_ms,
                &|| Ok(()),
            )
            .unwrap();
            let expected_due = work_retry::read(journal, &id1)
                .unwrap()
                .unwrap()
                .next_retry_ms
                .unwrap();

            // Trigger an owner_wakeup on day1 AFTER day1 has already been inspected once
            // in the pass (day2 is newest so inspected first, then day1, then checkpoint
            // registers a new WorkIntent on day1 causing owner_wakeup re-inspection!).
            let fired = AtomicBool::new(false);
            let q = queue(journal);
            let stopped = AtomicBool::new(false);
            INSPECTED_DAYS.with(|d| d.borrow_mut().clear());
            let backlog = reconcile_pass_with_roots(journal, &q, &stopped, true, None, &|| {
                let saw_day1 = INSPECTED_DAYS.with(|d| d.borrow().iter().any(|day| day == day1));
                if saw_day1 && !fired.swap(true, Ordering::SeqCst) {
                    if clear_before_wakeup {
                        work_retry::reconcile_accepted_checked(journal, &unit1, &|| Ok(()))?;
                    }
                    let _ = work_intent::register(journal, day1, false)?;
                }
                Ok(())
            })
            .unwrap();
            assert!(fired.load(Ordering::SeqCst));
            if clear_before_wakeup {
                assert_eq!(
                    backlog.earliest_next_retry_ms, None,
                    "owner_wakeup clearing day's transient retry must drop its early-wake deadline"
                );
            } else {
                assert_eq!(
                    backlog.earliest_next_retry_ms,
                    Some(expected_due),
                    "negative twin: uncleared day must retain its early-wake deadline"
                );
            }
            q.shutdown();
        }
    }

    #[test]
    fn transient_retry_stale_dismissal_vs_unreadable_io_polarity_across_planner_and_preflight() {
        let root = fixture("local");
        let journal = root.path();
        let now_ms = jiff::Timestamp::now().as_millisecond();
        let day = "20261209";

        // 1. Stale pure record (missing segment) -> unlinked, no unreadable, still_owed Ok(false).
        let missing_unit = Unit::Segment {
            day: day.into(),
            stream: "desktop".into(),
            segment: "080000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let missing_id = missing_unit.id().unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &missing_unit,
            "sense-missing",
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        let missing_task = retry_task(
            None,
            "talent",
            day,
            &missing_id,
            "transient:1",
            WorkPriority {
                band: WorkBand::Now,
                source_time: 1,
            },
        );
        assert!(!still_owed(journal, &missing_task, None, &|| Ok(())).unwrap());

        // 2. Stale non-pure record (tombstoned segment) -> clears next_retry_ms, preserves consumed.
        let (del_dir, del_unit, del_input) =
            seed_thought_segment_for_transient(journal, day, "desktop", "081000_60", false);
        let del_id = del_unit.id().unwrap();
        work_retry::observe_held(journal, &del_unit, "talent_stage_failed", &del_input).unwrap();
        let owner_ask = work_retry::request(journal, &del_unit).unwrap();
        let grant = work_retry::read(journal, &del_id)
            .unwrap()
            .unwrap()
            .permission(&del_input, work_retry::DECLARED_FIXES)
            .unwrap();
        work_retry::consume(
            journal,
            &del_unit,
            &grant,
            "talent_stage_failed",
            &del_input,
            work_retry::DECLARED_FIXES,
        )
        .unwrap();
        work_retry::finish_as_transient_retry_checked(
            journal,
            &del_unit,
            &grant,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        std::fs::write(del_dir.join("tombstone.json"), b"{}").unwrap();

        // 3. Stale pure record (missing sense.json on live segment) -> unlinked cleanly.
        let (nosense_dir, nosense_unit, nosense_input) =
            seed_thought_segment_for_transient(journal, day, "desktop", "082000_60", false);
        let nosense_id = nosense_unit.id().unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &nosense_unit,
            &nosense_input,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        std::fs::remove_file(nosense_dir.join("talents/sense.json")).unwrap();

        let q = queue(journal);
        let stopped = AtomicBool::new(false);
        let backlog = reconcile_pass(journal, &q, &stopped, false).unwrap();
        assert!(
            backlog.published.as_ref().unwrap().unreadable.is_empty(),
            "stale dismissal must not report unreadable: {:?}",
            backlog.published.as_ref().unwrap().unreadable
        );
        assert!(work_retry::read(journal, &missing_id).unwrap().is_none());
        assert!(work_retry::read(journal, &nosense_id).unwrap().is_none());
        let del_after = work_retry::read(journal, &del_id).unwrap().unwrap();
        assert!(!del_after.is_pending_transient_retry());
        assert!(del_after.consumed.contains(&format!("owner:{owner_ask}")));

        // 4. Unreadable cases (cross-platform: regular file at segment_dir, regular file at talents,
        //    OwnerDeletionState::Occupied regular file .removing_<seg>; Unix: symlink segment_dir & chmod 000 talents):
        //    must report unreadable, NOT dismiss, and still_owed must propagate Err.
        let mut unreadable_units = Vec::new();

        // 4a. Regular file at segment_dir.
        let file_seg_unit = Unit::Segment {
            day: day.into(),
            stream: "desktop".into(),
            segment: "083000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let file_seg_path = file_seg_unit.segment_directory(journal).unwrap();
        std::fs::create_dir_all(file_seg_path.parent().unwrap()).unwrap();
        std::fs::write(&file_seg_path, b"not-a-dir").unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &file_seg_unit,
            "sense-file-seg",
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        unreadable_units.push(file_seg_unit);

        // 4b. Regular file at talents/.
        let file_tal_unit = Unit::Segment {
            day: day.into(),
            stream: "desktop".into(),
            segment: "084000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let file_tal_dir = file_tal_unit.segment_directory(journal).unwrap();
        std::fs::create_dir_all(&file_tal_dir).unwrap();
        std::fs::write(file_tal_dir.join("talents"), b"not-a-dir").unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &file_tal_unit,
            "sense-file-tal",
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        unreadable_units.push(file_tal_unit);

        // 4c. OwnerDeletionState::Occupied (regular file at .removing_<segment>).
        let (occ_dir, occ_unit, occ_input) =
            seed_thought_segment_for_transient(journal, day, "desktop", "085000_60", false);
        std::fs::write(
            occ_dir.parent().unwrap().join(".removing_085000_60"),
            b"bad",
        )
        .unwrap();
        work_retry::record_transient_retry_checked(
            journal,
            &occ_unit,
            &occ_input,
            "trust_lock_busy",
            now_ms - 300_000,
            &|| Ok(()),
        )
        .unwrap();
        unreadable_units.push(occ_unit);

        #[cfg(unix)]
        let chmod_dir_guard = {
            use std::os::unix::fs::PermissionsExt;
            // 4d. Symlink at segment_dir.
            let (target_dir, _, _) =
                seed_thought_segment_for_transient(journal, day, "desktop", "086000_60", false);
            let sym_unit = Unit::Segment {
                day: day.into(),
                stream: "desktop".into(),
                segment: "086100_60".into(),
                talent: "entities:detection".into(),
                direct: false,
            };
            std::os::unix::fs::symlink(&target_dir, sym_unit.segment_directory(journal).unwrap())
                .unwrap();
            work_retry::record_transient_retry_checked(
                journal,
                &sym_unit,
                "sense-sym",
                "trust_lock_busy",
                now_ms - 300_000,
                &|| Ok(()),
            )
            .unwrap();
            unreadable_units.push(sym_unit);

            // 4e. chmod 000 talents/ (IO PermissionDenied on sense.json).
            let (perm_dir, perm_unit, perm_input) =
                seed_thought_segment_for_transient(journal, day, "desktop", "087000_60", false);
            work_retry::record_transient_retry_checked(
                journal,
                &perm_unit,
                &perm_input,
                "trust_lock_busy",
                now_ms - 300_000,
                &|| Ok(()),
            )
            .unwrap();
            let talents_dir = perm_dir.join("talents");
            std::fs::set_permissions(&talents_dir, std::fs::Permissions::from_mode(0o000)).unwrap();
            unreadable_units.push(perm_unit);
            struct Restore(PathBuf);
            impl Drop for Restore {
                fn drop(&mut self) {
                    let _ =
                        std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
                }
            }
            Restore(talents_dir)
        };

        let backlog_err = reconcile_pass(journal, &q, &stopped, false).unwrap();
        let pub_err = backlog_err.published.as_ref().unwrap();
        assert!(
            pub_err.unreadable.len() >= unreadable_units.len(),
            "expected unreadable entries for every corrupt/IO case, got {:?}",
            pub_err.unreadable
        );
        for u in &unreadable_units {
            let uid = u.id().unwrap();
            assert!(
                work_retry::read(journal, &uid)
                    .unwrap()
                    .is_some_and(|r| r.is_pending_transient_retry()),
                "unreadable unit {u:?} must NOT be dismissed"
            );
            let t = retry_task(
                None,
                "talent",
                day,
                &uid,
                "transient:1",
                WorkPriority {
                    band: WorkBand::Now,
                    source_time: 1,
                },
            );
            assert!(
                still_owed(journal, &t, None, &|| Ok(())).is_err(),
                "still_owed must propagate Err on unreadable unit {u:?}"
            );
        }
        #[cfg(unix)]
        drop(chmod_dir_guard);
        q.shutdown();
    }

    #[test]
    fn activity_media_discovery_still_owed_and_check_activity_media_convergence() {
        use solstone_core_segment::visual_still::{
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS, mark_day_media_pending, record_media_day_failure,
        };
        use solstone_core_talent_runtime::activity_media::{
            DEFAULT_WINDOW_MIN, POLICY_VERSION, default_prompt_sha256, installed_prompt_sha256,
            provenance::{ActivityMediaProvenance, provenance_path, write_provenance},
        };

        let root = tempfile::tempdir().unwrap();
        let day = "20260414";
        let reference = format!("supervisor-media-{day}");
        std::fs::create_dir_all(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::to_vec_pretty(&serde_json::json!({
                "identity": { "timezone": "UTC" },
                "providers": { "active": { "provider": "local" } },
                "facets": { "work": { "title": "Work" } }
            }))
            .unwrap(),
        )
        .unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let fid = solstone_core_facets::admit_activity_destination(root.path(), "work").unwrap();
        let act_dir = root.path().join("facets/work/activities");
        std::fs::create_dir_all(&act_dir).unwrap();
        std::fs::write(
            act_dir.join(format!("{day}.jsonl")),
            format!(
                "{}\n",
                serde_json::json!({
                    "id": "w1",
                    "destination_id": fid,
                    "title": "Design review",
                    "stream": "watch",
                    "activity": "meeting",
                    "segments": ["090000_1800"]
                })
            ),
        )
        .unwrap();
        let photo_dir = root
            .path()
            .join("chronicle")
            .join(day)
            .join("photos/090500_1");
        std::fs::create_dir_all(&photo_dir).unwrap();
        std::fs::write(photo_dir.join("original.jpg"), b"jpg").unwrap();
        std::fs::write(photo_dir.join("image_transcript.md"), "# photo\n").unwrap();
        std::fs::write(
            photo_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            serde_json::to_vec(&serde_json::json!({ "status": "kept" })).unwrap(),
        )
        .unwrap();

        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let roots = DiscoveryTalentRoots {
            rebuild_recovery: false,
            talent: payload.join("talent"),
            apps: payload.join("apps"),
        };
        let installed_sha = installed_prompt_sha256(&roots.talent, &roots.apps).unwrap();
        assert_ne!(installed_sha, default_prompt_sha256());

        let task = DiscoveredTask {
            day_request: None,
            request: BusTaskRequest {
                cmd: TaskArgv::from_wire(canonical_journal_command([
                    "think",
                    "-v",
                    "--activity-media",
                    "--day",
                    day,
                ]))
                .unwrap(),
                reference: reference.clone(),
                day: Some(day.to_owned()),
                scheduler_name: None,
                queue_if_active_cmd_differs: false,
                priority: None,
                daily_catchup_provenance: None,
            },
        };
        let stopped = AtomicBool::new(false);

        // 1. Policy-permitted baseline: both `reconcile_pass_with_roots` and `still_owed` admit.
        let q = queue(root.path());
        reconcile_pass_with_roots(root.path(), &q, &stopped, false, Some(&roots), &|| Ok(()))
            .unwrap();
        assert!(
            q.contains_reference(&reference),
            "baseline reconcile_pass_with_roots must emit --activity-media task"
        );
        assert!(still_owed(root.path(), &task, Some(&roots), &|| Ok(())).unwrap());
        q.shutdown();

        // 2. Negative SHA twin: provenance settled only at `default_prompt_sha256()` is STILL owed.
        write_provenance(
            root.path(),
            day,
            &ActivityMediaProvenance {
                policy_version: POLICY_VERSION.to_owned(),
                prompt_sha256: default_prompt_sha256(),
                window_min: DEFAULT_WINDOW_MIN,
                fts_complete: true,
                settled: true,
                ..ActivityMediaProvenance::default()
            },
        )
        .unwrap();
        let q = queue(root.path());
        reconcile_pass_with_roots(root.path(), &q, &stopped, false, Some(&roots), &|| Ok(()))
            .unwrap();
        assert!(q.contains_reference(&reference));
        assert!(still_owed(root.path(), &task, Some(&roots), &|| Ok(())).unwrap());
        q.shutdown();

        // 3. Settled at installed `activity_media.md` prompt SHA -> omitted and `Ok(false)`.
        write_provenance(
            root.path(),
            day,
            &ActivityMediaProvenance {
                policy_version: POLICY_VERSION.to_owned(),
                prompt_sha256: installed_sha.clone(),
                window_min: DEFAULT_WINDOW_MIN,
                fts_complete: true,
                settled: true,
                ..ActivityMediaProvenance::default()
            },
        )
        .unwrap();
        let q = queue(root.path());
        reconcile_pass_with_roots(root.path(), &q, &stopped, false, Some(&roots), &|| Ok(()))
            .unwrap();
        assert!(!q.contains_reference(&reference));
        assert!(!still_owed(root.path(), &task, Some(&roots), &|| Ok(())).unwrap());
        q.shutdown();

        // Clear provenance for intent / pending-marker / talent-root checks.
        std::fs::remove_file(provenance_path(root.path(), day).unwrap()).unwrap();

        // 4. Backoff and current-revision cap suppress both discovery and `still_owed`.
        let now_ms = jiff::Timestamp::now().as_millisecond();
        record_media_day_failure(
            root.path(),
            day,
            now_ms,
            DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
            "temp_err",
        )
        .unwrap();
        let q = queue(root.path());
        reconcile_pass_with_roots(root.path(), &q, &stopped, false, Some(&roots), &|| Ok(()))
            .unwrap();
        assert!(!q.contains_reference(&reference));
        assert!(!still_owed(root.path(), &task, Some(&roots), &|| Ok(())).unwrap());
        q.shutdown();

        for step in 2..=DEFAULT_MAX_MEDIA_DAY_ATTEMPTS {
            record_media_day_failure(
                root.path(),
                day,
                now_ms - 86_400_000 + i64::from(step) * 1000,
                DEFAULT_MAX_MEDIA_DAY_ATTEMPTS,
                "capped",
            )
            .unwrap();
        }
        let q = queue(root.path());
        reconcile_pass_with_roots(root.path(), &q, &stopped, false, Some(&roots), &|| Ok(()))
            .unwrap();
        assert!(!q.contains_reference(&reference));
        assert!(!still_owed(root.path(), &task, Some(&roots), &|| Ok(())).unwrap());
        q.shutdown();
        solstone_core_segment::visual_still::clear_day_media_pending(root.path(), day).unwrap();

        // 5. `from_scratch` and `owner_stopped` suppress discovery, `still_owed`, and `check_activity_media`.
        work_intent::register(root.path(), day, true).unwrap();
        let q = queue(root.path());
        reconcile_pass_with_roots(root.path(), &q, &stopped, false, Some(&roots), &|| Ok(()))
            .unwrap();
        assert!(!q.contains_reference(&reference));
        assert!(!still_owed(root.path(), &task, Some(&roots), &|| Ok(())).unwrap());
        q.shutdown();

        mark_day_media_pending(root.path(), day, now_ms - 600_000, true, "due").unwrap();
        let q = queue(root.path());
        let mut last_scan = Instant::now() - SETTLE_SCAN_INTERVAL - Duration::from_secs(1);
        check_activity_media(
            root.path(),
            &q,
            &mut last_scan,
            Instant::now(),
            now_ms,
            "20261209",
        );
        assert!(
            !q.contains_reference(&reference),
            "check_activity_media must skip from_scratch days"
        );
        q.shutdown();

        work_intent::register(root.path(), day, false).unwrap();
        work_intent::stop_rebuilds(root.path()).unwrap();
        let q = queue(root.path());
        reconcile_pass_with_roots(root.path(), &q, &stopped, false, Some(&roots), &|| Ok(()))
            .unwrap();
        assert!(!q.contains_reference(&reference));
        assert!(!still_owed(root.path(), &task, Some(&roots), &|| Ok(())).unwrap());
        let mut last_scan = Instant::now() - SETTLE_SCAN_INTERVAL - Duration::from_secs(1);
        check_activity_media(
            root.path(),
            &q,
            &mut last_scan,
            Instant::now(),
            now_ms,
            "20261209",
        );
        assert!(
            !q.contains_reference(&reference),
            "check_activity_media must skip owner_stopped days"
        );
        q.shutdown();

        // Unreadable `health/work-intent.json` -> `check_activity_media` fails closed (zero submits).
        std::fs::write(root.path().join("health/work-intent.json"), "{").unwrap();
        let q = queue(root.path());
        let mut last_scan = Instant::now() - SETTLE_SCAN_INTERVAL - Duration::from_secs(1);
        check_activity_media(
            root.path(),
            &q,
            &mut last_scan,
            Instant::now(),
            now_ms,
            "20261209",
        );
        assert!(
            !q.contains_reference(&reference),
            "check_activity_media must fail closed on unreadable work-intent.json"
        );
        q.shutdown();

        // Clean intent -> `check_activity_media` submits the due marker.
        std::fs::remove_file(root.path().join("health/work-intent.json")).unwrap();
        let q = queue(root.path());
        let mut last_scan = Instant::now() - SETTLE_SCAN_INTERVAL - Duration::from_secs(1);
        check_activity_media(
            root.path(),
            &q,
            &mut last_scan,
            Instant::now(),
            now_ms,
            "20261209",
        );
        assert!(
            q.contains_reference(&reference),
            "check_activity_media must submit due marker on normal day"
        );
        q.shutdown();
        solstone_core_segment::visual_still::clear_day_media_pending(root.path(), day).unwrap();

        // 6a. Missing DiscoveryTalentRoots directory -> BOTH `still_owed` and `reconcile_pass_with_roots` return `Err`.
        let missing_roots = DiscoveryTalentRoots {
            rebuild_recovery: false,
            talent: root.path().join("no-such-talent-dir"),
            apps: roots.apps.clone(),
        };
        let q = queue(root.path());
        assert!(
            reconcile_pass_with_roots(
                root.path(),
                &q,
                &stopped,
                false,
                Some(&missing_roots),
                &|| Ok(())
            )
            .is_err()
        );
        assert!(still_owed(root.path(), &task, Some(&missing_roots), &|| Ok(())).is_err());
        q.shutdown();

        // 6b. Valid directories lacking `activity_media.md` OR with empty body -> `still_owed`
        // returns `Err`, while `reconcile_pass_with_roots` succeeds with zero `--activity-media` candidates.
        for write_empty in [false, true] {
            let custom = tempfile::tempdir().unwrap();
            let talent_dir = custom.path().join("talent");
            let apps_dir = custom.path().join("apps");
            std::fs::create_dir_all(&talent_dir).unwrap();
            std::fs::create_dir_all(&apps_dir).unwrap();
            if write_empty {
                std::fs::write(
                    talent_dir.join("activity_media.md"),
                    "{\n  \"type\": \"generate\",\n  \"output\": \"json\"\n}\n\n",
                )
                .unwrap();
            }
            let partial_roots = DiscoveryTalentRoots {
                rebuild_recovery: false,
                talent: talent_dir,
                apps: apps_dir,
            };
            assert!(still_owed(root.path(), &task, Some(&partial_roots), &|| Ok(())).is_err());
            let q = queue(root.path());
            reconcile_pass_with_roots(
                root.path(),
                &q,
                &stopped,
                false,
                Some(&partial_roots),
                &|| Ok(()),
            )
            .unwrap();
            assert!(
                !q.contains_reference(&reference),
                "reconcile_pass_with_roots must skip media backfill without falling back to default_prompt_sha256"
            );
            q.shutdown();
        }
    }
}

#[test]
fn line_answers_wake_even_without_automatic_passes() {
    assert_eq!(next_rest(false, Duration::ZERO, 0, None, None), None);
    for automatic in [false, true] {
        assert_eq!(
            next_rest(automatic, Duration::ZERO, 0, None, Some(1000)),
            Some(Duration::from_secs(1))
        );
    }
}
