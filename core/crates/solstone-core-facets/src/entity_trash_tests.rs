// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "test code"
)]

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use solstone_core_entity::{AmbiguityChoiceEntity, AmbiguityChoiceRequest, AmbiguityObservation};
use solstone_core_journal_io::MalformedPolicy;
use solstone_core_removals::{Action, Event, Surface, Unit};
use solstone_core_retention::notify::{IndexNotify, NotifyError, PruneCounts};
use solstone_core_retention::receipt::RemovedPath;
use solstone_core_trash::{Change, Chosen, Hold, Item, Kind, SetResult, State, TrashError};

use super::*;

/// What search was told.
#[derive(Default)]
struct Told {
    removed: RefCell<Vec<String>>,
    returned: RefCell<Vec<String>>,
}

impl IndexNotify for Told {
    fn paths_removed(&self, removed: &[RemovedPath]) -> Result<PruneCounts, NotifyError> {
        self.removed
            .borrow_mut()
            .extend(removed.iter().map(|path| path.as_str().to_owned()));
        Ok(PruneCounts::default())
    }

    fn paths_returned(&self, returned: &[String]) -> Result<(), NotifyError> {
        self.returned.borrow_mut().extend(returned.iter().cloned());
        Ok(())
    }
}

struct Journal(tempfile::TempDir);

impl Journal {
    fn new() -> Self {
        let journal = Self(tempfile::TempDir::new().unwrap());
        for facet in ["work", "home"] {
            journal.facet(facet);
        }
        journal
    }

    fn root(&self) -> &Path {
        self.0.path()
    }

    fn facet(&self, name: &str) {
        crate::create_facet(self.root(), name, name, "", "blue", "💼", None).unwrap();
    }

    fn person(&self, id: &str, name: &str) {
        self.entity_in(id, id, name);
    }

    fn entity_in(&self, dir: &str, id: &str, name: &str) {
        let path = self.root().join("entities").join(dir);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("entity.json"),
            json!({"id": id, "name": name, "type": "Person", "created_at": "2026-01-01T00:00:00Z"})
                .to_string(),
        )
        .unwrap();
        fs::write(path.join("voiceprints.npz"), b"voice").unwrap();
    }

    fn link(&self, facet: &str, folder: &str, id: &str) {
        let path = self
            .root()
            .join("facets")
            .join(facet)
            .join("entities")
            .join(folder);
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("entity.json"),
            json!({"entity_id": id}).to_string(),
        )
        .unwrap();
        fs::write(
            path.join("observations.jsonl"),
            format!("{{\"content\":\"a note about {id}\"}}\n"),
        )
        .unwrap();
    }

    /// Every file under `entities/` and `facets/`, by path.
    fn tree(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            let Ok(listing) = fs::read_dir(dir) else {
                return;
            };
            for entry in listing.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(root, &path, out);
                } else {
                    let rel = path
                        .strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    // Lock files come and go with every write.
                    if !rel.ends_with(".lock") {
                        out.insert(rel, fs::read(&path).unwrap());
                    }
                }
            }
        }
        let mut out = BTreeMap::new();
        for top in ["entities", "facets"] {
            walk(self.root(), &self.root().join(top), &mut out);
        }
        // The record of kept ids only grows, and ambiguity rows are compared
        // by field.
        out.retain(|rel, _| {
            !rel.starts_with("entities/retired.json") && rel != "entities/ambiguities.jsonl"
        });
        out
    }

    fn retired(&self) -> Value {
        serde_json::from_slice(&fs::read(self.root().join("entities/retired.json")).unwrap())
            .unwrap()
    }

    fn events(&self) -> Vec<Event> {
        let mut entries = solstone_core_removals::history(self.root(), 100)
            .unwrap()
            .entries;
        entries.reverse();
        entries
            .into_iter()
            .filter(|entry| entry.unit == Unit::Entity)
            .map(|entry| entry.event)
            .collect::<Vec<_>>()
            .pipe_sorted()
    }

    fn observe(&self, query: &str, candidates: &[&str]) {
        solstone_core_entity::record_ambiguity_observation(
            self.root(),
            &AmbiguityObservation {
                scope: json!({"kind": "journal"}),
                query: query.to_owned(),
                normalized_query: query.to_owned(),
                observed_tier: 5,
                ranked_candidates: candidates
                    .iter()
                    .map(|id| json!({"id": id, "name": id, "tier": 5, "score": 1.0}))
                    .collect(),
                origin: json!({"lane": "segment", "day": "20260805", "segment_id": query}),
            },
        )
        .unwrap();
    }

    fn choose(&self, query: &str, chosen: &str, candidates: &[&str]) {
        solstone_core_entity::record_ambiguity_choice(
            self.root(),
            &AmbiguityChoiceRequest {
                scope: json!({"kind": "journal"}),
                query: query.to_owned(),
                entity_id: chosen.to_owned(),
                origin: None,
            },
            &candidates
                .iter()
                .map(|id| AmbiguityChoiceEntity {
                    id: (*id).to_owned(),
                    blocked: false,
                })
                .collect::<Vec<_>>(),
        )
        .unwrap();
    }

    /// The row for `query`: its candidates, in order, and what it resolves to.
    fn row(&self, query: &str) -> (Vec<String>, Option<String>) {
        let rows =
            solstone_core_entity::read_ambiguities(self.root(), MalformedPolicy::Raise).unwrap();
        let row = rows
            .iter()
            .find(|row| row["normalized_query"] == query)
            .unwrap();
        (
            row["ranked_candidates"]
                .as_array()
                .unwrap()
                .iter()
                .map(|candidate| candidate["id"].as_str().unwrap().to_owned())
                .collect(),
            row["resolved_entity_id"].as_str().map(str::to_owned),
        )
    }
}

fn trash(journal: &Journal, told: &Told, id: &str) -> Result<Item, TrashError> {
    Entities::new(told).trash(journal.root(), id, Action::EntityDelete, Surface::Cli)
}

/// What deleting each of `ids` takes, as `kind` chooses it.
fn choose(kind: &Entities<'_>, journal: &Journal, ids: &[&str]) -> Vec<Chosen> {
    let ids: Vec<ChosenEntity<'_>> = ids.iter().map(|id| (*id).into()).collect();
    kind.choose(journal.root(), &ids)
        .into_iter()
        .map(|chosen| chosen.unwrap())
        .collect()
}

fn recover(journal: &Journal, told: &Told, item: &str) -> Result<Item, TrashError> {
    solstone_core_trash::attach(
        journal.root(),
        &[&Entities::new(told)],
        item,
        Action::Recover,
        Surface::Cli,
    )
}

fn erase(journal: &Journal, item: &str) {
    let told = Told::default();
    let (entities, facets) = (Entities::new(&told), crate::facet_trash::Facets::new(&told));
    solstone_core_trash::erase(
        journal.root(),
        &[&entities, &facets],
        item,
        Action::Erase,
        Surface::Cli,
    )
    .unwrap();
}

/// Bob, linked in two facets, and Ann.
fn bob_and_ann() -> Journal {
    let journal = Journal::new();
    journal.person("bob", "Bob");
    journal.person("ann", "Ann");
    journal.link("work", "bob", "bob");
    journal.link("home", "bob", "bob");
    journal.link("work", "ann", "ann");
    journal
}

#[test]
fn an_entity_goes_to_the_trash_with_its_links_and_comes_back_exactly() {
    let journal = bob_and_ann();
    let told = Told::default();
    let before = journal.tree();

    let item = trash(&journal, &told, "bob").unwrap();
    assert_eq!(item.unit, Unit::Entity);
    assert_eq!(item.label.as_deref(), Some("Bob"));
    let paths: BTreeSet<&str> = item.paths.iter().map(String::as_str).collect();
    assert_eq!(
        paths,
        BTreeSet::from([
            "entities/bob",
            "facets/home/entities/bob",
            "facets/work/entities/bob"
        ])
    );
    assert!(!journal.root().join("entities/bob").exists());
    assert!(!journal.root().join("facets/work/entities/bob").exists());
    assert!(journal.root().join("facets/work/entities/ann").exists());
    assert!(
        !solstone_core_entity::read_identity_map(journal.root())
            .unwrap()
            .resolved
            .contains_key("bob")
    );
    assert!(
        told.removed
            .borrow()
            .contains(&"entities/bob/voiceprints.npz".to_owned())
    );
    // The id is kept, with its folder and never its name.
    let entry = &journal.retired()["ids"]["bob"];
    assert_eq!(entry["state"], "deleted");
    assert_eq!(entry["dir"], "bob");
    assert!(entry.get("name").is_none());

    recover(&journal, &told, &item.id).unwrap();
    assert_eq!(journal.tree(), before);
    assert!(
        told.returned
            .borrow()
            .contains(&"facets/home/entities/bob/observations.jsonl".to_owned())
    );
    assert_eq!(
        solstone_core_entity::read_identity_map(journal.root())
            .unwrap()
            .resolved
            .get("bob"),
        Some(&"bob".to_owned())
    );
    // A recovered entity is live: it can be changed as any other.
    solstone_core_entity::save_entity_identity(
        journal.root(),
        "bob",
        &json!({"id": "bob", "name": "Bob", "type": "Person", "aka": ["Bobby"]}),
        None,
    )
    .unwrap();

    let again = trash(&journal, &told, "bob").unwrap();
    erase(&journal, &again.id);
    assert!(!journal.root().join("entities/bob").exists());
    assert_eq!(
        journal.events(),
        vec![
            Event::Trashed,
            Event::Recovered,
            Event::Trashed,
            Event::Erased
        ]
        .pipe_sorted()
    );
    // After erase the record holds the id and its folder, and no name.
    let text = fs::read_to_string(journal.root().join("entities/retired.json")).unwrap();
    assert!(!text.contains("Bob"), "{text}");
}

/// The entity kind, with its first detach's references failing as a stop
/// right after the move would leave them.
struct StopsOnce<'a> {
    inner: Entities<'a>,
    stop: Cell<bool>,
}

impl Kind for StopsOnce<'_> {
    fn handles(&self, unit: &Unit) -> bool {
        self.inner.handles(unit)
    }
    fn hold<'h>(&'h self, journal: &Path, item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        self.inner.hold(journal, item)
    }
    fn present(&self, journal: &Path, path: &str) -> bool {
        self.inner.present(journal, path)
    }
    fn current_paths(&self, journal: &Path, unit: &Unit, chosen: &[String]) -> Option<Vec<String>> {
        self.inner.current_paths(journal, unit, chosen)
    }
    fn returns(&self, journal: &Path, item: &Item, path: &str) -> bool {
        self.inner.returns(journal, item, path)
    }
    fn references(
        &self,
        journal: &Path,
        item: &Item,
        change: Change,
        files: &[String],
    ) -> Result<(), String> {
        if self.stop.replace(false) {
            return Err("stopped".to_owned());
        }
        self.inner.references(journal, item, change, files)
    }
}

#[test]
fn a_detach_a_stop_interrupted_is_finished_by_the_sweep_and_recovers_exactly() {
    let journal = bob_and_ann();
    let told = Told::default();
    journal.observe("robert", &["ann", "bob"]);
    journal.choose("robert", "bob", &["ann", "bob"]);
    let before = journal.tree();
    let rows_before =
        solstone_core_entity::read_ambiguities(journal.root(), MalformedPolicy::Raise).unwrap();
    let stops = StopsOnce {
        inner: Entities::new(&told),
        stop: Cell::new(true),
    };
    let chosen = choose(&stops.inner, &journal, &["bob"]).remove(0);
    let error = solstone_core_trash::detach_labelled(
        journal.root(),
        &stops,
        Unit::Entity,
        Action::EntityDelete,
        Surface::Cli,
        chosen.paths,
        chosen.label,
    )
    .unwrap_err();
    let TrashError::Unfinished(id) = error else {
        panic!("{error:?}");
    };
    assert_eq!(
        solstone_core_trash::item(journal.root(), &id)
            .unwrap()
            .unwrap()
            .state,
        State::Detaching
    );

    let swept = solstone_core_trash::sweep(
        journal.root(),
        &[&Entities::new(&told)],
        jiff::Timestamp::now(),
    );
    assert_eq!(swept.resumed, 1, "{swept:?}");
    assert_eq!(journal.row("robert"), (vec!["ann".to_owned()], None));

    recover(&journal, &told, &id).unwrap();
    assert_eq!(journal.tree(), before);
    assert_eq!(
        solstone_core_entity::read_ambiguities(journal.root(), MalformedPolicy::Raise).unwrap(),
        rows_before
    );
    assert_eq!(
        journal.row("robert"),
        (
            vec!["ann".to_owned(), "bob".to_owned()],
            Some("bob".to_owned())
        )
    );
    assert_eq!(
        journal.events(),
        vec![Event::Trashed, Event::Recovered].pipe_sorted()
    );
}

#[test]
fn a_kept_id_with_no_other_trace_gives_a_new_entity_the_next_id_and_no_old_notes() {
    let journal = Journal::new();
    solstone_core_entity::record_deleted_entity(journal.root(), "bob", "bob").unwrap();
    // Notes written under old Bob's name, in a folder the delete didn't take.
    let orphan = journal.root().join("facets/work/entities/bob");
    fs::create_dir_all(&orphan).unwrap();
    fs::write(orphan.join("observations.jsonl"), "{\"content\":\"old\"}\n").unwrap();

    let created =
        crate::create_facet_entity_if_absent(journal.root(), "work", "Person", "Bob", "").unwrap();
    let crate::FacetEntityCreateOutcome::Created { entity_id, .. } = created else {
        panic!("{created:?}");
    };
    assert_eq!(entity_id, "bob_2");
    assert!(orphan.join("observations.jsonl").is_file());
    assert!(!orphan.join("entity.json").exists());
    assert!(
        !journal
            .root()
            .join("facets/work/entities/bob_2/observations.jsonl")
            .exists()
    );
}

#[test]
fn recovering_an_entity_leaves_the_new_one_of_its_name_beside_it() {
    let journal = bob_and_ann();
    let told = Told::default();
    let item = trash(&journal, &told, "bob").unwrap();
    let created =
        crate::attach_or_reactivate_entity_for_owner(journal.root(), "work", "Person", "Bob", "")
            .unwrap();
    assert_eq!(created.relationship["entity_id"], "bob_2");
    assert!(trash_view(journal.root(), &item, &LiveNames::default()).same_name);

    recover(&journal, &told, &item.id).unwrap();
    let map = solstone_core_entity::read_identity_map(journal.root()).unwrap();
    assert_eq!(map.resolved.get("bob"), Some(&"bob".to_owned()));
    assert_eq!(map.resolved.get("bob_2"), Some(&"bob_2".to_owned()));
    assert!(journal.root().join("facets/work/entities/bob").is_dir());
    assert!(journal.root().join("facets/work/entities/bob_2").is_dir());
}

#[test]
fn five_entities_in_one_set_each_hold_only_their_own() {
    let journal = Journal::new();
    let told = Told::default();
    let ids = ["ada", "bea", "cyd", "dov", "eli"];
    for id in ids {
        journal.person(id, id);
        journal.link("work", id, id);
    }
    journal.link("home", "ada", "ada");
    let kind = Entities::new(&told);
    let chosen = choose(&kind, &journal, &ids);
    let results = solstone_core_trash::detach_set(
        journal.root(),
        &[&kind],
        chosen,
        Action::EntityDelete,
        Surface::Cli,
        false,
    )
    .unwrap();
    assert_eq!(results.len(), 5);
    for (id, result) in ids.iter().zip(results) {
        let SetResult::Moved { item, erased } = result else {
            panic!("{id}: {result:?}");
        };
        assert!(!erased);
        let mut expected = vec![
            format!("entities/{id}"),
            format!("facets/work/entities/{id}"),
        ];
        if *id == "ada" {
            expected.push("facets/home/entities/ada".to_owned());
        }
        let mut paths = item.paths.clone();
        paths.sort();
        expected.sort();
        assert_eq!(paths, expected, "{id}");
    }
    assert!(
        solstone_core_entity::read_identity_map(journal.root())
            .unwrap()
            .resolved
            .is_empty()
    );
}

#[test]
fn an_ambiguity_comes_back_by_field_around_what_happened_meanwhile() {
    let journal = bob_and_ann();
    let told = Told::default();
    journal.person("cat", "Cat");
    // Resolved to Bob, then an observation of the same name during the trash.
    journal.observe("robert", &["ann", "bob"]);
    journal.choose("robert", "bob", &["ann", "bob"]);
    // Resolved to Bob, then the owner resolves it to someone else meanwhile.
    journal.observe("rob", &["ann", "bob", "cat"]);
    journal.choose("rob", "bob", &["ann", "bob", "cat"]);

    let item = trash(&journal, &told, "bob").unwrap();
    assert_eq!(journal.row("robert"), (vec!["ann".to_owned()], None));
    assert_eq!(
        journal.row("rob"),
        (vec!["ann".to_owned(), "cat".to_owned()], None)
    );
    journal.observe("robert", &["ann"]);
    journal.choose("rob", "cat", &["ann", "cat"]);

    recover(&journal, &told, &item.id).unwrap();
    assert_eq!(
        journal.row("robert"),
        (
            vec!["ann".to_owned(), "bob".to_owned()],
            Some("bob".to_owned())
        )
    );
    assert_eq!(
        journal.row("rob"),
        (
            vec!["ann".to_owned(), "cat".to_owned(), "bob".to_owned()],
            Some("cat".to_owned())
        )
    );
}

#[test]
fn two_entities_stripped_from_one_row_come_back_in_either_order() {
    for bob_first in [true, false] {
        let journal = bob_and_ann();
        let told = Told::default();
        journal.person("cat", "Cat");
        journal.observe("robert", &["ann", "bob", "cat"]);
        journal.choose("robert", "bob", &["ann", "bob", "cat"]);
        let bob = trash(&journal, &told, "bob").unwrap();
        let cat = trash(&journal, &told, "cat").unwrap();
        assert_eq!(journal.row("robert"), (vec!["ann".to_owned()], None));
        let order = if bob_first {
            [&bob, &cat]
        } else {
            [&cat, &bob]
        };
        for item in order {
            recover(&journal, &told, &item.id).unwrap();
        }
        let (mut candidates, resolved) = journal.row("robert");
        candidates.sort();
        assert_eq!(candidates, ["ann", "bob", "cat"], "bob first: {bob_first}");
        assert_eq!(resolved.as_deref(), Some("bob"), "bob first: {bob_first}");
    }
}

#[test]
fn an_erased_entity_whose_folder_differs_from_its_id_keeps_both_stepped_past() {
    let journal = Journal::new();
    let told = Told::default();
    journal.entity_in("bob_dir", "bob", "Bob");
    journal.link("work", "bob", "bob");
    let item = trash(&journal, &told, "bob").unwrap();
    erase(&journal, &item.id);
    let entry = &journal.retired()["ids"]["bob"];
    assert_eq!(entry["dir"], "bob_dir");
    assert!(entry.get("name").is_none());
    assert_eq!(
        solstone_core_entity::fresh_entity_id(journal.root(), "bob").unwrap(),
        "bob_2"
    );
    assert_eq!(
        solstone_core_entity::fresh_entity_id(journal.root(), "bob_dir").unwrap(),
        "bob_dir_2"
    );
}

/// A facet in the trash, as its own kind would hold it.
struct FacetStandIn;

struct NoHold;

impl Hold for NoHold {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

impl Kind for FacetStandIn {
    fn handles(&self, unit: &Unit) -> bool {
        matches!(unit, Unit::Facet)
    }
    fn hold<'h>(&'h self, _journal: &Path, _item: &Item) -> Result<Box<dyn Hold + 'h>, String> {
        Ok(Box::new(NoHold))
    }
    fn present(&self, journal: &Path, path: &str) -> bool {
        journal.join(path).join("facet.json").is_file()
    }
    fn references(&self, _: &Path, _: &Item, _: Change, _: &[String]) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn a_link_whose_facet_is_in_the_trash_waits_for_it_then_goes_once_it_is_erased() {
    let journal = bob_and_ann();
    let told = Told::default();
    let bob = trash(&journal, &told, "bob").unwrap();
    let facet = solstone_core_trash::detach_labelled(
        journal.root(),
        &FacetStandIn,
        Unit::Facet,
        Action::FacetDelete,
        Surface::Cli,
        vec!["facets/work".to_owned()],
        Some("Work".to_owned()),
    )
    .unwrap();

    let refused = recover(&journal, &told, &bob.id).unwrap_err();
    let TrashError::Held(words) = &refused else {
        panic!("{refused:?}");
    };
    let words: Value = serde_json::from_str(words).unwrap();
    assert_eq!(
        words,
        json!({"code": "waits_facets", "title": "Work", "others": 0})
    );
    assert_eq!(refusal_code(&refused), "waits_facets");
    // Refused before it started: still in the trash, and nothing moved.
    assert_eq!(
        solstone_core_trash::item(journal.root(), &bob.id)
            .unwrap()
            .unwrap()
            .state,
        State::Trashed
    );
    assert!(!journal.root().join("entities/bob").exists());

    erase(&journal, &facet.id);
    recover(&journal, &told, &bob.id).unwrap();
    assert!(journal.root().join("entities/bob/entity.json").is_file());
    assert!(journal.root().join("facets/home/entities/bob").is_dir());
    // The link to the facet that's gone went with the item, and didn't make
    // a facet folder holding only it.
    assert!(!journal.root().join("facets/work").exists());
    assert_eq!(
        journal.events(),
        vec![Event::Trashed, Event::Erased, Event::Recovered].pipe_sorted()
    );
}

#[test]
fn the_owner_and_a_damaged_record_are_refused_and_nothing_moves() {
    let journal = bob_and_ann();
    let told = Told::default();
    journal.entity_in("me", "me", "Me");
    let identity = journal.root().join("entities/me/entity.json");
    fs::write(
        &identity,
        json!({"id": "me", "name": "Me", "type": "Person", "is_principal": true}).to_string(),
    )
    .unwrap();
    let refused = trash(&journal, &told, "me").unwrap_err();
    assert_eq!(refusal_code(&refused), "principal");
    assert!(identity.is_file());
    assert!(!journal.root().join("entities/retired.json").exists());

    fs::write(journal.root().join("entities/retired.json"), "{not json").unwrap();
    let before = journal.tree();
    let refused = trash(&journal, &told, "bob").unwrap_err();
    assert_eq!(refusal_code(&refused), "record_damaged");
    assert_eq!(journal.tree(), before);

    fs::remove_file(journal.root().join("entities/retired.json")).unwrap();
    fs::write(
        journal.root().join("entities/ambiguities.jsonl"),
        "{not json\n",
    )
    .unwrap();
    let refused = trash(&journal, &told, "bob").unwrap_err();
    assert_eq!(refusal_code(&refused), "ambiguities_unreadable");
    assert_eq!(journal.tree(), before);
    fs::remove_file(journal.root().join("entities/ambiguities.jsonl")).unwrap();

    let missing = trash(&journal, &told, "nobody").unwrap_err();
    assert_eq!(refusal_code(&missing), "gone");
}

#[test]
fn a_recover_waits_while_another_entity_has_its_id() {
    let journal = bob_and_ann();
    let told = Told::default();
    let item = trash(&journal, &told, "bob").unwrap();
    // An entity from before the record, holding the id in another folder.
    journal.entity_in("bob_elsewhere", "bob", "Bob");
    let refused = recover(&journal, &told, &item.id).unwrap_err();
    assert_eq!(refusal_code(&refused), "taken");
}

#[test]
fn no_owner_creation_path_reaches_the_backstop_with_a_kept_id() {
    fn kept_bob() -> Journal {
        let journal = bob_and_ann();
        let told = Told::default();
        trash(&journal, &told, "bob").unwrap();
        journal
    }

    // Review promotion picks the next free id.
    let journal = kept_bob();
    let promotion = crate::prepare_review_promotion(
        journal.root(),
        "work",
        "Person",
        "Bob",
        "",
        &[],
        false,
        &BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(promotion.identity.unwrap().entity_id, "bob_2");

    // A connected source's create-if-absent.
    let journal = kept_bob();
    let created =
        crate::create_facet_entity_if_absent(journal.root(), "work", "Person", "Bob", "").unwrap();
    assert!(matches!(
        created,
        crate::FacetEntityCreateOutcome::Created { ref entity_id, .. } if entity_id == "bob_2"
    ));

    // The owner's own create, and a model's attach.
    for owner in [true, false] {
        let journal = kept_bob();
        let attached = if owner {
            crate::attach_or_reactivate_entity_for_owner(
                journal.root(),
                "work",
                "Person",
                "Bob",
                "",
            )
        } else {
            crate::attach_or_reactivate_entity(journal.root(), "work", "Person", "Bob", "")
        }
        .unwrap();
        assert_eq!(
            attached.relationship["entity_id"], "bob_2",
            "owner: {owner}"
        );
    }

    // The owner configured as Bob.
    let journal = kept_bob();
    fs::create_dir_all(journal.root().join("config")).unwrap();
    fs::write(
        journal.root().join("config/journal.json"),
        json!({"identity": {"name": "Bob"}}).to_string(),
    )
    .unwrap();
    assert_eq!(
        solstone_core_entity::ensure_configured_principal(journal.root()).unwrap(),
        Some("bob_2".to_owned())
    );

    // The backstop still stands for anything that tries.
    let journal = kept_bob();
    let refused = solstone_core_entity::save_entity_identity(
        journal.root(),
        "bob",
        &json!({"id": "bob", "name": "Bob", "type": "Person"}),
        None,
    )
    .unwrap_err();
    assert!(matches!(
        refused,
        solstone_core_entity::EntityWriteError::IdentityDeleted { .. }
    ));
}

#[test]
fn the_trash_view_and_preview_say_what_the_entity_holds() {
    let journal = bob_and_ann();
    let told = Told::default();
    assert_eq!(
        preview(journal.root(), "bob").unwrap(),
        EntityPreview {
            entity_type: Some("Person".to_owned()),
            facets: 2,
            voice: true,
            hidden: false,
        }
    );
    assert_eq!(
        refusal_code(&preview(journal.root(), "nobody").unwrap_err()),
        "gone"
    );
    let item = trash(&journal, &told, "bob").unwrap();
    assert_eq!(
        trash_view(journal.root(), &item, &LiveNames::default()),
        EntityTrashView {
            entity_type: Some("Person".to_owned()),
            facets: 2,
            same_name: false,
            hidden: false,
        }
    );
    journal.person("bobby", "BOB");
    assert!(trash_view(journal.root(), &item, &LiveNames::default()).same_name);
}

#[test]
fn a_set_reads_the_entities_and_links_once_to_choose_and_once_for_each_it_moves() {
    use solstone_core_entity::test_instrumentation as counters;

    let journal = Journal::new();
    let told = Told::default();
    let ids = ["ada", "bea", "cyd", "dov", "eli"];
    for id in &ids {
        journal.person(id, id);
    }
    // `a_ada` sorts before `ada` lexically so the test exercises own-named-first
    // link ordering; `eli` stays unlinked to exercise the absent-key branch.
    journal.link("work", "a_ada", "ada");
    journal.link("work", "ada", "ada");
    journal.link("home", "ada", "ada");
    for id in ["bea", "cyd", "dov"] {
        journal.link("work", id, id);
    }
    journal.person("fay", "fay");
    journal.link("work", "fay", "fay");
    journal.link("home", "fay", "fay");

    let fay_work = LinkDirs::for_facet(journal.root(), "work")
        .link_path("fay")
        .unwrap();
    let initial_links = 8;

    counters::reset_test_counters();
    let kind = Entities::new(&told);
    let chosen = choose(&kind, &journal, &ids);
    assert_eq!(counters::entities_dir_listing_count(), 1);
    assert_eq!(counters::total_relationship_read_count(), initial_links);
    assert_eq!(counters::relationship_read_count_for_path(&fay_work), 1);
    assert_eq!(
        chosen,
        ids.iter()
            .flat_map(|id| choose(&kind, &journal, &[id]))
            .collect::<Vec<_>>()
    );
    let ada_own = chosen[0]
        .paths
        .iter()
        .position(|path| path == "facets/work/entities/ada")
        .unwrap();
    let ada_other = chosen[0]
        .paths
        .iter()
        .position(|path| path == "facets/work/entities/a_ada")
        .unwrap();
    assert!(ada_own < ada_other, "{:?}", chosen[0].paths);

    counters::reset_test_counters();
    let results = solstone_core_trash::detach_set(
        journal.root(),
        &[&kind],
        chosen,
        Action::EntityDelete,
        Surface::Cli,
        false,
    )
    .unwrap();
    assert!(
        results
            .iter()
            .all(|result| matches!(result, SetResult::Moved { .. })),
        "{results:?}"
    );
    // Once under each entity's hold (none in unheld settle, none in held current_paths).
    assert_eq!(counters::entities_dir_listing_count(), ids.len());
    assert_eq!(
        counters::relationship_read_count_for_path(&fay_work),
        ids.len()
    );
    // Remaining links at each hold as earlier entities' links move out: 8 + 5 + 4 + 3 + 2.
    assert_eq!(counters::total_relationship_read_count(), 8 + 5 + 4 + 3 + 2);
    assert!(!journal.root().join("facets/work/entities/a_ada").exists());
    assert!(!journal.root().join("facets/home/entities/ada").exists());
    assert!(journal.root().join("facets/work/entities/fay").is_dir());
    assert!(journal.root().join("facets/home/entities/fay").is_dir());

    let live = solstone_core_entity::read_identity_map(journal.root())
        .unwrap()
        .resolved;
    assert_eq!(live.keys().collect::<Vec<_>>(), ["fay"]);
    assert!(
        !journal
            .root()
            .join("entities/.identity-map-cache.json")
            .exists()
    );
    assert!(queued(&journal).contains(&"@entity-search".to_owned()));
}

#[test]
fn choosing_reads_links_lazily_and_preserves_duplicates() {
    use solstone_core_entity::test_instrumentation as counters;

    let journal = Journal::new();
    let told = Told::default();
    let kind = Entities::new(&told);
    journal.person("ada", "Ada");
    journal.link("work", "ada", "ada");
    journal.link("home", "ada", "ada");
    journal.person("fay", "Fay");
    journal.link("work", "fay", "fay");

    counters::reset_test_counters();
    let dup = choose(&kind, &journal, &["ada", "ada"]);
    assert_eq!(counters::total_relationship_read_count(), 3);
    let single = choose(&kind, &journal, &["ada"]).remove(0);
    assert_eq!(dup, vec![single.clone(), single]);

    let bad = journal.root().join("facets/home/entities/bad");
    fs::create_dir_all(&bad).unwrap();
    fs::write(bad.join("entity.json"), b"{not json").unwrap();

    counters::reset_test_counters();
    assert!(kind.choose(journal.root(), &[]).is_empty());
    assert_eq!(counters::entities_dir_listing_count(), 0);
    assert_eq!(counters::total_relationship_read_count(), 0);

    let missing = kind.choose(journal.root(), &["nobody".into()]);
    assert_eq!(refusal_code(missing[0].as_ref().unwrap_err()), "gone");
    assert_eq!(counters::total_relationship_read_count(), 0);
}

#[test]
fn a_single_delete_reads_the_facet_links_once_to_choose_and_once_under_the_hold() {
    use solstone_core_entity::test_instrumentation as counters;

    let journal = bob_and_ann();
    let told = Told::default();
    let ann_work = LinkDirs::for_facet(journal.root(), "work")
        .link_path("ann")
        .unwrap();

    counters::reset_test_counters();
    trash(&journal, &told, "bob").unwrap();
    assert_eq!(counters::entities_dir_listing_count(), 2);
    // Three links total: once to choose, once under the hold (not again in current_paths).
    assert_eq!(counters::total_relationship_read_count(), 2 * 3);
    assert_eq!(counters::relationship_read_count_for_path(&ann_work), 2);
}

#[test]
fn an_unreadable_facet_link_fails_every_live_entity_in_a_set() {
    use solstone_core_entity::test_instrumentation as counters;

    let journal = bob_and_ann();
    let bad = journal.root().join("facets/home/entities/bad");
    fs::create_dir_all(&bad).unwrap();
    fs::write(bad.join("entity.json"), b"{not json").unwrap();
    let bad_link = LinkDirs::for_facet(journal.root(), "home")
        .link_path("bad")
        .unwrap();

    counters::reset_test_counters();
    let told = Told::default();
    let results = Entities::new(&told).choose(
        journal.root(),
        &["nobody".into(), "bob".into(), "ann".into()],
    );
    let codes: Vec<String> = results
        .iter()
        .map(|result| refusal_code(result.as_ref().unwrap_err()))
        .collect();
    assert_eq!(codes, ["gone", "link_unreadable", "link_unreadable"]);
    assert_eq!(counters::relationship_read_count_for_path(&bad_link), 1);

    let journal = bob_and_ann();
    let told = Told::default();
    let kind = Entities::new(&told);
    let chosen = choose(&kind, &journal, &["bob", "ann"]);
    let bad = journal.root().join("facets/home/entities/bad");
    fs::create_dir_all(&bad).unwrap();
    fs::write(bad.join("entity.json"), b"{not json").unwrap();
    let bad_link = LinkDirs::for_facet(journal.root(), "home")
        .link_path("bad")
        .unwrap();

    counters::reset_test_counters();
    let results = solstone_core_trash::detach_set(
        journal.root(),
        &[&kind],
        chosen,
        Action::EntityDelete,
        Surface::Cli,
        false,
    )
    .unwrap();
    assert_eq!(results.len(), 2);
    for result in &results {
        let SetResult::Refused(error @ TrashError::Held(_)) = result else {
            panic!("expected Held(link_unreadable), got {result:?}");
        };
        assert_eq!(refusal_code(error), "link_unreadable");
    }
    assert_eq!(counters::relationship_read_count_for_path(&bad_link), 2);
    assert!(journal.root().join("entities/bob/entity.json").is_file());
    assert!(journal.root().join("entities/ann/entity.json").is_file());
    assert!(!journal.root().join("entities/retired.json").exists());
}

#[test]
fn a_folder_that_holds_someone_else_by_the_time_it_is_moved_stays() {
    let journal = Journal::new();
    let told = Told::default();
    journal.person("ada", "Ada");
    let kind = Entities::new(&told);
    let chosen = choose(&kind, &journal, &["ada"]);
    // The folder is live, under the id it holds now.
    journal.entity_in("ada", "bea", "Bea");
    let before = journal.tree();
    let results = solstone_core_trash::detach_set(
        journal.root(),
        &[&kind],
        chosen,
        Action::EntityDelete,
        Surface::Cli,
        false,
    )
    .unwrap();
    match &results[0] {
        SetResult::Refused(error) => assert_eq!(refusal_code(error), "changed"),
        other => panic!("expected changed refusal, got {other:?}"),
    }
    assert_eq!(journal.tree(), before);
}

#[test]
fn a_set_refreshes_links_under_each_hold_and_resets_after_refused_or_gone_entries() {
    use solstone_core_entity::test_instrumentation as counters;

    let journal = Journal::new();
    let told = Told::default();
    journal.entity_in("me", "me", "Me");
    fs::write(
        journal.root().join("entities/me/entity.json"),
        json!({"id": "me", "name": "Me", "type": "Person", "is_principal": true}).to_string(),
    )
    .unwrap();
    journal.link("work", "me", "me");
    for id in ["lost_dir", "vanished_cyd", "ada", "bea", "fay"] {
        journal.person(id, id);
        journal.link("work", id, id);
    }

    let ids = ["me", "lost_dir", "vanished_cyd", "ada", "bea"];
    let kind = Entities::new(&told);
    let chosen = choose(&kind, &journal, &ids);

    // Mutate after choosing and before detach_set:
    // - `lost_dir` loses its id to `a_lost`;
    // - `vanished_cyd` leaves entities/ while its link stays on disk;
    // - `ada` gains a new link in `home`;
    // - `bea` loses its link in `work`.
    journal.entity_in("a_lost", "lost_dir", "Lost");
    fs::remove_dir_all(journal.root().join("entities/vanished_cyd")).unwrap();
    journal.link("home", "ada", "ada");
    fs::remove_dir_all(journal.root().join("facets/work/entities/bea")).unwrap();

    let fay_work = LinkDirs::for_facet(journal.root(), "work")
        .link_path("fay")
        .unwrap();

    counters::reset_test_counters();
    let results = solstone_core_trash::detach_set(
        journal.root(),
        &[&kind],
        chosen,
        Action::EntityDelete,
        Surface::Cli,
        false,
    )
    .unwrap();
    assert_eq!(results.len(), 5);
    match &results[0] {
        SetResult::Refused(error) => assert_eq!(refusal_code(error), "principal"),
        other => panic!("expected principal refusal, got {other:?}"),
    }
    match &results[1] {
        SetResult::Refused(error) => assert_eq!(refusal_code(error), "changed"),
        other => panic!("expected changed refusal, got {other:?}"),
    }
    assert!(
        matches!(results[2], SetResult::Refused(TrashError::Missing(_))),
        "{:?}",
        results[2]
    );
    let SetResult::Moved {
        item: ada_item,
        erased: false,
    } = &results[3]
    else {
        panic!("expected ada moved, got {:?}", results[3]);
    };
    let ada_paths: BTreeSet<&str> = ada_item.paths.iter().map(String::as_str).collect();
    assert_eq!(
        ada_paths,
        BTreeSet::from([
            "entities/ada",
            "facets/work/entities/ada",
            "facets/home/entities/ada",
        ])
    );
    assert!(!journal.root().join("facets/home/entities/ada").exists());

    let SetResult::Moved {
        item: bea_item,
        erased: false,
    } = &results[4]
    else {
        panic!("expected bea moved, got {:?}", results[4]);
    };
    assert_eq!(bea_item.paths, vec!["entities/bea"]);
    assert!(!journal.root().join("entities/bea").exists());

    let retired_ids = journal.retired()["ids"].as_object().unwrap().clone();
    assert!(retired_ids.contains_key("ada"));
    assert!(retired_ids.contains_key("bea"));
    assert!(!retired_ids.contains_key("me"));
    assert!(!retired_ids.contains_key("lost_dir"));
    assert!(!retired_ids.contains_key("vanished_cyd"));

    assert_eq!(counters::entities_dir_listing_count(), 5);
    // Only `ada` and `bea` reached the link scan under their holds; `me`,
    // `lost_dir` and `vanished_cyd` read 0 links, and EntityHold::drop cleared
    // `held` so `ada` and `bea` still skipped unheld settle.
    assert_eq!(counters::relationship_read_count_for_path(&fay_work), 2);
}

#[test]
fn live_identity_map_after_delete_names_remaining_folder_without_recreating_cache() {
    let journal = bob_and_ann();
    let told = Told::default();
    // A second folder that says it is Bob: it loses the id while Bob is here.
    let other = journal.root().join("entities/bob_other");
    fs::create_dir_all(&other).unwrap();
    fs::write(
        other.join("entity.json"),
        json!({"id": "bob", "name": "Bob", "type": "Person"}).to_string(),
    )
    .unwrap();
    let cache = journal.root().join("entities/.identity-map-cache.json");
    fs::write(&cache, br#"{"schema_version":1,"resolved":{"bob":"bob"}}"#).unwrap();
    let before = solstone_core_entity::read_identity_map(journal.root()).unwrap();
    assert_eq!(before.resolved["bob"], "bob");

    clear_queue(&journal);
    solstone_core_entity::test_instrumentation::reset_test_counters();
    trash(&journal, &told, "bob").unwrap();
    // Once to choose it and once under its hold; retiring the obsolete cache
    // and queuing search does not rescan entities.
    assert_eq!(
        solstone_core_entity::test_instrumentation::entities_dir_listing_count(),
        2
    );

    let live = solstone_core_entity::read_identity_map(journal.root())
        .unwrap()
        .resolved;
    assert_eq!(live["bob"], "bob_other");
    assert!(!cache.exists());
    assert!(queued(&journal).contains(&"@entity-search".to_owned()));
}

#[test]
fn a_page_of_trashed_entities_reads_the_names_in_the_journal_once() {
    use solstone_core_entity::test_instrumentation as counters;

    let journal = bob_and_ann();
    let told = Told::default();
    let bob = trash(&journal, &told, "bob").unwrap();
    let ann = trash(&journal, &told, "ann").unwrap();
    journal.person("bobby", "BOB");
    journal.person("cy", "Cy");

    counters::reset_test_counters();
    let live = LiveNames::default();
    assert_eq!(
        counters::entities_dir_listing_count(),
        0,
        "nothing asked yet"
    );
    assert!(trash_view(journal.root(), &bob, &live).same_name);
    assert!(!trash_view(journal.root(), &ann, &live).same_name);
    assert_eq!(counters::entities_dir_listing_count(), 1);
    // Each live entity once, and each item's own identity.
    assert_eq!(counters::identity_read_count(), 2 + 2);
}

#[test]
fn a_link_comes_back_to_a_facet_whose_declaration_cant_be_read() {
    let journal = bob_and_ann();
    let told = Told::default();
    let item = trash(&journal, &told, "bob").unwrap();
    // The facet is still there, its declaration damaged: still a home.
    std::fs::write(journal.root().join("facets/work/facet.json"), b"{not json").unwrap();
    recover(&journal, &told, &item.id).unwrap();
    assert!(journal.root().join("facets/work/entities/bob").is_dir());
    assert!(!journal.events().contains(&Event::Erased));
}

/// Entries written in the same moment come back in an order the history
/// doesn't promise, so events are compared in a fixed order.
trait PipeSorted {
    fn pipe_sorted(self) -> Self;
}

impl PipeSorted for Vec<Event> {
    fn pipe_sorted(mut self) -> Self {
        self.sort_by_key(|event| format!("{event:?}"));
        self
    }
}

fn queued(journal: &Journal) -> Vec<String> {
    solstone_core_indexer_todo::inspect(journal.root())
        .map(|status| status.keys)
        .unwrap_or_default()
}

fn clear_queue(journal: &Journal) {
    let _ = fs::remove_dir_all(solstone_core_indexer_todo::root(journal.root()));
}

#[test]
fn a_hidden_entity_says_so_in_the_trash_and_its_preview() {
    let journal = bob_and_ann();
    let told = Told::default();
    let path = journal.root().join("entities/bob/entity.json");
    let mut identity: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    identity["blocked"] = Value::Bool(true);
    fs::write(&path, identity.to_string()).unwrap();
    assert!(preview(journal.root(), "bob").unwrap().hidden);
    assert!(!preview(journal.root(), "ann").unwrap().hidden);
    let item = trash(&journal, &told, "bob").unwrap();
    assert!(trash_view(journal.root(), &item, &LiveNames::default()).hidden);
    let ann = trash(&journal, &told, "ann").unwrap();
    assert!(!trash_view(journal.root(), &ann, &LiveNames::default()).hidden);
}

#[test]
fn moving_an_entity_queues_the_detections_of_each_facet_its_links_leave_and_return_to() {
    let journal = bob_and_ann();
    journal.facet("other");
    let told = Told::default();
    clear_queue(&journal);
    let item = trash(&journal, &told, "bob").unwrap();
    let keys = queued(&journal);
    assert!(
        keys.contains(&"facets/work/entities".to_owned()),
        "{keys:?}"
    );
    assert!(
        keys.contains(&"facets/home/entities".to_owned()),
        "{keys:?}"
    );
    assert!(
        !keys.contains(&"facets/other/entities".to_owned()),
        "{keys:?}"
    );

    clear_queue(&journal);
    recover(&journal, &told, &item.id).unwrap();
    let keys = queued(&journal);
    assert!(
        keys.contains(&"facets/work/entities".to_owned()),
        "{keys:?}"
    );
    assert!(
        keys.contains(&"facets/home/entities".to_owned()),
        "{keys:?}"
    );
}

#[test]
fn a_trashed_entity_leaves_open_duplicate_suggestions_and_its_pairs_can_return() {
    let journal = bob_and_ann();
    journal.person("cal", "Cal");
    journal.person("dee", "Dee");
    let row = |facet: &str, source: &str, target: &str, status: &str| {
        json!({"facet": facet, "source": source, "source_slug": source,
               "target": target, "target_slug": target, "status": status,
               "evidence": {"basis": "name-variant", "summary": ""}})
        .to_string()
    };
    let rows = [
        row("work", "bob", "ann", "open"),
        row("home", "cal", "bob", "open"),
        row("work", "bob", "dee", "dismissed"),
        row("home", "bob", "cal", "accepted"),
        row("work", "ann", "cal", "open"),
    ];
    let path = journal.root().join("entities/review-candidates.jsonl");
    fs::write(&path, rows.join("\n") + "\n").unwrap();
    let pairs = |journal: &Journal| {
        solstone_core_entity::load_merge_candidates(journal.root(), None, None)
            .unwrap()
            .iter()
            .map(|row| {
                format!(
                    "{}>{}:{}",
                    row["source_slug"].as_str().unwrap(),
                    row["target_slug"].as_str().unwrap(),
                    row["status"].as_str().unwrap()
                )
            })
            .collect::<Vec<_>>()
    };
    let told = Told::default();

    let item = trash(&journal, &told, "bob").unwrap();
    // Only the open rows naming bob went; nothing was marked resolved, and
    // the owner's answers and other pairs stay as they were.
    assert_eq!(
        pairs(&journal),
        ["bob>dee:dismissed", "bob>cal:accepted", "ann>cal:open"]
    );

    recover(&journal, &told, &item.id).unwrap();
    // Back from the trash, a fresh discovery can suggest the pair again.
    let (_, created) = solstone_core_entity::record_merge_candidate(
        journal.root(),
        "work",
        "20260110",
        "Bob",
        "bob",
        "Ann",
        "ann",
        "seen again",
        None,
        None,
        None,
    )
    .unwrap();
    assert!(created);
    assert!(pairs(&journal).contains(&"bob>ann:open".to_owned()));
}

#[test]
fn trashing_an_entity_with_no_suggestions_leaves_no_suggestion_file() {
    let journal = bob_and_ann();
    let told = Told::default();
    trash(&journal, &told, "bob").unwrap();
    assert!(
        !journal
            .root()
            .join("entities/review-candidates.jsonl")
            .exists()
    );
}

#[test]
fn detach_and_restore_retire_stale_cache_and_recover_after_obstruction() {
    let journal = bob_and_ann();
    journal.observe("robert", &["bob", "ann"]);
    journal.choose("robert", "bob", &["bob", "ann"]);
    let told = Told::default();
    let cache = journal.root().join("entities/.identity-map-cache.json");

    // 1. Obstructed cache on detach leaves State::Detaching, STILL enqueues
    //    @entity-search, and finishes once cleared and swept.
    clear_queue(&journal);
    fs::create_dir_all(&cache).unwrap();
    let err = trash(&journal, &told, "bob").unwrap_err();
    let TrashError::Unfinished(item_id) = err else {
        panic!("expected TrashError::Unfinished, got {err:?}");
    };
    assert_eq!(
        solstone_core_trash::item(journal.root(), &item_id)
            .unwrap()
            .unwrap()
            .state,
        State::Detaching
    );
    assert!(queued(&journal).contains(&"@entity-search".to_owned()));
    assert!(told.removed.borrow().is_empty());

    fs::remove_dir(&cache).unwrap();
    fs::write(&cache, br#"{"schema_version":1,"resolved":{"bob":"bob"}}"#).unwrap();
    let swept = solstone_core_trash::sweep(
        journal.root(),
        &[&Entities::new(&told)],
        jiff::Timestamp::now(),
    );
    assert_eq!(swept.resumed, 1, "{swept:?}");
    assert!(!cache.exists());
    assert_eq!(
        solstone_core_trash::item(journal.root(), &item_id)
            .unwrap()
            .unwrap()
            .state,
        State::Trashed
    );
    assert!(
        told.removed
            .borrow()
            .contains(&"entities/bob/voiceprints.npz".to_owned())
    );

    // 2. Obstructed cache on restore leaves State::Attaching, STILL enqueues
    //    @entity-search, and restores ambiguities once cleared and swept.
    clear_queue(&journal);
    fs::create_dir_all(&cache).unwrap();
    let err = recover(&journal, &told, &item_id).unwrap_err();
    assert!(matches!(err, TrashError::Io(_)), "{err:?}");
    assert_eq!(
        solstone_core_trash::item(journal.root(), &item_id)
            .unwrap()
            .unwrap()
            .state,
        State::Attaching
    );
    assert!(queued(&journal).contains(&"@entity-search".to_owned()));

    fs::remove_dir(&cache).unwrap();
    fs::write(&cache, br#"{"schema_version":1,"resolved":{"ann":"ann"}}"#).unwrap();
    let swept = solstone_core_trash::sweep(
        journal.root(),
        &[&Entities::new(&told)],
        jiff::Timestamp::now(),
    );
    assert_eq!(swept.resumed, 1, "{swept:?}");
    assert!(!cache.exists());
    assert!(
        solstone_core_trash::item(journal.root(), &item_id)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        journal.row("robert"),
        (
            vec!["ann".to_owned(), "bob".to_owned()],
            Some("bob".to_owned())
        )
    );
}

#[test]
fn permanent_erase_of_already_trashed_person_retires_stale_identity_map_cache() {
    // 1. Happy path: already in Trash + stale cache naming them -> permanent erase removes it.
    {
        let journal = bob_and_ann();
        let told = Told::default();
        let item = trash(&journal, &told, "bob").unwrap();
        let cache = journal.root().join("entities/.identity-map-cache.json");
        fs::write(
            &cache,
            json!({"schema_version": 1, "resolved": {"bob": "bob", "ann": "ann"}}).to_string(),
        )
        .unwrap();
        erase(&journal, &item.id);
        assert!(
            !cache.exists(),
            "permanent erase must not leave an obsolete identity-map-cache naming the erased person"
        );
    }

    // 2. Obstructed cache fails closed before unlinking Trash files, then sweep finishes.
    {
        let journal = bob_and_ann();
        let told = Told::default();
        let item = trash(&journal, &told, "bob").unwrap();
        let cache = journal.root().join("entities/.identity-map-cache.json");
        fs::create_dir_all(&cache).unwrap();

        let (entities, facets) = (Entities::new(&told), crate::facet_trash::Facets::new(&told));
        let err = solstone_core_trash::erase(
            journal.root(),
            &[&entities, &facets],
            &item.id,
            Action::Erase,
            Surface::Cli,
        )
        .unwrap_err();
        assert!(matches!(err, TrashError::Io(_)), "{err:?}");
        assert_eq!(
            solstone_core_trash::item(journal.root(), &item.id)
                .unwrap()
                .unwrap()
                .state,
            State::Erasing
        );
        let held_identity = journal
            .root()
            .join(".trash")
            .join(&item.id)
            .join("files/entities/bob/entity.json");
        assert!(
            held_identity.is_file(),
            "held Trash files must stay intact when prepare_erase fails closed"
        );

        // Replace obstruction with a stale cache file naming Bob, then sweep completes.
        fs::remove_dir(&cache).unwrap();
        fs::write(
            &cache,
            json!({"schema_version": 1, "resolved": {"bob": "bob", "ann": "ann"}}).to_string(),
        )
        .unwrap();
        let swept = solstone_core_trash::sweep(
            journal.root(),
            &[&entities, &facets],
            jiff::Timestamp::now(),
        );
        assert_eq!(swept.resumed, 1, "{swept:?}");
        assert!(!cache.exists());
        assert!(!held_identity.exists());
        assert!(
            solstone_core_trash::item(journal.root(), &item.id)
                .unwrap()
                .is_none()
        );
    }
}

#[test]
fn permanent_erase_skips_trust_lock_when_cache_absent_and_fails_fast_when_contended() {
    // 1. Steady-state journal with no obsolete cache succeeds immediately even while
    //    entity-trust.lock is held.
    {
        let journal = bob_and_ann();
        let told = Told::default();
        let item = trash(&journal, &told, "bob").unwrap();
        assert!(
            !journal
                .root()
                .join("entities/.identity-map-cache.json")
                .exists()
        );
        let _raw_lock =
            solstone_core_entity::hold_entity_trust_lock_raw_for_test(journal.root()).unwrap();
        let started = std::time::Instant::now();
        erase(&journal, &item.id);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "steady-state erase should not wait on entity-trust.lock"
        );
    }

    // 2. When a stale cache IS present and entity-trust.lock is held, prepare_erase
    //    fails fast with plain-text diagnostics (not refusal JSON) and leaves Trash
    //    intact for sweep once the lock releases.
    {
        let journal = bob_and_ann();
        let told = Told::default();
        let item = trash(&journal, &told, "bob").unwrap();
        let cache = journal.root().join("entities/.identity-map-cache.json");
        fs::write(
            &cache,
            json!({"schema_version": 1, "resolved": {"bob": "bob"}}).to_string(),
        )
        .unwrap();

        let raw_lock =
            solstone_core_entity::hold_entity_trust_lock_raw_for_test(journal.root()).unwrap();
        let (entities, facets) = (Entities::new(&told), crate::facet_trash::Facets::new(&told));
        let started = std::time::Instant::now();
        let err = solstone_core_trash::erase(
            journal.root(),
            &[&entities, &facets],
            &item.id,
            Action::Erase,
            Surface::Cli,
        )
        .unwrap_err();
        assert!(
            started.elapsed() < std::time::Duration::from_secs(2),
            "contended erase took too long: {:?}",
            started.elapsed()
        );
        let TrashError::Io(message) = err else {
            panic!("expected TrashError::Io, got {err:?}");
        };
        assert!(
            !message.contains(r#"{"code":"#),
            "prepare_erase must return plain-text cause, not refusal JSON: {message}"
        );
        assert!(message.contains("trust lock"), "{message}");
        assert_eq!(
            solstone_core_trash::item(journal.root(), &item.id)
                .unwrap()
                .unwrap()
                .state,
            State::Erasing
        );
        assert!(
            journal
                .root()
                .join(".trash")
                .join(&item.id)
                .join("files/entities/bob/entity.json")
                .is_file()
        );

        drop(raw_lock);
        let swept = solstone_core_trash::sweep(
            journal.root(),
            &[&entities, &facets],
            jiff::Timestamp::now(),
        );
        assert_eq!(swept.resumed, 1, "{swept:?}");
        assert!(!cache.exists());
        assert!(
            solstone_core_trash::item(journal.root(), &item.id)
                .unwrap()
                .is_none()
        );
    }
}

/// Why each question and suggestion was set aside, by what it asks about.
fn set_aside(journal: &Journal) -> BTreeMap<String, bool> {
    let aside = |row: &Value| {
        row.pointer("/review/suppression")
            .is_some_and(|why| !why.is_null())
    };
    let questions =
        solstone_core_entity::read_ambiguities(journal.root(), MalformedPolicy::Raise).unwrap();
    let suggestions =
        solstone_core_entity::load_merge_candidates(journal.root(), None, None).unwrap();
    let asked = |row: &Value| row["normalized_query"].as_str().unwrap().to_owned();
    let pair = |row: &Value| format!("{}>{}", row["source"], row["target"]).replace('"', "");
    questions
        .iter()
        .map(|row| (asked(row), aside(row)))
        .chain(suggestions.iter().map(|row| (pair(row), aside(row))))
        .collect()
}

/// Bob goes and the other name is hidden: nobody is left to choose, so the
/// question stops counting at once, and counts again when Bob is back. So does
/// a pair that was suggested while he was gone.
#[test]
fn a_trashed_entitys_questions_and_suggestions_are_looked_at_again_at_once() {
    let journal = bob_and_ann();
    let told = Told::default();
    let ann = journal.root().join("entities/ann/entity.json");
    let mut hidden: Value = serde_json::from_slice(&fs::read(&ann).unwrap()).unwrap();
    hidden["blocked"] = json!(true);
    fs::write(&ann, hidden.to_string()).unwrap();
    journal.person("cal", "Cal");
    journal.observe("robert", &["ann", "bob"]);
    journal.observe("calvin", &["cal"]);
    assert!(!set_aside(&journal)["robert"]);

    let item = trash(&journal, &told, "bob").unwrap();
    assert!(set_aside(&journal)["robert"]);
    assert!(!set_aside(&journal)["calvin"]);
    solstone_core_entity::record_merge_candidate(
        journal.root(),
        "work",
        "20260110",
        "bob",
        "bob",
        "cal",
        "cal",
        "",
        None,
        None,
        None,
    )
    .unwrap();
    assert!(set_aside(&journal)["bob>cal"]);

    recover(&journal, &told, &item.id).unwrap();
    assert!(!set_aside(&journal)["robert"]);
    assert!(!set_aside(&journal)["bob>cal"]);
}

/// The files have moved by then, so a look that fails is only noted.
#[test]
fn suggestions_that_can_not_be_read_do_not_stop_a_move_to_the_trash() {
    let journal = bob_and_ann();
    let told = Told::default();
    journal.observe("robert", &["ann", "bob"]);
    let path = journal.root().join("entities/review-candidates.jsonl");
    fs::write(&path, "{broken\n").unwrap();
    let item = trash(&journal, &told, "bob").unwrap();
    assert!(!journal.root().join("entities/bob").exists());
    recover(&journal, &told, &item.id).unwrap();
    assert!(journal.root().join("entities/bob").exists());
    assert_eq!(fs::read_to_string(&path).unwrap(), "{broken\n");
}
