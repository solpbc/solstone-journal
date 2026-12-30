// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What went wrong with backup and what to do about it, in the terminal's words.

use std::path::Path;

use serde_json::{Value, json};
use solstone_core_backup::{
    BackupAnswer, BackupError, BackupState, LatestTry, Step, backup_answer, failing_backup_guide,
    get_backup_config, read_setup_in_use,
};
use solstone_core_backup_runtime::BackupResult;
use solstone_core_backup_runtime::next_step::{NextStep, next_step, next_step_after_try};
use solstone_core_backup_runtime::schedule::scheduled;
use solstone_core_cli_copy as copy;
use solstone_core_offload::restore::RestoreStep;
use solstone_core_retention::restore_intent::set_aside_here;
use solstone_core_window_catalog as window;

use super::error_copy::tool_guidance;
use super::{BackupFailure, backup_failure};

const SUPPORT: &str = "https://support.solstone.app/";
const FAILING_BACKUP_GUIDE: &str =
    "https://support.solstone.app/kb/when-encrypted-backup-keeps-failing";

/// `next` in `status`: the reason, the step and where to get help, or null when
/// nothing is wrong. What the tool said is in the result beside it.
pub(super) fn for_status(journal: &Path, executable: &Path) -> Result<Value, BackupError> {
    let config = get_backup_config(journal)?;
    let answer = answer(journal, &config);
    let next = next_step(&config, &answer, scheduled(journal), Some(executable));
    Ok(next.map_or(Value::Null, |next| {
        let mut value = json!({
            "reason": next.way_out.reason.map(reason_text),
            "step": step_text(&next),
            "help": SUPPORT,
        });
        if failing_backup_guide(answer.summary) {
            value["guide"] = json!(FAILING_BACKUP_GUIDE);
        }
        value
    }))
}

/// Under a status that couldn't be read, so there is nothing to choose a step by.
pub(super) fn unread() -> String {
    ["if.this.stays", "support"]
        .map(|line| copy::text(&format!("journal.cli.backup.step.{line}")) + "\n")
        .concat()
}

/// Under the one line a run ends with, when it failed or copied only a part.
/// By this run's own result, whatever else is on record.
pub(super) fn after_run(
    journal: &Path,
    executable: Option<&Path>,
    result: &BackupResult,
) -> String {
    let reason = result.error_reason.as_deref();
    let fine = matches!(result.status.as_str(), "ok" | "skipped");
    if fine && reason != Some("incomplete") {
        return String::new();
    }
    let (step, has_guide) = match get_backup_config(journal)
        .ok()
        // A run that couldn't save its result left an older one there.
        .filter(|config| config["last_backup"]["error_reason"].as_str() == reason)
        .and_then(|config| {
            let answer = answer(journal, &config);
            let eligible = answer.state == BackupState::TakenOver
                || matches!(answer.latest, LatestTry::Failed { .. } | LatestTry::Partial);
            next_step_after_try(&config, &answer, scheduled(journal), executable)
                .map(|next| (step_text(&next), eligible))
        }) {
        Some((step, eligible)) => (step, eligible),
        None => (Some(sentence(Step::GetHelp)), false),
    };
    let guide = has_guide.then(|| copy::text("journal.cli.backup.step.guide"));
    let help = copy::text("journal.cli.backup.step.support");
    [result.error_text.clone(), step, guide, Some(help)]
        .into_iter()
        .flatten()
        .map(|line| line + "\n")
        .collect()
}

/// What to do about a bring-back that stopped, in the page's words.
pub(super) fn restore_step_text(step: RestoreStep) -> String {
    let name = match step {
        RestoreStep::Again => "offload.restore.step.again",
        RestoreStep::Conflict => "offload.restore.step.conflict",
        RestoreStep::GetHelp => "status.step.get.help",
        RestoreStep::Keep => "offload.restore.step.keep",
        RestoreStep::Online => "offload.restore.step.online",
        RestoreStep::Portal => "offload.restore.step.portal",
        RestoreStep::Space => "offload.restore.step.space",
    };
    window::text(copy::cli_locale(), &format!("journal.window.backup.{name}"))
}

/// What a restore of the whole journal left for its owner to settle, as the
/// backup page says it: files it set aside, and files that didn't come back with
/// nothing to say why.
pub(super) fn left_by_a_restore(journal: &Path) -> String {
    let files = |name: &str, count: usize| {
        let quantity = window::Value::Cardinal(i64::try_from(count).unwrap_or(i64::MAX));
        let shown = count.to_string();
        let mut arguments = vec![("files_quantity", quantity)];
        // The sentences after the first don't say the number again.
        if !name.contains('.') {
            arguments.push(("files", window::Value::String(&shown)));
        }
        let id = format!("journal.window.backup.restored.{name}");
        window::render(copy::cli_locale(), &id, &arguments)
    };
    let mut lines = Vec::new();
    // Where it can't look, `journal doctor` names the folder.
    let aside = set_aside_here(journal).unwrap_or_default();
    if !aside.is_empty() {
        let said = ["aside", "aside.stored", "aside.step"].map(|name| files(name, aside.len()));
        lines.push(said.join(" "));
        lines.extend(aside);
    }
    let backup = get_backup_config(journal).unwrap_or_default();
    let untold = backup
        .get("last_restore")
        .map_or(&Value::Null, |last| &last["files_untold"]);
    if untold.is_object() {
        lines.push(match untold["files"].as_u64() {
            Some(count @ 1..) => files("untold", usize::try_from(count).unwrap_or(usize::MAX)),
            _ => window::text(
                copy::cli_locale(),
                "journal.window.backup.restored.untold.unknown",
            ),
        });
        lines.extend(untold["error_text"].as_str().map(str::to_owned));
    }
    if !lines.is_empty() {
        lines.push(copy::text("journal.cli.backup.step.support"));
    }
    lines.into_iter().map(|line| line + "\n").collect()
}

fn answer<'a>(journal: &Path, config: &'a serde_json::Map<String, Value>) -> BackupAnswer<'a> {
    let now = jiff::Timestamp::now().as_second();
    backup_answer(config, &read_setup_in_use(journal, config), now)
}

/// The pages' reason, wherever a check can be stopped by it too: then no backup
/// failed.
fn reason_text(reason: &str) -> String {
    let id = match reason {
        "incomplete" => "some.of.your.journal.couldn.t",
        "auth_failed" => "the.backup.key.couldn.t.open",
        "repo_missing" => "your.backup.destination.couldn.t.be",
        "hosted_entitlement_inactive" => "encrypted.backup.isn.t.turned.on",
        "binding_invalid" => "this.computer.s.link.to.encrypted",
        "binding_superseded" => "another.copy.of.your.journal.took",
        "restic_unavailable" => "encrypted.backup.can.t.run.on",
        "rclone_unavailable" => "encrypted.backup.can.t.reach.storage",
        "backup_unavailable" => "this.computer.can.t.set.up",
        "not_recorded" => "the.reason.wasn.t.recorded",
        _ => return backup_failure(reason, BackupFailure::Run),
    };
    window_text(&format!("window.explanation.{id}"))
}

fn step_text(next: &NextStep<'_>) -> Option<String> {
    let said = [
        next.guidance.map(tool_guidance),
        next.way_out.step.map(sentence),
    ];
    let said: Vec<_> = said.into_iter().flatten().collect();
    (!said.is_empty()).then(|| said.join(" "))
}

/// The pages' sentences, except where they name a button on the page they're on.
fn sentence(step: Step) -> String {
    let page = |name: &str| window_text(&format!("step.{name}"));
    let terminal = |name: &str| copy::text(&format!("journal.cli.backup.step.{name}"));
    match step {
        Step::Wait => page("wait"),
        Step::TryByHand => terminal("try.by.hand"),
        Step::CheckStorage => terminal("check.storage"),
        Step::GetHelp => page("get.help"),
        Step::StayOnline => page("stay.online"),
        Step::CheckComputerOnline => page("check.computer.online"),
        Step::KeyIsKept => page("key.is.kept"),
        Step::FindStorage => terminal("find.storage"),
        Step::RestartComputer => page("restart.computer"),
        Step::TurnOnInPortal => page("turn.on.in.portal"),
        Step::TurnOnInPortalThenTry => terminal("turn.on.in.portal.then.try"),
        Step::LinkAgain => terminal("link.again"),
        Step::MovedComputer => page("moved.computer"),
        Step::CheckCannotFinish => page("check.cannot.finish"),
        Step::LeaveDamaged => page("leave.damaged"),
        Step::CheckNotExplained => page("check.not.explained"),
        Step::LeaveReplacedStorage => page("leave.replaced.storage"),
    }
}

fn window_text(name: &str) -> String {
    window::text(
        copy::cli_locale(),
        &format!("journal.window.backup.status.{name}"),
    )
}

#[cfg(all(test, any(unix, feature = "full-tests")))]
mod tests {
    use solstone_core_backup::set_backup_paused;

    use super::super::{finished_run, resolution_tests::byo_journal};
    use super::*;

    const HELP: &str = "get help: https://support.solstone.app/\n";
    const AGAIN: &str =
        "run `solstone journal backup run` to try again. if this happens again, get help.\n";

    fn guide_line() -> String {
        format!("{}\n", copy::text("journal.cli.backup.step.guide"))
    }

    /// Saves `result` at the setup in use, the way a run does.
    fn save(journal: &Path, result: Value) {
        change(journal, |backup| {
            backup["enabled"] = true.into();
            backup["last_backup"] = result;
        });
        let setup = {
            let config = get_backup_config(journal).unwrap();
            read_setup_in_use(journal, &config).fingerprint
        };
        change(journal, |backup| {
            backup["last_backup"]["setup_fingerprint"] = setup.into();
        });
    }

    fn change(journal: &Path, change: impl FnOnce(&mut Value)) {
        let path = journal.join("config/journal.json");
        let mut settings: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        change(&mut settings["backup"]);
        std::fs::write(&path, settings.to_string()).unwrap();
    }

    fn failed(status: &str, reason: &str, error_text: Option<&str>) -> BackupResult {
        BackupResult {
            status: status.into(),
            snapshot_id: None,
            error_reason: Some(reason.into()),
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: error_text.map(str::to_owned),
        }
    }

    fn saved(reason: &str) -> Value {
        json!({"status": "error", "error_reason": reason, "time": 100})
    }

    #[test]
    fn a_restore_ends_with_what_it_left_for_its_owner() {
        let journal = tempfile::tempdir().unwrap();
        assert_eq!(left_by_a_restore(journal.path()), "");
        let place = "health/offload/20260101.laptop.110000_001.tmp-offload-0123456789abcdef0123456789abcdef.wedged-1-1";
        std::fs::create_dir_all(journal.path().join(place)).unwrap();
        std::fs::write(journal.path().join(place).join("audio.flac"), b"raw").unwrap();
        let left = left_by_a_restore(journal.path());
        let lines: Vec<_> = left.lines().collect();
        assert_eq!(lines.len(), 3, "{left}");
        assert_eq!(lines[1], format!("{place}/audio.flac"));
        assert_eq!(format!("{}\n", lines[2]), HELP);

        let ended = |scope: &str| {
            solstone_core_backup::record_restore_result(
                journal.path(),
                "ok",
                json!(1),
                Value::Null,
                scope,
                Value::Null,
                json!(0),
                json!(0),
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                0,
                None,
            )
            .unwrap();
        };
        ended("journal");
        let untold = solstone_core_backup::FilesUntold {
            files: 0,
            why: "20260101: no list".into(),
        };
        solstone_core_backup::record_files_untold(journal.path(), &untold).unwrap();
        // Bringing files back doesn't answer it. The next whole restore does.
        ended("all");
        let both = left_by_a_restore(journal.path());
        assert_eq!(both.lines().count(), 5, "{both}");
        assert!(both.contains("20260101: no list"));
        ended("journal");
        assert_eq!(left_by_a_restore(journal.path()), left);
    }

    #[test]
    fn a_failed_run_ends_with_the_error_the_step_and_help() {
        let journal = byo_journal();
        save(journal.path(), saved("timeout"));
        let result = failed("error", "timeout", Some("said by the tool"));
        let run = finished_run(journal.path(), None, result);
        assert_eq!((run.exit_code, run.stdout.as_str()), (1, ""));
        let guide = guide_line();
        assert_eq!(
            run.stderr,
            format!(
                "Error: Backup failed: it ran too long and stopped.\nsaid by the tool\n{AGAIN}{guide}{HELP}"
            )
        );
    }

    #[test]
    fn a_run_that_left_no_result_only_offers_help() {
        // The result on record is an older one, with a step of its own.
        let journal = byo_journal();
        save(journal.path(), saved("bucket_not_found"));
        let result = failed("error", "failed", None);
        let said = after_run(journal.path(), None, &result);
        assert_eq!(said, format!("get help with this one.\n{HELP}"));
        let nowhere = tempfile::tempdir().unwrap();
        std::fs::write(nowhere.path().join("config"), "in the way").unwrap();
        assert_eq!(after_run(nowhere.path(), None, &result), said);
    }

    #[test]
    fn a_run_with_an_unreadable_recorded_result_omits_the_guide() {
        let journal = byo_journal();
        change(journal.path(), |backup| {
            backup["enabled"] = true.into();
            backup["last_backup"] = json!({"status": "later"});
        });
        let result = BackupResult {
            status: "error".into(),
            snapshot_id: None,
            error_reason: None,
            linked_folders: Vec::new(),
            unreadable: None,
            detail: None,
            error_text: None,
        };
        let said = after_run(journal.path(), None, &result);
        assert_eq!(said, format!("{AGAIN}{HELP}"));
        assert!(!said.contains(FAILING_BACKUP_GUIDE), "{said}");
    }

    #[test]
    fn a_run_with_unsupported_repository_keeps_the_guide_without_fallback_step() {
        let journal = byo_journal();
        save(journal.path(), saved("repository_unsupported"));
        let result = failed("error", "repository_unsupported", None);
        let said = after_run(journal.path(), None, &result);
        let guide = guide_line();
        assert_eq!(said, format!("{guide}{HELP}"));
    }

    #[test]
    fn a_run_is_told_about_itself_and_not_about_the_check() {
        let journal = byo_journal();
        save(journal.path(), saved("timeout"));
        change(journal.path(), |backup| {
            let storage = solstone_core_backup::own_storage("s3:bucket/prefix");
            backup["last_verification"] = json!({"status": "error", "reason": "integrity_failed",
                "time": 200, "storage": storage, "damaged_part": "7/52"});
        });
        let status = for_status(journal.path(), Path::new("/nowhere")).unwrap();
        assert!(status.is_object(), "{status}");
        assert!(
            status["step"].as_str().unwrap().contains("found damage"),
            "{status}"
        );
        assert!(
            status.get("guide").is_none(),
            "failed spot-check must omit guide: {status}"
        );
        let guide = guide_line();
        let said = after_run(journal.path(), None, &failed("error", "timeout", None));
        assert_eq!(said, format!("{AGAIN}{guide}{HELP}"));
    }

    #[test]
    fn a_status_that_cannot_be_read_still_says_where_to_get_help() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir(journal.path().join("config")).unwrap();
        std::fs::write(journal.path().join("config/journal.json"), "{").unwrap();
        let ran = crate::run_cli(&["status".into()], journal.path());
        let (stdout, stderr, exit_code) = ran.output();
        assert_eq!((stdout, exit_code), ("", 1));
        assert!(
            stderr.ends_with(&format!("\nif this stays, get help.\n{HELP}")),
            "{stderr}"
        );
        assert!(!stderr.contains(FAILING_BACKUP_GUIDE), "{stderr}");
    }

    #[test]
    fn a_takeover_says_there_may_be_nothing_to_do() {
        let journal = byo_journal();
        save(
            journal.path(),
            json!({"status": "cleared_superseded", "error_reason": "binding_superseded", "time": 100}),
        );
        solstone_core_backup::set_enabled(journal.path(), false).unwrap();
        let result = failed("cleared_superseded", "binding_superseded", None);
        let guide = guide_line();
        let said = after_run(journal.path(), None, &result);
        assert!(
            said.starts_with("if you moved your journal to another computer")
                && said.ends_with(&format!("{guide}{HELP}")),
            "{said}"
        );
        let status = for_status(journal.path(), Path::new("/nowhere")).unwrap();
        assert_eq!(status["guide"], FAILING_BACKUP_GUIDE, "{status}");
    }

    #[test]
    fn a_partial_copy_keeps_its_exit_code_and_says_what_to_do() {
        let journal = byo_journal();
        save(
            journal.path(),
            json!({"status": "ok", "error_reason": "incomplete", "time": 100, "snapshot_id": "ab12cd34"}),
        );
        let run = finished_run(
            journal.path(),
            None,
            BackupResult {
                snapshot_id: Some("ab12cd34".into()),
                ..failed("ok", "incomplete", Some("one file"))
            },
        );
        let guide = guide_line();
        assert_eq!((run.exit_code, run.stderr.as_str()), (0, ""));
        assert!(
            run.stdout.contains("ab12cd34") && run.stdout.ends_with(&format!("{guide}{HELP}")),
            "{}",
            run.stdout
        );
        assert!(run.stdout.contains("\none file\n"), "{}", run.stdout);
        let status = for_status(journal.path(), Path::new("/nowhere")).unwrap();
        assert_eq!(status["guide"], FAILING_BACKUP_GUIDE, "{status}");
    }

    #[test]
    fn a_run_that_went_well_or_was_skipped_adds_nothing() {
        let journal = byo_journal();
        for status in ["ok", "skipped"] {
            let result = BackupResult {
                error_reason: None,
                ..failed(status, "", None)
            };
            assert_eq!(after_run(journal.path(), None, &result), "");
        }
    }

    #[test]
    fn status_gives_the_reason_the_step_and_help_only_when_something_is_wrong() {
        let journal = byo_journal();
        let status = || for_status(journal.path(), Path::new("/nowhere")).unwrap();
        assert_eq!(status(), Value::Null);
        save(journal.path(), saved("auth_failed"));
        let next = status();
        assert_eq!(next["help"], SUPPORT);
        assert_eq!(next["guide"], FAILING_BACKUP_GUIDE);
        // The reason is the pages', not a sentence that starts with "Backup failed".
        assert!(
            next["reason"].as_str().unwrap().contains("backup key"),
            "{next}"
        );
        assert!(next["step"].is_string(), "{next}");
        set_backup_paused(journal.path(), Some(100)).unwrap();
        assert_eq!(status(), Value::Null);
    }

    #[test]
    fn status_includes_guide_only_for_failed_attempts_and_takeover() {
        let now = jiff::Timestamp::now().as_second();
        let day = 24 * 60 * 60;
        let storage = solstone_core_backup::own_storage("s3:bucket/prefix");

        // Included: TryFailed
        let j = byo_journal();
        save(j.path(), saved("timeout"));
        let next = for_status(j.path(), Path::new("/nowhere")).unwrap();
        assert_eq!(next["guide"], FAILING_BACKUP_GUIDE, "TryFailed: {next}");

        // Included: FailingForAWhile
        let j = byo_journal();
        save(
            j.path(),
            json!({
                "status": "error", "error_reason": "timeout", "time": now,
                "failed_attempts": 3, "failing_since": now - 2 * day
            }),
        );
        let next = for_status(j.path(), Path::new("/nowhere")).unwrap();
        assert_eq!(
            next["guide"], FAILING_BACKUP_GUIDE,
            "FailingForAWhile: {next}"
        );

        // Included: TryFailedSomewhere (unrecorded setup fingerprint)
        let j = byo_journal();
        change(j.path(), |backup| {
            backup["enabled"] = true.into();
            backup["last_backup"] = saved("timeout");
        });
        let next = for_status(j.path(), Path::new("/nowhere")).unwrap();
        assert_eq!(
            next["guide"], FAILING_BACKUP_GUIDE,
            "TryFailedSomewhere: {next}"
        );

        // Excluded: CheckFailed (check auth_failed)
        let j = byo_journal();
        save(
            j.path(),
            json!({"status": "ok", "time": now, "snapshot_id": "ok1"}),
        );
        change(j.path(), |backup| {
            backup["last_verification"] = json!({
                "status": "error", "reason": "auth_failed", "time": now, "storage": storage
            });
        });
        let next = for_status(j.path(), Path::new("/nowhere")).unwrap();
        assert!(
            next.is_object() && next.get("guide").is_none(),
            "CheckFailed auth: {next}"
        );

        // Excluded: CheckFailed (replaced storage with offloaded originals)
        let j = byo_journal();
        save(
            j.path(),
            json!({"status": "ok", "time": now, "snapshot_id": "ok1"}),
        );
        change(j.path(), |backup| {
            backup["last_offload"] = json!({"status": "ok", "time": now, "last_marked_time": now});
            backup["last_verification"] = json!({
                "status": "error", "reason": "integrity_failed", "time": now,
                "storage": solstone_core_backup::own_storage("s3:other/prefix")
            });
        });
        let next = for_status(j.path(), Path::new("/nowhere")).unwrap();
        assert!(
            next.is_object()
                && next.get("guide").is_none()
                && next["step"]
                    .as_str()
                    .is_some_and(|s| s.contains("used before")),
            "CheckFailed replaced: {next}"
        );

        // Excluded: CheckOverdue
        let j = byo_journal();
        save(
            j.path(),
            json!({"status": "ok", "time": now, "snapshot_id": "ok1"}),
        );
        solstone_core_backup::record_verification_result(
            j.path(),
            "ok",
            json!(now - 15 * day),
            Value::Null,
            json!("1/52"),
            Some(&storage),
        )
        .unwrap();
        solstone_core_backup::record_verification_result(
            j.path(),
            "error",
            json!(now),
            json!("timeout"),
            json!("1/52"),
            Some(&storage),
        )
        .unwrap();
        let next = for_status(j.path(), Path::new("/nowhere")).unwrap();
        assert!(
            next.is_object()
                && next.get("guide").is_none()
                && next["step"]
                    .as_str()
                    .is_some_and(|s| s.contains("hasn't been able to finish")),
            "CheckOverdue: {next}"
        );

        // Excluded: CannotTell (unreadable last_backup)
        let j = byo_journal();
        change(j.path(), |backup| {
            backup["enabled"] = true.into();
            backup["last_backup"] = json!({"status": "later"});
        });
        let next = for_status(j.path(), Path::new("/nowhere")).unwrap();
        assert!(
            next.is_object() && next.get("guide").is_none(),
            "CannotTell: {next}"
        );
    }
}
