// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One question at a time to each drive. A drive that's failing can take
//! minutes to answer, or never does, and nobody can take a question back. So
//! there's never more than one waiting for it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

#[derive(Default)]
pub(crate) struct Lines {
    asked: Mutex<HashSet<PathBuf>>,
    answered: Condvar,
}

/// The drive is free again, also when asking it went wrong.
struct Asking(Arc<Lines>, PathBuf);

impl Drop for Asking {
    fn drop(&mut self) {
        let mut asked = self.0.asked.lock().unwrap_or_else(PoisonError::into_inner);
        asked.remove(&self.1);
        self.0.answered.notify_all();
    }
}

impl Lines {
    /// None when there's no answer in this time.
    pub(crate) fn ask<T: Send + 'static>(
        self: &Arc<Self>,
        drive: &Path,
        most: Duration,
        ask: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        let until = Instant::now() + most;
        let asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = self
            .answered
            .wait_timeout_while(asked, most, |asked| asked.contains(drive));
        let (mut asked, late) = waited.unwrap_or_else(PoisonError::into_inner);
        if late.timed_out() && asked.contains(drive) {
            return None;
        }
        asked.insert(drive.to_path_buf());
        drop(asked);
        let asking = Asking(Arc::clone(self), drive.to_path_buf());
        let (to, from) = channel();
        let thread = std::thread::Builder::new().name("bundles-drive".to_owned());
        let started = thread.spawn(move || {
            let answer = ask();
            drop(asking);
            // Nobody may be waiting for it any more.
            let _ = to.send(answer);
        });
        started.ok()?;
        let left = until.saturating_duration_since(Instant::now());
        from.recv_timeout(left).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOON: Duration = Duration::from_millis(50);
    const LONG: Duration = Duration::from_secs(20);

    #[test]
    fn one_question_at_a_time_to_each_drive() {
        let lines = Arc::new(Lines::default());
        let (one, other) = (Path::new("/one"), Path::new("/other"));
        let (go, wait) = channel::<()>();
        assert_eq!(lines.ask(one, SOON, move || wait.recv().is_ok()), None);
        // It's still waiting for that answer, and nobody else has to.
        assert_eq!(lines.ask(one, SOON, || 1), None);
        assert_eq!(lines.ask(other, LONG, || 2), Some(2));
        go.send(()).unwrap();
        assert_eq!(lines.ask(one, LONG, || 3), Some(3));
    }

    #[test]
    fn two_who_ask_at_once_both_get_an_answer() {
        let lines = Arc::new(Lines::default());
        let drive = Path::new("/drive");
        std::thread::scope(|scope| {
            let all: Vec<_> = (0..8)
                .map(|n| {
                    scope.spawn({
                        let lines = &lines;
                        move || {
                            lines.ask(drive, LONG, move || {
                                std::thread::sleep(Duration::from_millis(5));
                                n
                            })
                        }
                    })
                })
                .collect();
            for (n, one) in all.into_iter().enumerate() {
                assert_eq!(one.join().unwrap(), Some(n));
            }
        });
    }
}
