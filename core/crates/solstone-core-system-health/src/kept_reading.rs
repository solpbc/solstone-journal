// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How the two slow search health readings are kept between requests: the index
//! measured against the disk, and the recent update outcomes. Each has its own
//! [`KeptReadings`], with its own refreshes, and decides for itself which
//! journals are large enough to keep.

use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_generation;

/// A reading that takes at least this long is kept for the surfaces that are
/// read often.
pub(crate) const EXPENSIVE_READING: Duration = Duration::from_millis(250);
/// How long a kept reading serves before one refresh starts.
pub(crate) const REUSE_FOR: Duration = Duration::from_secs(60);

/// Who is asking for a kept reading.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reader {
    /// A page the owner is waiting on. It is never held for a new reading
    /// while an earlier one exists.
    Page,
    /// A background worker, which can wait for the reading it starts.
    Worker,
}

pub(crate) struct Reading<T> {
    pub(crate) value: T,
    /// The journal is large enough for a slow reading to be worth keeping. An
    /// empty or small journal that crosses [`EXPENSIVE_READING`] through cold
    /// paging or a busy host is not an expensive one, and keeps reading fresh.
    pub(crate) keepable: bool,
}

struct Kept<T> {
    value: Arc<T>,
    at: Instant,
    /// The whole-journal restore generation the reading began under. A restore
    /// since makes it another journal's.
    generation: u64,
}

pub(crate) struct KeptReadings<T> {
    kept: Mutex<HashMap<PathBuf, Kept<T>>>,
    /// Journals with a refresh running. Separate from `kept`, so replacing or
    /// dropping a reading never touches it: only the refresh's own guard ends
    /// it. Taken after `kept` when both are held.
    refreshing: Mutex<HashSet<PathBuf>>,
}

impl<T> Default for KeptReadings<T> {
    fn default() -> Self {
        Self {
            kept: Mutex::default(),
            refreshing: Mutex::default(),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<T: Send + Sync + 'static> KeptReadings<T> {
    /// A reading for a surface that asks often. A journal whose reading is
    /// cheap is read every time. An expensive one keeps its last reading: a
    /// caller gets it at once, and once it is a minute old, one refresh at a
    /// time replaces it, on its own thread for a page and in place for a
    /// worker. Only the first reading of an expensive journal, or the first
    /// after a whole-journal restore, has nothing to serve and is waited for.
    pub(crate) fn recent<E: Display>(
        &'static self,
        journal: &Path,
        reader: Reader,
        read: impl FnOnce(&Path) -> Result<Reading<T>, E> + Send + 'static,
    ) -> Result<Arc<T>, E> {
        let served = {
            let kept = lock(&self.kept);
            match kept.get(journal) {
                Some(entry) if entry.generation == whole_journal_restore_generation(journal) => {
                    // A refresh already running is the refresh; none starts beside it.
                    if entry.at.elapsed() < REUSE_FOR
                        || !lock(&self.refreshing).insert(journal.to_path_buf())
                    {
                        return Ok(Arc::clone(&entry.value));
                    }
                    Some(Arc::clone(&entry.value))
                }
                _ => None,
            }
        };
        let Some(served) = served else {
            return self.read_and_keep(journal, read);
        };
        // Made with the locks released: the guard takes one when it ends.
        let refresh = Refresh {
            running: &self.refreshing,
            journal: journal.to_path_buf(),
        };
        if reader == Reader::Worker {
            return self.read_and_keep(&refresh.journal, read);
        }
        std::thread::spawn(move || {
            // A failed refresh drops the kept reading, so the next caller
            // reads for itself.
            if let Err(error) = self.read_and_keep(&refresh.journal, read) {
                log::warn!("search index status refresh failed: {error}");
            }
        });
        Ok(served)
    }

    /// A caller that coordinates its own bounded wait needs the last reading
    /// and whether it is still fresh before starting a walk.
    pub(crate) fn last(&self, journal: &Path) -> Option<(Arc<T>, bool)> {
        let kept = lock(&self.kept);
        let entry = kept.get(journal)?;
        (entry.generation == whole_journal_restore_generation(journal))
            .then(|| (Arc::clone(&entry.value), entry.at.elapsed() < REUSE_FOR))
    }

    /// Read, and keep the result when it was expensive. A cheap, below-floor or
    /// failed reading drops what was kept. One that began before the kept
    /// reading finished is older than it, and changes nothing.
    pub(crate) fn read_and_keep<E>(
        &self,
        journal: &Path,
        read: impl FnOnce(&Path) -> Result<Reading<T>, E>,
    ) -> Result<Arc<T>, E> {
        let started = Instant::now();
        let generation = whole_journal_restore_generation(journal);
        let reading = read(journal).map(|reading| (Arc::new(reading.value), reading.keepable));
        let mut kept = lock(&self.kept);
        if kept.get(journal).is_none_or(|entry| entry.at <= started) {
            match &reading {
                Ok((value, true)) if started.elapsed() >= EXPENSIVE_READING => {
                    let entry = Kept {
                        value: Arc::clone(value),
                        at: Instant::now(),
                        generation,
                    };
                    kept.insert(journal.to_path_buf(), entry);
                }
                _ => {
                    kept.remove(journal);
                }
            }
        }
        reading.map(|(value, _)| value)
    }
}

/// Ends a refresh however it ends, a panic included. Only this guard removes
/// the journal from the running set, so one refresh runs at a time.
struct Refresh<'a> {
    running: &'a Mutex<HashSet<PathBuf>>,
    journal: PathBuf,
}

impl Drop for Refresh<'_> {
    fn drop(&mut self) {
        lock(self.running).remove(&self.journal);
    }
}

#[cfg(test)]
impl<T> KeptReadings<T> {
    /// Keep `value` as if it had been read `age` ago.
    pub(crate) fn keep(&self, journal: &Path, value: T, age: Duration) {
        let entry = Kept {
            value: Arc::new(value),
            at: Instant::now().checked_sub(age).unwrap(),
            generation: whole_journal_restore_generation(journal),
        };
        lock(&self.kept).insert(journal.to_path_buf(), entry);
    }

    /// What is kept, and whether a refresh is running.
    pub(crate) fn kept(&self, journal: &Path) -> Option<(Arc<T>, bool)> {
        let kept = lock(&self.kept);
        let entry = kept.get(journal)?;
        let running = lock(&self.refreshing).contains(journal);
        Some((Arc::clone(&entry.value), running))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::thread::ThreadId;

    use super::*;

    static READINGS: LazyLock<KeptReadings<usize>> = LazyLock::new(KeptReadings::default);
    const STALE: Duration = Duration::from_secs(240);

    /// One journal's readings, and the thread each ran on.
    struct Fixture {
        journal: tempfile::TempDir,
        ran_on: Arc<Mutex<Vec<ThreadId>>>,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                journal: tempfile::tempdir().unwrap(),
                ran_on: Arc::default(),
            }
        }

        fn keep(&self, value: usize, age: Duration) {
            READINGS.keep(self.journal.path(), value, age);
        }

        fn kept(&self) -> Option<(usize, bool)> {
            READINGS
                .kept(self.journal.path())
                .map(|(value, running)| (*value, running))
        }

        /// As a whole-journal restore does.
        fn restore(&self) {
            lock(&READINGS.kept)
                .get_mut(self.journal.path())
                .unwrap()
                .generation += 1;
        }

        fn runs(&self) -> usize {
            self.ran_on.lock().unwrap().len()
        }

        fn ask(
            &self,
            reader: Reader,
            read: impl FnOnce(&Path) -> Result<Reading<usize>, String> + Send + 'static,
        ) -> Result<usize, String> {
            READINGS
                .recent(self.journal.path(), reader, read)
                .map(|value| *value)
        }

        /// Ask with a reading that is expensive once `released`.
        fn ask_slow(&self, reader: Reader, value: usize, released: Receiver<()>) -> usize {
            let ran_on = Arc::clone(&self.ran_on);
            self.ask(reader, move |_| {
                ran_on.lock().unwrap().push(std::thread::current().id());
                // A test that never releases it fails on its own assertion,
                // not by hanging.
                let _ = released.recv_timeout(Duration::from_secs(20));
                std::thread::sleep(EXPENSIVE_READING + Duration::from_millis(50));
                Ok(large(value))
            })
            .unwrap()
        }

        /// Ask with a reading that should not run.
        fn ask_unread(&self, reader: Reader) -> usize {
            self.ask_slow(reader, 999, channel().1)
        }
    }

    fn large(value: usize) -> Reading<usize> {
        Reading {
            value,
            keepable: true,
        }
    }

    fn released() -> Receiver<()> {
        let (release, released): (Sender<()>, _) = channel();
        release.send(()).unwrap();
        released
    }

    fn until(what: &str, done: impl Fn() -> bool) {
        let started = Instant::now();
        while !done() {
            assert!(started.elapsed() < Duration::from_secs(30), "{what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_recent_reading_is_served_as_it_is() {
        let journal = Fixture::new();
        journal.keep(1, Duration::ZERO);
        for reader in [Reader::Page, Reader::Worker] {
            assert_eq!(journal.ask_unread(reader), 1);
        }
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(journal.runs(), 0, "a reading started");
        assert_eq!(journal.kept(), Some((1, false)));
    }

    /// A page asked for an expensive journal's reading a while after the last
    /// one used to wait for a whole new one.
    #[test]
    fn a_page_gets_the_kept_reading_while_one_refresh_runs() {
        let journal = Fixture::new();
        journal.keep(1, STALE);
        let (release, released) = channel();
        assert_eq!(journal.ask_slow(Reader::Page, 2, released), 1);
        until("the refresh starts", || journal.runs() == 1);
        assert_ne!(
            journal.ran_on.lock().unwrap()[0],
            std::thread::current().id()
        );
        assert_eq!(journal.kept(), Some((1, true)));
        // Nobody starts a second one meanwhile, or waits for the first.
        for reader in [Reader::Page, Reader::Worker] {
            assert_eq!(journal.ask_unread(reader), 1);
        }
        release.send(()).unwrap();
        until("the refresh lands", || journal.kept() == Some((2, false)));
        assert_eq!(journal.ask_unread(Reader::Page), 2);
        assert_eq!(journal.runs(), 1);
    }

    /// A worker and a page used to read an expensive journal once each.
    #[test]
    fn a_worker_waits_for_its_own_refresh_and_the_page_reads_it() {
        let journal = Fixture::new();
        journal.keep(1, STALE);
        assert_eq!(journal.ask_slow(Reader::Worker, 2, released()), 2);
        assert_eq!(
            *journal.ran_on.lock().unwrap(),
            [std::thread::current().id()]
        );
        assert_eq!(journal.kept(), Some((2, false)));
        assert_eq!(journal.ask_unread(Reader::Page), 2);
        assert_eq!(journal.runs(), 1);
    }

    #[test]
    fn a_first_reading_is_waited_for_and_kept_only_when_expensive_and_large() {
        for reader in [Reader::Page, Reader::Worker] {
            let journal = Fixture::new();
            for value in [1, 2] {
                assert_eq!(journal.ask(reader, move |_| Ok(large(value))), Ok(value));
                assert_eq!(journal.kept(), None, "a cheap reading was kept");
            }
            let small = journal.ask(reader, |_| {
                std::thread::sleep(EXPENSIVE_READING + Duration::from_millis(50));
                Ok(Reading {
                    value: 3,
                    keepable: false,
                })
            });
            assert_eq!(small, Ok(3));
            assert_eq!(journal.kept(), None, "a small journal's reading was kept");
            assert_eq!(journal.ask_slow(reader, 4, released()), 4);
            assert_eq!(
                *journal.ran_on.lock().unwrap(),
                [std::thread::current().id()]
            );
            assert_eq!(journal.kept(), Some((4, false)));
        }
    }

    /// A refresh that comes back cheap (the files now in the OS cache) used to
    /// be thrown away while the old reading stayed, served until restart.
    #[test]
    fn a_cheap_or_failed_refresh_ends_the_kept_reading() {
        for refresh in [Ok(2), Err("unreadable".to_owned())] {
            let journal = Fixture::new();
            journal.keep(1, STALE);
            let read = refresh.clone();
            assert_eq!(journal.ask(Reader::Page, move |_| read.map(large)), Ok(1));
            until("the kept reading is dropped", || journal.kept().is_none());
            // A worker gets its own refresh's result, the error included.
            journal.keep(1, STALE);
            until("the page's refresh ends", || {
                journal.kept() == Some((1, false))
            });
            let read = refresh.clone();
            assert_eq!(
                journal.ask(Reader::Worker, move |_| read.map(large)),
                refresh
            );
            assert_eq!(journal.kept(), None);
        }
    }

    /// A refresh that dies must not leave the old reading in place for good.
    #[test]
    fn a_refresh_that_panics_is_tried_again() {
        let journal = Fixture::new();
        journal.keep(1, STALE);
        assert_eq!(journal.ask(Reader::Page, |_| panic!("injected")), Ok(1));
        until("the mark clears", || journal.kept() == Some((1, false)));
        assert_eq!(journal.ask_slow(Reader::Page, 2, released()), 1);
        until("the next one lands", || journal.kept() == Some((2, false)));
    }

    /// After a whole-journal restore the kept reading describes the journal
    /// that was replaced.
    #[test]
    fn a_reading_from_before_a_restore_is_not_served() {
        for reader in [Reader::Page, Reader::Worker] {
            let journal = Fixture::new();
            journal.keep(1, Duration::ZERO);
            journal.restore();
            assert_eq!(journal.ask_slow(reader, 2, released()), 2);
            assert_eq!(
                *journal.ran_on.lock().unwrap(),
                [std::thread::current().id()]
            );
            assert_eq!(journal.kept(), Some((2, false)));
        }
    }

    /// A restore while a refresh runs makes the next caller read for itself,
    /// and a cheap reading there drops what was kept. The running refresh is
    /// still the refresh: none starts beside it, and when it ends, older than
    /// what is kept, it leaves the newer reading, whatever it found.
    #[test]
    fn a_reading_beside_a_running_refresh_starts_no_second_one() {
        for first_result in [Ok(large(2)), Err("unreadable".to_owned())] {
            let journal = Fixture::new();
            journal.keep(1, STALE);
            let (release, first) = channel::<()>();
            let ran_on = Arc::clone(&journal.ran_on);
            let served = journal.ask(Reader::Page, move |_| {
                ran_on.lock().unwrap().push(std::thread::current().id());
                let _ = first.recv_timeout(Duration::from_secs(20));
                std::thread::sleep(EXPENSIVE_READING);
                first_result
            });
            assert_eq!(served, Ok(1));
            until("the refresh runs", || journal.runs() == 1);
            journal.restore();
            assert_eq!(journal.ask(Reader::Page, |_| Ok(large(3))), Ok(3));
            assert_eq!(journal.kept(), None);
            assert_eq!(journal.ask_slow(Reader::Page, 4, released()), 4);
            assert_eq!(journal.kept(), Some((4, true)));
            // Stale again: still the first refresh's turn.
            journal.keep(4, STALE);
            for reader in [Reader::Page, Reader::Worker] {
                assert_eq!(journal.ask_unread(reader), 4);
            }
            std::thread::sleep(Duration::from_millis(300));
            assert_eq!(journal.runs(), 2, "a second refresh started");
            // The kept reading was taken after the first refresh began.
            journal.keep(4, Duration::ZERO);
            release.send(()).unwrap();
            until("the first refresh ends", || {
                journal.kept() == Some((4, false))
            });
        }
    }
}
