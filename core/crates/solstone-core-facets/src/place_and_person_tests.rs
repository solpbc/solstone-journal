// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A place and a person of one name, from the daily log to a saved entity.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::{
    DetectedEntityInput, DetectedLinkRef, FacetEntityCreateOutcome, FacetEntityWriteError,
    add_entity_aka, attach_or_reactivate_entity_for_owner, create_facet,
    create_facet_entity_if_absent, iter_detected_entity_names_and_types_since_strict,
    iter_detected_entity_names_since_strict, load_all_attached_entities,
    load_all_facet_relationships_across_facets, load_detected_entities_recent_at,
    load_detected_link_days, narrow_detections, read_detected_entities, restore_detections,
    update_detected_entity, update_facet_entity_identity, upsert_detection_segment,
};

const DAY: &str = "20260105";

struct Journal(PathBuf);

impl Journal {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "solstone-core-place-and-person-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        for facet in ["work", "home"] {
            create_facet(&root, facet, facet, "Description", "blue", "💼", None).unwrap();
        }
        Self(root)
    }

    /// What one recording named, as `(type, name, description)`.
    fn heard(&self, day: &str, recording: &str, found: &[(&str, &str, &str)]) {
        let found: Vec<_> = found
            .iter()
            .map(|(kind, name, description)| DetectedEntityInput {
                entity_type: (*kind).to_owned(),
                name: (*name).to_owned(),
                description: (*description).to_owned(),
            })
            .collect();
        upsert_detection_segment(
            &self.0,
            "work",
            day,
            &format!("{day}/mic/{recording}"),
            &found,
        )
        .unwrap();
    }

    /// The day's rows, as `(type, name, description, recordings)`.
    fn rows(&self, day: &str) -> Vec<(String, String, String, usize)> {
        let text = |row: &Value, key: &str| row[key].as_str().unwrap_or_default().to_owned();
        read_detected_entities(&self.0, "work", day)
            .unwrap()
            .iter()
            .map(|row| {
                (
                    text(row, "type"),
                    text(row, "name"),
                    text(row, "description"),
                    row["segments"].as_array().map_or(0, Vec::len),
                )
            })
            .collect()
    }

    /// Save a new entity the way an automatic step does.
    fn save(&self, facet: &str, kind: &str, name: &str) -> Option<String> {
        match create_facet_entity_if_absent(&self.0, facet, kind, name, "").unwrap() {
            FacetEntityCreateOutcome::Created { entity_id, .. } => Some(entity_id),
            FacetEntityCreateOutcome::Exists => None,
        }
    }

    /// Add an entity the way the owner does.
    fn add(&self, facet: &str, kind: &str, name: &str) -> String {
        attach_or_reactivate_entity_for_owner(&self.0, facet, kind, name, "")
            .unwrap()
            .relationship["entity_id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn write(&self, relative: &str, value: &Value) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
    }

    fn identity(&self, id: &str) -> Vec<u8> {
        fs::read(self.0.join(format!("entities/{id}/entity.json"))).unwrap()
    }

    fn ids(&self) -> BTreeSet<String> {
        fs::read_dir(self.0.join("entities"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn row(
    kind: &str,
    name: &str,
    description: &str,
    recordings: usize,
) -> (String, String, String, usize) {
    (
        kind.to_owned(),
        name.to_owned(),
        description.to_owned(),
        recordings,
    )
}

#[test]
fn a_person_and_a_place_of_one_name_keep_their_own_rows() {
    let journal = Journal::new();
    journal.heard(DAY, "090000_300", &[("Person", "Austin", "a friend")]);
    journal.heard(DAY, "180000_300", &[("Place", "Austin", "a city")]);
    let friend = row("Person", "Austin", "a friend", 1);
    assert_eq!(
        journal.rows(DAY),
        [friend.clone(), row("Place", "Austin", "a city", 1)]
    );

    // A company is the same kind of thing as a place, and never the friend.
    journal.heard(DAY, "190000_300", &[("Company", "Austin", "a firm")]);
    assert_eq!(
        journal.rows(DAY),
        [row("Company", "Austin", "a firm", 2), friend]
    );

    // One recording can name both, in either order.
    journal.heard(
        DAY,
        "200000_300",
        &[("Place", "Austin", "the city"), ("Person", "Austin", "him")],
    );
    let both = [
        row("Person", "Austin", "him", 2),
        row("Place", "Austin", "the city", 3),
    ];
    assert_eq!(journal.rows(DAY), both);
    journal.heard(
        DAY,
        "200000_300",
        &[("Person", "Austin", "him"), ("Place", "Austin", "the city")],
    );
    assert_eq!(journal.rows(DAY), both);
}

#[test]
fn a_recovered_recording_goes_back_to_the_row_it_was_in() {
    let journal = Journal::new();
    journal.heard(DAY, "090000_300", &[("Person", "Austin", "a friend")]);
    journal.heard(
        DAY,
        "100000_300",
        &[("Person", "Austin", "him"), ("Place", "Austin", "a city")],
    );
    let whole = journal.rows(DAY);
    let gone = BTreeSet::from([format!("{DAY}/mic/100000_300")]);
    let kept = narrow_detections(&journal.0, "work", DAY, &gone).unwrap();
    assert_eq!(journal.rows(DAY), [row("Person", "Austin", "", 1)]);
    // The city came up again meanwhile.
    journal.heard(DAY, "110000_300", &[("Place", "Austin", "a big city")]);
    restore_detections(&journal.0, "work", DAY, &kept).unwrap();
    assert_eq!(
        journal.rows(DAY),
        [whole[0].clone(), row("Place", "Austin", "a big city", 2)]
    );
}

#[test]
fn an_edit_reaches_the_row_of_the_type_it_names() {
    let journal = Journal::new();
    journal.heard(
        DAY,
        "090000_300",
        &[
            ("Person", "Austin", "a friend"),
            ("Place", "Austin", "a city"),
            ("Tool", "Figma", "for drawing"),
        ],
    );
    let update = |kind: Option<&str>, name: &str| {
        update_detected_entity(&journal.0, "work", DAY, kind, name, "edited")
    };
    let before = journal.rows(DAY);
    assert!(matches!(
        update(None, "Austin"),
        Err(FacetEntityWriteError::DetectedTypeNeeded { name }) if name == "Austin"
    ));
    assert_eq!(journal.rows(DAY), before);
    update(Some("Place"), "Austin").unwrap();
    // A name only one row has needs no type.
    update(None, "Figma").unwrap();
    assert_eq!(
        journal.rows(DAY),
        [
            before[0].clone(),
            row("Place", "Austin", "edited", 1),
            row("Tool", "Figma", "edited", 1)
        ]
    );
}

#[test]
fn a_place_gets_an_id_no_other_name_can_have() {
    for by_owner in [false, true] {
        let journal = Journal::new();
        let make = |facet: &str, kind: &str, name: &str| {
            if by_owner {
                journal.add(facet, kind, name)
            } else {
                journal.save(facet, kind, name).unwrap()
            }
        };
        assert_eq!(make("work", "Place", "Austin"), "austin__place");
        let city = journal.identity("austin__place");
        // The friend, wherever the city is, gets the id a person always has.
        assert_eq!(make("work", "Person", "Austin"), "austin");
        assert_eq!(journal.identity("austin__place"), city);
        assert_eq!(make("home", "Person", "Priya"), "priya");
        assert_eq!(make("home", "Place", "Priya"), "priya__place");
        assert_eq!(make("work", "Company", "Acme"), "acme");
        assert_eq!(make("work", "Tool", "Figma"), "figma");
    }
}

#[test]
fn a_person_never_takes_over_a_city_that_holds_the_plain_id() {
    // An entity the owner changed to a place keeps the id it had.
    let journal = Journal::new();
    journal.write(
        "entities/austin/entity.json",
        &json!({"id": "austin", "name": "Austin", "type": "Place"}),
    );
    let city = journal.identity("austin");
    assert_eq!(journal.add("work", "Person", "Austin"), "austin__person");
    assert_eq!(journal.identity("austin"), city);
    // The place is still found, by its own type and by a company's.
    assert_eq!(journal.add("work", "Place", "Austin"), "austin");
    assert_eq!(journal.save("home", "Company", "Austin"), None);
    assert_eq!(
        journal.ids(),
        BTreeSet::from(["austin".to_owned(), "austin__person".to_owned()])
    );
    // The friend is found again, by either way of adding, after a rename too.
    assert_eq!(journal.add("home", "Person", "Austin"), "austin__person");
    journal.write(
        "entities/austin__person/entity.json",
        &json!({"id": "austin__person", "name": "Austin Rivera", "type": "Person"}),
    );
    assert_eq!(journal.save("home", "Person", "Austin"), None);
    assert_eq!(journal.ids().len(), 2);
}

#[test]
fn a_person_merged_away_beside_a_place_is_not_made_again() {
    let journal = Journal::new();
    for (id, name, kind) in [
        ("austin", "Austin", "Place"),
        ("austin_rivera", "Austin Rivera", "Person"),
    ] {
        let entity = json!({"id": id, "name": name, "type": kind});
        journal.write(&format!("entities/{id}/entity.json"), &entity);
    }
    journal.write(
        "entities/retired.json",
        &json!({"ids": {"austin__person": {
            "state": "merged", "dir": "austin__person", "successor": "austin_rivera"
        }}}),
    );
    let before = journal.ids();
    assert_eq!(journal.save("work", "Person", "Austin"), None);
    assert!(
        attach_or_reactivate_entity_for_owner(&journal.0, "work", "Person", "Austin", "").is_err()
    );
    assert_eq!(journal.ids(), before);
}

#[test]
fn a_company_and_a_place_of_one_name_are_saved_once() {
    let journal = Journal::new();
    journal.save("work", "Place", "Snooze").unwrap();
    assert_eq!(journal.save("work", "Company", "Snooze"), None);
    assert_eq!(journal.save("home", "Company", "Snooze"), None);
    journal.save("work", "Company", "Acme").unwrap();
    assert_eq!(journal.save("work", "Place", "Acme"), None);
    assert_eq!(journal.save("home", "Place", "Acme"), None);
    assert_eq!(
        journal.ids(),
        BTreeSet::from(["acme".to_owned(), "snooze__place".to_owned()])
    );
    // The name is one place's however it's spelled.
    journal.save("work", "Place", "Café Luna").unwrap();
    assert_eq!(journal.save("work", "Place", "Cafe Luna"), None);
    // "Austin Place" isn't the city.
    journal.save("work", "Place", "Austin").unwrap();
    assert_eq!(
        journal.save("work", "Company", "Austin Place").as_deref(),
        Some("austin_place")
    );
}

#[test]
fn a_hidden_city_leaves_the_friend_in_the_list_and_the_reverse() {
    for (hidden, shown) in [("Place", "Person"), ("Person", "Place")] {
        let journal = Journal::new();
        let id = journal.add("work", hidden, "Austin");
        journal.write(
            &format!("entities/{id}/entity.json"),
            &json!({"id": id, "name": "Austin", "type": hidden, "blocked": true}),
        );
        journal.heard(
            DAY,
            "090000_300",
            &[(hidden, "Austin", "hidden"), (shown, "Austin", "shown")],
        );
        let recent = load_detected_entities_recent_at(
            &journal.0,
            "work",
            30,
            "2026-01-06T12:00:00Z".parse().unwrap(),
        )
        .unwrap();
        let types: Vec<_> = recent
            .detected
            .iter()
            .map(|row| row["type"].as_str().unwrap())
            .collect();
        assert_eq!(types, [shown], "{hidden} hidden");
        assert!(journal.save("work", shown, "Austin").is_some());
    }
}

#[test]
fn each_saved_one_has_the_days_of_its_own_rows() {
    let journal = Journal::new();
    journal.heard(
        "20260105",
        "090000_300",
        &[("Person", "Austin", "a friend")],
    );
    journal.heard("20260106", "090000_300", &[("Place", "Austin", "a city")]);
    journal.heard("20260107", "090000_300", &[("Company", "Austin", "a firm")]);
    let (austin, numbered) = (json!({"name": "Austin"}), json!({"name": "Austin 2"}));
    let days = |links: &[(&str, &str)]| -> BTreeMap<String, String> {
        let links: Vec<_> = links
            .iter()
            .map(|(id, kind)| DetectedLinkRef {
                relationship_dir: id,
                entity_dir: id,
                entity_id: id,
                entity_type: Some(kind),
                identity: if *id == "austin_2" {
                    &numbered
                } else {
                    &austin
                },
                established_day: None,
            })
            .collect();
        load_detected_link_days(&journal.0, "work", &links, "20260110")
            .unwrap()
            .into_iter()
            .collect()
    };
    let day = |id: &str, day: &str| (id.to_owned(), day.to_owned());
    assert_eq!(
        days(&[("austin", "Person"), ("austin__place", "Place")]),
        BTreeMap::from([day("austin", "20260105"), day("austin__place", "20260107")])
    );
    // Whichever of the two is saved has both a company's days and a place's.
    assert_eq!(
        days(&[("austin", "Company")]),
        BTreeMap::from([day("austin", "20260107")])
    );
    assert_eq!(
        days(&[("austin__place", "Place")]),
        BTreeMap::from([day("austin__place", "20260107")])
    );
    // The owner made each of the first two the other, so the ones saved since
    // have other ids. "Austin 2" always had its own.
    for (id, name, kind) in [
        ("austin", "Austin", "Place"),
        ("austin__person", "Austin", "Person"),
        ("austin__place", "Austin", "Person"),
        ("austin__place_2", "Austin", "Place"),
    ] {
        let entity = json!({"id": id, "name": name, "type": kind});
        journal.write(&format!("entities/{id}/entity.json"), &entity);
    }
    assert_eq!(
        days(&[("austin", "Place"), ("austin__person", "Person")]),
        BTreeMap::from([day("austin", "20260107"), day("austin__person", "20260105")])
    );
    assert_eq!(
        days(&[("austin__place", "Person"), ("austin__place_2", "Place")]),
        BTreeMap::from([
            day("austin__place", "20260105"),
            day("austin__place_2", "20260107")
        ])
    );
    let other = json!({"id": "austin_2", "name": "Austin 2", "type": "Person"});
    journal.write("entities/austin_2/entity.json", &other);
    assert_eq!(days(&[("austin_2", "Person")]), BTreeMap::new());
}

#[test]
fn a_rename_reaches_the_one_it_names_and_the_name_alone_neither() {
    let journal = Journal::new();
    journal.add("work", "Person", "Austin");
    journal.add("work", "Place", "Austin");
    journal.add("work", "Person", "Dallas Reed");
    let rename = |id: Option<&str>, from: &str, to: &str, kind: &str, aka: &[&str]| {
        let aka: Vec<_> = aka.iter().map(ToString::to_string).collect();
        update_facet_entity_identity(
            &journal.0,
            "work",
            from,
            to,
            kind,
            &aka,
            None,
            id,
            json!({}),
            |_| Ok(()),
        )
    };
    let friend = journal.identity("austin");
    let city = journal.identity("austin__place");
    assert!(matches!(
        rename(None, "Austin", "Austin, Texas", "", &[]),
        Err(FacetEntityWriteError::NameUnclear { .. })
    ));
    assert_eq!(journal.identity("austin"), friend);
    assert_eq!(journal.identity("austin__place"), city);

    // The city keeps the name it shares, and takes one that's a friend's.
    let id = Some("austin__place");
    rename(id, "Austin", "Austin", "Place", &["ATX", "Dallas Reed"]).unwrap();
    rename(id, "Austin", "Dallas Reed", "", &[]).unwrap();
    assert_eq!(journal.identity("austin"), friend);
    // Two people, or two places, still can't have one name.
    assert!(matches!(
        rename(Some("austin"), "Austin", "Dallas Reed", "", &[]),
        Err(FacetEntityWriteError::EntityExists { .. })
    ));
    assert!(matches!(
        rename(Some("austin"), "Austin", "Dallas Reed", "Place", &[]),
        Err(FacetEntityWriteError::EntityExists { .. })
    ));
}

#[test]
fn a_friend_and_a_city_can_go_by_the_same_other_name() {
    let journal = Journal::new();
    let friend = journal.add("work", "Person", "Mario Silva");
    let city = journal.add("work", "Place", "Rio");
    let company = journal.add("work", "Company", "Rio Tinto");
    let call =
        |id: &str, aka: &str| add_entity_aka(&journal.0, "work", id, aka, json!({}), |_| Ok(()));
    call(&friend, "Rio").unwrap();
    call(&city, "Mario Silva").unwrap();
    // A company is neither's namesake, so a name is one or the other's.
    assert!(matches!(
        call(&company, "Rio"),
        Err(FacetEntityWriteError::AkaConflict { .. })
    ));
}

#[test]
fn notes_go_to_the_one_they_are_about() {
    let journal = Journal::new();
    // Notes left in the name's folder before anyone was linked there could be
    // about a friend, so the city doesn't take them over.
    let loose = "facets/work/entities/austin/observations.jsonl";
    let kept = "{\"id\":1,\"content\":\"plays chess\",\"observed_at\":1700000000}\n";
    let path = journal.0.join(loose);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, kept).unwrap();
    assert_eq!(journal.add("work", "Place", "Austin"), "austin__place");
    assert_eq!(fs::read_to_string(&path).unwrap(), kept);

    let note = |entity: &str, content: &str| {
        crate::record_observation_ops_strict(
            &journal.0,
            "work",
            entity,
            &[json!({"op": "add", "content": content})],
            None,
        )
    };
    let notes = |id: &str| {
        fs::read_to_string(
            journal
                .0
                .join(format!("facets/work/entities/{id}/observations.jsonl")),
        )
        .unwrap()
    };
    note("austin__place", "has a river").unwrap();
    note("Austin", "is warm").unwrap();
    assert!(notes("austin__place").contains("has a river"));
    assert!(notes("austin__place").contains("is warm"));

    assert_eq!(journal.add("work", "Person", "Austin"), "austin");
    note("austin", "likes tea").unwrap();
    assert!(notes("austin").contains("plays chess") && notes("austin").contains("likes tea"));
    // The name alone now says neither.
    let before = (notes("austin"), notes("austin__place"));
    let unclear = note("Austin", "is loud").unwrap_err().to_string();
    assert!(
        unclear.contains("austin__place") && unclear.contains("use an entity id"),
        "{unclear}"
    );
    assert_eq!((notes("austin"), notes("austin__place")), before);
}

#[test]
fn a_day_is_never_one_of_someone_who_only_shares_its_rows_id() {
    let last_day = |id: &str, saved: &str, heard: &str| {
        let journal = Journal::new();
        let identity = json!({"id": id, "name": saved, "type": "Person"});
        journal.write(&format!("entities/{id}/entity.json"), &identity);
        journal.heard(DAY, "090000_300", &[("Person", heard, "on a call")]);
        let links = [DetectedLinkRef {
            relationship_dir: id,
            entity_dir: id,
            entity_id: id,
            entity_type: Some("Person"),
            identity: &identity,
            established_day: None,
        }];
        load_detected_link_days(&journal.0, "work", &links, "20260110")
            .unwrap()
            .remove(id)
    };
    assert_eq!(last_day("shan_ben", "山本", "山本").as_deref(), Some(DAY));
    assert_eq!(last_day("shan_ben", "山本", "杉本"), None);
    assert_eq!(last_day("shan_ben", "田中", "杉本"), None);
    assert_eq!(last_day("hung", "Hùng", "Hưng"), None);
    // Someone saved after another who has the plain id.
    for (id, saved, other) in [("shan_ben_2", "杉本", "山本"), ("hung_2", "Hưng", "Hùng")] {
        assert_eq!(last_day(id, saved, saved).as_deref(), Some(DAY), "{id}");
        assert_eq!(last_day(id, saved, other), None, "{id}");
    }
    assert_eq!(
        last_day("jane_smith", "Jane Doe", "Jane Smith").as_deref(),
        Some(DAY)
    );
}

#[test]
fn a_day_is_one_of_whoever_has_its_name_in_another_spelling() {
    for (heard, own, other) in [
        ("山 本", "山本", "杉本"),
        // Renamed since, and kept the id.
        ("Jane Smith.", "Jane Smith", "Jane Doe"),
        // Another spelling gives way to the very name.
        ("山本", "山本", "山 本"),
        ("山 本", "山 本", "山本"),
    ] {
        let plain = solstone_core_entity_matching::entity_slug(heard);
        let numbered = format!("{plain}_2");
        for (own_id, other_id) in [(&plain, &numbered), (&numbered, &plain)] {
            let journal = Journal::new();
            let people = [(own_id, own), (other_id, other)]
                .map(|(id, name)| (id, json!({"id": id, "name": name, "type": "Person"})));
            for (id, identity) in &people {
                journal.write(&format!("entities/{id}/entity.json"), identity);
            }
            journal.heard(DAY, "090000_300", &[("Person", heard, "on a call")]);
            let links = people.each_ref().map(|(id, identity)| DetectedLinkRef {
                relationship_dir: id,
                entity_dir: id,
                entity_id: id,
                entity_type: Some("Person"),
                identity,
                established_day: None,
            });
            let days = load_detected_link_days(&journal.0, "work", &links, "20260110").unwrap();
            let days: BTreeMap<_, _> = days.into_iter().collect();
            let expected = BTreeMap::from([(own_id.clone(), DAY.to_owned())]);
            assert_eq!(days, expected, "{heard} at {own_id}");
        }
    }
}

#[test]
fn what_a_stopped_merge_left_behind_is_listed_nowhere() {
    let journal = Journal::new();
    let ada = json!({"id": "ada_wong", "name": "Ada Wong", "type": "Person"});
    journal.write("entities/ada_wong/entity.json", &ada);
    let leftover = "facets/.facet-merge-x1.source/entities";
    let link = json!({"entity_id": "ada_wong"});
    journal.write(&format!("{leftover}/ada_wong/entity.json"), &link);
    let found = json!({"type": "Person", "name": "Ben Okri", "description": ""});
    let day = journal.0.join(leftover).join(format!("{DAY}.jsonl"));
    fs::write(day, format!("{found}\n")).unwrap();

    let root = &journal.0;
    let typed = iter_detected_entity_names_and_types_since_strict(root, DAY, None).unwrap();
    let named = iter_detected_entity_names_since_strict(root, DAY, None).unwrap();
    let attached = load_all_attached_entities(root, false, None).unwrap();
    let links = load_all_facet_relationships_across_facets(root).unwrap();
    let listed = [typed.len(), named.len(), attached.len(), links.len()];
    assert_eq!(listed, [0; 4]);
}

/// The record of an entity merged into `successor`, with its name when the
/// merge kept it.
fn merged_away(id: &str, successor: &str, kept_name: Option<&str>) -> Value {
    let mut entry = json!({"state": "merged", "dir": id, "successor": successor});
    if let Some(name) = kept_name {
        entry["name"] = json!(name);
    }
    entry
}

/// The owner can't add this, and nothing is made.
fn assert_not_made(journal: &Journal, kind: &str, name: &str) {
    let before = journal.ids();
    let made = attach_or_reactivate_entity_for_owner(&journal.0, "work", kind, name, "");
    assert!(made.is_err(), "{kind} {name}: {made:?}");
    assert_eq!(journal.ids(), before, "{kind} {name}");
}

#[test]
fn a_company_merged_away_without_its_name_isnt_made_again_as_a_place() {
    let journal = Journal::new();
    let id = "blue_bottle_coffee";
    let survivor = json!({"id": id, "name": "Blue Bottle Coffee", "type": "Company"});
    journal.write(&format!("entities/{id}/entity.json"), &survivor);
    let company = merged_away("blue_bottle", id, None);
    journal.write(
        "entities/retired.json",
        &json!({"ids": {"blue_bottle": company}}),
    );
    assert_not_made(&journal, "Place", "Blue Bottle");
}

#[test]
fn a_person_merged_away_beside_a_place_isnt_made_again_once_the_place_is_gone() {
    let journal = Journal::new();
    let id = "austin_rivera";
    let survivor = json!({"id": id, "name": "Austin Rivera", "type": "Person"});
    journal.write(&format!("entities/{id}/entity.json"), &survivor);
    journal.write(
        "entities/retired.json",
        &json!({"ids": {
            "austin__person": merged_away("austin__person", id, None),
            "austin": {"state": "deleted", "dir": "austin"},
        }}),
    );
    assert_not_made(&journal, "Person", "Austin");
}

#[test]
fn a_merge_that_kept_a_name_frees_the_id_for_another_name() {
    let journal = Journal::new();
    let id = "blue_bottle_coffee";
    let survivor = json!({"id": id, "name": "Blue Bottle Coffee", "type": "Company"});
    journal.write(&format!("entities/{id}/entity.json"), &survivor);
    let company = merged_away("blue_bottle", id, Some("Blue-Bottle Inc"));
    journal.write(
        "entities/retired.json",
        &json!({"ids": {"blue_bottle": company}}),
    );
    assert_eq!(
        journal.add("work", "Place", "Blue Bottle"),
        "blue_bottle__place"
    );
}
