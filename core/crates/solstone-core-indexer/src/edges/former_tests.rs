// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who a name stands for once the person who went by it was renamed.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_entity::{
    read_visible_history, restore_journal_entity_version, save_entity_identity,
};

use super::EdgeContext;
use super::candidates::{EdgeResolver, KnownPeople};
use crate::test_support::reserve_temp_path;

struct Journal(PathBuf);

impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Journal {
    fn new() -> Self {
        Self(reserve_temp_path("solstone-core-indexer-former"))
    }

    fn root(&self) -> &Path {
        &self.0
    }

    fn write(&self, rel: &str, text: &str) {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Save an entity as the owner would, which adds to its history.
    fn save(&self, id: &str, name: &str, changes: Value) {
        let mut entity = json!({"id": id, "name": name, "type": "Person"});
        for (key, value) in changes.as_object().unwrap() {
            entity[key] = value.clone();
        }
        save_entity_identity(self.root(), id, &entity, None).unwrap();
    }

    fn link(&self, facet: &str, id: &str) {
        self.write(
            &format!("facets/{facet}/entities/{id}/entity.json"),
            &json!({"entity_id": id}).to_string(),
        );
    }

    /// Someone in the work facet, saved under each name in turn.
    fn person(&self, id: &str, names: &[&str]) {
        for name in names {
            self.save(id, name, json!({}));
        }
        self.link("work", id);
    }

    /// Undo back to what the entity was after its save number `save`.
    fn undo_to(&self, id: &str, save: usize) {
        let history = read_visible_history(self.root(), id).unwrap();
        let version = history[save].version_id().unwrap();
        restore_journal_entity_version(self.root(), id, version, None).unwrap();
    }

    fn hide_names(&self, facet: &str, names: &[&str]) {
        let names: Vec<_> = names
            .iter()
            .map(|name| json!({"name": name, "hidden_at": "2026-05-01T07:00:00Z"}))
            .collect();
        self.write(
            &format!("facets/{facet}/hidden-names.json"),
            &json!({"names": names}).to_string(),
        );
    }

    fn typed(&self, facet: &str, name: &str, kind: &str) -> Option<String> {
        EdgeResolver::new(self.root())
            .resolve_typed(&context(facet), name, Some(kind))
            .unwrap()
    }

    /// Who the name stands for in a day entry of the work facet.
    fn who(&self, name: &str) -> Option<String> {
        self.typed("work", name, "Person")
    }

    fn digest(&self, facet: &str) -> [i64; 2] {
        let mut resolver = EdgeResolver::new(self.root());
        [
            resolver.candidates_digest(facet).unwrap(),
            resolver.polite_meta_digest(facet).unwrap(),
        ]
    }
}

fn context(facet: &str) -> EdgeContext {
    EdgeContext {
        path: String::new(),
        day: "20260501".to_owned(),
        facet: facet.to_owned(),
    }
}

fn some(id: &str) -> Option<String> {
    Some(id.to_owned())
}

/// Beatrice, whose middle name nothing but her history remembers.
fn renamed_twice() -> Journal {
    let journal = Journal::new();
    journal.person("ali", &["Ali", "Bea Moss", "Beatrice Moss"]);
    journal
}

#[test]
fn a_name_someone_used_to_have_still_means_them() {
    let journal = renamed_twice();
    let mut resolver = EdgeResolver::new(journal.root());
    for facet in ["work", ""] {
        let context = context(facet);
        for name in ["Bea Moss", "bea  moss", "Beatrice Moss"] {
            let answers = [
                resolver.resolve(&context, name).unwrap(),
                resolver.resolve_confident(&context, name).unwrap(),
                resolver.resolve_messaging_sender(&context, name).unwrap(),
                resolver
                    .resolve_typed(&context, name, Some("Person"))
                    .unwrap(),
            ];
            let expected = [(); 4].map(|()| some("ali"));
            assert_eq!(answers, expected, "{facet:?} {name}");
        }
    }
}

#[test]
fn a_name_in_another_script_or_without_its_accents_is_a_rename_too() {
    let journal = Journal::new();
    journal.person("tanaka", &["たなか", "Tanaka"]);
    journal.person("zoe_muller", &["Zoë Müller", "Zoe Muller"]);
    assert_eq!(journal.who("たなか"), some("tanaka"));
    assert_eq!(journal.who("Zoë Müller"), some("zoe_muller"));
}

#[test]
fn only_the_last_change_that_took_a_name_counts() {
    let journal = Journal::new();
    journal.save("ali", "Ali Reed", json!({}));
    journal.save("ali", "Ali Reed", json!({"aka": ["Bea Moss"]}));
    journal.undo_to("ali", 0);
    assert_eq!(journal.who("Bea Moss"), None);
    journal.person("ali", &["Bea Moss", "Beatrice Moss"]);
    assert_eq!(journal.who("Bea Moss"), some("ali"));
}

#[test]
fn an_alias_the_owner_removed_means_no_one() {
    let journal = Journal::new();
    journal.save("ali", "Ali Reed", json!({"aka": ["Bea Moss"]}));
    journal.person("ali", &["Ali Reed"]);
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_former_name_kept_as_an_alias_and_removed_later_means_no_one() {
    let journal = Journal::new();
    journal.person("ali", &["Ali Reed", "Bea Moss"]);
    journal.save("ali", "Beatrice Moss", json!({"aka": ["Bea Moss"]}));
    assert_eq!(journal.who("Bea Moss"), some("ali"));
    journal.save("ali", "Beatrice Moss", json!({}));
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_name_that_was_undone_means_no_one() {
    let journal = Journal::new();
    journal.person("ali", &["Ali Reed", "Bea Moss", "Cara Voss"]);
    journal.undo_to("ali", 1);
    assert_eq!(journal.who("Cara Voss"), None);
    assert_eq!(journal.who("Bea Moss"), some("ali"));
}

#[test]
fn a_name_someone_else_goes_by_now_means_no_one_where_they_are_not() {
    let journal = renamed_twice();
    journal.save("bea_moss", "Bea Moss", json!({}));
    journal.link("home", "bea_moss");
    assert_eq!(journal.who("Bea Moss"), None);
    assert_eq!(
        journal.typed("home", "Bea Moss", "Person"),
        some("bea_moss")
    );
}

#[test]
fn a_name_someone_else_has_as_an_alias_means_no_one() {
    let journal = renamed_twice();
    journal.save("cara", "Cara Voss", json!({"aka": ["Béa Moss"]}));
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_name_someone_hidden_goes_by_means_no_one() {
    let journal = renamed_twice();
    journal.save("bea_moss", "Bea Moss", json!({"blocked": true}));
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_name_someone_hidden_has_as_an_alias_means_no_one() {
    let journal = renamed_twice();
    let hidden = json!({"aka": ["Bea Moss"], "blocked": true});
    journal.save("cara", "Cara Voss", hidden);
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_single_word_a_facet_hides_means_no_one_there() {
    let journal = Journal::new();
    journal.person("ali", &["Ali Reed", "Bea", "Cara Voss"]);
    journal.link("home", "ali");
    assert_eq!(journal.who("Bea"), some("ali"));
    journal.hide_names("work", &["Bea"]);
    assert_eq!(journal.who("Bea"), None);
    assert_eq!(journal.typed("home", "Bea", "Person"), some("ali"));
}

#[test]
fn a_name_two_people_used_to_have_means_no_one() {
    let journal = renamed_twice();
    journal.person("cara", &["Cara", "Bea Moss", "Cara Voss"]);
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_name_someone_hidden_used_to_have_too_means_no_one() {
    let journal = renamed_twice();
    journal.person("cara", &["Cara", "Bea Moss"]);
    journal.save("cara", "Cara Voss", json!({"blocked": true}));
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_name_that_was_never_anyones_means_no_one() {
    let names = ["Speaker 2", "Unknown Speaker", "The Owner", "Guest", "Me"];
    let journal = Journal::new();
    let saved: Vec<_> = std::iter::once("Ali Reed")
        .chain(names)
        .chain(["Cara Voss"])
        .collect();
    journal.person("ali", &saved);
    for name in names {
        assert_eq!(journal.who(name), None, "{name}");
    }
}

#[test]
fn a_name_whose_id_is_of_someone_deleted_or_merged_away_means_no_one() {
    let retired = |entry: Value| {
        let journal = renamed_twice();
        journal.save("cara", "Cara Voss", json!({}));
        let ids = json!({"ids": {"bea_moss": entry}});
        journal.write("entities/retired.json", &ids.to_string());
        journal.who("Bea Moss")
    };
    let merged = |into: &str| json!({"state": "merged", "dir": "bea_moss", "successor": into});
    assert_eq!(
        retired(json!({"state": "deleted", "dir": "bea_moss"})),
        None
    );
    assert_eq!(retired(merged("cara")), None);
    assert_eq!(retired(merged("someone_deleted")), None);
    // Merged into her: it was hers all along.
    assert_eq!(retired(merged("ali")), some("ali"));
}

#[test]
fn no_former_name_is_used_until_every_entity_can_be_read() {
    let journal = renamed_twice();
    for damaged in ["entities/cara/entity.json", "entities/retired.json"] {
        journal.write(damaged, "{\"name\": ");
        let mut resolver = EdgeResolver::new(journal.root());
        let answer = resolver.resolve(&context("work"), "Bea Moss").unwrap();
        assert_eq!(answer, None, "{damaged}");
        assert_eq!(resolver.take_unread_former_names().len(), 1, "{damaged}");
        fs::remove_file(journal.root().join(damaged)).unwrap();
        assert_eq!(journal.who("Bea Moss"), some("ali"), "{damaged}");
    }
}

#[test]
fn a_history_that_cant_be_read_leaves_everyone_elses_names_alone() {
    let journal = renamed_twice();
    journal.person("cara", &["Cara", "Dana Whit", "Cara Voss"]);
    assert_eq!(journal.who("Dana Whit"), some("cara"));
    journal.write(
        "entities/cara/history/events/00000000000000000009-vh_9.json",
        "{",
    );
    let mut resolver = EdgeResolver::new(journal.root());
    let mut who = |name| resolver.resolve(&context("work"), name).unwrap();
    assert_eq!(who("Dana Whit"), None);
    assert_eq!(who("Cara Voss"), some("cara"));
    assert_eq!(who("Bea Moss"), some("ali"));
    assert_eq!(resolver.take_unread_former_names().len(), 1);
}

#[test]
fn a_facets_own_alias_for_someone_keeps_a_former_name_from_meaning_another() {
    let journal = renamed_twice();
    journal.save("cara", "Cara Voss", json!({}));
    journal.link("work", "cara");
    journal.save("dana", "Dana Whit", json!({}));
    for id in ["cara", "dana"] {
        let link = json!({"entity_id": id, "aka": ["Bea Moss"]});
        journal.write(
            &format!("facets/work/entities/{id}/entity.json"),
            &link.to_string(),
        );
    }
    assert_eq!(journal.who("Bea Moss"), None);
}

#[test]
fn a_former_name_is_only_for_a_person_written_down_as_they_were_called() {
    let journal = renamed_twice();
    assert_eq!(journal.typed("work", "Bea Moss", "Place"), None);
    assert_eq!(journal.typed("work", "Bea Moss", "Company"), None);
    assert_eq!(journal.who("Bea Mosz"), None);
    // A calendar invite.
    let people = KnownPeople::load(journal.root()).unwrap();
    assert!(people.invitee(Some("Bea Moss"), None).is_none());
    // A company that had the name.
    journal.save("acme", "Acme Labs", json!({"type": "Company"}));
    journal.save("acme", "Zenith", json!({"type": "Company"}));
    journal.link("work", "acme");
    assert_eq!(journal.who("Acme Labs"), None);
}

#[test]
fn a_former_name_comes_before_someone_its_only_like() {
    let journal = renamed_twice();
    journal.person("bea", &["Bea"]);
    assert_eq!(journal.who("Bea Moss"), some("ali"));
    assert_eq!(journal.who("Bea"), some("bea"));
}

#[test]
fn a_digest_changes_only_where_a_former_name_is_used() {
    let journal = renamed_twice();
    journal.save("cara", "Cara Voss", json!({}));
    journal.save("cara", "Cara Voss", json!({"aka": ["Dana Whit"]}));
    journal.link("home", "cara");
    let (work, home) = (journal.digest("work"), journal.digest("home"));
    fs::remove_dir_all(journal.root().join("entities/ali/history")).unwrap();
    fs::remove_dir_all(journal.root().join("entities/cara/history")).unwrap();
    assert_ne!(journal.digest("work"), work);
    assert_eq!(journal.digest("home"), home);
}
