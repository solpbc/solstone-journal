// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Facet-scoped entity reads and write-owner operations.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_entity::{
    ChosenEntity, EntityOperationContext, EntityOperationKind, ReviewOwnerConflictKind,
    ReviewOwnerError, identity_names, read_entity_identity, read_identity_group_map,
    read_identity_map, resolve_entity_dir, save_entity_identity,
};
use solstone_core_entity_matching::{
    NameSpelling, SpellingRelation, entity_id_for, entity_slug, entity_type_is_person,
    ids_for_name, normalize_resolution_query, type_distance, types_apart,
};
use solstone_core_time::Precision;

use crate::hold_facet_trust_lock;

use solstone_core_entity::facet_links::LinkDirs;

use super::error::FacetEntityWriteError;
use super::identity::read_facet_entity_link;
use super::map::list_facet_entity_directories;
use super::write::{queue_for_search, save_facet_entity_link, set_facet_entity_link_detached};

/// One facet relationship enriched with its resolved journal identity.
#[derive(Debug, Clone, PartialEq)]
pub struct ScopedFacetEntity {
    pub entity_id: String,
    pub entity_dir: String,
    pub relationship_dir: String,
    pub relationship: Value,
    pub identity: Value,
    pub detached: bool,
    pub blocked: bool,
}

/// Result of attaching or reactivating a facet relationship.
#[derive(Debug, Clone, PartialEq)]
pub struct FacetEntityAttachResult {
    pub relationship: Value,
    /// The entity as it's saved, which can have another name or type than the
    /// one asked for.
    pub identity: Value,
    pub reactivated: bool,
}

/// List facet links joined through their stored effective journal identity IDs.
pub fn list_scoped_facet_entities(
    journal_root: &Path,
    facet_dir: &str,
    include_detached: bool,
    include_blocked: bool,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    let map = read_identity_map(journal_root)?;
    list_scoped_facet_entities_with_resolved_ids(
        journal_root,
        facet_dir,
        include_detached,
        include_blocked,
        &map.resolved,
    )
}

enum ScopedIdentities<'a> {
    Dirs(&'a HashMap<String, String>),
    Loaded(&'a solstone_core_entity::ResolvedEntityIdentities),
}

enum ReadMode {
    Strict,
    Tolerant,
}

fn walk_scoped_entities(
    journal_root: &Path,
    facet_dir: &str,
    include_detached: bool,
    include_blocked: bool,
    identities: ScopedIdentities<'_>,
    mode: ReadMode,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    let strict = matches!(mode, ReadMode::Strict);
    let mut entities = Vec::new();
    for relationship_dir in list_facet_entity_directories(journal_root, facet_dir)? {
        let link = match read_facet_entity_link(journal_root, facet_dir, &relationship_dir) {
            Ok(Some(link)) => link,
            Ok(None) => continue,
            Err(error) if strict => return Err(error.into()),
            Err(_) => continue,
        };
        let detached = link.value().get("detached") == Some(&Value::Bool(true));
        if detached && !include_detached {
            continue;
        }
        let entity_id = link.entity_id().to_owned();
        let loaded_snapshot;
        let (entity_dir, identity) = match identities {
            ScopedIdentities::Dirs(resolved) => {
                let Some(entity_dir) = resolved.get(&entity_id) else {
                    continue;
                };
                loaded_snapshot = match read_entity_identity(journal_root, entity_dir) {
                    Ok(Some(identity)) => identity,
                    Ok(None) => continue,
                    Err(error) if strict => return Err(error.into()),
                    Err(_) => continue,
                };
                (entity_dir.as_str(), loaded_snapshot.value())
            }
            ScopedIdentities::Loaded(resolved_identities) => {
                let Some((entity_dir, identity)) = resolved_identities.get(&entity_id) else {
                    continue;
                };
                (entity_dir.as_str(), identity)
            }
        };
        let blocked = identity.get("blocked") == Some(&Value::Bool(true));
        if blocked && !include_blocked {
            continue;
        }
        entities.push(ScopedFacetEntity {
            entity_id,
            entity_dir: entity_dir.to_owned(),
            relationship_dir,
            relationship: link.into_value(),
            identity: identity.clone(),
            detached,
            blocked,
        });
    }
    Ok(entities)
}

/// [`list_scoped_facet_entities`] for a request that reads several facets. It
/// joins them against one read of the identity map, which reads every entity.
/// The caller must obtain `resolved` from the identity map, preserving its
/// collision policy.
pub fn list_scoped_facet_entities_with_resolved_ids(
    journal_root: &Path,
    facet_dir: &str,
    include_detached: bool,
    include_blocked: bool,
    resolved: &HashMap<String, String>,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    walk_scoped_entities(
        journal_root,
        facet_dir,
        include_detached,
        include_blocked,
        ScopedIdentities::Dirs(resolved),
        ReadMode::Strict,
    )
}

/// Like [`list_scoped_facet_entities_with_resolved_ids`], reusing already-loaded
/// `(entity_dir, identity_json)` entries so callers spanning multiple facets
/// avoid re-reading `entities/*/identity.json` from disk.
pub fn list_scoped_facet_entities_with_identities(
    journal_root: &Path,
    facet_dir: &str,
    include_detached: bool,
    include_blocked: bool,
    resolved_identities: &solstone_core_entity::ResolvedEntityIdentities,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    walk_scoped_entities(
        journal_root,
        facet_dir,
        include_detached,
        include_blocked,
        ScopedIdentities::Loaded(resolved_identities),
        ReadMode::Strict,
    )
}

/// List facet links joined through their stored effective journal identity IDs,
/// skipping malformed individual relationship or identity records.
pub fn list_scoped_facet_entities_tolerant(
    journal_root: &Path,
    facet_dir: &str,
    include_detached: bool,
    include_blocked: bool,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    let map = read_identity_map(journal_root)?;
    list_scoped_facet_entities_tolerant_with_resolved_ids(
        journal_root,
        facet_dir,
        include_detached,
        include_blocked,
        &map.resolved,
    )
}

/// Join multiple facets against one request's identity-map winners. The caller
/// must obtain these from the identity map, preserving its collision policy.
pub fn list_scoped_facet_entities_tolerant_with_resolved_ids(
    journal_root: &Path,
    facet_dir: &str,
    include_detached: bool,
    include_blocked: bool,
    resolved: &HashMap<String, String>,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    walk_scoped_entities(
        journal_root,
        facet_dir,
        include_detached,
        include_blocked,
        ScopedIdentities::Dirs(resolved),
        ReadMode::Tolerant,
    )
}

/// Tolerant sibling of [`list_scoped_facet_entities_with_identities`]: joins
/// facet links against already-loaded `(entity_dir, identity_json)` entries
/// without re-reading `entities/*/identity.json` per facet, skipping malformed
/// relationship records.
pub fn list_scoped_facet_entities_tolerant_with_identities(
    journal_root: &Path,
    facet_dir: &str,
    include_detached: bool,
    include_blocked: bool,
    resolved_identities: &solstone_core_entity::ResolvedEntityIdentities,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    walk_scoped_entities(
        journal_root,
        facet_dir,
        include_detached,
        include_blocked,
        ScopedIdentities::Loaded(resolved_identities),
        ReadMode::Tolerant,
    )
}

/// Find every relationship link in `facet_dir` targeting a single resolved
/// journal entity without reading `identity.json` for any other entity.
pub fn list_scoped_facet_links_for_entity(
    journal_root: &Path,
    facet_dir: &str,
    entity_dir: &str,
    target_entity_id: &str,
    identity: &Value,
    include_detached: bool,
) -> Result<Vec<ScopedFacetEntity>, FacetEntityWriteError> {
    let blocked = identity.get("blocked") == Some(&Value::Bool(true));
    let mut entities = Vec::new();
    for relationship_dir in list_facet_entity_directories(journal_root, facet_dir)? {
        let link = match read_facet_entity_link(journal_root, facet_dir, &relationship_dir) {
            Ok(Some(link)) => link,
            Ok(None) | Err(_) => continue,
        };
        if link.entity_id() != target_entity_id {
            continue;
        }
        let detached = link.value().get("detached") == Some(&Value::Bool(true));
        if detached && !include_detached {
            continue;
        }
        entities.push(ScopedFacetEntity {
            entity_id: target_entity_id.to_owned(),
            entity_dir: entity_dir.to_owned(),
            relationship_dir,
            relationship: link.value().clone(),
            identity: identity.clone(),
            detached,
            blocked,
        });
    }
    Ok(entities)
}

/// Attach a journal entity by normalized written name, or create a fresh identity.
pub fn attach_or_reactivate_entity(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    attach_or_reactivate(
        journal_root,
        facet_dir,
        entity_type,
        name,
        description,
        false,
        &BTreeSet::new(),
    )
}

/// Like [`attach_or_reactivate_entity`], reserving `reserved_ids` already claimed
/// by earlier promotions in the same review batch so distinct names sharing a
/// slug do not collide on the first promotion's freshly created id.
pub fn attach_or_reactivate_entity_with_reserved_ids(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    reserved_ids: &BTreeSet<String>,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    attach_or_reactivate(
        journal_root,
        facet_dir,
        entity_type,
        name,
        description,
        false,
        reserved_ids,
    )
}

/// The owner's attach, which takes the name as it's written. A person and
/// anything else are never one entity, and neither are two spellings that only
/// share a slug: each is new, under a suffixed id (`name_2`) when the slug is
/// taken or was. It's read as an exact id only when nobody has the name, or to
/// say which of several that fit as well. Those are refused with their ids when
/// it doesn't, and a name merged away is refused for the entity it went into.
/// After all of that, a person's name is also looked for in its other spellings,
/// 山 本 for 山本, in the same way. A model's attach goes by the slug too, since
/// what it read can be misspelled.
pub fn attach_or_reactivate_entity_for_owner(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    attach_or_reactivate(
        journal_root,
        facet_dir,
        entity_type,
        name,
        description,
        true,
        &BTreeSet::new(),
    )
}

/// Whether `id` belongs to a live entity.
fn is_live(journal_root: &Path, id: &str) -> Result<bool, String> {
    Ok(read_identity_map(journal_root)
        .map_err(|error| error.to_string())?
        .resolved
        .contains_key(id))
}

/// Whether `successor`, which an id was merged into, lives on as an entity
/// that something of `entity_type` can't be.
fn merged_into_one_apart(
    journal_root: &Path,
    successor: &str,
    entity_type: &str,
) -> Result<bool, String> {
    let Some(live) = solstone_core_entity::live_merge_successor(journal_root, successor) else {
        return Ok(false);
    };
    let map = read_identity_map(journal_root).map_err(|error| error.to_string())?;
    let Some(directory) = map.resolved.get(&live) else {
        return Ok(false);
    };
    let identity =
        read_entity_identity(journal_root, directory).map_err(|error| error.to_string())?;
    Ok(identity
        .is_some_and(|identity| types_apart(Some(entity_type), identity_type(identity.value()))))
}

/// The id a name of `entity_type` was merged away under, if it was: its own,
/// or, for a company and a place, the other's. One that lives on as something
/// the name can't be about doesn't count.
fn merged_away_id(
    journal_root: &Path,
    entity_type: &str,
    name: &str,
) -> Result<Option<String>, String> {
    for (order, id) in ids_for_name(name, Some(entity_type))
        .into_iter()
        .enumerate()
    {
        let Some(solstone_core_entity::RetiredState::Merged { successor }) =
            solstone_core_entity::retired_state(journal_root, &id)?
        else {
            continue;
        };
        let lives_on =
            solstone_core_entity::live_merge_successor(journal_root, &successor).is_some();
        if (order == 0 || lives_on)
            && !merged_into_one_apart(journal_root, &successor, entity_type)?
        {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// Whether something of `entity_type` and the entity saved as `identity` are
/// both people, or neither is. To the owner, a name's two sides are two.
fn same_side(entity_type: &str, identity: &Value) -> bool {
    let is_person = solstone_core_entity::entity_type_is_person;
    is_person(Some(entity_type)) == is_person(identity_type(identity))
}

/// Whether an entity merged into `successor` lives on as one that something of
/// `entity_type` can be.
fn lives_on_as(
    journal_root: &Path,
    entity_type: &str,
    successor: &str,
) -> Result<bool, FacetEntityWriteError> {
    let Some(live) = solstone_core_entity::live_merge_successor(journal_root, successor) else {
        return Ok(false);
    };
    Ok(live_by_exact_id(journal_root, entity_type, &live)?.is_some())
}

fn merged_away(identity_id: &str, successor: &str) -> FacetEntityWriteError {
    FacetEntityWriteError::EntityWrite(solstone_core_entity::EntityWriteError::IdentityMerged {
        identity_id: identity_id.to_owned(),
        successor: successor.to_owned(),
    })
}

/// Refuse the owner's new entity when a merge took its name, whatever id that
/// name had, for the entity it went into. The name is free when that one lives
/// on as something the new one can't be.
fn refuse_merged_name(
    journal_root: &Path,
    entity_type: &str,
    is_the_name: &dyn Fn(&str) -> bool,
) -> Result<(), FacetEntityWriteError> {
    let live = read_identity_map(journal_root)?.resolved;
    let merged = solstone_core_entity::read_retired_entities(journal_root).merged();
    for (id, entry) in &merged {
        if entry.name.as_deref().is_some_and(is_the_name)
            && !live.contains_key(id)
            && lives_on_as(journal_root, entity_type, &entry.successor)?
        {
            return Err(merged_away(id, &entry.successor));
        }
    }
    Ok(())
}

/// The id an owner's new entity takes: its name's own, unless that is a live
/// entity's or was kept from one deleted or merged, when it is suffixed. When
/// any id the name could have was merged away without its name, it is refused
/// like the name would be, and so is such an id that was typed.
fn owner_entity_id(
    journal_root: &Path,
    entity_type: &str,
    name: &str,
) -> Result<String, FacetEntityWriteError> {
    let slug = entity_id_for(name, Some(entity_type));
    let invalid = |detail: String| {
        FacetEntityWriteError::EntityWrite(
            solstone_core_entity::EntityWriteError::InvalidIdentity {
                identity_id: slug.clone(),
                detail,
            },
        )
    };
    let own = solstone_core_entity::own_entity_id(journal_root, &slug, Some(entity_type))
        .map_err(invalid)?;
    let merged = solstone_core_entity::read_retired_entities(journal_root).merged();
    for id in ids_for_name(name, Some(entity_type)) {
        let retired = solstone_core_entity::retired_state(journal_root, &id).map_err(invalid)?;
        let Some(solstone_core_entity::RetiredState::Merged { successor }) = retired else {
            continue;
        };
        let kept_a_name = merged.get(&id).is_some_and(|entry| entry.name.is_some());
        if (!kept_a_name || id == name) && lives_on_as(journal_root, entity_type, &successor)? {
            return Err(merged_away(&id, &successor));
        }
    }
    let retired = solstone_core_entity::retired_state(journal_root, &own).map_err(invalid)?;
    if retired.is_some() || is_live(journal_root, &own).map_err(invalid)? {
        solstone_core_entity::fresh_entity_id(journal_root, &own).map_err(invalid)
    } else {
        Ok(own)
    }
}

/// The id a new entity of this name and type is made under: its own, unless
/// that is kept from an entity the owner deleted, held by one the new entity
/// can't be, or already claimed in the same batch, when it is the next free
/// one, so the new entity never inherits what still names another. For a name
/// merged away it is the merged id, and its create refuses.
pub(crate) fn new_entity_id_excluding(
    journal_root: &Path,
    entity_type: &str,
    name: &str,
    reserved: &BTreeSet<String>,
) -> Result<String, String> {
    let own = entity_id_for(name, Some(entity_type));
    if own.is_empty() {
        return Ok(own);
    }
    let own = solstone_core_entity::own_entity_id(journal_root, &own, Some(entity_type))?;
    if !reserved.contains(&own) {
        if let Some(merged) = merged_away_id(journal_root, entity_type, name)? {
            return Ok(merged);
        }
        if solstone_core_entity::retired_state(journal_root, &own)?.is_none()
            && !is_live(journal_root, &own)?
        {
            return Ok(own);
        }
    }
    solstone_core_entity::fresh_entity_id_excluding(journal_root, &own, reserved)
}

/// An entity that has the name something is added by.
enum NamedEntity {
    /// It's in the facet, or was and is put back.
    InFacet(ScopedFacetEntity),
    /// Its id and identity.
    InJournal(String, Value),
}

/// The entity whose name `is_the_name`, one of the facet's before any other.
/// Several that fit as well are refused: the owner is told their ids.
fn find_named(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    owner: bool,
    reserved_ids: &BTreeSet<String>,
    is_the_name: &dyn Fn(&str) -> bool,
) -> Result<Option<NamedEntity>, FacetEntityWriteError> {
    let has_the_name = |identity: &Value| {
        let could_be = if owner {
            same_side(entity_type, identity)
        } else {
            !types_apart(Some(entity_type), identity_type(identity))
        };
        could_be && is_the_name(&identity_display_name(identity))
    };
    // Between two as near, a model's attach goes by the plain id. The owner is
    // told of both, and an id typed to say which can read as the name again.
    let plain_ids = if owner {
        vec![name.to_owned()]
    } else {
        ids_for_name(name, Some(entity_type))
    };
    let several = |ids: Vec<String>| {
        let name = name.to_owned();
        if owner {
            FacetEntityWriteError::NameUnclear { name, ids }
        } else {
            FacetEntityWriteError::EntityExists { name }
        }
    };
    let mut scoped = list_scoped_facet_entities(journal_root, facet_dir, true, true)?;
    scoped.retain(|entity| {
        !reserved_ids.contains(&entity.entity_id) && has_the_name(&entity.identity)
    });
    let in_facet = one_of_the_name(scoped, entity_type, &plain_ids, owner, |entity| {
        (&entity.entity_id, &entity.identity)
    })
    .map_err(several)?;
    if let Some(entity) = in_facet {
        return Ok(Some(NamedEntity::InFacet(entity)));
    }

    let groups = read_identity_group_map(journal_root)?;
    let mut winners = Vec::new();
    let mut loser = None;
    for (entity_id, directories) in groups.groups {
        if reserved_ids.contains(&entity_id) {
            continue;
        }
        for (index, entity_dir) in directories.iter().enumerate() {
            let Some(identity) = read_entity_identity(journal_root, entity_dir)? else {
                continue;
            };
            if reserved_ids.contains(identity.entity_id()) || !has_the_name(identity.value()) {
                continue;
            }
            if index != 0 {
                loser.get_or_insert((entity_id.clone(), entity_dir.clone()));
                continue;
            }
            winners.push((identity.entity_id().to_owned(), identity.value().clone()));
        }
    }
    if let Some((entity_id, entity_dir)) = loser {
        return Err(FacetEntityWriteError::IdentityMapLoser {
            entity_id,
            entity_dir,
        });
    }
    let winner = one_of_the_name(winners, entity_type, &plain_ids, owner, |(id, identity)| {
        (id, identity)
    })
    .map_err(several)?;
    Ok(winner.map(|(id, identity)| NamedEntity::InJournal(id, identity)))
}

fn attach_or_reactivate(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    owner: bool,
    reserved_ids: &BTreeSet<String>,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    let find = |is_the_name: &dyn Fn(&str) -> bool| {
        find_named(
            journal_root,
            facet_dir,
            entity_type,
            name,
            owner,
            reserved_ids,
            is_the_name,
        )
    };
    let query = normalize_resolution_query(name);
    let as_written = |saved: &str| normalize_resolution_query(saved) == query;
    let mut found = find(&as_written)?;
    if found.is_none() {
        // Nobody has the name, so it can be an id: the owner's only when it's
        // one exactly as typed, a model's when its slug is. An id match is an
        // identity match: attach that entity and never rewrite its identity,
        // which would wipe its aliases, emails and principal status.
        let by_id = if owner {
            live_by_exact_id(journal_root, entity_type, name)?
        } else {
            let ids = ids_to_look_under(journal_root, entity_type, name, reserved_ids)?;
            let ids = ids.map_err(|_| FacetEntityWriteError::EntityExists {
                name: name.to_owned(),
            })?;
            live_by_name_id(journal_root, entity_type, name, &ids, reserved_ids)?
        };
        if let Some((entity_id, entity_dir)) = by_id {
            return attach_existing_identity(
                journal_root,
                facet_dir,
                &entity_id,
                &entity_dir,
                name,
                description,
            );
        }
    }
    if found.is_none() && owner {
        refuse_merged_name(journal_root, entity_type, &as_written)?;
        // Only what would be a new person can be another spelling of one.
        if entity_type_is_person(Some(entity_type)) {
            let spelling = NameSpelling::new(name);
            let respelled = |saved: &str| {
                spelling.relation(&NameSpelling::new(saved)) == SpellingRelation::Same
            };
            found = find(&respelled)?;
            if found.is_none() {
                refuse_merged_name(journal_root, entity_type, &respelled)?;
            }
        }
    }
    let slug = entity_slug(name);
    let (entity_id, identity) = match found {
        Some(NamedEntity::InFacet(mut entity)) => {
            if entity.blocked {
                return Err(FacetEntityWriteError::EntityBlocked {
                    entity_id: entity.entity_id,
                });
            }
            // The entity's own link, preferring the folder named by its id; a
            // link still in the facet under any folder means it is attached.
            let links = LinkDirs::for_facet(journal_root, facet_dir)
                .folders_for_strict(&entity.entity_id)?;
            if links.iter().any(|link| !link.detached()) {
                return Err(FacetEntityWriteError::EntityExists {
                    name: name.to_owned(),
                });
            }
            if let Some(link) = links.into_iter().next() {
                entity.relationship_dir = link.dir;
                entity.relationship = link.value;
                entity.detached = true;
            }
            if !entity.detached {
                return Err(FacetEntityWriteError::EntityExists {
                    name: name.to_owned(),
                });
            }
            let mut relationship = object_clone(&entity.relationship)?;
            relationship.remove("detached");
            relationship.remove("detached_by");
            if !description.is_empty() {
                relationship.insert(
                    "description".to_owned(),
                    Value::String(description.to_owned()),
                );
            }
            relationship.insert("updated_at".to_owned(), Value::String(now_iso()));
            save_facet_entity_link(
                journal_root,
                facet_dir,
                &entity.relationship_dir,
                &entity.entity_id,
                &relationship,
            )?;
            return Ok(FacetEntityAttachResult {
                relationship: Value::Object(relationship),
                identity: entity.identity,
                reactivated: true,
            });
        }
        Some(NamedEntity::InJournal(entity_id, identity)) => (entity_id, identity),
        None => {
            let entity_id = if owner {
                owner_entity_id(journal_root, entity_type, name)?
            } else {
                new_entity_id_excluding(journal_root, entity_type, name, reserved_ids).map_err(
                    |detail| {
                        FacetEntityWriteError::EntityWrite(
                            solstone_core_entity::EntityWriteError::InvalidIdentity {
                                identity_id: slug.clone(),
                                detail,
                            },
                        )
                    },
                )?
            };
            let (entity_id, _, stored) =
                create_identity(journal_root, facet_dir, entity_id, entity_type, name)?;
            (entity_id, stored)
        }
    };
    if identity.get("blocked") == Some(&Value::Bool(true)) {
        return Err(FacetEntityWriteError::EntityBlocked { entity_id });
    }
    let (_, object) = link_new_with_adoption(
        journal_root,
        facet_dir,
        &entity_id,
        name,
        description,
        !reserved_ids.contains(&slug),
    )?;
    Ok(FacetEntityAttachResult {
        relationship: Value::Object(object),
        identity,
        reactivated: false,
    })
}

/// Leaves out the hidden of `named` while one of them is shown. What a model read
/// is never linked to a hidden entity, so it would stop there.
fn leave_out_hidden<T>(named: &mut Vec<T>, hidden: impl Fn(&T) -> bool) {
    if named.iter().any(|one| !hidden(one)) {
        named.retain(|one| !hidden(one));
    }
}

fn is_hidden(identity: &Value) -> bool {
    identity.get("blocked") == Some(&Value::Bool(true))
}

/// Which of the entities that have one name is meant by something of
/// `entity_type`: the nearest type, then a shown one unless the `owner` asks,
/// then the one with the first of `plain_ids` that any has. One that can't be
/// the same thing is never it. `Err` has the ids of several that fit as well.
/// `saved` gives an entity's id and identity.
fn one_of_the_name<T>(
    named: Vec<T>,
    entity_type: &str,
    plain_ids: &[String],
    owner: bool,
    saved: impl for<'a> Fn(&'a T) -> (&'a String, &'a Value),
) -> Result<Option<T>, Vec<String>> {
    let distance = |entity: &T| type_distance(Some(entity_type), identity_type(saved(entity).1));
    let Some(nearest) = named.iter().filter_map(distance).min() else {
        return Ok(None);
    };
    let mut near: Vec<T> = named
        .into_iter()
        .filter(|entity| distance(entity) == Some(nearest))
        .collect();
    if !owner {
        leave_out_hidden(&mut near, |entity| is_hidden(saved(entity).1));
    }
    // Older builds could link one entity from two folders.
    let mut seen = BTreeSet::new();
    near.retain(|entity| seen.insert(saved(entity).0.clone()));
    let plain = plain_ids
        .iter()
        .find_map(|id| near.iter().position(|entity| saved(entity).0 == id));
    match plain {
        Some(index) => Ok(Some(near.swap_remove(index))),
        None if near.len() == 1 => Ok(near.pop()),
        None => Err(seen.into_iter().collect()),
    }
}

/// The live entity, and its folder, whose id is `id` exactly, when something of
/// `entity_type` can be it.
fn live_by_exact_id(
    journal_root: &Path,
    entity_type: &str,
    id: &str,
) -> Result<Option<(String, String)>, FacetEntityWriteError> {
    let resolved = read_identity_map(journal_root)?.resolved;
    let Some(directory) = resolved.get(id) else {
        return Ok(None);
    };
    let identity = read_entity_identity(journal_root, directory)?;
    Ok(identity
        .is_some_and(|identity| same_side(entity_type, identity.value()))
        .then(|| (id.to_owned(), directory.clone())))
}

/// Whether `identity` is a person who only holds the id that a person called
/// `name` would have. 山本 and 杉本 are both `shan_ben`.
fn only_shares_id(entity_type: &str, name: &str, identity: &Value) -> bool {
    entity_type_is_person(Some(entity_type))
        && entity_type_is_person(identity_type(identity))
        && NameSpelling::new(name).to_id_holder(identity_names(identity)) == SpellingRelation::Apart
}

/// The ids to look for `name` under. A person's is that of whoever has the name,
/// in any spelling, before the ids the name would have: 山 本 is 山本, though
/// 杉本 holds `shan_ben`. `Err` has the people it may be when nothing says which:
/// several have the name, or whoever holds its id may be them.
fn ids_to_look_under(
    journal_root: &Path,
    entity_type: &str,
    name: &str,
    reserved_ids: &BTreeSet<String>,
) -> Result<Result<Vec<String>, Vec<String>>, FacetEntityWriteError> {
    let ids = ids_for_name(name, Some(entity_type));
    if !entity_type_is_person(Some(entity_type)) {
        return Ok(Ok(ids));
    }
    let query = normalize_resolution_query(name);
    let spelling = NameSpelling::new(name);
    let (mut exact, mut same, mut unclear) = (Vec::new(), Vec::new(), Vec::new());
    for (id, directory) in read_identity_map(journal_root)?.resolved {
        if reserved_ids.contains(&id) {
            continue;
        }
        let Some(person) = read_entity_identity(journal_root, &directory)?
            .filter(|identity| entity_type_is_person(identity_type(identity.value())))
        else {
            continue;
        };
        let hidden = is_hidden(person.value());
        if identity_name(person.value()) == query {
            exact.push((id, hidden));
            continue;
        }
        match spelling.nearest(identity_names(person.value())) {
            SpellingRelation::Same => same.push((id, hidden)),
            SpellingRelation::Unclear if ids.contains(&id) => unclear.push(id),
            _ => {}
        }
    }
    let mut named = if exact.is_empty() { same } else { exact };
    leave_out_hidden(&mut named, |(_, hidden)| *hidden);
    let named: Vec<String> = named.into_iter().map(|(id, _)| id).collect();
    if let Some(own) = ids.iter().find(|id| named.contains(id)) {
        return Ok(Ok(vec![own.clone()]));
    }
    Ok(match named.len() {
        0 if unclear.is_empty() => Ok(ids),
        0 => Err(unclear),
        1 => Ok(named),
        _ => Err(named),
    })
}

/// The live entity, and its folder, that holds the first of `ids`, which are
/// [`ids_to_look_under`] for `name`. One that can't be the same thing is passed
/// over, and so is a person of another name.
fn live_by_name_id(
    journal_root: &Path,
    entity_type: &str,
    name: &str,
    ids: &[String],
    reserved_ids: &BTreeSet<String>,
) -> Result<Option<(String, String)>, FacetEntityWriteError> {
    let resolved = read_identity_map(journal_root)?.resolved;
    for id in ids {
        let Some(directory) = resolved.get(id).filter(|_| !reserved_ids.contains(id)) else {
            continue;
        };
        let apart = read_entity_identity(journal_root, directory)?.is_some_and(|identity| {
            types_apart(Some(entity_type), identity_type(identity.value()))
                || only_shares_id(entity_type, name, identity.value())
        });
        if !apart {
            return Ok(Some((id.clone(), directory.clone())));
        }
    }
    Ok(None)
}

/// Save a fresh identity under `entity_id`, returning its id, directory name,
/// and the identity as stored. The facet's link folder is checked first, so a
/// refusal leaves no entity behind without a link. Callers hold facet and
/// entity trust.
fn create_identity(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: String,
    entity_type: &str,
    name: &str,
) -> Result<(String, String, Value), FacetEntityWriteError> {
    LinkDirs::for_facet(journal_root, facet_dir).check_placeable(&entity_id)?;
    let mut identity =
        json!({"id": entity_id, "name": name, "type": entity_type, "created_at": now_iso()});
    if entity_type == "Person"
        && solstone_core_entity::becomes_journal_principal(journal_root, name, None, &[])?
    {
        identity["is_principal"] = Value::Bool(true);
    }
    let saved = save_entity_identity(
        journal_root,
        &entity_id,
        &identity,
        Some(&operation(EntityOperationKind::Create, json!({}))),
    )?;
    let stored = read_entity_identity(journal_root, &saved.entity_dir)?
        .expect("saved identity exists")
        .value()
        .clone();
    Ok((entity_id, saved.entity_dir, stored))
}

/// Link `entity_id` into the facet as a new relationship, returning the placed
/// relationship folder name and relationship object. A link lives in the
/// folder named by the entity's id; notes already written under the name's
/// own folder come with it.
fn link_new(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    name: &str,
    description: &str,
) -> Result<(String, Map<String, Value>), FacetEntityWriteError> {
    link_new_with_adoption(journal_root, facet_dir, entity_id, name, description, true)
}

fn link_new_with_adoption(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    name: &str,
    description: &str,
    allow_name_folder_adoption: bool,
) -> Result<(String, Map<String, Value>), FacetEntityWriteError> {
    let relationship = json!({"entity_id": entity_id, "description": description, "attached_at": now_iso(), "updated_at": now_iso()});
    let object = object_clone(&relationship)?;
    let relationship_dir = place_link_with_adoption(
        journal_root,
        facet_dir,
        entity_id,
        name,
        &object,
        allow_name_folder_adoption,
    )?;
    Ok((relationship_dir, object))
}

/// What [`create_facet_entity_if_absent`] did.
#[derive(Debug, Clone, PartialEq)]
pub enum FacetEntityCreateOutcome {
    /// A new identity was created and linked into the facet.
    Created {
        entity_id: String,
        relationship: Value,
    },
    /// The name already belongs to an entity, a retired id or the owner.
    /// Nothing was written.
    Exists,
}

/// What [`create_or_attach_facet_entity`] did.
#[derive(Debug, Clone, PartialEq)]
pub enum FacetEntityEnsureOutcome {
    /// A new identity was created and linked into the facet.
    Created {
        entity_id: String,
        entity_dir: String,
        relationship_dir: String,
        relationship: Value,
        identity: Value,
    },
    /// An existing unblocked, same-type identity was linked into the facet
    /// without modifying its journal identity file.
    Attached {
        entity_id: String,
        entity_dir: String,
        relationship_dir: String,
        relationship: Value,
        identity: Value,
    },
    /// The matched identity already has an active link in this facet. Nothing
    /// was written.
    AlreadyAttached {
        entity_id: String,
        entity_dir: String,
        relationship_dir: String,
        identity: Value,
    },
    /// The name was declined (ambiguous, detached in this facet, blocked,
    /// hidden, owner/principal, placeholder, non-entity `Person` label,
    /// cross-type, collided, merged retired id, or empty slug). Nothing was
    /// written.
    Declined,
}

/// Create a new entity and link it into `facet_dir`, only when the name is
/// no one's yet. Unlike [`attach_or_reactivate_entity`], this never touches an
/// existing entity: it doesn't attach, reactivate, retype or redescribe one.
///
/// The name is taken, and `Exists` is returned with nothing written, when:
/// - it names any journal identity confidently, by name, alias, email or id,
///   whatever facets link it and whether it is attached, detached or hidden;
///   a tie between identities counts, since either may be the one meant. A
///   place never takes a person's name this way, nor a person a place's;
/// - it may be a person's: the same letters with other marks, or how the name
///   reads in plain letters;
/// - its slug is a live identity's id, or one merged away. A person whose name
///   only shares the id of another's doesn't take it;
/// - it is one of the owner's configured names or emails and `entity_type` is
///   `Person`. The owner's principal entity is covered by the first rule;
/// - it is a placeholder name/slug (e.g. `Speaker 1`, `speaker_1`, `Unknown`)
///   or a non-entity `Person` self-pronoun / generic role label.
///
/// A slug kept from a deleted entity isn't taken: the new entity is made
/// under the next free id, so it never inherits what still names the one
/// deleted. A record of retired ids or journal config that can't be read is an
/// error: nothing is created while it can't be checked.
///
/// The check and the create happen under facet trust and entity trust, taken
/// in the order every attach takes them, so no attach, detach or hide can land
/// between them.
pub fn create_facet_entity_if_absent(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
) -> Result<FacetEntityCreateOutcome, FacetEntityWriteError> {
    create_facet_entity_if_absent_inner(
        journal_root,
        facet_dir,
        entity_type,
        name,
        description,
        || {},
    )
}

/// [`create_facet_entity_if_absent`] with `hook` called once both locks are
/// held, before the name is checked.
#[cfg(any(test, feature = "test-hooks"))]
pub fn create_facet_entity_if_absent_with_hook(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    hook: impl FnOnce(),
) -> Result<FacetEntityCreateOutcome, FacetEntityWriteError> {
    create_facet_entity_if_absent_inner(
        journal_root,
        facet_dir,
        entity_type,
        name,
        description,
        hook,
    )
}

fn create_facet_entity_if_absent_inner(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    hook: impl FnOnce(),
) -> Result<FacetEntityCreateOutcome, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    hook();
    let NameClaim::Unclaimed = classify_name_claim(journal_root, entity_type, name, false)? else {
        return Ok(FacetEntityCreateOutcome::Exists);
    };
    let entity_id = allocate_new_entity_id(journal_root, entity_type, name)?;
    let (entity_id, _, _) = create_identity(journal_root, facet_dir, entity_id, entity_type, name)?;
    let (_, relationship) = link_new(journal_root, facet_dir, &entity_id, name, description)?;
    Ok(FacetEntityCreateOutcome::Created {
        entity_id,
        relationship: Value::Object(relationship),
    })
}

/// Atomically create a new entity or attach a uniquely matched existing
/// same-type identity into `facet_dir` under facet and entity trust locks. One
/// saved without a type is a person.
///
/// Unlike [`attach_or_reactivate_entity`], this matches across display name,
/// alias, email, and id/slug in one pass, never reactivates a detached link,
/// never modifies an existing identity on attach, never crosses entity types,
/// declines hidden, blocked, owner/principal, placeholder, non-entity `Person`
/// label, ambiguous, collided, or merged retired names, and fails closed when
/// hidden names, journal config, or retired-entity records cannot be read.
pub fn create_or_attach_facet_entity(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
) -> Result<FacetEntityEnsureOutcome, FacetEntityWriteError> {
    create_or_attach_facet_entity_inner(
        journal_root,
        facet_dir,
        entity_type,
        name,
        description,
        || {},
    )
}

/// [`create_or_attach_facet_entity`] with `hook` called once both locks are
/// held, before the hidden-name and name checks run.
#[cfg(any(test, feature = "test-hooks"))]
pub fn create_or_attach_facet_entity_with_hook(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    hook: impl FnOnce(),
) -> Result<FacetEntityEnsureOutcome, FacetEntityWriteError> {
    create_or_attach_facet_entity_inner(
        journal_root,
        facet_dir,
        entity_type,
        name,
        description,
        hook,
    )
}

fn create_or_attach_facet_entity_inner(
    journal_root: &Path,
    facet_dir: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    hook: impl FnOnce(),
) -> Result<FacetEntityEnsureOutcome, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    hook();

    let hides = solstone_core_entity::hidden_names::facet_hidden_keys(journal_root, facet_dir)?;
    if !name.trim().is_empty() && hides.is_hidden_typed(name, Some(entity_type)) {
        return Ok(FacetEntityEnsureOutcome::Declined);
    }

    match classify_name_claim(journal_root, entity_type, name, true)? {
        NameClaim::Unavailable => Ok(FacetEntityEnsureOutcome::Declined),
        NameClaim::MatchedWinner {
            entity_id,
            entity_dir,
            identity,
        } => {
            if solstone_core_entity::entity_is_hidden(&identity)
                || solstone_core_entity::identity_is_principal(&identity)
            {
                return Ok(FacetEntityEnsureOutcome::Declined);
            }
            let saved_type = identity_type(&identity);
            if saved_type != Some(entity_type)
                && !(entity_type_is_person(saved_type) && entity_type_is_person(Some(entity_type)))
            {
                return Ok(FacetEntityEnsureOutcome::Declined);
            }
            let display_name = identity_display_name(&identity);
            let aliases = identity_aliases(&identity);
            let emails = identity_emails(&identity);
            // Not by the id, which a hidden name can read like.
            let matched_hidden = std::iter::once(display_name.as_str())
                .chain(aliases.iter().map(String::as_str))
                .chain(emails.iter().map(String::as_str))
                .any(|value| {
                    !value.trim().is_empty() && hides.is_hidden_typed(value, Some(entity_type))
                });
            if matched_hidden {
                return Ok(FacetEntityEnsureOutcome::Declined);
            }
            let links =
                LinkDirs::for_facet(journal_root, facet_dir).folders_for_strict(&entity_id)?;
            if let Some(active) = links.iter().find(|link| !link.detached()) {
                return Ok(FacetEntityEnsureOutcome::AlreadyAttached {
                    entity_id,
                    entity_dir,
                    relationship_dir: active.dir.clone(),
                    identity,
                });
            }
            if !links.is_empty() {
                return Ok(FacetEntityEnsureOutcome::Declined);
            }
            let (relationship_dir, relationship) =
                link_new(journal_root, facet_dir, &entity_id, name, description)?;
            Ok(FacetEntityEnsureOutcome::Attached {
                entity_id,
                entity_dir,
                relationship_dir,
                relationship: Value::Object(relationship),
                identity,
            })
        }
        NameClaim::Unclaimed => {
            if entity_slug(name).is_empty() {
                return Ok(FacetEntityEnsureOutcome::Declined);
            }
            let entity_id = allocate_new_entity_id(journal_root, entity_type, name)?;
            let (entity_id, entity_dir, stored) =
                create_identity(journal_root, facet_dir, entity_id, entity_type, name)?;
            let (relationship_dir, relationship) =
                link_new(journal_root, facet_dir, &entity_id, name, description)?;
            Ok(FacetEntityEnsureOutcome::Created {
                entity_id,
                entity_dir,
                relationship_dir,
                relationship: Value::Object(relationship),
                identity: stored,
            })
        }
    }
}

fn allocate_new_entity_id(
    journal_root: &Path,
    entity_type: &str,
    name: &str,
) -> Result<String, FacetEntityWriteError> {
    new_entity_id_excluding(journal_root, entity_type, name, &BTreeSet::new())
        .map_err(|detail| FacetEntityWriteError::Io(io::Error::other(detail)))
}

enum NameClaim {
    Unclaimed,
    MatchedWinner {
        entity_id: String,
        entity_dir: String,
        identity: Value,
    },
    Unavailable,
}

struct ClaimMatch {
    /// Whether the name is the entity's own or another name of its, and not
    /// only its id or email.
    named: bool,
    entity_id: String,
    entity_dir: String,
    identity: Value,
    is_winner: bool,
    group_collided: bool,
}

/// Classify who owns `name` across live identities, retired ids, and owner
/// config under facet and entity trust locks.
fn classify_name_claim(
    journal_root: &Path,
    entity_type: &str,
    name: &str,
    check_middle_name: bool,
) -> Result<NameClaim, FacetEntityWriteError> {
    let query_norm = normalize_resolution_query(name);
    let ids = ids_for_name(name, Some(entity_type));
    let query_is_email = name.contains('@');

    if solstone_core_entity::is_placeholder_name_or_slug(name)
        || (entity_type == "Person" && solstone_core_entity::is_non_entity_person_label(name))
    {
        return Ok(NameClaim::Unavailable);
    }

    let (owner_names, owner_emails) = if entity_type == "Person" {
        solstone_core_entity::journal_identity_names_and_emails(journal_root)
            .map_err(|error| FacetEntityWriteError::Io(io::Error::other(error.to_string())))?
    } else {
        (Vec::new(), Vec::new())
    };
    let owner_matches_name = |value: &str| -> bool {
        if value.is_empty() {
            return false;
        }
        let norm = normalize_resolution_query(value);
        let spelling = NameSpelling::new(value);
        owner_names.iter().any(|owner_name| {
            owner_name == value
                || (!norm.is_empty() && normalize_resolution_query(owner_name) == norm)
                || spelling.relation(&NameSpelling::new(owner_name)) != SpellingRelation::Apart
        })
    };
    // An id is the owner's name only as far as it is written the way one is.
    let owner_matches_id = |id: &str| -> bool {
        owner_names.iter().any(|owner_name| {
            NameSpelling::new(owner_name).is_plain() && entity_slug(owner_name) == id
        })
    };
    let owner_matches_email = |value: &str| -> bool {
        if !value.contains('@') {
            return false;
        }
        let norm = normalize_resolution_query(value);
        !norm.is_empty()
            && owner_emails
                .iter()
                .any(|owner_email| normalize_resolution_query(owner_email) == norm)
    };
    if entity_type == "Person" && (owner_matches_name(name) || owner_matches_email(name)) {
        return Ok(NameClaim::Unavailable);
    }

    let groups = read_identity_group_map(journal_root)?;
    let mut matches = Vec::new();
    let parts = solstone_core_entity_matching::person_name_parts;
    let person = (check_middle_name && entity_type == "Person")
        .then(|| parts(&query_norm))
        .flatten();
    let mut possible_duplicate = false;
    let spelling = entity_type_is_person(Some(entity_type)).then(|| NameSpelling::new(name));
    for directories in groups.groups.values() {
        let group_collided = directories.len() > 1;
        for (index, entity_dir) in directories.iter().enumerate() {
            let Some(identity) = read_entity_identity(journal_root, entity_dir)? else {
                continue;
            };
            if types_apart(Some(entity_type), identity_type(identity.value())) {
                continue;
            }
            let entity_id = identity.entity_id();
            let display_name = identity_display_name(identity.value());
            let aliases = identity_aliases(identity.value());
            let emails = identity_emails(identity.value());

            let text_matches = |value: &str| -> bool {
                !value.is_empty()
                    && (value == name
                        || (!query_norm.is_empty()
                            && normalize_resolution_query(value) == query_norm))
            };
            let holds_id = text_matches(entity_id) || ids.iter().any(|id| id == entity_id);
            let names = identity_names(identity.value());
            // Two people's names can have one id, so for a person the names
            // say whether they are one.
            let relation = match &spelling {
                Some(spelling) if entity_type_is_person(identity_type(identity.value())) => {
                    if holds_id {
                        spelling.to_id_holder(names)
                    } else {
                        spelling.nearest(names)
                    }
                }
                _ if holds_id => SpellingRelation::Same,
                _ => SpellingRelation::Apart,
            };
            let named =
                text_matches(&display_name) || aliases.iter().any(|alias| text_matches(alias));
            let matched = named
                || (query_is_email
                    && !query_norm.is_empty()
                    && emails.iter().any(|email| {
                        !email.is_empty() && normalize_resolution_query(email) == query_norm
                    }))
                || relation == SpellingRelation::Same;
            // Jose may be José, hidden or not. The owner is asked, and until
            // then the name is neither theirs nor someone new's.
            possible_duplicate |= relation == SpellingRelation::Unclear;

            // An exact claim anywhere wins. A middle word alone cannot
            // justify either attaching to a person or creating another.
            if let Some((first, middle, last)) = person
                && entity_type_is_person(identity_type(identity.value()))
                && std::iter::once(&display_name).chain(&aliases).any(|form| {
                    parts(&normalize_resolution_query(form)).is_some_and(|(a, b, c)| {
                        first == a && last == c && middle.is_some() != b.is_some()
                    })
                })
            {
                possible_duplicate = true;
            }
            if matched {
                matches.push(ClaimMatch {
                    named,
                    entity_id: entity_id.to_owned(),
                    entity_dir: entity_dir.clone(),
                    identity: identity.value().clone(),
                    is_winner: index == 0,
                    group_collided,
                });
            }
        }
    }

    // A person and a thing of one name are two, and the name says which.
    let is_person = solstone_core_entity::entity_type_is_person;
    let own_side = |found: &ClaimMatch| {
        is_person(identity_type(&found.identity)) == is_person(Some(entity_type))
    };
    if matches.iter().any(|found| found.named && own_side(found)) {
        matches.retain(own_side);
    }
    if matches.len() > 1 {
        return Ok(NameClaim::Unavailable);
    }
    if let Some(matched) = matches.pop() {
        if !matched.is_winner || matched.group_collided {
            return Ok(NameClaim::Unavailable);
        }
        let display_name = identity_display_name(&matched.identity);
        if solstone_core_entity::is_placeholder_name_or_slug(&matched.entity_id)
            || solstone_core_entity::is_placeholder_name_or_slug(&display_name)
        {
            return Ok(NameClaim::Unavailable);
        }
        if entity_type == "Person" {
            let aliases = identity_aliases(&matched.identity);
            let emails = identity_emails(&matched.identity);
            let matches_owner = owner_matches_id(&matched.entity_id)
                || owner_matches_name(&display_name)
                || aliases
                    .iter()
                    .any(|alias| owner_matches_name(alias) || owner_matches_email(alias))
                || emails.iter().any(|email| owner_matches_email(email));
            if matches_owner {
                return Ok(NameClaim::Unavailable);
            }
        }
        return Ok(NameClaim::MatchedWinner {
            entity_id: matched.entity_id,
            entity_dir: matched.entity_dir,
            identity: matched.identity,
        });
    }

    if possible_duplicate {
        return Ok(NameClaim::Unavailable);
    }
    // A merged name redirects; one kept from a delete is created anew.
    let merged = merged_away_id(journal_root, entity_type, name)
        .map_err(|detail| FacetEntityWriteError::Io(io::Error::other(detail)))?;
    if merged.is_some() {
        return Ok(NameClaim::Unavailable);
    }
    Ok(NameClaim::Unclaimed)
}

/// The owner's attach of the entity a page shows. It goes by that entity's id,
/// so another one with its name is never attached in its place.
pub fn attach_chosen_entity(
    journal_root: &Path,
    facet_dir: &str,
    entity: ChosenEntity<'_>,
    name: &str,
    kind: &str,
    description: &str,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    let entity_dir =
        resolve_entity_dir(journal_root, entity).map_err(FacetEntityWriteError::EntityLifecycle)?;
    // The page echoes the stored type when attaching an existing identity.
    // An older type is valid only on that same identity.
    if !solstone_core_entity::ENTITY_TYPES.contains(&kind)
        && !read_entity_identity(journal_root, &entity_dir)?
            .is_some_and(|identity| identity.value()["type"] == kind)
    {
        return Err(FacetEntityWriteError::EntityLifecycle(
            solstone_core_entity::EntityLifecycleError::InvalidEntityType,
        ));
    }
    attach_existing_identity(
        journal_root,
        facet_dir,
        entity.id,
        &entity_dir,
        name,
        description,
    )
}

/// Attach a live entity found by id, reusing its link in this facet when one
/// exists under any folder.
fn attach_existing_identity(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    entity_dir: &str,
    name: &str,
    description: &str,
) -> Result<FacetEntityAttachResult, FacetEntityWriteError> {
    let identity = read_entity_identity(journal_root, entity_dir)?.ok_or_else(|| {
        FacetEntityWriteError::EntityNotFound {
            entity_id: entity_id.to_owned(),
        }
    })?;
    if identity.value().get("blocked") == Some(&Value::Bool(true)) {
        return Err(FacetEntityWriteError::EntityBlocked {
            entity_id: entity_id.to_owned(),
        });
    }
    let links = LinkDirs::for_facet(journal_root, facet_dir).folders_for_strict(entity_id)?;
    if links.iter().any(|link| !link.detached()) {
        return Err(FacetEntityWriteError::EntityExists {
            name: name.to_owned(),
        });
    }
    if let Some(link) = links.into_iter().next() {
        let relationship_dir = link.dir;
        let mut relationship = object_clone(&link.value)?;
        relationship.remove("detached");
        relationship.remove("detached_by");
        if !description.is_empty() {
            relationship.insert(
                "description".to_owned(),
                Value::String(description.to_owned()),
            );
        }
        relationship.insert("updated_at".to_owned(), Value::String(now_iso()));
        save_facet_entity_link(
            journal_root,
            facet_dir,
            &relationship_dir,
            entity_id,
            &relationship,
        )?;
        return Ok(FacetEntityAttachResult {
            relationship: Value::Object(relationship),
            identity: identity.value().clone(),
            reactivated: true,
        });
    }
    let (_, object) = link_new(journal_root, facet_dir, entity_id, name, description)?;
    Ok(FacetEntityAttachResult {
        relationship: Value::Object(object),
        identity: identity.value().clone(),
        reactivated: false,
    })
}

pub fn detach_facet_entity(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
) -> Result<Value, FacetEntityWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    // Every folder that still links the entity is detached, so no duplicate
    // left by older builds keeps it in the facet.
    let links = LinkDirs::for_facet(journal_root, facet_dir).folders_for_strict(entity_id)?;
    let attached: Vec<String> = links
        .into_iter()
        .filter(|link| !link.detached())
        .map(|link| link.dir)
        .collect();
    let Some(first) = attached.first().cloned() else {
        return Err(FacetEntityWriteError::EntityNotFound {
            entity_id: entity_id.to_owned(),
        });
    };
    for relationship_dir in &attached {
        set_facet_entity_link_detached(journal_root, facet_dir, relationship_dir, true, None)?;
    }
    read_facet_entity_link(journal_root, facet_dir, &first)?
        .map(|link| link.value().clone())
        .ok_or_else(|| FacetEntityWriteError::EntityNotFound {
            entity_id: entity_id.to_owned(),
        })
}

pub fn update_facet_entity_description(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    description: &str,
) -> Result<Value, FacetEntityWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let entity = list_scoped_facet_entities(journal_root, facet_dir, true, true)?
        .into_iter()
        .filter(|entity| entity.entity_id == entity_id && !entity.detached)
        .min_by_key(|entity| entity.relationship_dir != entity_id)
        .ok_or_else(|| FacetEntityWriteError::EntityNotFound {
            entity_id: entity_id.to_owned(),
        })?;
    let mut relationship = object_clone(&entity.relationship)?;
    relationship.insert(
        "description".to_owned(),
        Value::String(description.to_owned()),
    );
    relationship.insert("updated_at".to_owned(), Value::String(now_iso()));
    save_facet_entity_link(
        journal_root,
        facet_dir,
        &entity.relationship_dir,
        entity_id,
        &relationship,
    )?;
    Ok(Value::Object(relationship))
}

/// Attachment is retained separately from identity creation and alias mutation,
/// so a restart after attachment resumes the same admitted identity.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PreparedReviewAttachment {
    pub facet: String,
    pub facet_id: String,
    pub relationship_dir: String,
    pub entity_id: String,
    pub before: Option<Value>,
    pub after: Value,
    /// A folder of notes written under the promoted name before it was
    /// linked; publishing brings them into the new link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adopt_folder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PreparedReviewPromotion {
    pub identity: Option<solstone_core_entity::PreparedIdentityChange>,
    pub attachment: PreparedReviewAttachment,
    pub aliases: Option<solstone_core_entity::PreparedIdentityChange>,
    /// The name and aliases the promoted entity answers to once this
    /// promotion publishes, in resolution form. A later promotion in the
    /// same batch cannot take one of them as an alias.
    #[serde(skip)]
    pub claims: BTreeSet<String>,
}

/// Owner state relevant to resolving one promotion name, captured alongside
/// the review prompt. Unrelated entities do not invalidate this snapshot.
pub fn review_promotion_snapshot(root: &Path, facet: &str, name: &str) -> Result<Value, String> {
    review_promotion_snapshot_typed(root, facet, None, name)
}

/// Type-aware variant of [`review_promotion_snapshot`] so Layer A polite
/// hiding applies only to `Person` (or untyped) candidates.
pub fn review_promotion_snapshot_typed(
    root: &Path,
    facet: &str,
    entity_type: Option<&str>,
    name: &str,
) -> Result<Value, String> {
    let _facet = hold_facet_trust_lock(root).map_err(|e| e.to_string())?;
    let _entity = solstone_core_entity::hold_entity_trust_lock(root).map_err(|e| e.to_string())?;
    let query = normalize_resolution_query(name);
    // The freeze has to cover every namespace the promotion resolves against,
    // or it reports no change over the one it cannot see.  `prepare_review_promotion`
    // consults the display name, a person's name in another spelling and then the
    // minted id, so all three are captured here.
    // One that can't be what the promotion is about doesn't invalidate it.
    let ids = ids_for_name(name, entity_type);
    let own = ids.first().map(String::as_str);
    let spelling = NameSpelling::new(name);
    let same_person = |identity: &Value| {
        entity_type_is_person(entity_type)
            && entity_type_is_person(identity_type(identity))
            && spelling.nearest(identity_names(identity)) == SpellingRelation::Same
    };
    let could_be = |id: &str, identity: &Value| {
        own == Some(id)
            || (entity_type
                .is_none_or(|entity_type| !types_apart(Some(entity_type), identity_type(identity)))
                && (identity_name(identity) == query
                    || ids.iter().any(|own| own == id)
                    || same_person(identity)))
    };
    let groups = read_identity_group_map(root).map_err(|e| e.to_string())?;
    let mut identities = Vec::new();
    for directories in groups.groups.values() {
        for directory in directories {
            let Some(identity) =
                read_entity_identity(root, directory).map_err(|e| e.to_string())?
            else {
                continue;
            };
            if could_be(identity.entity_id(), identity.value()) {
                identities.push(json!({"directory":directory,"identity":identity.value()}));
            }
        }
    }
    identities.sort_by_key(Value::to_string);
    let mut links = Vec::new();
    for entity in list_scoped_facet_entities(root, facet, true, true).map_err(|e| e.to_string())? {
        if could_be(&entity.entity_id, &entity.identity)
            || own == Some(entity.relationship_dir.as_str())
        {
            links.push(
                json!({"directory":entity.relationship_dir,"relationship":entity.relationship}),
            );
        }
    }
    links.sort_by_key(Value::to_string);
    // A name hidden in the facet after the prompt was prepared changes the
    // state the promotion was decided on, so publishing it conflicts.
    let hidden = solstone_core_entity::hidden_names::facet_hidden_keys(root, facet)
        .map_err(|e| e.to_string())?
        .is_hidden_typed(name, entity_type);
    Ok(json!({"identities":identities,"relationships":links,"hidden":hidden}))
}

#[allow(clippy::too_many_arguments)]
pub fn prepare_review_promotion(
    root: &Path,
    facet: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    aliases: &[String],
    batch_principal_taken: bool,
    batch_claims: &BTreeMap<String, String>,
) -> Result<PreparedReviewPromotion, ReviewOwnerError> {
    prepare_review_promotion_with_reserved_ids(
        root,
        facet,
        entity_type,
        name,
        description,
        aliases,
        batch_principal_taken,
        batch_claims,
        &BTreeSet::new(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn prepare_review_promotion_with_reserved_ids(
    root: &Path,
    facet: &str,
    entity_type: &str,
    name: &str,
    description: &str,
    aliases: &[String],
    batch_principal_taken: bool,
    batch_claims: &BTreeMap<String, String>,
    reserved_ids: &BTreeSet<String>,
) -> Result<PreparedReviewPromotion, ReviewOwnerError> {
    let _facet = hold_facet_trust_lock(root).map_err(|e| e.to_string())?;
    let _entity = solstone_core_entity::hold_entity_trust_lock(root).map_err(|e| e.to_string())?;
    let facet_id = super::declaration::observe_facet_write_identity(root, facet)?;
    let query = normalize_resolution_query(name);
    // A promotion resolves against two namespaces that do not agree.  A display
    // name is matched after `normalize_resolution_query`, which preserves
    // punctuation, while the id a promotion mints comes from `entity_slug`,
    // which collapses it.  Consulting the name alone left a punctuated identity
    // unmatchable by name and uncreatable by id at the same time: a promotion
    // that could never succeed, and nothing stopped it being retried, so its day
    // never closed.  The id namespace is consulted as well, after the name, so
    // an exact name match still decides first, then a person's name in another
    // spelling.
    let slug = entity_slug(name);
    let scoped = list_scoped_facet_entities(root, facet, true, true).map_err(|e| e.to_string())?;
    // Neither namespace ever gives a person for a place, or a place for a person.
    let could_be = |entity: &ScopedFacetEntity| {
        !reserved_ids.contains(&entity.entity_id)
            && !types_apart(Some(entity_type), identity_type(&entity.identity))
    };
    let several = |ids: Vec<String>| {
        ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::NameMatchesMultiple,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.name.matches.multiple",
                [("name", &format!("{name:?}")), ("count", &ids.len())],
            ),
        )
    };
    let named_here: Vec<ScopedFacetEntity> = scoped
        .iter()
        .filter(|entity| could_be(entity) && identity_name(&entity.identity) == query)
        .cloned()
        .collect();
    let named_here = one_of_the_name(
        named_here,
        entity_type,
        &ids_for_name(name, Some(entity_type)),
        false,
        |entity| (&entity.entity_id, &entity.identity),
    )
    .map_err(several)?;
    let ids = if named_here.is_some() {
        Vec::new()
    } else {
        ids_to_look_under(root, entity_type, name, reserved_ids)
            .map_err(|e| e.to_string())?
            .map_err(several)?
    };
    let existing = named_here.or_else(|| {
        ids.iter().find_map(|id| {
            scoped
                .iter()
                .find(|entity| {
                    could_be(entity)
                        && entity.entity_id == *id
                        && !only_shares_id(entity_type, name, &entity.identity)
                })
                .cloned()
        })
    });
    let mut relationship_dir = entity_id_for(name, Some(entity_type));
    let mut before_link = None;
    let now = now_iso();
    let (entity_id, mut identity) = if let Some(existing) = existing {
        if existing.blocked {
            return Err(ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::PromotedEntityBlocked,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.promoted.entity.blocked.name",
                    [("name", &format!("{name:?}"))],
                ),
            ));
        }
        // The entity's own link, preferring the folder named by its id.
        let link = LinkDirs::for_facet(root, facet)
            .find(&existing.entity_id)
            .map_err(|e| e.to_string())?;
        relationship_dir = link.as_ref().map_or_else(
            || existing.relationship_dir.clone(),
            |link| link.dir.clone(),
        );
        before_link = Some(link.map_or_else(|| existing.relationship.clone(), |link| link.value));
        (existing.entity_id.clone(), existing.identity.clone())
    } else {
        let groups = read_identity_group_map(root).map_err(|e| e.to_string())?;
        let mut matches = Vec::new();
        for (group_id, directories) in &groups.groups {
            if reserved_ids.contains(group_id) {
                continue;
            }
            for (index, directory) in directories.iter().enumerate() {
                let Some(identity) =
                    read_entity_identity(root, directory).map_err(|e| e.to_string())?
                else {
                    continue;
                };
                if reserved_ids.contains(identity.entity_id())
                    || types_apart(Some(entity_type), identity_type(identity.value()))
                {
                    continue;
                }
                if identity_name(identity.value()) == query {
                    if index != 0 {
                        return Err(ReviewOwnerError::conflict_message(
                            ReviewOwnerConflictKind::IdentityMapGroupLost,
                            solstone_core_cli_copy::MessageDetail::message(
                                "journal.cli.talent.daily.owner.identity.map.group.lost",
                                [
                                    ("name", &format!("{name:?}")),
                                    ("directory", &format!("{directory:?}")),
                                ],
                            ),
                        ));
                    }
                    matches.push((identity.entity_id().to_owned(), identity.value().clone()));
                }
            }
        }
        // The id namespace disambiguates the name namespace too.  The store
        // has minted `_2`/`_3` suffixes for same-named identities, so of those
        // nearest in type at most one holds the id this name derives.  Refusing
        // on the count alone left whole duplicate families permanently
        // unpromotable; refusing when no member holds the id keeps the
        // ambiguity refusal where it is still the honest answer.
        let found = one_of_the_name(matches, entity_type, &ids, false, |(id, identity)| {
            (id, identity)
        })
        .map_err(several)?;
        if let Some(found) = found {
            found
        } else if slug.is_empty() {
            return Err(ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::NoUsableEntityId,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.no.usable.entity.id",
                    [("name", &format!("{name:?}"))],
                ),
            ));
        } else if let Some((id, directory)) =
            live_by_name_id(root, entity_type, name, &ids, reserved_ids)
                .map_err(|e| e.to_string())?
        {
            // The id namespace already holds this promotion.  `entity_slug` is
            // the key the store's own identity map is keyed on, so an id match
            // is an identity match, except between two people's names that only
            // share a reading, which the lookup passes over.  Adopt
            // the group's winner, the directory `read_identity_map` resolves
            // the id to; its collision losers stay lost.  Refusing here is what
            // made the identity uncreatable, and the refusal was permanent.
            let Some(owner) = read_entity_identity(root, &directory).map_err(|e| e.to_string())?
            else {
                return Err(ReviewOwnerError::conflict_message(
                    ReviewOwnerConflictKind::IdentityUnreadable,
                    solstone_core_cli_copy::MessageDetail::message(
                        "journal.cli.talent.daily.owner.identity.unreadable",
                        [
                            ("name", &format!("{name:?}")),
                            ("slug", &format!("{id:?}")),
                            ("directory", &format!("{directory:?}")),
                        ],
                    ),
                ));
            };
            (owner.entity_id().to_owned(), owner.value().clone())
        } else {
            // A slug kept from a deleted entity or already claimed in this batch
            // gives way to the next free id.
            let id = new_entity_id_excluding(root, entity_type, name, reserved_ids)?;
            let mut new_identity = json!({"id":id,"name":name,"type":entity_type,"created_at":now});
            if !batch_principal_taken
                && entity_type == "Person"
                && solstone_core_entity::becomes_journal_principal(root, name, None, &[])
                    .map_err(|e| e.to_string())?
            {
                new_identity
                    .as_object_mut()
                    .ok_or("malformed promotion identity")?
                    .insert("is_principal".into(), Value::Bool(true));
            }
            (id, new_identity)
        }
    };

    if identity.get("blocked") == Some(&Value::Bool(true)) {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::PromotedEntityBlocked,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.promoted.entity.blocked.hidden",
                [],
            ),
        ));
    }
    let mut adopt_folder = None;
    if before_link.is_none() {
        // A new link lives in the folder named by the entity's id.
        if !solstone_core_entity::facet_links::is_folder_name(&entity_id) {
            return Err(ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::NoUsableEntityId,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.no.usable.entity.id",
                    [("name", &format!("{name:?}"))],
                ),
            ));
        }
        relationship_dir = entity_id.clone();
        adopt_folder = if reserved_ids.contains(&slug) {
            None
        } else {
            solstone_core_entity::facet_links::adoptable_name_folder(root, facet, &entity_id, name)
                .map_err(|e| e.to_string())?
        };
        let actual =
            read_facet_entity_link(root, facet, &relationship_dir).map_err(|e| e.to_string())?;
        if actual.is_some() {
            return Err(ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::RelationshipOccupied,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.relationship.occupied",
                    [
                        ("name", &format!("{name:?}")),
                        ("relationship_dir", &format!("{relationship_dir:?}")),
                    ],
                ),
            ));
        }
    }
    let mut after_link = before_link.clone().unwrap_or_else(|| json!({"entity_id":entity_id,"description":description,"attached_at":now,"updated_at":now}));
    if after_link.get("detached") == Some(&Value::Bool(true)) {
        let object = after_link.as_object_mut().ok_or("malformed relationship")?;
        object.remove("detached");
        object.remove("detached_by");
        object.insert("description".into(), Value::String(description.into()));
        object.insert("updated_at".into(), Value::String(now.clone()));
    }
    let initial = identity.clone();
    let mut desired = identity_aliases(&identity)
        .into_iter()
        .collect::<BTreeSet<_>>();
    for alias in aliases {
        if entity_slug(alias) == entity_slug(name) {
            continue;
        }
        let query = normalize_resolution_query(alias);
        if scoped.iter().any(|other| {
            other.entity_id != entity_id
                && !other.detached
                && !other.blocked
                && !types_apart(identity_type(&initial), identity_type(&other.identity))
                && (identity_name(&other.identity) == query
                    || identity_aliases(&other.identity)
                        .iter()
                        .any(|aka| normalize_resolution_query(aka) == query))
        }) {
            continue;
        }
        // An earlier promotion in this batch is not in the facet yet, but it
        // will be by the time this alias publishes, and publication refuses
        // an alias another entity holds.
        if batch_claims
            .get(&query)
            .is_some_and(|holder| *holder != entity_id)
        {
            continue;
        }
        desired.insert(alias.clone());
    }
    if !desired.is_empty() {
        identity
            .as_object_mut()
            .ok_or("malformed identity")?
            .insert("aka".into(), json!(desired));
    }
    let changes = solstone_core_entity::prepare_identity_changes(
        root,
        &entity_id,
        &[initial.clone(), identity.clone()],
    )?;
    let identity_change = changes
        .iter()
        .find(|change| change.after == initial)
        .cloned();
    let aliases = if identity != initial {
        changes
            .iter()
            .find(|change| change.after == identity)
            .cloned()
    } else {
        None
    };
    let claims = std::iter::once(identity_name(&identity))
        .chain(
            identity_aliases(&identity)
                .iter()
                .map(|alias| normalize_resolution_query(alias)),
        )
        .collect();
    Ok(PreparedReviewPromotion {
        identity: identity_change,
        attachment: PreparedReviewAttachment {
            facet: facet.into(),
            facet_id,
            relationship_dir,
            entity_id,
            before: before_link,
            after: after_link,
            adopt_folder,
        },
        aliases,
        claims,
    })
}

pub fn publish_review_attachment(
    root: &Path,
    change: &PreparedReviewAttachment,
    allow_before: bool,
    start: impl FnOnce() -> Result<(), String>,
    receipt: impl FnOnce() -> Result<(), String>,
) -> Result<(), ReviewOwnerError> {
    let _facet =
        hold_facet_trust_lock(root).map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let _entity = solstone_core_entity::hold_entity_trust_lock(root)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    super::declaration::require_observed_facet_write_identity(
        root,
        &change.facet,
        &change.facet_id,
    )?;
    let map = read_identity_map(root).map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let dir = map.resolved.get(&change.entity_id).ok_or_else(|| {
        ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::IdentityDisappeared,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.identity.disappeared",
                [],
            ),
        )
    })?;
    let identity = read_entity_identity(root, dir)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?
        .ok_or_else(|| {
            ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::IdentityDisappeared,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.identity.disappeared",
                    [],
                ),
            )
        })?;
    if identity.value().get("blocked") == Some(&Value::Bool(true)) {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::IdentityBlocked,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.identity.blocked.identity",
                [],
            ),
        ));
    }
    // The owner can hide the name in this facet between preparing the
    // promotion and publishing it; hiding takes the lock held here.
    let hides = solstone_core_entity::hidden_names::facet_hidden_keys(root, &change.facet)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let entity_type = identity.value().get("type").and_then(Value::as_str);
    if hides.is_hidden_typed(identity_name(identity.value()).as_str(), entity_type) {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::IdentityBlocked,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.identity.blocked.facet",
                [],
            ),
        ));
    }
    let current = read_facet_entity_link(root, &change.facet, &change.relationship_dir)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?
        .map(|s| s.value().clone());
    if current.as_ref() != Some(&change.after) {
        if !allow_before || current != change.before {
            return Err(ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::RelationshipChanged,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.relationship.changed",
                    [],
                ),
            ));
        }
        start().map_err(ReviewOwnerError::failed)?;
        save_facet_entity_link(
            root,
            &change.facet,
            &change.relationship_dir,
            &change.entity_id,
            change
                .after
                .as_object()
                .ok_or("malformed prepared relationship")?,
        )
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    }
    // Notes under the name join the link when they can. A folder that can't
    // be combined stays as it is, unlinked, rather than holding the
    // promotion back on every retry.
    if let Some(folder) = &change.adopt_folder
        && let Err(error) = LinkDirs::for_facet(root, &change.facet).adopt_orphan(
            &change.entity_id,
            folder,
            &mut |_| Ok(()),
        )
    {
        log::warn!(
            "promotion left the unlinked folder {folder:?} in facet {:?} as it is: {error}",
            change.facet
        );
    }
    receipt().map_err(ReviewOwnerError::failed)
}

pub fn publish_review_aliases(
    root: &Path,
    facet: &str,
    change: &solstone_core_entity::PreparedIdentityChange,
    allow_before: bool,
    start: impl FnOnce() -> Result<(), String>,
    receipt: impl FnOnce() -> Result<(), String>,
) -> Result<(), ReviewOwnerError> {
    let _facet =
        hold_facet_trust_lock(root).map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let _entity = solstone_core_entity::hold_entity_trust_lock(root)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    let scoped = list_scoped_facet_entities(root, facet, true, true)
        .map_err(|e| ReviewOwnerError::failed(e.to_string()))?;
    if !scoped
        .iter()
        .any(|entity| entity.entity_id == change.entity_id && !entity.detached && !entity.blocked)
    {
        return Err(ReviewOwnerError::conflict_message(
            ReviewOwnerConflictKind::AliasTargetDetached,
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.talent.daily.owner.alias.target.detached",
                [],
            ),
        ));
    }
    let inherited = change
        .before
        .as_ref()
        .map(identity_aliases)
        .unwrap_or_default()
        .into_iter()
        .map(|alias| normalize_resolution_query(&alias))
        .collect::<BTreeSet<_>>();
    for alias in identity_aliases(&change.after) {
        let query = normalize_resolution_query(&alias);
        if inherited.contains(&query) {
            continue;
        }
        if scoped.iter().any(|other| {
            other.entity_id != change.entity_id
                && !other.detached
                && !other.blocked
                && !types_apart(identity_type(&change.after), identity_type(&other.identity))
                && (identity_name(&other.identity) == query
                    || identity_aliases(&other.identity)
                        .iter()
                        .any(|aka| normalize_resolution_query(aka) == query))
        }) {
            return Err(ReviewOwnerError::conflict_message(
                ReviewOwnerConflictKind::AliasClaimed,
                solstone_core_cli_copy::MessageDetail::message(
                    "journal.cli.talent.daily.owner.alias.claimed",
                    [],
                ),
            ));
        }
    }
    solstone_core_entity::publish_identity_change(root, change, allow_before, start, receipt)
}

pub fn add_entity_aka(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    aka: &str,
    metadata: Value,
    checkpoint: impl FnOnce(&Value) -> Result<(), FacetEntityWriteError>,
) -> Result<Vec<String>, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    let entities = list_scoped_facet_entities(journal_root, facet_dir, true, true)?;
    let query = normalize_resolution_query(aka);
    let own_type = entities
        .iter()
        .find(|entity| entity.entity_id == entity_id)
        .and_then(|entity| identity_type(&entity.identity));
    for entity in &entities {
        // The reference's guard filters detached AND blocked candidates before
        // comparing. Blocking an entity is what frees its name for reuse, so a
        // blocked entity must not reserve an alias against a live one.
        // A person and a place can go by one name.
        if entity.entity_id == entity_id
            || entity.detached
            || entity.blocked
            || (own_type.is_some() && types_apart(own_type, identity_type(&entity.identity)))
        {
            continue;
        }
        if identity_name(&entity.identity) == query
            || identity_aliases(&entity.identity)
                .iter()
                .any(|value| normalize_resolution_query(value) == query)
        {
            return Err(FacetEntityWriteError::AkaConflict {
                alias: aka.to_owned(),
                conflict_name: identity_display_name(&entity.identity),
            });
        }
    }
    let map = read_identity_map(journal_root)?;
    let entity_dir =
        map.resolved
            .get(entity_id)
            .ok_or_else(|| FacetEntityWriteError::EntityNotFound {
                entity_id: entity_id.to_owned(),
            })?;
    let mut identity = read_entity_identity(journal_root, entity_dir)?
        .ok_or_else(|| FacetEntityWriteError::EntityNotFound {
            entity_id: entity_id.to_owned(),
        })?
        .value()
        .clone();
    checkpoint(&identity)?;
    let aliases = identity_aliases(&identity)
        .into_iter()
        .chain(std::iter::once(aka.to_owned()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    identity
        .as_object_mut()
        .expect("identity reader returns object")
        .insert("aka".to_owned(), json!(aliases));
    save_entity_identity(
        journal_root,
        entity_id,
        &identity,
        Some(&operation(EntityOperationKind::Update, metadata)),
    )?;
    Ok(aliases)
}

#[allow(clippy::too_many_arguments)]
pub fn update_facet_entity_identity(
    journal_root: &Path,
    facet_dir: &str,
    old_name: &str,
    new_name: &str,
    entity_type: &str,
    aka_list: &[String],
    label: Option<&str>,
    expected_entity_id: Option<&str>,
    metadata: Value,
    checkpoint: impl FnOnce(&Value) -> Result<(), FacetEntityWriteError>,
) -> Result<Value, FacetEntityWriteError> {
    let _facet_trust = hold_facet_trust_lock(journal_root)?;
    let _entity_trust = solstone_core_entity::hold_entity_trust_lock(journal_root)?;
    let entities = list_scoped_facet_entities(journal_root, facet_dir, true, true)?;
    let old_query = normalize_resolution_query(old_name);
    let mut named = entities.clone();
    named.retain(|entity| !entity.detached && identity_name(&entity.identity) == old_query);
    // A person and a thing can share the name: the id says which, and without
    // one neither is renamed.
    let target = match expected_entity_id {
        Some(expected) => named
            .into_iter()
            .find(|entity| entity.entity_id == expected)
            .ok_or_else(|| FacetEntityWriteError::EntityNotFound {
                entity_id: expected.to_owned(),
            })?,
        None => super::one_named(old_name, named)?.ok_or_else(|| {
            FacetEntityWriteError::EntityNotFound {
                entity_id: old_name.to_owned(),
            }
        })?,
    };
    if !entity_type.is_empty()
        && target.identity.get("type").and_then(Value::as_str) != Some(entity_type)
        && !solstone_core_entity::ENTITY_TYPES.contains(&entity_type)
    {
        return Err(solstone_core_entity::EntityLifecycleError::InvalidEntityType.into());
    }
    checkpoint(&target.identity)?;
    let new_type = Some(entity_type)
        .filter(|kind| !kind.is_empty())
        .or_else(|| identity_type(&target.identity));
    let new_query = normalize_resolution_query(new_name);
    let is_person = solstone_core_entity::entity_type_is_person;
    for entity in &entities {
        // An edit that keeps a name a person and a thing already share takes it
        // from neither.
        let already_shared = new_query == old_query
            && is_person(new_type) != is_person(identity_type(&entity.identity));
        if entity.entity_id != target.entity_id
            && !entity.detached
            && !already_shared
            && !types_apart(new_type, identity_type(&entity.identity))
            && identity_name(&entity.identity) == new_query
        {
            return Err(FacetEntityWriteError::EntityExists {
                name: new_name.to_owned(),
            });
        }
    }
    for aka in aka_list {
        let query = normalize_resolution_query(aka);
        for entity in &entities {
            if entity.entity_id == target.entity_id
                || entity.detached
                || entity.blocked
                || types_apart(new_type, identity_type(&entity.identity))
            {
                continue;
            }
            if identity_name(&entity.identity) == query
                || identity_aliases(&entity.identity)
                    .iter()
                    .any(|value| normalize_resolution_query(value) == query)
            {
                return Err(FacetEntityWriteError::AkaConflict {
                    alias: aka.clone(),
                    conflict_name: identity_display_name(&entity.identity),
                });
            }
        }
    }
    let mut identity = target.identity.clone();
    let aliases = identity_aliases(&identity)
        .into_iter()
        .chain(aka_list.iter().cloned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let object = identity
        .as_object_mut()
        .expect("identity reader returns object");
    object.insert("name".to_owned(), Value::String(new_name.to_owned()));
    if !entity_type.is_empty() {
        object.insert("type".to_owned(), Value::String(entity_type.to_owned()));
    }
    if !aka_list.is_empty() {
        object.insert("aka".to_owned(), json!(aliases));
    }
    if let Some(label) = label {
        solstone_core_entity::set_owner_label(object, label, Timestamp::now().as_millisecond())
            .map_err(|_| FacetEntityWriteError::LabelTooLong)?;
    }
    save_entity_identity(
        journal_root,
        &target.entity_id,
        &identity,
        Some(&operation(EntityOperationKind::Update, metadata)),
    )?;
    Ok(identity)
}

fn operation(kind: EntityOperationKind, metadata: Value) -> EntityOperationContext {
    EntityOperationContext {
        kind,
        caller: Value::Null,
        actor: Value::Null,
        metadata,
    }
}
fn now_iso() -> String {
    solstone_core_time::utc_z(Timestamp::now(), Precision::Micros)
}
fn identity_type(identity: &Value) -> Option<&str> {
    identity.get("type").and_then(Value::as_str)
}
fn identity_name(identity: &Value) -> String {
    normalize_resolution_query(
        identity
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    )
}
fn identity_display_name(identity: &Value) -> String {
    identity
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}
fn identity_aliases(identity: &Value) -> Vec<String> {
    identity
        .get("aka")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn identity_emails(identity: &Value) -> Vec<String> {
    identity
        .get("emails")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
/// Create an entity's link in the folder named by its id, bringing along the
/// notes already written under the name's own folder. Returns the placed
/// relationship folder name.
fn place_link_with_adoption(
    journal_root: &Path,
    facet_dir: &str,
    entity_id: &str,
    name: &str,
    link: &Map<String, Value>,
    allow_name_folder_adoption: bool,
) -> Result<String, FacetEntityWriteError> {
    let _trust = hold_facet_trust_lock(journal_root)?;
    let name_folder = if allow_name_folder_adoption {
        solstone_core_entity::facet_links::adoptable_name_folder(
            journal_root,
            facet_dir,
            entity_id,
            name,
        )?
    } else {
        None
    };
    let (relationship_dir, _) = LinkDirs::for_facet(journal_root, facet_dir).place(
        entity_id,
        name_folder.as_deref(),
        link,
        &mut |_| Ok(()),
    )?;
    queue_for_search(
        journal_root,
        solstone_core_indexer_store::todo::Token::EntitySearch,
    );
    Ok(relationship_dir)
}

fn object_clone(value: &Value) -> Result<Map<String, Value>, FacetEntityWriteError> {
    value.as_object().cloned().ok_or_else(|| {
        FacetEntityWriteError::FacetStore(super::error::FacetStoreError::EntityLinkNotObject {
            path: std::path::PathBuf::new(),
        })
    })
}

#[cfg(test)]
mod scoped_entity_walk_tests {
    use std::collections::HashMap;
    use std::fs;
    use std::path::Path;

    use serde_json::{Value, json};
    use solstone_core_entity::test_instrumentation::{
        entities_dir_listing_count, identity_read_count, reset_test_counters,
        total_relationship_read_count,
    };
    use solstone_core_entity::{
        ResolvedEntityIdentities, every_journal_entity_with_resolved_identities, read_identity_map,
    };

    use super::{
        FacetEntityWriteError, ScopedFacetEntity, list_scoped_facet_entities as list_strict,
        list_scoped_facet_entities_tolerant as list_tol,
        list_scoped_facet_entities_tolerant_with_identities as by_ids_tol,
        list_scoped_facet_entities_tolerant_with_resolved_ids as by_dirs_tol,
        list_scoped_facet_entities_with_identities as by_ids_strict,
        list_scoped_facet_entities_with_resolved_ids as by_dirs_strict,
        list_scoped_facet_links_for_entity as links_for_entity,
    };
    use crate::store::error::FacetStoreError;

    fn write_raw(path: &Path, bytes: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn write_entity(root: &Path, dir: &str, value: &Value) {
        let p = root.join("entities").join(dir).join("entity.json");
        write_raw(&p, &serde_json::to_vec(value).unwrap());
    }

    fn write_link(root: &Path, facet: &str, dir: &str, value: &Value) {
        let p = root
            .join("facets")
            .join(facet)
            .join("entities")
            .join(dir)
            .join("entity.json");
        write_raw(&p, &serde_json::to_vec(value).unwrap());
    }

    fn dirs(rows: &[ScopedFacetEntity]) -> Vec<&str> {
        rows.iter().map(|r| r.relationship_dir.as_str()).collect()
    }

    fn assert_counts(listings: usize, id_reads: usize, rel_reads: usize) {
        assert_eq!(entities_dir_listing_count(), listings);
        assert_eq!(identity_read_count(), id_reads);
        assert_eq!(total_relationship_read_count(), rel_reads);
    }

    #[allow(clippy::too_many_arguments)]
    fn assert_all_four_ok(
        root: &Path,
        facet: &str,
        inc_det: bool,
        inc_blk: bool,
        resolved: &HashMap<String, String>,
        loaded: &ResolvedEntityIdentities,
        rel_reads: usize,
        id_reads: usize,
    ) -> Vec<ScopedFacetEntity> {
        reset_test_counters();
        let a = by_dirs_strict(root, facet, inc_det, inc_blk, resolved).unwrap();
        assert_counts(0, id_reads, rel_reads);

        reset_test_counters();
        let b = by_ids_strict(root, facet, inc_det, inc_blk, loaded).unwrap();
        assert_counts(0, 0, rel_reads);

        reset_test_counters();
        let c = by_dirs_tol(root, facet, inc_det, inc_blk, resolved).unwrap();
        assert_counts(0, id_reads, rel_reads);

        reset_test_counters();
        let d = by_ids_tol(root, facet, inc_det, inc_blk, loaded).unwrap();
        assert_counts(0, 0, rel_reads);

        assert_eq!(a, b);
        assert_eq!(a, c);
        assert_eq!(a, d);
        a
    }

    #[test]
    fn readers_match_on_empty_order_multi_links_flags_and_skips() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("facets").join("empty").join("entities")).unwrap();

        for (dir, val) in [
            (
                "opaque_winner",
                json!({"id": "winner", "name": "Morgan Reid"}),
            ),
            (
                "z_loser",
                json!({"id": "winner", "name": "Collision Loser"}),
            ),
            ("m_fallback", json!({"name": "Casey Lin"})),
            ("unlinked", json!({"id": "unlinked", "name": "Unlinked"})),
            (
                "e_det",
                json!({"id": "e_det", "name": "Det", "blocked": false}),
            ),
            (
                "e_blk",
                json!({"id": "e_blk", "name": "Blk", "blocked": true}),
            ),
            (
                "e_both",
                json!({"id": "e_both", "name": "Both", "blocked": true}),
            ),
            (
                "e_str",
                json!({"id": "e_str", "name": "Str", "blocked": "true"}),
            ),
            ("e_num", json!({"id": "e_num", "name": "Num", "blocked": 1})),
            (
                "e_arr",
                json!({"id": "e_arr", "name": "Arr", "blocked": [true]}),
            ),
            (
                "e_cross",
                json!({"id": "e_cross", "name": "Cross", "detached": true}),
            ),
        ] {
            write_entity(root, dir, &val);
        }
        for (dir, bytes) in [
            ("null_id", b"null".as_slice()),
            ("bad_id", b"{broken".as_slice()),
            ("arr_id", b"[\"arr\"]".as_slice()),
        ] {
            write_raw(&root.join("entities").join(dir).join("entity.json"), bytes);
        }

        for (dir, val) in [
            (
                "a_link_1",
                json!({"entity_id": "winner", "description": "one"}),
            ),
            ("d1_det", json!({"entity_id": "e_det", "detached": true})),
            ("d2_blk", json!({"entity_id": "e_blk", "detached": false})),
            ("d3_both", json!({"entity_id": "e_both", "detached": true})),
            ("d4_str", json!({"entity_id": "e_str", "detached": "true"})),
            ("d5_num", json!({"entity_id": "e_num", "detached": 1})),
            ("d5b_arr", json!({"entity_id": "e_arr", "detached": [true]})),
            ("d6_cross", json!({"entity_id": "e_cross", "blocked": true})),
            ("m_fallback", json!({"description": "fallback"})),
            ("s1_unmapped", json!({"entity_id": "no_such_id"})),
            ("s2_missing", json!({"entity_id": "missing_id"})),
            ("s3_null_id", json!({"entity_id": "null_id"})),
            ("s4_bad_id", json!({"entity_id": "bad_id"})),
            ("s5_arr_id", json!({"entity_id": "arr_id"})),
            (
                "z_link_2",
                json!({"entity_id": "winner", "description": "two"}),
            ),
        ] {
            write_link(root, "work", dir, &val);
        }
        let null_link = root
            .join("facets")
            .join("work")
            .join("entities")
            .join("s0_null")
            .join("entity.json");
        write_raw(&null_link, b"null");

        let map = read_identity_map(root).unwrap();
        let (_, loaded) = every_journal_entity_with_resolved_identities(root).unwrap();
        let mut resolved = map.resolved.clone();
        for (id, dir) in [
            ("missing_id", "missing_dir"),
            ("null_id", "null_id"),
            ("bad_id", "bad_id"),
            ("arr_id", "arr_id"),
        ] {
            resolved.insert(id.to_owned(), dir.to_owned());
        }

        for facet in ["absent", "empty"] {
            assert!(
                assert_all_four_ok(root, facet, true, true, &resolved, &loaded, 0, 0).is_empty()
            );
        }

        let base = [
            "a_link_1",
            "d4_str",
            "d5_num",
            "d5b_arr",
            "d6_cross",
            "m_fallback",
            "z_link_2",
        ];
        for (inc_det, inc_blk, extra, id_reads) in [
            (false, false, &[][..], 12usize),
            (true, false, &["d1_det"][..], 14),
            (false, true, &["d2_blk"][..], 12),
            (true, true, &["d1_det", "d2_blk", "d3_both"][..], 14),
        ] {
            let rows = assert_all_four_ok(
                root, "work", inc_det, inc_blk, &resolved, &loaded, 16, id_reads,
            );
            let mut expected: Vec<&str> = base.iter().chain(extra.iter()).copied().collect();
            expected.sort_unstable();
            assert_eq!(dirs(&rows), expected);
            assert_eq!(list_strict(root, "work", inc_det, inc_blk).unwrap(), rows);
            assert_eq!(list_tol(root, "work", inc_det, inc_blk).unwrap(), rows);

            for row in &rows {
                assert_eq!(
                    row.detached,
                    matches!(row.relationship_dir.as_str(), "d1_det" | "d3_both")
                );
                assert_eq!(
                    row.blocked,
                    matches!(row.relationship_dir.as_str(), "d2_blk" | "d3_both")
                );
                match row.relationship_dir.as_str() {
                    "a_link_1" | "z_link_2" => {
                        let desc = if row.relationship_dir == "a_link_1" {
                            "one"
                        } else {
                            "two"
                        };
                        assert_eq!(
                            (row.entity_id.as_str(), row.entity_dir.as_str()),
                            ("winner", "opaque_winner")
                        );
                        assert_eq!(
                            row.relationship,
                            json!({"entity_id": "winner", "description": desc})
                        );
                        assert_eq!(row.identity, json!({"id": "winner", "name": "Morgan Reid"}));
                    }
                    "m_fallback" => {
                        assert_eq!(
                            (row.entity_id.as_str(), row.entity_dir.as_str()),
                            ("m_fallback", "m_fallback")
                        );
                        assert_eq!(row.relationship, json!({"description": "fallback"}));
                        assert_eq!(
                            row.identity,
                            json!({"id": "m_fallback", "name": "Casey Lin"})
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn early_detached_skip_and_supplied_identity_reuse() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();

        write_entity(root, "ok_dir", &json!({"id": "ok", "name": "Ok"}));
        write_entity(root, "det_dir", &json!({"id": "det_ok", "name": "DetOk"}));
        write_entity(
            root,
            "disk_dir",
            &json!({"id": "disk", "name": "Disk", "blocked": true}),
        );

        write_link(
            root,
            "det",
            "a_det_bad",
            &json!({"entity_id": "bad", "detached": true}),
        );
        write_link(
            root,
            "det",
            "b_det_ok",
            &json!({"entity_id": "det_ok", "detached": true}),
        );
        write_link(root, "det", "c_ok", &json!({"entity_id": "ok"}));
        let resolved: HashMap<String, String> = HashMap::from([
            ("bad".to_owned(), "../escape".to_owned()),
            ("det_ok".to_owned(), "det_dir".to_owned()),
            ("ok".to_owned(), "ok_dir".to_owned()),
        ]);

        reset_test_counters();
        let strict_excl = by_dirs_strict(root, "det", false, false, &resolved).unwrap();
        assert_counts(0, 1, 3);
        reset_test_counters();
        let tol_excl = by_dirs_tol(root, "det", false, false, &resolved).unwrap();
        assert_counts(0, 1, 3);
        assert_eq!(dirs(&strict_excl), vec!["c_ok"]);
        assert_eq!(strict_excl, tol_excl);

        assert!(matches!(
            by_dirs_strict(root, "det", true, false, &resolved),
            Err(FacetEntityWriteError::EntityStore(_))
        ));
        reset_test_counters();
        let tol_incl = by_dirs_tol(root, "det", true, false, &resolved).unwrap();
        assert_counts(0, 2, 3);
        assert_eq!(dirs(&tol_incl), vec!["b_det_ok", "c_ok"]);

        write_link(root, "reuse", "a_disk", &json!({"entity_id": "disk"}));
        write_link(root, "reuse", "b_ghost", &json!({"entity_id": "ghost"}));
        let supplied: ResolvedEntityIdentities = HashMap::from([
            (
                "disk".to_owned(),
                (
                    "disk_dir".to_owned(),
                    json!({"id": "disk", "name": "Supplied", "blocked": false}),
                ),
            ),
            (
                "ghost".to_owned(),
                (
                    "ghost_dir".to_owned(),
                    json!({"id": "ghost", "name": "Ghost", "blocked": false}),
                ),
            ),
        ]);
        for run in [by_ids_strict, by_ids_tol] {
            reset_test_counters();
            let rows = run(root, "reuse", false, false, &supplied).unwrap();
            assert_counts(0, 0, 2);
            assert_eq!(dirs(&rows), vec!["a_disk", "b_ghost"]);
            assert_eq!(rows[0].relationship, json!({"entity_id": "disk"}));
            assert_eq!(rows[0].identity, supplied["disk"].1);
            assert!(!rows[0].blocked);
            assert_eq!(rows[1].entity_dir, "ghost_dir");
            assert_eq!(rows[1].relationship, json!({"entity_id": "ghost"}));
            assert_eq!(rows[1].identity, supplied["ghost"].1);
        }
    }

    #[test]
    fn strict_vs_tolerant_errors_outer_listing_and_wrappers() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();

        write_entity(
            root,
            "before_dir",
            &json!({"id": "before", "name": "Before"}),
        );
        write_entity(root, "after_dir", &json!({"id": "after", "name": "After"}));
        let resolved: HashMap<String, String> = HashMap::from([
            ("before".to_owned(), "before_dir".to_owned()),
            ("after".to_owned(), "after_dir".to_owned()),
        ]);
        let (_, loaded) = every_journal_entity_with_resolved_identities(root).unwrap();

        for (facet, bad_bytes, expect_not_object) in [
            ("malformed", b"{invalid".as_slice(), false),
            ("non_obj", b"[\"arr\"]".as_slice(), true),
        ] {
            write_link(root, facet, "a_before", &json!({"entity_id": "before"}));
            let bad = root
                .join("facets")
                .join(facet)
                .join("entities")
                .join("b_bad")
                .join("entity.json");
            write_raw(&bad, bad_bytes);
            write_link(root, facet, "z_after", &json!({"entity_id": "after"}));

            for err in [
                by_dirs_strict(root, facet, true, true, &resolved).unwrap_err(),
                by_ids_strict(root, facet, true, true, &loaded).unwrap_err(),
            ] {
                if expect_not_object {
                    assert!(matches!(
                        err,
                        FacetEntityWriteError::FacetStore(
                            FacetStoreError::EntityLinkNotObject { .. }
                        )
                    ));
                } else {
                    assert!(matches!(err, FacetEntityWriteError::FacetStore(_)));
                }
            }
            let tol_r = by_dirs_tol(root, facet, true, true, &resolved).unwrap();
            let tol_i = by_ids_tol(root, facet, true, true, &loaded).unwrap();
            assert_eq!(dirs(&tol_r), vec!["a_before", "z_after"]);
            assert_eq!(tol_r, tol_i);
        }

        write_link(root, "bad_id", "a_before", &json!({"entity_id": "before"}));
        write_link(root, "bad_id", "b_bad", &json!({"entity_id": "bad"}));
        write_link(root, "bad_id", "z_after", &json!({"entity_id": "after"}));
        let mut bad_resolved = resolved.clone();
        bad_resolved.insert("bad".to_owned(), "../escape".to_owned());
        assert!(matches!(
            by_dirs_strict(root, "bad_id", true, true, &bad_resolved),
            Err(FacetEntityWriteError::EntityStore(_))
        ));
        assert_eq!(
            dirs(&by_dirs_tol(root, "bad_id", true, true, &bad_resolved).unwrap()),
            vec!["a_before", "z_after"]
        );

        let check_outer_err = |facet: &str| {
            assert!(matches!(
                by_dirs_strict(root, facet, true, true, &resolved),
                Err(FacetEntityWriteError::FacetStore(_))
            ));
            assert!(matches!(
                by_ids_strict(root, facet, true, true, &loaded),
                Err(FacetEntityWriteError::FacetStore(_))
            ));
            assert!(matches!(
                by_dirs_tol(root, facet, true, true, &resolved),
                Err(FacetEntityWriteError::FacetStore(_))
            ));
            assert!(matches!(
                by_ids_tol(root, facet, true, true, &loaded),
                Err(FacetEntityWriteError::FacetStore(_))
            ));
        };
        check_outer_err("../escape");

        let invalid_root = Path::new("invalid\0journal");
        assert!(matches!(
            list_strict(invalid_root, "work", true, true),
            Err(FacetEntityWriteError::EntityStore(_))
        ));
        assert!(matches!(
            list_tol(invalid_root, "work", true, true),
            Err(FacetEntityWriteError::EntityStore(_))
        ));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;

            let outside = tempfile::tempdir().unwrap();
            let escaped = root.join("facets").join("escaped");
            fs::create_dir_all(&escaped).unwrap();
            symlink(outside.path(), escaped.join("entities")).unwrap();
            check_outer_err("escaped");

            let escaped_journal = tempfile::tempdir().unwrap();
            symlink(outside.path(), escaped_journal.path().join("entities")).unwrap();
            assert!(matches!(
                list_strict(escaped_journal.path(), "work", true, true),
                Err(FacetEntityWriteError::EntityStore(_))
            ));
            assert!(matches!(
                list_tol(escaped_journal.path(), "work", true, true),
                Err(FacetEntityWriteError::EntityStore(_))
            ));
        }
    }

    #[test]
    fn targeted_links_for_entity_stays_separate() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();

        write_link(root, "work", "a_t1", &json!({"entity_id": "target"}));
        let bad = root
            .join("facets")
            .join("work")
            .join("entities")
            .join("b_bad")
            .join("entity.json");
        write_raw(&bad, b"{broken");
        write_link(root, "work", "c_other", &json!({"entity_id": "other"}));
        write_link(
            root,
            "work",
            "d_det",
            &json!({"entity_id": "target", "detached": true}),
        );
        write_link(root, "work", "e_t2", &json!({"entity_id": "target"}));

        let identity = json!({"id": "target", "name": "Target", "blocked": true});
        reset_test_counters();
        let active = links_for_entity(root, "work", "opaque", "target", &identity, false).unwrap();
        assert_counts(0, 0, 5);
        assert_eq!(dirs(&active), vec!["a_t1", "e_t2"]);
        assert_eq!(active[0].relationship, json!({"entity_id": "target"}));
        assert_eq!(active[0].identity, identity);
        assert!(
            active
                .iter()
                .all(|r| r.blocked && !r.detached && r.entity_dir == "opaque")
        );

        reset_test_counters();
        let all = links_for_entity(root, "work", "opaque", "target", &identity, true).unwrap();
        assert_counts(0, 0, 5);
        assert_eq!(dirs(&all), vec!["a_t1", "d_det", "e_t2"]);
        assert!(all[1].detached && all[1].blocked);

        assert!(matches!(
            links_for_entity(root, "../escape", "opaque", "target", &identity, true),
            Err(FacetEntityWriteError::FacetStore(_))
        ));
    }
}
