// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A real supervisor unloads an idle engine, and the direct generate command
//! finishes the wake it asks for.

#![cfg(target_os = "linux")]

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::supervisor_guard::SupervisorGuard;
use super::supervisor_providers::{TempJournal, start_with};

const PATIENCE: Duration = Duration::from_secs(30);
/// Far less than any wait these tests set up, far more than one attempt needs.
const AT_ONCE: Duration = Duration::from_secs(5);
/// An engine start no test outlasts.
const NEVER_MS: u64 = 600_000;

struct Rig {
    // Declared first, so the supervisor is gone before its journal is.
    supervisor: SupervisorGuard,
    journal: TempJournal,
}

impl Rig {
    /// A supervisor whose engine has started once and been unloaded for idling.
    fn idle() -> Self {
        let fixture = env!("CARGO_BIN_EXE_solstone-core-system-test-child");
        let journal = TempJournal::with_model(fixture, |root| {
            let engine = root.join(".fixture-engine");
            fs::create_dir_all(&engine).expect("engine directory");
            format!("test-generate\n{}", engine.display()).into_bytes()
        });
        let supervisor = start_with(
            &journal,
            fixture,
            &[("SOLSTONE_SUPERVISOR_LOCAL_IDLE_SECONDS", "2")],
        );
        let mut rig = Self {
            supervisor,
            journal,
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
