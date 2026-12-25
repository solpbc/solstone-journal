// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A real supervisor unloads an idle engine, and the direct generate command
//! finishes the wake it asks for.

#![cfg(target_os = "linux")]

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use serde_json::{Value, json};

use super::supervisor_guard::SupervisorGuard;
use super::supervisor_providers::{TempJournal, start_with};

const PATIENCE: Duration = Duration::from_secs(30);
/// Far less than any wait these tests set up, far more than one attempt needs.
const AT_ONCE: Duration = Duration::from_secs(5);
/// An engine start no test outlasts.
const NEVER_MS: u64 = 600_000;
/// How long these supervisors leave an engine idle before they unload it.
const IDLE_WAIT: Duration = Duration::from_secs(2);
/// Clearly longer than a supervisor takes to stop an engine and record it, so
/// the time to an unload shows whether the wait began again.
const LONG_IDLE_WAIT: Duration = Duration::from_secs(6);

struct Check {
    exit_code: Value,
    ended_ms: i64,
    /// How many separate requests it made for thinking.
    thought: usize,
}

struct Rig {
    // Declared first, so the supervisor is gone before its journal is.
    supervisor: SupervisorGuard,
    journal: TempJournal,
    idle_wait: Duration,
}

impl Rig {
    /// A supervisor whose engine has started once and been unloaded for idling.
    fn idle() -> Self {
        Self::idle_after(IDLE_WAIT)
    }

    fn idle_after(idle_wait: Duration) -> Self {
        let fixture = env!("CARGO_BIN_EXE_solstone-core-system-test-child");
        let journal = TempJournal::with_model(fixture, |root| {
            let engine = root.join(".fixture-engine");
            fs::create_dir_all(&engine).expect("engine directory");
            format!("test-generate\n{}", engine.display()).into_bytes()
        });
        // A fixture supervisor runs its tasks' commands as they are written. This
        // launcher serves the scheduled check alone. It names the journal, as an
        // installed service's environment does, and skips the look for the web
        // service, which is a stand-in here.
        let bin = journal.0.join(".fixture-bin");
        fs::create_dir_all(&bin).expect("launcher directory");
        let launcher = bin.join("solstone");
        let core = env!("CARGO_BIN_EXE_solstone-core");
        let script = format!(
            r#"#!/bin/sh
[ "$*" = "journal think --cadence" ] || exit 127
export SOLSTONE_JOURNAL='{}' SOL_SKIP_SUPERVISOR_CHECK=1
exec '{core}' think --cadence 2>>"$0.log"
"#,
            journal.0.display()
        );
        fs::write(&launcher, script).expect("launcher");
        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755))
            .expect("launcher is executable");
        let path = std::env::var("PATH").unwrap_or_default();
        let supervisor = start_with(
            &journal,
            fixture,
            &[
                (
                    "SOLSTONE_SUPERVISOR_LOCAL_IDLE_SECONDS",
                    &idle_wait.as_secs().to_string(),
                ),
                ("PATH", &format!("{}:{path}", bin.display())),
            ],
        );
        let mut rig = Self {
            supervisor,
            journal,
            idle_wait,
        };
        rig.wait_until_idle();
        rig
    }

    fn engine(&self, name: &str) -> PathBuf {
        self.journal.0.join(".fixture-engine").join(name)
    }

    fn delay_starts(&self, delay_ms: u64) {
        fs::write(self.engine("delay_ms"), delay_ms.to_string()).expect("start delay");
    }

    fn log(&self) -> Vec<String> {
        fs::read_to_string(self.engine("log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn starts(&self) -> usize {
        self.log().iter().filter(|line| *line == "start").count()
    }

    /// Requests for an answer to `prompt`, whatever their status.
    fn answers(&self, prompt: &str) -> usize {
        self.log()
            .iter()
            .filter(|line| line.starts_with("/v1/chat/completions ") && line.contains(prompt))
            .count()
    }

    fn record(&self) -> (String, String) {
        let record = fs::read(self.journal.0.join("health/providers/runtime/local.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .unwrap_or_default();
        let field = |name: &str| record[name].as_str().unwrap_or_default().to_owned();
        (field("phase"), field("reason_code"))
    }

    fn wait_for(&mut self, what: &str, reached: impl Fn(&(String, String)) -> bool) {
        let started = Instant::now();
        loop {
            let record = self.record();
            if reached(&record) {
                return;
            }
            if let Some(status) = self.supervisor.try_wait().expect("supervisor status") {
                panic!("supervisor exited before {what}: {status}");
            }
            assert!(
                started.elapsed() < PATIENCE,
                "waited too long for {what}: {record:?}"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn wait_until_idle(&mut self) {
        self.wait_for("the idle unload", |(phase, reason)| {
            phase == "not-desired" && reason == "idle-unloaded"
        });
    }

    /// Runs the check the schedule submits, and answers each request it makes
    /// for thinking.
    fn check(&self, reference: &str) -> Check {
        let mut bus = UnixStream::connect(self.journal.0.join("health/callosum.sock"))
            .expect("connect to the supervisor");
        bus.set_read_timeout(Some(PATIENCE)).expect("read timeout");
        let events = BufReader::new(bus.try_clone().expect("second handle"));
        let request = json!({
            "tract": "supervisor",
            "event": "request",
            "cmd": ["solstone", "journal", "think", "--cadence"],
            "ref": reference
        });
        writeln!(bus, "{request}").expect("submit the check");
        let started = Instant::now();
        let mut thought = Vec::new();
        for line in events.lines() {
            assert!(started.elapsed() < PATIENCE, "the check did not end");
            let event: Value = serde_json::from_str(&line.expect("bus line")).expect("bus event");
            if event["tract"] == "cortex" && event["event"] == "request" {
                // An unclaimed request is sent again.
                if !thought.contains(&event["use_id"]) {
                    self.think(&event);
                    thought.push(event["use_id"].clone());
                }
            } else if event["tract"] == "supervisor"
                && event["event"] == "stopped"
                && event["ref"] == reference
            {
                return Check {
                    exit_code: event["exit_code"].clone(),
                    ended_ms: event["ts"].as_i64().expect("event time"),
                    thought: thought.len(),
                };
            }
        }
        panic!("the bus closed before the check ended");
    }

    /// Does what thinking does with a request: claims it, asks the engine once,
    /// takes longer than the idle wait, and finishes.
    fn think(&self, request: &Value) {
        assert_eq!(self.record().0, "ready", "asked before the engine was up");
        let field = |name: &str| request[name].as_str().expect("request field").to_owned();
        let uses = self.journal.0.join("talents").join(field("name"));
        fs::create_dir_all(&uses).expect("use directory");
        let mut log =
            fs::File::create(uses.join(format!("{}.jsonl", field("use_id")))).expect("use log");
        writeln!(log, "{request}").expect("claim");
        let result = answer(self.generate("scheduled prompt", 20.0));
        assert_eq!(result["outcome"], "success", "{result}");
        thread::sleep(self.idle_wait + Duration::from_secs(1));
        assert_eq!(self.record().0, "ready", "unloaded under a running check");
        writeln!(log, "{}", json!({"event": "finish"})).expect("finish");
    }

    /// When the record was last written, in Unix milliseconds.
    fn recorded_ms(&self) -> i64 {
        let record = fs::read(self.journal.0.join("health/providers/runtime/local.json"))
            .expect("runtime record");
        let record: Value = serde_json::from_slice(&record).expect("runtime record");
        let updated: Timestamp = record["updated_at"]
            .as_str()
            .and_then(|at| at.parse().ok())
            .expect("record time");
        updated.as_millisecond()
    }

    /// What every check has said on its standard error.
    fn said(&self) -> String {
        fs::read_to_string(self.journal.0.join(".fixture-bin/solstone.log")).unwrap_or_default()
    }

    fn expect_asleep(&self, starts: usize) {
        assert_eq!(self.starts(), starts, "{:?}", self.log());
        assert_eq!(
            self.record(),
            ("not-desired".to_owned(), "idle-unloaded".to_owned())
        );
    }

    fn day_health(&self) -> PathBuf {
        let day = solstone_core_journal_config::owner_day(&self.journal.0, Timestamp::now());
        self.journal.0.join("chronicle").join(day).join("health")
    }

    /// Records a segment that has just finished, as thinking does.
    fn finish_segment(&self) {
        let now = Timestamp::now();
        let health = self.day_health();
        fs::create_dir_all(&health).expect("day's health directory");
        let row = json!({
            "event": "talent.complete",
            "ts": now.as_millisecond(),
            "mode": "segment",
            "stream": "_default",
            "segment": "093000_600",
            "name": "sense"
        });
        fs::write(health.join("events.jsonl"), format!("{row}\n")).expect("completion row");
    }

    fn command(&self, verb: &str, input: &Value) -> Child {
        let mut child = Command::new(env!("CARGO_BIN_EXE_solstone-core"))
            .args(["local", verb])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start local command");
        child
            .stdin
            .take()
            .expect("command stdin")
            .write_all(input.to_string().as_bytes())
            .expect("write command input");
        child
    }

    fn generate(&self, prompt: &str, timeout_s: f64) -> Child {
        self.command(
            "generate",
            &json!({
                "schema": "solstone-local-generate-input-v1",
                "journal_path": self.journal.0,
                "bind_address": "127.0.0.1",
                "default_model_id": "default",
                "platform": "linux",
                "contents": prompt,
                "system_instruction": null,
                "temperature": 0.2,
                "max_output_tokens": 256,
                "json_output": false,
                "json_schema": null,
                "timeout_s": timeout_s,
                "exclusive_admission": false,
                "attempt_index": 0
            }),
        )
    }
}

fn answer(child: Child) -> Value {
    let output = child.wait_with_output().expect("wait for local command");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    serde_json::from_slice(&output.stdout).expect("one JSON record")
}

#[test]
fn a_direct_generate_finishes_each_idle_wake_and_a_connect_probe_does_not_wait() {
    let mut rig = Rig::idle();
    rig.delay_starts(1_500);
    for prompt in ["first idle prompt", "second idle prompt"] {
        let starts = rig.starts();
        let started = Instant::now();
        let result = answer(rig.generate(prompt, 60.0));
        assert_eq!(result["outcome"], "success", "{result}");
        assert_eq!(result["text"], "hello");
        assert!(started.elapsed() >= Duration::from_millis(1_500));
        assert_eq!(rig.starts(), starts + 1, "{:?}", rig.log());
        assert_eq!(rig.answers(prompt), 1, "{:?}", rig.log());
        rig.wait_until_idle();
    }

    rig.delay_starts(NEVER_MS);
    let started = Instant::now();
    let result = answer(rig.command(
        "connect",
        &json!({
            "schema": "solstone-local-connect-input-v1",
            "journal_path": rig.journal.0,
            "bind_address": "127.0.0.1",
            "default_model_id": "default",
            "platform": "linux"
        }),
    ));
    assert_eq!(result["outcome"], "not-ready", "{result}");
    assert!(started.elapsed() < AT_ONCE);
}

#[test]
fn a_scheduled_check_with_nothing_to_do_leaves_an_idle_engine_asleep() {
    let rig = Rig::idle();
    let starts = rig.starts();
    let watermark = rig.journal.0.join("health/cadence.json");
    fs::write(&watermark, "not a watermark").expect("damaged watermark");
    for reference in ["damaged watermark", "nothing new"] {
        let check = rig.check(reference);
        let outcome = (check.exit_code, check.thought);
        assert_eq!(outcome, (json!(0), 0), "{}", rig.said());
        assert!(!watermark.exists(), "a damaged watermark is set aside");
        rig.expect_asleep(starts);
    }

    // Unlike a damaged watermark, a log that does not read fails the check.
    rig.finish_segment();
    let log = rig.day_health().join("events.jsonl");
    fs::set_permissions(&log, fs::Permissions::from_mode(0o000)).expect("close the log");
    if fs::read(&log).is_err() {
        let check = rig.check("unreadable log");
        assert_ne!(check.exit_code, 0);
        assert_eq!(check.thought, 0);
        rig.expect_asleep(starts);
    }
}

#[test]
fn a_scheduled_check_with_work_wakes_an_idle_engine_and_uses_it_once() {
    let mut rig = Rig::idle_after(LONG_IDLE_WAIT);
    let starts = rig.starts();
    rig.delay_starts(1_000);
    rig.finish_segment();
    let check = rig.check("work");
    let outcome = (check.exit_code, check.thought);
    assert_eq!(outcome, (json!(0), 1), "{}", rig.said());
    assert_eq!(rig.starts(), starts + 1, "{:?}", rig.log());
    assert_eq!(rig.answers("scheduled prompt"), 1, "{:?}", rig.log());
    let watermark = fs::read(rig.journal.0.join("health/cadence.json")).expect("watermark");
    let watermark: Value = serde_json::from_slice(&watermark).expect("watermark");
    assert!(watermark["pulse"].is_i64(), "{watermark}");

    // The engine was used, so the whole wait follows the check.
    rig.wait_until_idle();
    let waited = rig.recorded_ms() - check.ended_ms;
    assert!(
        waited >= i64::try_from(rig.idle_wait.as_millis()).expect("idle wait"),
        "unloaded {waited} ms after the check"
    );
    assert_eq!(rig.starts(), starts + 1, "{:?}", rig.log());
}

#[test]
fn a_direct_generate_stops_waiting_when_another_model_is_chosen() {
    let mut rig = Rig::idle();
    rig.delay_starts(NEVER_MS);
    let starts = rig.starts();
    let mut waiting = rig.generate("abandoned prompt", 120.0);
    rig.wait_for("the wake", |(phase, _)| phase == "starting");
    // Long enough for a command that made one attempt to be gone.
    thread::sleep(Duration::from_secs(1));
    assert!(
        waiting.try_wait().expect("command status").is_none(),
        "the command is still waiting when the choice changes"
    );
    fs::write(
        rig.journal.0.join("config/journal.json"),
        br#"{"setup":{"completed_at":1},"providers":{"active":{"provider":"google"}},"transcribe":{"backend":"parakeet-cpp","parakeet-cpp":{"device":"cpu"}}}"#,
    )
    .expect("choose another model");
    let chosen = Instant::now();
    let result = answer(waiting);
    assert_eq!(result["reason_code"], "model_not_ready", "{result}");
    assert!(chosen.elapsed() < AT_ONCE);
    assert!(rig.starts() <= starts + 1, "{:?}", rig.log());
    assert_eq!(rig.answers("abandoned prompt"), 0, "{:?}", rig.log());
}

#[test]
fn a_direct_generate_gives_up_at_its_deadline_and_never_joins_a_wake_under_way() {
    let mut rig = Rig::idle();
    rig.delay_starts(NEVER_MS);
    let started = Instant::now();
    let result = answer(rig.generate("late prompt", 3.0));
    assert_eq!(result["reason_code"], "model_not_ready", "{result}");
    assert!(started.elapsed() >= Duration::from_secs(3));
    assert!(started.elapsed() < Duration::from_secs(3) + AT_ONCE);

    rig.wait_for("the wake", |(phase, _)| phase == "starting");
    let started = Instant::now();
    let result = answer(rig.generate("later prompt", 60.0));
    assert_eq!(result["reason_code"], "model_not_ready", "{result}");
    assert!(started.elapsed() < AT_ONCE);
    assert_eq!(rig.answers("late"), 0, "{:?}", rig.log());
}

#[test]
fn a_direct_generate_is_refused_at_once_when_the_supervisor_has_stopped() {
    let mut rig = Rig::idle();
    rig.supervisor
        .shutdown_and_wait(PATIENCE)
        .expect("supervisor stops");
    assert_eq!(
        rig.record(),
        ("not-desired".to_owned(), "idle-unloaded".to_owned()),
        "the record alone still reads as idle"
    );
    let started = Instant::now();
    let result = answer(rig.generate("nobody home", 60.0));
    assert_eq!(result["reason_code"], "model_not_ready", "{result}");
    assert!(started.elapsed() < AT_ONCE);
}
