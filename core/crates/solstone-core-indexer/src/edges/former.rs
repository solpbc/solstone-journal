// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the people in the journal used to be called.
//!
//! A day entry, a document or a message names people and links no one. After a
//! rename, what it calls them is a name nobody goes by any more, and it still
//! means them. Each entity's history says what it was called before. A name is
//! only used when it can mean one person: whoever else goes by it, or ever did,
//! leaves it meaning no one.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;
use solstone_core_entity::{
    EntityStoreError, IdentityObservation, RetiredEntities, entity_edge_aliases,
    entity_type_is_person, hidden_participation_ids_for_live, is_non_entity_person_label,
    is_placeholder_name_or_slug, observe_entity_identity, read_retired_entities,
    read_visible_history,
};
use solstone_core_entity_matching::{entity_slug, normalize_resolution_query};

use super::candidates::{JournalEntities, is_owner_self_pronoun};
use super::hidden::spelling;

/// The names people used to go by.
#[derive(Debug, Default)]
pub(super) struct FormerNames {
    /// The folder of whoever went by each name, by its normalized form.
    pub(super) whose: BTreeMap<String, String>,
    /// What couldn't be read, and so has no former names here.
    pub(super) unread: Vec<String>,
}

impl FormerNames {
    /// Read them from every entity's history. `folders` are all the folders
    /// entities are kept in, those whose record can't be read included.
    pub(super) fn read(
        journal: &Path,
        folders: impl IntoIterator<Item = String>,
        (entities, dirs_by_id): &JournalEntities,
    ) -> Self {
        let mut former = Self::default();
        // Whoever can't be read may go by any name.
        for folder in folders {
            if !entities.contains_key(&folder) && is_damaged(journal, &folder) {
                former
                    .unread
                    .push(format!("the entity {folder} can't be read"));
            }
        }
        if let RetiredEntities::Malformed(detail) | RetiredEntities::Unreadable(detail) =
            read_retired_entities(journal)
        {
            former
                .unread
                .push(format!("who was merged or deleted can't be read: {detail}"));
        }
        if !former.unread.is_empty() {
            return former;
        }

        let mut left = Vec::new();
        // Everyone who goes by a name, or ever did, by how it's spelled.
        let mut known_as: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        for (folder, entity) in entities {
            let now = Names::of(entity.get("name"), entity.get("aka"));
            let mut before = names_left(journal, folder).unwrap_or_else(|error| {
                former
                    .unread
                    .push(format!("the history of {folder} can't be read: {error}"));
                BTreeMap::new()
            });
            before.retain(|name, _| !now.hold(name));
            for name in now.each().chain(before.keys()) {
                known_as.entry(spelling(name)).or_default().insert(folder);
            }
            if entity_type_is_person(entity.get("type").and_then(Value::as_str)) {
                let renamed = before.into_iter().filter(|(_, renamed)| *renamed);
                left.extend(renamed.map(|(name, _)| (name, folder)));
            }
        }
        left.retain(|(name, _)| {
            known_as[&spelling(name)].len() == 1
                && !is_placeholder_name_or_slug(name)
                && !is_non_entity_person_label(name)
                && !is_owner_self_pronoun(name)
        });
        if left.is_empty() {
            return former;
        }

        // The id a name makes can be someone's who is gone, or who is now part
        // of someone else.
        let gone = hidden_participation_ids_for_live(journal, &[]);
        let merged: BTreeMap<_, _> =
            entity_edge_aliases(journal, |id| dirs_by_id.get(id).map(String::as_str))
                .into_iter()
                .map(|merge| (merge.raw, merge.canonical))
                .collect();
        let retired = read_retired_entities(journal).merged();
        left.retain(|(name, folder)| {
            let id = entity_slug(name);
            match dirs_by_id.get(&id).or_else(|| merged.get(&id)) {
                Some(holder) => holder == *folder,
                None => !gone.contains(&id) && !retired.contains_key(&id),
            }
        });
        former.whose = (left.into_iter())
            .map(|(name, folder)| (name, folder.clone()))
            .collect();
        former
    }
}

fn is_damaged(journal: &Path, folder: &str) -> bool {
    !matches!(
        observe_entity_identity(journal, folder),
        Ok(IdentityObservation::Present(_) | IdentityObservation::Absent)
    )
}

/// An entity's name and aliases at one time, normalized.
struct Names {
    name: Option<String>,
    aka: BTreeSet<String>,
}

impl Names {
    fn of(name: Option<&Value>, aka: Option<&Value>) -> Self {
        let normalized = |name: &Value| {
            let name = normalize_resolution_query(name.as_str()?);
            (!name.is_empty()).then_some(name)
        };
        let aka = aka.and_then(Value::as_array);
        Self {
            name: name.and_then(normalized),
            aka: aka.into_iter().flatten().filter_map(normalized).collect(),
        }
    }

    fn each(&self) -> impl Iterator<Item = &String> {
        self.name.iter().chain(&self.aka)
    }

    fn hold(&self, name: &str) -> bool {
        self.name.as_deref() == Some(name) || self.aka.contains(name)
    }
}

/// Every name an entity's history takes from it, and whether that was a rename.
///
/// Only the last change that took a name says which. An alias the owner removed
/// was no name of theirs, and one that undoing a change took back was a mistake.
fn names_left(journal: &Path, folder: &str) -> Result<BTreeMap<String, bool>, EntityStoreError> {
    let mut events = read_visible_history(journal, folder)?
        .into_iter()
        .map(|event| Ok((event.sequence()?, event)))
        .collect::<Result<Vec<_>, EntityStoreError>>()?;
    events.sort_by_key(|(sequence, _)| *sequence);
    let mut left = BTreeMap::new();
    for (_, event) in &events {
        let event = event.value();
        let names = |identity: &Value| Names::of(identity.get("name"), identity.get("aka"));
        let (before, after) = (
            names(&event["identity_before"]),
            names(&event["identity_after"]),
        );
        left.retain(|name: &String, _| !before.hold(name) && !after.hold(name));
        let undone = matches!(event["kind"].as_str(), Some("restore" | "merge_undo"));
        for name in before.each().filter(|name| !after.hold(name)) {
            let renamed = !undone && !before.aka.contains(name);
            left.insert(name.clone(), renamed);
        }
    }
    Ok(left)
}
