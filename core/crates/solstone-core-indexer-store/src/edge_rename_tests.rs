// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which connections a rename keeps.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::fs;

use serde_json::{Value, json};
use solstone_core_entity::save_entity_identity;

use crate::db::reset_index;
use crate::hide_tests::Journal;
use crate::scan::rebuild_edges;

/// Save someone as the owner would, which adds to their history.
fn save(journal: &Journal, id: &str, name: &str) {
    let entity = json!({"id": id, "name": name, "type": "Person"});
    save_entity_identity(journal.path(), id, &entity, None).unwrap();
}

fn person(journal: &Journal, facets: &[&str], id: &str, name: &str) {
    save(journal, id, name);
    for facet in facets {
        journal.link(facet, id, json!({"entity_id": id}));
    }
}

fn day_entry(journal: &Journal, facet: &str, day: &str, names: [&str; 2]) {
    let rows =
        names.map(|name| json!({"type": "Person", "name": name, "segments": ["090000_300"]}));
    journal.lines(&format!("facets/{facet}/entities/{day}.jsonl"), &rows);
}

/// Every connection, by day, kind and who it's between.
fn connections(journal: &Journal) -> Vec<String> {
    let conn = journal.conn();
    let mut statement = conn
        .prepare(
            "SELECT day || ' ' || kind || ' ' || min(src, dst) || ' ' || max(src, dst) \
             FROM edges ORDER BY 1",
        )
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// What the entities queue when one of them is saved.
fn refresh(journal: &Journal) -> Vec<String> {
    let report = rebuild_edges(journal.path()).unwrap();
    assert_eq!((report.failed, report.remaining), (0, 0), "{report:?}");
    connections(journal)
}

fn full_scan(journal: &Journal) -> Vec<String> {
    let report = journal.scan(true);
    assert_eq!(report.failed, 0, "{report:?}");
    connections(journal)
}

/// The index made again from nothing but the journal.
fn rebuilt(journal: &Journal) -> Vec<String> {
    reset_index(journal.path()).unwrap();
    full_scan(journal);
    // The names those files looked up are first checked by the pass after.
    refresh(journal)
}

#[test]
fn whoever_is_linked_keeps_every_kind_of_connection() {
    let journal = Journal::new("rename-linked");
    person(&journal, &["work"], "ada", "Ada Stone");
    person(&journal, &["work"], "ali", "Ali Reed");
    let with = |id: &str, name: &str| json!({"name": name, "entity_id": id, "role": "attendee"});
    journal.lines(
        "facets/work/activities/20260501.jsonl",
        &[json!({
            "id": "planning", "title": "Planning", "created_at": 1_777_626_000_000_i64,
            "participation": [with("ada", "Ada Stone"), with("ali", "Ali Reed")],
            "relations": [{
                "from": "Ada Stone", "from_entity_id": "ada",
                "to": "Ali Reed", "to_entity_id": "ali",
                "kind": "works-with", "note": "", "quote": "",
            }],
        })],
    );
    journal.lines(
        "facets/work/entities/ada/observations.jsonl",
        &[json!({
            "content": "Knows Ali", "observed_at": 1_777_712_400_000_i64, "source_day": "20260502",
            "relation": {"kind": "knows", "target_name": "Ali Reed", "target_entity_id": "ali"},
        })],
    );
    let label = |id: &str| json!({"method": "user_assigned", "confidence": "high", "speaker": id});
    journal.json(
        "chronicle/20260503/default/090000_300/talents/speaker_labels.json",
        json!({"labels": [label("ada"), label("ali")]}),
    );
    let linked = [
        "20260501 attended-with ada ali",
        "20260501 works-with ada ali",
        "20260502 knows ada ali",
        "20260503 spoke-with ada ali",
    ];
    assert_eq!(full_scan(&journal), linked);
    for name in ["Bea Moss", "Cara Voss"] {
        save(&journal, "ali", name);
        assert_eq!(refresh(&journal), linked, "{name}");
        assert_eq!(full_scan(&journal), linked, "{name}");
        assert_eq!(rebuilt(&journal), linked, "{name}");
    }
}

#[test]
fn whoever_was_only_named_keeps_the_connection_and_a_lost_one_comes_back() {
    let journal = Journal::new("rename-named");
    person(&journal, &["work"], "ada", "Ada Stone");
    person(&journal, &["work"], "ali", "Ali");
    save(&journal, "ali", "Bea Moss");
    day_entry(&journal, "work", "20260501", ["Ada Stone", "Bea Moss"]);
    journal.json(
        "chronicle/20260502/default/090000_300/talents/documents.json",
        json!({"parties": [{"name": "Ada Stone"}, {"name": "Bea Moss"}]}),
    );
    let named = ["20260501 co-present ada ali", "20260502 party-of ada ali"];
    assert_eq!(full_scan(&journal), named);

    save(&journal, "ali", "Beatrice Moss");
    assert_eq!(refresh(&journal), named);
    assert_eq!(full_scan(&journal), named);
    assert_eq!(rebuilt(&journal), named);

    // An index from before former names counted: no history says that she had
    // the name, so the connections go, and come back once it does.
    let history = journal.path().join("entities/ali/history");
    let aside = journal.path().join("aside");
    fs::rename(&history, &aside).unwrap();
    assert_eq!(refresh(&journal), Vec::<String>::new());
    fs::rename(&aside, &history).unwrap();
    assert_eq!(refresh(&journal), named);
}

#[test]
fn someone_new_with_the_name_takes_it_everywhere_and_never_gives_it_back() {
    let journal = Journal::new("rename-taken");
    person(&journal, &["home", "work"], "ada", "Ada Stone");
    person(&journal, &["home", "work"], "ali", "Ali");
    save(&journal, "ali", "Bea Moss");
    day_entry(&journal, "home", "20260501", ["Ada Stone", "Bea Moss"]);
    day_entry(&journal, "work", "20260502", ["Ada Stone", "Bea Moss"]);
    full_scan(&journal);
    save(&journal, "ali", "Beatrice Moss");
    let hers = ["20260501 co-present ada ali", "20260502 co-present ada ali"];
    assert_eq!(refresh(&journal), hers);

    person(&journal, &["work"], "bea_moss", "Bea Moss");
    let taken = ["20260502 co-present ada bea_moss"];
    assert_eq!(refresh(&journal), taken);
    assert_eq!(rebuilt(&journal), taken);

    fs::remove_dir_all(journal.path().join("entities/bea_moss")).unwrap();
    fs::remove_dir_all(journal.path().join("facets/work/entities/bea_moss")).unwrap();
    let deleted: Value = json!({"ids": {"bea_moss": {"state": "deleted", "dir": "bea_moss"}}});
    journal.json("entities/retired.json", deleted);
    assert_eq!(refresh(&journal), Vec::<String>::new());
    assert_eq!(rebuilt(&journal), Vec::<String>::new());
}

#[test]
fn a_history_that_cant_be_read_holds_up_no_refresh() {
    let journal = Journal::new("rename-unread");
    person(&journal, &["work"], "ada", "Ada Stone");
    person(&journal, &["work"], "ali", "Bea Moss");
    person(&journal, &["work"], "cara", "Cara Voss");
    day_entry(&journal, "work", "20260501", ["Ada Stone", "Bea Moss"]);
    day_entry(&journal, "work", "20260502", ["Ada Stone", "Dana Whit"]);
    full_scan(&journal);
    journal.write(
        "entities/cara/history/events/00000000000000000009-vh_9.json",
        "{",
    );
    save(&journal, "ali", "Beatrice Moss");
    journal.json(
        "entities/cara/entity.json",
        json!({"id": "cara", "name": "Dana Whit", "type": "Person"}),
    );
    let connected = [
        "20260501 co-present ada ali",
        "20260502 co-present ada cara",
    ];
    assert_eq!(refresh(&journal), connected);
}
