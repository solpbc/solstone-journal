// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner can do about it, chosen once from the shared answer.
//!
//! Health, the Backup page and the terminal read this and only choose words.

use serde::Serialize;

use crate::answer::tried;
use crate::{BackupAnswer, BackupState, CheckedStorage, LatestTry, WeeklyCheck};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// It tries again without the owner.
    Wait,
    TryByHand,
    CheckStorage,
    GetHelp,
    StayOnline,
    CheckComputerOnline,
    /// The key that failed is the journal's own.
    KeyIsKept,
    FindStorage,
    RestartComputer,
    TurnOnInPortal,
    /// The same, when nothing is scheduled to notice it.
    TurnOnInPortalThenTry,
    LinkAgain,
    MovedComputer,
    CheckCannotFinish,
    LeaveDamaged,
    /// The check failed in a version that didn't save why.
    CheckNotExplained,
    LeaveReplacedStorage,
}

/// Which jobs run by themselves. One that can't be read counts as not.
#[derive(Clone, Copy, Debug)]
pub struct Scheduled {
    pub backups: bool,
    pub checks: bool,
}

impl Scheduled {
    /// How the next try comes about.
    pub fn again(self) -> Step {
        if self.backups {
            Step::Wait
        } else {
            Step::TryByHand
        }
    }
}

/// What went wrong, as a code, and the step for it. Our sentence for the code
/// can already hold the step, or be all there is to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct WayOut<'a> {
    pub reason: Option<&'a str>,
    pub step: Option<Step>,
}

/// Whether the failing-backup help guide applies to this backup state.
pub fn failing_backup_guide(state: BackupState) -> bool {
    matches!(
        state,
        BackupState::NeedsOwner
            | BackupState::FailingForAWhile
            | BackupState::TryFailed
            | BackupState::TryFailedSomewhere
            | BackupState::PartlyCopied
            | BackupState::TakenOver
    )
}

/// The step for a line about the latest results. `None` when nothing is wrong.
pub fn way_out<'a>(
    answer: &BackupAnswer<'a>,
    hosted: bool,
    scheduled: Scheduled,
) -> Option<WayOut<'a>> {
    way_out_of(answer.summary, answer, hosted, scheduled)
}

/// The step for the try that was just made, whatever else is on record.
pub fn way_out_after_try<'a>(
    answer: &BackupAnswer<'a>,
    hosted: bool,
    scheduled: Scheduled,
) -> Option<WayOut<'a>> {
    // A takeover ends the setup, so it leaves no try to go by.
    let state = match answer.state {
        BackupState::TakenOver => answer.state,
        _ => tried(answer.latest, answer.setup),
    };
    way_out_of(state, answer, hosted, scheduled)
}

fn way_out_of<'a>(
    state: BackupState,
    answer: &BackupAnswer<'a>,
    hosted: bool,
    scheduled: Scheduled,
) -> Option<WayOut<'a>> {
    let tried = match answer.latest {
        LatestTry::Failed { reason, .. } => Some(reason.unwrap_or("not_recorded")),
        LatestTry::Partial => Some("incomplete"),
        _ => None,
    };
    let again = scheduled.again();
    let (reason, step) = match state {
        BackupState::CannotTell
        | BackupState::TryFailed
        | BackupState::TryFailedSomewhere
        | BackupState::PartlyCopied => (tried, Some(again)),
        BackupState::FailingForAWhile => (
            tried,
            Some(match tried {
                Some("timeout") => Step::StayOnline,
                Some("broker_unreachable") => Step::CheckComputerOnline,
                Some("failed") if !hosted => Step::CheckStorage,
                _ => Step::GetHelp,
            }),
        ),
        BackupState::NeedsOwner => (tried, lasting(tried, hosted, scheduled)),
        BackupState::CheckFailed => match answer.check {
            WeeklyCheck::Failed {
                storage: CheckedStorage::Replaced,
                ..
            } => (None, Some(Step::LeaveReplacedStorage)),
            WeeklyCheck::Failed {
                reason: "integrity_failed",
                storage,
                ..
            } => (
                None,
                Some(if storage == CheckedStorage::InUse {
                    Step::LeaveDamaged
                } else if scheduled.checks {
                    Step::CheckNotExplained
                } else {
                    Step::GetHelp
                }),
            ),
            WeeklyCheck::Failed { reason, .. } => {
                (Some(reason), lasting(Some(reason), hosted, scheduled))
            }
            _ => return None,
        },
        BackupState::CheckOverdue => (None, Some(Step::CheckCannotFinish)),
        BackupState::TakenOver => (None, Some(Step::MovedComputer)),
        BackupState::Off
        | BackupState::Paused
        | BackupState::PartUnreadable
        | BackupState::EarlierSetup
        | BackupState::NeverRan
        | BackupState::Working => return None,
    };
    Some(WayOut { reason, step })
}

/// The step for a reason that lasts until the owner acts.
fn lasting(reason: Option<&str>, hosted: bool, scheduled: Scheduled) -> Option<Step> {
    Some(match reason {
        Some("auth_failed") => Step::KeyIsKept,
        Some("repo_missing") if !hosted => Step::FindStorage,
        Some("hosted_entitlement_inactive") if scheduled.backups => Step::TurnOnInPortal,
        Some("hosted_entitlement_inactive") => Step::TurnOnInPortalThenTry,
        Some("binding_invalid") => Step::LinkAgain,
        Some("restic_unavailable" | "rclone_unavailable" | "backup_unavailable") => {
            Step::RestartComputer
        }
        // Our sentence for it says what to change.
        Some("repository_unsupported") => return None,
        _ => Step::GetHelp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PERSISTENT_BACKUP_REASONS, TrySetup};

    fn failed(reason: &str, for_a_while: bool) -> LatestTry<'_> {
        LatestTry::Failed {
            reason: Some(reason),
            for_a_while,
        }
    }

    fn found(reason: &'static str, storage: CheckedStorage) -> WeeklyCheck<'static> {
        WeeklyCheck::Failed {
            reason,
            time: None,
            storage,
        }
    }

    fn answer<'a>(
        summary: BackupState,
        latest: LatestTry<'a>,
        check: WeeklyCheck<'a>,
    ) -> BackupAnswer<'a> {
        BackupAnswer {
            state: summary,
            summary,
            latest,
            setup: TrySetup::Current,
            check,
        }
    }

    /// Own storage with both jobs scheduled, hosted with both, then own storage
    /// with backups off and with checks off.
    fn steps(answer: &BackupAnswer<'_>) -> [Option<&'static str>; 4] {
        let on = Scheduled {
            backups: true,
            checks: true,
        };
        let no_backups = Scheduled {
            backups: false,
            ..on
        };
        let no_checks = Scheduled {
            checks: false,
            ..on
        };
        [
            (false, on),
            (true, on),
            (false, no_backups),
            (false, no_checks),
        ]
        .map(|(hosted, scheduled)| {
            way_out(answer, hosted, scheduled)?
                .step
                .map(|step| match step {
                    Step::Wait => "S1",
                    Step::TryByHand => "S2",
                    Step::CheckStorage => "S3",
                    Step::GetHelp => "S4",
                    Step::StayOnline => "S5",
                    Step::CheckComputerOnline => "S6",
                    Step::KeyIsKept => "S7",
                    Step::FindStorage => "S8",
                    Step::RestartComputer => "S9",
                    Step::TurnOnInPortal => "S10",
                    Step::TurnOnInPortalThenTry => "S10 by hand",
                    Step::LinkAgain => "S11",
                    Step::MovedComputer => "S12",
                    Step::CheckCannotFinish => "S14",
                    Step::LeaveDamaged => "S15",
                    Step::CheckNotExplained => "S16",
                    Step::LeaveReplacedStorage => "S17",
                })
        })
    }

    fn same(step: &'static str) -> [Option<&'static str>; 4] {
        [Some(step); 4]
    }

    #[test]
    fn everything_that_is_wrong_has_one_step() {
        use BackupState::*;
        use CheckedStorage::*;
        let again = [Some("S1"), Some("S1"), Some("S2"), Some("S1")];
        for reason in [
            "failed",
            "unknown",
            "locked",
            "timeout",
            "broker_unreachable",
            "broker_error",
        ] {
            for state in [TryFailed, TryFailedSomewhere] {
                let latest = failed(reason, false);
                let answer = answer(state, latest, WeeklyCheck::Clear);
                assert_eq!(steps(&answer), again, "{reason}");
            }
        }
        let clear = WeeklyCheck::Clear;
        let overdue = WeeklyCheck::Unfinished { overdue: true };
        for (summary, latest, check, expected) in [
            (
                TryFailedSomewhere,
                failed("auth_failed", false),
                clear,
                again,
            ),
            (PartlyCopied, LatestTry::Partial, clear, again),
            (CannotTell, LatestTry::Unreadable, clear, again),
            (
                FailingForAWhile,
                failed("failed", true),
                clear,
                [Some("S3"), Some("S4"), Some("S3"), Some("S3")],
            ),
            (FailingForAWhile, failed("timeout", true), clear, same("S5")),
            (
                FailingForAWhile,
                failed("broker_unreachable", true),
                clear,
                same("S6"),
            ),
            (FailingForAWhile, failed("unknown", true), clear, same("S4")),
            (FailingForAWhile, failed("locked", true), clear, same("S4")),
            (
                FailingForAWhile,
                failed("broker_error", true),
                clear,
                same("S4"),
            ),
            (NeedsOwner, failed("auth_failed", false), clear, same("S7")),
            (
                NeedsOwner,
                failed("repo_missing", false),
                clear,
                [Some("S8"), Some("S4"), Some("S8"), Some("S8")],
            ),
            (
                NeedsOwner,
                failed("restic_unavailable", false),
                clear,
                same("S9"),
            ),
            (
                NeedsOwner,
                failed("rclone_unavailable", false),
                clear,
                same("S9"),
            ),
            (
                NeedsOwner,
                failed("backup_unavailable", false),
                clear,
                same("S9"),
            ),
            (
                NeedsOwner,
                failed("hosted_entitlement_inactive", false),
                clear,
                [Some("S10"), Some("S10"), Some("S10 by hand"), Some("S10")],
            ),
            (
                NeedsOwner,
                failed("binding_invalid", false),
                clear,
                same("S11"),
            ),
            (
                NeedsOwner,
                failed("binding_superseded", false),
                clear,
                same("S4"),
            ),
            (
                NeedsOwner,
                failed("repository_unsupported", false),
                clear,
                [None; 4],
            ),
            (TakenOver, LatestTry::Never, clear, same("S12")),
            (CheckOverdue, LatestTry::Worked, overdue, same("S14")),
            (
                CheckFailed,
                LatestTry::Worked,
                found("integrity_failed", InUse),
                same("S15"),
            ),
            (
                CheckFailed,
                LatestTry::Worked,
                found("integrity_failed", Unrecorded),
                [Some("S16"), Some("S16"), Some("S16"), Some("S4")],
            ),
            (
                CheckFailed,
                LatestTry::Worked,
                found("auth_failed", InUse),
                same("S7"),
            ),
            (
                CheckFailed,
                LatestTry::Worked,
                found("repo_missing", InUse),
                [Some("S8"), Some("S4"), Some("S8"), Some("S8")],
            ),
            (
                CheckFailed,
                LatestTry::Worked,
                found("integrity_failed", Replaced),
                same("S17"),
            ),
            (
                CheckFailed,
                LatestTry::Worked,
                found("auth_failed", Replaced),
                same("S17"),
            ),
            (
                CheckFailed,
                LatestTry::Worked,
                found("repo_missing", Replaced),
                same("S17"),
            ),
            // Nothing is wrong now, or it is the owner's choice.
            (Off, failed("timeout", false), clear, [None; 4]),
            (Paused, failed("timeout", false), clear, [None; 4]),
            (EarlierSetup, failed("auth_failed", false), clear, [None; 4]),
            (NeverRan, LatestTry::Never, clear, [None; 4]),
            (
                PartUnreadable,
                LatestTry::Worked,
                WeeklyCheck::Unreadable,
                [None; 4],
            ),
            (Working, LatestTry::Worked, clear, [None; 4]),
        ] {
            let answer = answer(summary, latest, check);
            assert_eq!(steps(&answer), expected, "{summary:?} {latest:?} {check:?}");
        }
        for reason in PERSISTENT_BACKUP_REASONS {
            let answer = answer(NeedsOwner, failed(reason, false), clear);
            let without = steps(&answer) == [None; 4];
            assert_eq!(without, *reason == "repository_unsupported", "{reason}");
        }
    }

    #[test]
    fn a_step_follows_the_line_and_a_run_follows_its_own_result() {
        let damaged = found("integrity_failed", CheckedStorage::InUse);
        let scheduled = Scheduled {
            backups: true,
            checks: true,
        };
        for (for_a_while, after_the_run) in [(false, Step::Wait), (true, Step::StayOnline)] {
            let latest = failed("timeout", for_a_while);
            let answer = answer(BackupState::CheckFailed, latest, damaged);
            let page = way_out(&answer, false, scheduled).unwrap();
            assert_eq!((page.reason, page.step), (None, Some(Step::LeaveDamaged)));
            let run = way_out_after_try(&answer, false, scheduled).unwrap();
            assert_eq!(run.reason, Some("timeout"));
            assert_eq!(run.step, Some(after_the_run));
        }
        let taken_over = answer(BackupState::TakenOver, LatestTry::Never, WeeklyCheck::Clear);
        let run = way_out_after_try(&taken_over, true, scheduled).unwrap();
        assert_eq!((run.reason, run.step), (None, Some(Step::MovedComputer)));
        // The winner is the try, so the step is too.
        let answer = answer(
            BackupState::NeedsOwner,
            failed("auth_failed", false),
            damaged,
        );
        let page = way_out(&answer, false, scheduled).unwrap();
        assert_eq!(page.reason, Some("auth_failed"));
        assert_eq!(page.step, Some(Step::KeyIsKept));
    }

    #[test]
    fn failing_backup_guide_matches_only_failed_attempts_and_takeover() {
        use BackupState::*;
        for included in [
            NeedsOwner,
            FailingForAWhile,
            TryFailed,
            TryFailedSomewhere,
            PartlyCopied,
            TakenOver,
        ] {
            assert!(failing_backup_guide(included), "{included:?}");
        }
        for excluded in [
            Off,
            Paused,
            CannotTell,
            CheckFailed,
            PartUnreadable,
            CheckOverdue,
            EarlierSetup,
            NeverRan,
            Working,
        ] {
            assert!(!failing_backup_guide(excluded), "{excluded:?}");
        }
    }
}
