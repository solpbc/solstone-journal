// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]
#![allow(
    clippy::disallowed_methods,
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "the real-binary bed owns its temporary journal"
)]

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use jiff::Timestamp;

fn mark_at(label: &str) -> Timestamp {
    let raw = match label {
        "first" => "2026-08-06T12:00:00Z",
        "second" => "2026-08-06T12:00:01Z",
        "third" => "2026-08-06T12:00:02Z",
        other => other,
    };
    solstone_core_time::parse_rfc3339(raw).unwrap().timestamp()
}

use serde_json::{Value, json};
use solstone_core_retention::Target;
use solstone_core_retention::marks::{
    Failure, MarkId, Proposal, RemovalClass, load, reconcile, record_failure,
};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct Bed {
    root: PathBuf,
}

impl Bed {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "retention-cli-{name}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn proven_segment(&self, day: &str, stream: &str, dir: &str, stamp: &str) -> PathBuf {
        let segment = self.root.join("chronicle").join(day).join(stream).join(dir);
        fs::create_dir_all(&segment).unwrap();
        let raw = b"the owner's recording";
        fs::write(segment.join("audio.flac"), raw).unwrap();
        let header = json!({
            "segment": dir,
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "analyzed",
                "reason_code": "ok",
                "handler": "transcribe",
                "attempted_at": stamp,
                "input_size": raw.len(),
            }
        });
        fs::write(
            segment.join("audio.jsonl"),
            format!("{header}\n{{\"start\":0.0,\"text\":\"hello\"}}\n"),
        )
        .unwrap();
        segment
    }

    fn add_proven_raw(&self, segment: &Path, dir: &str, name: &str, stamp: &str) {
        let raw = b"another owner's recording";
        fs::write(segment.join(name), raw).unwrap();
        let stem = name.rsplit_once('.').unwrap().0;
        let header = json!({
            "segment": dir,
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "analyzed",
                "reason_code": "ok",
                "handler": "transcribe",
                "attempted_at": stamp,
                "input_size": raw.len(),
            }
        });
        fs::write(
            segment.join(format!("{stem}.jsonl")),
            format!("{header}\n{{\"start\":0.0,\"text\":\"hello\"}}\n"),
        )
        .unwrap();
    }

    fn run(&self, verb: &str, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_solstone-retention"));
        command.arg(verb);
        command.args(args);
        command.output().unwrap()
    }

    fn journal(&self) -> &Path {
        &self.root
    }
}

impl Drop for Bed {
    fn drop(&mut self) {
        match fs::remove_dir_all(&self.root) {
            Ok(()) | Err(_) => {}
        }
    }
}

fn receipt(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap()
}

fn armed_policy() -> String {
    json!({
        "default_rule": {"anchor": "captured", "period": 1, "priority": 0},
        "enabled": true,
    })
    .to_string()
}

fn target() -> Target {
    Target {
        day: "20260701".to_owned(),
        stream: "field.audio".to_owned(),
        dir: "070000_17".to_owned(),
    }
}

fn proposal(names: Vec<String>) -> Proposal {
    Proposal {
        bytes: 1,
        reason: "test approval".to_owned(),
        names,
    }
}

fn keys(body: &Value) -> BTreeSet<&str> {
    body.as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

fn register_json(bed: &Bed) -> Value {
    serde_json::to_value(load(bed.journal()).unwrap()).unwrap()
}

struct HeldLock {
    child: Child,
    ready: PathBuf,
}

impl Drop for HeldLock {
    fn drop(&mut self) {
        match self.child.kill() {
            Ok(()) | Err(_) => {}
        }
        match self.child.wait() {
            Ok(_) | Err(_) => {}
        }
        match fs::remove_file(&self.ready) {
            Ok(()) | Err(_) => {}
        }
    }
}

#[cfg(target_os = "macos")]
fn start_lock_holder(sidecar: &Path, ready: &Path) -> Child {
    Command::new("/usr/bin/perl")
        .args([
            "-e",
            "use Fcntl qw(LOCK_EX); open my $lock, '>>', $ARGV[0] or die $!; \
             flock($lock, LOCK_EX) or die $!; open my $ready, '>', $ARGV[1] or die $!; \
             close $ready or die $!; sleep 60;",
        ])
        .arg(sidecar)
        .arg(ready)
        .spawn()
        .unwrap()
}

#[cfg(not(target_os = "macos"))]
fn start_lock_holder(sidecar: &Path, ready: &Path) -> Child {
    Command::new("flock")
        .args(["--exclusive", "--no-fork"])
        .arg(sidecar)
        .args(["sh", "-c", "touch \"$1\"; exec sleep 60", "sh"])
        .arg(ready)
        .spawn()
        .unwrap()
}

fn hold_lock(path: &Path) -> HeldLock {
    let file_name = path.file_name().unwrap().to_string_lossy();
    let sidecar = path.with_file_name(format!("{file_name}.lock"));
    let ready = sidecar.with_extension("held");
    let mut child = start_lock_holder(&sidecar, &ready);
    for _attempt in 0..100 {
        if ready.exists() {
            return HeldLock { child, ready };
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    match child.kill() {
        Ok(()) | Err(_) => {}
    }
    match child.wait() {
        Ok(_) | Err(_) => {}
    }
    panic!("the test lock was not acquired");
}

fn make_day_unreadable(day: &Path) {
    fs::set_permissions(day, fs::Permissions::from_mode(0o000)).unwrap();
}

fn restore_day_permissions(day: &Path) {
    fs::set_permissions(day, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn marks_is_read_only_and_reports_an_empty_register() {
    let bed = Bed::new("marks-empty");
    let output = bed.run("marks", &["--journal", bed.journal().to_str().unwrap()]);
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(body["verb"], "marks");
    assert_eq!(body["marks"]["marks"], json!({}));
    assert!(!bed.journal().join("health").exists());
}

#[test]
fn mark_refuses_an_unavailable_chronicle_without_reconciling_the_register() {
    let bed = Bed::new("chronicle-file");
    fs::write(bed.journal().join("chronicle"), b"not a directory").unwrap();
    let output = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(body["verb"], "mark");
    assert!(body["error"].as_str().unwrap().contains("chronicle"));
    assert!(!bed.journal().join("health").exists());
}

#[test]
fn mark_is_non_destructive_and_keeps_marked_at_for_the_same_proposal() {
    let bed = Bed::new("mark-idempotent");
    let segment = bed.proven_segment(
        "20260706",
        "field.audio",
        "070000_17",
        "2026-07-06T00:00:00Z",
    );
    let policy = json!({
        "default_rule": {"anchor": "captured", "period": 7, "priority": 0},
        "enabled": true,
    })
    .to_string();
    let first = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let first_body = receipt(&first);
    let marks = first_body["marks"]["marks"].as_object().unwrap();
    let mark = marks.values().next().unwrap();
    let marked_at = mark["marked_at"].clone();
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(
        mark["proposal"]["reason"],
        "policy eligibility: Eligible { anchor: Captured, age_days: 30, period: Days(7) }"
    );
    assert_eq!(
        fs::read(segment.join("audio.flac")).unwrap(),
        b"the owner's recording"
    );

    let second = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-07",
            "--now",
            "2026-08-07T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let second_body = receipt(&second);
    let second_mark = second_body["marks"]["marks"]
        .as_object()
        .unwrap()
        .values()
        .next()
        .unwrap();
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(second_mark["marked_at"], marked_at);
    assert_eq!(
        fs::read(segment.join("audio.flac")).unwrap(),
        b"the owner's recording"
    );
}

#[test]
fn mark_receipt_discloses_each_skipped_segment_reason() {
    let bed = Bed::new("mark-skipped-segments");
    let no_media = bed
        .journal()
        .join("chronicle/20260701/field.audio/010000_17");
    fs::create_dir_all(&no_media).unwrap();
    bed.proven_segment(
        "20260806",
        "field.audio",
        "020000_17",
        "2026-08-06T00:00:00Z",
    );
    let held = bed
        .journal()
        .join("chronicle/20260701/field.audio/030000_17");
    fs::create_dir_all(&held).unwrap();
    fs::write(held.join("audio.flac"), b"not yet proven").unwrap();
    let policy = armed_policy();

    let output = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let body = receipt(&output);
    let skipped = body["plan"]["skipped_segments"].as_array().unwrap();
    let by_dir = skipped
        .iter()
        .map(|entry| (entry["dir"].as_str().unwrap(), entry))
        .collect::<std::collections::BTreeMap<_, _>>();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(body["plan"]["skipped"], 3);
    assert_eq!(by_dir["010000_17"]["reason"], "no_media");
    assert_eq!(by_dir["010000_17"]["day"], "20260701");
    assert_eq!(by_dir["010000_17"]["stream"], "field.audio");
    assert_eq!(by_dir["020000_17"]["reason"], "policy");
    assert!(by_dir["020000_17"]["eligibility"].is_object());
    assert_eq!(by_dir["020000_17"]["day"], "20260806");
    assert_eq!(by_dir["020000_17"]["stream"], "field.audio");
    assert_eq!(by_dir["030000_17"]["reason"], "held");
    assert!(
        !by_dir["030000_17"]["blockers"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(by_dir["030000_17"]["day"], "20260701");
    assert_eq!(by_dir["030000_17"]["stream"], "field.audio");
}

#[test]
fn mark_continues_past_an_unreadable_day() {
    let bed = Bed::new("mark-unreadable-day");
    bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let unreadable = bed.journal().join("chronicle/20260702");
    fs::create_dir_all(&unreadable).unwrap();
    make_day_unreadable(&unreadable);
    let policy = armed_policy();

    let output = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    restore_day_permissions(&unreadable);
    let body = receipt(&output);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(body["ok"], true);
    assert_eq!(body["plan"]["unreadable_days"], json!(["20260702"]));
    assert_eq!(body["marks"]["marks"].as_object().unwrap().len(), 1);
}

#[test]
fn mark_preserves_existing_marks_under_an_unreadable_day() {
    let bed = Bed::new("mark-preserves-unreadable-day");
    let day = "20260701";
    bed.proven_segment(day, "field.audio", "070000_17", "2026-07-01T00:00:00Z");
    let policy = armed_policy();
    let first = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let first_body = receipt(&first);
    let (mark_id, original_mark) = first_body["marks"]["marks"]
        .as_object()
        .unwrap()
        .iter()
        .next()
        .map(|(id, mark)| (id.clone(), mark.clone()))
        .unwrap();
    let unreadable = bed.journal().join(format!("chronicle/{day}"));
    make_day_unreadable(&unreadable);

    let second = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-07",
            "--now",
            "2026-08-07T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    restore_day_permissions(&unreadable);
    let second_body = receipt(&second);

    assert_eq!(second.status.code(), Some(0));
    assert_eq!(second_body["plan"]["unreadable_days"], json!([day]));
    assert_eq!(
        second_body["marks"]["marks"][mark_id.as_str()],
        original_mark
    );
}

#[test]
fn remove_marked_reproves_then_releases_the_named_policy_mark() {
    let bed = Bed::new("remove-marked");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let untouched = b"leave this file unchanged";
    fs::write(segment.join("notes.txt"), untouched).unwrap();
    let policy = armed_policy();
    let marked = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let id = receipt(&marked)["marks"]["marks"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    let removed = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            &id,
        ],
    );
    let body = receipt(&removed);
    assert_eq!(removed.status.code(), Some(0));
    assert_eq!(body["verb"], "remove-marked");
    assert_eq!(
        keys(&body),
        BTreeSet::from(["detail", "index", "ok", "outcome", "verb"])
    );
    assert!(!segment.join("audio.flac").exists());
    assert_eq!(fs::read(segment.join("notes.txt")).unwrap(), untouched);
    let listed = bed.run("marks", &["--journal", bed.journal().to_str().unwrap()]);
    assert_eq!(receipt(&listed)["marks"]["marks"], json!({}));
}

#[test]
fn remove_marked_refuses_unknown_flags_without_releasing() {
    let bed = Bed::new("remove-marked-unknown-flag");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let policy = armed_policy();
    let marked = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let id = receipt(&marked)["marks"]["marks"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    let output = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            &id,
            "--typo",
            "value",
        ],
    );
    let body = receipt(&output);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(keys(&body), BTreeSet::from(["error", "ok", "verb"]));
    assert_eq!(body["verb"], "remove-marked");
    assert!(segment.join("audio.flac").exists());
    assert!(
        load(bed.journal())
            .unwrap()
            .marks
            .contains_key(&MarkId::parse(&id).unwrap())
    );
}

#[test]
fn remove_marked_stops_at_a_locked_later_mark_without_losing_completed_rows() {
    let bed = Bed::new("remove-marked-halt-later");
    let first = Target {
        day: "20260701".to_owned(),
        ..target()
    };
    let second = Target {
        day: "20260702".to_owned(),
        ..target()
    };
    let first_segment = bed.proven_segment(
        &first.day,
        &first.stream,
        &first.dir,
        "2026-07-01T00:00:00Z",
    );
    let second_segment = bed.proven_segment(
        &second.day,
        &second.stream,
        &second.dir,
        "2026-07-01T00:00:00Z",
    );
    let first_proposal = proposal(vec!["audio.flac".to_owned()]);
    let second_proposal = proposal(vec!["audio.flac".to_owned()]);
    reconcile(
        bed.journal(),
        RemovalClass::PolicyRawRelease,
        &[
            (first.clone(), first_proposal.clone()),
            (second.clone(), second_proposal.clone()),
        ],
        mark_at("first"),
    )
    .unwrap();
    let first_id = MarkId::derive(
        RemovalClass::PolicyRawRelease,
        &first,
        &first_proposal.names,
    );
    let second_id = MarkId::derive(
        RemovalClass::PolicyRawRelease,
        &second,
        &second_proposal.names,
    );
    let _held = hold_lock(&second_segment);
    let policy = armed_policy();
    let output = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            first_id.as_str(),
            "--mark",
            second_id.as_str(),
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(4));
    assert!(!first_segment.join("audio.flac").exists());
    assert!(second_segment.join("audio.flac").exists());
    assert_eq!(body["outcome"]["targets"].as_array().unwrap().len(), 1);
    assert_eq!(body["outcome"]["targets"][0]["target"]["day"], first.day);
    assert_eq!(
        body["outcome"]["halted"]["reason"],
        format!(
            "the originals for {} couldn't be started on because something else is using them. the rest of the removal list wasn't attempted (1 remaining).",
            second_id.as_str()
        )
    );
}

#[test]
fn remove_marked_reports_halted_before_start_when_the_first_mark_is_locked() {
    let bed = Bed::new("remove-marked-halt-first");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let proposed = proposal(vec!["audio.flac".to_owned()]);
    let marked = reconcile(
        bed.journal(),
        RemovalClass::PolicyRawRelease,
        &[(target(), proposed.clone())],
        mark_at("first"),
    )
    .unwrap();
    let id = marked.marks.keys().next().unwrap().as_str().to_owned();
    let _held = hold_lock(&segment);
    let policy = armed_policy();
    let output = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            &id,
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(4));
    assert_eq!(body["outcome"]["targets"], json!([]));
    assert_eq!(
        body["outcome"]["halted"]["reason"],
        format!(
            "the originals for {id} couldn't be started on because something else is using them. the rest of the removal list wasn't attempted (1 remaining)."
        )
    );
    assert!(segment.join("audio.flac").exists());
}

#[test]
fn remove_marked_keeps_its_receipt_when_resolving_the_mark_fails() {
    let bed = Bed::new("remove-marked-register-error");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let policy = armed_policy();
    let marked = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let id = receipt(&marked)["marks"]["marks"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    let output = {
        let _held = hold_lock(&bed.journal().join("health/retention-marks.json"));
        bed.run(
            "remove-marked",
            &[
                "--journal",
                bed.journal().to_str().unwrap(),
                "--today",
                "2026-08-06",
                "--now",
                "2026-08-06T00:00:00Z",
                "--policy",
                &policy,
                "--mark",
                &id,
            ],
        )
    };
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(!segment.join("audio.flac").exists());
    assert_eq!(body["outcome"]["targets"].as_array().unwrap().len(), 1);
    assert!(
        body["detail"]["register_error"]
            .as_str()
            .unwrap()
            .contains("removal register is busy")
    );
    assert!(
        load(bed.journal())
            .unwrap()
            .marks
            .contains_key(&MarkId::parse(&id).unwrap())
    );
}

#[test]
fn remove_marked_repeated_approval_leaves_the_first_removal_intact() {
    let bed = Bed::new("remove-marked-repeat");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let policy = armed_policy();
    let marked = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let id = receipt(&marked)["marks"]["marks"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    let args = [
        "--journal",
        bed.journal().to_str().unwrap(),
        "--today",
        "2026-08-06",
        "--now",
        "2026-08-06T00:00:00Z",
        "--policy",
        &policy,
        "--mark",
        &id,
    ];
    let first = bed.run("remove-marked", &args);
    let second = bed.run("remove-marked", &args);
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(second.status.code(), Some(3));
    assert!(!segment.join("audio.flac").exists());
    assert_eq!(receipt(&second)["outcome"], Value::Null);
}

#[test]
fn remove_marked_refuses_not_required_and_failed_marks_before_touching_disk() {
    let bed = Bed::new("preflight");
    let owner = target();
    let owner_register = reconcile(
        bed.journal(),
        RemovalClass::OwnerSegmentRemoval,
        &[(owner, proposal(Vec::new()))],
        mark_at("first"),
    )
    .unwrap();
    let owner_id = owner_register
        .marks
        .keys()
        .next()
        .unwrap()
        .as_str()
        .to_owned();
    let failed_target = Target {
        day: "20260702".to_owned(),
        ..target()
    };
    let failed_register = record_failure(
        bed.journal(),
        RemovalClass::PolicyRawRelease,
        &failed_target,
        &["audio.flac".to_owned()],
        Failure {
            at: "first".to_owned(),
            reason: "needs recovery".to_owned(),
            staged: Some("set-aside/segment".to_owned()),
        },
        mark_at("first"),
    )
    .unwrap();
    let failed_id = failed_register
        .marks
        .keys()
        .find(|id| id.as_str() != owner_id)
        .unwrap()
        .as_str()
        .to_owned();
    for id in [&owner_id, &failed_id] {
        let output = bed.run(
            "remove-marked",
            &[
                "--journal",
                bed.journal().to_str().unwrap(),
                "--today",
                "2026-08-06",
                "--now",
                "2026-08-06T00:00:00Z",
                "--mark",
                id,
            ],
        );
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(receipt(&output)["verb"], "remove-marked");
    }
}

#[test]
fn remove_marked_preflight_rejects_a_missing_id_before_a_valid_mark_runs() {
    let bed = Bed::new("missing-id");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let policy = armed_policy();
    let marked = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let valid = receipt(&marked)["marks"]["marks"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    let missing = "0000000000000000000000000000000000000000000000000000000000000000";
    let output = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            missing,
            "--mark",
            &valid,
        ],
    );
    assert_eq!(output.status.code(), Some(3));
    assert!(
        receipt(&output)["error"]
            .as_str()
            .unwrap()
            .contains(missing)
    );
    assert!(segment.join("audio.flac").exists());
}

#[test]
fn remove_marked_reports_current_policy_and_processing_proof_refusals() {
    let policy = armed_policy();
    let bed = Bed::new("policy-refusal");
    bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let marked = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let id = receipt(&marked)["marks"]["marks"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    let disabled =
        json!({"default_rule":{"anchor":"captured","period":1,"priority":0},"enabled":false})
            .to_string();
    let policy_refused = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &disabled,
            "--mark",
            &id,
        ],
    );
    assert_eq!(policy_refused.status.code(), Some(3));
    assert_eq!(
        receipt(&policy_refused)["outcome"]["targets"][0]["not_removed"][0]["reason"],
        "this one is kept indefinitely."
    );

    let too_young =
        json!({"default_rule":{"anchor":"captured","period":90,"priority":0},"enabled":true})
            .to_string();
    let too_young_refused = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &too_young,
            "--mark",
            &id,
        ],
    );
    assert_eq!(too_young_refused.status.code(), Some(3));
    assert_eq!(
        receipt(&too_young_refused)["outcome"]["targets"][0]["not_removed"][0]["reason"],
        "this one isn't old enough to delete yet."
    );

    let proof_bed = Bed::new("proof-refusal");
    let segment = proof_bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let marked = proof_bed.run(
        "mark",
        &[
            "--journal",
            proof_bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let id = receipt(&marked)["marks"]["marks"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap()
        .clone();
    fs::write(segment.join("audio.jsonl"), "{}\n").unwrap();
    let proof_refused = proof_bed.run(
        "remove-marked",
        &[
            "--journal",
            proof_bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            &id,
        ],
    );
    assert_eq!(proof_refused.status.code(), Some(3));
    assert!(
        receipt(&proof_refused)["outcome"]["targets"][0]["not_removed"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("audio.flac")
    );

    let missing_anchor_bed = Bed::new("anchor-missing");
    let missing_target = Target {
        day: "not-a-day".to_owned(),
        ..target()
    };
    missing_anchor_bed.proven_segment(
        &missing_target.day,
        &missing_target.stream,
        &missing_target.dir,
        "2026-07-01T00:00:00Z",
    );
    let register = reconcile(
        missing_anchor_bed.journal(),
        RemovalClass::PolicyRawRelease,
        &[(missing_target, proposal(vec!["audio.flac".to_owned()]))],
        mark_at("first"),
    )
    .unwrap();
    let missing_id = register.marks.keys().next().unwrap().as_str().to_owned();
    let missing_anchor = missing_anchor_bed.run(
        "remove-marked",
        &[
            "--journal",
            missing_anchor_bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            &missing_id,
        ],
    );
    assert_eq!(missing_anchor.status.code(), Some(3));
    assert_eq!(
        receipt(&missing_anchor)["outcome"]["targets"][0]["not_removed"][0]["reason"],
        "there's no date on this one, so it can't be deleted."
    );
}

#[test]
fn remove_marked_reports_freshly_proven_files_outside_the_approval() {
    let bed = Bed::new("not-approved");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    bed.add_proven_raw(&segment, "070000_17", "other.wav", "2026-07-01T00:00:00Z");
    let register = reconcile(
        bed.journal(),
        RemovalClass::PolicyRawRelease,
        &[(
            Target {
                day: "20260701".to_owned(),
                stream: "field.audio".to_owned(),
                dir: "070000_17".to_owned(),
            },
            Proposal {
                bytes: b"the owner's recording".len() as u64,
                reason: "approval for audio.flac".to_owned(),
                names: vec!["audio.flac".to_owned()],
            },
        )],
        mark_at("2026-08-06T00:00:00Z"),
    )
    .unwrap();
    let id = register.marks.keys().next().unwrap().as_str().to_owned();
    let policy = armed_policy();
    let output = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            &id,
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(3));
    assert!(!segment.join("audio.flac").exists());
    assert!(segment.join("other.wav").exists());
    assert_eq!(
        body["outcome"]["targets"][0]["removed"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        body["outcome"]["targets"][0]["not_removed"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        body["outcome"]["targets"][0]["not_removed"]
            .as_array()
            .unwrap()
            .iter()
                .any(|item| item["reason"]
                .as_str()
                .unwrap()
                == "this file was proven releasable but is not on the removal list, so it is left in place")
    );
}

#[test]
fn remove_marked_accounts_for_a_proposal_file_that_is_already_gone() {
    let bed = Bed::new("gone-approved");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    bed.add_proven_raw(&segment, "070000_17", "other.wav", "2026-07-01T00:00:00Z");
    let register = reconcile(
        bed.journal(),
        RemovalClass::PolicyRawRelease,
        &[(
            target(),
            proposal(vec!["audio.flac".to_owned(), "other.wav".to_owned()]),
        )],
        mark_at("first"),
    )
    .unwrap();
    let id = register.marks.keys().next().unwrap().as_str().to_owned();
    fs::remove_file(segment.join("other.wav")).unwrap();
    let policy = armed_policy();
    let output = bed.run(
        "remove-marked",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--mark",
            &id,
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(3));
    assert!(!segment.join("audio.flac").exists());
    assert!(
        body["outcome"]["targets"][0]["not_removed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["reason"]
                == "this file was on the removal list but is no longer present")
    );
    assert_eq!(load(bed.journal()).unwrap().marks, Default::default());
}

#[test]
fn decline_drops_only_the_named_offload_mark_without_touching_media() {
    let bed = Bed::new("decline");
    let policy_segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let offload_target = Target {
        day: "20260702".to_owned(),
        ..target()
    };
    let offload_segment = bed.proven_segment(
        &offload_target.day,
        &offload_target.stream,
        &offload_target.dir,
        "2026-07-01T00:00:00Z",
    );
    let policy_proposal = proposal(vec!["audio.flac".to_owned()]);
    let offload_proposal = proposal(vec!["audio.flac".to_owned()]);
    reconcile(
        bed.journal(),
        RemovalClass::PolicyRawRelease,
        &[(target(), policy_proposal.clone())],
        mark_at("first"),
    )
    .unwrap();
    reconcile(
        bed.journal(),
        RemovalClass::OffloadRawRelease,
        &[(offload_target.clone(), offload_proposal.clone())],
        mark_at("first"),
    )
    .unwrap();
    let policy_id = MarkId::derive(
        RemovalClass::PolicyRawRelease,
        &target(),
        &policy_proposal.names,
    );
    let offload_id = MarkId::derive(
        RemovalClass::OffloadRawRelease,
        &offload_target,
        &offload_proposal.names,
    );
    let policy_bytes = fs::read(policy_segment.join("audio.flac")).unwrap();
    let offload_bytes = fs::read(offload_segment.join("audio.flac")).unwrap();
    let output = bed.run(
        "decline",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--mark",
            offload_id.as_str(),
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(keys(&body), BTreeSet::from(["marks", "ok", "verb"]));
    assert!(body["marks"]["marks"].get(policy_id.as_str()).is_some());
    assert!(body["marks"]["marks"].get(offload_id.as_str()).is_none());
    assert_eq!(
        fs::read(policy_segment.join("audio.flac")).unwrap(),
        policy_bytes
    );
    assert_eq!(
        fs::read(offload_segment.join("audio.flac")).unwrap(),
        offload_bytes
    );
}

#[test]
fn decline_refusals_leave_the_register_unchanged() {
    let missing = Bed::new("decline-missing");
    let missing_register = reconcile(
        missing.journal(),
        RemovalClass::PolicyRawRelease,
        &[(target(), proposal(vec!["audio.flac".to_owned()]))],
        mark_at("first"),
    )
    .unwrap();
    let missing_before = register_json(&missing);
    let absent = "0000000000000000000000000000000000000000000000000000000000000000";
    let missing_output = missing.run(
        "decline",
        &[
            "--journal",
            missing.journal().to_str().unwrap(),
            "--mark",
            absent,
        ],
    );
    assert_eq!(missing_output.status.code(), Some(3));
    assert_eq!(
        keys(&receipt(&missing_output)),
        BTreeSet::from(["error", "ok", "verb"])
    );
    assert_eq!(register_json(&missing), missing_before);

    let not_required = Bed::new("decline-not-required");
    let not_required_register = reconcile(
        not_required.journal(),
        RemovalClass::OwnerRawRelease,
        &[(target(), proposal(vec!["audio.flac".to_owned()]))],
        mark_at("first"),
    )
    .unwrap();
    let not_required_id = not_required_register
        .marks
        .keys()
        .next()
        .unwrap()
        .as_str()
        .to_owned();
    let not_required_before = register_json(&not_required);
    let not_required_output = not_required.run(
        "decline",
        &[
            "--journal",
            not_required.journal().to_str().unwrap(),
            "--mark",
            &not_required_id,
        ],
    );
    assert_eq!(not_required_output.status.code(), Some(3));
    assert_eq!(
        keys(&receipt(&not_required_output)),
        BTreeSet::from(["error", "ok", "verb"])
    );
    assert_eq!(register_json(&not_required), not_required_before);

    let failed = Bed::new("decline-failed");
    let failed_register = record_failure(
        failed.journal(),
        RemovalClass::PolicyRawRelease,
        &target(),
        &["audio.flac".to_owned()],
        Failure {
            at: "first".to_owned(),
            reason: "needs recovery".to_owned(),
            staged: Some("set-aside/segment".to_owned()),
        },
        mark_at("first"),
    )
    .unwrap();
    let failed_id = failed_register
        .marks
        .keys()
        .next()
        .unwrap()
        .as_str()
        .to_owned();
    let failed_before = register_json(&failed);
    let failed_output = failed.run(
        "decline",
        &[
            "--journal",
            failed.journal().to_str().unwrap(),
            "--mark",
            &failed_id,
        ],
    );
    assert_eq!(failed_output.status.code(), Some(3));
    assert_eq!(
        keys(&receipt(&failed_output)),
        BTreeSet::from(["error", "ok", "verb"])
    );
    assert_eq!(register_json(&failed), failed_before);

    let duplicate = Bed::new("decline-duplicate");
    let duplicate_register = reconcile(
        duplicate.journal(),
        RemovalClass::PolicyRawRelease,
        &[(target(), proposal(vec!["audio.flac".to_owned()]))],
        mark_at("first"),
    )
    .unwrap();
    let duplicate_id = duplicate_register
        .marks
        .keys()
        .next()
        .unwrap()
        .as_str()
        .to_owned();
    let duplicate_before = register_json(&duplicate);
    let duplicate_output = duplicate.run(
        "decline",
        &[
            "--journal",
            duplicate.journal().to_str().unwrap(),
            "--mark",
            &duplicate_id,
            "--mark",
            &duplicate_id,
        ],
    );
    assert_eq!(duplicate_output.status.code(), Some(2));
    assert_eq!(
        keys(&receipt(&duplicate_output)),
        BTreeSet::from(["error", "ok", "verb"])
    );
    assert_eq!(register_json(&duplicate), duplicate_before);
    assert_eq!(missing_register.marks.len(), 1);
}

#[test]
fn mark_does_not_change_marks_owned_by_other_classes() {
    let bed = Bed::new("other-classes");
    fs::create_dir(bed.journal().join("chronicle")).unwrap();
    reconcile(
        bed.journal(),
        RemovalClass::OffloadRawRelease,
        &[(target(), proposal(vec!["audio.flac".to_owned()]))],
        mark_at("first"),
    )
    .unwrap();
    let failed_target = Target {
        day: "20260702".to_owned(),
        ..target()
    };
    record_failure(
        bed.journal(),
        RemovalClass::OwnerSegmentRemoval,
        &failed_target,
        &[],
        Failure {
            at: "first".to_owned(),
            reason: "staged".to_owned(),
            staged: Some("set-aside".to_owned()),
        },
        mark_at("first"),
    )
    .unwrap();
    let before = serde_json::to_value(load(bed.journal()).unwrap()).unwrap();
    let output = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        serde_json::to_value(load(bed.journal()).unwrap()).unwrap(),
        before
    );
}

/// Settings builds its list through this verb.
#[test]
fn mark_proposes_once_the_register_has_held_an_offload_offer() {
    let bed = Bed::new("mark-version-two");
    bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    fs::create_dir(bed.journal().join("health")).unwrap();
    fs::write(
        bed.journal().join("health/retention-marks.json"),
        r#"{"version":2,"marks":{}}"#,
    )
    .unwrap();
    let output = bed.run(
        "mark",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &armed_policy(),
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0), "{body}");
    assert_eq!(body["marks"]["version"], 2);
    assert_eq!(body["marks"]["marks"].as_object().unwrap().len(), 1);
    assert_eq!(register_json(&bed), body["marks"]);
}

use std::sync::Arc;

use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::{JournalRoot, paths::SegmentLayout};
use solstone_core_retention::archive_proof::{
    AcceptedProcessingObservation, ArchiveFileProof, OffloadOffer, OffloadProof,
};
use solstone_core_retention::marks::{Mark, MarkState, Register};

const STOPPED: &str = "chronicle/20260701/field.audio/.removing_070000_17";

/// A whole-segment removal that stopped after it moved the segment aside, with
/// the segment still in the search index.
fn stopped_removal(bed: &Bed) {
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    fs::create_dir(segment.join("talents")).unwrap();
    fs::write(segment.join("talents/summary.md"), "# Morning\nneedle\n").unwrap();
    solstone_core_indexer_store::scan::scan_journal(bed.journal(), true).unwrap();
    assert!(is_indexed(bed));
    fs::rename(segment, bed.journal().join(STOPPED)).unwrap();
}

fn is_indexed(bed: &Bed) -> bool {
    rusqlite::Connection::open(bed.journal().join("indexer/journal.sqlite"))
        .unwrap()
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM files WHERE path LIKE '%070000_17%')",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

fn recover(bed: &Bed) -> Output {
    bed.run(
        "recover",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--at",
            "2026-08-06T00:00:00Z",
            "--did",
            "owner",
        ],
    )
}

/// What `recover` answered, how many finished removals the history holds, and
/// whether search still finds the segment.
fn recover_stopped(bed: &Bed) -> (Output, usize, bool) {
    let output = recover(bed);
    assert!(!bed.journal().join(STOPPED).exists());
    let recorded = solstone_core_removals::history(bed.journal(), 10)
        .unwrap()
        .entries
        .into_iter()
        .filter(|entry| entry.action == solstone_core_removals::Action::FinishStopped)
        .count();
    solstone_core_indexer_store::todo::drain_now(bed.journal()).unwrap();
    (output, recorded, is_indexed(bed))
}

/// A removal that failed with `staged` left to clear. One with a backup copy is
/// only ever in a version 2 register.
fn failed_mark(class: RemovalClass, staged: &str) -> Mark {
    let target = target();
    let names = vec!["audio.flac".to_owned()];
    let offload = (class == RemovalClass::OffloadRawRelease).then(|| {
        OffloadOffer::new(OffloadProof {
            journal_id: "native-root-v1:unix:0000000000000001:0000000000000002".to_owned(),
            manifest_id: "manifest".to_owned(),
            target: target.clone(),
            layout: SegmentLayout::Named,
            repository_id: "a".repeat(64),
            snapshot_id: "b".repeat(64),
            files: vec![ArchiveFileProof {
                witness_id: "witness".to_owned(),
                name: "audio.flac".to_owned(),
                bytes: 3,
                sha256: "c".repeat(64),
                archive_path: "/stage/audio.flac".to_owned(),
                processing: AcceptedProcessingObservation {
                    record: None,
                    has_analysis_row: true,
                },
            }],
        })
        .unwrap()
    });
    Mark {
        id: MarkId::derive(class, &target, &names),
        class,
        target,
        marked_at: "2026-08-06T12:00:00Z".to_owned(),
        proposal: Proposal {
            bytes: 3,
            reason: "initial mark".to_owned(),
            names,
        },
        state: MarkState::Failed(Failure {
            at: "2026-08-06T12:00:00Z".to_owned(),
            reason: "stopped".to_owned(),
            staged: Some(staged.to_owned()),
        }),
        offload,
    }
}

fn save_register(bed: &Bed, version: u32, marks: &[&Mark]) -> Register {
    let register = Register {
        version,
        marks: marks
            .iter()
            .map(|mark| (mark.id.clone(), (*mark).clone()))
            .collect(),
    };
    fs::create_dir_all(bed.journal().join("health")).unwrap();
    fs::write(
        bed.journal().join("health/retention-marks.json"),
        serde_json::to_vec(&register).unwrap(),
    )
    .unwrap();
    assert_eq!(load(bed.journal()).unwrap(), register);
    register
}

#[test]
fn recover_settles_a_stopped_removal_on_either_register_version() {
    let policy = failed_mark(RemovalClass::PolicyRawRelease, STOPPED);
    let offer = failed_mark(RemovalClass::OffloadRawRelease, STOPPED);
    for (version, standing) in [(1, vec![&policy]), (2, vec![&policy, &offer])] {
        let bed = Bed::new("recover-versions");
        stopped_removal(&bed);
        let mut register = save_register(&bed, version, &standing);

        let (output, recorded, indexed) = recover_stopped(&bed);

        assert_eq!(
            (output.status.code(), recorded, indexed),
            (Some(0), 1, false),
            "version {version}: {}",
            receipt(&output)
        );
        register.marks.clear();
        assert_eq!(load(bed.journal()).unwrap(), register);
    }
}

/// Someone else holding the journal may be a restore, which gives up when the
/// offload row it planned with is gone.
#[test]
fn recover_leaves_offload_rows_while_the_journal_is_held() {
    let bed = Bed::new("recover-halted");
    fs::create_dir(bed.journal().join("chronicle")).unwrap();
    let policy = failed_mark(RemovalClass::PolicyRawRelease, STOPPED);
    let offer = failed_mark(RemovalClass::OffloadRawRelease, STOPPED);
    let mut register = save_register(&bed, 2, &[&policy, &offer]);
    let root = JournalRoot::open(bed.journal()).unwrap();
    let held = ActivityLease::try_acquire(Arc::new(root)).unwrap();

    let body = receipt(&recover(&bed));

    drop(held);
    assert!(body["outcome"]["halted"].is_object(), "{body}");
    register.marks.remove(&policy.id);
    assert_eq!(load(bed.journal()).unwrap(), register);
}

/// The removal is over by the time the register is read, so a register that
/// can't be read must not cost its history entry or its index update.
#[test]
fn recover_records_what_it_finished_when_the_register_cannot_be_read() {
    let bed = Bed::new("recover-unreadable-register");
    stopped_removal(&bed);
    let path = bed.journal().join("health/retention-marks.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{torn").unwrap();

    let (output, recorded, indexed) = recover_stopped(&bed);

    let body = receipt(&output);
    assert_eq!((recorded, indexed), (1, false), "{body}");
    // The list still names what failed, so this isn't a success.
    assert_eq!(output.status.code(), Some(3), "{body}");
    assert_eq!(body["ok"], false);
    assert!(body["detail"]["register_error"].is_string(), "{body}");
    assert_eq!(body["error"], body["detail"]["register_error"]);
    assert_eq!(fs::read_to_string(&path).unwrap(), "{torn");
}

#[test]
fn marks_refuses_unsupported_and_unknown_register_shapes() {
    for version in [1, 2] {
        let bed = Bed::new(&format!("supported-{version}"));
        let register = bed.journal().join("health/retention-marks.json");
        let contents = format!("{{\"version\":{version},\"marks\":{{}}}}");
        fs::create_dir_all(register.parent().unwrap()).unwrap();
        fs::write(&register, &contents).unwrap();
        let output = bed.run("marks", &["--journal", bed.journal().to_str().unwrap()]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(
            receipt(&output),
            json!({"ok": true, "verb": "marks", "marks": {"version": version, "marks": {}}})
        );
        assert_eq!(fs::read(&register).unwrap(), contents.as_bytes());
    }
    for (name, contents, expected) in [
        ("version", r#"{"version":3,"marks":{}}"#, "version"),
        (
            "unknown-v1",
            r#"{"version":1,"marks":{},"extra":true}"#,
            "valid JSON",
        ),
        (
            "unknown-v2",
            r#"{"version":2,"marks":{},"extra":true}"#,
            "valid JSON",
        ),
    ] {
        let bed = Bed::new(name);
        let register = bed.journal().join("health/retention-marks.json");
        fs::create_dir_all(register.parent().unwrap()).unwrap();
        fs::write(&register, contents).unwrap();
        let output = bed.run("marks", &["--journal", bed.journal().to_str().unwrap()]);
        assert_eq!(output.status.code(), Some(3));
        assert!(
            receipt(&output)["error"]
                .as_str()
                .unwrap()
                .contains(expected)
        );
        assert_eq!(fs::read(&register).unwrap(), contents.as_bytes());
    }
}

#[test]
fn sweep_execute_still_releases_an_armed_proven_segment() {
    let bed = Bed::new("sweep-smoke");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let policy = armed_policy();
    let output = bed.run(
        "sweep",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--force",
            "true",
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(!segment.join("audio.flac").exists());
    assert_eq!(body["detail"]["executed"], true);
    assert!(body.get("outcome").is_some());

    let events_path = segment.join("events.jsonl");
    assert!(events_path.is_file());
    let lines: Vec<String> = fs::read_to_string(&events_path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 1);
    let row: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!(row["tract"], "retention");
    assert_eq!(row["event"], "original_deleted");
    assert_eq!(row["name"], "audio.flac");
    assert_eq!(row["class"], "owner_raw_release");
}

#[test]
fn release_raw_records_owner_event_in_events_jsonl() {
    let bed = Bed::new("release-raw-smoke");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let output = bed.run(
        "release-raw",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--segment",
            "20260701/field.audio/070000_17",
            "--at",
            "2026-08-06T12:00:00Z",
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(!segment.join("audio.flac").exists());
    assert_eq!(body["outcome"]["targets"].as_array().unwrap().len(), 1);

    let events_path = segment.join("events.jsonl");
    assert!(events_path.is_file());
    let lines: Vec<String> = fs::read_to_string(&events_path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 1);
    let row: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!(row["tract"], "retention");
    assert_eq!(row["event"], "original_deleted");
    assert_eq!(row["name"], "audio.flac");
    assert_eq!(row["class"], "owner_raw_release");
    assert_eq!(
        row["ts"],
        solstone_core_time::parse_rfc3339("2026-08-06T12:00:00Z")
            .unwrap()
            .timestamp()
            .as_millisecond()
    );
}

/// `release-raw` moves the original to the trash and says the day it's
/// erased; the history says trashed, never removed.
#[test]
fn release_raw_puts_the_original_in_the_trash() {
    let bed = Bed::new("release-raw-trash");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let output = bed.run(
        "release-raw",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--segment",
            "20260701/field.audio/070000_17",
            "--at",
            "2026-08-06T12:00:00Z",
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(!segment.join("audio.flac").exists());
    let items = body["detail"]["trash"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["files"], json!(["audio.flac"]));
    assert!(
        items[0]["erase_day"]
            .as_str()
            .is_some_and(|day| day.len() == 8)
    );
    assert!(body["detail"]["trash"]["said"].as_str().is_some());
    let trashed = bed
        .journal()
        .join(".trash")
        .join(items[0]["id"].as_str().unwrap())
        .join("files/chronicle/20260701/field.audio/070000_17/audio.flac");
    assert!(trashed.is_file());
}

/// A segment the trash can't hold is left out of the release, never released
/// unkept, and the run doesn't report success.
#[test]
fn release_raw_leaves_a_busy_segment_alone_and_says_so() {
    let bed = Bed::new("release-raw-busy");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let _held = hold_lock(&segment);
    let output = bed.run(
        "release-raw",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--segment",
            "20260701/field.audio/070000_17",
            "--at",
            "2026-08-06T12:00:00Z",
        ],
    );
    let body = receipt(&output);
    assert_ne!(output.status.code(), Some(0), "{body}");
    assert!(segment.join("audio.flac").exists());
    let row = &body["outcome"]["targets"][0];
    assert_eq!(row["removed"], json!([]));
    assert_eq!(row["not_removed"].as_array().unwrap().len(), 1);
    assert_eq!(body["detail"]["trash"]["items"], json!([]));
}

/// Two originals on a busy segment and one on a free one. The busy segment
/// keeps both, each refused. The free one's original waits in the trash and
/// comes back with the same bytes.
fn a_busy_segment_keeps_its_originals_while_a_free_one_is_released(
    verb: &str,
    at: &str,
    args: &[&str],
) {
    use solstone_core_removals::{Action, Surface};
    const STAMP: &str = "2026-07-01T00:00:00Z";
    let bed = Bed::new(verb);
    let busy = bed.proven_segment("20260701", "field.audio", "070000_17", STAMP);
    bed.add_proven_raw(&busy, "070000_17", "system.flac", STAMP);
    let free = bed.proven_segment("20260701", "field.audio", "080000_17", STAMP);
    let original = fs::read(free.join("audio.flac")).unwrap();
    let held = [
        fs::read(busy.join("audio.flac")).unwrap(),
        fs::read(busy.join("system.flac")).unwrap(),
    ];

    let lock = hold_lock(&busy);
    let mut all = vec!["--journal", bed.journal().to_str().unwrap()];
    all.extend_from_slice(args);
    let output = bed.run(verb, &all);
    drop(lock);
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(3), "{body}");
    assert_eq!(body["ok"], false);

    assert_eq!(fs::read(busy.join("audio.flac")).unwrap(), held[0]);
    assert_eq!(fs::read(busy.join("system.flac")).unwrap(), held[1]);
    assert!(!busy.join("events.jsonl").exists());
    let rows = body["outcome"]["targets"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{body}");
    let row = |dir: &str| rows.iter().find(|row| row["target"]["dir"] == dir).unwrap();
    assert_eq!(row("070000_17")["removed"], json!([]));
    let refused: BTreeSet<&str> = row("070000_17")["not_removed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["entry"].as_str().unwrap())
        .collect();
    assert_eq!(
        refused,
        BTreeSet::from([
            "chronicle/20260701/field.audio/070000_17/audio.flac",
            "chronicle/20260701/field.audio/070000_17/system.flac",
        ])
    );
    assert_eq!(row("080000_17")["not_removed"], json!([]));

    assert!(!free.join("audio.flac").exists());
    let items = solstone_core_trash::list(bed.journal()).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].action, Action::RetentionTool);
    assert_eq!(items[0].surface, Surface::Cli);
    assert_eq!(body["detail"]["trash"]["items"][0]["id"], items[0].id);
    let event: Value =
        serde_json::from_str(&fs::read_to_string(free.join("events.jsonl")).unwrap()).unwrap();
    assert_eq!(event["class"], "owner_raw_release");
    // The command's own instant, not the clock's.
    let at: jiff::Timestamp = at.parse().unwrap();
    assert_eq!(event["ts"], at.as_millisecond());
    solstone_core_trash::attach(
        bed.journal(),
        &[&solstone_core_retention::original_trash::Originals],
        &items[0].id,
        Action::Recover,
        Surface::Cli,
    )
    .unwrap();
    assert_eq!(fs::read(free.join("audio.flac")).unwrap(), original);
}

#[test]
fn release_raw_passes_over_a_busy_segment_and_releases_the_rest() {
    a_busy_segment_keeps_its_originals_while_a_free_one_is_released(
        "release-raw",
        "2026-08-06T12:00:00Z",
        &[
            "--segment",
            "20260701/field.audio/070000_17",
            "--segment",
            "20260701/field.audio/080000_17",
            "--at",
            "2026-08-06T12:00:00Z",
        ],
    );
}

#[test]
fn sweep_passes_over_a_busy_segment_and_releases_the_rest() {
    a_busy_segment_keeps_its_originals_while_a_free_one_is_released(
        "sweep",
        "2026-08-06T00:00:00Z",
        &[
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &armed_policy(),
            "--force",
            "true",
        ],
    );
}

/// With no trash to keep an original in, neither command releases one.
#[test]
fn a_release_the_trash_cannot_hold_removes_nothing() {
    let policy = armed_policy();
    let commands: [(&str, &[&str]); 2] = [
        (
            "release-raw",
            &[
                "--segment",
                "20260701/field.audio/070000_17",
                "--at",
                "2026-08-06T12:00:00Z",
            ],
        ),
        (
            "sweep",
            &[
                "--today",
                "2026-08-06",
                "--now",
                "2026-08-06T00:00:00Z",
                "--policy",
                &policy,
                "--force",
                "true",
            ],
        ),
    ];
    for (verb, args) in commands {
        let bed = Bed::new(&format!("{verb}-no-trash"));
        let segment = bed.proven_segment(
            "20260701",
            "field.audio",
            "070000_17",
            "2026-07-01T00:00:00Z",
        );
        let original = fs::read(segment.join("audio.flac")).unwrap();
        fs::write(bed.journal().join(".trash"), b"in the way").unwrap();
        let mut all = vec!["--journal", bed.journal().to_str().unwrap()];
        all.extend_from_slice(args);
        let output = bed.run(verb, &all);
        assert_eq!(output.status.code(), Some(2), "{verb}");
        assert_eq!(
            fs::read(segment.join("audio.flac")).unwrap(),
            original,
            "{verb}"
        );
        assert!(!segment.join("events.jsonl").exists(), "{verb}");

        // The trash was all that stopped it: the same command goes ahead once
        // there is one.
        fs::remove_file(bed.journal().join(".trash")).unwrap();
        let output = bed.run(verb, &all);
        assert_eq!(output.status.code(), Some(0), "{verb}");
        assert!(!segment.join("audio.flac").exists(), "{verb}");
    }
}

#[test]
fn sweep_without_force_plans_only() {
    let bed = Bed::new("sweep-plan-only");
    let segment = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let policy = armed_policy();
    let output = bed.run(
        "sweep",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
        ],
    );
    let body = receipt(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(segment.join("audio.flac").exists());
    assert_eq!(body["executed"], false);
    assert_eq!(
        keys(&body),
        BTreeSet::from(["executed", "ok", "plan", "verb"])
    );
    assert_eq!(body["ok"], true);
    assert_eq!(body["verb"], "sweep");
}

#[test]
fn sweep_refuses_execute() {
    for (name, value, with_force) in [
        ("true", "true", false),
        ("1", "1", false),
        ("yes", "yes", false),
        ("TRUE", "TRUE", false),
        ("true-with-force", "true", true),
    ] {
        let bed = Bed::new(name);
        let segment = bed.proven_segment(
            "20260701",
            "field.audio",
            "070000_17",
            "2026-07-01T00:00:00Z",
        );
        let policy = armed_policy();
        let journal = bed.journal().to_str().unwrap();
        let mut args = vec![
            "--journal",
            journal,
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--policy",
            &policy,
            "--execute",
            value,
        ];
        if with_force {
            args.extend(["--force", "true"]);
        }
        let output = bed.run("sweep", &args);
        let body = receipt(&output);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(body["ok"], false);
        assert!(body["error"].as_str().unwrap().contains("--force"));
        assert!(segment.join("audio.flac").exists());
    }
}

#[test]
fn sweep_force_false_and_zero_plan_only() {
    for (name, value) in [("false", "false"), ("zero", "0")] {
        let bed = Bed::new(name);
        let segment = bed.proven_segment(
            "20260701",
            "field.audio",
            "070000_17",
            "2026-07-01T00:00:00Z",
        );
        let policy = armed_policy();
        let output = bed.run(
            "sweep",
            &[
                "--journal",
                bed.journal().to_str().unwrap(),
                "--today",
                "2026-08-06",
                "--now",
                "2026-08-06T00:00:00Z",
                "--policy",
                &policy,
                "--force",
                value,
            ],
        );
        let body = receipt(&output);
        assert_eq!(output.status.code(), Some(0));
        assert!(segment.join("audio.flac").exists());
        assert_ne!(body["detail"]["executed"], true);
        assert_eq!(body["executed"], false);
    }
}

#[test]
fn sweep_help_names_force_and_consent() {
    let bed = Bed::new("sweep-help");
    let output = bed.run("--help", &[]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout
            .contains("--force executes the sweep. Use it only with the owner's express consent.")
    );
    let sweep_line = stdout
        .lines()
        .find(|line| line.contains("sweep") && line.contains("--journal P"))
        .expect("sweep usage line");
    assert!(sweep_line.contains("--force"));
    assert!(!sweep_line.contains("--execute"));
}

#[test]
fn remove_segments_moves_to_the_trash_and_refuses_one_mid_removal() {
    let bed = Bed::new("segment-trash-and-staged");
    let journal = bed.journal().to_str().unwrap().to_owned();
    let run = |bed: &Bed, segment: &str| {
        bed.run(
            "remove-segments",
            &["--journal", &journal, "--segment", segment],
        )
    };
    let live = bed.proven_segment(
        "20260701",
        "field.audio",
        "080000_17",
        "2026-07-01T00:00:00Z",
    );
    let trashed = run(&bed, "20260701/field.audio/080000_17");
    assert_eq!(trashed.status.code(), Some(0), "{:?}", receipt(&trashed));
    assert_eq!(receipt(&trashed)["trashed"].as_array().unwrap().len(), 1);
    assert!(live.join("tombstone.json").is_file());
    let items = solstone_core_trash::list(bed.journal()).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].action,
        solstone_core_removals::Action::RetentionTool
    );

    // Already removed: nothing to trash again.
    let again = run(&bed, "20260701/field.audio/080000_17");
    assert_eq!(again.status.code(), Some(3));
    assert_eq!(solstone_core_trash::list(bed.journal()).unwrap().len(), 1);

    // An older removal part-way through keeps its place.
    let staging = bed.proven_segment(
        "20260701",
        "field.audio",
        "070000_17",
        "2026-07-01T00:00:00Z",
    );
    let staged = staging.parent().unwrap().join(".removing_070000_17");
    fs::create_dir(&staged).unwrap();
    let refused = run(&bed, "20260701/field.audio/070000_17");
    assert_eq!(refused.status.code(), Some(3), "{:?}", receipt(&refused));
    assert_eq!(receipt(&refused)["refused"].as_array().unwrap().len(), 1);
    assert!(
        staging.join("audio.jsonl").exists() || fs::read_dir(&staging).unwrap().next().is_some()
    );
    assert!(staged.is_dir());
    assert_eq!(solstone_core_trash::list(bed.journal()).unwrap().len(), 1);
}

#[test]
fn every_new_verb_and_unknown_verb_returns_json_with_its_identifier() {
    let bed = Bed::new("receipt-shapes");
    fs::create_dir(bed.journal().join("chronicle")).unwrap();
    let journal = bed.journal().to_str().unwrap();
    let mark = bed.run(
        "mark",
        &[
            "--journal",
            journal,
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
        ],
    );
    let mark_body = receipt(&mark);
    assert_eq!(mark_body["verb"], "mark");
    assert_eq!(
        keys(&mark_body),
        BTreeSet::from(["marks", "ok", "plan", "verb"])
    );
    let marks = bed.run("marks", &["--journal", journal]);
    let marks_body = receipt(&marks);
    assert_eq!(marks_body["verb"], "marks");
    assert_eq!(keys(&marks_body), BTreeSet::from(["marks", "ok", "verb"]));
    let remove_marked = bed.run(
        "remove-marked",
        &[
            "--journal",
            journal,
            "--today",
            "2026-08-06",
            "--now",
            "2026-08-06T00:00:00Z",
            "--mark",
            "0000000000000000000000000000000000000000000000000000000000000000",
        ],
    );
    let remove_marked_body = receipt(&remove_marked);
    assert_eq!(remove_marked.status.code(), Some(3));
    assert_eq!(remove_marked_body["verb"], "remove-marked");
    assert_eq!(
        keys(&remove_marked_body),
        BTreeSet::from(["error", "ok", "verb"])
    );
    let unknown = bed.run("unknown", &[]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(
        receipt(&unknown)["error"]
            .as_str()
            .unwrap()
            .contains("unknown verb")
    );
}

#[test]
fn rfc3339_flag_refusals_leave_the_register_unchanged() {
    fn refuse(name: &str, verb: &str, extra: &[&str], needle: &str, expected_verb: Option<&str>) {
        let bed = Bed::new(name);
        reconcile(
            bed.journal(),
            RemovalClass::PolicyRawRelease,
            &[(target(), proposal(vec!["audio.flac".to_owned()]))],
            mark_at("first"),
        )
        .unwrap();
        let journal = bed.journal().to_str().unwrap().to_owned();
        let mut args = vec!["--journal", journal.as_str()];
        args.extend_from_slice(extra);
        let before = register_json(&bed);
        let output = bed.run(verb, &args);
        let body = receipt(&output);
        assert_eq!(output.status.code(), Some(2), "{name}: {body}");
        assert_eq!(body["ok"], false, "{name}");
        assert!(
            body["error"].as_str().unwrap().contains(needle),
            "{name}: {}",
            body["error"]
        );
        if let Some(expected_verb) = expected_verb {
            assert_eq!(body["verb"], expected_verb, "{name}");
        }
        assert_eq!(register_json(&bed), before, "{name}");
    }

    refuse(
        "mark-now-missing",
        "mark",
        &["--today", "2026-08-06"],
        "--now is required",
        Some("mark"),
    );
    refuse(
        "mark-now-bad",
        "mark",
        &["--today", "2026-08-06", "--now", "not-an-instant"],
        "--now must be an RFC 3339 instant, not `not-an-instant`",
        Some("mark"),
    );
    refuse(
        "recover-at-missing",
        "recover",
        &["--did", "owner"],
        "--at is required",
        None,
    );
    refuse(
        "recover-at-bad",
        "recover",
        &["--at", "not-an-instant", "--did", "owner"],
        "--at must be an RFC 3339 instant, not `not-an-instant`",
        None,
    );
}

#[test]
fn remove_segments_trashes_prunes_index_and_keeps_siblings_with_real_scan() {
    let bed = Bed::new("remove-segments-prunes-index");
    let target = bed.proven_segment(
        "20260805",
        "field.audio",
        "070000_17",
        "2026-08-05T07:00:00Z",
    );
    let sibling = bed.proven_segment(
        "20260805",
        "field.audio",
        "071000_17",
        "2026-08-05T07:10:00Z",
    );
    let day_talent = bed.root.join("chronicle/20260805/talents/flow.md");
    fs::create_dir_all(day_talent.parent().unwrap()).unwrap();
    let target_talents = target.join("talents");
    fs::create_dir_all(&target_talents).unwrap();
    fs::write(
        target_talents.join("summary.md"),
        "# Target\nneedle in target segment\n",
    )
    .unwrap();
    let sibling_talents = sibling.join("talents");
    fs::create_dir_all(&sibling_talents).unwrap();
    fs::write(
        sibling_talents.join("summary.md"),
        "# Sibling\nneedle in sibling segment\n",
    )
    .unwrap();
    fs::write(&day_talent, "# Day Talent\nneedle in day talent\n").unwrap();

    // Populate index with real scan
    solstone_core_indexer_store::scan::scan_journal(bed.journal(), true).unwrap();

    let output = bed.run(
        "remove-segments",
        &[
            "--journal",
            bed.journal().to_str().unwrap(),
            "--segment",
            "20260805/field.audio/070000_17",
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(receipt(&output)["trashed"].as_array().unwrap().len(), 1);
    assert!(
        !solstone_core_indexer_store::todo::inspect(bed.journal())
            .unwrap()
            .keys
            .is_empty()
    );
    assert_eq!(
        solstone_core_indexer_store::todo::drain_now(bed.journal())
            .unwrap()
            .failed,
        0
    );

    let conn = rusqlite::Connection::open(bed.journal().join("indexer/journal.sqlite")).unwrap();
    let mut stmt = conn.prepare("SELECT path FROM files").unwrap();
    let file_paths: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(|r| r.unwrap())
        .collect();
    assert!(!file_paths.iter().any(|p| p.contains("070000_17")));
    assert!(file_paths.iter().any(|p| p.contains("071000_17")));
    assert!(file_paths.iter().any(|p| p.contains("talents/flow.md")));
}

#[test]
fn remove_segments_of_an_imports_last_segment_takes_the_import_and_its_upload() {
    let bed = Bed::new("segment-takes-import");
    let journal = bed.journal().to_str().unwrap().to_owned();
    let id = "20260701_090000";
    let write = |rel: &str, bytes: &[u8]| {
        let path = bed.journal().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    };
    write(
        &format!("imports/{id}/imported.json"),
        serde_json::json!({"source_type": "image", "segments": [
            {"day": "20260701", "stream": "import.image", "segment": "090000_1"}]})
        .to_string()
        .as_bytes(),
    );
    write(
        &format!("imports/{id}/import.json"),
        serde_json::json!({"original_filename": "photo.heic",
            "file_path": format!("imports/{id}/photo.heic")})
        .to_string()
        .as_bytes(),
    );
    write(&format!("imports/{id}/photo.heic"), b"photo");
    write(
        "chronicle/20260701/import.image/090000_1/image.md",
        b"a photo",
    );
    let output = bed.run(
        "remove-segments",
        &[
            "--journal",
            &journal,
            "--segment",
            "20260701/import.image/090000_1",
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", receipt(&output));
    assert_eq!(receipt(&output)["trashed"][0]["import"], id);
    assert!(!bed.journal().join(format!("imports/{id}")).exists());
    let items = solstone_core_trash::list(bed.journal()).unwrap();
    assert_eq!(items.len(), 1);
    assert!(
        matches!(&items[0].unit, solstone_core_removals::Unit::Import { id: taken, .. } if taken == id)
    );
    assert_eq!(
        items[0].action,
        solstone_core_removals::Action::RetentionTool
    );
}

#[test]
fn remove_segments_logs_census_hold_cause_to_stderr_with_default_filter() {
    let bed = Bed::new("logs-census-hold");
    bed.proven_segment("20260701", "field.audio", "090000_1", "first");
    fs::write(bed.journal().join("health"), b"not a directory").unwrap();
    let journal = bed.journal().to_str().unwrap().to_owned();

    let mut command = Command::new(env!("CARGO_BIN_EXE_solstone-retention"));
    command.env_remove("RUST_LOG").arg("remove-segments").args([
        "--journal",
        &journal,
        "--segment",
        "20260701/field.audio/090000_1",
    ]);
    let output = command.output().unwrap();

    assert_eq!(output.status.code(), Some(3));
    let parsed: Value = serde_json::from_slice(&output.stdout)
        .expect("stdout must contain a single valid JSON object");
    assert_eq!(parsed["ok"], false);
    assert_eq!(parsed["verb"], "remove-segments");
    assert_eq!(
        parsed["refused"][0]["reason"],
        solstone_core_retention::door::WHOLE_BINDING_HOLD
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("NotDirectory") && stderr.contains("health"),
        "expected stderr to include failure kind and path, got: {stderr:?}"
    );
}
