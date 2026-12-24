// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What went wrong with backup and what to do about it, in the terminal's words.

use std::path::Path;

use serde_json::{Value, json};
use solstone_core_backup::{
    BackupAnswer, BackupError, Step, backup_answer, get_backup_config, read_setup_in_use,
};
use solstone_core_backup_runtime::BackupResult;
use solstone_core_backup_runtime::next_step::{NextStep, next_step, next_step_after_try};
use solstone_core_backup_runtime::schedule::scheduled;
use solstone_core_cli_copy as copy;
use solstone_core_window_catalog as window;

use super::error_copy::tool_guidance;
use super::{BackupFailure, backup_failure};

const SUPPORT: &str = "https://support.solstone.app/";

/// `next` in `status`: the reason, the step and where to get help, or null when
/// nothing is wrong. What the tool said is in the result beside it.
pub(super) fn for_status(journal: &Path, executable: &Path) -> Result<Value, BackupError> {
    let config = get_backup_config(journal)?;
    let answer = answer(journal, &config);
    let next = next_step(&config, &answer, scheduled(journal), Some(executable));
    Ok(next.map_or(Value::Null, |next| {
        json!({
            "reason": next.way_out.reason.map(reason_text),
            "step": step_text(&next),
            "help": SUPPORT,
        })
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
    let step = get_backup_config(journal)
        .ok()
        // A run that couldn't save its result left an older one there.
        .filter(|config| config["last_backup"]["error_reason"].as_str() == reason)
        .and_then(|config| {
            let answer = answer(journal, &config);
            next_step_after_try(&config, &answer, scheduled(journal), executable)
                .map(|next| step_text(&next))
        })
        .unwrap_or_else(|| Some(sentence(Step::GetHelp)));
    let help = copy::text("journal.cli.backup.step.support");
    [result.error_text.clone(), step, Some(help)]
        .into_iter()
        .flatten()
        .map(|line| line + "\n")
        .collect()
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
            unreadable: None,
            detail: None,
            error_text: error_text.map(str::to_owned),
        }
    }

    fn saved(reason: &str) -> Value {
        json!({"status": "error", "error_reason": reason, "time": 100})
    }

    #[test]
    fn a_failed_run_ends_with_the_error_the_step_and_help() {
        let journal = byo_journal();
        save(journal.path(), saved("timeout"));
        let result = failed("error", "timeout", Some("said by the tool"));
        let run = finished_run(journal.path(), None, result);
        assert_eq!((run.exit_code, run.stdout.as_str()), (1, ""));
        assert_eq!(
            run.stderr,
            format!(
                "Error: Backup failed: it ran too long and stopped.\nsaid by the tool\n{AGAIN}{HELP}"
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
    fn a_run_is_told_about_itself_and_not_about_the_check() {
        let journal = byo_journal();
        save(journal.path(), saved("timeout"));
        change(journal.path(), |backup| {
            let storage = solstone_core_backup::own_storage("s3:bucket/prefix");
            backup["last_verification"] = json!({"status": "error", "reason": "integrity_failed",
                "time": 200, "storage": storage, "damaged_part": "7/52"});
        });
        let status = for_status(journal.path(), Path::new("/nowhere")).unwrap();
        assert!(
            status["step"].as_str().unwrap().contains("found damage"),
            "{status}"
        );
        let said = after_run(journal.path(), None, &failed("error", "timeout", None));
        assert_eq!(said, format!("{AGAIN}{HELP}"));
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
        let said = after_run(journal.path(), None, &result);
        assert!(
            said.starts_with("if you moved your journal to another computer")
                && said.ends_with(HELP),
            "{said}"
        );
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
        assert_eq!((run.exit_code, run.stderr.as_str()), (0, ""));
        assert!(run.stdout.contains("ab12cd34") && run.stdout.ends_with(HELP));
        assert!(run.stdout.contains("\none file\n"), "{}", run.stdout);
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
        // The reason is the pages', not a sentence that starts with "Backup failed".
        assert!(
            next["reason"].as_str().unwrap().contains("backup key"),
            "{next}"
        );
        assert!(next["step"].is_string(), "{next}");
        set_backup_paused(journal.path(), Some(100)).unwrap();
        assert_eq!(status(), Value::Null);
    }
}
