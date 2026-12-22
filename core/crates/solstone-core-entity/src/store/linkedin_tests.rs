// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods)]

use std::fs;

use serde_json::json;
use tempfile::TempDir;

use super::*;

fn connection(first: &str, last: &str, link: &str) -> Connection {
    Connection {
        first: first.into(),
        last: last.into(),
        link: link.into(),
        day: "20230304".into(),
        ..Connection::default()
    }
}

fn person(journal: &Path, id: &str, value: Value) {
    let dir = journal.join("entities").join(id);
    fs::create_dir_all(&dir).unwrap();
    let mut entity = json!({"id": id, "type": "Person", "name": id});
    entity
        .as_object_mut()
        .unwrap()
        .extend(value.as_object().unwrap().clone());
    fs::write(dir.join("entity.json"), entity.to_string()).unwrap();
}

fn segment(journal: &Path, day: &str, name: &str) -> PathBuf {
    journal.join("chronicle").join(day).join(STREAM).join(name)
}

fn put(journal: &Path, name: &str, rows: &[Connection]) {
    let dir = segment(journal, "20230304", name);
    fs::create_dir_all(&dir).unwrap();
    let lines: Vec<String> = rows
        .iter()
        .map(|row| serde_json::to_string(row).unwrap())
        .collect();
    fs::write(dir.join(CONNECTIONS_FILE), lines.join("\n")).unwrap();
}

fn shown(journal: &Path, id: &str) -> bool {
    fact(journal, id).unwrap().is_some()
}

#[test]
fn an_exact_full_name_is_the_only_match() {
    let journal = TempDir::new().unwrap();
    let root = journal.path();
    put(
        root,
        "120000_300",
        &[
            connection("Theo", "Park", "https://www.linkedin.com/in/theo"),
            connection("明", "王", "https://www.linkedin.com/in/ming"),
            connection("Ines", "", "https://www.linkedin.com/in/ines"),
        ],
    );
    person(root, "theo", json!({"name": "THEO  park"}));
    person(root, "ming", json!({"name": "王明"}));
    person(root, "ines", json!({"name": "Ines"}));
    person(root, "short", json!({"name": "Theo"}));
    person(root, "alias", json!({"name": "T", "aka": ["Theo Parkes"]}));
    assert!(shown(root, "theo"));
    assert!(shown(root, "ming"));
    for id in ["ines", "short", "alias", "nobody"] {
        assert!(!shown(root, id), "{id}");
    }
}

#[test]
fn a_name_that_is_not_one_persons_is_nobodys() {
    let theo = connection("Theo", "Park", "https://www.linkedin.com/in/theo");
    let cases = [
        json!({"name": "theo park"}),
        json!({"name": "Someone", "aka": ["Park Theo"]}),
        json!({"name": "Theo Park", "blocked": true}),
        json!({"name": "Theo Park", "is_principal": true}),
    ];
    for other in cases {
        let journal = TempDir::new().unwrap();
        put(journal.path(), "120000_300", std::slice::from_ref(&theo));
        person(journal.path(), "theo", json!({"name": "Theo Park"}));
        assert!(shown(journal.path(), "theo"));
        person(journal.path(), "other", other.clone());
        assert!(!shown(journal.path(), "theo"), "{other}");
        assert!(!shown(journal.path(), "other"), "{other}");
    }
    let journal = TempDir::new().unwrap();
    put(journal.path(), "120000_300", &[theo]);
    person(
        journal.path(),
        "theo",
        json!({"name": "Theo Park", "type": "Project"}),
    );
    assert!(!shown(journal.path(), "theo"));
}

#[test]
fn two_connections_of_one_name_give_no_fact_however_they_arrive() {
    let journal = TempDir::new().unwrap();
    let root = journal.path();
    person(root, "theo", json!({"name": "Theo Park"}));
    let theo = connection("Theo", "Park", "https://www.linkedin.com/in/theo");
    put(root, "120000_300", std::slice::from_ref(&theo));
    assert!(shown(root, "theo"));
    // The same person in a second import is not a second person.
    put(
        root,
        "120000_301",
        &[connection("Theo", "Park", "http://linkedin.com/in/THEO/")],
    );
    assert!(shown(root, "theo"));
    put(
        root,
        "120000_302",
        &[connection(
            "Park",
            "Theo",
            "https://www.linkedin.com/in/other",
        )],
    );
    assert!(!shown(root, "theo"));
    fs::remove_dir_all(segment(root, "20230304", "120000_302")).unwrap();
    assert!(shown(root, "theo"));
    fs::write(
        segment(root, "20230304", "120000_301").join("tombstone.json"),
        "{}",
    )
    .unwrap();
    fs::remove_dir_all(segment(root, "20230304", "120000_300")).unwrap();
    assert!(!shown(root, "theo"));
}

#[test]
fn not_them_stays_through_a_merge_and_holds_no_name() {
    let journal = TempDir::new().unwrap();
    let root = journal.path();
    let theo = connection("Theo", "Park", "https://www.linkedin.com/in/theo-park");
    put(root, "120000_300", std::slice::from_ref(&theo));
    person(root, "theo", json!({"name": "Theo Park"}));
    assert!(!not_them(root, "nobody").unwrap());
    assert!(not_them(root, "theo").unwrap());
    assert!(!shown(root, "theo"));
    let state = fs::read_to_string(root.join(STATE_FILE))
        .unwrap()
        .to_lowercase();
    assert!(!state.contains("park"));

    // Merged into someone who takes the name.
    fs::remove_dir_all(root.join("entities/theo")).unwrap();
    person(
        root,
        "teddy",
        json!({"name": "Teddy", "aka": ["Theo Park"]}),
    );
    assert!(shown(root, "teddy"));
    fs::write(
        root.join("entities/retired.json"),
        json!({"ids": {"theo": {"state": "merged", "dir": "theo", "successor": "teddy"}}})
            .to_string(),
    )
    .unwrap();
    assert!(!shown(root, "teddy"));

    let marks = ensure_key(root).unwrap().marks(&theo);
    forget_connections(root, &[Marks::default()], &[]).unwrap();
    assert!(!shown(root, "teddy"));
    forget_connections(root, std::slice::from_ref(&marks), &[]).unwrap();
    assert!(shown(root, "teddy"));
    assert!(not_them(root, "teddy").unwrap());
    forget_person(root, "teddy").unwrap();
    assert!(shown(root, "teddy"));
}

#[test]
fn the_review_counts_only_people_this_import_would_match() {
    let journal = TempDir::new().unwrap();
    let root = journal.path();
    person(root, "theo", json!({"name": "Theo Park"}));
    person(root, "ines", json!({"name": "Ines Vale"}));
    person(root, "sam", json!({"name": "Sam Orr"}));
    put(
        root,
        "120000_300",
        &[connection(
            "Theo",
            "Park",
            "https://www.linkedin.com/in/theo",
        )],
    );
    let new = [
        connection("Ines", "Vale", "https://www.linkedin.com/in/ines"),
        connection("Sam", "Orr", "https://www.linkedin.com/in/sam"),
        connection("Sam", "Orr", "https://www.linkedin.com/in/sam-2"),
        connection("Oda", "Lind", "https://www.linkedin.com/in/oda"),
    ];
    assert_eq!(people_matched(root, &new).unwrap(), 1);
}

#[test]
fn a_fact_read_makes_no_file() {
    let journal = TempDir::new().unwrap();
    person(journal.path(), "theo", json!({"name": "Theo Park"}));
    assert!(!shown(journal.path(), "theo"));
    assert!(!journal.path().join("config").exists());
}
