// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The people on an activity, as an agent's whole answer names them.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value, json};
use tempfile::TempDir;

use crate::dispatch::run_mcp_probe;
use crate::people_view::OwnerIdentity;
use crate::permissions::{PermissionStore, ReadPermission, ReadScope};

use super::{EntityFilter, participant_matches_filter, resolve_activity_participants};

const CONNECTION: &str = "bearer:activity-people";
const DAY: &str = "20250309";
/// Every way the journal writes of someone or something the owner hid.
const HIDDEN: [&str; 7] = [
    "Bob Finch",
    "Finchy",
    "bob_finch",
    "Robbie",
    "\"rob\"",
    "Quill",
    "Project Ibis",
];

const OLD_LISTS: [&str; 3] = ["commitments", "closures", "decisions"];

fn write(root: &Path, relative: &str, body: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn entity(root: &Path, id: &str, value: Value, facets: &[&str]) {
    let mut entity = json!({"id": id, "type": "Person"});
    let fields = value.as_object().unwrap().clone();
    entity.as_object_mut().unwrap().extend(fields);
    write(
        root,
        &format!("entities/{id}/entity.json"),
        &entity.to_string(),
    );
    for facet in facets {
        write(
            root,
            &format!("facets/{facet}/entities/{id}/entity.json"),
            &json!({"entity_id": id}).to_string(),
        );
    }
}

fn save(root: &Path, facet: &str, records: &[&Value]) {
    let lines: String = records.iter().map(|record| format!("{record}\n")).collect();
    let path = format!("facets/{facet}/activities/{DAY}.jsonl");
    write(root, &path, &lines);
}

fn grant(root: &Path, categories: &[&str]) {
    let categories = categories.iter().map(|kind| (*kind).to_owned()).collect();
    let permission = ReadPermission {
        categories,
        scope: ReadScope::WholeJournal,
    };
    PermissionStore::open(root)
        .set_permission(CONNECTION, permission)
        .unwrap();
}

/// Two facets, a visible Ada and Sam, and a hidden Bob, Sam and project in no
/// facet. Work hides one more name.
fn journal() -> TempDir {
    let journal = tempfile::Builder::new()
        .prefix("solstone-activity-people-")
        .tempdir_in(crate::test_scratch())
        .unwrap();
    let root = journal.path();
    for (facet, id) in [
        ("work", "123e4567-e89b-42d3-a456-426614174000"),
        ("home", "123e4567-e89b-42d3-a456-426614174001"),
    ] {
        let declaration = json!({"id": id, "title": facet, "description": ""});
        write(
            root,
            &format!("facets/{facet}/facet.json"),
            &declaration.to_string(),
        );
    }
    let owner = json!({"name": "Morgan Vale", "is_principal": true});
    entity(root, "me", owner, &["work"]);
    let ada = json!({"name": "Ada Lark", "aka": ["Addie"]});
    entity(root, "ada", ada, &["work", "home"]);
    entity(root, "sam", json!({"name": "Sam Rivera"}), &["work"]);
    let hidden = |name: &str, aka: &[&str]| json!({"name": name, "aka": aka, "blocked": true});
    entity(root, "bob_finch", hidden("Bob Finch", &["Finchy"]), &[]);
    entity(root, "other_sam", hidden("Sam Rivera", &[]), &[]);
    let project = json!({"name": "Project Ibis", "type": "Project", "blocked": true});
    entity(root, "ibis", project, &[]);
    let merged = json!({"ids": {
        "rob": {"state": "merged", "successor": "bob_finch", "dir": "rob"},
        "adeline": {"state": "merged", "successor": "ada", "dir": "adeline"},
    }});
    write(root, "entities/retired.json", &merged.to_string());
    let quill = json!({"names": [{"name": "Quill", "hidden_at": "2026-01-02T03:04:05Z"}]});
    write(root, "facets/work/hidden-names.json", &quill.to_string());
    grant(root, &["facets", "entities", "transcripts"]);
    journal
}

fn meeting(id: &str, participation: Value) -> Value {
    json!({
        "id": id, "title": "Planning", "stream": "talk", "segments": ["090000_600"],
        "created_at": 100, "participation": participation, "active_entities": [],
    })
}

/// A meeting that names people in every way the owner's records do.
fn everyone() -> Value {
    let mut meeting = meeting(
        "m1",
        json!([
            {"name": "Ada L.", "entity_id": "ada", "role": "attendee"},
            {"name": "Speaker 2", "entity_id": "ada", "role": "heard"},
            {"name": "Speaker 3", "role": "heard"},
            {"name": "Speaker 4", "role": "heard"},
            {"name": "Sam Rivera", "role": "heard"},
            {"name": "Sam R.", "entity_id": "sam", "role": "mentioned"},
            {"name": "Bob Finch", "role": "attendee"},
            {"name": "Finchy", "role": "mentioned"},
            {"name": "bob_finch", "role": "heard"},
            {"name": "Robbie", "entity_id": "rob", "role": "attendee"},
            {"name": "Speaker 5", "entity_id": "bob_finch", "role": "heard"},
            {"name": "Quill", "role": "attendee"},
        ]),
    );
    meeting["active_entities"] = json!(["Project Juniper", "Project Ibis", "Finchy", "Sam Rivera"]);
    let tie = |from: Value, to: Value| {
        json!({
            "from": from[0], "from_entity_id": from[1], "to": to[0], "to_entity_id": to[1],
            "kind": "works-with", "note": "on the same team",
        })
    };
    let ada = json!(["Ada L.", "ada"]);
    meeting["relations"] = json!([
        tie(ada.clone(), json!(["Sam Rivera", null])),
        tie(ada.clone(), json!(["Robbie", "rob"])),
        tie(json!(["Finchy", null]), ada.clone()),
    ]);
    // Records written before October 2026 say who took something on, too.
    let took_on = |owner: Value, other: Value| {
        json!({
            "owner": owner[0], "owner_entity_id": owner[1], "action": "send the notes",
            "counterparty": other[0], "counterparty_entity_id": other[1], "context": "",
        })
    };
    for list in OLD_LISTS {
        meeting[list] = json!([
            took_on(ada.clone(), json!(["Sam Rivera", null])),
            took_on(json!(["Morgan Vale", "me"]), json!([null, null])),
            took_on(ada.clone(), json!(["Finchy", null])),
            took_on(json!(["Robbie", "rob"]), ada.clone()),
            took_on(json!(["Morgan Vale", "me"]), json!(["B.", "bob_finch"])),
        ]);
    }
    meeting
}

fn ask(root: &Path, tool: &str, arguments: Value) -> Value {
    run_mcp_probe(root, CONNECTION, tool, &arguments).unwrap()
}

fn listed(root: &Path) -> Value {
    ask(root, "list_activities", json!({"day": DAY}))
}

/// The whole answer to fetching the day's first activity.
fn fetched(root: &Path) -> (Value, Value) {
    let reference = listed(root)["activities"][0]["reference"].clone();
    let answer = ask(root, "fetch", json!({"reference": reference}));
    let record = serde_json::from_str(answer["text"].as_str().unwrap()).unwrap();
    (answer, record)
}

fn assert_nobody_hidden(answer: &Value) {
    let said = answer.to_string();
    for hidden in HIDDEN {
        assert!(!said.contains(hidden), "{hidden}: {said}");
    }
}

fn record(value: &Value) -> &Map<String, Value> {
    value.as_object().unwrap()
}

#[test]
fn an_agent_sees_the_names_people_have_now_and_nobody_hidden() {
    let journal = journal();
    let root = journal.path();
    save(root, "work", &[&everyone()]);

    let list = listed(root);
    assert_nobody_hidden(&list);
    let activity = &list["activities"][0];
    assert_eq!(activity["participants"], json!(["Ada Lark"]));
    assert_eq!(activity["heard"], json!(["Sam Rivera"]));
    assert_eq!(activity["mentioned"], json!([]));
    assert_eq!(activity["unnamed_voices"], 2);
    assert_eq!(
        activity["entities"],
        json!(["Project Juniper", "Sam Rivera"])
    );

    let (answer, record) = fetched(root);
    assert_nobody_hidden(&answer);
    let people = record["participation"].as_array().unwrap();
    let names: Vec<_> = people.iter().map(|one| one["name"].clone()).collect();
    let shown = [
        "Ada Lark",
        "Ada Lark",
        "Speaker 3",
        "Speaker 4",
        "Sam Rivera",
        "Sam Rivera",
    ];
    assert_eq!(json!(names), json!(shown));
    assert_eq!(
        record["active_entities"],
        json!(["Project Juniper", "Sam Rivera"])
    );
    let ties = record["relations"].as_array().unwrap();
    assert_eq!(ties.len(), 1, "{ties:?}");
    assert_eq!(ties[0]["from"], "Ada Lark");
    for list in OLD_LISTS {
        let kept = record[list].as_array().unwrap();
        let kept: Vec<_> = (kept.iter())
            .map(|one| [&one["owner"], &one["counterparty"]])
            .collect();
        let shown = json!([["Ada Lark", "Sam Rivera"], ["Morgan Vale", null]]);
        assert_eq!(json!(kept), shown, "{list}");
    }

    let week = json!({"week": DAY, "include": ["entities"]});
    let week = ask(root, "get_week", week);
    assert_nobody_hidden(&week);
    let roster: Vec<_> = week["people"].as_array().unwrap().iter().collect();
    let roster: Vec<_> = roster.iter().map(|one| one["name"].clone()).collect();
    assert_eq!(json!(roster), json!(["Ada Lark", "Sam Rivera"]));
}

#[test]
fn an_agent_without_the_entities_sees_the_name_too() {
    let journal = journal();
    let root = journal.path();
    save(root, "work", &[&everyone()]);
    grant(root, &["facets"]);
    let list = listed(root);
    assert_nobody_hidden(&list);
    assert_eq!(list["activities"][0]["participants"], json!(["Ada Lark"]));
    assert_nobody_hidden(&fetched(root).0);
}

#[test]
fn someone_linked_in_one_facet_and_written_in_another_is_listed_once() {
    let journal = journal();
    let root = journal.path();
    let linked = json!([
        {"name": "Ada L.", "entity_id": "ada", "role": "heard"},
    ]);
    // First one name she was written with, then the one she has.
    let written = json!([
        {"name": "Ada L.", "role": "attendee"},
        {"name": "Ada Lark", "role": "mentioned"},
    ]);
    for (work, home) in [(&linked, &written), (&written, &linked)] {
        save(root, "work", &[&meeting("m1", work.clone())]);
        save(root, "home", &[&meeting("m1_home", home.clone())]);
        let list = listed(root);
        assert_eq!(list["activities"].as_array().unwrap().len(), 1);
        let activity = &list["activities"][0];
        assert_eq!(activity["participants"], json!(["Ada Lark"]));
        assert_eq!(activity["heard"], json!([]));
        assert_eq!(activity["mentioned"], json!([]));
    }
}

#[test]
fn a_name_one_facet_hides_is_shown_in_the_others() {
    let journal = journal();
    let root = journal.path();
    let quill = json!([{"name": "Quill", "role": "attendee"}]);
    save(root, "home", &[&meeting("m1", quill.clone())]);
    let people = |root| listed(root)["activities"][0]["participants"].clone();
    assert_eq!(people(root), json!(["Quill"]));
    let week = json!({"week": DAY, "include": ["entities"]});
    let week = ask(root, "get_week", week);
    assert_eq!(week["people"][0]["name"], "Quill");
    save(root, "home", &[]);
    save(root, "work", &[&meeting("m1", quill)]);
    assert_eq!(people(root), json!([]));
}

#[test]
fn a_week_shows_a_name_that_only_another_facet_hides() {
    let journal = journal();
    let root = journal.path();
    let quill = json!([{"name": "Quill", "role": "attendee"}]);
    let named = |root| {
        let week = json!({"week": DAY, "include": ["entities"]});
        let week = ask(root, "get_week", week);
        let days = json!({"day_from": DAY, "day_to": DAY, "include": ["entities"]});
        let days = ask(root, "get_week", days);
        let of_day = |answer: &Value| {
            let days = answer["days"].as_array().unwrap();
            let day = days.iter().find(|day| day["day"] == DAY).unwrap();
            day["summary"]["entities"]["people"].clone()
        };
        let listed = week["activities"][0]["participants"].clone();
        [listed, of_day(&week), of_day(&days)]
    };
    save(root, "home", &[&meeting("m1", quill.clone())]);
    assert_eq!(
        named(root),
        [json!(["Quill"]), json!(["Quill"]), json!(["Quill"])]
    );
    save(root, "home", &[]);
    save(root, "work", &[&meeting("m1", quill)]);
    assert_eq!(named(root), [json!([]), json!([]), json!([])]);
}

#[test]
fn an_agent_finds_someone_by_either_name() {
    let journal = journal();
    let root = journal.path();
    let owner = OwnerIdentity::load(root);
    let meeting = everyone();
    let people =
        resolve_activity_participants(std::iter::once(record(&meeting)), None, None, None, {
            Some(&owner)
        });
    let meets = |filter: &EntityFilter| {
        (people.participants.iter()).any(|one| participant_matches_filter(one, filter))
    };
    let finds = |target: &str| {
        meets(&EntityFilter::Literal {
            target: target.to_owned(),
            entity_ids: Default::default(),
            folded_names: Default::default(),
        })
    };
    assert!(finds("ada lark"));
    assert!(finds("ada l."));
    assert!(!finds("addie"));
    assert!(!finds("bob"));
    // Asked for by another name, a place called what Ada is called now isn't Ada.
    let (hall, name) = ("lark_hall".to_owned(), "ada lark".to_owned());
    assert!(!meets(&EntityFilter::Literal {
        target: "the hall".to_owned(),
        entity_ids: [hall.clone()].into(),
        folded_names: [name.clone()].into(),
    }));
    assert!(!meets(&EntityFilter::Token {
        entity_id: hall,
        folded_name: name,
    }));
}

#[test]
fn the_roster_counts_a_voice_linked_to_someone_and_whoever_was_merged_into_them() {
    let journal = journal();
    let root = journal.path();
    let voice = json!([{"name": "Speaker 2", "entity_id": "ada", "role": "heard"}]);
    let merged = json!([{"name": "Adeline", "entity_id": "adeline", "role": "attendee"}]);
    let mut later = meeting("m2", merged);
    later["segments"] = json!(["110000_600"]);
    save(root, "work", &[&meeting("m1", voice), &later]);
    let week = json!({"week": DAY, "include": ["entities"]});
    let week = ask(root, "get_week", week);
    let roster = week["people"].as_array().unwrap();
    assert_eq!(roster.len(), 1, "{roster:?}");
    assert_eq!(roster[0]["id"], "ada");
    assert_eq!(roster[0]["name"], "Ada Lark");
    assert_eq!(roster[0]["activities"], 2);
}

#[test]
fn a_damaged_record_or_facet_keeps_only_whoever_it_may_hide_from_agents() {
    let journal = journal();
    let root = journal.path();
    let people = json!([
        {"name": "Ada L.", "entity_id": "ada", "role": "attendee"},
        {"name": "Cleo", "role": "attendee"},
        {"name": "Robert", "entity_id": "bob_finch", "role": "attendee"},
    ]);
    save(root, "work", &[&meeting("m1", people)]);
    let shown = |root| {
        let (_, record) = fetched(root);
        let people = record["participation"].as_array().unwrap().clone();
        let people: Vec<_> = people.iter().map(|one| one["name"].clone()).collect();
        (
            listed(root)["activities"][0]["participants"].clone(),
            json!(people),
        )
    };
    let both = |names: Value| (names.clone(), names);

    write(root, "entities/bob_finch/entity.json", "{");
    assert_eq!(shown(root), both(json!(["Ada Lark", "Cleo"])));

    write(root, "facets/work/hidden-names.json", "{");
    assert_eq!(shown(root), both(json!(["Ada Lark"])));
}

#[test]
fn an_agent_gets_no_names_while_the_entities_cannot_be_read() {
    let journal = journal();
    let root = journal.path();
    let mut meeting = everyone();
    meeting["active_entities"] = json!(["Project Juniper"]);
    save(root, "work", &[&meeting]);
    fs::remove_dir_all(root.join("entities")).unwrap();
    write(root, "entities", "not a folder");
    let activity = listed(root)["activities"][0].clone();
    for role in ["participants", "heard", "mentioned", "entities"] {
        assert_eq!(activity[role], json!([]), "{role}");
    }
    let (_, record) = fetched(root);
    let people = record["participation"].as_array().unwrap();
    let names: Vec<_> = people.iter().map(|one| one["name"].clone()).collect();
    let voices = ["Speaker 2", "Speaker 3", "Speaker 4", "Speaker 5"];
    assert_eq!(json!(names), json!(voices));
    assert!(people.iter().all(|one| one.get("entity_id").is_none()));
    assert_eq!(record["active_entities"], json!([]));
    for list in OLD_LISTS.iter().chain(&["relations"]) {
        assert_eq!(record[*list], json!([]), "{list}");
    }
}

#[test]
fn a_name_something_visible_has_too_keeps_its_place() {
    let journal = journal();
    let root = journal.path();
    let visible = json!({"name": "Project Ibis", "type": "Project"});
    entity(root, "ibis_two", visible, &["work"]);
    let mut meeting = meeting("m1", json!([]));
    meeting["active_entities"] = json!(["Project Ibis", "Finchy"]);
    save(root, "work", &[&meeting]);
    let activity = listed(root)["activities"][0].clone();
    assert_eq!(activity["entities"], json!(["Project Ibis"]));
    assert_eq!(fetched(root).1["active_entities"], json!(["Project Ibis"]));
}

/// Whoever took something on is a person or a company, so a visible place of the
/// same name says nothing about them.
#[test]
fn a_hidden_person_named_like_a_visible_place_took_nothing_on() {
    let journal = journal();
    let root = journal.path();
    let place = json!({"name": "Finchy", "type": "Place"});
    entity(root, "finchy", place, &["work"]);
    let company = json!({"name": "Ibis Labs", "type": "Company"});
    entity(root, "ibis_labs", company, &["work"]);
    let hidden = json!({"name": "Heron Bank", "type": "Company", "blocked": true});
    entity(root, "heron", hidden, &[]);
    let mut meeting = meeting("m1", json!([]));
    for list in OLD_LISTS {
        meeting[list] = json!([
            {"owner": "Finchy", "action": "send the notes"},
            {"owner": "Ada Lark", "action": "send the notes", "counterparty": "Finchy"},
            {"owner": "Ada Lark", "action": "send the notes", "counterparty": "Heron Bank"},
            {"owner": "Ada Lark", "action": "send the notes", "counterparty": "Ibis Labs"},
        ]);
    }
    meeting["relations"] = json!([
        {"from": "Ada Lark", "to": "Finchy", "kind": "lives-in", "note": "since spring"},
    ]);
    save(root, "work", &[&meeting]);
    let record = fetched(root).1;
    for list in OLD_LISTS {
        let kept = record[list].as_array().unwrap();
        assert_eq!(kept.len(), 1, "{list}: {kept:?}");
        assert_eq!(kept[0]["counterparty"], "Ibis Labs", "{list}");
    }
    // Someone can be connected to a place.
    assert_eq!(record["relations"][0]["to"], "Finchy");
}

#[test]
fn activity_search_keeps_writing_and_leaves_out_hidden_people_and_their_ties() {
    let journal = journal();
    let root = journal.path();
    let mut record = meeting(
        "planning",
        json!([
            {"name":"Ada Lark","entity_id":"ada","role":"attendee"},
            {"name":"Finchy","role":"mentioned"},
            {"entity_id":"bob_finch","role":"heard"},
            {"name":"Robbie","entity_id":"rob","role":"attendee"}
        ]),
    );
    record["relations"] = json!([
        {"from":"Bob Finch","to":"Ada Lark","note":"windmill"},
        {"from":"Ada Lark","to":"Robbie","to_entity_id":"rob","note":"tulips"},
        {"from":"Ada Lark","to":"Sam Rivera","note":"rowboat"}
    ]);
    save(root, "work", &[&record]);
    let search = |query: &str| ask(root, "search", json!({"query":query}))["results"].clone();
    let bob = |blocked| {
        entity(
            root,
            "bob_finch",
            json!({"name":"Bob Finch","aka":["Finchy"],"blocked":blocked}),
            &[],
        );
    };
    let scan = || solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    let queries = [
        "Finchy",
        "bob_finch",
        "Robbie",
        "windmill",
        "tulips",
        "\"Bob Finch\"",
    ];
    let visible = || {
        for query in queries {
            let hits = search(query);
            assert_eq!(hits.as_array().unwrap().len(), 1, "{query}: {hits}");
        }
    };
    let hidden = || {
        assert_eq!(search("Planning NOT Finchy").as_array().unwrap().len(), 1);
        for query in ["Planning", "Lark", "rowboat"] {
            let hits = search(query);
            assert_eq!(hits.as_array().unwrap().len(), 1, "{query}: {hits}");
            let snippet = hits[0]["snippet"].as_str().unwrap();
            for word in queries {
                assert!(
                    !snippet.replace('\\', "").contains(word),
                    "{word}: {snippet}"
                );
            }
        }
        for query in queries {
            let hits = search(query);
            assert_eq!(hits, json!([]), "{query}: {hits}");
        }
    };
    bob(false);
    scan();
    visible();
    let reference = search("Finchy")[0]["reference"].clone();
    bob(true);
    let fetched = ask(root, "fetch", json!({"reference":reference}));
    let text = fetched["text"].as_str().unwrap();
    assert!(
        !text.contains("Finchy") && !text.contains("windmill"),
        "{text}"
    );
    hidden();
    scan();
    hidden();
    bob(false);
    visible();
}

#[test]
fn activity_search_applies_a_name_hide_only_in_its_facet() {
    let journal = journal();
    let root = journal.path();
    let record = meeting("plans", json!([{"name":"Quill","role":"attendee"}]));
    save(root, "home", &[&record]);
    save(root, "work", &[&record]);
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    for categories in [&["facets", "entities"][..], &["facets"]] {
        grant(root, categories);
        for args in [
            json!({"query":"Quill","summary":true}),
            json!({"query":"","person":"Quill","summary":true}),
        ] {
            let answer = ask(root, "search", args);
            assert_eq!(answer["total_matches"], 1, "{answer}");
        }
        let answer = ask(root, "search", json!({"query":"","day":DAY}));
        let hits = answer["results"].as_array().unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(
            hits.iter()
                .filter(|h| h["snippet"].as_str().unwrap().contains("Quill"))
                .count(),
            1
        );
    }
    PermissionStore::open(root)
        .set_permission(
            CONNECTION,
            ReadPermission {
                categories: vec!["facets".to_owned()],
                scope: ReadScope::Facets {
                    ids: vec!["123e4567-e89b-42d3-a456-426614174000".to_owned()],
                },
            },
        )
        .unwrap();
    let answer = ask(root, "search", json!({"query":"Quill","compact":true}));
    assert_eq!(answer["results"], json!([]));
}

#[test]
fn activity_search_checks_each_attempt_and_keeps_independent_writing() {
    use solstone_core_indexer_query::{OwnerBoundary, SearchRequest, search};
    let journal = journal();
    let root = journal.path();
    let mut record = meeting("plans", json!([{"name":"Finchy","role":"attendee"}]));
    record["story"] = json!({"body":"orchard 東京"});
    record["relations"] = json!([{"from":"Finchy","to":"Ada","note":"清水 windmill"}]);
    save(root, "work", &[&record]);
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    let owner = search(
        root,
        OwnerBoundary,
        &SearchRequest {
            query: "Finchy".to_owned(),
            ..SearchRequest::default()
        },
        jiff::civil::date(2025, 3, 9),
    )
    .unwrap();
    assert_eq!(owner.results.len(), 1);
    let find = |query: &str| ask(root, "search", json!({"query":query}));
    for query in [
        "orchard NOT Finchy",
        "東京 NOT Finchy",
        "東京",
        "Lark OR orchard",
    ] {
        assert_eq!(
            find(query)["results"].as_array().unwrap().len(),
            1,
            "{query}"
        );
    }
    for query in ["清水", "windm", "orchard AND Finchy", "東京 NOT orchard"] {
        assert_eq!(find(query)["results"], json!([]), "{query}");
    }
    let retry = find("orchard Finchy");
    assert_eq!(retry["relaxed"], true, "{retry}");
    assert_eq!(retry["results"].as_array().unwrap().len(), 1);
    let db = solstone_core_indexer_store::db::open_index(root).unwrap();
    db.execute(
        "INSERT OR IGNORE INTO word_search_pending SELECT rowid FROM activity_provenance",
        [],
    )
    .unwrap();
    assert_eq!(
        find("東京 NOT Finchy")["results"].as_array().unwrap().len(),
        1
    );
    assert_eq!(find("清水")["results"], json!([]));
}

#[test]
fn activity_search_pages_past_hidden_hits_and_keeps_the_same_name_in_prose() {
    let journal = journal();
    let root = journal.path();
    let mut rows = vec![json!({"source":"anticipated", "title":"Finchy"})];
    for field in ["title", "description", "details", "story"] {
        let mut row = meeting(field, json!([{"name":"Finchy","role":"attendee"}]));
        let prose = format!("Finchy in the {field}");
        row[field] = if field == "story" {
            json!({"body":prose})
        } else {
            json!(prose)
        };
        rows.push(row);
    }
    for i in 0..260 {
        rows.push(meeting(
            &format!("party{i}"),
            json!([{"name":"Finchy","role":"attendee"}]),
        ));
    }
    save(root, "work", &rows.iter().collect::<Vec<_>>());
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    let summary = ask(root, "search", json!({"query":"Finchy","summary":true}));
    assert_eq!(summary["total_matches"], 4, "{summary}");
    let first = ask(root, "search", json!({"query":"Finchy","limit":2}));
    let next = first["next_cursor"].as_str().unwrap();
    let second = ask(
        root,
        "search",
        json!({"query":"Finchy","limit":2,"cursor":next}),
    );
    assert!(second["next_cursor"].is_null(), "{second}");
    let mut snippets = std::collections::BTreeSet::new();
    for page in [first, second] {
        for result in page["results"].as_array().unwrap() {
            let text = result["snippet"].as_str().unwrap();
            assert_eq!(text.matches("Finchy").count(), 1, "{text}");
            snippets.insert(text.to_owned());
        }
    }
    assert_eq!(snippets.len(), 4);
}

#[test]
fn activity_search_uses_the_indexed_family_and_leaves_other_kinds_alone() {
    let journal = journal();
    let root = journal.path();
    write(
        root,
        "facets/work/events/shape.json",
        r#"{"20250309.jsonl":"Activity","20250310.jsonl":"Event"}"#,
    );
    let mut activity = meeting(
        "review",
        json!([{"name":"Quill","role":"attendee"},{"name":"Linden","role":"attendee"}]),
    );
    activity["relations"] = json!([{"from":"Linden","to":"Project June","note":"sailboat"}]);
    write(
        root,
        "facets/work/events/20250309.jsonl",
        &format!("{activity}\n"),
    );
    write(
        root,
        "facets/work/events/20250310.jsonl",
        "{\"title\":\"Quill fair\"}\n",
    );
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    let find = |query: &str| ask(root, "search", json!({"query":query}))["results"].clone();
    assert_eq!(find("Quill").as_array().unwrap().len(), 1);
    assert!(
        find("Quill")[0]["snippet"]
            .as_str()
            .unwrap()
            .contains("fair")
    );
    assert_eq!(find("sailboat").as_array().unwrap().len(), 1);
    write(root, "facets/work/hidden-names.json", "{");
    assert_eq!(find("Linden"), json!([]));
    assert_eq!(find("sailboat"), json!([]));
    assert_eq!(find("Planning").as_array().unwrap().len(), 1);
    fs::remove_file(root.join("facets/work/hidden-names.json")).unwrap();
    assert_eq!(find("sailboat").as_array().unwrap().len(), 1);
    fs::remove_dir_all(root.join("entities")).unwrap();
    write(root, "entities", "not a folder");
    assert_eq!(find("Planning").as_array().unwrap().len(), 1);
    assert_eq!(find("sailboat"), json!([]));
}

#[test]
fn activity_search_does_not_borrow_transaction_amount_spellings() {
    let journal = journal();
    let root = journal.path();
    let mut record = meeting("plans", json!([]));
    record["description"] = json!("4.75");
    record["relations"] = json!([{"from":"Finchy","to":"Ada","note":"4.7500"}]);
    save(root, "work", &[&record]);
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    for categories in [&["facets"][..], &["facets", "transactions"]] {
        grant(root, categories);
        let find = |query: &str| ask(root, "search", json!({"query":query}))["results"].clone();
        assert_eq!(find("\"4.75\"").as_array().unwrap().len(), 1);
        assert_eq!(find("\"4.7500\""), json!([]), "{categories:?}");
    }
}
