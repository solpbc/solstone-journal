// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The owner's next step, with what only this computer can say: what is wrong
//! with the journal's own install.

use std::path::Path;

use serde::Serialize;
use serde_json::{Map, Value};
use solstone_core_backup::{BackupAnswer, Scheduled, Step, WayOut, way_out, way_out_after_try};
use solstone_core_installed_payload::{code, guidance};

/// Codes for a page or a command to put into words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NextStep<'a> {
    #[serde(flatten)]
    pub way_out: WayOut<'a>,
    /// The exact step for a tool that is missing, as one of our sentences.
    pub guidance: Option<&'static str>,
}

/// The step for a line about the latest results. `None` when nothing is wrong.
pub fn next_step<'a>(
    config: &'a Map<String, Value>,
    answer: &BackupAnswer<'a>,
    scheduled: Scheduled,
    executable: Option<&Path>,
) -> Option<NextStep<'a>> {
    let way_out = way_out(answer, hosted(config), scheduled)?;
    Some(with_guidance(way_out, config, scheduled, executable))
}

/// The step for the try that was just made, whatever else is on record.
pub fn next_step_after_try<'a>(
    config: &'a Map<String, Value>,
    answer: &BackupAnswer<'a>,
    scheduled: Scheduled,
    executable: Option<&Path>,
) -> Option<NextStep<'a>> {
    let way_out = way_out_after_try(answer, hosted(config), scheduled)?;
    Some(with_guidance(way_out, config, scheduled, executable))
}

fn hosted(config: &Map<String, Value>) -> bool {
    config["mode"] == "operated"
}

fn with_guidance<'a>(
    mut way_out: WayOut<'a>,
    config: &Map<String, Value>,
    scheduled: Scheduled,
    executable: Option<&Path>,
) -> NextStep<'a> {
    let mut guidance = None;
    if way_out.step == Some(Step::RestartComputer)
        && let Some(saved) = config["last_backup"]["detail"].as_str()
    {
        guidance = saved_guidance(saved, executable);
        way_out.step = match guidance {
            // This one says what is wrong and no more.
            Some(guidance::UNSUPPORTED_LOCATION) => Some(Step::GetHelp),
            Some(_) => None,
            // The restart it asked for has happened. The next try will show it.
            None if saved == code::RESTART_TO_FINISH_UPDATE => Some(scheduled.again()),
            None => way_out.step,
        };
    }
    NextStep { way_out, guidance }
}

/// The sentence for a saved install problem. Nothing for one that is over, or
/// that this version doesn't know.
fn saved_guidance(detail: &str, executable: Option<&Path>) -> Option<&'static str> {
    Some(match detail {
        code::RESTART_TO_FINISH_UPDATE => {
            return restart_needed(executable?).then_some(guidance::RESTART_UPDATE);
        }
        code::MANIFEST_MISSING => guidance::MANIFEST_MISSING,
        code::MANIFEST_INVALID => guidance::MANIFEST_INVALID,
        code::UNSUPPORTED_LOCATION => guidance::UNSUPPORTED_LOCATION,
        code::WRONG_PRODUCT => guidance::WRONG_PRODUCT,
        code::WRONG_TARGET => guidance::WRONG_TARGET,
        code::MEMBER_CHANGED | code::MEMBER_MISSING | code::UNEXPECTED_FILE => {
            guidance::PACKAGE_MISMATCH
        }
        code::MEMBER_UNREADABLE => guidance::MEMBER_UNREADABLE,
        code::UNSAFE_PATH => guidance::UNSAFE_PATH,
        _ => return None,
    })
}

/// Whether the installed journal is still newer than the one that runs.
#[cfg(not(windows))]
fn restart_needed(executable: &Path) -> bool {
    use solstone_core_installed_payload::{
        COMPILED_VERSION, InstalledPackage, compiled_target, host_executable_platform,
        locate_installed_package,
    };
    let refused = locate_installed_package(executable, host_executable_platform())
        .and_then(|root| InstalledPackage::admit(&root, COMPILED_VERSION, compiled_target()))
        .err();
    refused.is_some_and(|refusal| refusal.code == code::RESTART_TO_FINISH_UPDATE)
}

#[cfg(windows)]
fn restart_needed(_: &Path) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use solstone_core_backup::{SetupInUse, backup_answer, merge_backup_config};

    use super::*;

    /// A tool that couldn't be run at the setup in use, with `detail` saved.
    fn step_for(detail: Option<&str>) -> (Option<Step>, Option<&'static str>) {
        let setup = "a".repeat(64);
        let backup = json!({"enabled": true, "last_backup": {
            "status": "error", "error_reason": "restic_unavailable", "time": 100,
            "setup_fingerprint": setup, "detail": detail,
        }});
        let config = merge_backup_config(&Map::from_iter([("backup".to_owned(), backup)]));
        let in_use = SetupInUse {
            fingerprint: Some(setup),
            storage: None,
        };
        let answer = backup_answer(&config, &in_use, 200);
        let scheduled = Scheduled {
            backups: true,
            checks: true,
        };
        let next = next_step(&config, &answer, scheduled, None).unwrap();
        assert_eq!(next.way_out.reason, Some("restic_unavailable"));
        (next.way_out.step, next.guidance)
    }

    #[test]
    fn an_exact_sentence_replaces_the_general_step() {
        let general = (Some(Step::RestartComputer), None);
        assert_eq!(step_for(None), general);
        assert_eq!(step_for(Some("a code from a later version")), general);
        // Nothing here says a restart is still due.
        let again = (Some(Step::Wait), None);
        assert_eq!(step_for(Some(code::RESTART_TO_FINISH_UPDATE)), again);
        for known in [
            code::MANIFEST_MISSING,
            code::MANIFEST_INVALID,
            code::WRONG_PRODUCT,
            code::WRONG_TARGET,
            code::MEMBER_CHANGED,
            code::MEMBER_MISSING,
            code::UNEXPECTED_FILE,
            code::MEMBER_UNREADABLE,
            code::UNSAFE_PATH,
        ] {
            let (step, guidance) = step_for(Some(known));
            assert!(step.is_none() && guidance.is_some(), "{known}");
        }
        let (step, guidance) = step_for(Some(code::UNSUPPORTED_LOCATION));
        assert_eq!(step, Some(Step::GetHelp));
        assert_eq!(guidance, Some(guidance::UNSUPPORTED_LOCATION));
    }
}
