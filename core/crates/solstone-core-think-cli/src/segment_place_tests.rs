// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Places found in older history, beside people and companies of the same name.

use std::collections::{BTreeMap, BTreeSet};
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

/// Give rows of these types the mark an older row carries where it was central
/// to the day. A person or a tool needs it, and a place doesn't.
fn were_central(journal: &Path, kinds: &[&str]) {
    for day in WEEK {
        let path = journal.join(format!("facets/work/entities/{day}.jsonl"));
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let rows: String = text
            .lines()
            .map(|line| {
                let mut row: Value = serde_json::from_str(line).unwrap();
                if kinds.iter().any(|kind| row["type"] == *kind) {
                    row["centrality"] = json!("high");
                }
                format!("{row}\n")
            })
            .collect();
        std::fs::write(path, rows).unwrap();
    }
}

fn people_were_central(journal: &Path) {
    were_central(journal, &["Person"]);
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

/// A week and a day of older history.
const WEEK: [&str; 8] = [
    "20210510", "20210511", "20210512", "20210513", "20210514", "20210515", "20210516", "20210517",
];

/// No model looks at these names, so coming up isn't enough for a person or a
/// tool, on however many days.
#[test]
fn being_named_in_older_history_saves_no_person_and_no_tool() {
    for (kind, central, days, saved) in [
        ("Person", false, 8, false),
        ("Person", true, 1, false),
        ("Person", true, 2, true),
        ("Tool", false, 8, false),
        ("Tool", true, 4, false),
        ("Tool", true, 5, true),
        ("Company", false, 3, true),
        ("Project", false, 2, false),
        ("Project", false, 3, true),
    ] {
        let root = span_journal();
        for day in &WEEK[..days] {
            named(root.path(), day, &[(kind, "Quill")]);
        }
        if central {
            were_central(root.path(), &[kind]);
        }
        consolidate_historical_backfill_span(root.path(), SPAN_NOW).unwrap();
        let expected: &[_] = if saved { &[("quill", kind)] } else { &[] };
        assert_eq!(
            found(root.path()),
            entities(expected),
            "{kind} on {days} days, central: {central}"
        );
    }
}

/// An agent or a pet is read as a person on some days and as a project or a tool on
/// others. It is one thing, whichever it was read as most.
#[test]
fn one_name_read_as_several_types_in_older_history_is_one_entity() {
    /// On how many days it was read as each type.
    type ReadAs = &'static [(&'static str, usize)];
    const ANY: &[&str] = &["Person", "Project", "Tool"];
    let cases: [(ReadAs, &[&str], Option<&str>); 9] = [
        (&[("Person", 2), ("Tool", 5)], ANY, Some("Tool")),
        (&[("Tool", 2), ("Person", 3)], ANY, Some("Person")),
        (
            &[("Project", 4), ("Tool", 1), ("Person", 2)],
            ANY,
            Some("Project"),
        ),
        // Nobody can say which.
        (&[("Person", 3), ("Project", 3)], ANY, None),
        // It was a tool on the most days, and those are too few for one.
        (&[("Person", 2), ("Tool", 4)], ANY, None),
        // People do share a name with a company.
        (&[("Person", 2), ("Company", 1)], ANY, Some("Person")),
        // The days it only came up tell what it is, and don't save it. Nor
        // are they a reason to save it as what it was on fewer.
        (&[("Person", 5), ("Project", 3)], &[], None),
        (&[("Person", 2), ("Tool", 5)], &["Person"], None),
        (&[("Person", 3), ("Project", 3)], &["Person"], None),
    ];
    for (read_as, central, expected) in cases {
        let root = span_journal();
        let kinds = read_as
            .iter()
            .flat_map(|(kind, days)| std::iter::repeat_n(*kind, *days));
        for (day, kind) in WEEK.iter().zip(kinds) {
            named(root.path(), day, &[(kind, "Quill")]);
        }
        were_central(root.path(), central);
        consolidate_historical_backfill_span(root.path(), SPAN_NOW).unwrap();
        let saved: Vec<_> = expected.iter().map(|kind| ("quill", *kind)).collect();
        assert_eq!(
            found(root.path()),
            entities(&saved),
            "{read_as:?}, central: {central:?}"
        );
        let notes = root
            .path()
            .join("facets/work/entities/quill/observations.jsonl");
        let notes = std::fs::read_to_string(notes).unwrap_or_default();
        let of_one_thing: usize = read_as
            .iter()
            .filter(|(kind, _)| expected.is_some() && *kind != "Company")
            .map(|(_, days)| days)
            .sum();
        assert_eq!(notes.lines().count(), of_one_thing, "{read_as:?}: {notes}");
    }
}

/// What is saved keeps its type and gets the notes. One saved only in another facet
/// is added to this one on the same count as anyone new.
#[test]
fn what_is_saved_already_keeps_its_type_when_older_history_reads_it_as_another() {
    for (kind, named_as) in [
        ("Tool", "Person"),
        ("Person", "Tool"),
        ("Project", "Person"),
    ] {
        for (facet, central, noted) in [("work", false, 5), ("home", false, 0), ("home", true, 5)] {
            let root = span_journal();
            let journal = root.path();
            solstone_core_facets::create_facet(journal, "home", "home", "", "", "", None).unwrap();
            let identity = json!({"id": "quill", "name": "Quill", "type": kind});
            span_write_entity(journal, "quill", identity);
            span_write_link(journal, facet, "quill", json!({"entity_id": "quill"}));
            for day in &WEEK[..5] {
                named(journal, day, &[(named_as, "Quill")]);
            }
            if central {
                were_central(journal, &[named_as]);
            }
            consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
            assert_eq!(found(journal), entities(&[("quill", kind)]), "{facet}");
            let notes = journal.join("facets/work/entities/quill/observations.jsonl");
            let notes = std::fs::read_to_string(notes).unwrap_or_default();
            assert_eq!(
                notes.lines().count(),
                noted,
                "{kind} in {facet}, central: {central}: {notes}"
            );
        }
    }
}

/// Someone who wrote is a person, so a tool with their name isn't given their mail.
#[test]
fn a_correspondent_in_older_history_is_never_a_tool() {
    for facet in ["work", "home"] {
        let root = span_journal();
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "home", "home", "", "", "", None).unwrap();
        let identity = json!({"id": "quill", "name": "Quill", "type": "Tool"});
        span_write_entity(journal, "quill", identity.clone());
        span_write_link(journal, facet, "quill", json!({"entity_id": "quill"}));
        span_two_mails(journal, "100000_0", "Quill", "quill@x.example");
        consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
        assert_eq!(found(journal)["quill"], "Tool");
        let saved = std::fs::read(journal.join("entities/quill/entity.json")).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&saved).unwrap(), identity);
        assert!(
            !journal
                .join("facets/work/entities/quill/observations.jsonl")
                .exists()
        );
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

/// The notes each entity in the facet has after older history is read in, when
/// one more thing came up on each day.
fn notes_after(
    saved: &[(&str, &str, &str)],
    said: &[(&str, &str)],
) -> BTreeMap<String, BTreeSet<String>> {
    let root = span_journal();
    let journal = root.path();
    for (id, name, kind) in saved {
        let identity = json!({"id": id, "name": name, "type": kind});
        span_write_entity(journal, id, identity);
        span_write_link(journal, "work", id, json!({"entity_id": id}));
    }
    for (day, one) in DAYS.iter().zip(said) {
        named(journal, day, &[*one]);
    }
    consolidate_historical_backfill_span(journal, SPAN_NOW).unwrap();
    saved
        .iter()
        .map(|(id, _, _)| {
            let path = journal.join(format!("facets/work/entities/{id}/observations.jsonl"));
            let text = std::fs::read_to_string(path).unwrap_or_default();
            let notes = text.lines().map(|line| {
                let row: Value = serde_json::from_str(line).unwrap();
                row["content"].as_str().unwrap().to_owned()
            });
            ((*id).to_owned(), notes.collect())
        })
        .collect()
}

fn own(id: &str, note: Option<String>) -> (String, BTreeSet<String>) {
    (id.to_owned(), BTreeSet::from_iter(note))
}

#[test]
fn each_of_two_alike_in_older_history_gets_the_notes_about_it() {
    let mut wrong = Vec::new();
    for two in [
        [("atlas", "Atlas", "Person"), ("atlas_2", "Atlas", "Tool")],
        [("atlas_2", "Atlas", "Person"), ("atlas", "Atlas", "Tool")],
        [
            ("tran_thuy", "Trần Thủy", "Person"),
            ("tran_thuy_2", "Trần Thúy", "Person"),
        ],
        // The first was renamed and kept the id.
        [
            ("nadia_brook", "Nadia Brook-Hale", "Person"),
            ("nadia_brook_2", "Nadia Brook", "Person"),
        ],
        [
            ("nadia", "Nadia Brook", "Person"),
            ("nadia_2", "Nadia", "Person"),
        ],
        [("atlas", "Compass", "Tool"), ("atlas_2", "Atlas", "Person")],
        [("atlas", "Compass", "Person"), ("atlas_2", "Atlas", "Tool")],
    ] {
        let notes = notes_after(&two, &two.map(|(_, name, kind)| (kind, name)));
        let expected: BTreeMap<_, _> = two
            .iter()
            .zip(DAYS)
            .map(|((id, _, kind), day)| own(id, Some(format!("a {kind} on {day}"))))
            .collect();
        if notes != expected {
            wrong.push(format!("{two:?}: {notes:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_name_two_people_have_in_older_history_is_neither_of_them() {
    let notes = notes_after(
        &[
            ("atlas", "Atlas", "Person"),
            ("atlas_2", "Atlas", "Tool"),
            ("atlas_3", "Atlas", "Person"),
        ],
        &[("Person", "Atlas"), ("Tool", "Atlas")],
    );
    let of_the_tool = Some(format!("a Tool on {}", DAYS[1]));
    assert_eq!(
        notes,
        BTreeMap::from([
            own("atlas", None),
            own("atlas_2", of_the_tool),
            own("atlas_3", None)
        ])
    );
}

/// An id still finds a renamed person while nobody else has the name.
#[test]
fn a_person_renamed_since_older_history_keeps_the_notes_under_the_old_name() {
    let notes = notes_after(
        &[("nadia_brook", "Nadia Brook-Hale", "Person")],
        &[("Person", "Nadia Brook")],
    );
    let note = Some(format!("a Person on {}", DAYS[0]));
    assert_eq!(notes, BTreeMap::from([own("nadia_brook", note)]));
}

#[test]
fn somebody_who_took_part_in_older_history_is_the_person_and_not_the_tool() {
    for (person, tool) in [("atlas", "atlas_2"), ("atlas_2", "atlas")] {
        let root = span_journal();
        let journal = root.path();
        for (id, kind) in [(person, "Person"), (tool, "Tool")] {
            let identity = json!({"id": id, "name": "Atlas", "type": kind});
            span_write_entity(journal, id, identity);
            span_write_link(journal, "work", id, json!({"entity_id": id}));
        }
        let photo = journal.join(format!("chronicle/{}/photos/100000_0", DAYS[0]));
        std::fs::create_dir_all(photo.join("talents")).unwrap();
        std::fs::write(photo.join("image_transcript.md"), "At the lake.\n").unwrap();
        std::fs::write(
            photo.join("talents/sense.json"),
            json!({"entities": [{"name": "Atlas", "type": "Person", "level": "high"}]}).to_string(),
        )
        .unwrap();
        let mut record = json!({"segments": ["100000_0"], "description": "photo"})
            .as_object()
            .unwrap()
            .clone();
        populate_backfill_activity_defaults(journal, DAYS[0], "work", "photos", &mut record);
        assert_eq!(record["participation"][0]["entity_id"], person);
    }
}
