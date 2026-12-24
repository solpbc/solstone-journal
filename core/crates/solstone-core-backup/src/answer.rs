// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether backup is working, answered once from what is recorded.
//!
//! Every place that tells the owner reads this and only chooses its words. What
//! backup is doing right now isn't recorded, so it isn't here.

use std::path::Path;

use serde_json::{Map, Value};

use crate::{
    FAILED_ATTEMPTS, FAILING_SINCE, VERIFICATION_INTEGRITY_REASONS, VERIFICATION_STATUSES,
    backup_paused_at, backup_setup_fingerprint, load_hosted_binding,
};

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupState {
    /// Off because another copy of this journal took the backup over.
    TakenOver,
    Off,
    Paused,
    /// What is recorded can't be read, or can't be tied to this setup.
    CannotTell,
    /// The latest try failed for a reason that lasts until the owner acts.
    NeedsOwner,
    /// The weekly check found the backup damaged, gone or impossible to open.
    CheckFailed,
    FailingForAWhile,
    TryFailed,
    /// The latest try failed, and which setup it was at isn't known.
    TryFailedSomewhere,
    PartlyCopied,
    CheckUnfinished,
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

/// The weekly check, as recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeeklyCheck<'a> {
    Clear,
    Unfinished,
    /// One of [`VERIFICATION_INTEGRITY_REASONS`].
    Failed(&'a str),
    Unreadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackupAnswer<'a> {
    pub state: BackupState,
    pub latest: LatestTry<'a>,
    pub setup: TrySetup,
    pub check: WeeklyCheck<'a>,
}

/// The fingerprint of the setup backup uses now, for merged settings.
pub fn current_backup_setup(journal: &Path, config: &Map<String, Value>) -> Option<String> {
    let binding = (config.get("mode").and_then(Value::as_str) == Some("operated"))
        .then(|| load_hosted_binding(journal))
        .flatten();
    backup_setup_fingerprint(config, binding.as_ref())
}

/// Answer from merged settings. A switch that isn't on counts as off: a caller
/// that must not take damage for a choice asks `damaged_backup_setting` first.
pub fn backup_answer<'a>(
    config: &'a Map<String, Value>,
    current_setup: Option<&str>,
) -> BackupAnswer<'a> {
    let latest = latest_try(config.get("last_backup"));
    let setup = try_setup(config.get("last_backup"), current_setup);
    let check = weekly_check(config.get("last_verification"));
    BackupAnswer {
        state: state(config, current_setup, latest, setup, check),
        latest,
        setup,
        check,
    }
}

fn state(
    config: &Map<String, Value>,
    current_setup: Option<&str>,
    latest: LatestTry<'_>,
    setup: TrySetup,
    check: WeeklyCheck<'_>,
) -> BackupState {
    if config.get("enabled") != Some(&Value::Bool(true)) {
        return if taken_over(config.get("last_backup")) {
            BackupState::TakenOver
        } else {
            BackupState::Off
        };
    }
    if backup_paused_at(config).is_some() {
        return BackupState::Paused;
    }
    let lasting = matches!(latest, LatestTry::Failed { reason: Some(reason), .. }
        if PERSISTENT_BACKUP_REASONS.contains(&reason));
    let unreadable = config
        .get("paused_at")
        .is_some_and(|paused| !paused.is_null())
        || latest == LatestTry::Unreadable
        || check == WeeklyCheck::Unreadable;
    if unreadable || (lasting && setup == TrySetup::Unknown) {
        return BackupState::CannotTell;
    }
    if lasting && setup == TrySetup::Current {
        return BackupState::NeedsOwner;
    }
    if matches!(check, WeeklyCheck::Failed(_)) {
        return BackupState::CheckFailed;
    }
    // Hosted backup whose saved link is gone never runs and records nothing,
    // so its last result says nothing about now.
    let worked = matches!(latest, LatestTry::Worked | LatestTry::Partial);
    if worked && (setup == TrySetup::Unknown || current_setup.is_none()) {
        return BackupState::CannotTell;
    }
    match (latest, setup) {
        (LatestTry::Failed { for_a_while, .. }, TrySetup::Current) => {
            if for_a_while {
                BackupState::FailingForAWhile
            } else {
                BackupState::TryFailed
            }
        }
        (LatestTry::Failed { .. }, TrySetup::Unrecorded | TrySetup::Unknown) => {
            BackupState::TryFailedSomewhere
        }
        (LatestTry::Partial, TrySetup::Current | TrySetup::Unrecorded) => BackupState::PartlyCopied,
        _ if check == WeeklyCheck::Unfinished => BackupState::CheckUnfinished,
        (LatestTry::Never, _) => BackupState::NeverRan,
        (_, TrySetup::Earlier) => BackupState::EarlierSetup,
        _ => BackupState::Working,
    }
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

fn weekly_check(last_verification: Option<&Value>) -> WeeklyCheck<'_> {
    let Some(last) = last_verification.and_then(Value::as_object) else {
        return WeeklyCheck::Unreadable;
    };
    match last.get("status") {
        None | Some(Value::Null) => WeeklyCheck::Clear,
        Some(status) => match status.as_str() {
            Some("error") => last
                .get("reason")
                .and_then(Value::as_str)
                .filter(|reason| VERIFICATION_INTEGRITY_REASONS.contains(reason))
                .map_or(WeeklyCheck::Unfinished, WeeklyCheck::Failed),
            Some(status) if VERIFICATION_STATUSES.contains(&status) => WeeklyCheck::Clear,
            _ => WeeklyCheck::Unreadable,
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

    fn state_of(backup: Value, current: Option<&str>) -> BackupState {
        let config = merge_backup_config(&Map::from_iter([("backup".to_owned(), backup)]));
        backup_answer(&config, current).state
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
            ("worked, damaged setup", worked("x"), json!({}), CannotTell),
            (
                "unknown result",
                json!({"status": "later"}),
                json!({}),
                CannotTell,
            ),
            ("result is text", json!("ok"), json!({}), CannotTell),
            ("check is text", worked(HERE), json!("ok"), CannotTell),
            (
                "unknown check",
                worked(HERE),
                json!({"status": "later"}),
                CannotTell,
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
                NeverRan,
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
            (
                "unfinished and worked",
                worked(HERE),
                check("timeout"),
                CheckUnfinished,
            ),
            (
                "unfinished and earlier",
                worked(BEFORE),
                check("timeout"),
                CheckUnfinished,
            ),
            (
                "unfinished and failed",
                failed("timeout", HERE),
                check("timeout"),
                TryFailed,
            ),
            (
                "unfinished and partial",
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
        paused["paused_at"] = json!("yesterday");
        assert_eq!(state_of(paused.clone(), Some(HERE)), CannotTell);
        paused["enabled"] = json!(false);
        assert_eq!(state_of(paused, Some(HERE)), Off);
        off["enabled"] = json!("yes");
        assert_eq!(state_of(off.clone(), Some(HERE)), Off);
        off["enabled"] = json!(false);
        off["last_backup"] = takeover;
        assert_eq!(state_of(off, Some(HERE)), TakenOver);
    }

    #[test]
    fn a_setup_that_cannot_be_named_is_never_called_working() {
        use BackupState::*;
        for (last_backup, expected) in [
            (worked(HERE), CannotTell),
            (json!({"status": "ok", "time": 100}), CannotTell),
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
        for reason in VERIFICATION_INTEGRITY_REASONS {
            let config = merge_backup_config(&Map::from_iter([(
                "backup".to_owned(),
                on(worked(HERE), check(reason)),
            )]));
            let answer = backup_answer(&config, Some(HERE));
            assert_eq!(answer.state, BackupState::CheckFailed, "{reason}");
            assert_eq!(answer.check, WeeklyCheck::Failed(reason));
        }
    }
}
