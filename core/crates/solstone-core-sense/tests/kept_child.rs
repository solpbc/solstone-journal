// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The transcribe child live Sense keeps between recordings, through the real dispatcher.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use solstone_core_callosum::CallosumEnvelope;
use solstone_core_sense::SenseDispatcher;
use solstone_core_sense::batch::{BatchRequest, process_day_with_fixture_program};
use solstone_core_sense::dispatch::Outbound;
use solstone_core_sense::memory::{Admission, MemoryProbe};

const DAY: &str = "20260812";
const LIMIT: Duration = Duration::from_secs(30);

fn stand_in() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_solstone-core-sense-test-handler"))
}

fn journal(mut settings: Value) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("journal");
    std::fs::create_dir_all(root.path().join("config")).expect("config");
    settings["providers"] = json!({"active": {"provider": "openai"}});
    std::fs::write(
        root.path().join("config/journal.json"),
        settings.to_string(),
    )
    .expect("settings");
    std::fs::write(root.path().join("events.log"), "").expect("events");
    root
}

fn events(journal: &Path) -> Vec<String> {
    std::fs::read_to_string(journal.join("events.log"))
        .expect("events")
        .lines()
        .map(str::to_owned)
        .collect()
}

fn count(journal: &Path, prefix: &str) -> usize {
    events(journal)
        .iter()
        .filter(|line| line.starts_with(prefix))
        .count()
}

fn index(events: &[String], prefix: &str) -> usize {
    events
        .iter()
        .position(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("no {prefix:?} in {events:#?}"))
}

fn eventually(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + LIMIT;
    while !done() {
        assert!(Instant::now() < deadline, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// How many children or workers still run. Each holds its lock file for its whole life.
fn alive(journal: &Path, role: &str) -> usize {
    std::fs::read_dir(journal)
        .expect("journal")
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with(role) && name.ends_with(".lock")
        })
        .filter(|entry| {
            File::options()
                .write(true)
                .open(entry.path())
                .is_ok_and(|file| file.try_lock().is_err())
        })
        .count()
}

/// The child process that ran this file.
fn child_of(journal: &Path, file: &str) -> String {
    let events = events(journal);
    let line = &events[index(&events, &format!("ran {file} "))];
    line.split(' ').nth(2).expect("pid").to_owned()
}

struct Live {
    root: tempfile::TempDir,
    dispatcher: SenseDispatcher,
    outbound: mpsc::Receiver<Outbound>,
    seen: Vec<Outbound>,
    minute: u32,
}

impl Live {
    fn new(settings: Value) -> Self {
        let root = journal(settings);
        let (send, outbound) = mpsc::channel();
        let dispatcher = SenseDispatcher::new_with_fixture_program(
            root.path().to_path_buf(),
            false,
            false,
            send,
            stand_in(),
        );
        Self {
            root,
            dispatcher,
            outbound,
            seen: Vec::new(),
            minute: 0,
        }
    }

    fn journal(&self) -> &Path {
        self.root.path()
    }

    /// Deliver one new segment and return its name.
    fn send(&mut self, day: &str, stream: &str, files: &[&str], extra: Value) -> String {
        self.minute += 1;
        let segment = format!("12{:02}00_2", self.minute);
        let dir = self
            .journal()
            .join("chronicle")
            .join(day)
            .join(stream)
            .join(&segment);
        std::fs::create_dir_all(&dir).expect("segment");
        for file in files {
            std::fs::write(dir.join(file), b"media").expect("media");
        }
        if stream == "import.email" {
            // An attachment is only read beside the email it came with.
            std::fs::write(dir.join("conversation_transcript.jsonl"), "{}\n").expect("email");
        }
        let mut fields = extra.as_object().cloned().unwrap_or_else(Map::new);
        fields.extend([
            ("day".into(), json!(day)),
            ("stream".into(), json!(stream)),
            ("segment".into(), json!(segment)),
            ("files".into(), json!(files)),
        ]);
        self.dispatcher.handle(&CallosumEnvelope {
            tract: "observe".into(),
            event: "observing".into(),
            ts: None,
            extra: fields,
        });
        segment
    }

    fn observed(&mut self, segment: &str) -> Map<String, Value> {
        let deadline = Instant::now() + LIMIT;
        loop {
            if let Some(found) = self
                .seen
                .iter()
                .find(|event| event.event == "observed" && event.fields["segment"] == segment)
            {
                return found.fields.clone();
            }
            let left = deadline.saturating_duration_since(Instant::now());
            let event = self.outbound.recv_timeout(left).unwrap_or_else(|_| {
                panic!("{segment} not observed: {:#?}", events(self.journal()))
            });
            self.seen.push(event);
        }
    }

    fn run(&mut self, file: &str) -> Map<String, Value> {
        let segment = self.send(DAY, "default", &[file], json!({}));
        self.observed(&segment)
    }

    fn detected(&self, file: &str) -> Vec<&Map<String, Value>> {
        self.seen
            .iter()
            .filter(|event| {
                event.event == "detected"
                    && event.fields["file"]
                        .as_str()
                        .is_some_and(|path| path.ends_with(file))
            })
            .map(|event| &event.fields)
            .collect()
    }

    fn release(&self, file: &str) {
        let mut found = None;
        eventually("held file", || {
            events(self.journal())
                .iter()
                .any(|line| line.contains(file))
        });
        for entry in walk(&self.journal().join("chronicle")) {
            if entry.ends_with(file) {
                found = Some(entry);
            }
        }
        let found = found.expect("held file");
        std::fs::write(format!("{}.release", found.display()), "").expect("release");
    }

    /// A worker thread keeps its child just after it reports the recording.
    fn settle(&self) {
        std::thread::sleep(Duration::from_millis(400));
    }
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).expect("dir").filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            found.extend(walk(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn recordings_seconds_apart_share_one_child() {
    for batch in [false, true] {
        let mut live = Live::new(json!({}));
        for (file, facet) in [("a.flac", "one"), ("b.flac", "two")] {
            let extra = json!({"batch": batch, "meta": {"facet": facet}});
            let segment = live.send(DAY, "default", &[file], extra);
            let observed = live.observed(&segment);
            assert!(!observed.contains_key("error"), "{observed:?}");
            // Many polls of an empty queue pass here and must not close the child.
            std::thread::sleep(Duration::from_secs(3));
        }
        assert_eq!(count(live.journal(), "child-start"), 1);
        assert_eq!(count(live.journal(), "worker-start"), 1);
        assert_eq!(live.detected("a.flac").len(), 1);
        assert_eq!(live.detected("b.flac").len(), 1);
        // Both runs write to the log the first one opened.
        assert_eq!(
            live.detected("a.flac")[0]["ref"],
            live.detected("b.flac")[0]["ref"]
        );
        let events = events(live.journal());
        let second = &events[index(&events, "ran b.flac")];
        assert!(second.contains(" true "), "queue wait missing: {second}");
        assert!(second.contains("\"facet\":\"two\""), "{second}");
        assert!(live.dispatcher.stop_and_wait());
    }
}

#[test]
fn a_recording_that_does_not_succeed_leaves_no_child() {
    for (bad, settings, error) in [
        ("fail.flac", json!({}), true),
        ("blocked.flac", json!({}), false),
        ("held.flac", json!({"transcribe": {"max_runtime": 1}}), true),
        ("crash.flac", json!({}), true),
        ("no-output.flac", json!({}), true),
    ] {
        let mut live = Live::new(settings);
        live.run("a.flac");
        live.settle();
        let observed = live.run(bad);
        assert_eq!(observed.contains_key("error"), error, "{bad}: {observed:?}");
        let last = live.run("c.flac");
        assert!(!last.contains_key("error"), "{bad}: {last:?}");
        let journal = live.journal();
        assert_eq!(child_of(journal, "a.flac"), child_of(journal, bad), "{bad}");
        assert_ne!(child_of(journal, "c.flac"), child_of(journal, bad), "{bad}");
        if bad == "no-output.flac" {
            // The only one still alive when it was let go. It left before the next started.
            let events = events(journal);
            let left = index(&events, "child-exit");
            assert!(index(&events, "worker-exit") < left);
            let restarted = events
                .iter()
                .rposition(|line| line.starts_with("child-start"))
                .expect("second child");
            assert!(left < restarted, "{events:#?}");
        }
        assert!(live.dispatcher.stop_and_wait());
    }
}

#[test]
fn a_waiting_child_that_does_not_take_the_recording_costs_nothing() {
    for file in ["unstarted-exit.flac", "unstarted-silent.flac"] {
        let mut live = Live::new(json!({}));
        live.run("a.flac");
        live.settle();
        let observed = live.run(file);
        assert!(!observed.contains_key("error"), "{file}: {observed:?}");
        assert_eq!(live.detected(file).len(), 1, "{file}");
        assert_eq!(count(live.journal(), "child-start"), 2, "{file}");
        assert_eq!(count(live.journal(), &format!("ran {file}")), 1, "{file}");
        live.dispatcher.status();
        let status = live
            .outbound
            .try_iter()
            .find(|event| event.event == "status")
            .expect("status");
        assert_eq!(status.fields["recent_error_count"], 0, "{file}");
        assert!(status.fields["last_error_reason"].is_null(), "{file}");
        assert!(live.dispatcher.stop_and_wait());
    }
}

#[test]
fn heavier_work_never_starts_beside_an_idle_worker() {
    let attachment = format!("att_{}.png", "a".repeat(64));
    for (stream, source, file) in [
        ("default", "capture", "held-screen.webm"),
        ("default", "capture", "held-still.png"),
        ("photos", "photos", "library_photo.jpg"),
        ("import.email", "email", attachment.as_str()),
    ] {
        let mut live = Live::new(json!({}));
        live.run("a.flac");
        live.settle();
        assert_eq!(alive(live.journal(), "worker"), 1);
        let heavy = live.send(DAY, stream, &[file], json!({"source": source}));
        eventually("heavy child", || {
            count(live.journal(), &format!("heavy-start {file}")) == 1
        });
        let seen = events(live.journal());
        let started = index(&seen, "heavy-start");
        assert!(index(&seen, "worker-exit") < started, "{file}: {seen:#?}");
        assert!(index(&seen, "child-exit") < started, "{file}: {seen:#?}");
        if file.contains("held") {
            // Started while the heavy one runs: does its recording and goes.
            live.run("during.flac");
            let seen = events(live.journal());
            let second = seen.iter().rfind(|line| line.starts_with("child-start"));
            assert!(second.is_some_and(|line| line.ends_with("offered=false")));
            live.release(file);
        }
        live.observed(&heavy);
        live.settle();
        assert_eq!(alive(live.journal(), "worker"), 0, "{file}");
        // Started after it ended: may wait again.
        live.run("after.flac");
        live.settle();
        assert_eq!(alive(live.journal(), "worker"), 1, "{file}");
        assert!(live.dispatcher.stop_and_wait());
    }
}

#[test]
fn heavier_work_closes_the_pipe_of_a_recording_in_progress() {
    let mut live = Live::new(json!({}));
    let audio = live.send(DAY, "default", &["held.flac"], json!({}));
    eventually("recording", || count(live.journal(), "ran held.flac") == 1);
    let screen = live.send(DAY, "default", &["screen.webm"], json!({}));
    live.observed(&screen);
    eventually("pipe", || count(live.journal(), "pipe-closed") == 1);
    assert_eq!(count(live.journal(), "child-exit"), 0);
    live.release("held.flac");
    let observed = live.observed(&audio);
    assert!(!observed.contains_key("error"), "{observed:?}");
    live.settle();
    assert_eq!(alive(live.journal(), "child"), 0);
    assert!(live.dispatcher.stop_and_wait());
}

struct Memory(AtomicU64);

impl MemoryProbe for Memory {
    fn available_bytes(&self) -> Option<u64> {
        Some(self.0.load(Ordering::SeqCst) * 1024 * 1024)
    }
    fn total_bytes(&self) -> Option<u64> {
        None
    }
    fn unified_memory(&self) -> bool {
        false
    }
}

#[test]
fn waiting_for_an_explicit_memory_floor_closes_the_child() {
    let mut live = Live::new(json!({"memory": {"floor_mib": 1000}}));
    let memory = Arc::new(Memory(AtomicU64::new(2000)));
    let (send, outbound) = mpsc::channel();
    live.dispatcher.stop_and_wait();
    live.outbound = outbound;
    live.dispatcher = SenseDispatcher::new_with_fixture_program_and_admission(
        live.journal().to_path_buf(),
        false,
        false,
        send,
        stand_in(),
        Admission::new(memory.clone()),
    );
    live.run("a.flac");
    live.settle();
    assert_eq!(alive(live.journal(), "worker"), 1);
    memory.0.store(500, Ordering::SeqCst);
    let held = live.send(DAY, "default", &["b.flac"], json!({}));
    eventually("release", || count(live.journal(), "child-exit") == 1);
    assert_eq!(alive(live.journal(), "worker"), 0);
    assert_eq!(count(live.journal(), "ran b.flac"), 0);
    memory.0.store(2000, Ordering::SeqCst);
    live.observed(&held);
    assert_eq!(count(live.journal(), "child-start"), 2);
    assert!(live.dispatcher.stop_and_wait());
}

#[test]
fn a_recording_the_child_can_not_take_starts_after_it_has_gone() {
    for (day, meta) in [
        ("20260813", json!({})),
        (DAY, json!({"note": "n".repeat(5000)})),
    ] {
        let mut live = Live::new(json!({}));
        live.run("a.flac");
        live.settle();
        let segment = live.send(day, "default", &["b.flac"], json!({"meta": meta}));
        let observed = live.observed(&segment);
        assert!(!observed.contains_key("error"), "{observed:?}");
        let events = events(live.journal());
        let restarted = events
            .iter()
            .rposition(|line| line.starts_with("child-start"))
            .expect("second child");
        assert_eq!(count(live.journal(), "child-start"), 2);
        assert!(index(&events, "worker-exit") < index(&events, "child-exit"));
        assert!(index(&events, "child-exit") < restarted, "{events:#?}");
        assert!(live.dispatcher.stop_and_wait());
    }
}

#[test]
fn two_transcribe_slots_keep_one_child() {
    let mut live = Live::new(json!({"transcribe": {"max_concurrent": 2}}));
    let one = live.send(DAY, "default", &["held-one.flac"], json!({}));
    let two = live.send(DAY, "default", &["held-two.flac"], json!({}));
    eventually("both", || count(live.journal(), "ran held-") == 2);
    live.release("held-one.flac");
    live.observed(&one);
    live.release("held-two.flac");
    live.observed(&two);
    // One is on its way out, slowly, and one waits. Neither can take this day's recording.
    eventually("one going", || count(live.journal(), "pipe-closed") == 1);
    let third = live.send("20260813", "default", &["c.flac"], json!({}));
    live.observed(&third);
    let events = events(live.journal());
    let started = index(
        &events,
        &format!("child-start {}", child_of(live.journal(), "c.flac")),
    );
    let left = |line: &&String| line.starts_with("child-exit");
    assert_eq!(
        events[..started].iter().filter(left).count(),
        2,
        "{events:#?}"
    );
    live.settle();
    assert_eq!(alive(live.journal(), "child"), 1);
    assert_eq!(alive(live.journal(), "worker"), 1);
    assert!(live.dispatcher.stop_and_wait());
}

#[test]
fn a_recording_and_heavier_work_that_start_together_leave_no_idle_worker() {
    // Both wake at once and both want the waiting child gone, so repeat for either order.
    for _ in 0..4 {
        let mut live = Live::new(json!({}));
        live.run("a.flac");
        live.settle();
        let files = ["b.flac", "held-screen.webm"];
        let both = live.send("20260813", "default", &files, json!({}));
        eventually("both", || {
            count(live.journal(), "ran b.flac") + count(live.journal(), "heavy-start") == 2
        });
        let events = events(live.journal());
        let left = index(&events, "child-exit");
        let second = index(
            &events,
            &format!("child-start {}", child_of(live.journal(), "b.flac")),
        );
        assert!(index(&events, "worker-exit") < left);
        assert!(left < second, "{events:#?}");
        assert!(left < index(&events, "heavy-start"), "{events:#?}");
        eventually("no idle worker", || alive(live.journal(), "worker") == 0);
        assert_eq!(count(live.journal(), "heavy-end"), 0);
        live.release("held-screen.webm");
        live.observed(&both);
        assert!(live.dispatcher.stop_and_wait());
    }
}

#[test]
fn stopping_sense_lets_the_waiting_child_close_its_worker() {
    let mut live = Live::new(json!({}));
    live.run("a.flac");
    live.settle();
    assert!(live.dispatcher.stop_and_wait());
    let events = events(live.journal());
    let left = index(&events, "child-exit");
    assert!(events[left].ends_with(" 0"), "{events:#?}");
    assert!(index(&events, "worker-exit") < left, "{events:#?}");
    assert_eq!(alive(live.journal(), "child"), 0);
    assert_eq!(alive(live.journal(), "worker"), 0);
}

#[test]
fn stopping_sense_cancels_a_reused_recording() {
    let mut live = Live::new(json!({}));
    live.run("a.flac");
    live.settle();
    let segment = live.send(DAY, "default", &["held.flac"], json!({}));
    eventually("recording", || count(live.journal(), "ran held.flac") == 1);
    let started = Instant::now();
    assert!(live.dispatcher.stop_and_wait());
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!(count(live.journal(), "child-start"), 1);
    eventually("nothing left", || {
        alive(live.journal(), "child") + alive(live.journal(), "worker") == 0
    });
    let dir = live
        .journal()
        .join("chronicle")
        .join(DAY)
        .join("default")
        .join(segment);
    assert!(!dir.join("held.jsonl").exists());
    let recorded = walk(&dir)
        .iter()
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .any(|text| text.contains("interrupted"));
    assert!(recorded, "the interruption is recorded on the segment");
}

#[test]
fn killing_sense_leaves_nothing_running() {
    let root = journal(json!({}));
    let dir = root.path().join("chronicle/20260812/default/120000_2");
    std::fs::create_dir_all(&dir).expect("segment");
    std::fs::write(dir.join("warm.flac"), b"media").expect("media");
    let mut sense = Command::new(stand_in())
        .arg("--sense")
        .arg(root.path())
        .spawn()
        .expect("sense");
    eventually("recording", || dir.join("warm.jsonl").is_file());
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(alive(root.path(), "worker"), 1);
    sense.kill().expect("kill");
    sense.wait().expect("reap");
    eventually("nothing left", || {
        alive(root.path(), "child") + alive(root.path(), "worker") == 0
    });
}

#[test]
fn a_standalone_batch_offers_no_pipe() {
    let root = journal(json!({}));
    let dir = root.path().join("chronicle/20260812/default/120000_2");
    std::fs::create_dir_all(&dir).expect("segment");
    std::fs::write(dir.join("a.flac"), b"media").expect("media");
    std::fs::write(dir.join("b.flac"), b"media").expect("media");
    let request = BatchRequest {
        day: DAY.into(),
        jobs: 1,
        reprocess: None,
        segment: None,
        stream: None,
        dry_run: false,
        verbose: false,
        debug: false,
    };
    process_day_with_fixture_program(root.path(), &request, None, stand_in()).expect("batch");
    let events = events(root.path());
    let started: Vec<_> = events
        .iter()
        .filter(|line| line.starts_with("child-start"))
        .collect();
    assert_eq!(started.len(), 2);
    assert!(started.iter().all(|line| line.ends_with("offered=false")));
}
