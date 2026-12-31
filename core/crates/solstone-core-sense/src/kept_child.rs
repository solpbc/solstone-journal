// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The transcribe child that stays for the next recording.
//!
//! A child that finished a recording and still holds a warm speech worker waits here,
//! asleep on its job pipe. Closing the pipe is the only way it is asked to go, and it
//! closes its worker and exits on its own. A transcribe slot starts a child only after
//! the waiting one, and every one let go after its recording, has exited. It does not wait for
//! a child another slot still holds, so children never outnumber the slots.

use std::ffi::OsString;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use solstone_core_system::process::{
    JOB_PIPE_ENV, JobStatus, LaunchAuthority, LaunchError, ManagedProcess, OutputStream,
    ProcessEvent, ProcessEventSink, RecordingJob, SERVICE_SHUTDOWN_TIMEOUT,
};

/// How long a child has to say it started a recording it was sent.
const START_LIMIT: Duration = Duration::from_secs(10);

/// How long a child whose pipe closed has to close its worker and exit. The worker's own
/// shutdown limit is 5 s, after which the child kills and reaps it.
const CLOSE_LIMIT: Duration = Duration::from_secs(8);

const POLL: Duration = Duration::from_millis(10);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Input {
    /// The child has not been started yet.
    Expected,
    Open(Box<dyn Write + Send>),
    Closed,
}

/// Sense's side of one child's job pipe.
pub(crate) struct JobLink {
    input: Mutex<Input>,
    /// One more than the sequence number of the last recording it said it started.
    started: AtomicU64,
    /// The same, for finished.
    finished: AtomicU64,
}

impl JobLink {
    fn new() -> Self {
        Self {
            input: Mutex::new(Input::Expected),
            started: AtomicU64::new(0),
            finished: AtomicU64::new(0),
        }
    }

    pub(crate) fn finished(&self, sequence: u64) -> bool {
        self.finished.load(Ordering::SeqCst) == sequence + 1
    }

    fn started(&self, sequence: u64) -> bool {
        self.started.load(Ordering::SeqCst) == sequence + 1
    }

    fn close(&self) {
        *lock(&self.input) = Input::Closed;
    }

    fn is_open(&self) -> bool {
        matches!(*lock(&self.input), Input::Open(_))
    }

    fn send(&self, line: &[u8]) -> bool {
        match &mut *lock(&self.input) {
            Input::Open(pipe) => pipe.write_all(line).and_then(|()| pipe.flush()).is_ok(),
            Input::Expected | Input::Closed => false,
        }
    }
}

impl ProcessEventSink for JobLink {
    fn emit(&self, event: ProcessEvent) {
        let ProcessEvent::Line {
            stream: OutputStream::Stdout,
            line,
            ..
        } = event
        else {
            return;
        };
        match JobStatus::parse(&line) {
            Some(JobStatus::Started(sequence)) => {
                self.started.store(sequence + 1, Ordering::SeqCst);
            }
            Some(JobStatus::Finished(sequence)) => {
                self.finished.store(sequence + 1, Ordering::SeqCst);
            }
            None => {}
        }
    }

    fn takes_input(&self) -> bool {
        true
    }

    fn input(&self, pipe: Box<dyn Write + Send>) {
        let mut input = lock(&self.input);
        // Closed while the child was starting: dropping the pipe tells it so.
        if matches!(*input, Input::Expected) {
            *input = Input::Open(pipe);
        }
    }
}

/// What must be the same for a recording to run in a child started for another.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Fit {
    pub(crate) day: String,
    /// The command line, without the recording's own path.
    pub(crate) command: Vec<String>,
}

/// A running child started with a job pipe.
pub(crate) struct KeptChild {
    pub(crate) process: ManagedProcess,
    pub(crate) link: Arc<JobLink>,
    /// The recording it runs, or last ran.
    pub(crate) sequence: u64,
    pub(crate) fit: Fit,
    pub(crate) reference: String,
}

#[derive(Default)]
struct State {
    waiting: Option<KeptChild>,
    /// Every pipe handed out, so all of them can be closed at once.
    links: Vec<Weak<JobLink>>,
    /// Children no slot holds any more that have not exited yet.
    closing: usize,
    /// Running children that need the memory more. No pipe is offered while there are any.
    heavy: usize,
    stopping: bool,
}

impl State {
    /// Take the waiting child to close it. It counts as closing from here, so no slot can
    /// start another in between.
    fn take_to_close(&mut self) -> Option<KeptChild> {
        let child = self.waiting.take()?;
        self.closing += 1;
        Some(child)
    }
}

type Launch = Box<dyn FnOnce() + Send>;

/// Holds at most one waiting transcribe child for a live dispatcher.
pub(crate) struct ChildKeeper {
    state: Mutex<State>,
    changed: Condvar,
    /// The one thread that starts these children. On Linux a child is killed when the thread
    /// that started it ends, so it must outlive every worker thread and every child.
    launcher: Mutex<Option<(mpsc::Sender<Launch>, thread::JoinHandle<()>)>>,
}

/// While this exists, a child that needs the memory more is running.
pub(crate) struct HeavyChild<'a>(&'a ChildKeeper);

impl Drop for HeavyChild<'_> {
    fn drop(&mut self) {
        lock(&self.0.state).heavy -= 1;
    }
}

struct Closing<'a>(&'a ChildKeeper);

impl Drop for Closing<'_> {
    fn drop(&mut self) {
        lock(&self.0.state).closing -= 1;
        self.0.changed.notify_all();
    }
}

impl ChildKeeper {
    pub(crate) fn new() -> Self {
        Self {
            state: Mutex::new(State::default()),
            changed: Condvar::new(),
            launcher: Mutex::new(None),
        }
    }

    /// Give the waiting child this recording. Returns the child once it says it started.
    /// `None` means the caller must start one, and nothing was run.
    pub(crate) fn reuse(
        &self,
        fit: &Fit,
        job: impl FnOnce(u64) -> RecordingJob,
        stopping: impl Fn() -> bool,
    ) -> Option<KeptChild> {
        let mut child = {
            let mut state = lock(&self.state);
            if state.stopping || state.waiting.as_ref()?.fit != *fit {
                return None;
            }
            state.waiting.take()?
        };
        let sequence = child.sequence + 1;
        let Some(line) = job(sequence).encode() else {
            self.close(child);
            return None;
        };
        let sent = child.link.send(&line);
        let deadline = Instant::now() + START_LIMIT;
        while sent && Instant::now() < deadline && !stopping() {
            if child.link.started(sequence) {
                child.sequence = sequence;
                return Some(child);
            }
            if !matches!(child.process.poll(), Ok(None)) {
                break;
            }
            thread::sleep(POLL);
        }
        if !stopping() {
            crate::log::warn!(
                "sense: a waiting transcribe process did not take the next recording; starting a new one"
            );
        }
        if sent && matches!(child.process.poll(), Ok(None)) {
            // It was sent the recording and may still start it. It must be gone before
            // another process does.
            child.link.close();
            let _ = child.process.terminate(Duration::from_secs(2));
        }
        self.close(child);
        None
    }

    /// Before starting any transcribe child: close one that is waiting, and wait for every
    /// one let go after its recording. Their workers' memory and leases are free after this.
    pub(crate) fn make_way(&self) {
        let waiting = lock(&self.state).take_to_close();
        if let Some(child) = waiting {
            self.finish_closing(child);
        }
        self.wait_for_closing();
    }

    /// A pipe for a child about to start, or `None` when it must not wait afterwards.
    pub(crate) fn offer(&self) -> Option<Arc<JobLink>> {
        let mut state = lock(&self.state);
        if state.stopping || state.heavy > 0 {
            return None;
        }
        let link = Arc::new(JobLink::new());
        state.links.retain(|link| link.strong_count() > 0);
        state.links.push(Arc::downgrade(&link));
        Some(link)
    }

    /// The environment that tells a child what its stdin is.
    pub(crate) fn environment() -> (OsString, OsString) {
        (JOB_PIPE_ENV.into(), "1".into())
    }

    /// Start a child on the thread that outlives them all.
    pub(crate) fn launch(
        &self,
        launch: impl FnOnce() -> Result<LaunchAuthority, LaunchError> + Send + 'static,
    ) -> Result<LaunchAuthority, LaunchError> {
        let (answer, launched) = mpsc::channel();
        {
            let mut launcher = lock(&self.launcher);
            if launcher.is_none() {
                let (send, launches) = mpsc::channel::<Launch>();
                let thread = thread::Builder::new()
                    .name("transcribe-launch".into())
                    .spawn(move || {
                        for launch in launches {
                            launch();
                        }
                    })
                    .map_err(LaunchError::Spawn)?;
                *launcher = Some((send, thread));
            }
            if let Some((launches, _)) = launcher.as_ref() {
                let _ = launches.send(Box::new(move || {
                    let _ = answer.send(launch());
                }));
            }
        }
        launched.recv().unwrap_or_else(|_| {
            Err(LaunchError::Spawn(std::io::Error::other(
                "the launching thread ended",
            )))
        })
    }

    /// Keep a child that finished a recording, or close it when it may not wait.
    pub(crate) fn park(&self, child: KeptChild) {
        let refused = {
            let mut state = lock(&self.state);
            if state.stopping || state.waiting.is_some() || !child.link.is_open() {
                // Counted before the lock goes, so no new child can start in between.
                state.closing += 1;
                Some(child)
            } else {
                state.waiting = Some(child);
                None
            }
        };
        if let Some(child) = refused {
            self.finish_closing(child);
        }
    }

    /// Ask a child to go and wait until it has.
    pub(crate) fn close(&self, child: KeptChild) {
        lock(&self.state).closing += 1;
        self.finish_closing(child);
    }

    fn finish_closing(&self, mut child: KeptChild) {
        let _closing = Closing(self);
        child.link.close();
        let deadline = Instant::now() + CLOSE_LIMIT;
        while matches!(child.process.poll(), Ok(None)) {
            if Instant::now() >= deadline {
                crate::log::warn!("sense: stopping a transcribe process that did not close");
                let _ = child.process.terminate(SERVICE_SHUTDOWN_TIMEOUT);
                break;
            }
            thread::sleep(POLL);
        }
        child.process.cleanup();
    }

    fn wait_for_closing(&self) {
        let mut state = lock(&self.state);
        while state.closing > 0 {
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Close every pipe. A child in the middle of a recording finishes it and exits; the
    /// waiting one has exited when this returns.
    pub(crate) fn release(&self) {
        self.close_pipes(|_| {});
        self.make_way();
    }

    /// Like [`Self::release`], for a child that needs the memory more. Children started
    /// before the returned guard drops are not offered a pipe.
    pub(crate) fn admit_heavy(&self) -> HeavyChild<'_> {
        self.close_pipes(|state| state.heavy += 1);
        let heavy = HeavyChild(self);
        self.make_way();
        heavy
    }

    /// Close every pipe for good, without waiting for anything.
    pub(crate) fn stop(&self) {
        self.close_pipes(|state| state.stopping = true);
    }

    /// After every worker thread has ended: wait for the last child, then end the thread
    /// that started them. Returns whether that thread ended without a panic.
    pub(crate) fn finish(&self) -> bool {
        self.make_way();
        let launcher = lock(&self.launcher).take();
        launcher.is_none_or(|(launches, thread)| {
            drop(launches);
            thread.join().is_ok()
        })
    }

    fn close_pipes(&self, change: impl FnOnce(&mut State)) {
        let links = {
            let mut state = lock(&self.state);
            change(&mut state);
            std::mem::take(&mut state.links)
        };
        for link in links.iter().filter_map(Weak::upgrade) {
            link.close();
        }
    }

    /// Clear away a waiting child that has gone by itself, at its idle limit or because a
    /// setting changed. Never asks one to go.
    pub(crate) fn reap_exited(&self) {
        let gone = {
            let mut state = lock(&self.state);
            let running = state
                .waiting
                .as_mut()
                .is_none_or(|child| matches!(child.process.poll(), Ok(None)));
            if running { None } else { state.waiting.take() }
        };
        if let Some(mut child) = gone {
            child.process.cleanup();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_child_whose_start_overlaps_heavier_work_does_not_get_to_wait() {
        let keeper = ChildKeeper::new();
        let link = keeper.offer().expect("offered before the heavier work");
        let heavy = keeper.admit_heavy();
        // The child has started by now, and its pipe arrives late.
        let (_read, write) = std::io::pipe().expect("pipe");
        link.input(Box::new(write));
        assert!(!link.is_open());
        assert!(keeper.offer().is_none(), "nor is one started beside it");
        drop(heavy);
        assert!(keeper.offer().is_some());
    }
}
