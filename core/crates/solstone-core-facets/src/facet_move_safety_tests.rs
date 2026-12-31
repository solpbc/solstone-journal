// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Moving someone's notes to another facet never loses them and never puts
//! them in another person's folder.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use solstone_core_indexer_store::todo::{Token, inspect};

use crate::facet_links::LinkFolderError;
use crate::{
    FacetEntityMoveOptions, FacetEntityMoveResult, FacetEntityWriteError, create_facet,
    move_facet_entity, move_facet_entity_with_options,
};

type Moved = Result<FacetEntityMoveResult, FacetEntityWriteError>;

const DAMAGED: &str = "{ damaged";

struct Journal(tempfile::TempDir);

impl Journal {
    /// Two facets, `work` and `home`, and the people given by id and identity.
    fn new(people: &[(&str, Value)]) -> Self {
        let journal = Self(tempfile::tempdir().unwrap());
        for facet in ["work", "home"] {
            create_facet(journal.root(), facet, facet, "", "", "", None).unwrap();
        }
        for (id, identity) in people {
            let folder = journal.root().join("entities").join(id);
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("entity.json"), identity.to_string()).unwrap();
        }
        journal
    }

    fn root(&self) -> &Path {
        self.0.path()
    }

    fn folder(&self, facet: &str, dir: &str) -> PathBuf {
        let facet = self.root().join("facets").join(facet);
        facet.join("entities").join(dir)
    }

    /// A folder with one note, and `link` as its link when it has one.
    fn put(&self, facet: &str, dir: &str, link: Option<&str>, note: &str) {
        let folder = self.folder(facet, dir);
        fs::create_dir_all(&folder).unwrap();
        if let Some(link) = link {
            fs::write(folder.join("entity.json"), link).unwrap();
        }
        let row = json!({"id": 1, "content": note, "observed_at": 1000});
        fs::write(folder.join("observations.jsonl"), format!("{row}\n")).unwrap();
    }

    /// What each note in a folder says, in name order.
    fn notes(&self, facet: &str, dir: &str) -> Vec<String> {
        let file = self.folder(facet, dir).join("observations.jsonl");
        let mut notes: Vec<_> = fs::read_to_string(file)
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .map(|row| row["content"].as_str().unwrap().to_owned())
            .collect();
        notes.sort();
        notes
    }

    fn link(&self, facet: &str, dir: &str) -> Value {
        let file = self.folder(facet, dir).join("entity.json");
        serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
    }

    fn folders(&self, facet: &str) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.folder(facet, ""))
            .into_iter()
            .flatten()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// Every folder and file of every facet, with its bytes.
    fn facets(&self) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        let mut found = BTreeMap::new();
        let mut waiting = vec![self.root().join("facets")];
        while let Some(folder) = waiting.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    found.insert(path.clone(), None);
                    waiting.push(path);
                } else {
                    let bytes = fs::read(&path).unwrap();
                    found.insert(path, Some(bytes));
                }
            }
        }
        found
    }

    fn move_named(&self, name: &str) -> Moved {
        move_facet_entity(self.root(), name, "work", "home", true)
    }

    /// The move the pages make.
    fn move_id(&self, id: &str, leave_detached: bool) -> Moved {
        self.move_with(FacetEntityMoveOptions {
            entity_id: Some(id),
            leave_detached,
            ..Default::default()
        })
    }

    fn move_with(&self, options: FacetEntityMoveOptions<'_>) -> Moved {
        let options = FacetEntityMoveOptions {
            merge: true,
            reactivate_destination: options.leave_detached,
            ..options
        };
        move_facet_entity_with_options(self.root(), "work", "home", options)
    }

    /// The move is refused for the repair of `folder` in `facet`, and nothing
    /// in either facet changes.
    fn assert_needs_repair(
        &self,
        what: &str,
        facet: &str,
        folder: &str,
        moved: impl Fn(&Self) -> Moved,
    ) {
        let before = self.facets();
        let outcome = moved(self);
        assert!(
            matches!(
                &outcome,
                Err(FacetEntityWriteError::LinkFolders(LinkFolderError::NeedsRepair {
                    entities,
                    entity_id,
                })) if *entities == format!("facets/{facet}/entities") && entity_id == folder
            ),
            "{what}: {outcome:?}"
        );
        assert!(self.facets() == before, "{what}: something changed");
    }
}

fn person(id: &str, name: &str) -> (String, Value) {
    let identity = json!({"id": id, "name": name, "type": "Person"});
    (id.to_owned(), identity)
}

fn journal_of(people: &[(&str, &str)]) -> Journal {
    let people: Vec<_> = people.iter().map(|(id, name)| person(id, name)).collect();
    let people: Vec<_> = people
        .iter()
        .map(|(id, identity)| (id.as_str(), identity.clone()))
        .collect();
    Journal::new(&people)
}

fn linked(id: &str) -> String {
    json!({"entity_id": id}).to_string()
}

#[test]
fn notes_never_join_a_folder_that_is_someone_elses_or_cant_be_read() {
    let gone = linked("sam_lee");
    let other = linked("sam_lee_2");
    for source in [None, Some(gone.as_str())] {
        for target in [other.as_str(), DAMAGED] {
            let journal = journal_of(&[("sam_lee_2", "Samira Lee")]);
            journal.put("work", "sam_lee", source, "plays the cello");
            journal.put("home", "sam_lee", Some(target), "is a dentist");
            let what = format!("{source:?} into {target}");
            journal.assert_needs_repair(&what, "home", "sam_lee", |journal| {
                journal.move_named("Sam Lee")
            });
        }
    }
}

#[test]
fn a_source_that_isnt_a_folder_stays_where_it_is() {
    let journal = journal_of(&[]);
    fs::create_dir_all(journal.folder("work", "")).unwrap();
    fs::write(journal.folder("work", "sam_lee"), "a file").unwrap();
    journal.assert_needs_repair("a file", "work", "sam_lee", |journal| {
        journal.move_named("Sam Lee")
    });

    let journal = journal_of(&[]);
    journal.put("work", "sam_lee", Some(DAMAGED), "plays the cello");
    journal.assert_needs_repair("a damaged link", "work", "sam_lee", |journal| {
        journal.move_named("Sam Lee")
    });
}

#[test]
fn a_move_to_a_facet_that_doesnt_exist_makes_no_folder() {
    let journal = journal_of(&[]);
    journal.put("work", "sam_lee", None, "plays the cello");
    let before = journal.facets();
    let moved = move_facet_entity(journal.root(), "Sam Lee", "work", "gardn", false);
    assert!(moved.is_err(), "{moved:?}");
    assert!(journal.facets() == before, "something changed");
}

#[test]
fn a_name_with_no_letters_moves_nobody() {
    let journal = journal_of(&[]);
    journal.put("work", "sam_lee", None, "plays the cello");
    let before = journal.facets();
    let moved = journal.move_named("!!!");
    assert!(
        matches!(moved, Err(FacetEntityWriteError::EntityNotFound { .. })),
        "{moved:?}"
    );
    assert!(journal.facets() == before, "something changed");
}

#[test]
fn a_move_is_queued_for_search() {
    let ada = linked("ada_wong");
    for (dir, link) in [("sam_lee", None), ("ada_wong", Some(ada.as_str()))] {
        let journal = journal_of(&[("ada_wong", "Ada Wong")]);
        journal.put("work", dir, link, "plays the cello");
        let queue = journal.root().join("indexer").join("todo");
        if queue.exists() {
            fs::remove_dir_all(queue).unwrap();
        }
        match link {
            Some(_) => journal.move_id(dir, false).unwrap(),
            None => journal.move_named("Sam Lee").unwrap(),
        };
        let queued = inspect(journal.root()).unwrap().keys;
        assert!(
            queued.iter().any(|key| key == Token::EntitySearch.key()),
            "{dir}: {queued:?}"
        );
        assert_eq!(journal.notes("home", dir), ["plays the cello"]);
    }
}

/// Ada Wong, whose notes are in `work` under a name of its own, beside a
/// damaged folder.
fn ada_beside_a_damaged(folder: &str) -> Journal {
    let ada = json!({"id": "ada_2", "name": "Ada Wong", "type": "Person", "aka": ["Ada Lin"]});
    let journal = Journal::new(&[("ada_2", ada)]);
    journal.put("work", "rel_ada", Some(&linked("ada_2")), "plays the cello");
    journal.put("work", folder, Some(DAMAGED), "is a dentist");
    journal
}

type Way = (&'static str, fn(&Journal) -> Moved);

/// The two ways to ask for Ada Wong's move.
const WAYS: [Way; 2] = [
    ("by id", |journal| journal.move_id("ada_2", false)),
    ("by name", |journal| journal.move_named("Ada Wong")),
];

#[test]
fn a_damaged_folder_that_could_be_theirs_stops_the_move() {
    for (way, moved) in WAYS {
        for damaged in ["ada_2", "ada_wong", "ada_lin"] {
            let journal = ada_beside_a_damaged(damaged);
            let what = format!("{way}, {damaged}");
            journal.assert_needs_repair(&what, "work", damaged, moved);
        }
    }
}

#[test]
fn someone_elses_damaged_folder_doesnt_stop_the_move() {
    for (way, moved) in WAYS {
        let journal = ada_beside_a_damaged("ben_okri");
        let outcome = moved(&journal);
        assert!(outcome.is_ok(), "{way}: {outcome:?}");
        assert_eq!(journal.notes("home", "ada_2"), ["plays the cello"]);
        assert_eq!(journal.folders("work"), ["ben_okri"]);
        assert_eq!(journal.notes("work", "ben_okri"), ["is a dentist"]);
    }
}

#[test]
fn a_name_whose_only_folder_is_damaged_isnt_called_missing() {
    let journal = journal_of(&[("ada_2", "Ada Wong")]);
    journal.put("work", "ada_2", Some(DAMAGED), "plays the cello");
    journal.assert_needs_repair("the only folder", "work", "ada_2", |journal| {
        journal.move_named("Ada Wong")
    });
}

#[test]
fn an_unlinked_folder_doesnt_move_without_their_damaged_one() {
    let journal = journal_of(&[("ada_2", "Ada Wong")]);
    journal.put("work", "ada_wong", None, "plays the cello");
    journal.put("work", "ada_2", Some(DAMAGED), "is a dentist");
    journal.assert_needs_repair("an unlinked folder", "work", "ada_2", |journal| {
        journal.move_named("Ada Wong")
    });
}

#[test]
fn a_damaged_folder_never_has_someone_else_moved_instead() {
    // Someone of the same name, and someone who had it before.
    for other in ["Sam Lee", "Samuel Reed"] {
        let journal = journal_of(&[("sam_lee", other), ("sam_lee_2", "Sam Lee")]);
        journal.put(
            "work",
            "sam_lee",
            Some(&linked("sam_lee")),
            "plays the cello",
        );
        journal.put("work", "sam_lee_2", Some(DAMAGED), "is a dentist");
        journal.assert_needs_repair(other, "work", "sam_lee_2", |journal| {
            journal.move_named("Sam Lee")
        });
    }
}

#[test]
fn notes_join_a_folder_of_the_same_entity_or_of_nobody() {
    let sam = linked("sam_lee");
    let gone = linked("sam_gone");
    for (source, target) in [
        (Some(gone.as_str()), Some(gone.as_str())),
        (Some(gone.as_str()), None),
        (None, None),
        (None, Some(sam.as_str())),
    ] {
        let journal = journal_of(&[("sam_lee", "Sam Lee")]);
        journal.put("work", "sam_lee", source, "plays the cello");
        journal.put("home", "sam_lee", target, "is a dentist");
        let moved = journal.move_named("Sam Lee");
        assert!(moved.is_ok(), "{source:?} into {target:?}: {moved:?}");
        assert_eq!(
            journal.notes("home", "sam_lee"),
            ["is a dentist", "plays the cello"]
        );
        assert!(journal.folders("work").is_empty());
        if let Some(target) = target {
            let target: Value = serde_json::from_str(target).unwrap();
            assert_eq!(
                journal.link("home", "sam_lee")["entity_id"],
                target["entity_id"]
            );
        }
    }
}

#[test]
fn a_typed_name_whose_folder_links_someone_renamed_moves_everything_of_theirs() {
    let journal = journal_of(&[("sam_lee", "Samuel Reed")]);
    let sam = linked("sam_lee");
    journal.put("work", "sam_lee", Some(&sam), "plays the cello");
    journal.put("work", "rel_sam", Some(&sam), "is a dentist");
    journal.put("home", "rel_home", Some(&sam), "has two cats");
    let moved = journal
        .move_with(FacetEntityMoveOptions {
            entity_name: Some("Sam Lee"),
            leave_detached: true,
            ..Default::default()
        })
        .unwrap();
    assert!(moved.left_detached);
    assert_eq!(journal.folders("home"), ["sam_lee"]);
    assert_eq!(
        journal.notes("home", "sam_lee"),
        ["has two cats", "is a dentist", "plays the cello"]
    );
    assert_eq!(journal.folders("work"), ["sam_lee"]);
    assert_eq!(journal.link("work", "sam_lee")["detached"], true);
    assert!(journal.notes("work", "sam_lee").is_empty());
}

#[test]
fn the_link_left_behind_never_replaces_someone_elses() {
    let people = [("ada_2", "Ada Wong"), ("ben_okri", "Ben Okri")];
    let put = |journal: &Journal| {
        journal.put("work", "rel_ada", Some(&linked("ada_2")), "plays the cello");
        journal.put("work", "ada_2", Some(&linked("ben_okri")), "is a dentist");
    };
    let journal = journal_of(&people);
    put(&journal);
    journal.assert_needs_repair("leaving a link", "work", "ada_2", |journal| {
        journal.move_id("ada_2", true)
    });

    // With nothing left behind, there is nothing in the way.
    journal.move_id("ada_2", false).unwrap();
    assert_eq!(journal.notes("home", "ada_2"), ["plays the cello"]);
    assert_eq!(journal.link("work", "ada_2")["entity_id"], "ben_okri");
    assert_eq!(journal.notes("work", "ada_2"), ["is a dentist"]);
}

#[cfg(unix)]
#[test]
fn a_source_that_cant_be_removed_stops_the_move_and_leaves_no_link_behind() {
    use std::os::unix::fs::PermissionsExt;
    let journal = journal_of(&[("ada_wong", "Ada Wong")]);
    let link = linked("ada_wong");
    journal.put("work", "rel_ada", Some(&link), "plays the cello");
    let folder = journal.folder("work", "rel_ada");
    let mode = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    mode(0o555);
    if fs::write(folder.join("probe"), "").is_ok() {
        mode(0o755);
        eprintln!("skipping: a folder that can't be written still was (likely running as root)");
        return;
    }
    let before = journal.facets();
    let moved = journal.move_id("ada_wong", true);
    let after = journal.facets();
    mode(0o755);
    assert!(moved.is_err(), "{moved:?}");
    let work = journal.folder("work", "");
    for (path, bytes) in before.iter().filter(|(path, _)| path.starts_with(&work)) {
        assert_eq!(after.get(path), Some(bytes), "{}", path.display());
    }
    assert_eq!(journal.folders("work"), ["rel_ada"]);

    // Once it can be, the same move finishes and nothing is there twice.
    journal.move_id("ada_wong", true).unwrap();
    assert_eq!(journal.notes("home", "ada_wong"), ["plays the cello"]);
    assert_eq!(journal.folders("work"), ["ada_wong"]);
    assert!(journal.notes("work", "ada_wong").is_empty());
}

#[test]
fn a_move_search_cant_be_told_of_is_still_made() {
    let journal = journal_of(&[("ada_wong", "Ada Wong")]);
    let link = linked("ada_wong");
    journal.put("work", "rel_ada", Some(&link), "plays the cello");
    let index = journal.root().join("indexer");
    let queue = index.join("todo");
    if queue.exists() {
        fs::remove_dir_all(&queue).unwrap();
    }
    fs::create_dir_all(&index).unwrap();
    fs::write(&queue, "a file").unwrap();
    let moved = journal.move_id("ada_wong", true).unwrap();
    assert!(moved.left_detached);
    assert_eq!(journal.notes("home", "ada_wong"), ["plays the cello"]);
    assert_eq!(journal.folders("work"), ["ada_wong"]);
    assert_eq!(journal.link("work", "ada_wong")["detached"], true);
}
