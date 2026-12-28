// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who and what an activity connects, once a place can share a person's name
//! or hold an id someone was written down with.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::candidates::EdgeResolver;
use super::{EdgeContext, activity, copresence};
use crate::test_support::reserve_temp_path;

fn journal(name: &str, saved: &[(&str, &str, &str)]) -> PathBuf {
    let root = reserve_temp_path(&format!("solstone-core-indexer-place-{name}"));
    for (id, kind, name) in saved {
        for (path, value) in [
            (
                format!("entities/{id}/entity.json"),
                json!({"id": id, "name": name, "type": kind}),
            ),
            (
                format!("facets/work/entities/{id}/entity.json"),
                json!({"entity_id": id}),
            ),
        ] {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, value.to_string()).unwrap();
        }
    }
    root
}

fn context() -> EdgeContext {
    EdgeContext {
        path: "facets/work/activities/20260430.jsonl".to_owned(),
        day: "20260430".to_owned(),
        facet: "work".to_owned(),
    }
}

/// Every `(from, kind, to)` one activity gives.
fn connected(root: &Path, record: Value) -> Vec<(String, String, String)> {
    activity::extract_activity_edges(
        &[record.as_object().unwrap().clone()],
        &context(),
        &mut EdgeResolver::new(root),
    )
    .unwrap()
    .into_iter()
    .map(|row| (row.src, row.kind, row.dst))
    .collect()
}

fn edge(src: &str, kind: &str, dst: &str) -> (String, String, String) {
    (src.to_owned(), kind.to_owned(), dst.to_owned())
}

#[test]
fn an_attendee_written_down_with_a_places_id_is_connected_to_no_one() {
    let record = json!({"id": "a", "activity": "meeting", "participation": [
        {"role": "attendee", "entity_id": "austin"},
        {"role": "attendee", "entity_id": "priya"},
        {"role": "attendee", "entity_id": "sam"},
    ]});
    let priya_and_sam = edge("priya", "attended-with", "sam");
    // The friend isn't saved, or is: the city has an id of its own.
    for saved in [
        &[("austin__place", "Place", "Austin")][..],
        &[
            ("austin__place", "Place", "Austin"),
            ("austin", "Person", "Austin"),
        ][..],
    ] {
        let root = journal("attendee", saved);
        assert_eq!(
            connected(&root, record.clone()),
            [
                edge("austin", "attended-with", "priya"),
                edge("austin", "attended-with", "sam"),
                priya_and_sam.clone()
            ]
        );
        fs::remove_dir_all(root).unwrap();
    }
    // The owner has since made that entity a place, and the friend, if saved,
    // has another id. Only the name still says who took part.
    let city = ("austin", "Place", "Austin");
    let root = journal("attendee-old-id", &[city]);
    assert_eq!(
        connected(&root, record.clone()),
        std::slice::from_ref(&priya_and_sam)
    );
    let mut named = record.clone();
    named["participation"][0]["name"] = json!("Austin");
    assert_eq!(
        connected(&root, named.clone()),
        std::slice::from_ref(&priya_and_sam)
    );
    fs::remove_dir_all(root).unwrap();
    let root = journal(
        "attendee-second-id",
        &[city, ("austin__person", "Person", "Austin")],
    );
    assert_eq!(
        connected(&root, named),
        [
            edge("austin__person", "attended-with", "priya"),
            edge("austin__person", "attended-with", "sam"),
            priya_and_sam
        ]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_relation_is_always_from_a_person_and_a_friendship_never_with_a_place() {
    let root = journal(
        "relation",
        &[("austin", "Place", "Austin"), ("acme", "Company", "Acme")],
    );
    let relation = |from: &str, kind: &str, to: &str| {
        connected(
            &root,
            json!({"id": "a", "activity": "meeting", "relations": [{
                "from": from, "to": to, "kind": kind,
                "from_entity_id": from, "to_entity_id": to,
            }]}),
        )
    };
    assert_eq!(relation("austin", "works-at", "acme"), []);
    for kind in ["works-with", "reports-to", "family-of", "knows"] {
        assert_eq!(relation("priya", kind, "austin"), [], "{kind}");
        assert_eq!(
            relation("priya", kind, "sam"),
            [edge("priya", kind, "sam")],
            "{kind}"
        );
    }
    for kind in ["works-at", "uses", "other"] {
        assert_eq!(
            relation("priya", kind, "austin"),
            [edge("priya", kind, "austin")],
            "{kind}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_relation_written_before_its_target_was_saved_follows_it() {
    // The name came up as a company one day and as a place on another.
    let to = |id: &str| {
        json!({"id": "a", "activity": "meeting", "relations": [{
            "from": "Priya", "to": "Snooze", "kind": "works-at",
            "from_entity_id": "priya", "to_entity_id": id,
        }]})
    };
    for (saved, kind) in [("snooze", "Company"), ("snooze__place", "Place")] {
        let root = journal("follows", &[(saved, kind, "Snooze")]);
        for written in ["snooze", "snooze__place"] {
            assert_eq!(
                connected(&root, to(written)),
                [edge("priya", "works-at", saved)],
                "{written} saved as {kind}"
            );
        }
        fs::remove_dir_all(root).unwrap();
    }
    // Never to a person who has the name.
    let root = journal("follows-no-one", &[("snooze", "Person", "Snooze")]);
    assert_eq!(
        connected(&root, to("snooze__place")),
        [edge("priya", "works-at", "snooze__place")]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_days_rows_connect_the_friend_and_the_city_each_as_itself() {
    let root = journal(
        "copresence",
        &[
            ("austin", "Person", "Austin"),
            ("austin__place", "Place", "Austin"),
            ("priya", "Person", "Priya"),
        ],
    );
    let row = |kind: &str, name: &str, moment: &str| {
        json!({"type": kind, "name": name, "segments": [moment]})
            .as_object()
            .unwrap()
            .clone()
    };
    let mut pairs: Vec<_> = copresence::extract_copresence_edges(
        &[
            row("Person", "Austin", "s1"),
            row("Place", "Austin", "s2"),
            row("Person", "Priya", "s2"),
        ],
        &context(),
        &mut EdgeResolver::new(&root),
    )
    .unwrap()
    .into_iter()
    .map(|row| (row.src, row.dst))
    .collect();
    pairs.sort();
    assert_eq!(pairs, [("austin__place".to_owned(), "priya".to_owned())]);
    fs::remove_dir_all(root).unwrap();
}
