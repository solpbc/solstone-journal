// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{
    FacetEntityCreateOutcome, FacetEntityEnsureOutcome, FacetEntityWriteError, create_facet,
    create_facet_entity_if_absent, create_or_attach_facet_entity,
};

fn create_test_facet(root: &Path, facet: &str) {
    create_facet(root, facet, facet, "Description", "blue", "💼", None).unwrap();
}

fn write_json(root: &Path, relative: &str, value: &Value) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

fn write_identity(root: &Path, entity_dir: &str, identity: Value) {
    write_json(
        root,
        &format!("entities/{entity_dir}/entity.json"),
        &identity,
    );
}

fn write_link(root: &Path, facet: &str, folder: &str, link: Value) {
    write_json(
        root,
        &format!("facets/{facet}/entities/{folder}/entity.json"),
        &link,
    );
}

fn read_json(root: &Path, relative: &str) -> Value {
    serde_json::from_slice(&fs::read(root.join(relative)).unwrap()).unwrap()
}

/// Every directory and file under the journal with its bytes, leaving out the
/// lock files a call takes.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn walk(root: &Path, dir: &Path, into: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(root).unwrap().to_path_buf();
            if relative.starts_with("health/locks") {
                continue;
            }
            if path.is_dir() {
                into.insert(relative, None);
                walk(root, &path, into);
            } else {
                into.insert(relative, Some(fs::read(&path).unwrap()));
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

/// Call the create for `name` in `work`, assert it reports `Exists`, and that
/// nothing in the journal changed.
fn assert_exists_and_nothing_written(root: &Path, entity_type: &str, name: &str) {
    let before = snapshot(root);
    let outcome =
        create_facet_entity_if_absent(root, "work", entity_type, name, "named in 3 workouts");
    assert!(
        matches!(outcome, Ok(FacetEntityCreateOutcome::Exists)),
        "{name:?} should already exist, got {outcome:?}"
    );
    assert_eq!(
        snapshot(root),
        before,
        "nothing may be written for {name:?}"
    );
}

#[test]
fn a_name_no_one_has_becomes_a_new_entity_linked_into_the_facet() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "alex_kim",
        json!({"id":"alex_kim","name":"Alex Kim","type":"Person"}),
    );

    let outcome =
        create_facet_entity_if_absent(root, "work", "Person", "Sam Chen", "named in 3 workouts")
            .unwrap();

    let FacetEntityCreateOutcome::Created {
        entity_id,
        relationship,
    } = outcome
    else {
        panic!("expected a new entity, got {outcome:?}");
    };
    assert_eq!(entity_id, "sam_chen");
    assert_eq!(relationship["entity_id"], "sam_chen");
    let identity = read_json(root, "entities/sam_chen/entity.json");
    assert_eq!(identity["id"], "sam_chen");
    assert_eq!(identity["name"], "Sam Chen");
    assert_eq!(identity["type"], "Person");
    assert!(identity.get("is_principal").is_none());
    let link = read_json(root, "facets/work/entities/sam_chen/entity.json");
    assert_eq!(link["entity_id"], "sam_chen");
    assert_eq!(link["description"], "named in 3 workouts");
    assert!(link.get("detached").is_none());
}

#[test]
fn a_name_attached_in_this_facet_exists() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "s_chen",
        json!({"id":"s_chen","name":"Sam Chen","type":"Person"}),
    );
    write_link(
        root,
        "work",
        "s_chen",
        json!({"entity_id":"s_chen","description":"a colleague"}),
    );
    assert_exists_and_nothing_written(root, "Person", "Sam Chen");
    assert_exists_and_nothing_written(root, "Person", "sam chen");
}

#[test]
fn a_name_linked_only_in_another_facet_exists() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    create_test_facet(root, "home");
    write_identity(
        root,
        "s_chen",
        json!({"id":"s_chen","name":"Sam Chen","type":"Person"}),
    );
    write_link(
        root,
        "home",
        "s_chen",
        json!({"entity_id":"s_chen","description":"a neighbour"}),
    );
    assert_exists_and_nothing_written(root, "Person", "Sam Chen");
}

#[test]
fn a_name_detached_from_this_facet_exists() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "s_chen",
        json!({"id":"s_chen","name":"Sam Chen","type":"Person"}),
    );
    write_link(
        root,
        "work",
        "s_chen",
        json!({"entity_id":"s_chen","description":"a colleague","detached":true,"detached_by":"owner"}),
    );
    assert_exists_and_nothing_written(root, "Person", "Sam Chen");
}

#[test]
fn a_detached_entity_keeps_its_type_and_description() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "domane",
        json!({"id":"domane","name":"Trek Domane","type":"Project"}),
    );
    write_link(
        root,
        "work",
        "domane",
        json!({"entity_id":"domane","description":"the owner's words","detached":true}),
    );

    let outcome =
        create_facet_entity_if_absent(root, "work", "Tool", "Trek Domane", "named in 9 workouts")
            .unwrap();

    assert_eq!(outcome, FacetEntityCreateOutcome::Exists);
    assert_eq!(
        read_json(root, "entities/domane/entity.json")["type"],
        "Project"
    );
    let link = read_json(root, "facets/work/entities/domane/entity.json");
    assert_eq!(link["description"], "the owner's words");
    assert_eq!(link["detached"], true);
}

#[test]
fn a_hidden_name_exists() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "s_chen",
        json!({"id":"s_chen","name":"Sam Chen","type":"Person","blocked":true}),
    );
    write_link(root, "work", "s_chen", json!({"entity_id":"s_chen"}));
    assert_exists_and_nothing_written(root, "Person", "Sam Chen");
}

#[test]
fn a_name_an_entity_answers_to_by_alias_exists() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "s_chen",
        json!({"id":"s_chen","name":"Sam Chen","type":"Person","aka":["Sam"]}),
    );
    write_link(root, "work", "s_chen", json!({"entity_id":"s_chen"}));
    assert_exists_and_nothing_written(root, "Person", "Sam");
}

#[test]
fn a_name_tying_two_live_entities_exists() {
    // Two entities with the same name, and one whose alias is another's name.
    for identities in [
        [
            (
                "sam_one",
                json!({"id":"sam_one","name":"Sam","type":"Person"}),
            ),
            (
                "sam_two",
                json!({"id":"sam_two","name":"Sam","type":"Person"}),
            ),
        ],
        [
            (
                "sam_one",
                json!({"id":"sam_one","name":"Sam","type":"Person"}),
            ),
            (
                "s_chen",
                json!({"id":"s_chen","name":"Sam Chen","type":"Person","aka":["Sam"]}),
            ),
        ],
    ] {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        for (entity_dir, identity) in identities {
            write_identity(root, entity_dir, identity);
        }
        assert_exists_and_nothing_written(root, "Person", "Sam");
    }
}

#[test]
fn an_identity_with_no_name_whose_id_is_the_slug_exists() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "sam_chen",
        json!({"id":"sam_chen","type":"Person","emails":["sam@example.com"]}),
    );
    assert_exists_and_nothing_written(root, "Person", "Sam Chen");
}

#[test]
fn a_deleted_name_is_created_anew_under_the_next_free_id() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_json(
        root,
        "entities/retired.json",
        &json!({"ids":{"sam_chen":{"state":"deleted","dir":"sam_chen"}}}),
    );
    let outcome =
        create_facet_entity_if_absent(root, "work", "Person", "Sam Chen", "named in 3 workouts")
            .unwrap();
    assert!(
        matches!(
            &outcome,
            FacetEntityCreateOutcome::Created { entity_id, .. } if entity_id == "sam_chen_2"
        ),
        "{outcome:?}"
    );
    assert!(!root.join("entities/sam_chen").exists());
}

#[test]
fn a_merged_name_is_not_created_again() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_identity(
        root,
        "solstone",
        json!({"id":"solstone","name":"Solstone","type":"Project"}),
    );
    write_json(
        root,
        "entities/retired.json",
        &json!({"ids":{"sunstone":{"state":"merged","dir":"sunstone","successor":"solstone"}}}),
    );
    assert_exists_and_nothing_written(root, "Project", "Sunstone");
}

#[test]
fn the_owner_is_never_created_as_a_person() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    write_json(
        root,
        "config/journal.json",
        &json!({"identity":{"name":"Jordan Rivera","preferred":"Jo"}}),
    );
    assert_exists_and_nothing_written(root, "Person", "Jordan Rivera");
    assert_exists_and_nothing_written(root, "Person", "jo");
}

fn assert_ensure_declined_and_nothing_written(root: &Path, entity_type: &str, name: &str) {
    let before = snapshot(root);
    let outcome = create_or_attach_facet_entity(root, "work", entity_type, name, "note");
    assert!(
        matches!(outcome, Ok(FacetEntityEnsureOutcome::Declined)),
        "{name:?} ({entity_type}) should be declined, got {outcome:?}"
    );
    assert_eq!(
        snapshot(root),
        before,
        "nothing may be written when {name:?} is declined"
    );
}

#[test]
fn ensure_creates_unclaimed_and_attaches_existing_across_name_alias_email_and_slug() {
    // 1. Unclaimed name creates identity + link with exact dirs and stored identity.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        let outcome =
            create_or_attach_facet_entity(root, "work", "Person", "Sam Chen", "Colleague").unwrap();
        let FacetEntityEnsureOutcome::Created {
            entity_id,
            entity_dir,
            relationship_dir,
            relationship,
            identity,
        } = outcome
        else {
            panic!("expected Created, got {outcome:?}");
        };
        assert_eq!(entity_id, "sam_chen");
        assert_eq!(entity_dir, "sam_chen");
        assert_eq!(relationship_dir, "sam_chen");
        assert_eq!(relationship["entity_id"], "sam_chen");
        assert_eq!(identity["name"], "Sam Chen");
        assert_eq!(identity["type"], "Person");
    }

    // 2. Existing same-type entity in another facet (and mismatched folder) attaches by
    //    alias, email, display name, and id/slug without touching entities/<dir>/entity.json.
    for query in ["Sammy C", "sammy@example.com", "Sam Chen", "s_chen"] {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "personal");
        create_test_facet(root, "work");
        write_identity(
            root,
            "sam_folder",
            json!({
                "id": "s_chen",
                "name": "Sam Chen",
                "type": "Person",
                "aka": ["Sammy C"],
                "emails": ["sammy@example.com"]
            }),
        );
        write_link(root, "personal", "s_chen", json!({"entity_id": "s_chen"}));
        let identity_bytes_before = fs::read(root.join("entities/sam_folder/entity.json")).unwrap();

        let outcome =
            create_or_attach_facet_entity(root, "work", "Person", query, "From history").unwrap();
        let FacetEntityEnsureOutcome::Attached {
            entity_id,
            entity_dir,
            relationship_dir,
            relationship,
            identity,
        } = outcome
        else {
            panic!("expected Attached for {query:?}, got {outcome:?}");
        };
        assert_eq!(entity_id, "s_chen");
        assert_eq!(entity_dir, "sam_folder");
        assert_eq!(relationship_dir, "s_chen");
        assert_eq!(relationship["entity_id"], "s_chen");
        assert_eq!(identity["name"], "Sam Chen");
        assert_eq!(
            fs::read(root.join("entities/sam_folder/entity.json")).unwrap(),
            identity_bytes_before,
            "attach must leave identity bytes untouched for {query:?}"
        );
        assert!(!root.join("entities/s_chen").exists());

        // Calling again now that it is actively linked returns AlreadyAttached and writes nothing.
        let before = snapshot(root);
        let again = create_or_attach_facet_entity(root, "work", "Person", query, "Again").unwrap();
        assert!(
            matches!(
                again,
                FacetEntityEnsureOutcome::AlreadyAttached {
                    ref entity_id,
                    ref entity_dir,
                    ref relationship_dir,
                    ..
                } if entity_id == "s_chen"
                    && entity_dir == "sam_folder"
                    && relationship_dir == "s_chen"
            ),
            "expected AlreadyAttached for {query:?}, got {again:?}"
        );
        assert_eq!(snapshot(root), before);
    }
}

#[test]
fn ensure_declines_detached_blocked_principal_cross_type_typeless_and_hidden() {
    // Detached in this facet (by name and by alias) never reactivates.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_identity(
            root,
            "s_chen",
            json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sammy C"]}),
        );
        write_link(
            root,
            "work",
            "s_chen",
            json!({"entity_id": "s_chen", "detached": true, "detached_by": "owner"}),
        );
        assert_ensure_declined_and_nothing_written(root, "Person", "Sam Chen");
        assert_ensure_declined_and_nothing_written(root, "Person", "Sammy C");
    }

    // Blocked, principal, cross-type, and typeless entities are declined.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_identity(
            root,
            "blk",
            json!({"id": "blk", "name": "Blocked Person", "type": "Person", "blocked": true}),
        );
        write_identity(
            root,
            "owner",
            json!({"id": "owner", "name": "Owner Person", "type": "Person", "is_principal": true}),
        );
        write_identity(
            root,
            "chase",
            json!({"id": "chase", "name": "Chase", "type": "Company"}),
        );
        write_identity(
            root,
            "hammer",
            json!({"id": "hammer", "name": "Hammer", "type": "Tool"}),
        );
        write_identity(
            root,
            "legacy_typeless",
            json!({"id": "legacy_typeless", "name": "No Type"}),
        );
        assert_ensure_declined_and_nothing_written(root, "Person", "Blocked Person");
        assert_ensure_declined_and_nothing_written(root, "Person", "Owner Person");
        assert_ensure_declined_and_nothing_written(root, "Person", "Chase");
        assert_ensure_declined_and_nothing_written(root, "Company", "Owner Person");
        assert_ensure_declined_and_nothing_written(root, "Person", "Hammer");
        assert_ensure_declined_and_nothing_written(root, "Company", "No Type");
        // One saved without a type is a person everywhere else, and here.
        let untyped = create_or_attach_facet_entity(root, "work", "Person", "No Type", "note");
        assert!(
            matches!(
                &untyped,
                Ok(FacetEntityEnsureOutcome::Attached { entity_id, .. })
                    if entity_id == "legacy_typeless"
            ),
            "{untyped:?}"
        );
    }

    // Hidden display name, alias, or email in facets/work/hidden-names.json declines attach.
    for hidden_entry in ["Sam Chen", "Sammy C", "sammy@example.com"] {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "personal");
        create_test_facet(root, "work");
        write_identity(
            root,
            "s_chen",
            json!({
                "id": "s_chen",
                "name": "Sam Chen",
                "type": "Person",
                "aka": ["Sammy C"],
                "emails": ["sammy@example.com"]
            }),
        );
        write_link(root, "personal", "s_chen", json!({"entity_id": "s_chen"}));
        write_json(
            root,
            "facets/work/hidden-names.json",
            &json!({"names": [{"name": hidden_entry, "hidden_at": "2026-11-11T07:00:00Z"}]}),
        );
        assert_ensure_declined_and_nothing_written(root, "Person", "Sammy C");
        assert_ensure_declined_and_nothing_written(root, "Person", "Sam Chen");
    }
}

#[test]
fn ensure_declines_all_ties_collisions_and_empty_slug() {
    type TieCase<'a> = (&'a str, Vec<(&'a str, Value)>, &'a str);
    let tie_cases: Vec<TieCase<'_>> = vec![
        (
            "same-case alias tie",
            vec![
                (
                    "s_chen",
                    json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sam"]}),
                ),
                (
                    "s_lee",
                    json!({"id": "s_lee", "name": "Sam Lee", "type": "Person", "aka": ["Sam"]}),
                ),
            ],
            "Sam",
        ),
        (
            "case-differing alias tie",
            vec![
                (
                    "s_chen",
                    json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sam"]}),
                ),
                (
                    "s_lee",
                    json!({"id": "s_lee", "name": "Sam Lee", "type": "Person", "aka": ["sam"]}),
                ),
            ],
            "Sam",
        ),
        (
            "name vs alias tie (same case)",
            vec![
                (
                    "sam_one",
                    json!({"id": "sam_one", "name": "Sam", "type": "Person"}),
                ),
                (
                    "s_chen",
                    json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sam"]}),
                ),
            ],
            "Sam",
        ),
        (
            "name vs alias tie (case-differing)",
            vec![
                (
                    "sam_one",
                    json!({"id": "sam_one", "name": "Sam", "type": "Person"}),
                ),
                (
                    "s_chen",
                    json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["sam"]}),
                ),
            ],
            "Sam",
        ),
        (
            "case-differing display name tie",
            vec![
                (
                    "sam_1",
                    json!({"id": "sam_1", "name": "Sam", "type": "Person"}),
                ),
                (
                    "sam_2",
                    json!({"id": "sam_2", "name": "SAM", "type": "Person"}),
                ),
            ],
            "Sam",
        ),
        (
            "id vs capitalized alias tie",
            vec![
                (
                    "sam",
                    json!({"id": "sam", "name": "Samuel", "type": "Person"}),
                ),
                (
                    "s_chen",
                    json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sam"]}),
                ),
            ],
            "sam",
        ),
        (
            "aka vs emails tie",
            vec![
                (
                    "e1",
                    json!({"id": "e1", "name": "One", "type": "Person", "aka": ["sam@example.com"]}),
                ),
                (
                    "e2",
                    json!({"id": "e2", "name": "Two", "type": "Person", "emails": ["sam@example.com"]}),
                ),
            ],
            "sam@example.com",
        ),
        (
            "alias match vs distinct slug owner",
            vec![
                (
                    "s_chen",
                    json!({"id": "s_chen", "name": "Sam Chen", "type": "Person", "aka": ["Sammy C"]}),
                ),
                (
                    "sammy_c",
                    json!({"id": "sammy_c", "name": "Samantha Clark", "type": "Person"}),
                ),
            ],
            "Sammy C",
        ),
        (
            "collision loser matched by unique name",
            vec![
                (
                    "dir_a",
                    json!({"id": "s_chen", "name": "Winner Name", "type": "Person"}),
                ),
                (
                    "dir_b",
                    json!({"id": "s_chen", "name": "Loser Name", "type": "Person"}),
                ),
            ],
            "Loser Name",
        ),
        (
            "collided group where only winner matches by unique name",
            vec![
                (
                    "dir_a",
                    json!({"id": "s_chen", "name": "Sam Chen", "type": "Person"}),
                ),
                (
                    "dir_b",
                    json!({"id": "s_chen", "name": "Other Name", "type": "Person"}),
                ),
            ],
            "Sam Chen",
        ),
        (
            "collided nameless group",
            vec![
                ("dir_a", json!({"id": "sam_chen", "type": "Person"})),
                ("dir_b", json!({"id": "sam_chen", "type": "Person"})),
            ],
            "Sam Chen",
        ),
    ];

    for (label, identities, query) in tie_cases {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        for (dir, identity) in identities {
            write_identity(root, dir, identity);
        }
        let before = snapshot(root);
        let outcome = create_or_attach_facet_entity(root, "work", "Person", query, "note");
        assert!(
            matches!(outcome, Ok(FacetEntityEnsureOutcome::Declined)),
            "{label}: expected Declined, got {outcome:?}"
        );
        assert_eq!(snapshot(root), before, "{label}: wrote unexpectedly");
    }

    // Empty slug declines cleanly.
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    assert_ensure_declined_and_nothing_written(root, "Person", "---");
}

#[test]
fn ensure_handles_retired_owner_legacy_owner_and_damaged_files() {
    // Merged retired slug with no live alias match declines; with survivor alias attaches survivor.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_identity(
            root,
            "solstone",
            json!({"id": "solstone", "name": "Solstone", "type": "Project"}),
        );
        write_json(
            root,
            "entities/retired.json",
            &json!({"ids": {"sunstone": {"state": "merged", "dir": "sunstone", "successor": "solstone"}}}),
        );
        assert_ensure_declined_and_nothing_written(root, "Project", "Sunstone");

        write_identity(
            root,
            "solstone",
            json!({"id": "solstone", "name": "Solstone", "type": "Project", "aka": ["Sunstone"]}),
        );
        let attached =
            create_or_attach_facet_entity(root, "work", "Project", "Sunstone", "Survivor").unwrap();
        assert!(matches!(
            attached,
            FacetEntityEnsureOutcome::Attached { ref entity_id, .. } if entity_id == "solstone"
        ));
    }

    // Deleted retired slug creates under next free id (`sam_chen_2`).
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_json(
            root,
            "entities/retired.json",
            &json!({"ids": {"sam_chen": {"state": "deleted", "dir": "sam_chen"}}}),
        );
        let created =
            create_or_attach_facet_entity(root, "work", "Person", "Sam Chen", "New").unwrap();
        assert!(matches!(
            created,
            FacetEntityEnsureOutcome::Created { ref entity_id, .. } if entity_id == "sam_chen_2"
        ));
    }

    // Owner alias, owner email, AND legacy un-adopted non-principal owner Person entities decline.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_json(
            root,
            "config/journal.json",
            &json!({
                "identity": {
                    "name": "Jordan Hale",
                    "preferred": "Jordan",
                    "aliases": ["Jordy"],
                    "email_addresses": ["jordan@example.com"]
                }
            }),
        );
        assert_ensure_declined_and_nothing_written(root, "Person", "Jordy");
        assert_ensure_declined_and_nothing_written(root, "Person", "jordan@example.com");

        // Legacy un-adopted non-principal Person whose id matches owner slug, with empty name + unconfigured alias.
        write_identity(
            root,
            "jordan_hale",
            json!({"id": "jordan_hale", "name": "", "type": "Person", "aka": ["Jord"]}),
        );
        assert_ensure_declined_and_nothing_written(root, "Person", "Jord");

        // Legacy un-adopted non-principal Person holding mixed-case owner email.
        write_identity(
            root,
            "legacy_mail",
            json!({
                "id": "legacy_mail",
                "name": "J. H.",
                "type": "Person",
                "aka": ["Unconfigured Alias"],
                "emails": ["Jordan@Example.com"]
            }),
        );
        assert_ensure_declined_and_nothing_written(root, "Person", "Unconfigured Alias");
    }

    // Malformed config/journal.json fails closed with Io even when a matching live Person exists,
    // for both create_or_attach_facet_entity and create_facet_entity_if_absent.
    for with_live in [false, true] {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        if with_live {
            write_identity(
                root,
                "s_chen",
                json!({"id": "s_chen", "name": "Sam Chen", "type": "Person"}),
            );
        }
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/journal.json"), b"{broken").unwrap();
        let before = snapshot(root);
        let ensure_err =
            create_or_attach_facet_entity(root, "work", "Person", "Sam Chen", "note").unwrap_err();
        assert!(
            matches!(ensure_err, FacetEntityWriteError::Io(_)),
            "with_live={with_live}: expected Io, got {ensure_err:?}"
        );
        let absent_err =
            create_facet_entity_if_absent(root, "work", "Person", "Sam Chen", "note").unwrap_err();
        assert!(
            matches!(absent_err, FacetEntityWriteError::Io(_)),
            "with_live={with_live}: expected Io, got {absent_err:?}"
        );
        assert_eq!(snapshot(root), before);
    }

    // Malformed entities/retired.json fails closed with Io and writes nothing.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        fs::create_dir_all(root.join("entities")).unwrap();
        fs::write(root.join("entities/retired.json"), b"{broken").unwrap();
        let before = snapshot(root);
        let err =
            create_or_attach_facet_entity(root, "work", "Person", "Sam Chen", "note").unwrap_err();
        assert!(matches!(err, FacetEntityWriteError::Io(_)), "got {err:?}");
        assert_eq!(snapshot(root), before);
    }
}

#[test]
fn placeholder_and_non_entity_person_labels_decline_and_never_respawn() {
    // 1. Unclaimed placeholder names and underscore/punctuation variants decline with zero writes.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        for placeholder in [
            "Speaker 1",
            "Speaker 12",
            "speaker_1",
            "SPEAKER_01",
            "Speaker-1",
            "Speaker 1:",
            "unknown_speaker",
            "Unknown",
            "Participant 3",
            "Colleague A",
        ] {
            assert_ensure_declined_and_nothing_written(root, "Person", placeholder);
            let before = snapshot(root);
            assert_eq!(
                create_facet_entity_if_absent(root, "work", "Person", placeholder, "note").unwrap(),
                FacetEntityCreateOutcome::Exists,
                "{placeholder}"
            );
            assert_eq!(snapshot(root), before, "{placeholder}");
        }
    }

    // 2. Legacy placeholder identities (named, nameless, and already actively attached)
    //    decline across name, slug, and alias queries (never returning AlreadyAttached).
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_identity(
            root,
            "speaker_1",
            json!({"id": "speaker_1", "name": "Speaker 1", "type": "Person", "aka": ["Voice A"]}),
        );
        write_json(
            root,
            "facets/work/entities/speaker_1/entity.json",
            &json!({"entity_id": "speaker_1", "description": "legacy"}),
        );
        write_identity(
            root,
            "speaker_2",
            json!({"id": "speaker_2", "name": "", "type": "Person", "aka": ["Anon Voice"]}),
        );
        for query in [
            "Speaker 1",
            "speaker_1",
            "Voice A",
            "speaker_2",
            "Anon Voice",
        ] {
            assert_ensure_declined_and_nothing_written(root, "Person", query);
        }
    }

    // 3. Deleted placeholder slugs in retired.json never respawn as speaker_1_2.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_json(
            root,
            "entities/retired.json",
            &json!({"ids": {"speaker_1": {"state": "deleted", "dir": "speaker_1"}}}),
        );
        for variant in ["Speaker 1", "speaker_1", "SPEAKER_01", "Speaker-1"] {
            assert_ensure_declined_and_nothing_written(root, "Person", variant);
            let before = snapshot(root);
            assert_eq!(
                create_facet_entity_if_absent(root, "work", "Person", variant, "note").unwrap(),
                FacetEntityCreateOutcome::Exists,
                "{variant}"
            );
            assert_eq!(snapshot(root), before, "{variant}");
        }
        assert!(!root.join("entities/speaker_1_2").exists());
    }

    // 4. Shared non-entity Person role/self-pronoun labels decline while real names and
    //    non-Person entities carrying those words succeed.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        for label in [
            "You",
            "Owner",
            "The Owner",
            "User",
            "The User",
            "Your Agent",
            "AI Assistant",
            "Another Person",
            "woman",
            "someone",
            "your_agent",
            "the-owner",
            "You:",
        ] {
            assert_ensure_declined_and_nothing_written(root, "Person", label);
            let before = snapshot(root);
            assert_eq!(
                create_facet_entity_if_absent(root, "work", "Person", label, "note").unwrap(),
                FacetEntityCreateOutcome::Exists,
                "{label}"
            );
            assert_eq!(snapshot(root), before, "{label}");
        }
        // Real multi-word names, non-Person generic titles, and non-ASCII/diacritic
        // personal names whose unidecode transliteration collides with short English words
        // ("Mân" -> "man", "尤" -> "you", "이" -> "i") must still succeed.
        for (etype, allowed) in [
            ("Person", "Sara Guest"),
            ("Person", "Guy Stranger"),
            ("Person", "Mân"),
            ("Person", "尤"),
            ("Person", "이"),
            ("Project", "Guest"),
        ] {
            let outcome =
                create_or_attach_facet_entity(root, "work", etype, allowed, "Valid").unwrap();
            assert!(
                matches!(outcome, FacetEntityEnsureOutcome::Created { .. }),
                "{etype} {allowed:?} should be created, got {outcome:?}"
            );
        }
    }

    // 5. Fail-closed negative twins: unreadable hidden-names.json still fails closed on
    //    placeholders, and unreadable journal.json / retired.json still fail closed on real names.
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        fs::write(root.join("facets/work/hidden-names.json"), b"{broken").unwrap();
        let err =
            create_or_attach_facet_entity(root, "work", "Person", "Speaker 1", "note").unwrap_err();
        assert!(
            matches!(err, FacetEntityWriteError::HiddenUndecidable(_)),
            "got {err:?}"
        );
    }
    {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        fs::create_dir_all(root.join("entities")).unwrap();
        fs::write(root.join("entities/retired.json"), b"{broken").unwrap();
        let err =
            create_or_attach_facet_entity(root, "work", "Person", "Sam Chen", "note").unwrap_err();
        assert!(matches!(err, FacetEntityWriteError::Io(_)), "got {err:?}");
    }
}

#[test]
fn someone_who_only_shares_an_id_is_saved_as_a_new_person() {
    for (taken, free) in [("shan_ben", "shan_ben_2"), ("shan_ben_2", "shan_ben")] {
        // Saved, renamed since, hidden in another facet, and the owner.
        for held in [
            json!({"name": "山本"}),
            json!({"name": "田中"}),
            json!({"name": "山本", "blocked": true}),
            json!({"name": "山本", "is_principal": true}),
        ] {
            let temporary = tempfile::tempdir().unwrap();
            let root = temporary.path();
            create_test_facet(root, "work");
            create_test_facet(root, "home");
            write_json(
                root,
                "config/journal.json",
                &json!({"identity": {"name": "山本"}}),
            );
            let mut identity = held.clone();
            identity["id"] = json!(taken);
            identity["type"] = json!("Person");
            write_identity(root, taken, identity.clone());
            write_link(root, "home", taken, json!({"entity_id": taken}));
            for again in [false, true] {
                let outcome =
                    create_or_attach_facet_entity(root, "work", "Person", "杉本", "note").unwrap();
                let id = match &outcome {
                    FacetEntityEnsureOutcome::Created { entity_id, .. } if !again => entity_id,
                    FacetEntityEnsureOutcome::AlreadyAttached { entity_id, .. } if again => {
                        entity_id
                    }
                    other => panic!("{held} at {taken}: {other:?}"),
                };
                assert_eq!(id, free, "{held}");
            }
            let kept = read_json(root, &format!("entities/{taken}/entity.json"));
            assert_eq!(kept, identity);
            let saved = read_json(root, &format!("entities/{free}/entity.json"));
            assert_eq!(saved["name"], "杉本");
            assert_ne!(saved["is_principal"], true);
        }
    }
}

#[test]
fn a_name_that_may_be_someones_is_neither_saved_nor_attached() {
    for (saved, name) in [
        ("José", "Jose"),
        ("Hùng", "Hưng"),
        ("Hùng", "Hưng."),
        ("王伟", "Wang Wei"),
        ("Tanaka", "たなか"),
    ] {
        for (id, hidden) in [
            ("one", false),
            ("one", true),
            ("plain", false),
            ("plain", true),
        ] {
            let slug = solstone_core_entity_matching::entity_slug(saved);
            let id = if id == "plain" { slug.as_str() } else { id };
            let temporary = tempfile::tempdir().unwrap();
            let root = temporary.path();
            create_test_facet(root, "work");
            create_test_facet(root, "home");
            write_identity(
                root,
                id,
                json!({"id": id, "name": saved, "type": "Person", "blocked": hidden}),
            );
            write_link(root, "home", id, json!({"entity_id": id}));
            assert_ensure_declined_and_nothing_written(root, "Person", name);
            assert_exists_and_nothing_written(root, "Person", name);
        }
    }
}

#[test]
fn a_saved_person_is_attached_by_their_own_name_or_an_old_plain_one() {
    for (id, saved, name) in [
        ("shan_ben", "山本", "山 本"),
        ("jane_smith", "Jane Doe", "Jane Smith"),
        ("tanaka", "たなか", "たなか"),
    ] {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        // A name the owner hid hides that name, and no one whose id reads so.
        crate::hide_detected_name(root, "work", "Tanaka").unwrap();
        write_identity(root, id, json!({"id": id, "name": saved, "type": "Person"}));
        let outcome = create_or_attach_facet_entity(root, "work", "Person", name, "note").unwrap();
        assert!(
            matches!(&outcome, FacetEntityEnsureOutcome::Attached { entity_id, .. }
                if entity_id == id),
            "{name}: {outcome:?}"
        );
    }
}

#[test]
fn someone_is_saved_where_a_person_who_shares_their_id_is_hidden() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    create_test_facet(root, "work");
    let hidden = json!({"id": "shan_ben", "name": "山本", "type": "Person", "blocked": true});
    write_identity(root, "shan_ben", hidden);
    let link = json!({"entity_id": "shan_ben", "detached": true, "detached_by": "hide"});
    write_link(root, "work", "shan_ben", link);
    assert_ensure_declined_and_nothing_written(root, "Person", "Shan Ben");
    let outcome = create_or_attach_facet_entity(root, "work", "Person", "杉本", "note").unwrap();
    assert!(
        matches!(&outcome, FacetEntityEnsureOutcome::Created { entity_id, .. }
            if entity_id == "shan_ben_2"),
        "{outcome:?}"
    );
}

#[test]
fn a_review_finds_the_person_who_has_the_name_whoever_holds_its_id() {
    for (name, own, other) in [
        ("Nguyễn Thị Hoà", "Nguyễn Thị Hòa", "Nguyễn Thị Hoa"),
        ("José García.", "José García", "Jose Garcia"),
        ("山 本", "山本", "杉本"),
        // The other was called this once.
        ("Jane Smith.", "Jane Smith", "Jane Doe"),
    ] {
        let plain = solstone_core_entity_matching::entity_slug(name);
        let numbered = format!("{plain}_2");
        for (own_id, other_id) in [(&plain, &numbered), (&numbered, &plain)] {
            for other_is_linked in [false, true] {
                let case = format!("{name} at {own_id}, {other_is_linked}");
                let temporary = tempfile::tempdir().unwrap();
                let root = temporary.path();
                create_test_facet(root, "work");
                for (id, saved) in [(own_id, own), (other_id, other)] {
                    write_identity(root, id, json!({"id": id, "name": saved, "type": "Person"}));
                }
                if other_is_linked {
                    write_link(root, "work", other_id, json!({"entity_id": other_id}));
                }
                let promotion = review_promotion(root, name).unwrap();
                assert_eq!(&promotion.attachment.entity_id, own_id, "{case}");
                assert_eq!(promotion.identity, None, "{case}");
                // The review is made again when that person changes meanwhile.
                let state = || {
                    crate::review_promotion_snapshot_typed(root, "work", Some("Person"), name)
                        .unwrap()
                };
                let before = state();
                let told = json!({"id": own_id, "name": own, "type": "Person", "aka": ["Kit"]});
                write_identity(root, own_id, told);
                assert_ne!(state(), before, "{case}");
                let attached =
                    crate::attach_or_reactivate_entity(root, "work", "Person", name, "note")
                        .unwrap();
                assert_eq!(
                    attached.relationship["entity_id"],
                    own_id.as_str(),
                    "{case}"
                );
            }
        }
    }
}

#[test]
fn a_review_leaves_a_name_that_may_be_someone_elses() {
    for (name, saved) in [
        // Which of the two is it?
        (
            "José García.",
            [("one", "José García"), ("two", "José García")],
        ),
        // Whoever holds the id may be them.
        (
            "José García",
            [("jose_garcia", "Jose Garcia"), ("ada", "Ada")],
        ),
    ] {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        for (id, saved) in saved {
            write_identity(root, id, json!({"id": id, "name": saved, "type": "Person"}));
        }
        assert_eq!(
            review_promotion(root, name).unwrap_err().kind(),
            Some(solstone_core_entity::ReviewOwnerConflictKind::NameMatchesMultiple),
            "{name}"
        );
        assert!(
            matches!(
                crate::attach_or_reactivate_entity(root, "work", "Person", name, "note"),
                Err(FacetEntityWriteError::EntityExists { .. })
            ),
            "{name}"
        );
        assert_eq!(fs::read_dir(root.join("entities")).unwrap().count(), 2);
    }
}

fn review_promotion(
    root: &Path,
    name: &str,
) -> Result<crate::PreparedReviewPromotion, solstone_core_entity::ReviewOwnerError> {
    crate::prepare_review_promotion(
        root,
        "work",
        "Person",
        name,
        "note",
        &[],
        false,
        &std::collections::BTreeMap::new(),
    )
}

#[test]
fn someone_saved_without_a_type_keeps_a_shorter_form_of_their_name_from_being_saved() {
    for identity in [
        json!({"id": "ada_b_wong", "name": "Ada B Wong"}),
        json!({"id": "ada_b_wong", "name": "Ada B Wong", "type": "Person"}),
    ] {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        create_test_facet(root, "work");
        write_identity(root, "ada_b_wong", identity);
        assert_ensure_declined_and_nothing_written(root, "Person", "Ada Wong");
    }
}
