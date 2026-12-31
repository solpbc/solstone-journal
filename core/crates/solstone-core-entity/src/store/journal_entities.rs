// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Journal-entity enumeration, one entity per effective id.

use std::path::Path;

use serde_json::Value;

use crate::EntityResolutionEntity;

use super::error::EntityStoreError;
use super::lifecycle::value_is_truthy;

/// One directly enumerated journal entity and its durable identity payload.
#[derive(Debug, Clone, PartialEq)]
pub struct JournalEntity {
    /// Effective written-or-directory entity ID.
    pub id: String,
    /// Full durable identity object with its effective ID stamped into `id`.
    pub value: Value,
}

impl JournalEntity {
    /// Return the raw entity type when it is a string.
    pub fn entity_type(&self) -> Option<&str> {
        self.value.get("type").and_then(Value::as_str)
    }

    /// Return whether the durable identity is the journal principal: a
    /// `Person` marked `is_principal: true` (see `identity_is_principal`).
    pub fn is_principal(&self) -> bool {
        super::lifecycle::identity_is_principal(&self.value)
    }

    /// Return whether the durable identity is blocked.
    pub fn is_blocked(&self) -> bool {
        self.value.get("blocked").is_some_and(value_is_truthy)
    }

    /// Project this durable record into the name-resolution candidate shape.
    pub fn resolution_entity(&self) -> EntityResolutionEntity {
        EntityResolutionEntity {
            id: Some(self.id.clone()),
            name: string_field(&self.value, "name"),
            aka: string_list_field(&self.value, "aka"),
            emails: string_list_field(&self.value, "emails"),
            blocked: self.is_blocked(),
        }
    }
}

/// Return whether this entity may be used as an active speaker identity.
///
/// A Person named with a placeholder such as "Speaker 2" stands for someone a
/// moment never named, so it never identifies a voice.
pub fn is_admissible_person(entity: &JournalEntity) -> bool {
    entity.entity_type() == Some("Person")
        && !entity.is_blocked()
        && !entity
            .value
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(is_placeholder_name)
}

/// Return whether an entity name is a placeholder label, not a name.
pub fn is_placeholder_name(name: &str) -> bool {
    super::review_policy::is_placeholder_query(
        &solstone_core_entity_matching::normalize_resolution_query(name),
    )
}

/// Return whether an entity name or its normalized slug form is a placeholder label.
///
/// Catches underscore and punctuation forms such as `"speaker_1"`, `"SPEAKER_01"`,
/// `"Speaker-1"`, `"Speaker 1:"`, and `"unknown_speaker"` whose entity slugs collide
/// with placeholder entity ids even when `normalize_resolution_query` keeps punctuation.
pub fn is_placeholder_name_or_slug(name: &str) -> bool {
    if is_placeholder_name(name) {
        return true;
    }
    let slug = solstone_core_entity_matching::entity_slug(name);
    !slug.is_empty() && is_placeholder_name(&slug.replace('_', " "))
}

/// Return whether a `Person` name is an owner self-pronoun or generic
/// non-name role label rather than a real person's name.
pub fn is_non_entity_person_label(name: &str) -> bool {
    let matches_label = |candidate: &str| {
        matches!(
            candidate,
            "you"
                | "yourself"
                | "me"
                | "myself"
                | "i"
                | "owner"
                | "the owner"
                | "user"
                | "the user"
                | "assistant"
                | "ai assistant"
                | "your agent"
                | "someone"
                | "somebody"
                | "anyone"
                | "nobody"
                | "another person"
                | "stranger"
                | "visitor"
                | "guest"
                | "person"
                | "man"
                | "woman"
                | "narrator"
                | "announcer"
                | "interviewer"
        )
    };
    let normalized = solstone_core_entity_matching::normalize_resolution_query(name);
    if matches_label(normalized.as_str()) {
        return true;
    }
    // Fold ASCII separators/punctuation (e.g. "your_agent", "the-owner", "You:")
    // without ever transliterating non-ASCII or diacritic personal names via unidecode.
    if name.is_ascii() {
        let slug = solstone_core_entity_matching::entity_slug(name);
        return !slug.is_empty() && matches_label(slug.replace('_', " ").as_str());
    }
    false
}

/// The journal's entities, one per effective id, in id order: the entity the
/// identity map resolves each id to. Of two folders claiming one id, only that
/// one is listed; the map reports the other. A missing, damaged or unreadable
/// identity holds no entity. A failure listing `entities/` is returned.
pub fn load_all_journal_entities(
    journal_root: &Path,
) -> Result<Vec<JournalEntity>, EntityStoreError> {
    load_all_journal_entities_in(journal_root, solstone_core_cli_copy::ENGLISH)
}

/// Enumerate the same identities, reporting unreadable folders in the calling
/// command's language.
pub fn load_all_journal_entities_in(
    journal_root: &Path,
    locale: &str,
) -> Result<Vec<JournalEntity>, EntityStoreError> {
    Ok(live_journal_entities_in(journal_root, locale)?
        .into_iter()
        .map(|(_, entity)| entity)
        .collect())
}

/// Like `load_all_journal_entities`, with the folder that holds each entity.
pub fn live_journal_entities(
    journal_root: &Path,
) -> Result<Vec<(String, JournalEntity)>, EntityStoreError> {
    live_journal_entities_in(journal_root, solstone_core_cli_copy::ENGLISH)
}

/// Read all live journal entities and their resolved folder names in a single
/// pass without logging malformed entity directory slugs. Returns whether any
/// entity identity record was malformed so privacy-sensitive callers can fail
/// closed.
pub fn live_journal_entities_with_malformed_check(
    journal_root: &Path,
) -> Result<(Vec<(String, JournalEntity)>, bool), EntityStoreError> {
    let (groups, has_malformed) = super::map::observe_identity_groups(journal_root)?;
    let entities = groups
        .into_iter()
        .filter_map(|(id, members)| {
            let (dir, identity) = members.into_iter().next()?;
            Some((
                dir,
                JournalEntity {
                    id,
                    value: identity.value().clone(),
                },
            ))
        })
        .collect();
    Ok((entities, has_malformed))
}

fn live_journal_entities_in(
    journal_root: &Path,
    locale: &str,
) -> Result<Vec<(String, JournalEntity)>, EntityStoreError> {
    let (groups, losers) = super::map::identity_groups_in(journal_root, locale)?;
    for loser in losers {
        if let super::map::IdentityMapLoserReason::Malformed { message } = loser.reason {
            log::warn!(
                "{}",
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.share.provider.entity.invalid",
                    [("entity", &loser.entity_dir), ("detail", &message)],
                )
            );
        }
    }
    Ok(groups
        .into_iter()
        .filter_map(|(id, members)| {
            let (dir, identity) = members.into_iter().next()?;
            Some((
                dir,
                JournalEntity {
                    id,
                    value: identity.value().clone(),
                },
            ))
        })
        .collect())
}

/// Every folder's readable entity, collision losers included, in id order
/// and, within an id, the entity the identity map resolves it to first: for a
/// caller that must account for each folder, such as an import reading
/// another journal. A lookup by id wants `load_all_journal_entities`.
/// Resolved `entity_id -> (winner_entity_dir, identity_json)` lookup built from
/// a single scan of `entities/*/identity.json`.
pub type ResolvedEntityIdentities = std::collections::HashMap<String, (String, Value)>;

pub fn every_journal_entity(journal_root: &Path) -> Result<Vec<JournalEntity>, EntityStoreError> {
    let (entities, _) = every_journal_entity_with_resolved_identities(journal_root)?;
    Ok(entities)
}

/// Read every journal entity once, returning both the flat entity list and the
/// resolved `entity_id -> (winner_entity_dir, identity_json)` map so callers
/// avoid re-scanning `entities/*/identity.json` per facet.
pub fn every_journal_entity_with_resolved_identities(
    journal_root: &Path,
) -> Result<(Vec<JournalEntity>, ResolvedEntityIdentities), EntityStoreError> {
    let (groups, _) = super::map::identity_groups(journal_root)?;
    let mut resolved = std::collections::HashMap::with_capacity(groups.len());
    let mut entities = Vec::with_capacity(groups.len());
    for (id, members) in groups {
        if let Some((winner_dir, winner_identity)) = members.first() {
            resolved.insert(
                id.clone(),
                (winner_dir.clone(), winner_identity.value().clone()),
            );
        }
        for (_, identity) in members {
            entities.push(JournalEntity {
                id: id.clone(),
                value: identity.value().clone(),
            });
        }
    }
    Ok((entities, resolved))
}

fn string_field(value: &Value, field: &str) -> String {
    value
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn string_list_field(value: &Value, field: &str) -> Vec<String> {
    value
        .get(field)
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub use solstone_core_entity_matching::{entity_type_is_person, entity_type_is_place};

/// The names saved for an entity: its own, then its aliases.
pub fn identity_names(identity: &Value) -> impl Iterator<Item = &str> {
    let aliases = identity.get("aka").and_then(Value::as_array);
    identity
        .get("name")
        .into_iter()
        .chain(aliases.into_iter().flatten())
        .filter_map(Value::as_str)
}

/// The live entities by id, to tell whose an id is.
pub struct LiveTypes<'a> {
    by_id: std::collections::BTreeMap<&'a str, &'a JournalEntity>,
    /// The same entities by their names as written, letter case aside.
    named: std::collections::BTreeMap<String, Vec<&'a JournalEntity>>,
    entities: &'a [JournalEntity],
    people: solstone_core_entity_matching::PersonNames,
}

impl<'a> LiveTypes<'a> {
    pub fn of(entities: &'a [JournalEntity]) -> Self {
        let mut people = solstone_core_entity_matching::PersonNames::default();
        for (index, entity) in entities
            .iter()
            .enumerate()
            .filter(|(_, e)| entity_type_is_person(e.entity_type()) && !e.is_blocked())
        {
            if let Some(name) = entity.value["name"].as_str() {
                people.add(name, index, true);
            }
            for aka in entity.value["aka"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                people.add(aka, index, false);
            }
        }
        let by_id: std::collections::BTreeMap<_, _> =
            entities.iter().map(|e| (e.id.as_str(), e)).collect();
        let mut named = std::collections::BTreeMap::<_, Vec<_>>::new();
        for entity in by_id.values() {
            if let Some(name) = entity.value["name"]
                .as_str()
                .filter(|name| !name.trim().is_empty())
            {
                named
                    .entry(solstone_core_entity_matching::normalize_resolution_query(
                        name,
                    ))
                    .or_default()
                    .push(*entity);
            }
        }
        Self {
            by_id,
            named,
            entities,
            people,
        }
    }

    /// Older journals can omit the type. Voice eligibility is stricter.
    pub fn is_named_person(&self, id: &str) -> bool {
        self.by_id.get(id).is_some_and(|e| {
            entity_type_is_person(e.entity_type()) && !e.is_blocked() && !e.is_principal()
        })
    }

    pub fn review_people(&self, name: &str) -> Vec<EntityResolutionEntity> {
        self.people
            .review_pool(name)
            .into_iter()
            .map(|i| self.entities[i].resolution_entity())
            .collect()
    }

    pub fn possible_people(&self, name: &str) -> Vec<EntityResolutionEntity> {
        match self.people.possible(name) {
            Some(solstone_core_entity_matching::EntityNameMatchOutcome::Ambiguous {
                candidate_indices,
                ..
            }) => candidate_indices
                .into_iter()
                .map(|i| self.entities[i].resolution_entity())
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Whether `id` is a place's, which no person's name or voice stands for.
    pub fn is_place(&self, id: &str) -> bool {
        self.by_id
            .get(id)
            .is_some_and(|entity| entity_type_is_place(entity.entity_type()))
    }

    /// The entity id a day's detected row stands for. A row's own id is only
    /// its name's slug, whatever the row is about: a place is saved under
    /// another id, and the slug can be the id of a person of the same name.
    ///
    /// The entity with the row's name, a person for a person's row and anything
    /// else for the rest, the nearest type first and then the one with an id the
    /// name has. `None` when that leaves several. When nobody has the name, one
    /// that holds an id it has, else the id it would be saved under. `None` when
    /// that id is taken by one it can't be about and no single other entity has
    /// the name.
    pub fn row_entity_id(
        &self,
        row_id: Option<&str>,
        name: &str,
        entity_type: Option<&str>,
    ) -> Option<String> {
        use solstone_core_entity_matching::{
            NameSpelling, SpellingRelation, ids_for_name, normalize_resolution_query, type_distance,
        };

        let row_id = row_id.filter(|id| !id.is_empty())?;
        let person = entity_type_is_person(entity_type).then(|| NameSpelling::new(name));
        if person.is_some() {
            use solstone_core_entity_matching::EntityNameMatchOutcome;
            match self.people.exact(name).or_else(|| self.people.same(name)) {
                Some(EntityNameMatchOutcome::Matched {
                    candidate_index, ..
                }) => return Some(self.entities[candidate_index].id.clone()),
                Some(_) => return None,
                None if self.people.possible(name).is_some() => return None,
                _ => {}
            }
        }
        let mut ids = ids_for_name(name, entity_type);
        if !ids.iter().any(|id| id == row_id) {
            ids.insert(0, row_id.to_owned());
        }
        let distance = |entity: &JournalEntity| type_distance(entity_type, entity.entity_type());
        let named = self
            .named
            .get(&normalize_resolution_query(name))
            .map_or(&[][..], Vec::as_slice);
        // A row's id can be one that an entity kept from another name, so
        // whoever has the name now comes first.
        let mut own_side: Vec<_> = named
            .iter()
            .filter(|entity| {
                entity_type_is_person(entity.entity_type()) == entity_type_is_person(entity_type)
            })
            .map(|entity| {
                let order = ids.iter().position(|id| *id == entity.id);
                ((distance(entity), order.unwrap_or(ids.len())), *entity)
            })
            .collect();
        own_side.sort_by_key(|(near, _)| *near);
        if let [(first, nearest), rest @ ..] = own_side.as_slice() {
            let alone = rest.first().is_none_or(|(second, _)| first != second);
            return alone.then(|| nearest.id.clone());
        }
        // Two people's names can have one id. It is the row's only when its
        // holder can be the person named.
        let only_shares_id = |entity: &JournalEntity| {
            person.as_ref().is_some_and(|person| {
                entity_type_is_person(entity.entity_type())
                    && person.to_id_holder(identity_names(&entity.value)) == SpellingRelation::Apart
            })
        };
        let saved = ids
            .iter()
            .enumerate()
            .filter_map(|(order, id)| {
                let entity = self.by_id.get(id.as_str())?;
                Some((distance(entity).filter(|_| !only_shares_id(entity))?, order))
            })
            .min();
        if let Some((_, order)) = saved {
            return Some(ids.swap_remove(order));
        }
        let own = ids.swap_remove(0);
        if !self.by_id.contains_key(own.as_str()) {
            return Some(own);
        }
        let mut named = named.iter().filter(|entity| distance(entity).is_some());
        let first = named.next()?;
        named.next().is_none().then(|| first.id.clone())
    }
}

/// Whether `value` is a person who isn't hidden and has a name.
pub(super) fn is_shown_person(value: &Value) -> bool {
    let text = |key| value.get(key).and_then(Value::as_str);
    entity_type_is_person(text("type"))
        && !value.get("blocked").is_some_and(value_is_truthy)
        && text("name").is_some_and(|name| !name.is_empty() && !is_placeholder_name(name))
}

pub(super) fn record_entity_value_into_polite_guards(
    guards: &mut solstone_core_entity_matching::PoliteGuards,
    value: &Value,
) {
    if !entity_type_is_person(value.get("type").and_then(Value::as_str)) {
        return;
    }
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let aka = value
        .get("aka")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    if value.get("blocked").is_some_and(value_is_truthy) {
        guards.record_blocked_person_forms(std::iter::once(name).chain(aka));
    } else if is_shown_person(value) {
        guards.record_saved_person(
            super::lifecycle::identity_is_principal(value),
            std::iter::once(name).chain(aka),
        );
    }
}

fn record_owner_names_into_polite_guards<'a, I>(
    guards: &mut solstone_core_entity_matching::PoliteGuards,
    owner_names: I,
) where
    I: IntoIterator<Item = &'a str>,
{
    guards.record_person_forms(
        true,
        owner_names.into_iter().map(str::trim).filter(|name| {
            !name.is_empty() && !is_placeholder_name(name) && !is_non_entity_person_label(name)
        }),
    );
}

/// Build whole-journal Layer A [`solstone_core_entity_matching::PoliteGuards`]
/// from `entities` plus configured owner names.
///
/// Live `Person` entities (including legacy records whose `type` is missing or
/// empty) populate `conflicting_titles` and either `principal_polite_bases` or
/// `other_person_guard_bases`. Blocked `Person` entities still populate
/// `conflicting_titles` so a blocked titled person alongside a live colleague
/// carrying a different title never hides or matches polite variants. Configured
/// owner names populate `principal_polite_bases` even before a principal entity
/// exists on disk.
pub fn polite_guards_from_entities<'a, I>(
    entities: &[JournalEntity],
    owner_names: I,
) -> solstone_core_entity_matching::PoliteGuards
where
    I: IntoIterator<Item = &'a str>,
{
    let mut guards = solstone_core_entity_matching::PoliteGuards::new();
    for entity in entities {
        record_entity_value_into_polite_guards(&mut guards, &entity.value);
    }
    record_owner_names_into_polite_guards(&mut guards, owner_names);
    guards
}

/// Build whole-journal Layer A [`solstone_core_entity_matching::PoliteGuards`]
/// from a preloaded map of [`super::IdentitySnapshot`] records plus configured
/// owner names.
pub fn polite_guards_from_identities<'a, I>(
    identities: &std::collections::HashMap<String, super::IdentitySnapshot>,
    owner_names: I,
) -> solstone_core_entity_matching::PoliteGuards
where
    I: IntoIterator<Item = &'a str>,
{
    let mut guards = solstone_core_entity_matching::PoliteGuards::new();
    for identity in identities.values() {
        record_entity_value_into_polite_guards(&mut guards, identity.value());
    }
    record_owner_names_into_polite_guards(&mut guards, owner_names);
    guards
}

/// Build whole-journal Layer A [`solstone_core_entity_matching::PoliteGuards`]
/// from [`ResolvedEntityIdentities`] plus configured owner names.
pub fn polite_guards_from_resolved<'a, I>(
    resolved: &ResolvedEntityIdentities,
    owner_names: I,
) -> solstone_core_entity_matching::PoliteGuards
where
    I: IntoIterator<Item = &'a str>,
{
    let mut guards = solstone_core_entity_matching::PoliteGuards::new();
    for (_, value) in resolved.values() {
        record_entity_value_into_polite_guards(&mut guards, value);
    }
    record_owner_names_into_polite_guards(&mut guards, owner_names);
    guards
}

/// Load whole-journal Layer A [`solstone_core_entity_matching::PoliteGuards`]
/// from `entities/` and `config/journal.json`.
pub fn load_journal_polite_guards(
    journal_root: &Path,
) -> Result<solstone_core_entity_matching::PoliteGuards, EntityStoreError> {
    let entities = load_all_journal_entities(journal_root)?;
    let owner_names = super::create::journal_identity_names(journal_root);
    Ok(polite_guards_from_entities(
        &entities,
        owner_names.iter().map(String::as_str),
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::disallowed_methods)]

    use serde_json::json;

    use super::{JournalEntity, is_admissible_person, live_journal_entities_with_malformed_check};

    #[test]
    fn live_journal_entities_with_malformed_check_flags_corrupt_and_non_object_json() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("entities/maya")).unwrap();
        std::fs::write(
            root.join("entities/maya/entity.json"),
            r#"{"id":"maya","name":"Maya","type":"Person"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(root.join("entities/empty")).unwrap();

        let (entities, malformed) = live_journal_entities_with_malformed_check(root).unwrap();
        assert!(!malformed);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].0, "maya");

        std::fs::create_dir_all(root.join("entities/corrupt")).unwrap();
        std::fs::write(root.join("entities/corrupt/entity.json"), b"{ bad json").unwrap();
        let (entities, malformed) = live_journal_entities_with_malformed_check(root).unwrap();
        assert!(malformed);
        assert_eq!(entities.len(), 1);

        std::fs::write(root.join("entities/corrupt/entity.json"), b"[]").unwrap();
        let (_, malformed) = live_journal_entities_with_malformed_check(root).unwrap();
        assert!(malformed);
    }

    #[test]
    fn admissible_person_requires_an_unblocked_exact_person_type() {
        let entity = |value| JournalEntity {
            id: "entity".to_owned(),
            value,
        };

        assert!(is_admissible_person(&entity(json!({"type":"Person"}))));
        assert!(!is_admissible_person(&entity(json!({"type":"Tool"}))));
        assert!(!is_admissible_person(&entity(json!({"type":"person"}))));
        assert!(!is_admissible_person(&entity(
            json!({"type":"Person","blocked":true})
        )));
        assert!(!is_admissible_person(&entity(json!({}))));
        assert!(is_admissible_person(&entity(
            json!({"type":"Person","name":"Ada Lovelace"})
        )));
        for name in ["Speaker 3", "speaker 12", "Speaker A", " Unknown Speaker "] {
            assert!(
                !is_admissible_person(&entity(json!({"type":"Person","name":name}))),
                "{name}"
            );
        }
    }
}
