// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What search and a connected agent still find of a person's notes once the
//! owner has deleted, merged, moved or put back that person, before the index
//! catches up and after.

use super::*;
use solstone_core_entity::{EncoderIdentity, EntityMergeOptions};
use solstone_core_facets::entity_trash::Entities;
use solstone_core_indexer_store::RetentionIndex;
use solstone_core_indexer_store::todo::drain_now;
use solstone_core_removals::{Action, Surface};

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn note(id: u64, text: &str) -> Value {
    json!({"id": id, "content": text, "observed_at": 1772658000000_i64 + i64::try_from(id).unwrap(),
        "source_day": "20260304"})
}

fn notes(root: &Path, facet: &str, folder: &str, rows: &[Value]) {
    let text: String = rows.iter().map(|row| format!("{row}\n")).collect();
    put(
        root,
        &format!("facets/{facet}/entities/{folder}/observations.jsonl"),
        &text,
    );
}

fn link(root: &Path, facet: &str, folder: &str, value: Value) {
    put(
        root,
        &format!("facets/{facet}/entities/{folder}/entity.json"),
        &value.to_string(),
    );
}

/// Bob, noted in alpha and beta. Robert, noted in alpha. Carol, whose note in
/// alpha is about Bob. Ann, noted in alpha. Dana, whose folder in alpha has an
/// older name. Quinn, whose notes no link claims.
fn people() -> tempfile::TempDir {
    let journal = tempfile::Builder::new()
        .prefix("removed-person-")
        .tempdir_in(crate::test_scratch())
        .unwrap();
    let root = journal.path();
    setup_facets(root);
    for (id, name) in [
        ("bob", "Bob Smith"),
        ("robert", "Robert Smith"),
        ("carol", "Carol Diaz"),
        ("ann", "Ann Lee"),
        ("dana", "Dana Ruiz"),
    ] {
        put(
            root,
            &format!("entities/{id}/entity.json"),
            &json!({"id": id, "name": name, "type": "Person", "aka": [], "emails": []}).to_string(),
        );
    }
    for (facet, folder, id, word) in [
        ("alpha", "bob", "bob", "bobalphaneedle"),
        ("beta", "bob", "bob", "bobbetaneedle"),
        ("alpha", "robert", "robert", "robertneedle"),
        ("alpha", "ann", "ann", "annneedle"),
        ("alpha", "dana_old", "dana", "dananeedle"),
    ] {
        link(root, facet, folder, json!({"entity_id": id}));
        notes(root, facet, folder, &[note(1, word)]);
    }
    link(root, "alpha", "carol", json!({"entity_id": "carol"}));
    let mut about_bob = note(1, "carolneedle");
    about_bob["relation"] = json!({"kind": "knows", "target_entity_id": "bob"});
    notes(root, "alpha", "carol", &[about_bob]);
    notes(root, "alpha", "quinn", &[note(1, "orphanneedle")]);
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    grant_whole_journal(root);
    for word in ["bobalphaneedle", "bobbetaneedle"]
        .iter()
        .chain(&BYSTANDERS)
    {
        assert_eq!(found(&journal, word), (1, 1), "{word}");
    }
    journal
}

/// Notes no removal of Bob may take out of search.
const BYSTANDERS: [&str; 5] = [
    "robertneedle",
    "carolneedle",
    "annneedle",
    "dananeedle",
    "orphanneedle",
];

fn assert_bystanders_stay(journal: &tempfile::TempDir) {
    for word in BYSTANDERS {
        assert_eq!(found(journal, word), (1, 1), "{word}");
    }
}

/// How often the owner's search counts `word`, and the agent's search lists it.
fn found(journal: &tempfile::TempDir, word: &str) -> (usize, usize) {
    use solstone_core_indexer_query::{Order, OwnerBoundary, SearchRequest, search_counts};
    let owner = search_counts(
        journal.path(),
        OwnerBoundary,
        &SearchRequest::new(word, Order::Relevance),
        jiff::civil::date(2026, 3, 8),
    )
    .unwrap();
    (
        usize::try_from(owner.total).unwrap(),
        activity_hits_for(journal, word).len(),
    )
}

/// The index's own entries under a path, whatever search shows of them.
fn stored(root: &Path, table: &str, rel: &str) -> i64 {
    solstone_core_indexer_store::db::open_index(root)
        .unwrap()
        .query_row(
            &format!("SELECT count(*) FROM {table} WHERE path=?1"),
            params![rel],
            |row| row.get(0),
        )
        .unwrap()
}

fn trash(root: &Path, id: &str) -> String {
    let index = RetentionIndex::new(root);
    Entities::new(&index)
        .trash(root, id, Action::EntityDelete, Surface::Cli)
        .unwrap()
        .id
}

fn recover(root: &Path, item: &str) {
    let index = RetentionIndex::new(root);
    solstone_core_trash::attach(
        root,
        &[&Entities::new(&index)],
        item,
        Action::Recover,
        Surface::Cli,
    )
    .unwrap();
}

fn merge_bob_into_robert(root: &Path) {
    solstone_core_entity::commit_entity_merge(
        root,
        "bob",
        "robert",
        EntityMergeOptions::default(),
        &EncoderIdentity {
            id: "test-encoder".to_owned(),
            sha256: "0".repeat(64),
            width: 256,
        },
    )
    .unwrap();
}

#[test]
fn a_trashed_persons_notes_are_out_before_the_index_catches_up() {
    let journal = people();
    trash(journal.path(), "bob");
    for word in ["bobalphaneedle", "bobbetaneedle"] {
        assert_eq!(found(&journal, word), (0, 0), "{word}");
    }
    assert_bystanders_stay(&journal);
}

#[test]
fn a_trashed_persons_note_cant_be_fetched_by_an_earlier_reference() {
    let journal = people();
    let reference = activity_hits_for(&journal, "bobalphaneedle")[0]["reference"].clone();
    let fetch = || probe(&journal, "fetch", json!({"reference": reference}));
    let read = fetch().unwrap();
    assert!(read.to_string().contains("bobalphaneedle"), "{read}");
    trash(journal.path(), "bob");
    assert_eq!(fetch(), Err(McpProbeError::Unavailable));
}

#[test]
fn a_trashed_persons_notes_leave_the_index_and_come_back_with_them() {
    let journal = people();
    let root = journal.path();
    let item = trash(root, "bob");
    drain_now(root).unwrap();
    for (facet, word) in [("alpha", "bobalphaneedle"), ("beta", "bobbetaneedle")] {
        let rel = format!("facets/{facet}/entities/bob/observations.jsonl");
        assert_eq!(stored(root, "chunks", &rel), 0, "{rel}");
        assert_eq!(found(&journal, word), (0, 0), "{word}");
    }
    assert_bystanders_stay(&journal);
    recover(root, &item);
    drain_now(root).unwrap();
    for word in ["bobalphaneedle", "bobbetaneedle"] {
        assert_eq!(found(&journal, word), (1, 1), "{word}");
    }
    assert_bystanders_stay(&journal);
}

#[test]
fn a_person_put_back_before_the_index_caught_up_is_found_again() {
    let journal = people();
    let root = journal.path();
    let item = trash(root, "bob");
    recover(root, &item);
    for drained in [false, true] {
        if drained {
            drain_now(root).unwrap();
        }
        for word in ["bobalphaneedle", "bobbetaneedle"] {
            assert_eq!(found(&journal, word), (1, 1), "{word}, drained {drained}");
        }
    }
    assert_bystanders_stay(&journal);
}

#[test]
fn a_merged_persons_notes_are_found_once_under_the_survivor_with_no_scan() {
    let journal = people();
    let root = journal.path();
    merge_bob_into_robert(root);
    drain_now(root).unwrap();
    let mut wrong = Vec::new();
    for (facet, survivors) in [("alpha", 2), ("beta", 1)] {
        for (folder, expected) in [("bob", 0), ("robert", survivors)] {
            let rel = format!("facets/{facet}/entities/{folder}/observations.jsonl");
            let rows = stored(root, "chunks", &rel);
            if rows != expected {
                wrong.push(format!("{rel}: {rows} entries, not {expected}"));
            }
        }
        let rel = format!("facets/{facet}/entities/bob/observations.jsonl");
        for table in ["files", "edges", "edge_files"] {
            let rows = stored(root, table, &rel);
            if rows != 0 {
                wrong.push(format!("{rel}: {rows} left in {table}"));
            }
        }
    }
    for word in ["bobalphaneedle", "bobbetaneedle"] {
        let times = found(&journal, word);
        if times != (1, 1) {
            wrong.push(format!("{word}: found {times:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_bystanders_stay(&journal);
}

/// A move can leave a link behind that keeps the person out of the first facet.
#[test]
fn notes_moved_away_from_a_detached_link_are_out_of_the_first_facet_at_once() {
    use solstone_core_facets::{FacetEntityMoveOptions, move_facet_entity_with_options};
    let journal = people();
    let root = journal.path();
    // This agent may read alpha only.
    PermissionStore::open(root)
        .set_permission(
            CONNECTION,
            ReadPermission {
                scope: ReadScope::Facets {
                    ids: vec![FACET_A.to_owned()],
                },
                ..ReadPermission::default_whole_journal()
            },
        )
        .unwrap();
    assert_eq!(activity_hits_for(&journal, "bobalphaneedle").len(), 1);
    move_facet_entity_with_options(
        root,
        "alpha",
        "beta",
        FacetEntityMoveOptions {
            entity_id: Some("bob"),
            entity_name: None,
            merge: true,
            leave_detached: true,
            reactivate_destination: false,
        },
    )
    .unwrap();
    for drained in [false, true] {
        if drained {
            drain_now(root).unwrap();
        }
        assert_eq!(
            activity_hits_for(&journal, "bobalphaneedle").len(),
            0,
            "drained {drained}"
        );
        assert_eq!(activity_hits_for(&journal, "annneedle").len(), 1);
    }
    assert_eq!(found(&journal, "bobalphaneedle"), (1, 0));
}

#[test]
fn keeping_a_person_out_of_one_facet_leaves_every_note_found() {
    let journal = people();
    let root = journal.path();
    solstone_core_facets::set_facet_entity_link_detached(root, "beta", "bob", true, None).unwrap();
    for drained in [false, true] {
        if drained {
            drain_now(root).unwrap();
        }
        for word in ["bobalphaneedle", "bobbetaneedle"] {
            assert_eq!(found(&journal, word), (1, 1), "{word}, drained {drained}");
        }
        assert_bystanders_stay(&journal);
    }
}

#[test]
fn notes_behind_a_link_that_cant_be_read_are_out() {
    let journal = people();
    let root = journal.path();
    let file = root.join("facets/alpha/entities/bob/entity.json");
    let whole = fs::read(&file).unwrap();
    fs::write(&file, "{ damaged").unwrap();
    assert_eq!(found(&journal, "bobalphaneedle"), (0, 0), "damaged");
    assert_eq!(found(&journal, "bobbetaneedle"), (1, 1));
    fs::write(&file, whole).unwrap();
    assert_eq!(found(&journal, "bobalphaneedle"), (1, 1), "whole again");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let folder = root.join("facets/alpha/entities/bob");
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).unwrap();
        assert!(
            fs::read_dir(&folder).is_err(),
            "run this as an ordinary user"
        );
        let closed = found(&journal, "bobalphaneedle");
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(closed, (0, 0), "a folder that can't be opened");
    }
    assert_bystanders_stay(&journal);
}

/// Notes written under a person's name before they were linked join them when
/// they are, in the folder named by their id.
#[test]
fn notes_a_new_link_takes_in_are_found_with_no_scan() {
    let journal = people();
    let root = journal.path();
    notes(root, "beta", "dana_ruiz", &[note(1, "nameneedle")]);
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    assert_eq!(found(&journal, "nameneedle"), (1, 1));
    solstone_core_facets::attach_or_reactivate_entity_for_owner(
        root,
        "beta",
        "Person",
        "Dana Ruiz",
        "",
    )
    .unwrap();
    assert!(
        root.join("facets/beta/entities/dana/observations.jsonl")
            .is_file(),
        "the notes moved"
    );
    drain_now(root).unwrap();
    assert_eq!(found(&journal, "nameneedle"), (1, 1));
}

/// The nightly repair moves notes in a folder with an older name into the
/// folder named by the person's id.
#[test]
fn notes_the_link_repair_moves_are_found_with_no_scan() {
    let journal = people();
    let root = journal.path();
    solstone_core_facets::self_heal_facet_links(root).unwrap();
    assert!(
        root.join("facets/alpha/entities/dana/observations.jsonl")
            .is_file(),
        "the notes moved"
    );
    drain_now(root).unwrap();
    assert_eq!(found(&journal, "dananeedle"), (1, 1));
}

/// A stopped facet merge leaves a copy of the facet behind, and a merge of two
/// people changes the links in it too.
#[test]
fn a_merge_adds_nothing_from_what_a_stopped_facet_merge_left() {
    let journal = people();
    let root = journal.path();
    let scratch = ".facet-merge-a.source";
    put(
        root,
        &format!("facets/{scratch}/facet.json"),
        &json!({"id": FACET_B, "title": "Beta", "description": "Beta details"}).to_string(),
    );
    link(root, scratch, "bob", json!({"entity_id": "bob"}));
    notes(root, scratch, "bob", &[note(1, "scratchneedle")]);
    merge_bob_into_robert(root);
    assert!(
        root.join(format!(
            "facets/{scratch}/entities/robert/observations.jsonl"
        ))
        .is_file(),
        "the merge changed the copy"
    );
    drain_now(root).unwrap();
    let rel = format!("facets/{scratch}/entities/robert/observations.jsonl");
    assert_eq!(stored(root, "chunks", &rel), 0);
    assert_eq!(found(&journal, "scratchneedle"), (0, 0));
    assert_eq!(found(&journal, "bobbetaneedle"), (1, 1));
}
