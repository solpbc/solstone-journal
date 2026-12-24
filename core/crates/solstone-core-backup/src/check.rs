// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The weekly check's record: what a check leaves behind.

use std::path::Path;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::{HostedBinding, destination_from_config, load_hosted_binding};

/// Check results that stop offload: the backup is damaged, gone or can't be opened.
pub const VERIFICATION_INTEGRITY_REASONS: [&str; 3] =
    ["integrity_failed", "auth_failed", "repo_missing"];

const STORAGE: &str = "storage";
const DAMAGED_PART: &str = "damaged_part";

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

/// The storage backup uses now, for merged settings. `None` when it can't be named.
pub fn storage_in_use(journal: &Path, config: &Map<String, Value>) -> Option<String> {
    if config.get("mode").and_then(Value::as_str) == Some("operated") {
        load_hosted_binding(journal).as_ref().map(hosted_storage)
    } else {
        destination_from_config(config).map(|own| own_storage(&own.repository))
    }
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
    if kept {
        let mut record = prior.clone();
        if check.reason == "integrity_failed" {
            record.insert("time".into(), check.time);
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
        record
    }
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

/// The recorded check as a page gets it: without the storage it was for and the
/// part it was in.
pub fn check_shown(config: &Map<String, Value>) -> Value {
    let mut shown = config
        .get("last_verification")
        .cloned()
        .unwrap_or(Value::Null);
    if let Some(record) = shown.as_object_mut() {
        record.remove(STORAGE);
        record.remove(DAMAGED_PART);
    }
    shown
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
    use crate::{get_backup_config, record_checks};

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
        };
        record_after(prior, check)
    }

    fn settings(record: &Map<String, Value>) -> Map<String, Value> {
        Map::from_iter([("last_verification".into(), json!(record))])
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

    #[test]
    fn every_run_of_checks_stops_offload_as_released_or_for_damage_not_read_clean() {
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
                    if ran.len() < 4 {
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
            part_to_read_again(&settings(record), storage).map(str::to_owned)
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
    fn a_page_never_gets_the_name_of_a_storage() {
        let record = reading(None, "integrity_failed", 1, Some(&a()), "7/52");
        assert_eq!(record[STORAGE], a());
        let shown = check_shown(&settings(&record));
        assert_eq!(shown["reason"], "integrity_failed");
        assert!(shown.get(STORAGE).is_none() && shown.get(DAMAGED_PART).is_none());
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
}
