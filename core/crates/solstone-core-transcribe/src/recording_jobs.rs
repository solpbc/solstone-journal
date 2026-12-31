// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Running later recordings in a process that still holds a warm speech worker.
//!
//! Each recording runs exactly as it would in a process of its own: settings, engine and
//! generation are read again, and any result but success ends the process with its code.
//! Only the worker is kept, and only until the job pipe closes, the idle limit passes, or
//! the settings or installed speech packs change.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use solstone_core_system::process::{JobPipe, JobStatus, RecordingJob};

use crate::backend::speech_worker::{DEFAULT_WARM_IDLE_TIMEOUT, LiveAdditionalSpeechRecognizer};
use crate::stage::{RecordingEnvironment, set_later_recording};
use crate::{CliHostPolicy, CliRun, CliRunError, backend, run_cli_in_with_policy};

/// How often a waiting process looks at what would end the wait.
const WATCH_INTERVAL: Duration = Duration::from_secs(1);

/// The speech worker shared by one process's recordings.
pub struct KeptWorker(pub(crate) LiveAdditionalSpeechRecognizer);

impl KeptWorker {
    /// [`crate::run_cli_in`], on this worker.
    pub fn run_cli_in(
        &self,
        terminal: Option<&str>,
        arguments: impl IntoIterator<Item = String>,
        journal_path: &Path,
        on_day: &mut dyn FnMut(&Path),
        #[cfg(windows)] admitted: Option<&solstone_core_system::process::AdmittedWindowsLaunch>,
    ) -> Result<CliRun, CliRunError> {
        let floor_bytes = backend::platform_floor_bytes();
        run_cli_in_with_policy(
            terminal,
            arguments,
            journal_path,
            on_day,
            CliHostPolicy {
                local_backend: backend::local_stt_backend(),
                available_bytes: self.make_room(floor_bytes, &backend::read_available_bytes),
                floor_bytes,
                skip_supervisor_check: false,
                recognizer: Some(&self.0),
            },
            #[cfg(windows)]
            admitted,
        )
    }

    /// Free memory for the next recording. When it is under the floor, close the idle
    /// worker and look again, so our own worker can't be what holds a recording back.
    pub(crate) fn make_room(
        &self,
        floor_bytes: Option<u64>,
        available_bytes: &dyn Fn() -> Option<u64>,
    ) -> Option<u64> {
        let available = available_bytes();
        if available < floor_bytes && available.is_some() && self.0.is_warm() {
            self.0.flush();
            return available_bytes();
        }
        available
    }
}

/// The files whose content decides what a new process would do. A wait ends when any of
/// them changes.
#[derive(Clone)]
struct Watched(Vec<PathBuf>);

impl Watched {
    fn read(&self) -> Vec<Option<Vec<u8>>> {
        self.0.iter().map(|path| std::fs::read(path).ok()).collect()
    }
}

/// This process's later recordings, sent by the process that started it.
pub struct RecordingJobs {
    worker: KeptWorker,
    jobs: Receiver<RecordingJob>,
    watched: Watched,
    idle: Duration,
}

impl RecordingJobs {
    /// Take the job pipe this process was offered, if it was. Call it before starting any
    /// thread or process. `None` means one recording and no more.
    pub fn take(journal_path: &Path) -> Option<Self> {
        let pipe = match JobPipe::take() {
            Ok(pipe) => pipe?,
            Err(error) => {
                log::warn!("recording job pipe unavailable: {error}");
                return None;
            }
        };
        let recognizer = LiveAdditionalSpeechRecognizer::production_dark()
            .ok()?
            .kept_between_recordings(
                solstone_core_system::memory_admission::total_physical_bytes(),
            );
        let mut watched = vec![solstone_core_journal_config::get_journal_config_path(
            journal_path,
        )];
        if let Ok(paths) = solstone_core_speech_packs::SpeechPackPaths::for_current_account() {
            watched.push(paths.state_file());
        }
        Self::new(pipe, recognizer, watched, DEFAULT_WARM_IDLE_TIMEOUT)
    }

    pub(crate) fn new(
        mut pipe: JobPipe,
        recognizer: LiveAdditionalSpeechRecognizer,
        watched: Vec<PathBuf>,
        idle: Duration,
    ) -> Option<Self> {
        let (send, jobs) = mpsc::channel();
        let closing = recognizer.clone();
        thread::Builder::new()
            .name("recording-jobs".to_owned())
            .spawn(move || {
                while let Some(job) = pipe.next_job() {
                    if send.send(job).is_err() {
                        return;
                    }
                }
                // Closed, possibly in the middle of a recording: an idle worker goes now,
                // and one in use goes with its session.
                closing.retire();
            })
            .map_err(|error| log::warn!("recording job reader unavailable: {error}"))
            .ok()?;
        Some(Self {
            worker: KeptWorker(recognizer),
            jobs,
            watched: Watched(watched),
            idle,
        })
    }

    /// Run the recording this process was started for, then each one sent, until something
    /// ends the wait. `record` runs one recording and returns its exit code. When this
    /// returns, no worker is left and the leases it held are free.
    pub fn run(
        self,
        arguments: Vec<String>,
        output: &mut dyn Write,
        record: &mut dyn FnMut(&KeptWorker, Vec<String>) -> u8,
    ) -> u8 {
        let code = self.run_all(arguments, output, record);
        self.worker.0.retire();
        code
    }

    fn run_all(
        &self,
        mut arguments: Vec<String>,
        mut output: &mut dyn Write,
        record: &mut dyn FnMut(&KeptWorker, Vec<String>) -> u8,
    ) -> u8 {
        let recognizer = &self.worker.0;
        let mut sequence = 0;
        let mut idle_until = Instant::now();
        loop {
            // Read before the recording reads them, so a change during it is seen.
            let before = self.watched.read();
            let code = record(&self.worker, arguments);
            if code != 0 {
                return code;
            }
            if let Some(open) = recognizer.take_last_open() {
                // The limit counts from the last recording that used the worker. Others,
                // such as silent ones or another language, don't extend it.
                idle_until = Instant::now() + self.idle;
                let _ = JobStatus::write_worker(&mut output, open.warm, open.elapsed);
            }
            if self.watched.read() != before
                || !recognizer.close_idle_at(idle_until)
                || JobStatus::Finished(sequence).write_to(&mut output).is_err()
            {
                return code;
            }
            let Some(job) = self.next(&before) else {
                return code;
            };
            // From here the idle limit can't take the worker from under the recording.
            recognizer.hold_idle();
            if !recognizer.is_warm()
                || JobStatus::Started(job.sequence)
                    .write_to(&mut output)
                    .is_err()
            {
                // The sender never saw it start, so it runs the recording itself.
                return code;
            }
            sequence = job.sequence;
            set_later_recording(RecordingEnvironment {
                segment_meta: job.segment_meta,
                queue_wait_ms: job.queue_wait_ms,
            });
            arguments = job.arguments;
        }
    }

    /// The next recording, or `None` when the wait is over.
    fn next(&self, before: &[Option<Vec<u8>>]) -> Option<RecordingJob> {
        loop {
            match self.jobs.recv_timeout(WATCH_INTERVAL.min(self.idle)) {
                Ok(job) => return (self.watched.read() == before).then_some(job),
                Err(RecvTimeoutError::Disconnected) => return None,
                Err(RecvTimeoutError::Timeout) => {
                    if !self.worker.0.is_warm() || self.watched.read() != before {
                        return None;
                    }
                }
            }
        }
    }
}
