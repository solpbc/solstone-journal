// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who a name stands for when someone the owner has hidden goes by it too.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::candidates::{EdgeResolver, KnownPeople};
use super::{EdgeContext, EdgeError};
use crate::test_support::reserve_temp_path;

struct Journal(PathBuf);

impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Journal {
    fn new() -> Self {
        Self(reserve_temp_path("solstone-core-indexer-hidden"))
    }

    fn root(&self) -> &Path {
        &self.0
    }

    fn write(&self, rel: &str, value: &Value) {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value.to_string()).unwrap();
    }

    fn entity(&self, id: &str, name: &str, changes: Value) {
        let mut entity = json!({"id": id, "name": name, "type": "Person"});
        for (key, value) in changes.as_object().unwrap() {
            entity[key] = value.clone();
        }
        self.write(&format!("entities/{id}/entity.json"), &entity);
    }

    fn link(&self, facet: &str, id: &str, changes: Value) {
        let mut link = json!({"entity_id": id});
        for (key, value) in changes.as_object().unwrap() {
            link[key] = value.clone();
        }
        self.write(&format!("facets/{facet}/entities/{id}/entity.json"), &link);
    }

    /// Someone saved and in the work facet.
    fn visible(&self, id: &str, name: &str) {
        self.entity(id, name, json!({}));
        self.link("work", id, json!({}));
    }

    /// The same, hidden since.
    fn hidden(&self, id: &str, name: &str) {
        self.entity(id, name, json!({"blocked": true}));
        self.link("work", id, json!({"detached": true, "detached_by": "hide"}));
    }

    fn hidden_names(&self, names: &[&str]) {
        let names = names
            .iter()
            .map(|name| json!({"name": name, "hidden_at": "2026-05-01T07:00:00Z"}))
            .collect::<Vec<_>>();
        self.write("facets/work/hidden-names.json", &json!({"names": names}));
    }

    /// Who the name stands for in a day entry, a document and a message.
    fn who(&self, name: &str) -> [Option<String>; 3] {
        let mut resolver = EdgeResolver::new(self.root());
        [
            resolver
                .resolve_typed(&context("work"), name, Some("Person"))
                .unwrap(),
            resolver.resolve(&context(""), name).unwrap(),
            resolver
                .resolve_messaging_sender(&context(""), name)
                .unwrap(),
        ]
    }

    fn in_work(&self, name: &str) -> Option<String> {
        self.who(name)[0].clone()
    }

    /// Who the name stands for in a day entry, on a call and on an invite.
    fn day_call_invite(&self, name: &str) -> [Option<String>; 3] {
        let mut resolver = EdgeResolver::new(self.root());
        [
            self.in_work(name),
            resolver.resolve_confident(&context(""), name).unwrap(),
            self.invitee(Some(name), None),
        ]
    }

    fn invitee(&self, name: Option<&str>, email: Option<&str>) -> Option<String> {
        KnownPeople::load(self.root())
            .unwrap()
            .invitee(name, email)
            .and_then(|person| person.id.clone())
    }
}

fn context(facet: &str) -> EdgeContext {
    EdgeContext {
        path: String::new(),
        day: "20260501".to_owned(),
        facet: facet.to_owned(),
    }
}

const NO_ONE: [Option<String>; 3] = [None, None, None];

fn all(id: &str) -> [Option<String>; 3] {
    [(); 3].map(|()| Some(id.to_owned()))
}

#[test]
fn a_hidden_persons_name_is_not_given_to_someone_who_fits_it_less() {
    let journal = Journal::new();
    journal.visible("sam", "Sam");
    journal.hidden("sam_rivera", "Sam Rivera");
    journal.visible("jose", "Jose");
    journal.hidden("jose_rivera", "José Rivera");
    for name in [
        "Sam Rivera",
        "sam rivera",
        "Sam J. Rivera",
        "Sam Rivera-Lopez",
        "Sam Rivers",
        "José Rivera",
        "Jose Rivera",
    ] {
        assert_eq!(journal.who(name), NO_ONE, "{name}");
    }
    // Their own name is still theirs, as is one no hidden person has.
    assert_eq!(journal.who("Sam"), all("sam"));
    assert_eq!(journal.who("Sam Okafor"), all("sam"));
    assert_eq!(journal.who("Jose"), all("jose"));
}

#[test]
fn a_hidden_first_name_takes_no_longer_name_from_someone_visible() {
    let journal = Journal::new();
    journal.visible("tess_arlo_quenby", "Tess Arlo Quenby");
    journal.hidden("tess", "Tess");
    assert_eq!(journal.who("Tess Quenby"), all("tess_arlo_quenby"));
    // The whole of a hidden person's name fits better than a first name.
    assert_eq!(journal.who("Tess"), NO_ONE);
}

#[test]
fn someone_visible_keeps_a_name_a_hidden_person_fits_no_better() {
    for (name, aka) in [
        ("Sam Rivera", json!([])),
        ("sam rivera", json!([])),
        ("Samuel Rivera", json!(["Sam Rivera"])),
    ] {
        let journal = Journal::new();
        journal.entity("sam", name, json!({"aka": aka}));
        journal.link("work", "sam", json!({}));
        journal.hidden("sam_2", "Sam Rivera");
        assert_eq!(journal.who("Sam Rivera"), all("sam"), "{name}");
        assert_eq!(
            journal.invitee(Some("Sam Rivera"), None).as_deref(),
            Some("sam"),
            "{name}"
        );
    }
    let journal = Journal::new();
    journal.visible("sam_okafor", "Sam Okafor");
    journal.hidden("sam_rivera", "Sam Rivera");
    assert_eq!(journal.who("Sam"), all("sam_okafor"));
}

#[test]
fn two_hidden_people_with_one_name_both_keep_it() {
    let journal = Journal::new();
    journal.visible("sam", "Sam");
    journal.hidden("sam_rivera", "Sam Rivera");
    journal.hidden("sam_rivera_2", "Sam Rivera");
    assert_eq!(journal.who("Sam Rivera"), NO_ONE);
    assert_eq!(journal.who("Sam J. Rivera"), NO_ONE);
}

#[test]
fn a_hidden_thing_takes_no_name_that_is_a_persons() {
    let journal = Journal::new();
    journal.visible("claude_shannon", "Claude Shannon");
    journal.entity("claude", "Claude", json!({"type": "Tool", "blocked": true}));
    journal.link("work", "claude", json!({"detached": true}));
    let shannon = Some("claude_shannon".to_owned());
    // A document doesn't say whether its party is a person.
    assert_eq!(journal.who("Claude"), [shannon.clone(), None, shannon]);
}

#[test]
fn the_owners_own_messages_stay_theirs_whoever_is_hidden() {
    let journal = Journal::new();
    journal.entity("owner", "Jordan Lee", json!({"is_principal": true}));
    journal.hidden("me", "Me");
    let mut resolver = EdgeResolver::new(journal.root());
    for name in ["Me", "I", "you"] {
        assert_eq!(
            resolver
                .resolve_messaging_sender(&context(""), name)
                .unwrap()
                .as_deref(),
            Some("owner"),
            "{name}"
        );
    }
}

#[test]
fn a_name_hidden_in_a_facet_counts_there_without_a_saved_entity() {
    let journal = Journal::new();
    journal.visible("sam", "Sam");
    journal.link("home", "sam", json!({}));
    journal.visible("alex_stone", "Alex Stone");
    journal.hidden_names(&["Sam Rivera", "Alex"]);
    let sam = Some("sam".to_owned());
    // Documents and messages match the whole journal, not one facet.
    assert_eq!(journal.who("Sam Rivera"), [None, sam.clone(), sam.clone()]);
    assert_eq!(journal.in_work("Sam J. Rivera"), None);
    assert_eq!(journal.in_work("Sam"), sam);
    // A first name alone says too little about whose it is.
    assert_eq!(journal.who("Alex"), all("alex_stone"));
    let mut resolver = EdgeResolver::new(journal.root());
    assert_eq!(
        resolver
            .resolve_typed(&context("home"), "Sam Rivera", Some("Person"))
            .unwrap(),
        sam
    );
}

#[test]
fn every_link_a_hidden_person_has_in_a_facet_counts() {
    for link in [
        json!({}),
        json!({"detached": true}),
        json!({"detached": true, "detached_by": "hide"}),
    ] {
        let journal = Journal::new();
        journal.visible("sam", "Sam");
        journal.entity("sam_rivera", "Sam Rivera", json!({"blocked": true}));
        journal.link("work", "sam_rivera", link.clone());
        assert_eq!(journal.in_work("Sam Rivera"), None, "{link}");
    }

    // The mark is enough once the entity is gone. The link says only its id,
    // which its folder's name can differ from.
    for folder in ["sam_rivera", "rivera"] {
        let journal = Journal::new();
        journal.visible("sam", "Sam");
        journal.link(
            "work",
            folder,
            json!({
                "entity_id": "sam_rivera", "description": "", "detached": true,
                "detached_by": "hide", "attached_at": "2026-04-01T07:00:00Z",
                "updated_at": "2026-05-01T07:00:00Z",
            }),
        );
        assert_eq!(journal.in_work("Sam Rivera"), None, "{folder}");
        assert_eq!(journal.in_work("Sam").as_deref(), Some("sam"), "{folder}");
    }

    // Detached by the owner, and not hidden.
    let journal = Journal::new();
    journal.visible("sam", "Sam");
    journal.entity("sam_rivera", "Sam Rivera", json!({}));
    journal.link("work", "sam_rivera", json!({"detached": true}));
    assert_eq!(journal.in_work("Sam Rivera").as_deref(), Some("sam"));
}

#[test]
fn a_hidden_person_who_cannot_be_read_leaves_a_name_undecided() {
    let journal = Journal::new();
    journal.visible("sam", "Sam");
    journal.hidden("sam_rivera", "Sam Rivera");
    let damage = |id: &str| {
        fs::write(
            journal.root().join(format!("entities/{id}/entity.json")),
            "{",
        )
        .unwrap();
    };
    // Someone who isn't hidden holds nothing up.
    journal.visible("kim", "Kim");
    damage("kim");
    assert_eq!(journal.in_work("Sam Rivera"), None);

    damage("sam_rivera");
    let mut resolver = EdgeResolver::new(journal.root());
    let mut ask = |name| resolver.resolve_typed(&context("work"), name, Some("Person"));
    let answer = ask("Sam Rivera");
    assert!(
        matches!(answer, Err(EdgeError::HiddenNames(_))),
        "{answer:?}"
    );
    // No one hidden could have a better claim to this one.
    assert_eq!(ask("Sam").unwrap().as_deref(), Some("sam"));
}

/// A renamed person is still found by the id they were first saved with, which
/// says less than the name someone else has now.
#[test]
fn a_name_that_only_fits_an_old_id_is_not_taken_from_a_hidden_person() {
    let journal = Journal::new();
    journal.visible("sam_rivera", "Samuel Cole");
    journal.entity("austin", "Austin", json!({"type": "Place"}));
    let found = || {
        let mut resolver = EdgeResolver::new(journal.root());
        let work = context("work");
        [
            resolver
                .resolve_confident(&context(""), "Sam Rivera")
                .unwrap(),
            resolver
                .someone(&work, "austin", Some(&json!("Sam Rivera")))
                .unwrap(),
            journal.invitee(Some("Sam Rivera"), None),
        ]
    };
    assert_eq!(found(), all("sam_rivera"));
    journal.hidden("sam_rivera_2", "Sam Rivera");
    assert_eq!(found(), NO_ONE);
}

/// An id of one word is spelled the same as the name it was made from.
#[test]
fn a_one_word_name_that_only_fits_an_old_id_is_not_taken_from_a_hidden_person() {
    let journal = Journal::new();
    journal.visible("sam", "Samuel Cole");
    assert_eq!(journal.day_call_invite("Sam"), all("sam"));
    journal.hidden("sam_2", "Sam");
    assert_eq!(journal.day_call_invite("Sam"), NO_ONE);
}

#[test]
fn someone_visible_keeps_a_one_word_name_that_is_theirs_and_their_id_too() {
    for (name, aka) in [
        ("Sam", json!([])),
        ("Samuel Cole", json!(["Sam"])),
        ("Samさん", json!([])),
    ] {
        let journal = Journal::new();
        journal.entity("sam", name, json!({"aka": aka}));
        journal.link("work", "sam", json!({}));
        journal.hidden("sam_2", "Sam");
        assert_eq!(journal.day_call_invite("Sam"), all("sam"), "{name}");
    }
}

/// A name typed without its accents still says more than an id does.
#[test]
fn a_visible_company_keeps_its_name_without_accents_beside_a_hidden_copy() {
    let journal = Journal::new();
    journal.entity("citroen", "Citroën", json!({"type": "Company"}));
    journal.link("work", "citroen", json!({}));
    let asked = |name| {
        EdgeResolver::new(journal.root())
            .resolve_typed(&context("work"), name, Some("Company"))
            .unwrap()
    };
    assert_eq!(asked("Citroen").as_deref(), Some("citroen"));
    journal.entity(
        "citroen_2",
        "Citroen",
        json!({"type": "Company", "blocked": true}),
    );
    let hide = json!({"detached": true, "detached_by": "hide"});
    journal.link("work", "citroen_2", hide);
    assert_eq!(asked("Citroen").as_deref(), Some("citroen"));
    assert_eq!(asked("Citroën").as_deref(), Some("citroen"));
}

#[test]
fn an_address_only_hidden_people_have_invites_no_one() {
    let email = Some("sam@example.com");
    let hidden = json!({"blocked": true, "emails": ["sam@example.com"]});
    let journal = Journal::new();
    journal.entity("sam", "Sam Rivera", json!({}));
    journal.entity("sam_2", "Sam Rivera", hidden.clone());
    assert_eq!(journal.invitee(Some("Sam Rivera"), email), None);
    assert_eq!(journal.invitee(None, email), None);
    for other in [None, Some("other@example.com")] {
        assert_eq!(
            journal.invitee(Some("Sam Rivera"), other).as_deref(),
            Some("sam")
        );
    }
    journal.entity("sam_3", "Sam Three", hidden);
    assert_eq!(journal.invitee(Some("Sam Rivera"), email), None);

    // Someone visible who has the address too keeps it.
    journal.entity("sam", "Sam Rivera", json!({"emails": ["sam@example.com"]}));
    assert_eq!(journal.invitee(None, email).as_deref(), Some("sam"));
    // Two who share it leave the name to say which.
    journal.entity("dana", "Dana Ortiz", json!({"emails": ["sam@example.com"]}));
    assert_eq!(journal.invitee(None, email), None);
    assert_eq!(
        journal.invitee(Some("Dana Ortiz"), email).as_deref(),
        Some("dana")
    );
}

/// The value is saved in owners' journals. A different one for a journal with
/// nobody hidden would look up every name in it again after an update.
#[test]
fn the_saved_digest_changes_only_with_what_is_hidden() {
    let journal = Journal::new();
    journal.entity("acme", "Acme", json!({"type": "Company"}));
    journal.link("work", "acme", json!({}));
    let digest = |facet: &str| {
        EdgeResolver::new(journal.root())
            .polite_meta_digest(facet)
            .unwrap()
    };
    let nobody_hidden = 4_335_884_830_021_383_616;
    assert_eq!([digest(""), digest("work")], [nobody_hidden; 2]);

    journal.hidden("sam_rivera", "Sam Rivera");
    let hidden = [digest(""), digest("work")];
    assert!(!hidden.contains(&nobody_hidden));
    journal.hidden("sam_rivera", "Sam Riviera");
    assert_ne!(digest(""), hidden[0]);
    assert_ne!(digest("work"), hidden[1]);

    fs::remove_dir_all(journal.root().join("entities/sam_rivera")).unwrap();
    fs::remove_dir_all(journal.root().join("facets/work/entities/sam_rivera")).unwrap();
    assert_eq!([digest(""), digest("work")], [nobody_hidden; 2]);
    journal.hidden_names(&["Sam Rivera"]);
    assert_eq!(digest(""), nobody_hidden);
    assert_ne!(digest("work"), nobody_hidden);
}
