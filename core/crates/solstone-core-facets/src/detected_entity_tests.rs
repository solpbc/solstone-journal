// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

use std::fs;

use jiff::tz::{Offset, TimeZone};
use serde_json::{Value, json};

use crate::store::{cutoff_day, exclusion_tier};
use crate::store_tests::{
    TempDir, create_test_facet, write_facet_relationship, write_journal_entity,
};
use crate::{
    DetectedEntityInput, FacetEntityWriteError, forget_segment_detections,
    iter_detected_entity_names_since, iter_detected_entity_names_since_strict,
    load_detected_entities_recent, read_detected_entities, read_detected_entity_names_strict,
    save_detected_entity, update_detected_entity, upsert_detection_segment,
};

fn write_detected(root: &std::path::Path, facet: &str, day: &str, rows: &[Value]) {
    let path = root.join(format!("facets/{facet}/entities/{day}.jsonl"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        rows.iter()
            .map(|row| serde_json::to_string(row).unwrap() + "\n")
            .collect::<String>(),
    )
    .unwrap();
}

fn input(entity_type: &str, name: &str, description: &str) -> DetectedEntityInput {
    DetectedEntityInput {
        entity_type: entity_type.to_owned(),
        name: name.to_owned(),
        description: description.to_owned(),
    }
}

fn attach_entity(
    root: &std::path::Path,
    facet: &str,
    entity_id: &str,
    name: &str,
    blocked: bool,
    detached: bool,
    relationship_extra: Value,
) {
    write_journal_entity(root, entity_id, Some(entity_id));
    fs::write(
        root.join(format!("entities/{entity_id}/entity.json")),
        serde_json::to_vec(&json!({
            "id": entity_id,
            "name": name,
            "type": "Person",
            "blocked": blocked,
        }))
        .unwrap(),
    )
    .unwrap();
    let mut relationship = relationship_extra.as_object().cloned().unwrap_or_default();
    relationship.insert("entity_id".to_owned(), Value::String(entity_id.to_owned()));
    if detached {
        relationship.insert("detached".to_owned(), Value::Bool(true));
    }
    write_facet_relationship(root, facet, entity_id, Value::Object(relationship));
}

#[test]
fn detected_save_is_fold_insensitive_but_update_is_exact() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    save_detected_entity(
        temporary.path(),
        "scope",
        "20260101",
        "kind",
        "Straße",
        "one",
    )
    .unwrap();
    assert!(matches!(
        save_detected_entity(
            temporary.path(),
            "scope",
            "20260101",
            "kind",
            "STRASSE",
            "two"
        ),
        Err(FacetEntityWriteError::EntityExists { .. })
    ));
    assert!(matches!(
        update_detected_entity(
            temporary.path(),
            "scope",
            "20260101",
            None,
            "STRASSE",
            "two"
        ),
        Err(FacetEntityWriteError::EntityNotFound { .. })
    ));
    update_detected_entity(temporary.path(), "scope", "20260101", None, "Straße", "two").unwrap();
    assert_eq!(
        read_detected_entities(temporary.path(), "scope", "20260101")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn detected_reader_treats_missing_and_directory_paths_as_empty() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    assert!(
        read_detected_entities(temporary.path(), "scope", "20260101")
            .unwrap()
            .is_empty()
    );
    fs::create_dir_all(
        temporary
            .path()
            .join("facets/scope/entities/20260102.jsonl"),
    )
    .unwrap();
    assert!(
        read_detected_entities(temporary.path(), "scope", "20260102")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn detected_reader_skips_malformed_rows_and_fills_missing_ids() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    let path = temporary
        .path()
        .join("facets/scope/entities/20260101.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        "not json\n{\"type\":\"Person\",\"name\":\"Alice\",\"description\":\"ok\"}\n",
    )
    .unwrap();
    let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], "alice");
}

#[test]
fn strict_detected_reader_preserves_valid_row_order_and_rejects_bad_rows() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    let path = temporary
        .path()
        .join("facets/scope/entities/20260101.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        "\n{\"type\":\"Person\",\"name\":\"Ada\"}\n{\"type\":\"Tool\",\"name\":\"Beacon\"}\n",
    )
    .unwrap();
    assert_eq!(
        read_detected_entity_names_strict(temporary.path(), "scope", "20260101").unwrap(),
        vec!["Ada", "Beacon"]
    );

    for contents in [
        "not json\n",
        "[]\n",
        "{\"type\":\"x\",\"name\":\"Ada\"}\n",
        "{\"type\":\"Person\"}\n",
        "{\"type\":\"Person\",\"name\":\"  \"}\n",
    ] {
        fs::write(&path, contents).unwrap();
        assert!(
            read_detected_entity_names_strict(temporary.path(), "scope", "20260101").is_err(),
            "{contents:?} must fail strictly"
        );
    }
}

#[test]
fn invalid_detected_rows_are_dropped_after_a_write_round_trip() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[
            json!({"id":"valid","type":"Person","name":"Valid","description":"before"}),
            json!({"id":"invalid","type":"x","name":"Invalid","description":"bad"}),
        ],
    );
    let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
    assert_eq!(rows.len(), 1);
    update_detected_entity(
        temporary.path(),
        "scope",
        "20260101",
        None,
        "Valid",
        "after",
    )
    .unwrap();
    let raw = fs::read_to_string(
        temporary
            .path()
            .join("facets/scope/entities/20260101.jsonl"),
    )
    .unwrap();
    assert!(raw.contains("Valid"));
    assert!(!raw.contains("Invalid"));
}

#[test]
fn recent_detections_keep_the_newest_description_and_count_every_day() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"Alice","description":"old"})],
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260102",
        &[json!({"type":"Person","name":"Alice","description":"new"})],
    );
    let rows = load_detected_entities_recent(temporary.path(), "scope", 36500)
        .unwrap()
        .detected;
    assert_eq!(
        rows,
        vec![
            json!({"type":"Person","name":"Alice","description":"new","count":2,"last_seen":"20260102"})
        ]
    );
}

#[test]
fn recent_detections_exclude_matched_attached_twins() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    attach_entity(
        temporary.path(),
        "scope",
        "alice",
        "Alice",
        false,
        false,
        json!({}),
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"Alice","description":"seen"})],
    );
    assert!(
        load_detected_entities_recent(temporary.path(), "scope", 36500)
            .unwrap()
            .detected
            .is_empty()
    );
}

#[test]
fn recent_detections_exclude_ambiguous_attached_name_and_keep_its_tier() {
    // Polarity guard — green before and after the wave; reddens if this caller is
    // moved to the public find_matching_entity wrapper instead of the detailed entry point.
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    attach_entity(
        temporary.path(),
        "scope",
        "sam-one",
        "Sam Person",
        false,
        false,
        json!({}),
    );
    attach_entity(
        temporary.path(),
        "scope",
        "sam-two",
        "Sam Person",
        false,
        false,
        json!({}),
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"Sam Person","description":"seen"})],
    );
    assert!(
        load_detected_entities_recent(temporary.path(), "scope", 36500)
            .unwrap()
            .detected
            .is_empty()
    );
    assert_eq!(
        exclusion_tier(temporary.path(), "scope", "Sam Person").unwrap(),
        Some(solstone_core_entity_matching::MatchTier::Exact)
    );
}

#[test]
fn recent_detections_keep_unmatched_names() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    attach_entity(
        temporary.path(),
        "scope",
        "alice",
        "Alice",
        false,
        false,
        json!({}),
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"Bob","description":"seen"})],
    );
    assert_eq!(
        load_detected_entities_recent(temporary.path(), "scope", 36500)
            .unwrap()
            .detected
            .len(),
        1
    );
}

#[test]
fn detached_attached_entities_do_not_exclude_detected_twins() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    attach_entity(
        temporary.path(),
        "scope",
        "alice",
        "Alice",
        false,
        true,
        json!({}),
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"Alice","description":"seen"})],
    );
    assert_eq!(
        load_detected_entities_recent(temporary.path(), "scope", 36500)
            .unwrap()
            .detected
            .len(),
        1
    );
}

#[test]
fn hidden_entities_exclude_their_detected_twins() {
    // A hidden entity is reached through the entity, so its name never shows
    // as an unattached detection: attached, detached by the hide, or detached
    // earlier by the owner.
    for (blocked, relationship) in [
        (true, json!({})),
        (true, json!({"detached": true, "detached_by": "hide"})),
        (true, json!({"detached": true})),
        (false, json!({"detached": true, "detached_by": "hide"})),
    ] {
        let temporary = TempDir::new();
        create_test_facet(temporary.path(), "scope");
        attach_entity(
            temporary.path(),
            "scope",
            "alice",
            "Alice",
            blocked,
            false,
            relationship.clone(),
        );
        write_detected(
            temporary.path(),
            "scope",
            "20260101",
            &[
                json!({"type":"Person","name":"Alice","description":"seen"}),
                json!({"type":"Person","name":"Bob","description":"seen"}),
            ],
        );
        let recent = load_detected_entities_recent(temporary.path(), "scope", 36500).unwrap();
        let names: Vec<_> = recent
            .detected
            .iter()
            .map(|row| row["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, vec!["Bob"], "{relationship}");
        assert!(recent.hidden.is_empty());
    }
}

#[test]
fn exclusion_candidates_merge_identity_name_with_relationship_email() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    attach_entity(
        temporary.path(),
        "scope",
        "alice",
        "Authoritative Alice",
        false,
        false,
        json!({"name":"stale relationship name","emails":["alice@example.test"]}),
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"Authoritative Alice","description":"seen"})],
    );
    assert!(
        load_detected_entities_recent(temporary.path(), "scope", 36500)
            .unwrap()
            .detected
            .is_empty()
    );
}

#[test]
fn exclusion_candidates_preserve_relationship_emails() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    attach_entity(
        temporary.path(),
        "scope",
        "alice",
        "Authoritative Alice",
        false,
        false,
        json!({"emails":["alice@example.test"]}),
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"alice@example.test","description":"seen"})],
    );
    assert!(
        load_detected_entities_recent(temporary.path(), "scope", 36500)
            .unwrap()
            .detected
            .is_empty()
    );
}

#[test]
fn cutoff_uses_the_supplied_local_date_not_its_utc_calendar_day() {
    let offset = Offset::from_seconds(-8 * 60 * 60).unwrap();
    let local = solstone_core_time::from_local(
        &TimeZone::fixed(offset),
        jiff::civil::date(2026, 1, 1).at(23, 30, 0, 0),
    )
    .single()
    .unwrap();
    assert_eq!(
        local.with_time_zone(TimeZone::UTC).date().to_string(),
        "2026-01-02"
    );
    assert_eq!(cutoff_day(local.date(), 1), "20251231");
}

#[test]
fn upsert_updates_rows_in_place_and_sorts_deduplicated_segments() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[
            json!({"id":"alice","type":"Person","name":"Alice","description":"old","segments":["z","a","z"]}),
        ],
    );
    let report = upsert_detection_segment(
        temporary.path(),
        "scope",
        "20260101",
        "m",
        &[input("Person", "Alice", "new")],
    )
    .unwrap();
    assert_eq!(report.wrote, 1);
    let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["description"], "new");
    assert_eq!(rows[0]["segments"], json!(["a", "m", "z"]));
}

#[test]
fn upsert_normalizes_legacy_object_segment_rows() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[
            json!({"id":"alice","type":"Person","name":"Alice","description":"old","segments":[{"segment":"z"},{"segment":"a"}]}),
        ],
    );
    upsert_detection_segment(
        temporary.path(),
        "scope",
        "20260101",
        "m",
        &[input("Person", "Alice", "new")],
    )
    .unwrap();
    assert_eq!(
        read_detected_entities(temporary.path(), "scope", "20260101").unwrap()[0]["segments"],
        json!(["a", "m", "z"])
    );
}

#[test]
fn upsert_appends_each_distinct_new_detection_once() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    upsert_detection_segment(
        temporary.path(),
        "scope",
        "20260101",
        "segment",
        &[
            input("Person", "Alice", "a"),
            input("Company", "Acme", "b"),
            input("Project", "Beacon", "c"),
        ],
    )
    .unwrap();
    assert_eq!(
        read_detected_entities(temporary.path(), "scope", "20260101")
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn upsert_keeps_each_written_name_when_two_share_a_slug() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    for (first, second) in [("张三", "章三"), ("Muñoz", "Munoz"), ("Əli", "Li")] {
        assert_eq!(
            solstone_core_entity_matching::entity_slug(first),
            solstone_core_entity_matching::entity_slug(second)
        );
        // In one segment, then across two.
        upsert_detection_segment(
            temporary.path(),
            "scope",
            "20260101",
            "a",
            &[
                input("Person", first, "first note"),
                input("Person", second, "second note"),
            ],
        )
        .unwrap();
        upsert_detection_segment(
            temporary.path(),
            "scope",
            "20260102",
            "a",
            &[input("Person", first, "first note")],
        )
        .unwrap();
        upsert_detection_segment(
            temporary.path(),
            "scope",
            "20260102",
            "b",
            &[input("Person", second, "second note")],
        )
        .unwrap();
        for day in ["20260101", "20260102"] {
            let rows = read_detected_entities(temporary.path(), "scope", day).unwrap();
            for (name, note) in [(first, "first note"), (second, "second note")] {
                let row = rows.iter().find(|row| row["name"] == name).unwrap();
                assert_eq!(row["description"], note);
                assert_eq!(row["id"], solstone_core_entity_matching::entity_slug(name));
            }
        }
    }
}

#[test]
fn upsert_keeps_one_row_for_one_written_name() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    for (segment, name) in [("a", "Weiß"), ("b", "WEISS"), ("c", "Ｗｅｉｓｓ")] {
        upsert_detection_segment(
            temporary.path(),
            "scope",
            "20260101",
            segment,
            &[input("Person", name, segment)],
        )
        .unwrap();
    }
    let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["segments"], json!(["a", "b", "c"]));
}

#[test]
fn upsert_has_no_empty_id_for_a_name_with_letters_and_drops_a_blank_name() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    let report = upsert_detection_segment(
        temporary.path(),
        "scope",
        "20260101",
        "a",
        &[
            input("Person", "ᲒᲘᲝᲠᲒᲘ", "first note"),
            input("Person", "ᲜᲘᲜᲝ", "second note"),
            input("Person", "Ə", "third note"),
            input("Person", "   ", "blank"),
        ],
    )
    .unwrap();
    assert_eq!(report.wrote, 3);
    let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|row| row["id"] != ""));
}

#[test]
fn upsert_leaves_a_row_collapsed_before_this_store_as_it_is() {
    // A row written when one slug meant one row stays, under the name it kept.
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[
            json!({"id":"jose","type":"Person","name":"José","description":"old","segments":["a","b"]}),
        ],
    );
    upsert_detection_segment(
        temporary.path(),
        "scope",
        "20260101",
        "c",
        &[input("Person", "Jose", "new")],
    )
    .unwrap();
    let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
    assert_eq!(rows.len(), 2);
    let kept = rows.iter().find(|row| row["name"] == "José").unwrap();
    assert_eq!(kept["description"], "old");
    assert_eq!(kept["segments"], json!(["a", "b"]));
}

#[test]
fn upsert_uses_existing_id_before_deriving_a_slug_from_the_old_name() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"id":"renamed","type":"Person","name":"Legacy Name","description":"old"})],
    );
    upsert_detection_segment(
        temporary.path(),
        "scope",
        "20260101",
        "segment",
        &[input("Person", "Renamed", "new")],
    )
    .unwrap();
    let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], "Renamed");
}

#[test]
fn upsert_leaves_a_renamed_row_alone_when_the_day_has_the_detected_name() {
    let renamed = json!({"id":"munoz","type":"Person","name":"Jorge Muñoz","description":"plays the cello","segments":["a"]});
    let written = json!({"id":"munoz","type":"Person","name":"Munoz","description":"runs the bakery","segments":["b"]});
    for rows in [
        [renamed.clone(), written.clone()],
        [written.clone(), renamed.clone()],
    ] {
        let temporary = TempDir::new();
        create_test_facet(temporary.path(), "scope");
        write_detected(temporary.path(), "scope", "20260101", &rows);
        upsert_detection_segment(
            temporary.path(),
            "scope",
            "20260101",
            "c",
            &[input("Person", "Munoz", "sold the bakery")],
        )
        .unwrap();
        let after = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
        assert_eq!(after.len(), 2);
        // As it was, but for the id: a save gives every row its name's.
        let mut left = renamed.clone();
        left["id"] = json!("jorge_munoz");
        assert!(after.contains(&left), "{after:?}");
        let own = after.iter().find(|row| row["name"] == "Munoz").unwrap();
        assert_eq!(own["description"], "sold the bakery");
        assert_eq!(own["segments"], json!(["b", "c"]));
    }
}

#[test]
fn names_since_keeps_one_tuple_per_day() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[json!({"type":"Person","name":"Alice"})],
    );
    write_detected(
        temporary.path(),
        "scope",
        "20260102",
        &[json!({"type":"Person","name":"Alice"})],
    );
    assert_eq!(
        iter_detected_entity_names_since(temporary.path(), "20260101").unwrap(),
        vec![
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260101".to_owned()
            ),
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260102".to_owned()
            ),
        ]
    );
    assert_eq!(
        iter_detected_entity_names_since_strict(temporary.path(), "20260101", None).unwrap(),
        vec![
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260101".to_owned()
            ),
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260102".to_owned()
            ),
        ]
    );

    create_test_facet(temporary.path(), "other");
    let malformed = temporary
        .path()
        .join("facets/other/entities/20260101.jsonl");
    fs::create_dir_all(malformed.parent().unwrap()).unwrap();
    fs::write(malformed, "not json\n").unwrap();
    assert_eq!(
        iter_detected_entity_names_since_strict(temporary.path(), "20260101", Some("scope"),)
            .unwrap(),
        vec![
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260101".to_owned()
            ),
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260102".to_owned()
            ),
        ]
    );
}

#[test]
fn names_since_does_not_deduplicate_rows_within_one_day() {
    let temporary = TempDir::new();
    create_test_facet(temporary.path(), "scope");
    write_detected(
        temporary.path(),
        "scope",
        "20260101",
        &[
            json!({"type":"Person","name":"Alice"}),
            json!({"type":"Person","name":"Alice"}),
        ],
    );
    assert_eq!(
        iter_detected_entity_names_since(temporary.path(), "20260101").unwrap(),
        vec![
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260101".to_owned()
            ),
            (
                "Alice".to_owned(),
                "scope".to_owned(),
                "20260101".to_owned()
            ),
        ]
    );
}

/// The owner added one row and wrote the description of the other.
#[test]
fn upsert_keeps_the_owners_words() {
    for row in [
        json!({"id":"mina_okafor","type":"Person","name":"Mina Okafor","description":"My neighbour."}),
        json!({"id":"mina_okafor","type":"Person","name":"Mina Okafor","description":"My neighbour.",
            "described_by":"owner","segments":["a"]}),
    ] {
        let temporary = TempDir::new();
        create_test_facet(temporary.path(), "scope");
        write_detected(temporary.path(), "scope", "20260101", &[row]);
        let mina = [input("Person", "Mina Okafor", "Spoke in the call.")];
        upsert_detection_segment(temporary.path(), "scope", "20260101", "b", &mina).unwrap();
        let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["description"], "My neighbour.");
        // Nor do they go with a recording that no longer finds her.
        for origin in ["a", "b"] {
            forget_segment_detections(temporary.path(), "20260101", origin, &[], true).unwrap();
        }
        let rows = read_detected_entities(temporary.path(), "scope", "20260101").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["description"], "My neighbour.");
        assert!(rows[0].get("segments").is_none());
    }
}

#[test]
fn forgetting_a_recording_takes_it_out_of_each_row_its_new_look_does_not_list() {
    let row = |kind: &str, name: &str, by: Option<&str>, segments: Value| {
        let mut row = json!({"id":solstone_core_entity_matching::entity_slug(name),"type":kind,
            "name":name,"description":"As it was."});
        for (key, value) in [("described_by", json!(by)), ("segments", segments)] {
            if !value.is_null() {
                row[key] = value;
            }
        }
        row
    };
    let gone = [
        row("Person", "Tobias Fenn", Some("a"), json!(["a"])),
        row("Tool", "Quill", None, json!([{"segment":"a"}])),
        // The new look has the town, not the person.
        row("Person", "Marlow", Some("a"), json!(["a"])),
    ];
    let same = [
        row("Person", "Mina Okafor", Some("a"), json!(["a"])),
        // Detection spelled it its own way.
        row("Person", "Lena-Marsh", Some("a"), json!(["a"])),
        row("Place", "Marlow", Some("a"), json!(["a"])),
        row("Person", "Ines Vale", Some("b"), json!(["b"])),
        row("Person", "Added By Hand", None, Value::Null),
    ];
    let narrowed = [
        row("Company", "Cedar", Some("a"), json!(["a", "b"])),
        row("Company", "Fox", Some("b"), json!(["a", "b"])),
        row("Company", "Heron", Some("owner"), json!(["a", "b"])),
        row("Company", "Lark", Some("owner"), json!(["a"])),
    ];
    let temporary = TempDir::new();
    let root = temporary.path();
    let all: Vec<Value> = [&gone[..], &same[..], &narrowed[..]].concat();
    for facet in ["scope", "other"] {
        create_test_facet(root, facet);
        write_detected(root, facet, "20260101", &all);
    }
    write_detected(root, "scope", "20260102", &all);
    let listed = [
        ("Person", "mina okafor"),
        ("Person", "Lena Marsh"),
        ("Place", "Marlow"),
    ];
    forget_segment_detections(root, "20260101", "a", &listed, true).unwrap();

    let mut expected = same.to_vec();
    let mut left = narrowed;
    left[0]["description"] = json!("");
    left[0].as_object_mut().unwrap().remove("described_by");
    for row in &mut left[..3] {
        row["segments"] = json!(["b"]);
    }
    left[3].as_object_mut().unwrap().remove("segments");
    expected.extend(left);
    for facet in ["scope", "other"] {
        let rows = read_detected_entities(root, facet, "20260101").unwrap();
        assert_eq!(rows.len(), expected.len(), "{rows:?}");
        for row in &expected {
            assert!(rows.contains(row), "{row} in {rows:?}");
        }
    }
    assert_eq!(
        read_detected_entities(root, "scope", "20260102").unwrap(),
        all
    );
}

/// While the day can't be locked, nothing is changed and the next try finishes.
#[test]
fn forgetting_a_recording_waits_for_a_day_it_cannot_lock() {
    let temporary = TempDir::new();
    let root = temporary.path();
    create_test_facet(root, "scope");
    let row = json!({"id":"tobias_fenn","type":"Person","name":"Tobias Fenn","description":"","segments":["a"]});
    write_detected(root, "scope", "20260101", &[row]);
    let path = root.join("facets/scope/entities/20260101.jsonl");
    let before = fs::read(&path).unwrap();
    let lock = root.join("health/locks/facet-trust.lock");
    let _ = fs::remove_file(&lock);
    fs::create_dir_all(&lock).unwrap();
    assert!(forget_segment_detections(root, "20260101", "a", &[], true).is_err());
    assert_eq!(fs::read(&path).unwrap(), before);
    fs::remove_dir(&lock).unwrap();
    forget_segment_detections(root, "20260101", "a", &[], true).unwrap();
    assert!(
        read_detected_entities(root, "scope", "20260101")
            .unwrap()
            .is_empty()
    );
}
