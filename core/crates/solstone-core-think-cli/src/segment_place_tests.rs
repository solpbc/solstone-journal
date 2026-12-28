// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places found in older history, beside people and companies of the same name.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;

use super::*;

const DAYS: [&str; 4] = ["20210510", "20210511", "20210512", "20210513"];

/// What one imported recording on `day` named, written the way the journal
/// writes it.
fn named(journal: &Path, day: &str, found: &[(&str, &str)]) {
    if !journal
        .join(format!("chronicle/{day}/import.email/100000_0"))
        .exists()
    {
        span_email(
            journal,
            day,
            "100000_0",
            "a",
            "Sender",
            "sender@example.com",
        );
    }
    solstone_core_facets::upsert_detection_segment(
        journal,
        "work",
        day,
        "import.email/100000_0",
        &found
            .iter()
            .map(|(kind, name)| solstone_core_facets::DetectedEntityInput {
                entity_type: (*kind).to_owned(),
                name: (*name).to_owned(),
                description: format!("a {kind} on {day}"),
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

/// Give each person's rows the weight an older row carries, which a person
/// needs and a place doesn't.
fn people_were_central(journal: &Path) {
    for day in DAYS {
        let path = journal.join(format!("facets/work/entities/{day}.jsonl"));
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let rows: String = text
            .lines()
            .map(|line| {
                let mut row: Value = serde_json::from_str(line).unwrap();
                if row["type"] == "Person" {
                    row["centrality"] = json!("high");
                }
                format!("{row}\n")
            })
            .collect();
        std::fs::write(path, rows).unwrap();
    }
}

/// Every live entity but the email's sender, with its type.
fn found(journal: &Path) -> BTreeMap<String, String> {
    solstone_core_entity::live_journal_entities(journal)
        .unwrap()
        .into_iter()
        .map(|(_, entity)| {
            let kind = entity.entity_type().unwrap().to_owned();
            (entity.id, kind)
        })
        .filter(|(id, _)| id != "sender")
        .collect()
}

fn entities(expected: &[(&str, &str)]) -> BTreeMap<String, String> {
    expected
        .iter()
        .map(|(id, kind)| ((*id).to_owned(), (*kind).to_owned()))
        .collect()
}

#[test]
fn a_place_in_older_history_needs_two_days_and_shares_them_with_a_company() {
    type Named<'a> = &'a [(&'a str, &'a str)];
    let cases: [(&[&str], Named); 7] = [
        (&["Place"], &[]),
        (&["Place", "Place"], &[("snooze__place", "Place")]),
        (&["Company", "Company"], &[]),
        (&["Company", "Company", "Company"], &[("snooze", "Company")]),
        (&["Company", "Company", "Place"], &[("snooze", "Company")]),
        (&["Place", "Company"], &[("snooze__place", "Place")]),
        (
            &["Company", "Place", "Company", "Place"],
            &[("snooze__place", "Place")],
        ),
    ];
    for (kinds, expected) in cases {
        let root = span_journal();
        for (day, kind) in DAYS.iter().zip(kinds) {
            named(root.path(), day, &[(kind, "Snooze")]);
        }
        consolidate_historical_backfill_span(root.path(), SPAN_NOW).unwrap();
        assert_eq!(found(root.path()), entities(expected), "{kinds:?}");
    }
}

#[test]
fn a_place_logged_once_in_older_history_is_saved_when_it_came_up_again_that_week() {
    // The days it only came up on, and whether that saves it.
    let cases: [(&[(&str, &str)], bool); 7] = [
        (&[], false),
        (&[("20210516", "Place")], true),
        (&[("20210504", "Company")], true),
        (&[("20210510", "Place")], false),
        (&[("20210517", "Place")], false),
        (&[("20210503", "Place"), ("20210601", "Place")], false),
        (&[("20210511", "Person")], false),
    ];
    for (only_came_up, saved) in cases {
        let root = span_journal();
        named(root.path(), DAYS[0], &[("Place", "Snooze")]);
        for (day, kind) in only_came_up {
            // The moment's log kept nothing, only its reading names it.
            let moment = "100000_0";
            if *day != DAYS[0] {
                span_email(
                    root.path(),
                    day,
                    moment,
                    "a",
                    "Sender",
                    "sender@example.com",
                );
            }
            let talents = root
                .path()
                .join(format!("chronicle/{day}/import.email/{moment}/talents"));
            std::fs::create_dir_all(&talents).unwrap();
            std::fs::write(
                talents.join("sense.json"),
                json!({"entities": [{"name": "Snooze", "type": kind}]}).to_string(),
            )
            .unwrap();
        }
        consolidate_historical_backfill_span(root.path(), SPAN_NOW).unwrap();
        let expected: &[(&str, &str)] = if saved {
            &[("snooze__place", "Place")]
        } else {
            &[]
        };
        assert_eq!(found(root.path()), entities(expected), "{only_came_up:?}");
    }
}

#[test]
fn a_city_and_a_friend_in_older_history_are_both_saved() {
    let both = [("Person", "Austin"), ("Place", "Austin")];
    let ids = [("austin", "Person"), ("austin__place", "Place")];
    let root = span_journal();
    for day in &DAYS[..2] {
        named(root.path(), day, &both);
    }
    people_were_central(root.path());
    consolidate_historical_backfill_span(root.path(), SPAN_NOW).unwrap();
    assert_eq!(found(root.path()), entities(&ids));

    // Each one that is here already, gone from the facet or hidden, leaves
    // the other as it would be without it.
    for (kind, id) in [("Person", "austin"), ("Place", "austin__place")] {
        for state in ["active", "detached", "blocked"] {
            let root = span_journal();
            let journal = root.path();
            solstone_core_facets::attach_or_reactivate_entity_for_owner(
                journal, "work", kind, "Austin", "",
            )
            .unwrap();
            if state == "detached" {
                solstone_core_facets::detach_facet_entity(journal, "work", id).unwrap();
            }
            if state == "blocked" {
                span_write_entity(
                    journal,
                    id,
                    json!({"id": id, "name": "Austin", "type": kind, "blocked": true}),
                );
            }
            for day in &DAYS[..2] {
                named(journal, day, &both);
            }
            people_were_central(journal);
            consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
            assert_eq!(found(journal), entities(&ids), "{kind} {state}");
        }
    }
}

#[test]
fn a_company_saved_from_older_history_takes_a_places_days_and_the_reverse() {
    for (saved, named_as, id) in [
        ("Company", "Place", "snooze"),
        ("Place", "Company", "snooze__place"),
    ] {
        let root = span_journal();
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            root.path(),
            "work",
            saved,
            "Snooze",
            "",
        )
        .unwrap();
        for day in DAYS {
            named(root.path(), day, &[(named_as, "Snooze")]);
        }
        consolidate_historical_backfill_span(root.path(), SPAN_NOW).unwrap();
        assert_eq!(found(root.path()), entities(&[(id, saved)]));
    }
}

#[test]
fn a_place_from_older_history_is_saved_without_what_happened_there() {
    let root = span_journal();
    let both = [("Person", "Austin"), ("Place", "Snooze")];
    for day in &DAYS[..2] {
        named(root.path(), day, &both);
    }
    people_were_central(root.path());
    consolidate_historical_backfill_span(root.path(), SPAN_NOW).unwrap();
    for (id, description, notes) in [
        ("austin", "a Person on 20210511", 2),
        ("snooze__place", "", 0),
    ] {
        let saved = root.path().join("facets/work/entities").join(id);
        let entity: Value =
            serde_json::from_slice(&std::fs::read(saved.join("entity.json")).unwrap()).unwrap();
        assert_eq!(entity["description"], description, "{id}");
        let kept = std::fs::read_to_string(saved.join("observations.jsonl")).unwrap_or_default();
        assert_eq!(kept.lines().count(), notes, "{id}: {kept}");
    }
}
