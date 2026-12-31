// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who the people on an activity are now.
//!
//! An activity keeps each name as it was written down. The entity it's linked to
//! knows what that person is called today, who they were merged into and whether
//! the owner has hidden them. Whatever shows an activity's people, or sends them
//! to an agent or a model, asks here.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use serde_json::Value;
use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys};
use solstone_core_entity::{
    IdentityObservation, JournalEntity, RetiredEntities, entity_edge_aliases,
    hidden_participation_ids_for_live, identity_names, is_placeholder_name_or_slug,
    journal_identity_names, live_journal_entities_with_malformed_check, observe_entity_identity,
    polite_guards_from_entities, read_retired_entities,
};
use solstone_core_entity_matching::{
    EntityNameCandidate, KindKeys, NameOf, entity_slug, entity_type_is_person,
    entity_type_is_place, id_name_slug, normalize_resolution_query, written_entity_id,
};
use solstone_core_journal_io::{DirEntryKind, list_dir_entries};

use crate::store::list_facet_directories;

/// Someone an activity names, as the reader may see them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedPerson {
    /// The entity they are now, merges followed. A place's id is left out: no one
    /// takes part as a place, so only the name says who it was.
    pub entity_id: Option<String>,
    /// What they're called now, or the name as written when no entity says. It
    /// can be a placeholder such as "Speaker 2": an unnamed voice.
    pub name: String,
}

/// Someone named by one or more entries of an activity, or of its copies in
/// several facets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EachPerson {
    pub person: NamedPerson,
    /// The names they were written down with, each once.
    pub written: Vec<String>,
    /// The entries that name them, by position.
    pub entries: Vec<usize>,
}

/// Each person `named` holds, once, in the order first named. Each entry is the
/// name as written and who that is. Whoever is linked in one entry and only
/// written in another is one person when the names say so, by either the name
/// as written or the one they have now.
pub fn each_person(named: impl IntoIterator<Item = (String, NamedPerson)>) -> Vec<EachPerson> {
    let named: Vec<_> = named.into_iter().collect();
    let mut linked = HashMap::new();
    for (written, person) in &named {
        if let Some(id) = &person.entity_id {
            for name in [written, &person.name] {
                linked.entry(key(name)).or_insert((id, &person.name));
            }
        }
    }
    let mut places = HashMap::new();
    let mut people: Vec<EachPerson> = Vec::new();
    for (at, (written, person)) in named.iter().enumerate() {
        let someone = match &person.entity_id {
            Some(id) => Some((id, &person.name)),
            None => linked.get(&key(&person.name)).copied(),
        };
        let place = match someone {
            Some((id, _)) => (true, id.clone()),
            None => (false, key(&person.name)),
        };
        let index = *places.entry(place).or_insert_with(|| {
            people.push(EachPerson {
                person: NamedPerson {
                    entity_id: someone.map(|(id, _)| id.clone()),
                    name: someone.map_or(&person.name, |(_, name)| name).clone(),
                },
                written: Vec::new(),
                entries: Vec::new(),
            });
            people.len() - 1
        });
        let each = &mut people[index];
        each.entries.push(at);
        if !each.written.contains(written) {
            each.written.push(written.clone());
        }
    }
    people
}

/// The journal's entities as an activity's people are read against them. Each
/// load reads every entity, so a request loads it once.
#[derive(Debug)]
pub struct ActivityPeople {
    journal: PathBuf,
    /// `None` when the entities can't be read, so nobody can say who is hidden.
    entities: Option<Entities>,
    /// What each facet keeps hidden, `None` where that can't be read.
    facets: Mutex<BTreeMap<String, Option<HiddenKeys>>>,
    /// The id each merged one leads to, `None` when what was merged can't be
    /// read. Read for the first id no entity has.
    merges: OnceLock<Option<HashMap<String, String>>>,
}

#[derive(Debug, Default)]
struct Entities {
    /// Everyone who can take part, by id, with their name.
    people: BTreeMap<String, String>,
    /// The ids of the people and things the owner hid.
    hidden: BTreeSet<String>,
    /// Ids that name no one who takes part: the owner, a company, somebody
    /// deleted.
    not_counted: BTreeSet<String>,
    places: BTreeSet<String>,
    /// The folders whose record can't be read.
    damaged: BTreeSet<String>,
    /// What the people who aren't hidden go by, normalized.
    people_names: HashSet<String>,
    /// What anything that isn't hidden goes by, normalized.
    shown_names: HashSet<String>,
    /// What everyone and everything the owner hid goes by, in any facet or none.
    hidden_names: KindKeys,
}

/// Whose an id is.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Whose {
    /// A visible person's, with the id they have now.
    Person(String),
    Hidden,
    NotCounted,
    Place,
    /// Of someone whose record, or whose merge, can't be read.
    CantTell,
    /// The journal has no record of it.
    NoRecord,
}

impl ActivityPeople {
    /// Read the journal's entities as they are now.
    pub fn load(journal_root: &Path) -> Self {
        Self::of(
            journal_root,
            live_journal_entities_with_malformed_check(journal_root).ok(),
        )
    }

    /// [`Self::load`] for a caller that has just read the entities with
    /// [`live_journal_entities_with_malformed_check`]. `None` when it couldn't.
    pub fn of(journal_root: &Path, read: Option<(Vec<(String, JournalEntity)>, bool)>) -> Self {
        Self {
            journal: journal_root.to_path_buf(),
            entities: read.and_then(|(live, damaged)| Entities::of(journal_root, live, damaged)),
            facets: Mutex::default(),
            merges: OnceLock::new(),
        }
    }

    /// Who the owner sees for a name on their own activity, or `None` when it's
    /// left out. When nobody can say who it is, the owner sees it as written.
    pub fn for_owner(&self, written: &str, entity_id: Option<&str>) -> Option<NamedPerson> {
        let (written, entity_id) = trimmed(written, entity_id);
        let Some(entities) = &self.entities else {
            return as_written(written, entity_id);
        };
        match entity_id.map(|id| self.whose(entities, id)) {
            Some(Whose::Person(id)) => Some(entities.person(id, written)),
            Some(Whose::Hidden | Whose::NotCounted) => None,
            Some(Whose::Place) if !entities.is_someone(written) => None,
            Some(Whose::Place) => as_written(written, None),
            Some(Whose::CantTell | Whose::NoRecord) | None => as_written(written, entity_id),
        }
    }

    /// Who an agent or a model may see for a name on an activity in `facet`, or
    /// `None` when it's left out. Whoever may be hidden is left out too: a name
    /// that went out can't be taken back.
    ///
    /// Without a facet, what any facet hides is left out.
    pub fn for_agents(
        &self,
        facet: Option<&str>,
        written: &str,
        entity_id: Option<&str>,
    ) -> Option<NamedPerson> {
        let (written, entity_id) = trimmed(written, entity_id);
        let Some(entities) = &self.entities else {
            // A placeholder names nobody, whoever it's linked to.
            return is_placeholder_name_or_slug(written)
                .then(|| as_written(written, None))
                .flatten();
        };
        let entity_id = match entity_id.map(|id| self.whose(entities, id)) {
            Some(Whose::Person(id)) => return Some(entities.person(id, written)),
            Some(Whose::Hidden | Whose::NotCounted | Whose::CantTell) => return None,
            Some(Whose::Place) if !entities.is_someone(written) => return None,
            Some(Whose::Place) => None,
            Some(Whose::NoRecord) | None => entity_id,
        };
        let withheld = [Some(written), entity_id]
            .into_iter()
            .flatten()
            .any(|name| self.withholds(entities, facet, name, Some("Person")));
        if withheld {
            None
        } else {
            as_written(written, entity_id)
        }
    }

    /// Whether a name on an activity in `facet` is, or may be, of someone or
    /// something the owner hid. The owner, a company and somebody deleted aren't.
    /// A name that something visible has too isn't: nothing says which it's of.
    ///
    /// Without a facet, what any facet hides counts.
    pub fn hides(&self, facet: Option<&str>, written: &str, entity_id: Option<&str>) -> bool {
        self.hides_as(facet, written, entity_id, None)
    }

    /// [`Self::hides`] for the name of someone, such as who took part. A visible
    /// place of that name says nothing about them.
    pub fn hides_person(
        &self,
        facet: Option<&str>,
        written: &str,
        entity_id: Option<&str>,
    ) -> bool {
        self.hides_as(facet, written, entity_id, Some("Person"))
    }

    fn hides_as(
        &self,
        facet: Option<&str>,
        written: &str,
        entity_id: Option<&str>,
        entity_type: Option<&str>,
    ) -> bool {
        let (written, entity_id) = trimmed(written, entity_id);
        let Some(entities) = &self.entities else {
            return true;
        };
        match entity_id.map(|id| self.whose(entities, id)) {
            Some(Whose::Person(_) | Whose::NotCounted) => false,
            Some(Whose::Hidden | Whose::CantTell) => true,
            Some(Whose::Place | Whose::NoRecord) | None => [Some(written), entity_id]
                .into_iter()
                .flatten()
                .any(|name| self.withholds(entities, facet, name, entity_type)),
        }
    }

    /// Whether a name nothing links, of a thing of `entity_type`, is hidden or
    /// may be. Nothing says what it's of when the type is `None`.
    fn withholds(
        &self,
        entities: &Entities,
        facet: Option<&str>,
        name: &str,
        entity_type: Option<&str>,
    ) -> bool {
        if name.is_empty() {
            return false;
        }
        let Some(hidden_here) = self.facet_hides(facet, name, entity_type) else {
            return !is_placeholder_name_or_slug(name);
        };
        let shown = match entity_type {
            Some(_) => &entities.people_names,
            None => &entities.shown_names,
        };
        if shown.contains(&key(name)) {
            return false;
        }
        let asked = entity_type.map_or(NameOf::UNKNOWN, |kind| NameOf::typed(Some(kind)));
        hidden_here
            || entities.hidden_names.cover(name, asked)
            || entities.reads_like_damaged(name)
            || (written_entity_id(name) == name
                && matches!(self.whose(entities, name), Whose::Hidden | Whose::CantTell))
    }

    /// Whether `facet` hides `name`, or any facet does when it's `None`. `None`
    /// when that can't be read.
    fn facet_hides(
        &self,
        facet: Option<&str>,
        name: &str,
        entity_type: Option<&str>,
    ) -> Option<bool> {
        let every;
        let facets = match facet {
            Some(facet) => vec![facet],
            None => {
                every = list_facet_directories(&self.journal).ok()?;
                every.iter().map(String::as_str).collect()
            }
        };
        let mut read = self.facets.lock().unwrap_or_else(PoisonError::into_inner);
        let mut hidden = false;
        for facet in facets {
            let keys = read.entry(facet.to_owned()).or_insert_with(|| {
                facet_hidden_keys(&self.journal, facet)
                    .map_err(|error| log::warn!("activity people: {error}"))
                    .ok()
            });
            hidden |= keys.as_ref()?.is_hidden_typed(name, entity_type);
        }
        Some(hidden)
    }

    /// Whose `id` is, a merge followed to where it ends.
    fn whose(&self, entities: &Entities, id: &str) -> Whose {
        if let Some(whose) = entities.whose(id) {
            return whose;
        }
        let merges = self.merges.get_or_init(|| {
            if let RetiredEntities::Malformed(detail) | RetiredEntities::Unreadable(detail) =
                read_retired_entities(&self.journal)
            {
                log::warn!("activity people: merged people can't be read: {detail}");
                return None;
            }
            let ends = entity_edge_aliases(&self.journal, |id| entities.known(id));
            Some(
                ends.into_iter()
                    .map(|end| (end.raw, end.canonical))
                    .collect(),
            )
        });
        match merges {
            None => Whose::CantTell,
            Some(merges) => (merges.get(id))
                .and_then(|end| entities.whose(end))
                .unwrap_or(Whose::NoRecord),
        }
    }
}

impl Entities {
    /// `None` when the entities, or which of their records are damaged, can't be
    /// read.
    fn of(journal_root: &Path, live: Vec<(String, JournalEntity)>, damaged: bool) -> Option<Self> {
        // A file where the folder belongs reads as no entities.
        let folder = journal_root.join("entities");
        if fs::metadata(&folder).is_ok_and(|found| !found.is_dir()) {
            return None;
        }
        let mut entities = Self::default();
        if damaged {
            let read: BTreeSet<&str> = live.iter().map(|(folder, _)| folder.as_str()).collect();
            entities.damaged = list_dir_entries(&folder)
                .ok()?
                .into_iter()
                .filter(|entry| entry.kind == DirEntryKind::Directory)
                .map(|entry| entry.name.to_string_lossy().into_owned())
                .filter(|folder| !read.contains(folder.as_str()))
                .filter(|folder| {
                    !matches!(
                        observe_entity_identity(journal_root, folder),
                        Ok(IdentityObservation::Present(_) | IdentityObservation::Absent)
                    )
                })
                .collect();
        }
        entities.not_counted = hidden_participation_ids_for_live(journal_root, &live);
        for (folder, entity) in &live {
            let names: Vec<_> = identity_names(&entity.value).map(key).collect();
            if entity.is_blocked() {
                entities.hidden.extend([folder.clone(), entity.id.clone()]);
                continue;
            }
            entities.shown_names.extend(names.iter().cloned());
            if entity_type_is_place(entity.entity_type()) {
                entities.places.insert(entity.id.clone());
            } else if !entities.not_counted.contains(&entity.id) {
                entities.people_names.extend(names);
                let name = entity.value.get("name").and_then(Value::as_str);
                (entities.people).insert(entity.id.clone(), name.unwrap_or_default().to_owned());
            }
        }
        for names in [&mut entities.people_names, &mut entities.shown_names] {
            names.remove("");
        }
        // A folder can be another entity's id.
        for (_, entity) in &live {
            if !entity.is_blocked() {
                entities.hidden.remove(&entity.id);
            }
        }
        if !entities.hidden.is_empty() {
            entities.hidden_names = hidden_names(journal_root, live);
        }
        Some(entities)
    }

    /// `id` when it's one the journal knows, whoever's it is.
    fn known(&self, id: &str) -> Option<&str> {
        let ids = [&self.hidden, &self.places, &self.not_counted, &self.damaged];
        (self.people.get_key_value(id).map(|(id, _)| id))
            .or_else(|| ids.into_iter().find_map(|ids| ids.get(id)))
            .map(String::as_str)
    }

    fn whose(&self, id: &str) -> Option<Whose> {
        if self.people.contains_key(id) {
            Some(Whose::Person(id.to_owned()))
        } else if self.hidden.contains(id) {
            Some(Whose::Hidden)
        } else if self.places.contains(id) {
            Some(Whose::Place)
        } else if self.not_counted.contains(id) {
            Some(Whose::NotCounted)
        } else if self.damaged.contains(id) {
            Some(Whose::CantTell)
        } else {
            None
        }
    }

    /// Whether a visible person goes by `name`.
    fn is_someone(&self, name: &str) -> bool {
        self.people_names.contains(&key(name))
    }

    /// A visible person, by the name they have now.
    fn person(&self, id: String, written: &str) -> NamedPerson {
        let name = self.people.get(&id).map(|name| name.trim());
        let name = name.filter(|name| !name.is_empty()).unwrap_or(written);
        NamedPerson {
            name: if name.is_empty() { &id } else { name }.to_owned(),
            entity_id: Some(id),
        }
    }

    /// Whether `name` reads like the folder of a damaged record. Folders are
    /// named for whoever is in them, and that may be someone hidden.
    fn reads_like_damaged(&self, name: &str) -> bool {
        !self.damaged.is_empty() && {
            let slug = entity_slug(name);
            (self.damaged.iter()).any(|folder| folder == name || id_name_slug(folder) == slug)
        }
    }
}

/// The names of everyone and everything the owner hid, matched as a facet
/// matches the names of those linked there.
fn hidden_names(journal_root: &Path, live: Vec<(String, JournalEntity)>) -> KindKeys {
    let live: Vec<_> = live.into_iter().map(|(_, entity)| entity).collect();
    let owner_names = journal_identity_names(journal_root);
    let guards = polite_guards_from_entities(&live, owner_names.iter().map(String::as_str));
    let mut keys = KindKeys::default();
    for entity in live.iter().filter(|entity| entity.is_blocked()) {
        let names = entity.resolution_entity();
        let candidate = EntityNameCandidate {
            id: names.id,
            name: names.name,
            aka: names.aka,
            emails: names.emails,
        };
        let keys = keys.of(entity.entity_type());
        if entity_type_is_person(entity.entity_type()) {
            keys.add_candidate_with_polite_filter(&candidate, |base| {
                guards.allows_polite_base(true, entity.is_principal(), base)
            });
        } else {
            keys.add_candidate_without_polite(&candidate);
        }
    }
    keys.of(Some("Person")).leave_to_others(&guards);
    keys
}

/// The name as written, or the id when there is none.
fn as_written(written: &str, entity_id: Option<&str>) -> Option<NamedPerson> {
    let name = Some(written)
        .filter(|name| !name.is_empty())
        .or(entity_id)?;
    Some(NamedPerson {
        entity_id: entity_id.map(str::to_owned),
        name: name.to_owned(),
    })
}

fn trimmed<'a>(written: &'a str, entity_id: Option<&'a str>) -> (&'a str, Option<&'a str>) {
    let entity_id = entity_id.map(str::trim).filter(|id| !id.is_empty());
    (written.trim(), entity_id)
}

fn key(name: &str) -> String {
    normalize_resolution_query(name)
}

#[cfg(test)]
#[path = "activity_people_tests.rs"]
mod tests;
