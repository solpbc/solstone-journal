// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an agent reads about a place that came up, beside a person of its name.

use super::*;

/// The fields that say when someone or something was in the owner's days.
const SEEN: [&str; 6] = [
    "activity_days",
    "activities",
    "first_day",
    "last_day",
    "last_seen",
    "corresponded_days",
];
/// The fields that say when a place came up.
const MENTIONED: [&str; 4] = [
    "mentioned_days",
    "mentioned_activities",
    "first_mentioned",
    "last_mentioned",
];

fn journal_with(saved: &[(&str, &str)], activities: &[(&str, Value)]) -> tempfile::TempDir {
    let journal = tempfile::tempdir_in(crate::test_scratch()).unwrap();
    let root = journal.path();
    setup_facets(root);
    for (kind, name) in saved {
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            root,
            "alpha",
            kind,
            name,
            &format!("a {kind}"),
        )
        .unwrap();
    }
    fs::create_dir_all(root.join("facets/alpha/activities")).unwrap();
    for (day, record) in activities {
        fs::write(
            root.join(format!("facets/alpha/activities/{day}.jsonl")),
            format!("{record}\n"),
        )
        .unwrap();
    }
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    PermissionStore::open(root)
        .set_permission(
            CONNECTION,
            ReadPermission {
                categories: ["entities", "facets", "transcripts"]
                    .map(str::to_owned)
                    .to_vec(),
                scope: ReadScope::Facets {
                    ids: vec![FACET_A.to_owned()],
                },
            },
        )
        .unwrap();
    journal
}

#[test]
fn a_search_names_who_was_typed_without_the_marks() {
    let journal = journal_with(
        &[
            ("Person", "Nguyễn Văn Đức"),
            ("Person", "田中"),
            ("Person", "Daniel"),
        ],
        &[],
    );
    for (typed, name) in [
        ("Nguyen Van Duc", Some("Nguyễn Văn Đức")),
        ("nguyễn văn đức", Some("Nguyễn Văn Đức")),
        ("田中さん", Some("田中")),
        ("Daniel", Some("Daniel")),
        // A card is for the whole name.
        ("Nguyen Van", None),
        ("Dan", None),
    ] {
        let found = probe(&journal, "search", json!({"query": typed})).unwrap();
        let named = found["entity_matches"]
            .as_array()
            .and_then(|cards| cards.first())
            .and_then(|card| card["name"].as_str());
        assert_eq!(named, name, "{typed}: {found}");
    }
}

fn activity(id: &str, names: &[&str], participation: Value) -> Value {
    json!({
        "id": id,
        "title": "Lunch",
        "created_at": 100,
        "active_entities": names,
        "participation": participation,
    })
}

/// The agent's row for the entity of this name and type.
fn listed(journal: &tempfile::TempDir, kind: &str) -> Value {
    let list = probe(journal, "list_entities", json!({"include_summary": true})).unwrap();
    list["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["description"] == format!("a {kind}"))
        .unwrap_or_else(|| panic!("no {kind} in {list}"))
        .clone()
}

fn has(row: &Value, fields: &[&str]) -> Vec<String> {
    fields
        .iter()
        .filter(|field| row.get(**field).is_some())
        .map(|field| (*field).to_owned())
        .collect()
}

#[test]
fn a_places_days_are_the_days_it_came_up_and_never_days_there() {
    let journal = journal_with(
        &[
            ("Place", "Snooze"),
            ("Company", "Acme"),
            ("Person", "Priya"),
        ],
        &[
            (
                "20250610",
                activity(
                    "a",
                    &["Snooze", "Acme"],
                    json!([
                        {"entity_id": "priya", "name": "Priya", "role": "attendee"}
                    ]),
                ),
            ),
            ("20250614", activity("b", &["Snooze", "Acme"], json!([]))),
        ],
    );
    let snooze = listed(&journal, "Place");
    assert_eq!(snooze["mentioned_days"], 2);
    assert_eq!(snooze["mentioned_activities"], 2);
    assert_eq!(snooze["first_mentioned"], "20250610");
    assert_eq!(snooze["last_mentioned"], "20250614");
    assert_eq!(has(&snooze, &SEEN), Vec::<String>::new());
    for (kind, days) in [("Company", 2), ("Person", 1)] {
        let row = listed(&journal, kind);
        assert_eq!(row["activity_days"], days);
        assert_eq!(has(&row, &MENTIONED), Vec::<String>::new(), "{kind}");
        assert!(row.get("last_seen").is_some(), "{kind}");
    }

    // One entity's own page has the day its link last came up.
    for id in ["snooze__place", "acme"] {
        let path = journal
            .path()
            .join(format!("facets/alpha/entities/{id}/entity.json"));
        let mut link: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        link["last_seen"] = json!("20250614");
        fs::write(&path, link.to_string()).unwrap();
    }
    let read = |kind: &str| {
        let reference = listed(&journal, kind)["reference"].clone();
        probe(&journal, "get_entity", json!({"reference": reference})).unwrap()
    };
    let snooze = read("Place");
    assert_eq!(snooze["last_mentioned"], "20250614");
    assert_eq!(has(&snooze, &SEEN), Vec::<String>::new());
    let acme = read("Company");
    assert_eq!(acme["last_seen"], "20250614");
    assert_eq!(has(&acme, &MENTIONED), Vec::<String>::new());
}

#[test]
fn a_friend_who_took_part_never_counts_for_the_city_of_that_name() {
    let friend = |id: Option<&str>| match id {
        Some(id) => json!([{"entity_id": id, "name": "Austin", "role": "attendee"}]),
        None => json!([{"name": "Austin", "role": "attendee"}]),
    };
    // Before anything is saved the friend has no id, or the slug of the name.
    for id in [None, Some("austin")] {
        let activities = [
            ("20250610", activity("a", &["Austin"], friend(id))),
            ("20250614", activity("b", &["Austin"], json!([]))),
        ];
        let only_city = journal_with(&[("Place", "Austin")], &activities);
        let city = listed(&only_city, "Place");
        assert_eq!(city["mentioned_days"], 1, "{id:?}");
        assert_eq!(city["first_mentioned"], "20250614", "{id:?}");

        // The friend, saved later, has the day they took part.
        let both = journal_with(&[("Place", "Austin"), ("Person", "Austin")], &activities);
        let friend = listed(&both, "Person");
        assert_eq!(friend["activity_days"], 1, "{id:?}");
        assert_eq!(friend["last_day"], "20250610", "{id:?}");
        // A bare name the two share is neither one's.
        assert_eq!(listed(&both, "Place")["mentioned_days"], 0, "{id:?}");
    }

    // A city that holds the plain id: the owner changed the entity to a place.
    let journal = journal_with(
        &[("Person", "Austin")],
        &[("20250610", activity("a", &[], friend(Some("austin"))))],
    );
    let path = journal.path().join("entities/austin/entity.json");
    let mut entity: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    entity["type"] = json!("Place");
    fs::write(&path, entity.to_string()).unwrap();
    // Listed by the type it had when it was indexed, with a place's fields.
    assert_eq!(listed(&journal, "Person")["mentioned_days"], 0);

    // The friend saved after that has the day they took part, though it was
    // written down with what is now the city's id.
    let friend = solstone_core_facets::attach_or_reactivate_entity_for_owner(
        journal.path(),
        "alpha",
        "Person",
        "Austin",
        "a friend",
    )
    .unwrap();
    assert_eq!(friend.relationship["entity_id"], "austin__person");
    solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
    assert_eq!(listed(&journal, "Person")["mentioned_days"], 0);
    let friend_has_the_day = |when: &str| {
        let friend = listed(&journal, "friend");
        assert_eq!(friend["activity_days"], 1, "{when}");
        assert_eq!(friend["last_day"], "20250610", "{when}");
    };
    friend_has_the_day("both saved");
    // The city needn't be in what's read.
    for (file, key) in [
        ("facets/alpha/entities/austin/entity.json", "detached"),
        ("entities/austin/entity.json", "blocked"),
    ] {
        let path = journal.path().join(file);
        let mut city: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        city[key] = json!(true);
        fs::write(&path, city.to_string()).unwrap();
        solstone_core_indexer_store::scan::scan_journal(journal.path(), true).unwrap();
        friend_has_the_day(key);
    }
}

#[test]
fn a_saved_city_leaves_a_friend_of_its_name_in_the_people_lists() {
    let people = |saved: &[(&str, &str)], retyped: bool, friend: Option<&str>| {
        let friend_name = friend;
        let mut friend = json!([{"name": "Austin", "role": "attendee"}]);
        if retyped {
            friend[0]["entity_id"] = json!("austin");
        }
        let journal = journal_with(saved, &[("20250610", activity("a", &["Austin"], friend))]);
        if retyped {
            // The owner has since made that entity a place.
            let path = journal.path().join("entities/austin/entity.json");
            let mut entity: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            entity["type"] = json!("Place");
            fs::write(&path, entity.to_string()).unwrap();
        }
        if let Some(name) = friend_name {
            let friend = solstone_core_facets::attach_or_reactivate_entity_for_owner(
                journal.path(),
                "alpha",
                "Person",
                name,
                "a friend",
            )
            .unwrap();
            let id = friend.relationship["entity_id"].as_str().unwrap();
            let path = journal.path().join(format!("entities/{id}/entity.json"));
            let mut entity: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            entity["aka"] = json!(["Austin"]);
            fs::write(&path, entity.to_string()).unwrap();
        }
        PermissionStore::open(journal.path())
            .set_permission(CONNECTION, ReadPermission::default_whole_journal())
            .unwrap();
        let week = probe(
            &journal,
            "get_week",
            json!({"week": "20250608", "include": ["entities"]}),
        )
        .unwrap();
        week["people"]
            .as_array()
            .unwrap()
            .iter()
            .map(|person| person["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(people(&[], false, None), ["Austin"]);
    assert_eq!(people(&[("Place", "Austin")], false, None), ["Austin"]);
    // A place saved as a person by mistake and corrected was no one, unless a
    // person of that name is saved too.
    let mistaken = [("Person", "Austin")];
    assert_eq!(people(&mistaken, true, None), Vec::<String>::new());
    for friend in ["Austin", "Austin Rivera"] {
        assert_eq!(people(&mistaken, true, Some(friend)), ["Austin"]);
    }
}

#[test]
fn asking_for_a_person_never_finds_a_city_by_its_other_name() {
    let mut activities: Vec<(&str, Value)> = vec![
        // A friend who has the city's name, with no id.
        (
            "20250610",
            activity("a", &[], json!([{"name": "Austin", "role": "attendee"}])),
        ),
        // One with the city's id where a name belongs, as an old merge left it.
        (
            "20250611",
            activity("b", &[], json!([{"name": "", "role": "attendee"}])),
        ),
        // The saved friend, by a short name.
        (
            "20250612",
            activity("c", &[], json!([{"name": "Aus", "role": "attendee"}])),
        ),
    ];
    let saved = [("Place", "Austin"), ("Person", "Austin")];
    let id_of = |journal: &tempfile::TempDir, kind: &str| {
        fs::read_dir(journal.path().join("entities"))
            .unwrap()
            .filter_map(|entry| fs::read(entry.unwrap().path().join("entity.json")).ok())
            .map(|bytes| serde_json::from_slice::<Value>(&bytes).unwrap())
            .find(|entity| entity["type"] == kind)
            .map(|entity| entity["id"].as_str().unwrap().to_owned())
            .unwrap()
    };
    let ids = journal_with(&saved, &[]);
    activities[1].1["participation"][0]["name"] = json!(id_of(&ids, "Place"));
    activities[2].1["participation"][0]["entity_id"] = json!(id_of(&ids, "Person"));

    let journal = journal_with(&saved, &activities);
    let path = journal
        .path()
        .join("entities")
        .join(id_of(&journal, "Place"))
        .join("entity.json");
    let mut city: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    city["aka"] = json!(["ATX"]);
    fs::write(&path, city.to_string()).unwrap();
    PermissionStore::open(journal.path())
        .set_permission(CONNECTION, ReadPermission::default_whole_journal())
        .unwrap();

    let days = |tool: &str, rows: &str, day: &str, args: Value| {
        let answer = probe(&journal, tool, args).unwrap();
        let mut days: Vec<String> = answer[rows]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row[day].as_str().unwrap().to_owned())
            .collect();
        days.sort();
        days
    };
    let listed = |field: &str, words: &str| {
        let mut args = json!({"from": "20250601", "to": "20250630"});
        args[field] = json!(words);
        days("list_activities", "activities", "day", args)
    };
    let found = |words: &str| days("search", "results", "date", json!({"person": words}));

    assert_eq!(listed("entity", "ATX"), ["20250610", "20250611"]);
    // A person the city shares its name with is still found, and by the words
    // of a name alone.
    let everyone = ["20250610", "20250611", "20250612"];
    assert_eq!(listed("person", "Austin"), everyone);
    assert_eq!(found("Austin"), everyone);
    let none = Vec::<String>::new();
    assert_eq!(
        (listed("person", "ATX"), found("ATX")),
        (none.clone(), none)
    );
}
