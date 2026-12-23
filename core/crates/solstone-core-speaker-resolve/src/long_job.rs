// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the two long speaker jobs, the catch-up and the repair, share.
//!
//! Each goes back over old recordings one at a time, holding the entity trust
//! lock for one turn and leaving it free between turns.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use solstone_core_journal_io::{DEFAULT_LOCK_POLL_INTERVAL, ObjectIdentity};

/// How long a job leaves the entity trust lock free after each turn.
///
/// Each turn takes the lock and the next one takes it again at once. A waiter
/// in another process retries at random intervals no longer than
/// [`DEFAULT_LOCK_POLL_INTERVAL`], so without a pause it almost never lands in
/// the gap, and a writer that does not retry loses its turn for good. Twice the
/// longest retry interval lets every waiter try at least once before the job
/// continues.
const ENTITY_TRUST_YIELD: Duration = DEFAULT_LOCK_POLL_INTERVAL.saturating_mul(2);

/// End a turn: with the entity trust lock released, let whoever waits have it.
pub(crate) fn let_others_in() {
    std::thread::sleep(ENTITY_TRUST_YIELD);
    #[cfg(test)]
    test_control::stop_point();
}

type Key = (ObjectIdentity, String);

/// One job's operations with an attempt running in this process.
pub(crate) struct RunningJobs(Mutex<Vec<Key>>);

impl RunningJobs {
    pub(crate) const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    fn lock(&self) -> MutexGuard<'_, Vec<Key>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Register an attempt until the guard drops. `None` when the operation
    /// already has one.
    pub(crate) fn claim(
        &'static self,
        journal: ObjectIdentity,
        operation_id: &str,
    ) -> Option<RunningJob> {
        let key = (journal, operation_id.to_owned());
        let mut running = self.lock();
        if running.contains(&key) {
            return None;
        }
        running.push(key.clone());
        Some(RunningJob { jobs: self, key })
    }

    /// Read an operation's log, told whether an attempt is running.
    ///
    /// An attempt registers before its first row and unregisters after its
    /// last, so an operation that isn't running here has nothing in flight and
    /// its log is final.
    pub(crate) fn read<T>(
        &self,
        journal: ObjectIdentity,
        operation_id: &str,
        read: impl FnOnce(bool) -> T,
    ) -> T {
        let running = self.lock();
        let is_running = running
            .iter()
            .any(|(root, id)| *root == journal && id == operation_id);
        read(is_running)
    }
}

/// A running attempt's place in its job's [`RunningJobs`].
pub(crate) struct RunningJob {
    jobs: &'static RunningJobs,
    key: Key,
}

impl Drop for RunningJob {
    fn drop(&mut self) {
        self.jobs.lock().retain(|key| *key != self.key);
        #[cfg(test)]
        test_control::look();
    }
}

/// Test control over a job: stop it part way, or make its turns slow.
#[cfg(test)]
pub(crate) mod test_control {
    use std::cell::{Cell, RefCell};
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;
    use std::time::Duration;

    thread_local! {
        static LOOK: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
        static STOP_IN: Cell<Option<usize>> = const { Cell::new(None) };
        static PASSED: Cell<usize> = const { Cell::new(0) };
    }

    /// Stop this thread's job, as a killed process would, at the stop point
    /// after the next `points`. `None` never stops it.
    pub(crate) fn stop_after(points: Option<usize>) {
        STOP_IN.set(points);
        PASSED.set(0);
    }

    /// Stop points this thread passed since [`stop_after`].
    pub(crate) fn passed() -> usize {
        PASSED.get()
    }

    /// Points left before the stop, or `None` once it has come.
    pub(crate) fn left() -> Option<usize> {
        STOP_IN.get()
    }

    /// Look at this thread's job at each stop point, inside each of a repair's surveys, and
    /// as it unregisters.
    pub(crate) fn look_with(look: impl Fn() + 'static) {
        LOOK.set(Some(Box::new(look)));
    }

    pub(crate) fn look() {
        LOOK.with_borrow(|look| look.iter().for_each(|look| look()));
    }

    /// Before and after each log row, and after each turn.
    pub(crate) fn stop_point() {
        look();
        PASSED.set(PASSED.get() + 1);
        match STOP_IN.get() {
            Some(0) => {
                STOP_IN.set(None);
                panic!("stopped by the test");
            }
            Some(left) => STOP_IN.set(Some(left - 1)),
            None => {}
        }
    }

    /// A voice that points one way: 0 is the owner's in these jobs' tests.
    pub(crate) fn voice(axis: usize) -> Vec<f32> {
        let mut voice = vec![0.0_f32; 256];
        voice[axis] = 1.0;
        voice
    }

    /// The name of the model that voices are read with now, as voice data keeps it.
    pub(crate) fn model() -> Vec<u8> {
        let name = "wespeaker-resnet34-256"
            .chars()
            .flat_map(|c| u32::from(c).to_le_bytes())
            .collect::<Vec<_>>();
        solstone_core_npy::write_npy("<U22", "()", &name)
    }

    /// Give a recording one transcribed line, and its voice.
    pub(crate) fn one_line(segment: &Path, axis: usize) {
        use std::io::Write;
        let floats = voice(axis)
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect::<Vec<_>>();
        let npy = solstone_core_npy::write_npy;
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (member, bytes) in [
            ("embeddings.npy", npy("<f4", "(1, 256)", &floats)),
            (
                "statement_ids.npy",
                npy("<i4", "(1,)", &1_i32.to_le_bytes()),
            ),
            ("encoder.npy", model()),
        ] {
            let options = zip::write::SimpleFileOptions::default();
            archive.start_file(member, options).unwrap();
            archive.write_all(&bytes).unwrap();
        }
        std::fs::create_dir_all(segment).unwrap();
        let archive = archive.finish().unwrap().into_inner();
        std::fs::write(segment.join("audio.npz"), archive).unwrap();
        let transcript = "{\"raw\":\"audio.flac\"}\n{\"start\":\"00:00:01\",\"text\":\"a line\"}\n";
        std::fs::write(segment.join("audio.jsonl"), transcript).unwrap();
    }

    /// The journal whose jobs hold the entity trust lock for 100ms around each
    /// turn, as a slow recording on a real journal does.
    static SLOW_TURNS: Mutex<Option<PathBuf>> = Mutex::new(None);

    pub(crate) fn hold_slow_turn(
        journal_root: &Path,
    ) -> Option<solstone_core_entity::EntityTrustLock> {
        let slow = SLOW_TURNS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()?;
        if journal_root.canonicalize().ok()? != slow {
            return None;
        }
        let trust = solstone_core_entity::hold_entity_trust_lock(journal_root).ok()?;
        std::thread::sleep(Duration::from_millis(100));
        Some(trust)
    }

    /// A writer in another process, waiting 600ms for the entity trust lock,
    /// gets it while the job `start` launched still has turns to take. Turns
    /// hold the lock for 100ms, about the ratio of a real turn (under two
    /// seconds) to the ten seconds such a writer waits.
    #[cfg(feature = "full-tests")]
    pub(crate) fn assert_a_waiter_gets_in(
        journal_root: &Path,
        start: impl FnOnce(),
        is_running: impl Fn() -> bool,
    ) {
        use solstone_core_journal_io::{LockError, LockOptions, hold_lock};

        /// The slow turns are for one test at a time.
        static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                *SLOW_TURNS.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let _reset = Reset;
        *SLOW_TURNS.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(journal_root.canonicalize().unwrap());

        let lock_file = journal_root.join("health/locks/entity-trust");
        let wait = |timeout| {
            hold_lock(
                &lock_file,
                LockOptions {
                    timeout,
                    ..Default::default()
                },
            )
        };
        start();
        let started = std::time::Instant::now();
        while !matches!(wait(Duration::ZERO), Err(LockError::Timeout(_))) {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "the job never took the entity trust lock"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
        let waiter = wait(Duration::from_millis(600));
        let running = is_running();
        assert!(
            waiter.is_ok(),
            "a waiting writer lost the entity trust lock to the job: {waiter:?}"
        );
        assert!(running, "the writer only got in once the job had ended");
        drop(waiter);

        let started = std::time::Instant::now();
        while is_running() {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "the job did not finish after the writer released the lock"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}
