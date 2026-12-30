// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What search finds of a person's notes once a merge that stopped part way is
//! settled, whether it is put back or finished.

use std::{fs, path::Path};

use serde_json::{Value, json};
use solstone_core_entity::{EncoderIdentity, EntityMergeOptions};
use solstone_core_facets::entity_trash::Entities;
use solstone_core_indexer_store::{RetentionIndex, scan::scan_journal, todo::drain_now};
use solstone_core_removals::{Action, Surface};

fn put(root: &Path, rel: &str, value: &Value) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("{value}\n")).unwrap();
}

/// Bob, noted in alpha and beta. Robert, noted in alpha. Carol, whose note in
/// alpha is about Bob. Ann, noted in alpha. Dana, whose folder in alpha has an
/// older name. Quinn, whose notes no link claims.
fn people() -> tempfile::TempDir {
    let journal = tempfile::tempdir().unwrap();
    let root = journal.path();
    for (facet, id, title) in [
        ("alpha", "123e4567-e89b-42d3-a456-426614174000", "Alpha"),
        ("beta", "123e4567-e89b-42d3-a456-426614174001", "Beta"),
    ] {
        put(
            root,
            &format!("facets/{facet}/facet.json"),
            &json!({"id": id, "title": title, "description": format!("{title} details")}),
        );
    }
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
            &json!({"id": id, "name": name, "type": "Person", "aka": [], "emails": []}),
        );
    }
    for (facet, folder, id, word) in [
        ("alpha", "bob", Some("bob"), "bobalphaneedle"),
        ("beta", "bob", Some("bob"), "bobbetaneedle"),
        ("alpha", "robert", Some("robert"), "robertneedle"),
        ("alpha", "carol", Some("carol"), "carolneedle"),
        ("alpha", "ann", Some("ann"), "annneedle"),
        ("alpha", "dana_old", Some("dana"), "dananeedle"),
        ("alpha", "quinn", None, "orphanneedle"),
    ] {
        let dir = format!("facets/{facet}/entities/{folder}");
        if let Some(id) = id {
            put(
                root,
                &format!("{dir}/entity.json"),
                &json!({"entity_id": id}),
            );
        }
        let mut note = json!({"id": 1, "content": word, "observed_at": 1772658000001_i64,
            "source_day": "20260304"});
        if folder == "carol" {
            note["relation"] = json!({"kind": "knows", "target_entity_id": "bob"});
        }
        put(root, &format!("{dir}/observations.jsonl"), &note);
    }
    scan_journal(root, true).unwrap();
    for word in ["bobalphaneedle", "bobbetaneedle"]
        .iter()
        .chain(&BYSTANDERS)
    {
        assert_eq!(found(root, word), 1, "{word}");
    }
    journal
}

/// Notes no merge of Bob may take out of search.
const BYSTANDERS: [&str; 5] = [
    "robertneedle",
    "carolneedle",
    "annneedle",
    "dananeedle",
    "orphanneedle",
];

/// How often the owner's search counts `word`.
fn found(root: &Path, word: &str) -> usize {
    use solstone_core_indexer_query::{Order, OwnerBoundary, SearchRequest, search_counts};
    let counts = search_counts(
        root,
        OwnerBoundary,
        &SearchRequest::new(word, Order::Relevance),
        jiff::civil::date(2026, 3, 8),
    )
    .unwrap();
    usize::try_from(counts.total).unwrap()
}

/// The index's own entries under a path, whatever search shows of them.
fn stored(root: &Path, rel: &str) -> i64 {
    solstone_core_indexer_store::db::open_index(root)
        .unwrap()
        .query_row("SELECT count(*) FROM chunks WHERE path=?1", [rel], |row| {
            row.get(0)
        })
        .unwrap()
}

/// Forget what earlier steps queued, so that only what comes next can count.
fn empty_queue(root: &Path) {
    let _ = fs::remove_dir_all(root.join("indexer/todo"));
    let status = solstone_core_indexer_store::todo::inspect(root).unwrap();
    assert_eq!(status.keys, Vec::<String>::new());
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let into = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &into);
        } else {
            fs::copy(entry.path(), into).unwrap();
        }
    }
}

/// The journal as it is when a merge of Bob into Robert stops after `phase`.
fn stopped_merge(phase: &'static str) -> tempfile::TempDir {
    let journal = people();
    let stopped = tempfile::tempdir().unwrap();
    let (from, to) = (journal.path().to_path_buf(), stopped.path().to_path_buf());
    solstone_core_entity::commit_entity_merge_with_injector_for_test(
        journal.path(),
        "bob",
        "robert",
        EntityMergeOptions::default(),
        &EncoderIdentity {
            id: "test-encoder".to_owned(),
            sha256: "0".repeat(64),
            width: 256,
        },
        Some(&move |reached, _| {
            if reached == phase {
                copy_tree(&from, &to);
            }
            false
        }),
    )
    .unwrap();
    assert!(solstone_core_entity::entity_merge_recovery_pending(
        stopped.path()
    ));
    stopped
}

/// A merge that stopped is put back later, and the index can have read the
/// half-merged journal in between.
#[test]
fn a_stopped_merge_put_back_after_a_scan_is_found_as_it_was() {
    let journal = stopped_merge("cleanup");
    let root = journal.path();
    scan_journal(root, true).unwrap();
    empty_queue(root);
    solstone_core_entity::recover_interrupted_entity_merge(root).unwrap();
    assert!(
        root.join("facets/alpha/entities/bob/observations.jsonl")
            .is_file(),
        "put back"
    );
    drain_now(root).unwrap();
    let mut wrong = Vec::new();
    for (rel, expected) in [
        ("facets/alpha/entities/bob/observations.jsonl", 1),
        ("facets/beta/entities/bob/observations.jsonl", 1),
        ("facets/alpha/entities/robert/observations.jsonl", 1),
        ("facets/beta/entities/robert/observations.jsonl", 0),
    ] {
        let rows = stored(root, rel);
        if rows != expected {
            wrong.push(format!("{rel}: {rows} entries, not {expected}"));
        }
    }
    // Bob's own entry in entity search, one for each facet.
    if stored(root, "entity_search:bob") == 0 {
        wrong.push("entity_search:bob: gone".to_owned());
    }
    for word in ["bobalphaneedle", "bobbetaneedle"]
        .iter()
        .chain(&BYSTANDERS)
    {
        let times = found(root, word);
        if times != 1 {
            wrong.push(format!("{word}: found {times} times"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A merge that stopped once it was saved is finished before the next delete,
/// even when part of its record can't be read.
#[test]
fn a_damaged_record_of_a_saved_merge_doesnt_stop_the_next_delete() {
    let journal = stopped_merge("discovery cache");
    let root = journal.path();
    empty_queue(root);
    let record = fs::read_dir(root.join("health/entity-merge-recovery"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            let saved: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
            saved["path"] == "facets/alpha/entities/bob"
        })
        .unwrap();
    fs::write(record, "{ damaged").unwrap();
    Entities::new(&RetentionIndex::new(root))
        .trash(root, "ann", Action::EntityDelete, Surface::Cli)
        .unwrap();
    assert!(!solstone_core_entity::entity_merge_recovery_pending(root));
    drain_now(root).unwrap();
    // What the rest of the record names was queued.
    let rel = "facets/beta/entities/bob/observations.jsonl";
    assert_eq!(stored(root, rel), 0);
    assert_eq!(found(root, "bobbetaneedle"), 1);
    assert_eq!(found(root, "annneedle"), 0);
}
