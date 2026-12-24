// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether backup is working, answered once from what is recorded.
//!
//! Every place that tells the owner reads this and only chooses its words. What
//! backup is doing right now isn't recorded, so it isn't here.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::check::weekly_check;
use crate::{FAILED_ATTEMPTS, FAILING_SINCE, SetupInUse, WeeklyCheck, backup_paused_at};

/// Failures that last until the owner acts.
pub const PERSISTENT_BACKUP_REASONS: &[&str] = &[
    "auth_failed",
    "repo_missing",
    "hosted_entitlement_inactive",
    "binding_invalid",
    "binding_superseded",
    "repository_unsupported",
    "restic_unavailable",
    "rclone_unavailable",
    "backup_unavailable",
];

/// Failed attempts in a row, at one setup, before backup counts as failing.
/// Backup runs hourly while the journal is up, so a running computer reaches
/// this within hours; it keeps two attempts at either end of a long stretch
/// with the computer off from counting on their own.
const FAILING_ATTEMPTS: u64 = 3;

/// How long that run of failed attempts must span, from the first to the
/// latest. Two days rides out a network outage, a trip or a weekend offline.
const FAILING_SECONDS: i64 = 2 * 24 * 60 * 60;

/// One state, for a place that says one thing. The order is the ranking: the
/// first that fits is the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupState {
    /// Off because another copy of this journal took the backup over.
    TakenOver,
    Off,
    Paused,
    /// The latest try can't be read, or failed for a lasting reason at a setup
    /// that can't be told.
    CannotTell,
    /// The latest try failed for a reason that lasts until the owner acts.
    NeedsOwner,
    /// The weekly check found the backup damaged, gone or impossible to open.
    CheckFailed,
    FailingForAWhile,
    /// Nothing worse is recorded, but the pause or the check can't be read, or
    /// the setup of a try that worked can't be told.
    PartUnreadable,
    TryFailed,
    /// The latest try failed, and which setup it was at isn't known.
    TryFailedSomewhere,
    PartlyCopied,
    /// No weekly check has finished here for longer than offload would wait.
    CheckOverdue,
    /// The latest try was at a setup that has since been replaced.
    EarlierSetup,
    /// On, with no try on record since it was turned on.
    NeverRan,
    Working,
}

/// The latest try, as recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatestTry<'a> {
    Never,
    Worked,
    /// A copy was stored, but not everything could be read into it.
    Partial,
    Failed {
        reason: Option<&'a str>,
        for_a_while: bool,
    },
    Unreadable,
}

/// Which setup the latest try was at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrySetup {
    Current,
    Earlier,
    /// The record names none.
    Unrecorded,
    /// The record or today's setup can't be read, so they can't be compared.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackupAnswer<'a> {
    pub state: BackupState,
    /// What a line about the latest results says. It is the state, or what is
    /// left to say when a part can't be read.
    pub summary: BackupState,
    pub latest: LatestTry<'a>,
    pub setup: TrySetup,
    pub check: WeeklyCheck<'a>,
}

/// Answer from merged settings, at `now` in unix seconds. A switch that isn't on
/// counts as off: a caller that must not take damage for a choice asks
/// `damaged_backup_setting` first.
pub fn backup_answer<'a>(
    config: &'a Map<String, Value>,
    in_use: &SetupInUse,
    now: i64,
) -> BackupAnswer<'a> {
    let current = in_use.fingerprint.as_deref();
    let latest = latest_try(config.get("last_backup"));
    let setup = try_setup(config.get("last_backup"), current);
    let check = weekly_check(config, in_use.storage.as_deref(), now);
    let tried = tried(latest, setup);
    let check_failed = matches!(check, WeeklyCheck::Failed { .. });
    let recorded = if check == (WeeklyCheck::Unfinished { overdue: true }) && !failed(tried) {
        BackupState::CheckOverdue
    } else {
        tried
    };
    let on = config.get("enabled") == Some(&Value::Bool(true));
    let state = if !on && taken_over(config.get("last_backup")) {
        BackupState::TakenOver
    } else if !on {
        BackupState::Off
    } else if backup_paused_at(config).is_some() {
        BackupState::Paused
    } else if matches!(tried, BackupState::CannotTell | BackupState::NeedsOwner) {
        tried
    } else if check_failed {
        BackupState::CheckFailed
    } else if tried == BackupState::FailingForAWhile {
        tried
    } else if part_unreadable(config, current, latest, setup, check) {
        BackupState::PartUnreadable
    } else {
        recorded
    };
    let summary = match (state, latest) {
        (BackupState::CannotTell, LatestTry::Failed { .. }) => BackupState::TryFailedSomewhere,
        (BackupState::CannotTell, _) if check_failed => BackupState::CheckFailed,
        (BackupState::CannotTell | BackupState::PartUnreadable, _) => recorded,
        _ => state,
    };
    BackupAnswer {
        state,
        summary,
        latest,
        setup,
        check,
    }
}

/// What the latest try says by itself.
pub(crate) fn tried(latest: LatestTry<'_>, setup: TrySetup) -> BackupState {
    match (latest, setup) {
        (LatestTry::Unreadable, _) => BackupState::CannotTell,
        (
            LatestTry::Failed {
                reason: Some(reason),
                ..
            },
            TrySetup::Current | TrySetup::Unknown,
        ) if PERSISTENT_BACKUP_REASONS.contains(&reason) => {
            if setup == TrySetup::Current {
                BackupState::NeedsOwner
            } else {
                BackupState::CannotTell
            }
        }
        (_, TrySetup::Earlier) => BackupState::EarlierSetup,
        (LatestTry::Failed { for_a_while, .. }, TrySetup::Current) => {
            if for_a_while {
                BackupState::FailingForAWhile
            } else {
                BackupState::TryFailed
            }
        }
        (LatestTry::Failed { .. }, _) => BackupState::TryFailedSomewhere,
        (LatestTry::Partial, _) => BackupState::PartlyCopied,
        (LatestTry::Never, _) => BackupState::NeverRan,
        (LatestTry::Worked, _) => BackupState::Working,
    }
}

/// A try that failed or copied only a part says more than an overdue check.
fn failed(tried: BackupState) -> bool {
    matches!(
        tried,
        BackupState::FailingForAWhile
            | BackupState::TryFailed
            | BackupState::TryFailedSomewhere
            | BackupState::PartlyCopied
    )
}

fn part_unreadable(
    config: &Map<String, Value>,
    current: Option<&str>,
    latest: LatestTry<'_>,
    setup: TrySetup,
    check: WeeklyCheck<'_>,
) -> bool {
    let pause = config.get("paused_at");
    // Hosted backup whose saved link is gone never runs and records nothing,
    // so its last result says nothing about now.
    let worked = matches!(latest, LatestTry::Worked | LatestTry::Partial);
    pause.is_some_and(|pause| !pause.is_null())
        || check == WeeklyCheck::Unreadable
        || (worked && (setup == TrySetup::Unknown || current.is_none()))
}

fn taken_over(last_backup: Option<&Value>) -> bool {
    last_backup.is_some_and(|last| last["status"] == "cleared_superseded")
}

fn latest_try(last_backup: Option<&Value>) -> LatestTry<'_> {
    let Some(last) = last_backup.and_then(Value::as_object) else {
        return LatestTry::Unreadable;
    };
    let reason = last.get("error_reason").and_then(Value::as_str);
    match last.get("status") {
        None | Some(Value::Null) => LatestTry::Never,
        Some(status) => match status.as_str() {
            Some("ok") if reason == Some("incomplete") => LatestTry::Partial,
            Some("ok") => LatestTry::Worked,
            Some("error") => LatestTry::Failed {
                reason,
                for_a_while: persistently_failing(last),
            },
            // The takeover ended the setup it names. Nothing has run since.
            Some("cleared_superseded") => LatestTry::Never,
            _ => LatestTry::Unreadable,
        },
    }
}

fn try_setup(last_backup: Option<&Value>, current: Option<&str>) -> TrySetup {
    match last_backup.and_then(|last| last.get("setup_fingerprint")) {
        None => TrySetup::Unrecorded,
        Some(stored) => match (stored.as_str(), current) {
            (Some(stored), Some(current))
                if stored.len() == 64 && stored.bytes().all(|b| b.is_ascii_hexdigit()) =>
            {
                if stored == current {
                    TrySetup::Current
                } else {
                    TrySetup::Earlier
                }
            }
            _ => TrySetup::Unknown,
        },
    }
}

fn persistently_failing(latest: &Map<String, Value>) -> bool {
    let count = latest.get(FAILED_ATTEMPTS).and_then(Value::as_u64);
    let since = latest.get(FAILING_SINCE).and_then(Value::as_i64);
    let time = latest.get("time").and_then(Value::as_i64);
    match (count, since, time) {
        (Some(count), Some(since), Some(time)) => {
            count >= FAILING_ATTEMPTS && time.saturating_sub(since) >= FAILING_SECONDS
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::merge_backup_config;

    const HERE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const BEFORE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    const NOW: i64 = 2_000_000;

    fn answered(backup: Value, current: Option<&str>) -> (BackupState, BackupState) {
        let config = merge_backup_config(&Map::from_iter([("backup".to_owned(), backup)]));
        let in_use = SetupInUse {
            fingerprint: current.map(str::to_owned),
            storage: None,
        };
        let answer = backup_answer(&config, &in_use, NOW);
        (answer.state, answer.summary)
    }

    fn state_of(backup: Value, current: Option<&str>) -> BackupState {
        answered(backup, current).0
    }

    fn on(last_backup: Value, last_verification: Value) -> Value {
        json!({"enabled": true, "last_backup": last_backup, "last_verification": last_verification})
    }

    fn failed(reason: &str, setup: &str) -> Value {
        json!({"status": "error", "error_reason": reason, "time": 100, "setup_fingerprint": setup})
    }

    fn worked(setup: &str) -> Value {
        json!({"status": "ok", "time": 100, "snapshot_id": "copy", "setup_fingerprint": setup})
    }

    fn check(reason: &str) -> Value {
        json!({"status": "error", "reason": reason, "time": 100})
    }

    /// A check that couldn't finish yesterday, after one that passed the day before.
    fn unfinished() -> Value {
        json!({"status": "error", "reason": "timeout", "time": NOW - 86_400, "last_ok_time": NOW - 172_800})
    }

    fn failing(count: u64, seconds: i64) -> Value {
        json!({
            "status": "error", "error_reason": "timeout", "time": 1_000_000 + seconds,
            "setup_fingerprint": HERE, FAILED_ATTEMPTS: count, FAILING_SINCE: 1_000_000,
        })
    }

    #[test]
    fn each_recorded_situation_has_one_state() {
        use BackupState::*;
        let partial = json!({
            "status": "ok", "error_reason": "incomplete", "time": 100, "setup_fingerprint": HERE,
        });
        // A takeover is written with the setup it ended.
        let takeover = json!({
            "status": "cleared_superseded", "time": 100, "setup_fingerprint": BEFORE,
        });
        for (name, last_backup, last_verification, expected) in [
            ("nothing recorded", json!({}), json!({}), NeverRan),
            ("worked", worked(HERE), json!({"status": "ok"}), Working),
            (
                "check skipped",
                worked(HERE),
                json!({"status": "skipped"}),
                Working,
            ),
            (
                "worked, no setup on record",
                json!({"status": "ok", "time": 100}),
                json!({}),
                Working,
            ),
            (
                "lasting",
                failed("auth_failed", HERE),
                json!({}),
                NeedsOwner,
            ),
            ("ordinary", failed("timeout", HERE), json!({}), TryFailed),
            ("a while", failing(3, 172_800), json!({}), FailingForAWhile),
            ("too few tries", failing(2, 172_800), json!({}), TryFailed),
            ("a second short", failing(3, 172_799), json!({}), TryFailed),
            (
                "failed, no setup on record",
                json!({"status": "error", "error_reason": "auth_failed"}),
                json!({}),
                TryFailedSomewhere,
            ),
            (
                "ordinary failure, damaged setup",
                failed("timeout", "x"),
                json!({}),
                TryFailedSomewhere,
            ),
            (
                "lasting failure, damaged setup",
                failed("auth_failed", "x"),
                json!({}),
                CannotTell,
            ),
            (
                "worked, damaged setup",
                worked("x"),
                json!({}),
                PartUnreadable,
            ),
            (
                "unknown result",
                json!({"status": "later"}),
                json!({}),
                CannotTell,
            ),
            ("result is text", json!("ok"), json!({}), CannotTell),
            ("check is text", worked(HERE), json!("ok"), PartUnreadable),
            (
                "unknown check",
                worked(HERE),
                json!({"status": "later"}),
                PartUnreadable,
            ),
            ("partial", partial.clone(), json!({}), PartlyCopied),
            (
                "failed at an earlier setup",
                failed("auth_failed", BEFORE),
                json!({}),
                EarlierSetup,
            ),
            (
                "worked at an earlier setup",
                worked(BEFORE),
                json!({}),
                EarlierSetup,
            ),
            (
                "taken over, then on again",
                takeover.clone(),
                json!({}),
                EarlierSetup,
            ),
            // Two at once.
            (
                "check and worked",
                worked(HERE),
                check("integrity_failed"),
                CheckFailed,
            ),
            (
                "check, never ran",
                json!({}),
                check("repo_missing"),
                CheckFailed,
            ),
            (
                "check and ordinary",
                failed("timeout", HERE),
                check("auth_failed"),
                CheckFailed,
            ),
            (
                "check and a while",
                failing(3, 172_800),
                check("integrity_failed"),
                CheckFailed,
            ),
            (
                "check and partial",
                partial.clone(),
                check("integrity_failed"),
                CheckFailed,
            ),
            (
                "check and earlier",
                worked(BEFORE),
                check("integrity_failed"),
                CheckFailed,
            ),
            (
                "check and lasting",
                failed("repo_missing", HERE),
                check("integrity_failed"),
                NeedsOwner,
            ),
            ("unfinished and worked", worked(HERE), unfinished(), Working),
            (
                "overdue and worked",
                worked(HERE),
                check("timeout"),
                CheckOverdue,
            ),
            (
                "overdue and earlier",
                worked(BEFORE),
                check("timeout"),
                CheckOverdue,
            ),
            (
                "overdue and failed",
                failed("timeout", HERE),
                check("timeout"),
                TryFailed,
            ),
            (
                "overdue and partial",
                partial,
                check("timeout"),
                PartlyCopied,
            ),
        ] {
            assert_eq!(
                state_of(on(last_backup.clone(), last_verification), Some(HERE)),
                expected,
                "{name}"
            );
        }

        let mut off = on(failed("auth_failed", HERE), check("integrity_failed"));
        let mut paused = off.clone();
        paused["paused_at"] = json!(100);
        assert_eq!(state_of(paused.clone(), Some(HERE)), Paused);
        paused["enabled"] = json!(false);
        assert_eq!(state_of(paused, Some(HERE)), Off);
        off["enabled"] = json!("yes");
        assert_eq!(state_of(off.clone(), Some(HERE)), Off);
        off["enabled"] = json!(false);
        off["last_backup"] = takeover;
        assert_eq!(state_of(off, Some(HERE)), TakenOver);
    }

    #[test]
    fn what_cannot_be_read_hides_nothing_worse_and_the_summary_says_what_is_left() {
        use BackupState::*;
        let unreadable = json!({"status": "later"});
        for (name, last_backup, last_verification, expected) in [
            (
                "fine under it",
                worked(HERE),
                json!({}),
                (PartUnreadable, Working),
            ),
            (
                "overdue under it",
                worked(HERE),
                check("timeout"),
                (PartUnreadable, CheckOverdue),
            ),
            (
                "one failed try",
                failed("timeout", HERE),
                json!({}),
                (PartUnreadable, TryFailed),
            ),
            (
                "a while",
                failing(3, 172_800),
                json!({}),
                (FailingForAWhile, FailingForAWhile),
            ),
            (
                "damage",
                worked(HERE),
                check("integrity_failed"),
                (CheckFailed, CheckFailed),
            ),
            (
                "lasting",
                failed("auth_failed", HERE),
                json!({}),
                (NeedsOwner, NeedsOwner),
            ),
        ] {
            let mut damaged_pause = on(last_backup, last_verification);
            damaged_pause["paused_at"] = json!("yesterday");
            assert_eq!(answered(damaged_pause, Some(HERE)), expected, "{name}");
        }
        for (name, last_backup, last_verification, expected) in [
            ("nothing else", unreadable.clone(), json!({}), CannotTell),
            (
                "damage",
                unreadable.clone(),
                check("integrity_failed"),
                CheckFailed,
            ),
            ("overdue", unreadable, check("timeout"), CheckOverdue),
            (
                "lasting somewhere",
                failed("auth_failed", "x"),
                json!({}),
                TryFailedSomewhere,
            ),
        ] {
            let backup = on(last_backup, last_verification);
            assert_eq!(
                answered(backup, Some(HERE)),
                (CannotTell, expected),
                "{name}"
            );
        }
    }

    #[test]
    fn a_setup_that_cannot_be_named_is_never_called_working() {
        use BackupState::*;
        for (last_backup, expected) in [
            (worked(HERE), PartUnreadable),
            (json!({"status": "ok", "time": 100}), PartUnreadable),
            (failed("auth_failed", HERE), CannotTell),
            (failed("timeout", HERE), TryFailedSomewhere),
            (json!({}), NeverRan),
        ] {
            assert_eq!(
                state_of(on(last_backup.clone(), json!({})), None),
                expected,
                "{last_backup}"
            );
        }
        // Damage on record outranks a result that can't be placed.
        assert_eq!(
            state_of(on(worked(HERE), check("integrity_failed")), None),
            CheckFailed
        );
    }

    #[test]
    fn every_lasting_reason_needs_the_owner_and_every_stopping_check_is_a_failure() {
        for reason in PERSISTENT_BACKUP_REASONS {
            let backup = on(failed(reason, HERE), json!({}));
            assert_eq!(
                state_of(backup, Some(HERE)),
                BackupState::NeedsOwner,
                "{reason}"
            );
        }
        for reason in crate::VERIFICATION_INTEGRITY_REASONS {
            let backup = on(worked(HERE), check(reason));
            assert_eq!(
                state_of(backup, Some(HERE)),
                BackupState::CheckFailed,
                "{reason}"
            );
        }
    }
}
