// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Rechecking the records on disk while other work runs.

use super::*;
#[cfg(unix)]
use crate::queue_hold_store::in_flight_directory;
use crate::queue_hold_store::{
    InFlightRecord, format_scope_dir_name, partition_record_path, read_in_flight_record,
    write_in_flight_record,
};

/// How the next task in a lane goes. A lane without one ends at once.
enum Start {
    Process(FakeProcess),
    /// Wait after the intent is written, before there is a process.
    Late(Gate, FakeProcess),
    Panic,
}

#[derive(Clone)]
struct Gate {
    arrived: Arc<Barrier>,
    release: Arc<Barrier>,
}

impl Gate {
    fn new() -> Self {
        Self {
            arrived: Arc::new(Barrier::new(2)),
            release: Arc::new(Barrier::new(2)),
        }
    }

    /// Wait until the other side gets there.
    fn arrive(&self) {
        Self::meet(&self.arrived);
    }

    /// Let the other side go on.
    fn open(&self) {
        Self::meet(&self.release);
    }

    /// A side that never comes fails the test and doesn't hang it.
    fn meet(barrier: &Arc<Barrier>) {
        let barrier = Arc::clone(barrier);
        let (met, waited) = mpsc::channel();
        thread::spawn(move || {
            barrier.wait();
            let _ = met.send(());
        });
        waited
            .recv_timeout(TEST_TRANSITION_TIMEOUT)
            .expect("the other side of the gate");
    }
}

type Starts = Arc<Mutex<HashMap<String, VecDeque<Start>>>>;

/// A process this looks at isn't stopped.
struct RunningProbe;

impl ProcessStateProbe for RunningProbe {
    fn state(&self, _pid: u32) -> ProcessState {
        ProcessState::Other
    }
}

struct Bed {
    root: PathBuf,
    observer: Arc<FakeTreeObserver>,
    sink: Arc<RecordingEventSink>,
    starts: Starts,
    started: Arc<Mutex<Vec<String>>>,
    queue: TaskQueue,
    _journal: tempfile::TempDir,
}

fn process(pid: u32, polls: Vec<Poll>) -> FakeProcess {
    FakeProcess {
        pid,
        polls: polls.into(),
        terminate_error: false,
        cleanups: Arc::default(),
        birth: test_birth(100),
        snapshot: None,
    }
}

/// The folder a supervisor with this process number keeps its records in.
fn scope(supervisor: u32) -> String {
    format_scope_dir_name(
        Some("boot"),
        &ProcessInstance {
            pid: supervisor,
            birth: ProcessBirth::linux(1, 0, 100),
        },
    )
}

/// The record an earlier supervisor left of a task whose process was `pid`.
fn earlier(lane: &str, pid: u32) -> InFlightRecord {
    InFlightRecord {
        phase: "running".to_owned(),
        hold_id: format!("earlier-{pid}"),
        partition: lane.to_owned(),
        references: vec![format!("earlier-{pid}")],
        command: vec![lane.to_owned()],
        day: None,
        scheduler_name: None,
        uid: current_task_uid(),
        created_unix: unix_seconds(),
        root: Some(ProcessInstance {
            pid,
            birth: test_birth(100),
        }),
        group_id: Some(pid),
        bound: Vec::new(),
        exit_code: None,
        reasons: Vec::new(),
        termination_error: None,
        snapshot_unavailable: false,
        held: false,
    }
}

#[cfg(unix)]
fn leave_behind(root: &Path, supervisor: u32, lane: &str, pid: u32) {
    let path = partition_record_path(root, &scope(supervisor), &Partition::new(lane));
    write_in_flight_record(&path, &earlier(lane, pid)).unwrap();
}

impl Bed {
    fn new() -> Self {
        Self::with(|_| {})
    }

    /// A queue over a journal that `prepare` got to first.
    fn with(prepare: impl FnOnce(&Path)) -> Self {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path().join("journal");
        fs::create_dir_all(&root).unwrap();
        prepare(&root);
        let observer = Arc::new(FakeTreeObserver::default());
        let sink = Arc::new(RecordingEventSink::default());
        let queue = TaskQueue::new(TaskQueueOptions {
            #[cfg(windows)]
            read_file_grants: Vec::new(),
            journal_root: root.clone(),
            cap_resolver: Arc::new(FixedCap(600)),
            process_state_probe: Arc::new(RunningProbe),
            queue_sink: Some(Arc::clone(&sink) as Arc<dyn TaskQueueEventSink>),
            process_sink: None,
            ready: true,
            before_deadline_commit: None,
            child_environment: BTreeMap::new(),
            task_binary: None,
        });
        queue.set_tree_observer(Arc::clone(&observer) as Arc<dyn TreeObserver>);
        let starts: Starts = Arc::default();
        let started: Arc<Mutex<Vec<String>>> = Arc::default();
        let (plans, log) = (Arc::clone(&starts), Arc::clone(&started));
        queue.set_worker_spawner(Arc::new(move |command, _, _| {
            log.lock().unwrap().push(command[0].clone());
            let next = plans
                .lock()
                .unwrap()
                .get_mut(&command[0])
                .and_then(VecDeque::pop_front);
            let process = match next {
                None => process(99, vec![Poll::Complete(0)]),
                Some(Start::Process(process)) => process,
                Some(Start::Late(gate, process)) => {
                    gate.arrived.wait();
                    gate.release.wait();
                    process
                }
                Some(Start::Panic) => panic!("injected spawn panic"),
            };
            Ok(Arc::new(Mutex::new(Box::new(process))))
        }));
        let bed = Self {
            root,
            observer,
            sink,
            starts,
            started,
            queue,
            _journal: journal,
        };
        // The supervisor itself.
        bed.set_live(1, true);
        bed
    }

    fn next(&self, lane: &str, start: Start) {
        self.starts
            .lock()
            .unwrap()
            .entry(lane.to_owned())
            .or_default()
            .push_back(start);
    }

    fn submit(&self, lane: &str, reference: &str) -> SubmitOutcome {
        self.queue.submit(ExecutionRequest::Bus(BusTaskRequest {
            cmd: TaskArgv::from_wire(vec![lane.to_owned()]).unwrap(),
            reference: reference.to_owned(),
            day: None,
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: None,
            daily_catchup_provenance: None,
        }))
    }

    /// Start a task that runs, as process `pid`, until its gate is released.
    fn run(&self, lane: &str, reference: &str, pid: u32) -> Gate {
        let gate = Gate::new();
        let wait = Poll::Gate {
            arrived: Arc::clone(&gate.arrived),
            release: Arc::clone(&gate.release),
            code: 0,
        };
        self.next(lane, Start::Process(process(pid, vec![wait])));
        assert_eq!(self.submit(lane, reference), SubmitOutcome::Dispatched);
        gate.arrive();
        self.set_live(pid, true);
        gate
    }

    /// Take the lane of a task that is given to a worker by hand.
    fn reserve(&self, task: &Dispatch) {
        let slot = RunningSlot {
            day_request: None,
            reference: task.submission.reference.clone(),
            command: task.submission.command.clone(),
        };
        let mut state = self.queue.inner.state.lock().unwrap();
        state
            .running
            .insert(task.submission.partition.clone(), slot);
    }

    fn set_live(&self, pid: u32, live: bool) {
        let mut verdicts = self.observer.verdicts.lock().unwrap();
        if live {
            verdicts.insert(
                pid,
                InstanceVerdict::SameLive {
                    execution: ExecutionState::Running,
                },
            );
        } else {
            verdicts.remove(&pid);
        }
    }

    fn record(&self, lane: &str) -> PathBuf {
        partition_record_path(&self.root, &scope(1), &Partition::new(lane))
    }

    fn wait_for(&self, what: &str, holds: impl Fn(&QueueState) -> bool) {
        let deadline = Instant::now() + TEST_TRANSITION_TIMEOUT;
        while !holds(&self.queue.inner.state.lock().unwrap()) {
            assert!(Instant::now() < deadline, "timed out: {what}");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Wait until the task is in the history and its lane is given up.
    fn wait_until_ended(&self, lane: &str, reference: &str) {
        self.wait_for(reference, |state| {
            state.history.iter().any(|task| task.reference == reference)
                && state
                    .running
                    .get(&Partition::new(lane))
                    .is_none_or(|slot| slot.reference != reference)
        });
    }

    /// Hold the whole queue the way storage does: this lane can't write its
    /// intent, because a folder is in the record's place.
    fn fail_an_intent(&self, lane: &str, reference: &str) {
        fs::create_dir_all(self.record(lane)).unwrap();
        self.submit(lane, reference);
        self.wait_for("the queue is held", |state| {
            state.queue_hold.is_some() && !state.running.contains_key(&Partition::new(lane))
        });
        fs::remove_dir(self.record(lane)).unwrap();
    }

    fn tick(&self) {
        self.tick_at(Instant::now());
    }

    /// As the supervisor does.
    fn tick_at(&self, now: Instant) {
        self.queue.resume_processing();
        self.queue.enforce_deadlines(now);
    }

    fn queue_is_held(&self) -> bool {
        self.queue.inner.state.lock().unwrap().queue_hold.is_some()
    }

    fn held(&self) -> Vec<(String, Vec<ReasonCode>)> {
        let state = self.queue.inner.state.lock().unwrap();
        state
            .held
            .iter()
            .map(|(lane, entry)| (lane.as_str().to_owned(), entry.reasons.clone()))
            .collect()
    }

    fn signals(&self) -> Vec<(u32, SignalKind)> {
        let signals = self.observer.signals.lock().unwrap();
        signals
            .iter()
            .map(|(process, kind)| (process.pid, *kind))
            .collect()
    }

    /// Every task that ended, by the history and by the events, sorted.
    fn ended(&self) -> [Vec<String>; 2] {
        let state = self.queue.inner.state.lock().unwrap();
        let mut history: Vec<_> = state.history.iter().map(|t| t.reference.clone()).collect();
        let mut stopped: Vec<_> = self
            .sink
            .0
            .lock()
            .unwrap()
            .iter()
            .filter_map(|event| match event {
                TaskQueueEvent::Stopped { reference, .. } => Some(reference.clone()),
                _ => None,
            })
            .collect();
        history.sort();
        stopped.sort();
        [history, stopped]
    }

    fn assert_ended_once(&self, references: &[&str]) {
        let references: Vec<_> = references.iter().map(|r| (*r).to_owned()).collect();
        assert_eq!(self.ended(), [references.clone(), references]);
    }
}

/// A record as a recheck reads it.
fn as_read(supervisor: u32, record: InFlightRecord) -> PersistedRecordState {
    PersistedRecordState {
        scope: scope(supervisor),
        hold_id: record.hold_id,
        references: record.references,
        command: record.command,
        day: None,
        scheduler_name: None,
        root: record.root,
        boot_id: None,
        supervisor_id: None,
        owner_uid: record.uid,
        bound_identities: Vec::new(),
        bound_first_terminate_at: BTreeMap::new(),
        reasons: vec![ReasonCode::UnprovenAtStart],
        exit_code: None,
        termination_error: None,
        snapshot_unavailable: false,
        created_unix: record.created_unix,
        root_signalled: false,
        record_unreadable: false,
        root_unknown: false,
    }
}

#[test]
fn another_lanes_failed_record_leaves_running_work_alone() {
    let bed = Bed::new();
    let running = bed.run("a", "a1", 21);
    let record = fs::read(bed.record("a")).unwrap();
    bed.fail_an_intent("b", "b1");

    bed.tick();
    assert_eq!(bed.signals(), []);
    assert_eq!(bed.held(), []);
    assert!(!bed.queue_is_held());
    assert_eq!(fs::read(bed.record("a")).unwrap(), record);
    bed.wait_until_ended("b", "b1");

    bed.set_live(21, false);
    running.open();
    bed.wait_until_ended("a", "a1");
    bed.tick();
    bed.assert_ended_once(&["a1", "b1"]);
    assert!(!bed.record("a").exists());
}

#[test]
fn work_that_has_no_process_yet_is_not_taken_for_an_earlier_runs() {
    let bed = Bed::new();
    let gate = Gate::new();
    let done = process(21, vec![Poll::Complete(0)]);
    bed.next("a", Start::Late(gate.clone(), done));
    bed.submit("a", "a1");
    gate.arrive();
    assert_eq!(
        read_in_flight_record(&bed.record("a")).unwrap().phase,
        "intent"
    );
    bed.fail_an_intent("b", "b1");

    bed.tick();
    assert_eq!(bed.held(), []);
    gate.open();
    bed.wait_until_ended("a", "a1");
    bed.wait_until_ended("b", "b1");
    bed.tick();
    assert_eq!(bed.held(), []);
    bed.assert_ended_once(&["a1", "b1"]);
}

#[test]
fn a_finished_workers_record_is_not_taken_in_afterwards() {
    let bed = Bed::new();
    let lane = Partition::new("a");
    let running = bed.run("a", "a1", 21);
    let read = read_in_flight_record(&bed.record("a")).unwrap();
    let in_use = BTreeSet::from([lane.clone()]);
    bed.set_live(21, false);
    running.open();
    bed.wait_until_ended("a", "a1");

    // Read while the worker ran, whole or not, and handed over only now.
    let whole = as_read(1, read.clone());
    let unreadable = PersistedRecordState {
        hold_id: String::new(),
        record_unreadable: true,
        ..whole.clone()
    };
    for record in [whole, unreadable] {
        let mut state = bed.queue.inner.state.lock().unwrap();
        take_in_records(
            &mut state,
            &bed.queue.inner,
            &in_use,
            vec![(lane.clone(), record)],
        );
        assert!(state.held.is_empty() && state.waiting_records.is_empty());
    }

    // Still on disk later, as when it couldn't be deleted.
    write_in_flight_record(&bed.record("a"), &read).unwrap();
    bed.fail_an_intent("b", "b1");
    bed.tick();
    bed.wait_until_ended("b", "b1");
    bed.tick();
    assert_eq!(bed.held(), []);
    bed.assert_ended_once(&["a1", "b1"]);

    // An earlier run's record, read along with it, holds the lane at once.
    let mut state = bed.queue.inner.state.lock().unwrap();
    let record = as_read(900, earlier("a", 31));
    take_in_records(
        &mut state,
        &bed.queue.inner,
        &in_use,
        vec![(lane.clone(), record)],
    );
    assert!(state.held.contains_key(&lane));
}

#[test]
fn an_unreadable_record_holds_an_idle_lane_and_not_a_working_one() {
    let bed = Bed::new();
    bed.submit("idle", "idle1");
    bed.wait_until_ended("idle", "idle1");
    let running = bed.run("a", "a1", 21);
    let earlier = partition_record_path(&bed.root, &scope(900), &Partition::new("a"));
    fs::create_dir_all(earlier.parent().unwrap()).unwrap();
    for path in [bed.record("a"), bed.record("idle"), earlier] {
        fs::write(path, "{").unwrap();
    }
    // Whether its supervisor is gone is what tells on Windows.
    bed.set_live(900, true);
    bed.fail_an_intent("b", "b1");
    bed.tick();
    assert_eq!(
        bed.held(),
        [("idle".to_owned(), vec![ReasonCode::RecordUnreadable])]
    );
    assert_eq!(bed.signals(), []);

    bed.set_live(21, false);
    running.open();
    bed.wait_until_ended("a", "a1");
    bed.wait_until_ended("b", "b1");
    bed.assert_ended_once(&["a1", "b1", "idle1"]);
    // What is left is from another scope, so it wasn't the worker's.
    bed.tick();
    assert_eq!(
        bed.held(),
        ["a", "idle"].map(|lane| (lane.to_owned(), vec![ReasonCode::RecordUnreadable]))
    );
    let state = bed.queue.inner.state.lock().unwrap();
    let records = &state.held[&Partition::new("a")].records;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].scope, scope(900));
}

// Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
#[cfg(unix)]
#[test]
fn an_earlier_runs_task_is_still_stopped_beside_running_work() {
    let bed = Bed::new();
    let running = bed.run("a", "a1", 21);
    leave_behind(&bed.root, 900, "c", 31);
    bed.set_live(31, true);
    bed.fail_an_intent("b", "b1");
    bed.tick();
    assert_eq!(bed.held(), [("c".to_owned(), vec![ReasonCode::RootLive])]);
    assert_eq!(bed.signals(), [(31, SignalKind::Terminate)]);

    bed.set_live(31, false);
    bed.tick();
    assert_eq!(bed.held(), []);
    bed.set_live(21, false);
    running.open();
    bed.wait_until_ended("a", "a1");
    bed.wait_until_ended("b", "b1");
    assert_eq!(bed.ended()[0], ["a1", "b1"]);
    assert_eq!(bed.ended()[1], ["a1", "b1", "earlier-31"]);
}

// Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
#[cfg(unix)]
#[test]
fn an_earlier_record_holds_a_lane_once_the_work_in_it_ends() {
    // The worker ends with its process proven gone, or not yet.
    for proven in [true, false] {
        let bed = Bed::new();
        let running = bed.run("a", "a1", 21);
        leave_behind(&bed.root, 900, "a", 31);
        bed.set_live(31, true);
        bed.fail_an_intent("b", "b1");
        // Twice, since one record can be read by more than one recheck.
        bed.tick();
        bed.wait_until_ended("b", "b1");
        bed.fail_an_intent("b", "b2");
        bed.tick();
        bed.wait_until_ended("b", "b2");
        assert_eq!(bed.held(), [], "proven={proven}");
        assert_eq!(bed.signals(), [], "proven={proven}");
        assert_eq!(bed.submit("a", "a2"), SubmitOutcome::Queued);

        bed.set_live(21, !proven);
        running.open();
        if proven {
            bed.wait_until_ended("a", "a1");
        } else {
            let lane = Partition::new("a");
            bed.wait_for("a1 is held", |state| state.held.contains_key(&lane));
            assert_eq!(bed.ended()[0], ["b1", "b2"]);
            bed.set_live(21, false);
            bed.wait_for("nothing is stopping a1", |state| {
                state.termination_attempts.by_reference.is_empty()
            });
            // This visit proves the worker's own process gone, and no more.
            bed.tick();
        }
        assert_eq!(bed.ended()[0], ["a1", "b1", "b2"], "proven={proven}");
        assert_eq!(bed.held().len(), 1, "proven={proven}");
        bed.tick();
        assert_eq!(bed.signals(), [(31, SignalKind::Terminate)]);
        assert_eq!(*bed.started.lock().unwrap(), ["a", "b", "b"]);

        bed.set_live(31, false);
        bed.tick();
        bed.tick();
        bed.wait_until_ended("a", "a2");
        assert_eq!(bed.held(), []);
        assert_eq!(bed.ended()[0], ["a1", "a2", "b1", "b2"]);
        assert_eq!(bed.ended()[1], ["a1", "a2", "b1", "b2", "earlier-31"]);
    }
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(unix)]
#[test]
fn a_record_found_later_joins_a_held_lane_and_restarts_nothing() {
    if nix::unistd::getuid().is_root() {
        return;
    }
    let mut later = PathBuf::new();
    let bed = Bed::with(|root| {
        leave_behind(root, 900, "c", 31);
        leave_behind(root, 900, "ended", 33);
        leave_behind(root, 901, "c", 32);
        later = in_flight_directory(root).join(scope(901));
        set_mode(&later, 0o000);
    });
    for pid in [31, 32] {
        bed.set_live(pid, true);
    }
    let start = Instant::now();
    bed.tick_at(start);
    // What is known is still recovered while the queue is held.
    assert!(bed.queue_is_held());
    assert_eq!(bed.signals(), [(31, SignalKind::Terminate)]);
    assert_eq!(bed.held(), [("c".to_owned(), vec![ReasonCode::RootLive])]);

    set_mode(&later, 0o755);
    bed.tick_at(start + CAP_TERMINATION_TIMEOUT / 2);
    assert!(!bed.queue_is_held());
    let mut signals = vec![(31, SignalKind::Terminate), (32, SignalKind::Terminate)];
    assert_eq!(bed.signals(), signals);
    // The first one's time runs from when it was first asked.
    bed.tick_at(start + CAP_TERMINATION_TIMEOUT);
    signals.push((31, SignalKind::Kill));
    assert_eq!(bed.signals(), signals);

    bed.set_live(31, false);
    bed.tick_at(start + CAP_TERMINATION_TIMEOUT);
    assert_eq!(bed.held().len(), 1);
    bed.set_live(32, false);
    bed.tick_at(start + CAP_TERMINATION_TIMEOUT);
    assert_eq!(bed.held(), []);
    assert_eq!(bed.ended()[1], ["earlier-31", "earlier-32", "earlier-33"]);
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_inspected_hides_no_other_record() {
    // A link to itself can't be followed, whoever asks. Folders are often
    // listed as they were made or the other way round, so there are some
    // before the good ones and some after.
    let bad = |root: &Path| -> Vec<PathBuf> {
        (0..8)
            .map(|n| in_flight_directory(root).join(format!("bad-{n}")))
            .collect()
    };
    let bed = Bed::with(|root| {
        let link_to_itself = |link: &PathBuf| std::os::unix::fs::symlink(link, link).unwrap();
        let links = bad(root);
        fs::create_dir_all(in_flight_directory(root)).unwrap();
        links[..4].iter().for_each(link_to_itself);
        for (supervisor, lane, pid) in [(900, "c", 31), (901, "d", 32)] {
            leave_behind(root, supervisor, lane, pid);
        }
        links[4..].iter().for_each(link_to_itself);
        link_to_itself(&in_flight_directory(root).join(".hidden"));
    });
    // Both are found at the start, before anything is looked at again.
    assert_eq!(bed.held().len(), 2);
    for pid in [31, 32] {
        bed.set_live(pid, true);
    }
    bed.tick();
    assert!(bed.queue_is_held());
    assert_eq!(bed.held().len(), 2);
    let mut signals = bed.signals();
    signals.sort_by_key(|(pid, _)| *pid);
    assert_eq!(
        signals,
        [(31, SignalKind::Terminate), (32, SignalKind::Terminate)]
    );

    // A hidden one isn't a scope.
    for link in bad(&bed.root) {
        fs::remove_file(link).unwrap();
    }
    bed.tick();
    assert!(!bed.queue_is_held());
}

// Unix PID/group recovery fixture; Windows proves liveness through supervisor/jobs.
#[cfg(unix)]
#[test]
fn two_records_found_for_one_lane_are_both_held() {
    let bed = Bed::new();
    for (supervisor, pid) in [(900, 31), (901, 32)] {
        leave_behind(&bed.root, supervisor, "c", pid);
        bed.set_live(pid, true);
    }
    bed.fail_an_intent("b", "b1");
    bed.tick();
    for pid in [31, 32] {
        assert_eq!(bed.held().len(), 1, "before {pid} is gone");
        bed.set_live(pid, false);
        bed.tick();
    }
    assert_eq!(bed.held(), []);
}

#[test]
fn a_task_put_back_starts_once_and_only_after_its_worker_ends() {
    let bed = Bed::new();
    let inner = &bed.queue.inner;
    let task = dispatch("s1");
    let lane = task.submission.partition.clone();
    bed.reserve(&task);
    let lease = WorkerLease {
        inner: Arc::clone(inner),
        partition: lane.clone(),
        reference: "s1".to_owned(),
    };
    fs::create_dir_all(bed.record("svc")).unwrap();
    run_worker(Arc::clone(inner), task);
    assert!(bed.queue_is_held());
    fs::remove_dir(bed.record("svc")).unwrap();

    let gate = Gate::new();
    let wait = Poll::Gate {
        arrived: Arc::clone(&gate.arrived),
        release: Arc::clone(&gate.release),
        code: 0,
    };
    bed.next("svc", Start::Process(process(21, vec![wait])));
    bed.tick();
    assert!(!bed.queue_is_held());
    assert_eq!(*bed.started.lock().unwrap(), Vec::<String>::new());

    drop(lease);
    gate.arrive();
    assert_eq!(bed.submit("svc", "s2"), SubmitOutcome::Queued);
    gate.open();
    bed.wait_until_ended("svc", "s1");
    bed.wait_until_ended("svc", "s2");
    bed.assert_ended_once(&["s1", "s2"]);
    // Only the last worker's id is still needed.
    assert_eq!(inner.state.lock().unwrap().own_holds[&lane].len(), 1);
}

#[test]
fn a_lane_given_up_before_its_task_starts_is_held_by_what_waited() {
    let bed = Bed::new();
    let inner = &bed.queue.inner;
    let task = dispatch("s1");
    let lane = task.submission.partition.clone();
    bed.reserve(&task);
    take_in_records(
        &mut inner.state.lock().unwrap(),
        inner,
        &BTreeSet::from([lane.clone()]),
        vec![(lane, as_read(900, earlier("svc", 31)))],
    );
    assert_eq!(bed.held(), []);

    // As when processing is paused before the task starts.
    requeue_dispatch_at_head(inner, task);
    assert_eq!(bed.held().len(), 1);
    bed.queue.resume_processing();
    assert_eq!(*bed.started.lock().unwrap(), Vec::<String>::new());
}

#[test]
fn a_queue_held_before_it_had_any_record_opens_again() {
    let bed = Bed::new();
    let in_the_way = bed.root.join("health").join("task-queue");
    fs::create_dir_all(bed.root.join("health")).unwrap();
    fs::write(&in_the_way, "").unwrap();
    bed.submit("a", "a1");
    let lane = Partition::new("a");
    bed.wait_for("the queue is held", |state| {
        state.queue_hold.is_some() && !state.running.contains_key(&lane)
    });
    bed.tick();
    assert!(bed.queue_is_held());

    // With the journal itself out of reach, nothing is made in its place.
    fs::remove_file(&in_the_way).unwrap();
    let away = bed.root.with_file_name("away");
    fs::rename(&bed.root, &away).unwrap();
    bed.tick();
    assert!(bed.queue_is_held());
    assert!(!bed.root.exists());

    fs::rename(&away, &bed.root).unwrap();
    bed.tick();
    assert!(!bed.queue_is_held());
    bed.wait_until_ended("a", "a1");
    bed.assert_ended_once(&["a1"]);
}

#[cfg(unix)]
#[test]
fn records_that_cannot_be_inspected_keep_the_queue_held() {
    if nix::unistd::getuid().is_root() {
        return;
    }
    for (shut, mode) in [("health/task-queue/in-flight", 0o444), ("health", 0o000)] {
        let bed = Bed::with(|root| {
            leave_behind(root, 900, "c", 31);
            set_mode(&root.join(shut), mode);
        });
        bed.set_live(31, true);
        let opened_at_start = !bed.queue_is_held();
        bed.tick();
        let opened_by_a_recheck = !bed.queue_is_held();
        let held = bed.held();
        set_mode(&bed.root.join(shut), 0o755);
        assert!(!opened_at_start && !opened_by_a_recheck, "{shut}");
        assert_eq!(held, [], "{shut}");

        bed.tick();
        assert!(!bed.queue_is_held(), "{shut}");
        assert_eq!(
            bed.held(),
            [("c".to_owned(), vec![ReasonCode::RootLive])],
            "{shut}"
        );
    }
}

// The hook this waits in is for Unix.
#[cfg(unix)]
#[test]
fn a_panicked_workers_own_hold_is_not_taken_for_an_earlier_runs() {
    let bed = Bed::new();
    let written = Gate::new();
    let hook = written.clone();
    bed.queue
        .inner
        .set_held_persist_hook(Some(Arc::new(move || {
            hook.arrived.wait();
            hook.release.wait();
        })));
    bed.set_live(21, true);
    // It panics once its process has ended, so its hold is made by the thread
    // that ran it, under a second id.
    let polls = vec![Poll::Complete(0), Poll::Panic];
    bed.next("a", Start::Process(process(21, polls)));
    bed.submit("a", "a1");

    // A recheck between the record of its hold and the hold itself.
    written.arrive();
    bed.fail_an_intent("b", "b1");
    bed.tick();
    bed.wait_until_ended("b", "b1");
    written.open();
    let lane = Partition::new("a");
    bed.wait_for("a1 is held", |state| state.held.contains_key(&lane));
    assert_eq!(bed.signals(), []);
    {
        let state = bed.queue.inner.state.lock().unwrap();
        let [hold] = &state.held[&lane].records[..] else {
            panic!("one hold");
        };
        assert_eq!(state.own_holds[&lane].len(), 2);
        assert!(state.own_holds[&lane].contains_key(&hold.hold_id));
    }

    bed.set_live(21, false);
    bed.tick();
    bed.tick();
    assert_eq!(bed.held(), []);
    bed.assert_ended_once(&["a1", "b1"]);
}

#[test]
fn a_worker_that_panicked_before_its_process_was_known_is_held() {
    let bed = Bed::new();
    bed.next("c", Start::Panic);
    bed.submit("c", "c1");
    bed.wait_until_ended("c", "c1");
    assert!(bed.record("c").exists());
    bed.fail_an_intent("b", "b1");
    bed.tick();
    assert_eq!(
        bed.held(),
        [("c".to_owned(), vec![ReasonCode::RootUnknown])]
    );
}
