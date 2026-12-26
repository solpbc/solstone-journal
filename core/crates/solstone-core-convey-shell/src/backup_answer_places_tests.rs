// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What every place says about one recorded backup.
//!
//! Each situation is one journal, written by the code that really writes it and
//! then read by every place in the same run. The table names states and message
//! ids, never the words.

use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use serde_json::{Map, Value, json};
use solstone_core_backup::{
    BackupState, Destination, HostedBinding, backup_answer, clear_backup_config,
    delete_hosted_binding, failing_backup_guide, generate_and_store_keys, get_backup_config,
    read_setup_in_use, record_backup_result, record_verification_result, save_hosted_binding,
    set_backup_paused, set_destination, set_enabled, set_mode, set_recovery_key_confirmed,
};
use solstone_core_cli_copy as copy;
use solstone_core_doctor::context::CheckContext;
use solstone_core_doctor::registry::{self, Battery};
use solstone_core_doctor::vocabulary::{Platform, ReportForm, Status};
use tower::ServiceExt;

/// The pages ask the real clock how old a check is.
static NOW: LazyLock<i64> = LazyLock::new(|| jiff::Timestamp::now().as_second());
const DAY: i64 = 24 * 60 * 60;

/// What the places say. Page and script messages leave out their shared
/// `journal.window.backup.` prefix.
struct Says {
    state: BackupState,
    /// Home's reason for an issue, `quiet` or `unavailable`. The badge follows.
    home: &'static str,
    /// The line Health and the Backup page share, with its tone.
    summary: (&'static str, &'static str),
    /// What the owner can do, under that line. No journal here schedules anything.
    step: &'static str,
    last_backup: &'static str,
    /// The Backup page's row. Health's list differs only when there is none.
    last_check: &'static str,
    /// Offload's own row for the check, once anything was offloaded.
    offload_check: &'static str,
    reconnect: bool,
    export: &'static str,
    /// `doctor`'s status, and what it says of the check that failed or of the
    /// setup or, without either, why.
    doctor: (Status, &'static str),
    notice: &'static str,
}

const NEVER_CHECKED: &str = "copy.management.status.labels.not.yet";
const CHECK_FAILED: &str = "status.check.result.date.known.label:failed";
const CHECK_UNFINISHED: &str = "status.check.unfinished.date.known";
const OFFLOAD_DAMAGED: &str =
    "copy.offload.result.labels.error copy.offload.verification.integrity.failed";
const OFFLOAD_UNFINISHED: &str =
    "copy.offload.result.labels.stalled status.window.explanation.it.ran.out.of.time";
const COMPLETED: (&str, &str) = ("status.last.attempt.completed.date", "neutral");
const FAILED: (&str, &str) = (
    "status.window.explanation.the.latest.recorded.backup.attempt.failed",
    "attention",
);
const FAILED_CHECK: (&str, &str) = (
    "status.window.explanation.the.last.recorded.backup.spot.check",
    "attention",
);
const PARTIAL: (&str, &str) = (
    "status.window.explanation.the.latest.recorded.backup.copy.is",
    "attention",
);
const NO_RESULT: (&str, &str) = (
    "status.window.explanation.backup.is.on.the.latest.attempt",
    "unavailable",
);
const TIMED_OUT: &str = "age.backup.failed.clock status.window.explanation.it.ran.out.of.time";
const REFUSED: &str =
    "age.backup.failed.clock status.window.explanation.the.backup.key.couldn.t.open";

/// A backup that works. Each situation says how it differs.
const WORKING: Says = Says {
    state: BackupState::Working,
    home: "quiet",
    summary: COMPLETED,
    step: "",
    last_backup: "",
    last_check: NEVER_CHECKED,
    offload_check: "",
    reconnect: false,
    export: "healthy",
    doctor: (Status::Ok, "current"),
    notice: "cleared",
};

/// One ordinary failed try.
const ONE_FAILURE: Says = Says {
    state: BackupState::TryFailed,
    summary: FAILED,
    step: "try.by.hand",
    last_backup: TIMED_OUT,
    doctor: (Status::Warn, "current"),
    notice: "none",
    ..WORKING
};

/// A backup that works, and a check that found damage.
const DAMAGED: Says = Says {
    state: BackupState::CheckFailed,
    home: "verification_failed",
    summary: FAILED_CHECK,
    step: "leave.damaged",
    last_check: CHECK_FAILED,
    export: "unconfirmed",
    doctor: (Status::Warn, "damage"),
    ..WORKING
};

/// The latest try was at a setup since replaced.
const MOVED: Says = Says {
    state: BackupState::EarlierSetup,
    summary: ("status.attempt.earlier.setup", "neutral"),
    doctor: (Status::Skip, "superseded"),
    notice: "none",
    ..WORKING
};

fn own_storage(journal: &Path, repository: &str) {
    set_destination(
        journal,
        &Destination {
            repository: repository.into(),
            backend: "s3".into(),
            credentials: Map::new(),
        },
    )
    .unwrap();
    turn_on(journal);
}

fn hosted(journal: &Path) {
    set_mode(journal, "operated").unwrap();
    save_hosted_binding(
        journal,
        &HostedBinding {
            broker_endpoint: "http://127.0.0.1:9".into(),
            account_id: "account".into(),
            instance_id: "instance".into(),
            bucket: "bucket".into(),
            prefix: "owner/prefix".into(),
            broker_token: "token".into(),
        },
    )
    .unwrap();
    turn_on(journal);
}

fn turn_on(journal: &Path) {
    generate_and_store_keys(journal).unwrap();
    set_recovery_key_confirmed(journal, true).unwrap();
    set_enabled(journal, true).unwrap();
}

fn setup(journal: &Path) -> Option<String> {
    read_setup_in_use(journal, &get_backup_config(journal).unwrap()).fingerprint
}

fn attempt_at(journal: &Path, time: i64, reason: Option<&str>, setup: Option<&str>) {
    let status = match reason {
        None | Some("incomplete") => "ok",
        Some("binding_superseded") => "cleared_superseded",
        Some(_) => "error",
    };
    record_backup_result(
        journal,
        status,
        json!(time),
        if status == "ok" {
            json!("copy")
        } else {
            Value::Null
        },
        reason.map_or(Value::Null, Value::from),
        None,
        setup,
    )
    .unwrap();
}

/// A try at the setup in use, which failed for `reason` or worked.
fn attempt(journal: &Path, reason: Option<&str>) {
    attempt_at(journal, *NOW, reason, setup(journal).as_deref());
}

/// A check at the storage in use, which passed or failed for `reason`.
fn check_at(journal: &Path, time: i64, reason: Option<&str>) {
    let storage = read_setup_in_use(journal, &get_backup_config(journal).unwrap()).storage;
    check_recorded(journal, time, reason, storage.as_deref());
}

fn check(journal: &Path, reason: &str) {
    check_at(journal, *NOW, Some(reason));
}

fn check_recorded(journal: &Path, time: i64, reason: Option<&str>, storage: Option<&str>) {
    record_verification_result(
        journal,
        if reason.is_some() { "error" } else { "ok" },
        json!(time),
        json!(reason),
        json!("1/52"),
        storage,
    )
    .unwrap();
}

/// A check that passed longer ago than offload would wait, and one since that
/// couldn't finish.
fn check_overdue(journal: &Path) {
    check_at(journal, *NOW - 15 * DAY, None);
    check(journal, "timeout");
}

fn write(journal: &Path, change: impl FnOnce(&mut Value)) {
    let file = journal.join("config/journal.json");
    let mut config: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    change(&mut config["backup"]);
    std::fs::write(&file, config.to_string()).unwrap();
}

/// Some recordings are only in the backup.
fn offloaded(journal: &Path) {
    write(journal, |backup| {
        backup["last_offload"] = json!({"status": "ok", "time": *NOW, "last_marked_time": *NOW});
    });
    let ledger = journal.join("health/offload/20260801.jsonl");
    std::fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    let line = json!({
        "event_kind": "offload", "time": 1785628800, "day": "20260801", "stream": "mic",
        "segment": "080000_60", "snapshot_id": "0123abcd",
        "files": [{"name": "audio.flac", "bytes": 2_000_000, "sha256": "a".repeat(64)}],
    });
    std::fs::write(ledger, format!("{line}\n")).unwrap();
}

/// Another copy of this journal took hosted backup over: a try clears the
/// setup and says so, naming the setup it cleared.
fn taken_over(journal: &Path) {
    hosted(journal);
    let ended = setup(journal);
    clear_backup_config(journal).unwrap();
    delete_hosted_binding(journal).unwrap();
    attempt_at(journal, *NOW, Some("binding_superseded"), ended.as_deref());
}

type Situation = (&'static str, fn(&Path), Says);

fn situations() -> Vec<Situation> {
    use BackupState::*;
    vec![
        (
            "working",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
            },
            WORKING,
        ),
        (
            "one failed try",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("timeout"));
            },
            ONE_FAILURE,
        ),
        (
            "failing for a while",
            |j| {
                own_storage(j, "s3:here");
                for time in [*NOW - 2 * DAY, *NOW - DAY, *NOW] {
                    attempt_at(j, time, Some("timeout"), setup(j).as_deref());
                }
            },
            Says {
                step: "stay.online",
                state: FailingForAWhile,
                home: "timeout",
                export: "unreachable",
                notice: "raised",
                ..ONE_FAILURE
            },
        ),
        (
            "wrong key",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("auth_failed"));
            },
            Says {
                step: "key.is.kept",
                state: NeedsOwner,
                home: "auth_failed",
                last_backup: REFUSED,
                export: "unreachable",
                ..ONE_FAILURE
            },
        ),
        (
            "partly copied",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("incomplete"));
            },
            Says {
                step: "try.by.hand",
                state: PartlyCopied,
                summary: PARTIAL,
                doctor: (Status::Warn, "current"),
                ..WORKING
            },
        ),
        (
            "the check found damage",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check(j, "integrity_failed");
            },
            DAMAGED,
        ),
        (
            "the check couldn't open the backup",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check(j, "auth_failed");
            },
            Says {
                step: "key.is.kept",
                doctor: (Status::Warn, "refused"),
                ..DAMAGED
            },
        ),
        (
            "the check found no backup",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check(j, "repo_missing");
            },
            Says {
                step: "find.storage",
                doctor: (Status::Warn, "missing"),
                ..DAMAGED
            },
        ),
        (
            "damage recorded before a check named its storage",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check_recorded(j, *NOW, Some("integrity_failed"), None);
            },
            Says {
                step: "get.help",
                doctor: (Status::Warn, "unrecorded"),
                ..DAMAGED
            },
        ),
        (
            "the check couldn't finish",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check(j, "timeout");
                offloaded(j);
            },
            Says {
                last_check: CHECK_UNFINISHED,
                offload_check: OFFLOAD_UNFINISHED,
                ..WORKING
            },
        ),
        (
            "no check could finish for 15 days",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check_overdue(j);
            },
            Says {
                step: "check.cannot.finish",
                state: CheckOverdue,
                home: "verification_failed",
                summary: FAILED_CHECK,
                last_check: CHECK_UNFINISHED,
                ..WORKING
            },
        ),
        (
            "an unfinished check and a failed try",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("timeout"));
                check(j, "timeout");
            },
            Says {
                last_check: CHECK_UNFINISHED,
                ..ONE_FAILURE
            },
        ),
        (
            "no check could finish for 15 days, and a failed try",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("timeout"));
                check_overdue(j);
            },
            Says {
                home: "verification_failed",
                last_check: CHECK_UNFINISHED,
                ..ONE_FAILURE
            },
        ),
        (
            "failed at storage since replaced",
            |j| {
                own_storage(j, "s3:before");
                attempt(j, Some("auth_failed"));
                own_storage(j, "s3:here");
            },
            MOVED,
        ),
        (
            "damage at storage since replaced",
            |j| {
                own_storage(j, "s3:before");
                attempt(j, None);
                check(j, "integrity_failed");
                own_storage(j, "s3:here");
            },
            MOVED,
        ),
        (
            "damage at storage since replaced, which has offloaded recordings",
            |j| {
                own_storage(j, "s3:before");
                attempt(j, None);
                check(j, "integrity_failed");
                offloaded(j);
                own_storage(j, "s3:here");
            },
            Says {
                step: "leave.replaced.storage",
                offload_check: OFFLOAD_DAMAGED,
                doctor: (Status::Warn, "damage elsewhere"),
                notice: "none",
                ..DAMAGED
            },
        ),
        (
            "damage at the old storage, working at the new",
            |j| {
                own_storage(j, "s3:before");
                check(j, "integrity_failed");
                own_storage(j, "s3:here");
                attempt(j, None);
            },
            WORKING,
        ),
        (
            "damage at the old storage, which has offloaded recordings, working at the new",
            |j| {
                own_storage(j, "s3:before");
                check(j, "integrity_failed");
                offloaded(j);
                own_storage(j, "s3:here");
                attempt(j, None);
            },
            Says {
                step: "leave.replaced.storage",
                offload_check: OFFLOAD_DAMAGED,
                doctor: (Status::Warn, "damage elsewhere"),
                ..DAMAGED
            },
        ),
        (
            "the check couldn't finish at storage since replaced",
            |j| {
                own_storage(j, "s3:before");
                attempt(j, None);
                check_overdue(j);
                own_storage(j, "s3:here");
            },
            MOVED,
        ),
        (
            "failed with no setup on record",
            |j| {
                own_storage(j, "s3:here");
                attempt_at(j, *NOW, Some("auth_failed"), None);
            },
            Says {
                state: TryFailedSomewhere,
                last_backup: REFUSED,
                export: "unreachable",
                doctor: (Status::Skip, "unbound"),
                ..ONE_FAILURE
            },
        ),
        (
            "on, never ran",
            |j| own_storage(j, "s3:here"),
            Says {
                state: NeverRan,
                summary: NO_RESULT,
                last_backup: "copy.status.last.backup.never.run",
                doctor: (Status::Skip, "no attempt"),
                notice: "none",
                ..WORKING
            },
        ),
        (
            "paused, over a wrong key and damage",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("auth_failed"));
                check(j, "integrity_failed");
                set_backup_paused(j, Some(*NOW)).unwrap();
            },
            Says {
                state: Paused,
                summary: ("status.paused.on.date", "neutral"),
                last_backup: REFUSED,
                last_check: CHECK_FAILED,
                export: "paused",
                doctor: (Status::Skip, "history only"),
                notice: "ended",
                ..WORKING
            },
        ),
        (
            "off",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                clear_backup_config(j).unwrap();
            },
            Says {
                state: Off,
                summary: ("status.backup.off", "neutral"),
                last_backup: "copy.status.last.backup.never.run",
                export: "not_configured",
                doctor: (Status::Skip, "off"),
                notice: "none",
                ..WORKING
            },
        ),
        (
            "taken over by another copy",
            taken_over,
            Says {
                step: "moved.computer",
                state: TakenOver,
                home: "cleared_superseded",
                summary: ("status.backup.off.superseded", "attention"),
                last_backup: "copy.management.status.labels.backup.attempt.unknown",
                export: "unconfirmed",
                doctor: (Status::Warn, "taken over"),
                notice: "none",
                ..WORKING
            },
        ),
        (
            "taken over, then set up again",
            |j| {
                taken_over(j);
                own_storage(j, "s3:here");
            },
            Says {
                last_backup: "copy.management.status.labels.backup.attempt.unknown",
                doctor: (Status::Skip, "no attempt"),
                ..MOVED
            },
        ),
        (
            "hosted, working",
            |j| {
                hosted(j);
                attempt(j, None);
            },
            WORKING,
        ),
        (
            "hosted, one failed try",
            |j| {
                hosted(j);
                attempt(j, Some("timeout"));
            },
            Says {
                reconnect: true,
                ..ONE_FAILURE
            },
        ),
        (
            "hosted, its saved link gone",
            |j| {
                hosted(j);
                attempt(j, None);
                delete_hosted_binding(j).unwrap();
            },
            Says {
                state: PartUnreadable,
                reconnect: true,
                export: "unconfirmed",
                doctor: (Status::Warn, "unknown"),
                notice: "none",
                ..WORKING
            },
        ),
        (
            "damage and a failed try",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("timeout"));
                check(j, "integrity_failed");
            },
            Says {
                last_backup: TIMED_OUT,
                notice: "none",
                ..DAMAGED
            },
        ),
        (
            "damage and a partial copy",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("incomplete"));
                check(j, "integrity_failed");
            },
            Says { ..DAMAGED },
        ),
        (
            "a pause that can't be read",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                write(j, |backup| backup["paused_at"] = json!("yesterday"));
            },
            Says {
                state: PartUnreadable,
                export: "unconfirmed",
                doctor: (Status::Warn, "invalid pause"),
                ..WORKING
            },
        ),
        (
            "a result that can't be read",
            |j| {
                own_storage(j, "s3:here");
                write(j, |backup| {
                    backup["last_backup"] = json!({"status": "later"})
                });
            },
            Says {
                step: "try.by.hand",
                state: CannotTell,
                home: "unavailable",
                summary: NO_RESULT,
                last_backup: "copy.management.status.labels.backup.attempt.unknown",
                export: "unconfirmed",
                doctor: (Status::Warn, "history only"),
                notice: "none",
                ..WORKING
            },
        ),
    ]
}

async fn read(journal: &Path, route: &str) -> Option<Value> {
    let response = solstone_core_backup_web::routes(journal.to_path_buf())
        .oneshot(Request::get(route).body(Body::empty()).unwrap())
        .await
        .unwrap();
    if !response.status().is_success() {
        return None;
    }
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Some(serde_json::from_slice(&body).unwrap())
}

/// One page's own script and markup harness, given what the journal sent.
fn page(name: &str, statuses: &[Value]) -> Vec<Value> {
    let page = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join(format!("solstone-core-{name}-web"));
    let folder = tempfile::tempdir().unwrap();
    let recorded = folder.path().join("statuses.json");
    std::fs::write(&recorded, serde_json::to_vec(statuses).unwrap()).unwrap();
    let output = Command::new("node")
        .arg(page.join(format!("tests/{name}_web_dom.js")))
        .arg(&page)
        .env("BACKUP_RECORDED_STATUSES", &recorded)
        .output()
        .expect("node runs the page's scripts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

/// A step in Health's words.
fn on_a_page(step: &str) -> String {
    crate::window_catalog::text(
        copy::cli_locale(),
        &format!("journal.window.backup.status.step.{step}"),
    )
}

const FAILING_BACKUP_GUIDE: &str =
    "https://support.solstone.app/kb/when-encrypted-backup-keeps-failing";

/// The step and guide presence the terminal's status gives, and what they should be.
fn in_the_terminal(journal: &Path, step: &str, expect_guide: bool) -> (Value, Value) {
    let ran = solstone_core_backup_cli::run_cli(&["status".into()], journal);
    let (stdout, stderr, _) = ran.output();
    let status: Value = serde_json::from_str(stdout).unwrap_or_else(|_| panic!("{stderr}"));
    let own = ["try.by.hand", "check.storage", "find.storage", "link.again"];
    let words = if step.is_empty() {
        Value::Null
    } else if own.contains(&step) {
        copy::text(&format!("journal.cli.backup.step.{step}")).into()
    } else {
        on_a_page(step).into()
    };
    if expect_guide {
        assert_eq!(
            status["next"].get("guide"),
            Some(&json!(FAILING_BACKUP_GUIDE)),
            "terminal status guide: {}",
            status["next"]
        );
    } else if status["next"].is_object() {
        assert!(
            status["next"].get("guide").is_none(),
            "terminal status must omit guide: {}",
            status["next"]
        );
    }
    (status["next"]["step"].clone(), words)
}

fn home(journal: &Path) -> String {
    let deps = solstone_core_backup_web::BackupWebDeps::new(journal.to_path_buf());
    let observation = solstone_core_backup_web::home_backup_observation(&deps);
    if observation["available"] != true {
        "unavailable".into()
    } else if observation["issue"] == true {
        observation["reason"].as_str().unwrap().into()
    } else {
        "quiet".into()
    }
}

fn badge_issues(journal: &Path) -> u64 {
    let deps = solstone_core_backup_web::BackupWebDeps::new(journal.to_path_buf());
    let now = jiff::Timestamp::from_second(*NOW).unwrap();
    let badges = crate::badges::badges_payload_at(journal, &deps, None, "en", false, now);
    badges["home"]["issues"].as_u64().unwrap()
}

fn doctor(journal: &Path) -> (Status, &'static str) {
    let home = journal.join("home");
    let context = CheckContext {
        report_form: ReportForm::Structured,
        install_bin_dir: home.join("bin"),
        home_dir: home,
        journal_path: journal.to_path_buf(),
        callosum_socket_path: journal.join("health/callosum.sock"),
        platform: Platform::Linux,
        now: jiff::Timestamp::from_second(*NOW).unwrap(),
        host_arch: "x86_64".into(),
        hostname: "test-host".into(),
        checkout_root: None,
        payload_root: None,
        port: 5015,
        service_status_timeout: Duration::from_millis(10),
        service_status_command_override: None,
        parakeet_server_probe_override: None,
        speakers_analyze_resolvers: None,
        vad_runtime_probe: None,
        free_space_bytes_override: None,
        journal_disk_status_probe: None,
        windows_service_probe: None,
    };
    let entry = registry::lookup(Battery::Journal, "backup_status").unwrap();
    let result = (entry.runner)(&context, entry.check).unwrap();
    let said = |id: &str| copy::text(&format!("journal.cli.doctor.backup.{id}"));
    let setup = |word: &str| {
        copy::display(
            "journal.cli.doctor.backup.association",
            [("association", &word)],
        )
    };
    // The date is the one part of these lines a test can't name.
    let check = |id: &str, found: &str| {
        let line = copy::display(
            &format!("journal.cli.doctor.backup.{id}"),
            [("found", &found), ("date", &"{date}")],
        );
        let (before, after) = line.split_once("{date}").unwrap();
        result.detail.starts_with(before) && result.detail.ends_with(after)
    };
    let setups = ["current", "superseded", "unbound", "unknown", "invalid"];
    let word = if check("check.failed.elsewhere", "damage") {
        "damage elsewhere"
    } else if let Some(found) = ["damage", "refused", "missing", "unrecorded"]
        .into_iter()
        .find(|found| check("check.failed", found))
    {
        found
    } else if let Some(word) = setups
        .into_iter()
        .find(|word| result.detail.contains(&setup(word)))
    {
        word
    } else {
        [
            ("status.off", "off"),
            ("status.taken.over", "taken over"),
            ("status.no.attempt", "no attempt"),
            ("status.invalid.switch", "invalid switch"),
            ("status.invalid.pause", "invalid pause"),
        ]
        .into_iter()
        .find(|(id, _)| result.detail == said(id))
        .map_or("history only", |(_, word)| word)
    };
    (result.status, word)
}

fn notice(journal: &Path) -> &'static str {
    match solstone_core_backup_runtime::owner_notice::lines(journal).as_slice() {
        [] => "none",
        [line] if line["event"] == "raise" => "raised",
        [line] if line.get("message").is_some() => "cleared",
        [_] => "ended",
        lines => panic!("one journal, {} notices", lines.len()),
    }
}

#[tokio::test]
async fn every_place_reads_the_same_recorded_backup() {
    let mut journals = Vec::new();
    let mut statuses = Vec::new();
    let nothing_set_up = badge_issues(tempfile::tempdir().unwrap().path());
    for (name, write, says) in situations() {
        let journal = tempfile::tempdir().unwrap();
        write(journal.path());
        statuses.push(json!({
            "status": read(journal.path(), "/app/backup/status").await.expect(name),
            "offload": read(journal.path(), "/app/backup/offload/status").await.expect(name),
        }));
        journals.push((name, journal, says));
    }
    let pages = page("backup", &statuses);
    let health = page("health", &statuses);
    assert_eq!(
        (pages.len(), health.len()),
        (journals.len(), journals.len())
    );
    for (((name, journal, says), page), health) in journals.iter().zip(pages).zip(health) {
        let journal = journal.path();
        let config = get_backup_config(journal).unwrap();
        let answer = backup_answer(&config, &read_setup_in_use(journal, &config), *NOW);
        assert_eq!(answer.state, says.state, "{name}: the shared answer");
        assert_eq!(home(journal), says.home, "{name}: Home");
        // A status Home can't read is a note there, not something to deal with.
        assert_eq!(
            badge_issues(journal) - nothing_set_up,
            u64::from(!["quiet", "unavailable"].contains(&says.home)),
            "{name}: the badge"
        );
        let expect_guide = failing_backup_guide(answer.summary);
        assert_eq!(
            page,
            json!({
                "summary": says.summary.0,
                "tone": says.summary.1,
                "step": says.step,
                "last_backup": says.last_backup,
                "last_check": says.last_check,
                "health_last_check": says.last_check,
                "offload_last_check": says.offload_check,
                "reconnect": says.reconnect,
                "guide": expect_guide,
            }),
            "{name}: Health and the Backup page"
        );
        let step = match says.step {
            "" => String::new(),
            step => on_a_page(step),
        };
        // Health says why in front of the step, and agrees on the failing-backup guide link.
        let health_step = health["step"].as_str().unwrap();
        assert!(
            health_step.ends_with(&step),
            "{name}: Health's step: {health_step}"
        );
        assert_eq!(
            health_step.is_empty(),
            step.is_empty(),
            "{name}: {health_step}"
        );
        assert_eq!(
            health["guide"],
            json!(expect_guide),
            "{name}: Health's failing-backup guide"
        );
        let (said, step) = in_the_terminal(journal, says.step, expect_guide);
        assert_eq!(said, step, "{name}: the terminal's step");
        assert_eq!(
            crate::export::backup_form(journal, *NOW),
            says.export,
            "{name}: Export"
        );
        assert_eq!(doctor(journal), says.doctor, "{name}: doctor");
        assert_eq!(notice(journal), says.notice, "{name}: the notification");
    }
}

#[tokio::test]
async fn settings_that_cannot_be_read_are_never_taken_for_a_choice() {
    let journal = tempfile::tempdir().unwrap();
    own_storage(journal.path(), "s3:here");
    attempt(journal.path(), None);
    write(journal.path(), |backup| backup["enabled"] = json!("yes"));

    assert_eq!(read(journal.path(), "/app/backup/status").await, None);
    assert_eq!(home(journal.path()), "unavailable");
    assert_eq!(doctor(journal.path()), (Status::Warn, "invalid switch"));
    assert_eq!(
        crate::export::backup_form(journal.path(), *NOW),
        "unconfirmed"
    );
    // The notification reads the settings as backup itself does, which takes a
    // switch it can't read for off.
    assert_eq!(notice(journal.path()), "ended");
}

#[tokio::test]
async fn settings_that_are_not_json_leave_only_a_status_to_show() {
    let journal = tempfile::tempdir().unwrap();
    own_storage(journal.path(), "s3:here");
    let settings = journal.path().join("config/journal.json");
    std::fs::write(&settings, r#"{"backup": {"daily_key": "SYNTHETIC-KEY""#).unwrap();

    // The sign-in check answers before Backup can, so both are asked.
    let backup = || solstone_core_backup_web::routes(journal.path().to_path_buf());
    let checked = crate::session_gate::apply_layer(backup(), journal.path().to_path_buf());
    for routes in [checked, backup()] {
        let request = Request::get("/app/backup/status").body(Body::empty());
        let response = routes.oneshot(request.unwrap()).await.unwrap();
        assert!(response.status().is_server_error());
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert!(!String::from_utf8_lossy(&body).contains("SYNTHETIC"));
    }
}
