// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A facet's declaration owns the suggestion. Only an explicit owner write
//! changes the separate description. Reservations survive failed inference.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::{Span, civil::Date};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_journal_io::{JsonWriteOptions, contained_path, write_json};
use solstone_core_time::day_key;

use super::{
    facet_id::is_well_formed_facet_id, load_activity_records_strict,
    observe_declared_facet_inventory, observe_facet_declaration, write::save_facet_declaration,
};
use crate::hold_facet_trust_lock;

const LEDGER: &str = "awareness/facet_descriptions.json";
const DAILY_LIMIT: usize = 2;

#[derive(Serialize, Deserialize, Default)]
struct Ledger {
    attempts: BTreeMap<String, Date>,
}

#[derive(PartialEq)]
struct Candidate {
    facet: String,
    id: String,
    last_success: Option<Date>,
    input: Value,
}

fn packet(root: &Path, facet: &str, title: &str, today: Date, last: Option<Date>) -> Option<Value> {
    let mut days = Vec::new();
    for offset in 1..=28 {
        let date = today.checked_sub(Span::new().days(offset)).ok()?;
        let Ok(rows) = load_activity_records_strict(root, facet, &day_key(date), false) else {
            log::warn!("facet description deferred after activity read failure");
            return None;
        };
        let mut lines = Vec::new();
        for row in rows {
            if row.get("cancelled") == Some(&Value::Bool(true))
                || !row
                    .get("segments")
                    .and_then(Value::as_array)
                    .is_some_and(|s| !s.is_empty())
            {
                continue;
            }
            let Some(text) = row.get("description").and_then(Value::as_str) else {
                continue;
            };
            let line: String = text
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(180)
                .collect();
            if !line.is_empty() && !lines.contains(&line) {
                lines.push(line);
            }
        }
        if lines.is_empty() {
            continue;
        }
        // Success used closed days only, so that day's activity is fresh.
        if days.is_empty() && last.is_some_and(|success| date < success) {
            return None;
        }
        if lines.len() > 3 {
            lines = vec![
                lines[0].clone(),
                lines[lines.len() / 2].clone(),
                lines[lines.len() - 1].clone(),
            ];
        }
        days.push(lines);
        if days.len() == 10 {
            break;
        }
    }
    (days.len() >= 3)
        .then(|| json!({"days": days, "title": title.chars().take(180).collect::<String>()}))
}

fn reserve(root: &Path, today: Date) -> Result<Option<Candidate>, &'static str> {
    let _lock = hold_facet_trust_lock(root).map_err(|_| "lock")?;
    let path = contained_path(root, LEDGER).map_err(|_| "path")?;
    // Never quarantine a bad ledger or treat an empty file as a new day.
    let mut ledger: Ledger = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "decode")?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ledger::default(),
        Err(_) => return Err("read"),
    };
    if ledger.attempts.values().any(|d| *d > today)
        || ledger.attempts.values().filter(|d| **d == today).count() >= DAILY_LIMIT
    {
        return Ok(None);
    }
    let week_ago = today.checked_sub(Span::new().days(7)).map_err(|_| "date")?;
    let mut queue = Vec::new();
    for facet in observe_declared_facet_inventory(root)
        .map_err(|_| "inventory")?
        .enabled
    {
        let Ok(Some(d)) = observe_facet_declaration(root, &facet) else {
            continue;
        };
        let Some(id) = d.value()["id"]
            .as_str()
            .filter(|id| is_well_formed_facet_id(id))
        else {
            continue;
        };
        let attempted = ledger.attempts.get(id).copied();
        let Ok(last) = serde_json::from_value::<Option<Date>>(d.value()["description_day"].clone())
        else {
            continue;
        };
        if attempted == Some(today) || last.is_some_and(|day| day > week_ago) {
            continue;
        }
        queue.push((
            attempted,
            !d.description.trim().is_empty(),
            last,
            facet,
            id.to_owned(),
            d.title,
        ));
    }
    queue.sort();
    for (_, _, last_success, facet, id, title) in queue {
        let Some(input) = packet(root, &facet, &title, today, last_success) else {
            continue;
        };
        ledger.attempts.insert(id.clone(), today);
        write_json(
            &path,
            &ledger,
            JsonWriteOptions {
                mode: Some(0o600),
                indent: Some(2),
                sort_keys: false,
            },
        )
        .map_err(|_| "write")?;
        return Ok(Some(Candidate {
            facet,
            id,
            last_success,
            input,
        }));
    }
    Ok(None)
}

fn publish(
    root: &Path,
    today: Date,
    job: Candidate,
    text: &str,
    cancelled: &dyn Fn() -> bool,
) -> Option<()> {
    let _lock = hold_facet_trust_lock(root).ok()?;
    let d = observe_facet_declaration(root, &job.facet).ok()??;
    if d.muted == Some(true)
        || d.value()["id"] != job.id
        || d.value()["description_day"] != json!(job.last_success)
        || packet(root, &job.facet, &d.title, today, job.last_success)? != job.input
        || cancelled()
    {
        return None;
    }
    let mut value = d.into_value();
    value["description_suggestion"] = json!(text);
    value["description_day"] = json!(today);
    save_facet_declaration(root, &job.facet, &value).ok()
}

/// Reserve one slot at a time under the journal lock. No lock spans inference.
pub fn tend(
    root: &Path,
    today: Date,
    cancelled: &dyn Fn() -> bool,
    mut generate: impl FnMut(&Value) -> Option<String>,
) {
    for _ in 0..DAILY_LIMIT {
        if cancelled() {
            break;
        }
        let job = match reserve(root, today) {
            Ok(Some(job)) => job,
            Ok(None) => break,
            Err(operation) => {
                log::warn!("facet description reservation failed during {operation}");
                break;
            }
        };
        if cancelled() {
            break;
        }
        if let Some(text) = generate(&job.input)
            && !text.trim().is_empty()
            && text.chars().count() <= 100
            && !text.contains(['\n', '\r'])
            && publish(root, today, job, text.trim(), cancelled).is_some()
        {
            continue;
        }
        log::warn!("facet description deferred");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{create_facet, read_facet_declaration, update_facet};
    use std::fs;

    fn day(n: i8) -> Date {
        Date::constant(2026, 12, n)
    }
    fn activity(root: &Path, facet: &str, n: i8, text: &str) {
        let dir = root.join("facets").join(facet).join("activities");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{}.jsonl", day_key(day(n)))),
            json!({"id":"a","description":text,"segments":["one"]}).to_string(),
        )
        .unwrap();
    }
    fn setup(root: &Path, facet: &str, owner: &str) {
        create_facet(root, facet, facet, owner, "blue", "", None).unwrap();
        for n in 1..=3 {
            activity(root, facet, n, " rehearsing   music ");
        }
    }
    fn read(root: &Path, facet: &str) -> String {
        read_facet_declaration(root, facet)
            .unwrap()
            .unwrap()
            .description
    }

    #[test]
    fn keep_survives_refresh_and_clear_restores_latest_suggestion() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        setup(root, "band", "");
        tend(root, day(4), &|| false, |input| {
            assert_eq!(
                input,
                &json!({"title":"band","days":[["rehearsing music"],["rehearsing music"],["rehearsing music"]]})
            );
            Some("music".into())
        });
        assert_eq!(read(root, "band"), "music");
        let save = |desc| update_facet(root, "band", "band", desc, "blue", "", None).unwrap();
        save(Some("music"));
        tend(root, day(11), &|| false, |_| panic!("no fresh evidence"));
        activity(root, "band", 5, "writing music");
        tend(root, day(10), &|| false, |_| panic!("too early"));
        tend(root, day(11), &|| false, |_| Some("songwriting".into()));
        save(None);
        let roster = || {
            crate::clues_roster::compute_facet_clues_roster(root)
                .unwrap()
                .facets[0]
                .description
                .clone()
        };
        assert_eq!(roster(), "music");
        save(Some(""));
        assert_eq!(read(root, "band"), "songwriting");
        assert_eq!(roster(), "songwriting");
    }

    #[test]
    fn concurrent_attempts_count_failures_rotate_and_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for facet in ["a", "b", "c"] {
            setup(root, facet, "");
        }
        let seen = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    tend(root, day(4), &|| false, |v| {
                        seen.lock().unwrap().push(v["title"].clone());
                        None
                    })
                });
            }
        });
        assert_eq!(seen.lock().unwrap().len(), 2);
        tend(root, day(5), &|| false, |v| {
            seen.lock().unwrap().push(v["title"].clone());
            None
        });
        assert_eq!(seen.lock().unwrap()[2], "c");
        fs::write(root.join(LEDGER), "malformed-private-sentinel").unwrap();
        for _ in 0..2 {
            assert_eq!(reserve(root, day(6)).err(), Some("decode"));
            tend(root, day(6), &|| false, |_| panic!("bad budget"));
        }
    }

    #[test]
    fn rechecks_input_and_preserves_concurrent_owner_write() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        setup(root, "a", "existing");
        setup(root, "b", "");
        tend(root, day(4), &|| false, |v| {
            if v["title"] == "a" {
                update_facet(root, "a", "a", Some("chosen"), "blue", "", None).unwrap();
            } else {
                activity(root, "b", 2, "different");
            }
            Some("draft".into())
        });
        assert_eq!(read(root, "a"), "chosen");
        assert_eq!(read(root, "b"), "");
        let a = observe_facet_declaration(root, "a").unwrap().unwrap();
        assert_eq!(a.value()["description_suggestion"], "draft");
    }

    #[test]
    fn sparse_or_damaged_evidence_and_bad_output_leave_previous_value() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        setup(root, "a", "");
        tend(root, day(4), &|| false, |_| Some("music".into()));
        activity(root, "a", 5, "new");
        setup(root, "b", "");
        fs::write(root.join("facets/b/activities/20261206.jsonl"), "{").unwrap();
        setup(root, "c", "");
        fs::write(
            root.join("facets/c/activities/20261201.jsonl"),
            r#"{"hidden":true,"segments":["s"],"description":"hidden"}
{"cancelled":true,"segments":["s"],"description":"cancelled"}
{"description":"plan"}"#,
        )
        .unwrap();
        activity(root, "c", 15, "future");
        for (n, bad) in [(11, "".into()), (12, "é".repeat(101)), (13, "a\nb".into())] {
            let mut calls = 0;
            tend(root, day(n), &|| false, |v| {
                assert_eq!(v["title"], "a");
                calls += 1;
                Some(bad.clone())
            });
            assert_eq!(calls, 1);
            assert_eq!(read(root, "a"), "music");
        }
    }
}
