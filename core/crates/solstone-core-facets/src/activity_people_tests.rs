// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use tempfile::TempDir;

use super::{ActivityPeople, NamedPerson, each_person};

fn write(root: &Path, parts: &[&str], text: &str) {
    let path = parts
        .iter()
        .fold(root.to_path_buf(), |at, part| at.join(part));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn entity(root: &Path, id: &str, more: Value) {
    let mut value = json!({"id": id, "type": "Person"});
    let fields = more.as_object().unwrap().clone();
    value.as_object_mut().unwrap().extend(fields);
    write(root, &["entities", id, "entity.json"], &value.to_string());
}

fn hide_name(root: &Path, facet: &str, name: &str) {
    let names = json!({"names": [{"name": name, "hidden_at": "2026-01-02T03:04:05Z"}]});
    write(
        root,
        &["facets", facet, "hidden-names.json"],
        &names.to_string(),
    );
}

/// A visible Ada, a hidden Bob with another name, in no facet, and two facets.
fn journal() -> TempDir {
    let root = TempDir::new().unwrap();
    entity(
        root.path(),
        "ada",
        json!({"name": "Ada Lark", "aka": ["Addie"]}),
    );
    entity(
        root.path(),
        "bob_finch",
        json!({"name": "Bob Finch", "aka": ["Finchy"], "blocked": true}),
    );
    for facet in ["home", "work"] {
        write(root.path(), &["facets", facet, "facet.json"], "{}");
    }
    root
}

/// The name the owner sees, then the one an agent does, on an activity at work.
fn seen(root: &TempDir, written: &str, id: Option<&str>) -> [Option<String>; 2] {
    let people = ActivityPeople::load(root.path());
    [
        people.for_owner(written, id),
        people.for_agents(Some("work"), written, id),
    ]
    .map(|person| person.map(|person| person.name))
}

fn both(name: &str) -> [Option<String>; 2] {
    [Some(name.to_owned()), Some(name.to_owned())]
}

fn owner_only(name: &str) -> [Option<String>; 2] {
    [Some(name.to_owned()), None]
}

const NOBODY: [Option<String>; 2] = [None, None];

#[test]
fn someone_linked_has_the_name_they_have_now() {
    let root = journal();
    let merged =
        json!({"ids": {"adeline": {"state": "merged", "successor": "ada", "dir": "adeline"}}});
    write(
        root.path(),
        &["entities", "retired.json"],
        &merged.to_string(),
    );
    for (written, id) in [
        ("Ada L.", "ada"),
        ("Speaker 2", "ada"),
        ("Adeline", "adeline"),
        ("", "ada"),
    ] {
        assert_eq!(
            seen(&root, written, Some(id)),
            both("Ada Lark"),
            "{written}"
        );
    }
    let people = ActivityPeople::load(root.path());
    let merged = people.for_agents(Some("work"), "Adeline", Some("adeline"));
    assert_eq!(merged.unwrap().entity_id.as_deref(), Some("ada"));
}

#[test]
fn a_name_nobody_is_linked_to_stays_as_written() {
    let root = journal();
    assert_eq!(seen(&root, "Cleo", None), both("Cleo"));
    assert_eq!(seen(&root, "Cleo", Some("cleo")), both("Cleo"));
    assert_eq!(seen(&root, "", Some("cleo")), both("cleo"));
    assert_eq!(seen(&root, "Speaker 2", None), both("Speaker 2"));
    assert_eq!(seen(&root, " ", None), NOBODY);
}

#[test]
fn someone_hidden_is_left_out_by_id_and_whoever_was_merged_into_them() {
    let root = journal();
    let merged = json!({"ids": {
        "bobby": {"state": "merged", "successor": "rob", "dir": "bobby"},
        "rob": {"state": "merged", "successor": "bob_finch", "dir": "rob"},
    }});
    write(
        root.path(),
        &["entities", "retired.json"],
        &merged.to_string(),
    );
    for id in ["bob_finch", "bobby", "rob"] {
        assert_eq!(seen(&root, "Someone", Some(id)), NOBODY, "{id}");
    }
    // A bare id is a name too, whoever it leads to.
    assert_eq!(seen(&root, "bobby", None), owner_only("bobby"));
}

#[test]
fn agents_get_no_name_of_someone_hidden_though_they_are_in_no_facet() {
    let root = journal();
    for name in ["Bob Finch", "bob  finch", "Finchy", "bob_finch"] {
        assert_eq!(seen(&root, name, None), owner_only(name));
    }
    // A name noted before the person was saved has an id that is only its slug.
    assert_eq!(seen(&root, "Bob F.", Some("finchy")), owner_only("Bob F."));
}

#[test]
fn a_name_someone_visible_has_too_is_shown() {
    let root = journal();
    entity(
        root.path(),
        "sam_1",
        json!({"name": "Sam Rivera", "blocked": true}),
    );
    entity(root.path(), "sam_2", json!({"name": "Sam Rivera"}));
    assert_eq!(seen(&root, "Sam Rivera", None), both("Sam Rivera"));
    assert_eq!(seen(&root, "Sam Rivera", Some("sam_2")), both("Sam Rivera"));
    assert_eq!(seen(&root, "Sam Rivera", Some("sam_1")), NOBODY);
}

#[test]
fn a_name_hidden_without_a_person_stays_hidden_in_its_own_facet() {
    let root = journal();
    hide_name(root.path(), "work", "Cleo");
    let people = ActivityPeople::load(root.path());
    let name = |facet| {
        people
            .for_agents(facet, "Cleo", None)
            .map(|person| person.name)
    };
    assert_eq!(name(Some("work")), None);
    assert_eq!(name(Some("home")).as_deref(), Some("Cleo"));
    // Nothing says which facet it's from.
    assert_eq!(name(None), None);
}

#[test]
fn a_damaged_facet_keeps_its_unlinked_names_from_agents_only() {
    let root = journal();
    write(root.path(), &["facets", "work", "hidden-names.json"], "{");
    assert_eq!(seen(&root, "Ada L.", Some("ada")), both("Ada Lark"));
    assert_eq!(seen(&root, "Cleo", None), owner_only("Cleo"));
    assert_eq!(seen(&root, "Speaker 2", None), both("Speaker 2"));
    let people = ActivityPeople::load(root.path());
    assert!(people.for_agents(Some("home"), "Cleo", None).is_some());
}

#[test]
fn a_damaged_record_keeps_that_person_from_agents_only() {
    let root = journal();
    write(root.path(), &["entities", "bob_finch", "entity.json"], "{");
    assert_eq!(
        seen(&root, "Robert", Some("bob_finch")),
        owner_only("Robert")
    );
    assert_eq!(seen(&root, "Bob Finch", None), owner_only("Bob Finch"));
    assert_eq!(seen(&root, "Ada L.", Some("ada")), both("Ada Lark"));
    assert_eq!(seen(&root, "Cleo", None), both("Cleo"));
}

#[test]
fn an_id_no_one_has_is_kept_from_agents_while_merges_cannot_be_read() {
    let root = journal();
    write(root.path(), &["entities", "retired.json"], "{");
    assert_eq!(seen(&root, "Robert", Some("bobby")), owner_only("Robert"));
    assert_eq!(seen(&root, "Ada L.", Some("ada")), both("Ada Lark"));
}

#[test]
fn agents_get_no_names_when_the_entities_cannot_be_read() {
    let root = journal();
    fs::remove_dir_all(root.path().join("entities")).unwrap();
    write(root.path(), &["entities"], "not a folder");
    assert_eq!(seen(&root, "Ada L.", Some("ada")), owner_only("Ada L."));
    assert_eq!(seen(&root, "Cleo", None), owner_only("Cleo"));
    assert_eq!(seen(&root, "Speaker 2", None), both("Speaker 2"));
    // A placeholder says nobody's name, but the id beside it might.
    let people = ActivityPeople::load(root.path());
    let voice = people.for_agents(Some("work"), "Speaker 2", Some("ada"));
    let (name, entity_id) = ("Speaker 2".to_owned(), None);
    assert_eq!(voice, Some(NamedPerson { entity_id, name }));
    assert!(people.hides(Some("work"), "Cleo", None));
}

#[test]
fn the_owner_a_company_a_place_and_someone_deleted_are_left_out_by_id() {
    let root = journal();
    entity(
        root.path(),
        "me",
        json!({"name": "Morgan Vale", "is_principal": true}),
    );
    entity(
        root.path(),
        "acme",
        json!({"name": "Acme", "type": "Company"}),
    );
    entity(
        root.path(),
        "austin",
        json!({"name": "Austin", "type": "Place"}),
    );
    let deleted = json!({"ids": {"dee": {"state": "deleted", "dir": "dee", "name": "Dee"}}});
    write(
        root.path(),
        &["entities", "retired.json"],
        &deleted.to_string(),
    );
    for id in ["me", "acme", "austin", "dee"] {
        assert_eq!(seen(&root, "Someone", Some(id)), NOBODY, "{id}");
    }
    // The owner made this id a place, and the friend of that name is saved.
    entity(root.path(), "austin_2", json!({"name": "Austin"}));
    assert_eq!(seen(&root, "Austin", Some("austin")), both("Austin"));
    let people = ActivityPeople::load(root.path());
    let friend = people.for_agents(Some("work"), "Austin", Some("austin"));
    assert_eq!(friend.unwrap().entity_id, None);
}

#[test]
fn only_what_the_owner_hid_is_hidden_from_a_list_of_names() {
    let root = journal();
    entity(
        root.path(),
        "me",
        json!({"name": "Morgan Vale", "is_principal": true}),
    );
    entity(
        root.path(),
        "juniper",
        json!({"name": "Project Juniper", "type": "Project"}),
    );
    entity(
        root.path(),
        "jay",
        json!({"name": "Project Juniper", "blocked": true}),
    );
    entity(
        root.path(),
        "lodge",
        json!({"name": "The Lodge", "type": "Place", "blocked": true}),
    );
    let people = ActivityPeople::load(root.path());
    let hides = |name| people.hides(Some("work"), name, None);
    for name in ["Bob Finch", "Finchy", "bob_finch", "The Lodge"] {
        assert!(hides(name), "{name}");
    }
    for name in [
        "Morgan Vale",
        "Project Juniper",
        "Ada Lark",
        "Cleo",
        "you",
        "",
    ] {
        assert!(!hides(name), "{name}");
    }
    // A person isn't the visible place that has their name.
    entity(
        root.path(),
        "austin",
        json!({"name": "Austin", "blocked": true}),
    );
    entity(
        root.path(),
        "austin_tx",
        json!({"name": "Austin", "type": "Place"}),
    );
    let people = ActivityPeople::load(root.path());
    assert!(!people.hides(Some("work"), "Austin", None));
    assert!(people.hides_person(Some("work"), "Austin", None));
    assert!(people.hides(Some("work"), "Robert", Some("bob_finch")));
    assert!(!people.hides(Some("work"), "Bob Finch", Some("ada")));
    // A place the owner hid doesn't hide a person of that name.
    assert!(people.for_agents(Some("work"), "The Lodge", None).is_some());
}

#[test]
fn each_person_is_listed_once_by_either_name() {
    let named = |written: &str, id: Option<&str>, name: &str| {
        let entity_id = id.map(str::to_owned);
        let name = name.to_owned();
        (written.to_owned(), NamedPerson { entity_id, name })
    };
    let people = each_person([
        named("Ada L.", None, "Ada L."),
        named("Cleo", None, "Cleo"),
        named("ADA LARK", None, "ADA LARK"),
        named("Ada L.", Some("ada"), "Ada Lark"),
        named("cleo", None, "cleo"),
        // Two people who share a name.
        named("Sam", Some("sam"), "Sam Rivera"),
        named("Sam Rivera", Some("other_sam"), "Sam Rivera"),
    ]);
    let listed: Vec<_> = people
        .iter()
        .map(|each| (each.person.name.as_str(), each.entries.as_slice()))
        .collect();
    let expected: [(&str, &[usize]); 4] = [
        ("Ada Lark", &[0, 2, 3]),
        ("Cleo", &[1, 4]),
        ("Sam Rivera", &[5]),
        ("Sam Rivera", &[6]),
    ];
    assert_eq!(listed, expected);
    assert_eq!(people[0].person.entity_id.as_deref(), Some("ada"));
    assert_eq!(people[0].written, ["Ada L.", "ADA LARK"]);
}
