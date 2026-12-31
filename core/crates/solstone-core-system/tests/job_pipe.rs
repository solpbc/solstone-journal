// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A managed child whose sink asked for the write end of its stdin.

#![cfg(any(target_os = "linux", target_os = "macos", windows))]

use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use solstone_core_system::process::{
    JOB_PIPE_ENV, ManagedProcess, OutputStream, ProcessEvent, ProcessEventSink, RecordingJob,
    SpawnOptions,
};

#[path = "fixture_binary.rs"]
mod fixture_binary;

#[derive(Default)]
struct Link {
    asks: bool,
    input: Mutex<Option<Box<dyn Write + Send>>>,
    lines: Mutex<Vec<String>>,
}

impl ProcessEventSink for Link {
    fn emit(&self, event: ProcessEvent) {
        if let ProcessEvent::Line {
            stream: OutputStream::Stdout,
            line,
            ..
        } = event
        {
            let line = line.trim_end_matches('\r').to_owned();
            self.lines.lock().expect("lines").push(line);
        }
    }

    fn takes_input(&self) -> bool {
        self.asks
    }

    fn input(&self, input: Box<dyn Write + Send>) {
        *self.input.lock().expect("input") = Some(input);
    }
}

impl Link {
    fn wait_for(&self, line: &str) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !self.lines.lock().expect("lines").iter().any(|l| l == line) {
            assert!(
                Instant::now() < deadline,
                "no {line:?} in {:?}",
                self.lines.lock().expect("lines")
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn send(&self, sequence: u64) {
        let job = RecordingJob {
            sequence,
            arguments: Vec::new(),
            segment_meta: None,
            queue_wait_ms: None,
        };
        let mut input = self.input.lock().expect("input");
        let pipe = input.as_mut().expect("the pipe was handed over");
        pipe.write_all(&job.encode().expect("short job"))
            .expect("send");
    }
}

fn spawn(journal: &std::path::Path, mode: &str, link: Option<Arc<Link>>) -> ManagedProcess {
    let mut environment = std::collections::BTreeMap::new();
    if link.as_ref().is_some_and(|link| link.asks) {
        environment.insert(JOB_PIPE_ENV.into(), "1".into());
    }
    ManagedProcess::spawn(
        vec![fixture_binary::string(), mode.to_owned()],
        SpawnOptions {
            journal_root: journal.to_path_buf(),
            reference: mode.to_owned(),
            day: Some("20260807".to_owned()),
            sink: link.map(|link| -> Arc<dyn ProcessEventSink> { link }),
            environment,
        },
    )
    .expect("spawn fixture")
}

fn exit_code(process: &mut ManagedProcess) -> i32 {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(code) = process.poll().expect("poll") {
            process.cleanup();
            return code;
        }
        assert!(Instant::now() < deadline, "the child did not exit");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn jobs_reach_the_child_alone_and_closing_the_pipe_ends_it() {
    let journal = tempfile::tempdir().expect("journal");
    let link = Arc::new(Link {
        asks: true,
        ..Link::default()
    });
    let mut child = spawn(journal.path(), "job-pipe", Some(link.clone()));
    // Its own child inherits stdin, and finds nothing there.
    link.wait_for("inherited stdin held 0 bytes");
    // A process started later must not keep the write end open.
    let mut later = spawn(journal.path(), "job-pipe-bystander", None);
    for sequence in [1, 2] {
        link.send(sequence);
        link.wait_for(&format!("job {sequence}"));
    }
    assert_eq!(child.poll().expect("poll"), None);
    drop(link.input.lock().expect("input").take());
    assert_eq!(exit_code(&mut child), 0);
    link.wait_for("pipe closed");
    assert_eq!(later.poll().expect("poll"), None, "the bystander is alive");
    later
        .terminate(Duration::from_secs(2))
        .expect("stop the bystander");
    later.cleanup();
}

#[test]
fn a_launch_that_does_not_ask_has_an_empty_stdin() {
    let journal = tempfile::tempdir().expect("journal");
    let link = Arc::new(Link::default());
    let mut child = spawn(journal.path(), "job-pipe-stdin", Some(link.clone()));
    assert_eq!(exit_code(&mut child), 0);
    link.wait_for("inherited stdin held 0 bytes");
    assert!(link.input.lock().expect("input").is_none());
}
