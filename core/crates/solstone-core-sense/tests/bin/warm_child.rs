// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A stand-in for a transcribe child that keeps a speech worker between recordings. It
//! speaks the real job pipe protocol. Its worker is a grandchild that is slow to exit, and
//! both hold a lock for as long as they live, so a test can tell who is still running.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use solstone_core_system::process::{JobPipe, JobStatus};

const EVENTS: &str = "events.log";

/// The journal of a media file, when a test there wants events.
pub fn journal_of(file: &Path) -> Option<PathBuf> {
    file.ancestors()
        .find(|path| path.join(EVENTS).is_file())
        .map(Path::to_path_buf)
}

pub fn event(journal: &Path, line: &str) {
    let mut log = OpenOptions::new()
        .append(true)
        .open(journal.join(EVENTS))
        .expect("events log");
    log.write_all(format!("{line}\n").as_bytes())
        .expect("write event");
}

fn hold_lock(journal: &Path, role: &str) -> File {
    let path = journal.join(format!("{role}-{}.lock", std::process::id()));
    let file = File::create(path).expect("lock file");
    file.lock().expect("lock");
    file
}

pub fn run_worker(journal: &Path) {
    let _alive = hold_lock(journal, "worker");
    event(journal, &format!("worker-start {}", std::process::id()));
    let mut end = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut end);
    std::thread::sleep(Duration::from_millis(400));
    event(journal, &format!("worker-exit {}", std::process::id()));
}

struct Worker(Child);

impl Worker {
    fn start(journal: &Path) -> Self {
        let child = Command::new(std::env::current_exe().expect("own path"))
            .arg("--worker")
            .arg(journal)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .expect("start worker");
        Self(child)
    }

    fn stop(mut self) {
        drop(self.0.stdin.take());
        self.0.wait().expect("worker exit");
    }
}

pub fn run_child(journal: &Path, file: &Path) -> ! {
    let pid = std::process::id();
    let pipe = JobPipe::take().expect("job pipe");
    let offered = pipe.is_some();
    event(journal, &format!("child-start {pid} offered={offered}"));
    let lease = hold_lock(journal, "child");
    let worker = Worker::start(journal);
    let (send, jobs) = mpsc::channel();
    if let Some(mut pipe) = pipe {
        let journal = journal.to_path_buf();
        std::thread::spawn(move || {
            while let Some(job) = pipe.next_job() {
                if send.send(job).is_err() {
                    return;
                }
            }
            event(&journal, &format!("pipe-closed {pid}"));
        });
    }
    let leave = |worker: Worker, lease: File, code: i32| -> ! {
        worker.stop();
        event(journal, &format!("child-exit {pid} {code}"));
        drop(lease);
        std::process::exit(code)
    };
    let mut file = file.to_path_buf();
    let mut meta = std::env::var("SEGMENT_META").ok();
    let mut queue_wait = std::env::var("SOL_QUEUE_WAIT_MS").ok();
    let mut sequence = 0;
    loop {
        let name = file
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        event(
            journal,
            &format!(
                "ran {name} {pid} {} {}",
                queue_wait.is_some(),
                meta.unwrap_or_default()
            ),
        );
        let code = record(&file, &name);
        if code != 0 || !offered {
            leave(worker, lease, code);
        }
        JobStatus::Finished(sequence)
            .write_to(&mut std::io::stdout())
            .expect("status");
        let Ok(job) = jobs.recv() else {
            leave(worker, lease, 0);
        };
        file = job
            .arguments
            .iter()
            .map(PathBuf::from)
            .find(|path| path.is_file())
            .expect("recording in job");
        let name = file.to_string_lossy().into_owned();
        if name.contains("unstarted-exit") {
            leave(worker, lease, 0);
        }
        if name.contains("unstarted-silent") {
            wait_until(Duration::from_secs(60), || !journal.exists());
            std::process::exit(3);
        }
        sequence = job.sequence;
        JobStatus::Started(sequence)
            .write_to(&mut std::io::stdout())
            .expect("status");
        meta = job.segment_meta;
        queue_wait = job.queue_wait_ms;
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool) {
    let deadline = Instant::now() + limit;
    while !done() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn record(file: &Path, name: &str) -> i32 {
    if name.contains("held") {
        let release = PathBuf::from(format!("{}.release", file.display()));
        wait_until(Duration::from_secs(30), || release.is_file());
    }
    if name.contains("fail") {
        return 7;
    }
    if name.contains("blocked") {
        return 69;
    }
    if name.contains("crash") {
        std::process::abort();
    }
    if !name.contains("no-output") {
        // Output that doesn't end its line must not hide the status that follows.
        print!("done");
        std::fs::write(
            file.with_extension("jsonl"),
            "{}\n{\"start\":0,\"text\":\"fixture\"}\n",
        )
        .expect("output");
    }
    0
}
