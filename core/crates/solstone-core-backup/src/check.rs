// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The weekly check's record: what a check leaves behind, and which check says
//! something about the storage in use.

use std::path::Path;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::{
    ERROR_TEXT, HostedBinding, backup_defaults, backup_setup_fingerprint, destination_from_config,
    load_hosted_binding, offload_marked,
};

/// Check results that stop offload: the backup is damaged, gone or can't be opened.
pub const VERIFICATION_INTEGRITY_REASONS: [&str; 3] =
    ["integrity_failed", "auth_failed", "repo_missing"];

/// How long offload goes on after the last check that passed, and how long a
/// check may go without finishing before the owner hears of it.
pub const VERIFICATION_MAX_AGE_SECONDS: i64 = 14 * 86400;

const STORAGE: &str = "storage";
const UNFINISHED: &str = "unfinished";
const DAMAGED_PART: &str = "damaged_part";

// Display evidence only. Never authorizes a read, offload or deletion.
// A missing observation (including a journal from before this cache)
// says nothing about which repository holds any recording.
const OBSERVED: &str = "cache/backup-repository.json";

pub fn remember_repository(journal: &Path, storage: &str, id: Option<&str>) {
    use solstone_core_journal_io::{AtomicWriteOptions, atomic_replace};
    let bytes = json!({"storage":storage,"id":id}).to_string();
    if let Err(error) = atomic_replace(
        journal.join(OBSERVED),
        bytes.as_bytes(),
        AtomicWriteOptions { mode: Some(0o600) },
    ) {
        log::warn!("could not save backup observation: {error}");
        let _ = std::fs::remove_file(journal.join(OBSERVED));
    }
}

pub fn observed_repository(journal: &Path) -> Option<String> {
    let config = crate::get_backup_config(journal).ok()?;
    let storage = read_setup_in_use(journal, &config).storage?;
    let read: Value = serde_json::from_slice(&std::fs::read(journal.join(OBSERVED)).ok()?).ok()?;
    let id = read["id"].as_str()?;
    (read["storage"] == storage && id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| id.to_owned())
}

/// Only compare the archive's own identity, never a bucket name or a check result.
pub fn recording_storage(current: Option<&str>, recorded: Option<&str>) -> &'static str {
    match (current, recorded) {
        (Some(a), Some(b)) if a == b => "current",
        (Some(_), Some(_)) => "elsewhere",
        _ => "unknown",
    }
}

/// Own storage, named by where it is. A new key or new credentials keep it.
pub fn own_storage(repository: &str) -> String {
    storage_name(&json!(["byo", repository]))
}

/// Hosted storage, named by where it is. Reconnecting under another sign-in
/// changes the account and keeps the storage.
pub fn hosted_storage(binding: &HostedBinding) -> String {
    storage_name(&json!(["operated", binding.bucket, binding.prefix]))
}

fn storage_name(place: &Value) -> String {
    let digest = Sha256::digest(place.to_string());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// What backup uses now. Either part is `None` when it can't be named.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetupInUse {
    pub fingerprint: Option<String>,
    pub storage: Option<String>,
}

pub fn setup_in_use(config: &Map<String, Value>, binding: Option<&HostedBinding>) -> SetupInUse {
    let hosted = config.get("mode").and_then(Value::as_str) == Some("operated");
    SetupInUse {
        fingerprint: backup_setup_fingerprint(config, binding),
        storage: if hosted {
            binding.map(hosted_storage)
        } else {
            destination_from_config(config).map(|own| own_storage(&own.repository))
        },
    }
}

/// [`setup_in_use`] for merged settings already read, with the hosted link.
pub fn read_setup_in_use(journal: &Path, config: &Map<String, Value>) -> SetupInUse {
    setup_in_use(config, load_hosted_binding(journal).as_ref())
}

/// One part read by a check, and what came of it.
pub struct Check<'a> {
    pub status: &'a str,
    pub time: Value,
    pub reason: Value,
    /// The part of the data it read, whatever it found.
    pub checked_subset: Value,
    /// `None` when the check failed before it knew where to look.
    pub storage: Option<&'a str>,
    /// What the tool said, when it said anything.
    pub error_text: Option<&'a str>,
}

/// The record after `check`. Each check reads one part of the data, so damage
/// stays on record, with the date it was last found, until that part passes, or
/// until a check at another storage passes or finds something wrong. Damage from
/// before the part and the storage were recorded gives way to any pass, and to a
/// check that finds something wrong and names its storage. The other results that
/// stop offload give way to each other, never to a check that couldn't tell.
pub(crate) fn record_after(
    prior: Option<&Map<String, Value>>,
    check: Check<'_>,
) -> Map<String, Value> {
    let empty = Map::new();
    let prior = prior.unwrap_or(&empty);
    let passed = check.status == "ok";
    let stops = stops_offload(Some(check.status), check.reason.as_str());
    let kept = if passed {
        !known_to_differ(text(prior, STORAGE), check.storage)
            && damaged_part(prior).is_some_and(|part| check.checked_subset != part)
    } else {
        let replaces = stops && check.storage.is_some() && check.storage != text(prior, STORAGE);
        record_stops_offload(prior) && !replaces && (is_damage(prior) || !stops)
    };
    let unfinished = (check.status == "error" && !stops).then(|| {
        let mut unfinished = json!({
            STORAGE: check.storage,
            "since": unfinished_since(prior, &check),
            "time": check.time,
            "reason": check.reason,
        });
        // Without damage beside it, the record itself is this check's.
        if kept && let Some(said) = check.error_text {
            unfinished[ERROR_TEXT] = said.into();
        }
        unfinished
    });
    let mut record = if kept {
        let mut record = prior.clone();
        if check.reason == "integrity_failed" {
            record.insert("time".into(), check.time);
            record.remove(ERROR_TEXT);
            if let Some(said) = check.error_text {
                record.insert(ERROR_TEXT.into(), said.into());
            }
        }
        record
    } else {
        let mut record = Map::from_iter([
            ("time".into(), check.time.clone()),
            ("status".into(), Value::String(check.status.into())),
            ("reason".into(), check.reason),
            (
                "last_ok_time".into(),
                if passed {
                    check.time
                } else {
                    prior.get("last_ok_time").cloned().unwrap_or(Value::Null)
                },
            ),
            (
                "checked_subset".into(),
                if passed {
                    check.checked_subset.clone()
                } else {
                    Value::Null
                },
            ),
        ]);
        if is_damage(&record) && check.checked_subset.is_string() {
            record.insert(DAMAGED_PART.into(), check.checked_subset);
        }
        if let Some(storage) = check.storage {
            record.insert(STORAGE.into(), Value::String(storage.into()));
        }
        if let Some(said) = check.error_text {
            record.insert(ERROR_TEXT.into(), said.into());
        }
        record
    };
    match unfinished {
        Some(unfinished) => record.insert(UNFINISHED.into(), unfinished),
        None => record.remove(UNFINISHED),
    };
    record
}

/// The part a check at `storage` reads before any other: the one where the check
/// on record found damage there.
pub fn part_to_read_again<'a>(
    config: &'a Map<String, Value>,
    storage: Option<&str>,
) -> Option<&'a str> {
    let record = config.get("last_verification")?.as_object()?;
    damaged_part(record).filter(|_| !known_to_differ(text(record, STORAGE), storage))
}

/// Where the damage on record is, as "7/52". Anything else there is ignored.
fn damaged_part(record: &Map<String, Value>) -> Option<&str> {
    let part = text(record, DAMAGED_PART).filter(|_| is_damage(record))?;
    (1..=52)
        .any(|which| part == format!("{which}/52"))
        .then_some(part)
}

fn is_damage(record: &Map<String, Value>) -> bool {
    text(record, "status") == Some("error") && text(record, "reason") == Some("integrity_failed")
}

/// When this storage was last known to be fine, or since when nobody could tell.
fn unfinished_since(prior: &Map<String, Value>, check: &Check<'_>) -> Value {
    if let Some(earlier) = Unfinished::read(prior)
        && !known_to_differ(earlier.storage, check.storage)
    {
        return earlier.since.clone();
    }
    match prior.get("last_ok_time") {
        Some(passed)
            if !passed.is_null()
                && text(prior, "status") == Some("ok")
                && !known_to_differ(text(prior, STORAGE), check.storage) =>
        {
            passed.clone()
        }
        _ => check.time.clone(),
    }
}

/// A run of checks at one storage that couldn't finish.
struct Unfinished<'a> {
    storage: Option<&'a str>,
    since: &'a Value,
    time: &'a Value,
    reason: &'a Value,
    error_text: Option<&'a str>,
}

impl<'a> Unfinished<'a> {
    /// A record written before this was kept says so only by its own result.
    fn read(record: &'a Map<String, Value>) -> Option<Self> {
        let field = |of: &'a Map<String, Value>, key| of.get(key).unwrap_or(&Value::Null);
        if let Some(part) = record.get(UNFINISHED).and_then(Value::as_object) {
            return Some(Self {
                storage: text(part, STORAGE),
                since: field(part, "since"),
                time: field(part, "time"),
                reason: field(part, "reason"),
                error_text: text(part, ERROR_TEXT).or_else(|| {
                    (!record_stops_offload(record))
                        .then(|| text(record, ERROR_TEXT))
                        .flatten()
                }),
            });
        }
        let time = field(record, "time");
        (text(record, "status") == Some("error") && !record_stops_offload(record)).then(|| Self {
            storage: text(record, STORAGE),
            since: record
                .get("last_ok_time")
                .filter(|passed| !passed.is_null())
                .unwrap_or(time),
            time,
            reason: field(record, "reason"),
            error_text: text(record, ERROR_TEXT),
        })
    }

    /// Over the limit, or a start that can't be right: a clock that was once
    /// wrong must not keep this quiet.
    fn overdue(&self, now: i64) -> bool {
        self.since
            .as_i64()
            .and_then(|since| now.checked_sub(since))
            .is_none_or(|age| !(0..=VERIFICATION_MAX_AGE_SECONDS).contains(&age))
    }
}

/// What the weekly check says about the storage in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeeklyCheck<'a> {
    /// Nothing is wrong on record, or nothing was checked here.
    Clear,
    Unfinished {
        overdue: bool,
    },
    Failed {
        /// One of [`VERIFICATION_INTEGRITY_REASONS`].
        reason: &'a str,
        time: Option<i64>,
        storage: CheckedStorage,
    },
    Unreadable,
}

/// Where a check that failed was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckedStorage {
    InUse,
    /// Replaced since. It may hold the only copy of something.
    Replaced,
    /// The record is from before it named the storage. Those also called a lost
    /// connection damage.
    Unrecorded,
}

/// The one check that counts here, picked from the merged settings.
enum Counts<'a> {
    Recorded(&'a Map<String, Value>),
    Unfinished(Unfinished<'a>),
    Nothing,
    Unreadable,
}

fn counts<'a>(config: &'a Map<String, Value>, storage: Option<&str>) -> Counts<'a> {
    let Some(record) = config.get("last_verification").and_then(Value::as_object) else {
        return Counts::Unreadable;
    };
    match record.get("status") {
        None | Some(Value::Null) => return Counts::Nothing,
        Some(status) => match status.as_str() {
            Some("ok" | "skipped") => return Counts::Recorded(record),
            Some("error") => {}
            _ => return Counts::Unreadable,
        },
    }
    if record_stops_offload(record)
        && (!known_to_differ(text(record, STORAGE), storage) || offload_marked(config))
    {
        return Counts::Recorded(record);
    }
    match Unfinished::read(record) {
        Some(unfinished) if !known_to_differ(unfinished.storage, storage) => {
            Counts::Unfinished(unfinished)
        }
        _ => Counts::Nothing,
    }
}

pub(crate) fn weekly_check<'a>(
    config: &'a Map<String, Value>,
    storage: Option<&str>,
    now: i64,
) -> WeeklyCheck<'a> {
    match counts(config, storage) {
        Counts::Unreadable => WeeklyCheck::Unreadable,
        Counts::Nothing => WeeklyCheck::Clear,
        Counts::Unfinished(unfinished) => WeeklyCheck::Unfinished {
            overdue: unfinished.overdue(now),
        },
        Counts::Recorded(record) => match text(record, "reason") {
            Some(reason) if record_stops_offload(record) => WeeklyCheck::Failed {
                reason,
                time: record.get("time").and_then(Value::as_i64),
                storage: match text(record, STORAGE) {
                    None => CheckedStorage::Unrecorded,
                    checked if known_to_differ(checked, storage) => CheckedStorage::Replaced,
                    _ => CheckedStorage::InUse,
                },
            },
            _ => WeeklyCheck::Clear,
        },
    }
}

/// The last check as a page shows it: the one that counts for the storage in
/// use, or an empty record. `finished` is there, and false, on one that couldn't.
pub fn check_shown(config: &Map<String, Value>, storage: Option<&str>) -> Value {
    match counts(config, storage) {
        Counts::Recorded(record) => shown(record),
        Counts::Unfinished(unfinished) => {
            let mut shown = json!({
                "status": "error",
                "time": unfinished.time,
                "reason": unfinished.reason,
                "last_ok_time": config["last_verification"]["last_ok_time"],
                "checked_subset": null,
                "finished": false,
            });
            if let Some(said) = unfinished.error_text {
                shown[ERROR_TEXT] = said.into();
            }
            shown
        }
        Counts::Nothing => backup_defaults()["last_verification"].clone(),
        Counts::Unreadable => recorded_check(config),
    }
}

/// The recorded check as offload reads it, whichever storage it was for. What
/// the tool said stays with [`check_shown`].
pub fn check_offload_reads(config: &Map<String, Value>) -> Value {
    let mut check = recorded_check(config);
    if let Some(check) = check.as_object_mut() {
        check.remove(ERROR_TEXT);
    }
    check
}

fn recorded_check(config: &Map<String, Value>) -> Value {
    match config.get("last_verification") {
        Some(Value::Object(record)) => shown(record),
        other => other.cloned().unwrap_or(Value::Null),
    }
}

fn shown(record: &Map<String, Value>) -> Value {
    let mut shown = record.clone();
    for ours in [STORAGE, UNFINISHED, DAMAGED_PART] {
        shown.remove(ours);
    }
    if text(record, "status") == Some("error") && !record_stops_offload(record) {
        shown.insert("finished".into(), Value::Bool(false));
    }
    // Older versions called any check that failed damage, and named no storage.
    if is_damage(record) && text(record, STORAGE).is_none() {
        shown.insert("proven".into(), Value::Bool(false));
    }
    Value::Object(shown)
}

fn text<'a>(record: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    record.get(key).and_then(Value::as_str)
}

fn stops_offload(status: Option<&str>, reason: Option<&str>) -> bool {
    status == Some("error")
        && reason.is_some_and(|reason| VERIFICATION_INTEGRITY_REASONS.contains(&reason))
}

fn record_stops_offload(record: &Map<String, Value>) -> bool {
    stops_offload(text(record, "status"), text(record, "reason"))
}

/// Storage that one of the two doesn't name may be the same.
fn known_to_differ(one: Option<&str>, other: Option<&str>) -> bool {
    matches!((one, other), (Some(one), Some(other)) if one != other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BackupState, backup_answer, get_backup_config, merge_backup_config, record_checks,
    };

    const DAY: i64 = 86_400;
    const LIMIT: i64 = VERIFICATION_MAX_AGE_SECONDS;

    fn a() -> String {
        own_storage("s3:a")
    }

    fn b() -> String {
        own_storage("s3:b")
    }

    /// A check at `storage`: `ok`, or the reason it failed for. It reads the part
    /// the app would: the damaged one again, or else the first.
    fn after(
        prior: Option<&Map<String, Value>>,
        said: &str,
        time: i64,
        storage: Option<&str>,
    ) -> Map<String, Value> {
        let config = Map::from_iter([("last_verification".into(), json!(prior))]);
        let part = part_to_read_again(&config, storage).unwrap_or("1/52");
        reading(prior, said, time, storage, part)
    }

    fn reading(
        prior: Option<&Map<String, Value>>,
        said: &str,
        time: i64,
        storage: Option<&str>,
        part: &str,
    ) -> Map<String, Value> {
        let ok = said == "ok";
        let check = Check {
            status: if ok { "ok" } else { "error" },
            time: json!(time),
            reason: if ok { Value::Null } else { json!(said) },
            checked_subset: json!(part),
            storage,
            error_text: None,
        };
        record_after(prior, check)
    }

    fn records(checks: &[(&str, i64, Option<&str>)]) -> Map<String, Value> {
        let mut record = None;
        for (said, time, storage) in checks {
            record = Some(after(record.as_ref(), said, *time, *storage));
        }
        record.unwrap()
    }

    fn settings(record: &Map<String, Value>, offloaded: bool) -> Map<String, Value> {
        let mut backup = json!({"enabled": true, "last_verification": record});
        if offloaded {
            backup["last_offload"] = json!({"last_marked_time": 5});
        }
        merge_backup_config(&Map::from_iter([("backup".into(), backup)]))
    }

    /// The rule as released, before a check named its storage.
    fn released(prior: Option<&Map<String, Value>>, said: &str, time: i64) -> Map<String, Value> {
        let ok = said == "ok";
        let stops = VERIFICATION_INTEGRITY_REASONS.contains(&said);
        if let Some(prior) = prior
            && !ok
            && record_stops_offload(prior)
            && (text(prior, "reason") == Some("integrity_failed") || !stops)
        {
            return prior.clone();
        }
        let last_ok = prior.and_then(|prior| prior.get("last_ok_time")).cloned();
        Map::from_iter([
            ("time".into(), json!(time)),
            ("status".into(), json!(if ok { "ok" } else { "error" })),
            ("reason".into(), if ok { Value::Null } else { json!(said) }),
            (
                "last_ok_time".into(),
                if ok {
                    json!(time)
                } else {
                    last_ok.unwrap_or(Value::Null)
                },
            ),
        ])
    }

    /// One check: what it said, where, and the part it read.
    type Ran<'a> = (&'a str, Option<&'a str>, &'a str);

    /// Whether damage was found in a part that hasn't passed there since, with no
    /// pass at another storage either.
    fn damage_not_read_clean(ran: &[Ran<'_>]) -> bool {
        ran.iter().enumerate().any(|(index, (said, at, part))| {
            let clears = |later: &Ran<'_>| {
                later.0 == "ok" && (later.2 == *part || known_to_differ(*at, later.1))
            };
            *said == "integrity_failed" && !ran[index + 1..].iter().any(clears)
        })
    }

    /// Every run of up to three checks, or four in the full tests: each check
    /// added makes eighteen times as many.
    #[test]
    fn every_run_of_checks_stops_offload_as_released_or_for_damage_not_read_clean() {
        const LONGEST: usize = if cfg!(feature = "full-tests") { 4 } else { 3 };
        fn walk(
            now: Option<&Map<String, Value>>,
            before: Option<&Map<String, Value>>,
            ran: &mut Vec<Ran<'_>>,
            places: [Option<&'static str>; 3],
        ) {
            let time = ran.len() as i64 + 1;
            for (said, part) in [
                ("ok", "1/52"),
                ("ok", "2/52"),
                ("integrity_failed", "1/52"),
                ("integrity_failed", "2/52"),
                ("auth_failed", "1/52"),
                ("timeout", "1/52"),
            ] {
                for place in places {
                    ran.push((said, place, part));
                    let now = reading(now, said, time, place, part);
                    let before = released(before, said, time);
                    // Never looser than released, and stricter for one reason only.
                    match (record_stops_offload(&now), record_stops_offload(&before)) {
                        (true, false) => assert!(damage_not_read_clean(ran), "{ran:?}"),
                        (stops, stopped) => assert_eq!(stops, stopped, "{ran:?}"),
                    }
                    let passed = |record: &Map<String, Value>| record["last_ok_time"].as_i64();
                    assert!(passed(&now) <= passed(&before), "{ran:?}");
                    assert_eq!(now.contains_key(UNFINISHED), said == "timeout", "{ran:?}");
                    if stops_offload(Some("error"), Some(said)) && place.is_some() {
                        let config = settings(&now, false);
                        let check = weekly_check(&config, place, time);
                        assert!(matches!(check, WeeklyCheck::Failed { .. }), "{ran:?}");
                    }
                    if ran.len() < LONGEST {
                        walk(Some(&now), Some(&before), ran, places);
                    }
                    ran.pop();
                }
            }
        }
        walk(None, None, &mut Vec::new(), [Some("a"), Some("b"), None]);
    }

    #[test]
    fn damage_is_forgotten_only_once_the_part_it_was_in_reads_clean() {
        let (at_a, at_b) = (a(), b());
        let (a, b) = (Some(at_a.as_str()), Some(at_b.as_str()));
        let damaged = reading(None, "integrity_failed", 1, a, "7/52");
        let again = |record: &Map<String, Value>, storage| {
            part_to_read_again(&settings(record, false), storage).map(str::to_owned)
        };
        assert_eq!(again(&damaged, a).as_deref(), Some("7/52"));
        assert_eq!(again(&damaged, None).as_deref(), Some("7/52"));
        assert_eq!(again(&damaged, b), None);
        // Another part, then one that couldn't finish: still damaged, still that part.
        let other = reading(Some(&damaged), "ok", 2, a, "8/52");
        assert_eq!(other, damaged);
        // Found again, it has a new date, wherever that check looked.
        for part in ["7/52", "8/52"] {
            let found = reading(Some(&damaged), "integrity_failed", 2, a, part);
            let mut dated = damaged.clone();
            dated.insert("time".into(), json!(2));
            assert_eq!(found, dated);
        }
        let unsure = after(Some(&other), "timeout", 3, a);
        assert_eq!(again(&unsure, a).as_deref(), Some("7/52"));
        for clean in [
            reading(Some(&unsure), "ok", 4, a, "7/52"),
            reading(Some(&unsure), "ok", 4, b, "8/52"),
        ] {
            assert_eq!(clean["status"], "ok");
            assert_eq!(clean["last_ok_time"], 4);
            assert_eq!(again(&clean, a), None);
            assert!(!clean.contains_key(DAMAGED_PART));
        }
        // An older record doesn't know the part, and one that can't be right is ignored.
        let mut older = released(None, "integrity_failed", 1);
        assert_eq!(again(&older, a), None);
        assert_eq!(reading(Some(&older), "ok", 2, a, "8/52")["status"], "ok");
        for part in [
            json!("0/52"),
            json!("53/52"),
            json!("7"),
            json!("+7/52"),
            json!("07/52"),
            json!("1/1"),
            json!("--x/52"),
            json!(7),
        ] {
            older.insert(DAMAGED_PART.into(), part);
            assert_eq!(again(&older, a), None);
        }
        // Only damage has a part to go back to.
        let refused = reading(None, "auth_failed", 1, a, "7/52");
        assert_eq!(again(&refused, a), None);
        assert_eq!(reading(Some(&refused), "ok", 2, a, "8/52")["status"], "ok");
    }

    #[test]
    fn damage_at_replaced_storage_counts_only_when_it_may_hold_the_only_copy() {
        let damaged = records(&[("ok", 1, Some(&a())), ("integrity_failed", 2, Some(&a()))]);
        let at_a = WeeklyCheck::Failed {
            reason: "integrity_failed",
            time: Some(2),
            storage: CheckedStorage::InUse,
        };
        let replaced = WeeklyCheck::Failed {
            reason: "integrity_failed",
            time: Some(2),
            storage: CheckedStorage::Replaced,
        };
        // Nothing was ever offloaded: quiet at B, back again at A.
        let kept = settings(&damaged, false);
        assert_eq!(weekly_check(&kept, Some(&b()), 3), WeeklyCheck::Clear);
        assert_eq!(check_shown(&kept, Some(&b()))["status"], Value::Null);
        assert_eq!(weekly_check(&kept, Some(&a()), 3), at_a);
        assert_eq!(check_shown(&kept, Some(&a()))["reason"], "integrity_failed");
        // Offload stays stopped, and its own row says why.
        assert_eq!(check_offload_reads(&kept)["reason"], "integrity_failed");
        // A storage that can't be named now may be the damaged one.
        assert!(matches!(
            weekly_check(&kept, None, 3),
            WeeklyCheck::Failed { .. }
        ));

        // Something was offloaded: it follows until a check passes at B.
        let mut record = damaged.clone();
        for said in ["timeout", "timeout"] {
            let offloaded = settings(&record, true);
            assert_eq!(weekly_check(&offloaded, Some(&b()), 3), replaced);
            assert_eq!(
                check_shown(&offloaded, Some(&b()))["reason"],
                "integrity_failed"
            );
            record = after(Some(&record), said, 3, Some(&b()));
        }
        record = after(Some(&record), "ok", 4, Some(&b()));
        assert_eq!(
            weekly_check(&settings(&record, true), Some(&b()), 5),
            WeeklyCheck::Clear
        );
        // The mark counts in the form an older release wrote, too.
        let mut older = settings(&damaged, false);
        older.insert("last_offload".into(), json!({"files_marked": 2}));
        assert_eq!(weekly_check(&older, Some(&b()), 3), replaced);
    }

    #[test]
    fn damage_with_no_storage_on_record_counts_everywhere_until_a_check_names_it() {
        let released = released(None, "integrity_failed", 2);
        for storage in [Some(a()), Some(b()), None] {
            assert_eq!(
                weekly_check(&settings(&released, false), storage.as_deref(), 3),
                WeeklyCheck::Failed {
                    reason: "integrity_failed",
                    time: Some(2),
                    storage: CheckedStorage::Unrecorded,
                }
            );
        }
        // One that couldn't finish doesn't settle it. One that finds damage does.
        let unsure = after(Some(&released), "timeout", 4, Some(&a()));
        assert_eq!(unsure["time"], 2);
        let found = after(Some(&unsure), "integrity_failed", 5, Some(&a()));
        assert_eq!(found["time"], 5);
        assert_eq!(
            weekly_check(&settings(&found, false), Some(&a()), 6),
            WeeklyCheck::Failed {
                reason: "integrity_failed",
                time: Some(5),
                storage: CheckedStorage::InUse,
            }
        );
    }

    #[test]
    fn a_check_that_cannot_finish_waits_fourteen_days_from_the_last_pass_here() {
        let (at_a, at_b) = (a(), b());
        let (a, b) = (Some(at_a.as_str()), Some(at_b.as_str()));
        let start = 1_000_000;
        // The checks, and when the count at the last one's storage started.
        for (name, checks, since) in [
            (
                "after a pass here",
                vec![("ok", start, a), ("timeout", start + 7 * DAY, a)],
                start,
            ),
            ("never passed", vec![("timeout", start, a)], start),
            (
                "again, and again",
                vec![
                    ("ok", start, a),
                    ("locked", start + 7 * DAY, a),
                    ("timeout", start + 13 * DAY, a),
                ],
                start,
            ),
            (
                "first here after a pass elsewhere",
                vec![("ok", start, a), ("timeout", start + 7 * DAY, b)],
                start + 7 * DAY,
            ),
            (
                "first here after damage elsewhere",
                vec![
                    ("integrity_failed", start, a),
                    ("timeout", start + 7 * DAY, b),
                ],
                start + 7 * DAY,
            ),
            (
                "first here after one elsewhere",
                vec![("timeout", start, a), ("timeout", start + 7 * DAY, b)],
                start + 7 * DAY,
            ),
            (
                "before it knew the storage",
                vec![("ok", start, a), ("timeout", start + 7 * DAY, None)],
                start,
            ),
        ] {
            let config = settings(&records(&checks), false);
            let storage = checks.last().unwrap().2.or(a);
            let at = |now| weekly_check(&config, storage, now);
            assert_eq!(
                at(since + LIMIT),
                WeeklyCheck::Unfinished { overdue: false },
                "{name}"
            );
            assert_eq!(
                at(since + LIMIT + 1),
                WeeklyCheck::Unfinished { overdue: true },
                "{name}"
            );
            let shown = check_shown(&config, storage);
            assert_eq!(shown["finished"], false, "{name}");
            assert_eq!(shown["reason"], "timeout", "{name}");
            // A pass ends it.
            let passed = after(Some(&records(&checks)), "ok", start + 14 * DAY, storage);
            let passed = settings(&passed, false);
            assert_eq!(
                weekly_check(&passed, storage, start + 90 * DAY),
                WeeklyCheck::Clear
            );
        }
        // Moved on before anything was checked at the new storage.
        let config = settings(&records(&[("timeout", start, a)]), false);
        assert_eq!(
            weekly_check(&config, b, start + 90 * DAY),
            WeeklyCheck::Clear
        );
        assert_eq!(check_shown(&config, b)["status"], Value::Null);
    }

    #[test]
    fn an_unfinished_check_from_a_released_version_counts_from_its_own_record() {
        let limit = |record: &Map<String, Value>, since: i64| {
            let config = settings(record, false);
            let at = |now| weekly_check(&config, Some(&a()), now);
            assert_eq!(
                at(since + LIMIT),
                WeeklyCheck::Unfinished { overdue: false }
            );
            assert_eq!(
                at(since + LIMIT + 1),
                WeeklyCheck::Unfinished { overdue: true }
            );
            assert_eq!(check_shown(&config, Some(&a()))["finished"], false);
            assert_eq!(check_offload_reads(&config)["finished"], false);
        };
        let never_passed = released(None, "timeout", 1_000);
        limit(&never_passed, 1_000);
        let passed = released(Some(&released(None, "ok", 500)), "timeout", 1_000);
        limit(&passed, 500);
        // The next one here goes on from there.
        limit(&after(Some(&passed), "timeout", 2_000, Some(&a())), 500);
    }

    #[test]
    fn a_start_that_cannot_be_right_is_overdue_and_an_unreadable_check_is_neither() {
        for since in [json!(200), json!("yesterday"), Value::Null] {
            let record = json!({
                "status": "error", "reason": "timeout", "time": 100,
                "unfinished": {"since": since, "time": 100, "reason": "timeout"},
            });
            let config = settings(record.as_object().unwrap(), false);
            assert_eq!(
                weekly_check(&config, None, 100),
                WeeklyCheck::Unfinished { overdue: true },
                "{since}"
            );
        }
        for record in [
            json!("ok"),
            json!({"status": "later", "storage": "x"}),
            json!({"status": 4}),
        ] {
            let mut config = settings(&Map::new(), false);
            config.insert("last_verification".into(), record.clone());
            assert_eq!(
                weekly_check(&config, None, 100),
                WeeklyCheck::Unreadable,
                "{record}"
            );
            assert_eq!(
                check_shown(&config, None)["status"],
                record["status"],
                "{record}"
            );
        }
    }

    #[test]
    fn what_the_tool_said_stays_with_the_check_it_was_said_in() {
        let at = a();
        let mut record = None;
        // Each check, then what the record and the page say after it, and what is
        // kept beside damage that stays.
        for (said, error_text, on_record, on_page, beside) in [
            ("timeout", None, None, None, None),
            (
                "failed",
                Some("refused"),
                Some("refused"),
                Some("refused"),
                None,
            ),
            (
                "integrity_failed",
                Some("pack 1"),
                Some("pack 1"),
                Some("pack 1"),
                None,
            ),
            (
                "failed",
                Some("no route"),
                Some("pack 1"),
                Some("pack 1"),
                Some("no route"),
            ),
            ("timeout", None, Some("pack 1"), Some("pack 1"), None),
            (
                "integrity_failed",
                Some("pack 2"),
                Some("pack 2"),
                Some("pack 2"),
                None,
            ),
            ("integrity_failed", None, None, None, None),
            ("ok", None, None, None, None),
        ] {
            let ok = said == "ok";
            let check = Check {
                status: if ok { "ok" } else { "error" },
                time: json!(DAY),
                reason: if ok { Value::Null } else { json!(said) },
                checked_subset: json!("1/52"),
                storage: Some(&at),
                error_text,
            };
            let after = record_after(record.as_ref(), check);
            assert_eq!(text(&after, ERROR_TEXT), on_record, "{said}");
            let kept = after.get(UNFINISHED).and_then(Value::as_object);
            assert_eq!(
                kept.and_then(|kept| text(kept, ERROR_TEXT)),
                beside,
                "{said}"
            );
            let config = settings(&after, false);
            let shown = check_shown(&config, Some(&at));
            assert_eq!(shown[ERROR_TEXT].as_str(), on_page, "{said}");
            assert!(check_offload_reads(&config).get(ERROR_TEXT).is_none());
            record = Some(after);
        }
        // Damage at a storage since replaced isn't this check's either.
        let there = b();
        let check = |storage, reason: &str, error_text| Check {
            status: "error",
            time: json!(DAY),
            reason: json!(reason),
            checked_subset: json!("1/52"),
            storage,
            error_text,
        };
        let damaged = record_after(None, check(Some(&at), "integrity_failed", Some("pack 1")));
        let moved = record_after(Some(&damaged), check(Some(&there), "timeout", None));
        let shown = check_shown(&settings(&moved, false), Some(&there));
        assert_eq!(shown["reason"], "timeout");
        assert!(shown.get(ERROR_TEXT).is_none());
    }

    #[test]
    fn a_page_never_gets_the_name_of_a_storage() {
        let record = records(&[
            ("integrity_failed", 1, Some(&a())),
            ("timeout", 2, Some(&a())),
        ]);
        assert_eq!(record[STORAGE], a());
        let config = settings(&record, false);
        for shown in [
            check_shown(&config, Some(&a())),
            check_shown(&config, Some(&b())),
            check_offload_reads(&config),
        ] {
            assert!(!shown.to_string().contains(&a()), "{shown}");
            assert!(shown.get(UNFINISHED).is_none(), "{shown}");
            assert!(shown.get(DAMAGED_PART).is_none(), "{shown}");
        }
        // The damage is what offload's row shows, not the check beside it.
        assert_eq!(check_offload_reads(&config)["reason"], "integrity_failed");
        assert!(check_offload_reads(&config).get("finished").is_none());
    }

    #[test]
    fn a_page_is_told_when_the_damage_on_record_was_never_proven() {
        let older = records(&[("integrity_failed", 1, None)]);
        let found = records(&[("integrity_failed", 1, Some(&a()))]);
        for (record, proven) in [(older, Some(false)), (found, None)] {
            let config = settings(&record, false);
            for shown in [
                check_shown(&config, Some(&a())),
                check_offload_reads(&config),
            ] {
                let said = shown.get("proven").and_then(Value::as_bool);
                assert_eq!(said, proven, "{shown}");
            }
        }
    }

    #[test]
    fn a_check_of_two_parts_is_recorded_whole_or_not_at_all() {
        let journal = tempfile::tempdir().unwrap();
        let storage = a();
        let read = |status, reason, part: &str| Check {
            status,
            time: json!(9),
            reason,
            checked_subset: json!(part),
            storage: Some(&storage),
            error_text: None,
        };
        let damaged = |part| read("error", json!("integrity_failed"), part);
        let recorded = || get_backup_config(journal.path()).unwrap()["last_verification"].clone();
        record_checks(journal.path(), vec![damaged("7/52")]).unwrap();

        let before = recorded();
        let unknown = read("later", Value::Null, "8/52");
        let passed = || read("ok", Value::Null, "7/52");
        assert!(record_checks(journal.path(), vec![passed(), unknown]).is_err());
        assert_eq!(recorded(), before);

        record_checks(journal.path(), vec![passed(), damaged("8/52")]).unwrap();
        assert_eq!(recorded()["status"], "error");
        assert_eq!(recorded()["damaged_part"], "8/52");
    }

    #[test]
    fn hosted_storage_keeps_its_name_when_it_is_linked_again() {
        let binding = |account: &str, prefix: &str| HostedBinding {
            broker_endpoint: "http://127.0.0.1:9".into(),
            account_id: account.into(),
            instance_id: format!("{account}-instance"),
            bucket: "bucket".into(),
            prefix: prefix.into(),
            broker_token: format!("{account}-token"),
        };
        let first = hosted_storage(&binding("first", "owner/journal"));
        assert_eq!(first, hosted_storage(&binding("second", "owner/journal")));
        assert_ne!(first, hosted_storage(&binding("first", "owner/other")));
        assert_ne!(
            own_storage("s3:bucket"),
            hosted_storage(&binding("first", "s3:bucket"))
        );
    }

    #[test]
    fn a_new_key_or_new_credentials_keep_what_a_check_found() {
        let config = |key: &str, secret: &str, repository: &str| {
            let backup = json!({
                "enabled": true, "mode": "byo", "daily_key": key,
                "recovery_key": "ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWX",
                "destination": {"repository": repository, "backend": "s3", "credentials": {"secret": secret}},
                "last_verification": records(&[("integrity_failed", 1, Some(&a()))]),
            });
            merge_backup_config(&Map::from_iter([("backup".into(), backup)]))
        };
        let state = |config: &Map<String, Value>| {
            backup_answer(config, &setup_in_use(config, None), 2).state
        };
        assert_eq!(
            state(&config("one", "one", "s3:a")),
            BackupState::CheckFailed
        );
        assert_eq!(
            state(&config("two", "two", "s3:a")),
            BackupState::CheckFailed
        );
        assert_eq!(state(&config("one", "one", "s3:b")), BackupState::NeverRan);
    }
}
