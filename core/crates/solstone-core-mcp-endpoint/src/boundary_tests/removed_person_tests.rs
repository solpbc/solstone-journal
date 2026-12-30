// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What search and a connected agent still find of a person's notes once the
//! owner has deleted, merged, moved or put back that person, before the index
//! catches up and after.

use super::*;
use solstone_core_indexer_store::todo::drain_now;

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
