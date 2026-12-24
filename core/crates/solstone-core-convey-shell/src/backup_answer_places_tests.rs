// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What every place says about one recorded backup.
//!
//! Each situation is one journal, written by the code that really writes it and
//! then read by every place in the same run. The table names states and message
//! ids, never the words.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use serde_json::{Map, Value, json};
use solstone_core_backup::{
    BackupState, Destination, HostedBinding, backup_answer, clear_backup_config,
    current_backup_setup, delete_hosted_binding, generate_and_store_keys, get_backup_config,
    record_backup_result, record_verification_result, save_hosted_binding, set_backup_paused,
    set_destination, set_enabled, set_mode, set_recovery_key_confirmed,
};
use solstone_core_cli_copy as copy;
use solstone_core_doctor::context::CheckContext;
use solstone_core_doctor::registry::{self, Battery};
use solstone_core_doctor::vocabulary::{Platform, ReportForm, Status};
use tower::ServiceExt;

const NOW: i64 = 1_770_000_000;
const DAY: i64 = 24 * 60 * 60;

/// What the places say. Page and script messages leave out their shared
/// `journal.window.backup.` prefix.
struct Says {
    state: BackupState,
    /// Home's reason for an issue, `quiet` or `unavailable`. The badge follows.
    home: &'static str,
    /// The line Health and the Backup page share, with its tone.
    summary: (&'static str, &'static str),
    last_backup: &'static str,
    last_check: &'static str,
    reconnect: bool,
    export: &'static str,
    /// `doctor`'s status, and what it says of the setup or, without one, why.
    doctor: (Status, &'static str),
    notice: &'static str,
}

const NEVER_CHECKED: &str = "copy.management.status.labels.not.yet";
const CHECK_FAILED: &str = "status.check.result.date.known.label:failed";
const COPIED: &str = "age.elapsed.clock";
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
const COPIED_IN_PART: &str =
    "age.elapsed.clock status.window.explanation.some.of.your.journal.couldn.t";

/// A backup that works. Each situation says how it differs.
const WORKING: Says = Says {
    state: BackupState::Working,
    home: "quiet",
    summary: COMPLETED,
    last_backup: COPIED,
    last_check: NEVER_CHECKED,
    reconnect: false,
    export: "healthy",
    doctor: (Status::Ok, "current"),
    notice: "cleared",
};

/// One ordinary failed try.
const ONE_FAILURE: Says = Says {
    state: BackupState::TryFailed,
    summary: FAILED,
    last_backup: TIMED_OUT,
    export: "unreachable",
    doctor: (Status::Warn, "current"),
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
    current_backup_setup(journal, &get_backup_config(journal).unwrap())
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
    attempt_at(journal, NOW, reason, setup(journal).as_deref());
}

fn check_failed(journal: &Path, reason: &str) {
    record_verification_result(
        journal,
        "error",
        json!(NOW),
        json!(reason),
        Value::Null,
        None,
    )
    .unwrap();
}

/// Another copy of this journal took hosted backup over: a try clears the
/// setup and says so, naming the setup it cleared.
fn taken_over(journal: &Path) {
    hosted(journal);
    let ended = setup(journal);
    clear_backup_config(journal).unwrap();
    delete_hosted_binding(journal).unwrap();
    attempt_at(journal, NOW, Some("binding_superseded"), ended.as_deref());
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
                for time in [NOW - 2 * DAY, NOW - DAY, NOW] {
                    attempt_at(j, time, Some("timeout"), setup(j).as_deref());
                }
            },
            Says {
                state: FailingForAWhile,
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
                state: NeedsOwner,
                home: "auth_failed",
                last_backup: REFUSED,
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
                state: PartlyCopied,
                summary: PARTIAL,
                last_backup: COPIED_IN_PART,
                doctor: (Status::Warn, "current"),
                ..WORKING
            },
        ),
        (
            "the check found damage",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check_failed(j, "integrity_failed");
            },
            Says {
                state: CheckFailed,
                home: "verification_failed",
                summary: FAILED_CHECK,
                last_check: CHECK_FAILED,
                ..WORKING
            },
        ),
        (
            "the check couldn't finish",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, None);
                check_failed(j, "timeout");
            },
            Says {
                state: CheckUnfinished,
                home: "verification_failed",
                summary: FAILED_CHECK,
                last_check: CHECK_FAILED,
                ..WORKING
            },
        ),
        (
            "failed at storage since replaced",
            |j| {
                own_storage(j, "s3:before");
                attempt(j, Some("auth_failed"));
                own_storage(j, "s3:here");
            },
            Says {
                state: EarlierSetup,
                summary: ("status.attempt.earlier.setup", "neutral"),
                last_backup: REFUSED,
                doctor: (Status::Skip, "superseded"),
                ..ONE_FAILURE
            },
        ),
        (
            "failed with no setup on record",
            |j| {
                own_storage(j, "s3:here");
                attempt_at(j, NOW, Some("auth_failed"), None);
            },
            Says {
                state: TryFailedSomewhere,
                last_backup: REFUSED,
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
            "paused",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("auth_failed"));
                set_backup_paused(j, Some(NOW)).unwrap();
            },
            Says {
                state: Paused,
                summary: ("status.paused.on.date", "neutral"),
                last_backup: REFUSED,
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
                state: TakenOver,
                home: "cleared_superseded",
                summary: ("status.backup.off.superseded", "attention"),
                last_backup: "copy.management.status.labels.backup.attempt.unknown",
                export: "not_configured",
                doctor: (Status::Skip, "off"),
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
                state: NeverRan,
                summary: ("status.attempt.earlier.setup", "neutral"),
                last_backup: "copy.management.status.labels.backup.attempt.unknown",
                doctor: (Status::Warn, "history only"),
                notice: "none",
                ..WORKING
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
                state: CannotTell,
                reconnect: true,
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
                check_failed(j, "integrity_failed");
            },
            Says {
                state: CheckFailed,
                home: "verification_failed",
                last_check: CHECK_FAILED,
                ..ONE_FAILURE
            },
        ),
        (
            "damage and a partial copy",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("incomplete"));
                check_failed(j, "integrity_failed");
            },
            Says {
                state: CheckFailed,
                home: "verification_failed",
                summary: PARTIAL,
                last_backup: COPIED_IN_PART,
                last_check: CHECK_FAILED,
                doctor: (Status::Warn, "current"),
                ..WORKING
            },
        ),
        (
            "an unfinished check and a failed try",
            |j| {
                own_storage(j, "s3:here");
                attempt(j, Some("timeout"));
                check_failed(j, "timeout");
            },
            Says {
                home: "verification_failed",
                last_check: CHECK_FAILED,
                ..ONE_FAILURE
            },
        ),
    ]
}

async fn status(journal: &Path) -> Option<Value> {
    let response = solstone_core_backup_web::routes(journal.to_path_buf())
        .oneshot(
            Request::get("/app/backup/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    if !response.status().is_success() {
        return None;
    }
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    Some(serde_json::from_slice(&body).unwrap())
}

/// The Backup page's own script and markup harness, asked by message id.
fn pages(statuses: &[Value]) -> Vec<Value> {
    let page = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("solstone-core-backup-web");
    let folder = tempfile::tempdir().unwrap();
    let recorded = folder.path().join("statuses.json");
    std::fs::write(&recorded, serde_json::to_vec(statuses).unwrap()).unwrap();
    let output = Command::new("node")
        .arg(page.join("tests/backup_web_dom.js"))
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
    let now = jiff::Timestamp::from_second(NOW).unwrap();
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
        now: jiff::Timestamp::from_second(NOW).unwrap(),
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
        windows_service_probe: None,
    };
    let entry = registry::lookup(Battery::Journal, "backup_status").unwrap();
    let result = (entry.runner)(&context).unwrap();
    let said = |id: &str| copy::text(&format!("journal.cli.doctor.backup.{id}"));
    let setup = |word: &str| {
        copy::display(
            "journal.cli.doctor.backup.association",
            [("association", &word)],
        )
    };
    let word = ["current", "superseded", "unbound", "unknown", "invalid"]
        .into_iter()
        .find(|word| result.detail.contains(&setup(word)))
        .or_else(|| (result.detail == said("status.off")).then_some("off"))
        .or_else(|| (result.detail == said("status.no.attempt")).then_some("no attempt"))
        .or_else(|| (result.detail == said("status.invalid.switch")).then_some("invalid switch"))
        .unwrap_or("history only");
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
        statuses.push(status(journal.path()).await.expect(name));
        journals.push((name, journal, says));
    }
    let pages = pages(&statuses);
    assert_eq!(pages.len(), journals.len());
    for ((name, journal, says), page) in journals.iter().zip(pages) {
        let journal = journal.path();
        let config = get_backup_config(journal).unwrap();
        let answer = backup_answer(&config, setup(journal).as_deref());
        assert_eq!(answer.state, says.state, "{name}: the shared answer");
        assert_eq!(home(journal), says.home, "{name}: Home");
        assert_eq!(
            badge_issues(journal) - nothing_set_up,
            u64::from(says.home != "quiet"),
            "{name}: the badge"
        );
        assert_eq!(
            page,
            json!({
                "summary": says.summary.0,
                "tone": says.summary.1,
                "last_backup": says.last_backup,
                "last_check": says.last_check,
                "reconnect": says.reconnect,
            }),
            "{name}: Health and the Backup page"
        );
        assert_eq!(
            crate::export::read_backup_summary(journal)["state"],
            says.export,
            "{name}: Export"
        );
        assert_eq!(doctor(journal), says.doctor, "{name}: doctor");
        assert_eq!(notice(journal), says.notice, "{name}: the notification");
    }
}

#[tokio::test]
async fn settings_that_cannot_be_read_are_never_taken_for_a_choice_by_a_page() {
    let journal = tempfile::tempdir().unwrap();
    own_storage(journal.path(), "s3:here");
    attempt(journal.path(), None);
    let file = journal.path().join("config/journal.json");
    let mut config: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    config["backup"]["enabled"] = json!("yes");
    std::fs::write(&file, config.to_string()).unwrap();

    assert_eq!(status(journal.path()).await, None);
    assert_eq!(home(journal.path()), "unavailable");
    assert_eq!(doctor(journal.path()), (Status::Warn, "invalid switch"));
    // Export and the notification read the same settings as backup itself,
    // which takes a switch it can't read for off.
    assert_eq!(
        crate::export::read_backup_summary(journal.path())["state"],
        "not_configured"
    );
    assert_eq!(notice(journal.path()), "ended");
}
